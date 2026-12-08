//! Older model copies kept aside (Ali's F1, U6–U9, 2026-12-08). When a model gets a new version, the old files
//! go to `old_models/<id>-<stamp>/` (`superapp_engine::catalog::set_aside`), never deleted. This desk lists
//! them for the line at the bottom of the Models screen and frees one when Ali asks:
//! - first always to the Recycle Bin (he can get it back);
//! - if Windows refuses (too big for the bin), nothing is deleted: the screen asks a second time, and only then
//!   `for_good` deletes, and only for a folder Windows already refused in this run of the app.
//!
//! Only a folder directly inside `old_models` can be touched, so the model in use (in `models`) never is.
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// One copy kept aside: its folder name, the model it was, when it was set aside (seconds since 1970, 0 when
/// the name has no stamp) and its size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Copy { pub folder: String, pub model: String, pub set_aside: u64, pub bytes: u64 }

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct View { pub copies: Vec<Copy>, pub bytes: u64 }

/// What happened when Ali pressed "Move to Recycle Bin" (or, after a refusal, "Delete for good").
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "done", rename_all = "snake_case")]
pub enum Freed {
    Recycled { bytes: u64 },
    /// Windows would not take it into the Recycle Bin; nothing was deleted. `why` is Windows' own reason.
    TooBig { bytes: u64, why: String },
    Deleted { bytes: u64 },
}

/// The Recycle Bin (Windows' own in the app; tests bring their own).
pub trait Bin: Send + Sync {
    fn recycle(&self, path: &Path) -> Result<(), String>;
}

/// The system's Recycle Bin through the `trash` crate (MIT). On Windows it asks with "no UI + allow undo + warn
/// before destroying": an item too big for the bin is skipped and reported, never destroyed silently.
pub struct SystemBin;
impl Bin for SystemBin {
    fn recycle(&self, path: &Path) -> Result<(), String> {
        trash::delete(path).map_err(|e| e.to_string())
    }
}

fn size_of(p: &Path) -> u64 {
    match std::fs::symlink_metadata(p) {
        Ok(m) if m.is_dir() => std::fs::read_dir(p).map(|rd| rd.flatten().map(|e| size_of(&e.path())).sum()).unwrap_or(0),
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

/// `<id>-<stamp>` or `<id>-<stamp>-<k>` (as `catalog::set_aside` names them) → (id, stamp). Anything else: the
/// whole name and 0 (still listed, so no space is ever hidden from Ali).
pub fn read_name(name: &str) -> (String, u64) {
    let stamp = |s: &str| s.len() >= 9 && s.len() <= 11 && s.bytes().all(|b| b.is_ascii_digit());
    let parts: Vec<&str> = name.split('-').collect();
    let n = parts.len();
    if n >= 2 && stamp(parts[n - 1]) && !parts[..n - 1].join("-").is_empty() {
        return (parts[..n - 1].join("-"), parts[n - 1].parse().unwrap_or(0));
    }
    if n >= 3 && stamp(parts[n - 2]) && parts[n - 1].len() <= 3 && parts[n - 1].bytes().all(|b| b.is_ascii_digit()) && !parts[..n - 2].join("-").is_empty() {
        return (parts[..n - 2].join("-"), parts[n - 2].parse().unwrap_or(0));
    }
    (name.to_string(), 0)
}

/// Every copy in `old` (folders only; a stray file or a link is not a kept copy), oldest first.
pub fn view(old: &Path) -> View {
    let mut copies: Vec<Copy> = std::fs::read_dir(old).map(|rd| {
        rd.flatten().filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false)).map(|e| {
            let folder = e.file_name().to_string_lossy().to_string();
            let (model, set_aside) = read_name(&folder);
            Copy { bytes: size_of(&e.path()), folder, model, set_aside }
        }).collect()
    }).unwrap_or_default();
    copies.sort_by(|a, b| (a.set_aside, &a.folder).cmp(&(b.set_aside, &b.folder)));
    let bytes = copies.iter().map(|c| c.bytes).sum();
    View { copies, bytes }
}

/// The folder `name` inside `old`, only if it is one plain name of a real folder there (not a link, not `..`,
/// no slashes): the one rule that keeps every other file on the PC out of reach.
pub fn inside(old: &Path, name: &str) -> Result<PathBuf, String> {
    let plain = !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', ':', '\0']);
    if !plain { return Err("not a kept copy".into()); }
    let p = old.join(name);
    match std::fs::symlink_metadata(&p) {
        Ok(m) if m.is_dir() => {}
        _ => return Err("not a kept copy".into()),
    }
    let (a, b) = (p.canonicalize().map_err(|e| e.to_string())?, old.canonicalize().map_err(|e| e.to_string())?);
    if a.parent() != Some(b.as_path()) { return Err("not a kept copy".into()); }
    Ok(p)
}

pub struct OldCopies {
    pub old: PathBuf,
    bin: Box<dyn Bin>,
    /// Folders Windows refused to take into the bin in this run: only these may be deleted for good.
    refused: Mutex<HashSet<String>>,
}

impl OldCopies {
    pub fn new(old: PathBuf, bin: Box<dyn Bin>) -> Self { OldCopies { old, bin, refused: Mutex::new(HashSet::new()) } }

    pub fn view(&self) -> View { view(&self.old) }

    pub fn free(&self, name: &str, for_good: bool) -> Result<Freed, String> {
        let p = inside(&self.old, name)?;
        let bytes = size_of(&p);
        let mut refused = self.refused.lock().unwrap_or_else(|e| e.into_inner());
        if for_good {
            // the second ask: only after Windows itself said no to the Recycle Bin for this very folder
            if !refused.contains(name) { return Err("first move it to the Recycle Bin".into()); }
            std::fs::remove_dir_all(&p).map_err(|e| e.to_string())?;
            refused.remove(name);
            return Ok(Freed::Deleted { bytes });
        }
        let r = self.bin.recycle(&p);
        if std::fs::symlink_metadata(&p).is_err() {
            // gone from old_models: it is in the bin (an "error" after the move is only a late report)
            refused.remove(name);
            return Ok(Freed::Recycled { bytes });
        }
        let why = r.err().unwrap_or_else(|| "Windows skipped it".into());
        refused.insert(name.to_string());
        Ok(Freed::TooBig { bytes, why })
    }
}
