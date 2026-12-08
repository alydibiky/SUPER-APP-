//! Finding library pages by meaning (Lesson 69). Each passage of a library gets a "meaning fingerprint" from the
//! meaning model in the engine (multilingual-e5-small, on this laptop; nothing is sent away). They are kept in
//! `<library>/meaning.bin`, next to the library's own file, and kept in step with library.py's passages by a check
//! number of each passage's text (a changed or removed passage loses its fingerprint).
//!
//! A search hands library.py the passages closest in meaning to the question; library.py combines them with its word
//! ranking (`fuse_scores`, the way chosen by measurement in test_meaning.py). Meaning is used only when every passage
//! has its fingerprint; until then the search is by words, and the AI is told so.

use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};

/// The engine's meaning model: fingerprints of texts, in the same order.
pub type Embed = dyn Fn(&[String]) -> Result<Vec<Vec<f32>>, String> + Send + Sync;
/// The same, borrowed for one search (no need to be shared between threads).
pub type EmbedFn<'a> = dyn Fn(&[String]) -> Result<Vec<Vec<f32>>, String> + 'a;
/// library.py's texts of passages, by id.
pub type TextsFn<'a> = dyn FnMut(&[i64]) -> Result<HashMap<i64, String>, String> + 'a;
/// The passages closest in meaning (None while some still have no fingerprint) and how far the fingerprints are.
pub type Closest = (Option<Vec<(i64, f32)>>, Progress);

/// How many passages closest in meaning go to library.py (test_meaning.py K_MEANING).
pub const TOP: usize = 200;
/// Passages fingerprinted per call to the engine.
pub const BATCH: usize = 32;
/// The most time one search spends making missing fingerprints (the rest is made at the next searches).
pub const SYNC_BUDGET: Duration = Duration::from_secs(8);
const MAGIC: &[u8; 4] = b"SAM1";

/// What the meaning model is given: the same letters, lower case, without tashkeel, tatweel or hidden direction
/// marks, one space (test_meaning.py for_model). Ali's own words are still what the screen shows.
pub fn for_meaning(s: &str) -> String {
    let kept: String = s.chars().filter(|c| !matches!(*c as u32, 0x064B..=0x065F | 0x0670 | 0x0640 | 0x200B..=0x200F | 0x202A..=0x202E | 0x2066..=0x2069 | 0xFEFF)).collect();
    kept.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn as_query(q: &str) -> String { format!("query: {}", for_meaning(q)) }
pub fn as_passage(p: &str) -> String { format!("passage: {}", for_meaning(p)) }

/// The fingerprints of one library: passage id → (check number of its text, fingerprint).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Store { pub items: HashMap<i64, (u32, Vec<f32>)> }

impl Store {
    /// Read `meaning.bin`; a missing or damaged file is an empty store (the fingerprints are made again).
    pub fn load(path: &Path) -> Store {
        let Ok(b) = std::fs::read(path) else { return Store::default() };
        Self::from_bytes(&b).unwrap_or_default()
    }
    pub fn from_bytes(b: &[u8]) -> Option<Store> {
        if b.len() < 12 || &b[..4] != MAGIC { return None; }
        let dim = u32::from_le_bytes(b[4..8].try_into().ok()?) as usize;
        let n = u32::from_le_bytes(b[8..12].try_into().ok()?) as usize;
        let rec = 12 + dim * 4;
        if dim == 0 || dim > 4096 || b.len() != 12 + n * rec { return None; }
        let mut items = HashMap::with_capacity(n);
        for k in 0..n {
            let r = &b[12 + k * rec..12 + (k + 1) * rec];
            let id = i64::from_le_bytes(r[..8].try_into().ok()?);
            let key = u32::from_le_bytes(r[8..12].try_into().ok()?);
            let v = r[12..].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
            items.insert(id, (key, v));
        }
        Some(Store { items })
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        let dim = self.items.values().next().map(|v| v.1.len()).unwrap_or(0);
        let mut ids: Vec<&i64> = self.items.keys().filter(|i| self.items[*i].1.len() == dim).collect();
        ids.sort();
        let mut b = Vec::with_capacity(12 + ids.len() * (12 + dim * 4));
        b.extend_from_slice(MAGIC);
        b.extend_from_slice(&(dim as u32).to_le_bytes());
        b.extend_from_slice(&(ids.len() as u32).to_le_bytes());
        for id in ids {
            let (key, v) = &self.items[id];
            b.extend_from_slice(&id.to_le_bytes());
            b.extend_from_slice(&key.to_le_bytes());
            for x in v { b.extend_from_slice(&x.to_le_bytes()); }
        }
        b
    }
    /// Written next to the file first, then renamed: a crash never leaves half a file.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let part = path.with_extension("bin.part");
        std::fs::write(&part, self.to_bytes()).map_err(|e| e.to_string())?;
        std::fs::rename(&part, path).map_err(|e| e.to_string())
    }
    /// Keep only passages that still exist with the same text. Returns the passages still without a fingerprint.
    pub fn keep(&mut self, keys: &[(i64, u32)]) -> Vec<i64> {
        let now: HashMap<i64, u32> = keys.iter().cloned().collect();
        self.items.retain(|id, (key, _)| now.get(id) == Some(key));
        keys.iter().filter(|(id, _)| !self.items.contains_key(id)).map(|(id, _)| *id).collect()
    }
    /// The passages closest in meaning to `q` (cosine), best first, at most `top`.
    pub fn closest(&self, q: &[f32], top: usize) -> Vec<(i64, f32)> {
        let mut all: Vec<(i64, f32)> = self.items.iter().map(|(id, (_, v))| (*id, superapp_engine::meaning::cosine(q, v))).collect();
        all.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
        all.truncate(top);
        all
    }
}

/// How far a library's fingerprints are: `ready` when every passage has one.
#[derive(Debug, Clone, PartialEq)]
pub struct Progress { pub done: usize, pub total: usize, pub ready: bool }

/// Bring the store up to date: forget removed or changed passages, fingerprint new ones (in batches) until `budget`
/// is used up. `texts`: library.py's texts of passages by id. Saves what was made, even when stopped by the budget
/// or an error, so the work is never lost.
pub fn sync(path: &Path, keys: &[(i64, u32)], texts: &mut TextsFn, embed: &EmbedFn, budget: Duration) -> Result<Progress, String> {
    let start = Instant::now();
    let mut store = Store::load(path);
    let before = store.items.len();
    let mut todo = store.keep(keys);
    let mut changed = store.items.len() != before;
    let mut err = None;
    while !todo.is_empty() && start.elapsed() < budget {
        let take: Vec<i64> = todo.drain(..todo.len().min(BATCH * 8)).collect();
        let got = match texts(&take) { Ok(t) => t, Err(e) => { err = Some(e); break; } };
        let key_of: HashMap<i64, u32> = keys.iter().cloned().collect();
        for part in take.chunks(BATCH) {
            let ids: Vec<i64> = part.iter().filter(|i| got.contains_key(i)).cloned().collect();
            if ids.is_empty() { continue; }
            let inputs: Vec<String> = ids.iter().map(|i| as_passage(&got[i])).collect();
            match embed(&inputs) {
                Ok(vs) if vs.len() == ids.len() => {
                    for (i, v) in ids.iter().zip(vs) { store.items.insert(*i, (key_of[i], v)); }
                    changed = true;
                }
                Ok(_) => { err = Some("meaning: wrong count".into()); break; }
                Err(e) => { err = Some(e); break; }
            }
            if start.elapsed() >= budget { break; }
        }
        if err.is_some() { break; }
        todo = keys.iter().filter(|(id, _)| !store.items.contains_key(id)).map(|(id, _)| *id).collect();
    }
    if changed { store.save(path)?; }
    let done = keys.iter().filter(|(id, _)| store.items.contains_key(id)).count();
    match err {
        Some(e) if done < keys.len() => Err(e),
        _ => Ok(Progress { done, total: keys.len(), ready: done == keys.len() }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleaned_for_the_model() {
        assert_eq!(for_meaning("  WHAT\u{200f} about الأَرْجُـل؟ "), "what about الأرجل؟");
        assert_eq!(as_query("Hi  There"), "query: hi there");
        assert_eq!(as_passage("A\nB"), "passage: a b");
    }

    #[test]
    fn store_round_trip_and_damage() {
        let mut s = Store::default();
        s.items.insert(3, (7, vec![1.0, 0.5]));
        s.items.insert(-1, (9, vec![0.0, 2.0]));
        assert_eq!(Store::from_bytes(&s.to_bytes()).unwrap(), s);
        let mut b = s.to_bytes();
        b.pop();
        assert!(Store::from_bytes(&b).is_none(), "a cut file is not read");
        assert!(Store::from_bytes(b"XXXX00000000").is_none());
        assert_eq!(s.closest(&[0.0, 1.0], 1), vec![(-1, 1.0)]);
        // removed (3 gone) and changed (-1 key 9 → 10) passages lose their fingerprints; new ones are listed
        assert_eq!(s.keep(&[(-1, 10), (4, 1)]), vec![-1, 4]);
        assert!(s.items.is_empty());
    }

    #[test]
    fn sync_keeps_its_work_and_stops_at_the_budget() {
        let dir = std::env::temp_dir().join(format!("sa_meaning_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("meaning.bin");
        let _ = std::fs::remove_file(&path);
        let keys: Vec<(i64, u32)> = (1..=100).map(|i| (i, i as u32)).collect();
        let mut texts = |ids: &[i64]| Ok(ids.iter().map(|i| (*i, format!("text {i}"))).collect());
        let embed = |t: &[String]| -> Result<Vec<Vec<f32>>, String> { Ok(t.iter().map(|x| vec![x.len() as f32, 1.0]).collect()) };
        // no time: nothing made, not ready (the search uses words)
        let p = sync(&path, &keys, &mut texts, &embed, Duration::ZERO).unwrap();
        assert_eq!(p, Progress { done: 0, total: 100, ready: false });
        let p = sync(&path, &keys, &mut texts, &embed, Duration::from_secs(5)).unwrap();
        assert_eq!(p, Progress { done: 100, total: 100, ready: true });
        assert_eq!(Store::load(&path).items.len(), 100);
        // the engine fails half way: what was made is kept, the error is reported
        let _ = std::fs::remove_file(&path);
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let flaky = |t: &[String]| -> Result<Vec<Vec<f32>>, String> {
            if calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst) >= 2 { return Err("down".into()); }
            Ok(t.iter().map(|_| vec![1.0, 0.0]).collect())
        };
        assert_eq!(sync(&path, &keys, &mut texts, &flaky, Duration::from_secs(5)), Err("down".into()));
        assert_eq!(Store::load(&path).items.len(), 2 * BATCH, "two batches kept");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
