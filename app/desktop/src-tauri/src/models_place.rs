//! IN3 (Ali 2026-12-10, "do what's best" on the installer page): which drive holds the AI models (114.6 GB).
//! The choice is saved in the app's own folder (`models_place.json`) and used from the next start; the app restarts
//! itself at once. Allowed only before any model has a single byte on disk: moving 100+ GB later is never done.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const FILE: &str = "models_place.json";

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Drive { pub root: String, pub free_mb: Option<u64>, pub room: bool, pub current: bool }

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Places { pub current: String, pub need_mb: u64, pub drives: Vec<Drive>, pub can_change: bool, pub why: String }

#[derive(Serialize, Deserialize)]
struct Saved { dir: String }

/// The models folder on a drive: `<drive>\SuperApp\models` (the app's own folder, never Ali's files).
pub fn dir_on(root: &Path) -> PathBuf { root.join("SuperApp").join("models") }

/// The saved choice, if any, and only if it still looks like `<drive>\SuperApp\models`.
pub fn load(data: &Path) -> Option<PathBuf> {
    let s: Saved = serde_json::from_slice(&std::fs::read(data.join(FILE)).ok()?).ok()?;
    let p = PathBuf::from(s.dir);
    (p.is_absolute() && p.ends_with(Path::new("SuperApp").join("models"))).then_some(p)
}

/// Which drive the current folder is on (the longest listed root that starts it).
fn on_drive<'a>(current: &Path, roots: &'a [(PathBuf, Option<u64>)]) -> Option<&'a PathBuf> {
    roots.iter().map(|(r, _)| r).filter(|r| current.starts_with(r)).max_by_key(|r| r.as_os_str().len())
}

/// The screen's list. `has_bytes` = any model has anything on disk (finished, part-downloaded or loading).
pub fn places(current: &Path, need_mb: u64, roots: &[(PathBuf, Option<u64>)], has_bytes: bool) -> Places {
    let cur = on_drive(current, roots);
    let drives = roots.iter().map(|(r, f)| Drive {
        root: r.display().to_string(), free_mb: *f,
        // unknown free space is not "room": the wizard then says it can't tell, and the current drive stays
        room: f.is_some_and(|f| f >= need_mb), current: Some(r) == cur,
    }).collect::<Vec<_>>();
    let (can_change, why) = if has_bytes { (false, "has_models") }
        else if drives.iter().filter(|d| !d.current && d.room).count() == 0 { (false, "no_other") }
        else { (true, "") };
    Places { current: current.display().to_string(), need_mb, drives, can_change, why: why.into() }
}

/// Ali picked a drive: every rule checked here, before anything is written. Returns the new folder.
pub fn choose(data: &Path, root: &str, need_mb: u64, roots: &[(PathBuf, Option<u64>)], has_bytes: bool) -> Result<PathBuf, &'static str> {
    if has_bytes { return Err("has_models"); }
    let (r, free) = roots.iter().find(|(r, _)| r.display().to_string() == root).ok_or("bad_drive")?;
    if !free.is_some_and(|f| f >= need_mb) { return Err("no_room"); }
    let dir = dir_on(r);
    std::fs::create_dir_all(data).map_err(|_| "disk")?;
    let tmp = data.join(format!("{FILE}.part"));
    std::fs::write(&tmp, serde_json::to_vec(&Saved { dir: dir.display().to_string() }).map_err(|_| "disk")?).map_err(|_| "disk")?;
    std::fs::rename(&tmp, data.join(FILE)).map_err(|_| "disk")?;
    Ok(dir)
}
