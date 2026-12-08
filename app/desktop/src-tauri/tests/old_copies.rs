//! F1 (Ali's OK U6–U9): the older model copies kept aside. Examples, then a generator of random folders, names,
//! Recycle Bins and presses (OC_N cases, OC_SEED; held-out: another seed) that checks the safety rules:
//! nothing outside `old_models` is ever touched, the model in use never is, nothing is deleted for good unless
//! Windows refused that very folder first, and every size shown adds up.
use superapp_desktop_lib::old_copies::{inside, read_name, view, Bin, Freed, OldCopies};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.below(v.len() as u64) as usize] }
}

/// A pretend bin: takes a folder only if it is at most `room` bytes (like Windows' size limit); can also fail
/// after moving half (a late error) or refuse with no reason.
#[derive(Clone)]
struct TestBin { room: u64, late_error: bool, binned: Arc<Mutex<Vec<String>>>, store: PathBuf }
impl Bin for TestBin {
    fn recycle(&self, p: &Path) -> Result<(), String> {
        let n = dir_bytes(p);
        if n > self.room { return Err(format!("too big for the Recycle Bin ({n} > {})", self.room)); }
        let to = self.store.join(format!("{}", self.binned.lock().unwrap().len()));
        std::fs::rename(p, &to).map_err(|e| e.to_string())?;
        self.binned.lock().unwrap().push(p.file_name().unwrap().to_string_lossy().to_string());
        if self.late_error { return Err("reported late".into()); }
        Ok(())
    }
}

fn dir_bytes(p: &Path) -> u64 {
    match std::fs::symlink_metadata(p) {
        Ok(m) if m.is_dir() => std::fs::read_dir(p).unwrap().flatten().map(|e| dir_bytes(&e.path())).sum(),
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa-oldcopies-{tag}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write(p: &Path, n: usize) { std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, vec![7u8; n]).unwrap(); }

#[test]
fn names_as_set_aside_writes_them() {
    assert_eq!(read_name("brain-1765152000"), ("brain".into(), 1765152000));
    assert_eq!(read_name("brain-q2-1765152000-2"), ("brain-q2".into(), 1765152000));
    assert_eq!(read_name("whisper-large-v3-1765152000"), ("whisper-large-v3".into(), 1765152000));
    assert_eq!(read_name("my old copy"), ("my old copy".into(), 0));
    assert_eq!(read_name("-1765152000"), ("-1765152000".into(), 0));
    assert_eq!(read_name("نسخة-1765152000"), ("نسخة".into(), 1765152000));
}

#[test]
fn example_line_recycle_and_too_big() {
    let root = tmp("ex");
    let (old, models, store) = (root.join("old_models"), root.join("models"), root.join("bin"));
    std::fs::create_dir_all(&store).unwrap();
    write(&old.join("brain-1765065600/brain-Q2_0.gguf"), 6640);
    write(&old.join("search-1765152000/a.gguf"), 300);
    write(&models.join("brain/brain-IQ3_S.gguf"), 8450);
    let binned = Arc::new(Mutex::new(vec![]));
    let desk = OldCopies::new(old.clone(), Box::new(TestBin { room: 5000, late_error: false, binned: binned.clone(), store: store.clone() }));
    let v = desk.view();
    assert_eq!(v.bytes, 6940);
    assert_eq!(v.copies.iter().map(|c| (c.model.as_str(), c.bytes)).collect::<Vec<_>>(), vec![("brain", 6640), ("search", 300)]);
    // not allowed: for good before the bin refused; outside old_models; the model in use
    assert!(desk.free("brain-1765065600", true).is_err());
    assert!(desk.free("../models/brain", false).is_err());
    assert!(desk.free("..", false).is_err());
    // too big: nothing deleted, then the second ask deletes it
    assert_eq!(desk.free("brain-1765065600", false).unwrap(), Freed::TooBig { bytes: 6640, why: "too big for the Recycle Bin (6640 > 5000)".into() });
    assert!(old.join("brain-1765065600/brain-Q2_0.gguf").is_file());
    assert_eq!(desk.free("brain-1765065600", true).unwrap(), Freed::Deleted { bytes: 6640 });
    assert_eq!(desk.free("search-1765152000", false).unwrap(), Freed::Recycled { bytes: 300 });
    assert_eq!(desk.view().bytes, 0);
    assert_eq!(dir_bytes(&models), 8450, "the model in use is never touched");
    assert_eq!(*binned.lock().unwrap(), vec!["search-1765152000".to_string()]);
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn no_old_models_folder_means_no_line() {
    let root = tmp("none");
    assert_eq!(view(&root.join("old_models")).bytes, 0);
    assert!(view(&root.join("old_models")).copies.is_empty());
    std::fs::remove_dir_all(&root).ok();
}

#[cfg(unix)]
#[test]
fn a_link_inside_old_models_is_not_followed() {
    let root = tmp("link");
    let (old, models) = (root.join("old_models"), root.join("models"));
    write(&models.join("brain/a.gguf"), 100);
    std::fs::create_dir_all(&old).unwrap();
    std::os::unix::fs::symlink(&models, old.join("brain-1765065600")).unwrap();
    assert!(inside(&old, "brain-1765065600").is_err());
    assert!(view(&old).copies.is_empty());
    std::fs::remove_dir_all(&root).ok();
}

/// One random case; returns (shape, Ok or the broken rule).
fn one(seed: u64, hard: bool) -> (String, Result<(), String>) {
    let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let root = tmp(&format!("g{seed}"));
    let (old, models, store, outside) = (root.join("old_models"), root.join("models"), root.join("bin"), root.join("Ali's files"));
    std::fs::create_dir_all(&store).unwrap();
    write(&models.join("brain/brain-IQ3_S.gguf"), 500 + r.below(500) as usize);
    write(&outside.join("lift plan.xlsx"), 77);
    let ids = ["brain", "search", "whisper-large-v3", "jais-asr", "نموذج قديم", "gemma 3", "qwen3-asr-1.7b"];
    let n = r.below(5) as usize;
    let mut made: Vec<String> = vec![];
    let mut styles: Vec<String> = vec![];
    for k in 0..n {
        let id = *r.pick(&ids);
        let stamp = 1_700_000_000 + r.below(90_000_000);
        let style = r.below(4);
        let mut name = match style { 0 => format!("{id}-{stamp}-{}", 2 + r.below(3)), 1 if hard => format!("{id} copy {k}"), _ => format!("{id}-{stamp}") };
        styles.push(format!("{}{}", ["k", "plain", "st", "st"][style as usize], if id.is_ascii() { "" } else { "ar" }));
        if made.contains(&name) { name = format!("{name}-{k}"); }
        let files = 1 + r.below(3);
        for f in 0..files {
            let deep = if r.below(3) == 0 { format!("sub {f}/") } else { String::new() };
            write(&old.join(&name).join(format!("{deep}part{f}.gguf")), 1 + r.below(4000) as usize);
        }
        if hard && r.below(4) == 0 { std::fs::create_dir_all(old.join(&name).join("empty")).unwrap(); }
        made.push(name);
    }
    if hard && r.below(3) == 0 { write(&old.join("stray file.txt"), 9); }
    let room = *r.pick(&[0u64, 1000, 3000, 50_000]);
    let late = r.below(5) == 0;
    let binned = Arc::new(Mutex::new(vec![]));
    let desk = OldCopies::new(old.clone(), Box::new(TestBin { room, late_error: late, binned: binned.clone(), store }));
    let before_models = dir_bytes(&models);
    let before_outside = dir_bytes(&outside);
    let mut refused: HashSet<String> = HashSet::new();
    let mut alive: BTreeMap<String, u64> = made.iter().map(|m| (m.clone(), dir_bytes(&old.join(m)))).collect();
    let mut kinds = vec![];
    let res = (|| -> Result<(), String> {
        let v = desk.view();
        if v.bytes != alive.values().sum::<u64>() { return Err(format!("view {} != {}", v.bytes, alive.values().sum::<u64>())); }
        if v.copies.len() != alive.len() { return Err("a copy is missing from the list".into()); }
        for _ in 0..(1 + r.below(6)) {
            let bad = ["..", ".", "", "../models/brain", "../models", "brain/../../models", "/etc", "C:\\Windows", "stray file.txt", "..\\models", "a\0b", "../Ali's files"];
            let (name, evil) = if alive.is_empty() || (hard && r.below(3) == 0) { (r.pick(&bad).to_string(), true) } else {
                let keys: Vec<&String> = alive.keys().collect();
                ((*r.pick(&keys)).clone(), false)
            };
            let for_good = r.below(3) == 0;
            let out = desk.free(&name, for_good);
            kinds.push(if evil { format!("evil{}", bad.iter().position(|b| *b == name).unwrap_or(99) % 4) } else {
                match &out { Ok(Freed::Recycled { .. }) => "rec".into(), Ok(Freed::TooBig { .. }) => "big".into(), Ok(Freed::Deleted { .. }) => "del".into(), Err(_) => "first".into() }
            });
            if evil {
                if out.is_ok() { return Err(format!("touched {name:?}")); }
                continue;
            }
            let size = alive[&name];
            match (for_good, out) {
                (true, Err(_)) if !refused.contains(&name) => {}
                (true, Ok(Freed::Deleted { bytes })) if refused.contains(&name) && bytes == size => { alive.remove(&name); refused.remove(&name); }
                (false, Ok(Freed::Recycled { bytes })) if size <= room && bytes == size => { alive.remove(&name); refused.remove(&name); }
                (false, Ok(Freed::TooBig { bytes, .. })) if size > room && bytes == size => { refused.insert(name.clone()); }
                (g, o) => return Err(format!("{name} for_good={g} size={size} room={room} refused={} → {o:?}", refused.contains(&name))),
            }
            if old.join(&name).exists() != alive.contains_key(&name) { return Err(format!("{name}: on disk ≠ expected")); }
        }
        let v = desk.view();
        if v.bytes != alive.values().sum::<u64>() { return Err("sizes don't add up after".into()); }
        if dir_bytes(&models) != before_models { return Err("the model in use was touched".into()); }
        if dir_bytes(&outside) != before_outside { return Err("Ali's files were touched".into()); }
        let b = binned.lock().unwrap();
        if b.iter().any(|x| alive.contains_key(x)) { return Err("binned but still listed".into()); }
        Ok(())
    })();
    std::fs::remove_dir_all(&root).ok();
    styles.sort();
    styles.dedup();
    let shape = format!("n{n} room{room} late{late} {} | {}", styles.join(","), kinds.join(","));
    (shape, res)
}

fn run(n: u64, seed: u64) -> (u64, usize) {
    let mut wrong = 0;
    let mut shapes = HashSet::new();
    for i in 0..n {
        let (shape, res) = one(seed + i, i % 2 == 1);
        shapes.insert(shape);
        if let Err(e) = res { if wrong < 5 { eprintln!("case {}: {e}", seed + i); } wrong += 1; }
    }
    (wrong, shapes.len())
}

#[test]
fn generated_folders_and_presses() {
    let n: u64 = std::env::var("OC_N").ok().and_then(|v| v.parse().ok()).unwrap_or(2500);
    let seed: u64 = std::env::var("OC_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(5150);
    let (wrong, shapes) = run(n, seed);
    println!("old copies: {n} cases, seed {seed}: {wrong} wrong, {shapes} shapes ({} %)", shapes as u64 * 100 / n);
    assert_eq!(wrong, 0);
    assert!(shapes as u64 * 100 / n >= 60, "too few different shapes: {shapes}");
}
