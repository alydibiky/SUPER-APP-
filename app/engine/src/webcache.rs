//! Saved searches on this laptop (Ali's R6, 2026-12-04).
//!
//! Every web answer the search gets (result lists, pages, rates, weather) is saved in one folder on
//! this laptop, so the same question again is answered at once, and still works with no internet
//! ("may be old"). Nothing here is ever sent anywhere.
//!
//! How long a saved answer counts as fresh (code decides, by the kind of address):
//! - rates and weather: 1 hour (they change through the day);
//! - search result lists (DuckDuckGo, Yahoo, Mojeek, Wikipedia search): 1 day;
//! - pages and place names: 7 days.
//!
//! Older answers are used only when the internet fails, and then the turn is marked "stale".
//! "Search again now" (`refresh`) skips the saved copies and saves the new ones.
//! Only good answers (200, not a "robot" page) are saved. The folder is kept under a size limit
//! (oldest first out). "Move to trash" moves the whole folder into `trash/` (a backup), never erases.

use crate::freesearch::{is_blocked, mojeek_blocked, Got, Web};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const HOUR: u64 = 3_600;
pub const DAY: u64 = 24 * HOUR;
/// The folder is kept under this size: the oldest saved answers go first.
pub const MAX_BYTES: u64 = 200 * 1024 * 1024;

/// How long a saved answer from this address counts as fresh, in seconds.
pub fn fresh_for(url: &str) -> u64 {
    let host = url.split("://").nth(1).unwrap_or(url).split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
    if host == "open.er-api.com" || host == "api.open-meteo.com" { return HOUR; }
    let search_list = matches!(host.as_str(), "html.duckduckgo.com" | "lite.duckduckgo.com" | "search.yahoo.com" | "www.mojeek.com" | "mojeek.com")
        || (host.ends_with(".wikipedia.org") && url.contains("/w/api.php"));
    if search_list { DAY } else { 7 * DAY }
}

fn file_name(url: &str) -> String {
    let h = Sha256::digest(url.as_bytes());
    h.iter().take(16).map(|b| format!("{b:02x}")).collect::<String>() + ".json"
}

/// One saved answer as it sits on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    pub url: String,
    pub saved: u64,
    pub got: Got,
}

/// The folder of saved answers.
pub struct Cache {
    dir: PathBuf,
    lock: Mutex<()>,
}

impl Cache {
    pub fn open(dir: PathBuf) -> Self { Self { dir, lock: Mutex::new(()) } }
    pub fn dir(&self) -> &Path { &self.dir }

    pub fn load(&self, url: &str) -> Option<Saved> {
        let raw = std::fs::read_to_string(self.dir.join(file_name(url))).ok()?;
        let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
        // the address is checked too: two addresses sharing a name never mix
        if v.get("url")?.as_str()? != url { return None; }
        Some(Saved {
            url: url.to_string(),
            saved: v.get("saved")?.as_u64()?,
            got: Got {
                status: v.get("status")?.as_u64()? as u16,
                content_type: v.get("content_type")?.as_str()?.to_string(),
                body: v.get("body")?.as_str()?.to_string(),
            },
        })
    }

    /// Save a good answer (written to a temporary file first, then renamed: never half a file).
    pub fn store(&self, url: &str, got: &Got, now: u64) {
        if got.status != 200 || is_blocked(&got.body) || mojeek_blocked(&got.body) { return; }
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        if std::fs::create_dir_all(&self.dir).is_err() { return; }
        let v = serde_json::json!({ "url": url, "saved": now, "status": got.status, "content_type": got.content_type, "body": got.body });
        let name = file_name(url);
        let tmp = self.dir.join(format!("{name}.tmp"));
        if std::fs::write(&tmp, v.to_string()).is_ok() && std::fs::rename(&tmp, self.dir.join(&name)).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        self.trim(MAX_BYTES);
    }

    /// (saved answers, bytes on disk)
    pub fn size(&self) -> (usize, u64) {
        let Ok(rd) = std::fs::read_dir(&self.dir) else { return (0, 0) };
        rd.filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().ends_with(".json"))
            .fold((0, 0), |(n, b), e| (n + 1, b + e.metadata().map(|m| m.len()).unwrap_or(0)))
    }

    /// Keep the folder under `max` bytes, oldest files out first.
    pub fn trim(&self, max: u64) {
        let Ok(rd) = std::fs::read_dir(&self.dir) else { return };
        let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = rd.filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".json"))
            .filter_map(|e| { let m = e.metadata().ok()?; Some((m.modified().ok()?, m.len(), e.path())) }).collect();
        let mut total: u64 = files.iter().map(|f| f.1).sum();
        if total <= max { return; }
        files.sort_by_key(|f| f.0);
        for (_, len, p) in files {
            if total <= max { break; }
            if std::fs::remove_file(&p).is_ok() { total = total.saturating_sub(len); }
        }
    }

    /// Move every saved answer into `<trash>/saved-searches-<when>/` (a backup). The screen asks Ali first.
    pub fn move_to_trash(&self, trash: &Path, when: &str) -> std::io::Result<usize> {
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let (n, _) = self.size();
        if n == 0 { return Ok(0); }
        std::fs::create_dir_all(trash)?;
        let safe_when: String = when.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' }).collect();
        let mut to = trash.join(format!("saved-searches-{safe_when}"));
        let mut k = 1;
        while to.exists() { k += 1; to = trash.join(format!("saved-searches-{safe_when}-{k}")); }
        std::fs::rename(&self.dir, &to)?;
        Ok(n)
    }
}

/// What one turn got from the saved answers (for "saved 10:42 · 2 h ago" and the model's note).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Used {
    /// Answers taken from the saved copies.
    pub from_saved: usize,
    /// Answers fetched from the internet now.
    pub fetched: usize,
    /// The oldest saved copy used (unix seconds), if any.
    pub oldest: Option<u64>,
    /// A saved copy past its fresh time was used because the internet failed.
    pub stale: bool,
}

/// The web for one turn: saved copies first (when fresh), then the internet; if the internet fails,
/// any saved copy (marked stale). `refresh`: Ali pressed "Search again now".
pub struct Session<'a> {
    pub cache: &'a Cache,
    pub inner: &'a dyn Web,
    pub now: u64,
    pub refresh: bool,
    used: Mutex<Used>,
}

impl<'a> Session<'a> {
    pub fn new(cache: &'a Cache, inner: &'a dyn Web, now: u64, refresh: bool) -> Self {
        Self { cache, inner, now, refresh, used: Mutex::new(Used::default()) }
    }
    pub fn used(&self) -> Used { self.used.lock().unwrap_or_else(|e| e.into_inner()).clone() }
    fn note_saved(&self, s: &Saved, stale: bool) {
        let mut u = self.used.lock().unwrap_or_else(|e| e.into_inner());
        u.from_saved += 1;
        u.oldest = Some(u.oldest.map_or(s.saved, |o| o.min(s.saved)));
        u.stale |= stale;
    }
}

impl Web for Session<'_> {
    fn get(&self, url: &str) -> Result<Got, String> {
        let saved = self.cache.load(url);
        if !self.refresh {
            if let Some(s) = &saved {
                // a copy "from the future" (the clock was changed) is not trusted as fresh
                if s.saved <= self.now && self.now - s.saved < fresh_for(url) {
                    self.note_saved(s, false);
                    return Ok(s.got.clone());
                }
            }
        }
        match self.inner.get(url) {
            Ok(g) => {
                self.cache.store(url, &g, self.now);
                self.used.lock().unwrap_or_else(|e| e.into_inner()).fetched += 1;
                Ok(g)
            }
            Err(e) => match saved {
                // no internet: an older copy is better than nothing, and the turn says "may be old"
                Some(s) => { self.note_saved(&s, true); Ok(s.got) }
                None => Err(e),
            },
        }
    }
}
