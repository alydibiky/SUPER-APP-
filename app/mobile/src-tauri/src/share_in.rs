//! "Share › Super App" (helper Task 26): what the Android share activity left in the inbox folder, and putting
//! what Ali confirms into the SAME waiting list as "+ Pick a file" (`PhoneCore::add_file`) and the photo sheet
//! (`PhoneCore::add_photos`): no copy of their rules here. The limits are phone_side's own (MAX_FILE, MAX_PHOTOS).
//!
//! The inbox (written by share-in/android/…/ShareInActivity.kt):
//!   <stamp>-<k>.bin  + <stamp>-<k>.json {"name","mime","bytes","too_big"}  (.json written last = item complete)
//!   <stamp>-more.json {"skipped": n}   when more than 60 items were shared at once
//!   <stamp>-<k>.part  a copy that never finished (removed after an hour)
//! Ali's original files in WhatsApp / Gallery / Files are never touched: only these copies are read and removed.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use superapp_phonelink::phone_side::{PhoneCore, MAX_FILE, MAX_PHOTOS};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shared {
    /// "<stamp>-<k>": the only form an id may have (so a command can never reach outside the inbox).
    pub id: String,
    /// The name as the other app gave it (the core cleans it when the item is added).
    pub name: String,
    pub mime: String,
    pub bytes: u64,
    /// "photo" | "pdf" | "file"
    pub kind: &'static str,
    /// None = ready; "too_big" | "empty" | "missing" (the .bin is gone) | "unreadable" (bad .json)
    pub problem: Option<&'static str>,
}

/// A valid inbox id: digits, '-', digits (e.g. "1733750400000-3").
pub fn valid_id(id: &str) -> bool {
    let Some((a, b)) = id.split_once('-') else { return false };
    (1..=20).contains(&a.len()) && (1..=3).contains(&b.len()) && a.bytes().all(|c| c.is_ascii_digit()) && b.bytes().all(|c| c.is_ascii_digit())
}

/// Photo, PDF or other, from the type Android gave and, if that is missing, the name's ending.
pub fn kind_of(mime: &str, name: &str) -> &'static str {
    let m = mime.trim().to_ascii_lowercase();
    let ext = Path::new(name.trim()).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if m.starts_with("image/") || (m.is_empty() && ["jpg", "jpeg", "png", "heic", "heif", "webp", "gif"].contains(&ext.as_str())) {
        "photo"
    } else if m == "application/pdf" || (m.is_empty() || m == "application/octet-stream") && ext == "pdf" {
        "pdf"
    } else {
        "file"
    }
}

fn meta_path(dir: &Path, id: &str) -> PathBuf { dir.join(format!("{id}.json")) }
fn bin_path(dir: &Path, id: &str) -> PathBuf { dir.join(format!("{id}.bin")) }

/// What waits in the inbox, oldest first, and how many items Android had to leave out (over 60 at once).
pub fn list(dir: &Path) -> (Vec<Shared>, u64) {
    let mut out = vec![];
    let mut skipped = 0;
    let Ok(rd) = std::fs::read_dir(dir) else { return (out, 0) };
    for e in rd.flatten() {
        let f = e.file_name().to_string_lossy().to_string();
        let Some(id) = f.strip_suffix(".json") else { continue };
        let meta: Option<Value> = std::fs::read(e.path()).ok().and_then(|b| serde_json::from_slice(&b).ok());
        if let Some(stamp) = id.strip_suffix("-more") {
            if stamp.bytes().all(|c| c.is_ascii_digit()) {
                skipped += meta.as_ref().and_then(|m| m["skipped"].as_u64()).unwrap_or(0);
            }
            continue;
        }
        if !valid_id(id) { continue; }
        let Some(m) = meta.filter(|m| m.is_object()) else {
            out.push(Shared { id: id.into(), name: String::new(), mime: String::new(), bytes: 0, kind: "file", problem: Some("unreadable") });
            continue;
        };
        let name = m["name"].as_str().unwrap_or("").to_string();
        let mime = m["mime"].as_str().unwrap_or("").to_string();
        let too_big = m["too_big"].as_bool().unwrap_or(false);
        let on_disk = std::fs::metadata(bin_path(dir, id)).ok().map(|x| x.len());
        let bytes = on_disk.unwrap_or_else(|| m["bytes"].as_u64().unwrap_or(0));
        let problem = if too_big || bytes > MAX_FILE as u64 { Some("too_big") }
            else if on_disk.is_none() { Some("missing") }
            else if bytes == 0 { Some("empty") }
            else { None };
        out.push(Shared { id: id.into(), kind: kind_of(&mime, &name), name, mime, bytes, problem });
    }
    out.sort_by(|a, b| {
        let k = |s: &str| s.split_once('-').map(|(x, y)| (x.parse::<u128>().unwrap_or(0), y.parse::<u32>().unwrap_or(0))).unwrap_or((0, 0));
        k(&a.id).cmp(&k(&b.id))
    });
    (out, skipped)
}

/// Remove items (after they were added, or when Ali says "Don't add"). Only valid ids, only inside the inbox.
pub fn remove(dir: &Path, ids: &[String]) {
    for id in ids.iter().filter(|i| valid_id(i)) {
        let _ = std::fs::remove_file(bin_path(dir, id));
        let _ = std::fs::remove_file(meta_path(dir, id));
    }
}

/// Forget the "more than 60" notes and copies that never finished (older than an hour).
pub fn sweep(dir: &Path, now: std::time::SystemTime) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let f = e.file_name().to_string_lossy().to_string();
        let old = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| now.duration_since(t).ok()).is_some_and(|d| d.as_secs() > 3600);
        if (f.ends_with(".part") && old) || f.ends_with("-more.json") {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Put the chosen items into the waiting list. Photos go as ONE batch with the site and the choice (like the photo
/// sheet); PDFs and other files go one by one (like "+ Pick a file"). Everything is checked BEFORE anything is
/// added, so a refusal adds nothing. Added items leave the inbox; refused ones stay so Ali can try again.
pub fn take(dir: &Path, core: &mut PhoneCore, ids: &[String], site: &str, choice: &str, now: u64) -> Result<Vec<String>, &'static str> { take_to(dir, core, ids, site, choice, "", now) }
/// SH2: the same, with where the files go (`dest`: "" = not asked, the laptop keeps them in Phone/Files).
pub fn take_to(dir: &Path, core: &mut PhoneCore, ids: &[String], site: &str, choice: &str, dest: &str, now: u64) -> Result<Vec<String>, &'static str> {
    if ids.is_empty() { return Err("empty"); }
    if ids.iter().any(|i| !valid_id(i)) { return Err("bad_id"); }
    let mut seen = std::collections::HashSet::new();
    if !ids.iter().all(|i| seen.insert(i)) { return Err("bad_id"); }
    let (all, _) = list(dir);
    let mut photos: Vec<(String, Vec<u8>)> = vec![];
    let mut files: Vec<(String, Vec<u8>)> = vec![];
    for id in ids {
        let s = all.iter().find(|s| &s.id == id).ok_or("not_found")?;
        if let Some(p) = s.problem { return Err(p); }
        let bytes = std::fs::read(bin_path(dir, id)).map_err(|_| "missing")?;
        if bytes.is_empty() { return Err("empty"); }
        if bytes.len() > MAX_FILE { return Err("too_big"); }
        if s.kind == "photo" { photos.push((s.name.clone(), bytes)); } else { files.push((s.name.clone(), bytes)); }
    }
    if photos.len() > MAX_PHOTOS as usize { return Err("too_many"); }
    let mut out = vec![];
    if !photos.is_empty() {
        out.extend(core.add_photos(&photos, site, choice, now)?);
    }
    for (name, bytes) in &files {
        out.push(core.add_file_to(name, bytes, dest, now)?);
    }
    remove(dir, ids);
    Ok(out)
}

/// The list as the phone screen wants it.
pub fn to_json(items: &[Shared], skipped: u64) -> Value {
    json!({ "skipped": skipped, "items": items.iter().map(|s| json!({ "id": s.id, "name": s.name, "kind": s.kind, "bytes": s.bytes, "problem": s.problem })).collect::<Vec<_>>() })
}
