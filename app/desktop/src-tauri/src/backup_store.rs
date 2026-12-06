//! Automatic backups (Phase 1 item 7, FULL_PLAN "What happened" + backups). The engine under the
//! Backups card; how it looks waits for Ali's pick on the Phase 1 options page (A1–A4).
//!
//! Exact parts by code (tested in tests/backup_store.rs):
//! - what is backed up: Ali's own data only — chats, settings, memory, skills, and his Templates
//!   folder. Never the models (tens of GB, downloaded again), the web cache, the code box or logs;
//! - one .zip per backup, written to `<name>.zip.tmp` then renamed (a half-written backup is never
//!   listed), never replacing another backup; a `manifest.json` inside lists every file with its
//!   SHA-256, so a damaged backup is found before anything is restored;
//! - restore: first a backup of *now* ("before_restore"), then the zip is checked whole, unpacked to
//!   a staging folder, and each part is swapped in; the replaced parts are kept in `.restore_old`
//!   until the next restore, so even a restore can be undone by hand;
//! - zip entries are only accepted under the known parts (no `../`, no absolute paths);
//! - `prune` keeps the newest backup of each of the last 14 days and of each of the 8 weeks
//!   before that; it only *chooses*, the caller decides (it runs only after Ali's pick).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// The folders under the app's data folder that hold Ali's own data.
pub const PARTS: &[&str] = &["chats", "settings", "memory", "skills", "corrections", "assistants", "brand", "strength"];
/// A single file bigger than this is left out (and named in the manifest), so a stray huge file can't fill the disk.
pub const MAX_FILE: u64 = 200 * 1024 * 1024;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct FileEntry { pub path: String, pub size: u64, pub sha256: String }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct Manifest {
    pub version: u32,
    pub made_ms: u64,
    /// daily | now (Ali tapped Back up now) | before_update | before_restore
    pub why: String,
    pub chats: usize,
    pub facts: usize,
    pub skills: usize,
    pub templates: usize,
    pub files: Vec<FileEntry>,
    /// Files left out because they were bigger than MAX_FILE.
    pub skipped: Vec<String>,
}

/// One backup as the screen lists it.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct BackupInfo { pub name: String, pub bytes: u64, pub manifest: Manifest }

#[derive(Debug, PartialEq, Eq)]
pub enum BackupError {
    Disk(String),
    NotFound,
    /// The zip or its manifest is damaged, or a file doesn't match its SHA-256: nothing was restored.
    Damaged(String),
    /// A path in the zip tried to leave its folder: nothing was restored.
    Unsafe(String),
}

/// One file read from a backup: its path in the zip and its bytes.
type ZipFile = (String, Vec<u8>);

pub struct Backups {
    /// The app's data folder (holds chats/, settings/, memory/, skills/ …).
    pub data: PathBuf,
    /// Documents/Super App/Templates (backed up as templates/…).
    pub templates: PathBuf,
    /// Where the .zip files go (Documents/Super App/Backups).
    pub dir: PathBuf,
}

fn disk(e: impl std::fmt::Display) -> BackupError { BackupError::Disk(e.to_string()) }
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

/// Every regular file under `root` (no links followed), as (relative path with /, full path).
fn walk(root: &Path) -> Vec<(String, PathBuf)> {
    let mut out = vec![];
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            let p = e.path();
            if ft.is_dir() { stack.push(p); } else if ft.is_file() {
                if let Ok(rel) = p.strip_prefix(root) { out.push((rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"), p)); }
            }
        }
    }
    out.sort();
    out
}

/// "chats/…" → the data folder, "templates/…" → Templates. None = not a path we accept.
fn target(rel: &str) -> Option<(&'static str, &str)> {
    let (head, rest) = rel.split_once('/')?;
    if rest.is_empty() || rest.split('/').any(|s| s.is_empty() || s == "." || s == ".." || s.contains(':') || s.contains('\\')) { return None; }
    let part = PARTS.iter().chain(std::iter::once(&"templates")).find(|p| **p == head)?;
    Some((part, rest))
}

impl Backups {
    fn part_dir(&self, part: &str) -> PathBuf { if part == "templates" { self.templates.clone() } else { self.data.join(part) } }

    /// Make one backup. `label` is the local time for the file name, e.g. "2026-12-05 0915".
    pub fn make(&self, why: &str, now_ms: u64, label: &str) -> Result<BackupInfo, BackupError> {
        std::fs::create_dir_all(&self.dir).map_err(disk)?;
        let mut m = Manifest { version: 1, made_ms: now_ms, why: why.into(), ..Default::default() };
        let mut list = vec![];
        for part in PARTS.iter().copied().chain(std::iter::once("templates")) {
            for (rel, full) in walk(&self.part_dir(part)) {
                let name = format!("{part}/{rel}");
                let size = std::fs::metadata(&full).map(|x| x.len()).unwrap_or(0);
                if size > MAX_FILE { m.skipped.push(name); continue; }
                list.push((name, full));
            }
        }
        let tmp = self.dir.join(format!(".making-{now_ms}.zip.tmp"));
        let made = (|| -> Result<(), BackupError> {
            let f = std::fs::File::create(&tmp).map_err(disk)?;
            let mut w = zip::ZipWriter::new(f);
            let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            for (name, full) in &list {
                let bytes = match std::fs::read(full) { Ok(b) => b, Err(_) => continue }; // a file deleted meanwhile
                m.files.push(FileEntry { path: name.clone(), size: bytes.len() as u64, sha256: hex(&Sha256::digest(&bytes)) });
                w.start_file(name.as_str(), opt).map_err(disk)?;
                w.write_all(&bytes).map_err(disk)?;
            }
            m.chats = m.files.iter().filter(|f| f.path.starts_with("chats/") && f.path.ends_with(".json")).count();
            m.skills = m.files.iter().filter(|f| f.path.starts_with("skills/") && f.path.ends_with("/SKILL.md")).count();
            m.templates = m.files.iter().filter(|f| f.path.starts_with("templates/")).count();
            m.facts = list.iter().find(|(n, _)| n == "memory/memory.json").and_then(|(_, p)| std::fs::read(p).ok())
                .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).and_then(|v| v["facts"].as_array().map(|a| a.len())).unwrap_or(0);
            w.start_file("manifest.json", opt).map_err(disk)?;
            w.write_all(&serde_json::to_vec_pretty(&m).map_err(disk)?).map_err(disk)?;
            w.finish().map_err(disk)?.sync_all().map_err(disk)?;
            Ok(())
        })();
        if let Err(e) = made { let _ = std::fs::remove_file(&tmp); return Err(e); }
        // never replace another backup: "(2)", "(3)" … checked at the moment of naming
        let clean: String = label.chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { '-' }).collect();
        let mut k = 1;
        loop {
            let name = if k == 1 { format!("Super App backup {clean}.zip") } else { format!("Super App backup {clean} ({k}).zip") };
            let dest = self.dir.join(&name);
            if !dest.exists() {
                std::fs::rename(&tmp, &dest).map_err(|e| { let _ = std::fs::remove_file(&tmp); disk(e) })?;
                let bytes = std::fs::metadata(&dest).map(|x| x.len()).unwrap_or(0);
                return Ok(BackupInfo { name, bytes, manifest: m });
            }
            k += 1;
        }
    }

    /// Read and check a backup whole: every file's SHA-256 against the manifest, every path safe.
    fn open_checked(&self, name: &str) -> Result<(Manifest, Vec<ZipFile>), BackupError> {
        if name.contains('/') || name.contains('\\') || name.contains("..") || !name.ends_with(".zip") { return Err(BackupError::NotFound); }
        let bytes = std::fs::read(self.dir.join(name)).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { BackupError::NotFound } else { disk(e) })?;
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| BackupError::Damaged(e.to_string()))?;
        let mut man: Option<Manifest> = None;
        let mut files = vec![];
        for i in 0..z.len() {
            let mut f = z.by_index(i).map_err(|e| BackupError::Damaged(e.to_string()))?;
            if f.is_dir() { continue; }
            let n = f.name().map_err(|e| BackupError::Damaged(e.to_string()))?.to_string();
            let mut b = vec![];
            f.by_ref().take(MAX_FILE + 1).read_to_end(&mut b).map_err(|e| BackupError::Damaged(e.to_string()))?;
            if n == "manifest.json" { man = Some(serde_json::from_slice(&b).map_err(|e| BackupError::Damaged(e.to_string()))?); continue; }
            if target(&n).is_none() { return Err(BackupError::Unsafe(n)); }
            files.push((n, b));
        }
        let man = man.ok_or_else(|| BackupError::Damaged("no manifest".into()))?;
        if man.files.len() != files.len() { return Err(BackupError::Damaged("file count".into())); }
        for (n, b) in &files {
            let e = man.files.iter().find(|e| &e.path == n).ok_or_else(|| BackupError::Damaged(format!("not in manifest: {n}")))?;
            if e.sha256 != hex(&Sha256::digest(b)) { return Err(BackupError::Damaged(format!("changed: {n}"))); }
        }
        Ok((man, files))
    }

    /// Backups, newest first (damaged or half-written ones are left out of the list).
    pub fn list(&self) -> Vec<BackupInfo> {
        let mut v: Vec<BackupInfo> = std::fs::read_dir(&self.dir).into_iter().flatten().flatten()
            .filter_map(|e| { let name = e.file_name().to_string_lossy().into_owned(); if !name.starts_with("Super App backup ") || !name.ends_with(".zip") { return None; }
                let bytes = e.metadata().ok()?.len();
                let f = std::fs::File::open(e.path()).ok()?;
                let mut z = zip::ZipArchive::new(f).ok()?;
                let mut s = String::new();
                z.by_name("manifest.json").ok()?.read_to_string(&mut s).ok()?;
                Some(BackupInfo { name, bytes, manifest: serde_json::from_str(&s).ok()? }) })
            .collect();
        v.sort_by(|a, b| b.manifest.made_ms.cmp(&a.manifest.made_ms).then(b.name.cmp(&a.name)));
        v
    }

    /// Put a backup back. A backup of now is made first; its name is returned (so Ali can go back).
    pub fn restore(&self, name: &str, now_ms: u64, label: &str) -> Result<String, BackupError> {
        let (_, files) = self.open_checked(name)?; // checked whole before anything changes
        let before = self.make("before_restore", now_ms, label)?;
        let stage = self.data.join(".restore_new");
        let old = self.data.join(".restore_old");
        let _ = std::fs::remove_dir_all(&stage);
        for (n, b) in &files {
            let (part, rest) = target(n).ok_or_else(|| BackupError::Unsafe(n.clone()))?;
            let p = stage.join(part).join(rest);
            if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(disk)?; }
            std::fs::write(&p, b).map_err(disk)?;
        }
        let _ = std::fs::remove_dir_all(&old);
        std::fs::create_dir_all(&old).map_err(disk)?;
        // swap each part; on a failure the parts already swapped are put back
        let mut done: Vec<&str> = vec![];
        for part in PARTS.iter().copied().chain(std::iter::once("templates")) {
            let live = self.part_dir(part);
            let res = (|| -> std::io::Result<()> {
                if live.exists() { std::fs::rename(&live, old.join(part))?; }
                let new = stage.join(part);
                if new.exists() { if let Some(d) = live.parent() { std::fs::create_dir_all(d)?; } std::fs::rename(&new, &live)?; } else { std::fs::create_dir_all(&live)?; }
                Ok(())
            })();
            if let Err(e) = res {
                for p in done.iter().rev().chain(std::iter::once(&part)) {
                    let live = self.part_dir(p);
                    if old.join(p).exists() { let _ = std::fs::remove_dir_all(&live); let _ = std::fs::rename(old.join(p), &live); }
                }
                return Err(disk(e));
            }
            done.push(part);
        }
        let _ = std::fs::remove_dir_all(&stage);
        Ok(before.name)
    }
}

/// Which backups to keep: the newest of each of the last `days` days, then the newest of each of
/// the `weeks` weeks before those. `day_of(ms)` gives a backup's local day number (days since 1970).
/// Returns the names to delete (the caller asks or follows Ali's chosen rule).
pub fn prune(list: &[BackupInfo], days: usize, weeks: usize, day_of: &dyn Fn(u64) -> i64) -> Vec<String> {
    let mut v: Vec<&BackupInfo> = list.iter().collect();
    v.sort_by(|a, b| b.manifest.made_ms.cmp(&a.manifest.made_ms).then(b.name.cmp(&a.name)));
    let (mut seen_days, mut seen_weeks, mut drop) = (vec![], vec![], vec![]);
    for b in v {
        let d = day_of(b.manifest.made_ms);
        let w = d.div_euclid(7);
        if seen_days.len() < days {
            if !seen_days.contains(&d) { seen_days.push(d); continue; }
        } else if !seen_days.contains(&d) && !seen_weeks.contains(&w) && seen_weeks.len() < weeks && !seen_days.iter().any(|x: &i64| x.div_euclid(7) == w) {
            seen_weeks.push(w);
            continue;
        }
        drop.push(b.name.clone());
    }
    drop
}
