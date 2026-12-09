//! Skills on this laptop (K-U1, K-U4, K-U5; Ali's picks 2026-12-05: "exactly like Claude").
//!
//! A skill is a folder `skills/<name>/` holding a `SKILL.md` (Claude's format, read and checked by
//! `superapp_engine::skills::parse`) and maybe extra files. The AI picks and reads skills (chat.rs);
//! this file is the code that keeps them safe:
//! - import a `.zip` (as Claude downloads it: `<name>/SKILL.md` …) or a single `SKILL.md`, with limits
//!   (size, number of files, no paths outside the folder, no links), written to a temp folder first;
//! - an existing skill is never replaced without Ali saying so, and a replaced or removed one goes to
//!   `skills/.trash/` (never deleted for good here);
//! - export a skill as a `.zip` Claude can upload, saved under a new name if one exists;
//! - on/off switches in `skills/state.json`;
//! - built-in skills (shipped inside the app) can be switched off but not removed or replaced;
//! - scripts are never run here: a skill that has them is marked, and they wait for the code box.

use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use superapp_engine::skills::{self, Skill, SkillError};

/// Shipped inside the app (name, SKILL.md text).
pub const BUILT_IN: &[(&str, &str)] = &[("skill-creator", include_str!("../skills/skill-creator/SKILL.md"))];

pub const MAX_ZIP: usize = 20 * 1024 * 1024;
pub const MAX_UNPACKED: u64 = 20 * 1024 * 1024;
pub const MAX_FILES: usize = 200;
/// Largest extra file the AI may read into the chat (level 3 of loading).
pub const MAX_READ: usize = 64 * 1024;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SkillRow {
    pub name: String,
    pub description: String,
    pub built_in: bool,
    pub on: bool,
    /// Extra files besides SKILL.md (relative paths, "/" separated).
    pub files: Vec<String>,
    pub has_scripts: bool,
}

#[derive(Debug, PartialEq)]
pub enum StoreError {
    Bad(SkillError),
    NotZip,
    NoSkillFile,
    TwoSkills,
    TooBig,
    TooManyFiles,
    UnsafePath(String),
    Exists(String),
    BuiltIn(String),
    NotFound,
    Disk(String),
}

impl StoreError {
    /// A short code for the screen (its words are in i18n as "skills.err.<code>").
    pub fn code(&self) -> String {
        match self {
            StoreError::Bad(e) => format!("bad:{}", match e {
                SkillError::NoHeader => "no_header", SkillError::NoName => "no_name", SkillError::BadName(_) => "bad_name",
                SkillError::NoDescription => "no_description", SkillError::DescriptionTooLong(_) => "description_long",
                SkillError::TooBig(_) => "too_big", SkillError::Repeated(_) => "repeated",
            }),
            StoreError::NotZip => "not_zip".into(),
            StoreError::NoSkillFile => "no_skill_file".into(),
            StoreError::TwoSkills => "two_skills".into(),
            StoreError::TooBig => "too_big".into(),
            StoreError::TooManyFiles => "too_many_files".into(),
            StoreError::UnsafePath(_) => "unsafe_path".into(),
            StoreError::Exists(n) => format!("exists:{n}"),
            StoreError::BuiltIn(n) => format!("built_in:{n}"),
            StoreError::NotFound => "not_found".into(),
            StoreError::Disk(_) => "disk".into(),
        }
    }
}

fn disk(e: std::io::Error) -> StoreError { StoreError::Disk(e.to_string()) }

#[derive(Serialize, Deserialize, Default)]
struct State { #[serde(default)] off: Vec<String> }

pub struct SkillStore { root: PathBuf }

/// A path inside a zip, checked: relative, no "..", no drive letters, "/" separated, every piece a name Windows can hold.
fn safe_rel(name: &str) -> Option<Vec<String>> {
    let n = name.replace('\\', "/");
    if n.starts_with('/') || n.contains(':') { return None; }
    let mut parts = vec![];
    for c in Path::new(&n).components() {
        match c {
            Component::Normal(s) => { let s = s.to_str()?; if !crate::winname::windows_can_hold(s) { return None; } parts.push(s.to_string()) }
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!parts.is_empty()).then_some(parts)
}

fn now_ms() -> u128 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis()) }

fn list_files(dir: &Path) -> Vec<String> {
    fn walk(base: &Path, d: &Path, out: &mut Vec<String>, depth: u32) {
        if depth > 8 { return; }
        let Ok(rd) = std::fs::read_dir(d) else { return };
        let mut es: Vec<_> = rd.flatten().collect();
        es.sort_by_key(|e| e.file_name());
        for e in es {
            let p = e.path();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() { continue; }
            if ft.is_dir() { walk(base, &p, out, depth + 1); continue; }
            if let Ok(r) = p.strip_prefix(base) {
                let s = r.components().filter_map(|c| c.as_os_str().to_str()).collect::<Vec<_>>().join("/");
                if s != "SKILL.md" { out.push(s); }
            }
        }
    }
    let mut out = vec![];
    walk(dir, dir, &mut out, 0);
    out
}

impl SkillStore {
    pub fn new(root: PathBuf) -> Self { Self { root } }

    fn state(&self) -> State {
        std::fs::read(self.root.join("state.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    fn save_state(&self, s: &State) -> Result<(), StoreError> {
        std::fs::create_dir_all(&self.root).map_err(disk)?;
        let tmp = self.root.join("state.json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(s).unwrap_or_default()).map_err(disk)?;
        std::fs::rename(&tmp, self.root.join("state.json")).map_err(disk)
    }

    fn user_dir(&self, name: &str) -> Option<PathBuf> {
        if !skills::valid_name(name) { return None; }
        let d = self.root.join(name);
        d.join("SKILL.md").is_file().then_some(d)
    }

    /// K-U5: one of a skill's own files, for the locked code box (only a real file the skill
    /// folder lists; never a link, never outside the folder).
    pub fn script_path(&self, name: &str, rel: &str) -> Option<PathBuf> {
        let d = self.user_dir(name)?;
        let rel = rel.trim().replace('\\', "/");
        list_files(&d).contains(&rel).then(|| d.join(&rel)).filter(|p| std::fs::symlink_metadata(p).map(|m| m.file_type().is_file()).unwrap_or(false))
    }

    /// Every skill: built-in first, then Ali's own by name. A folder whose SKILL.md is broken is left out.
    pub fn list(&self) -> Vec<SkillRow> {
        let off = self.state().off;
        let mut out: Vec<SkillRow> = BUILT_IN.iter().filter_map(|(n, t)| skills::parse(t).ok().map(|s| SkillRow {
            on: !off.contains(&s.name), name: n.to_string(), description: s.description, built_in: true, files: vec![], has_scripts: false,
        })).collect();
        let mut mine = vec![];
        if let Ok(rd) = std::fs::read_dir(&self.root) {
            for e in rd.flatten() {
                let Some(name) = e.file_name().to_str().map(str::to_string) else { continue };
                if BUILT_IN.iter().any(|b| b.0 == name) { continue; }
                if let Some(r) = self.user_row(&name, &off) { mine.push(r); }
            }
        }
        mine.sort_by(|a, b| a.name.cmp(&b.name));
        out.extend(mine);
        out
    }

    /// One of Ali's own skills, if its folder holds a valid SKILL.md with the same name.
    fn user_row(&self, name: &str, off: &[String]) -> Option<SkillRow> {
        let d = self.user_dir(name)?;
        let s = skills::parse(&std::fs::read_to_string(d.join("SKILL.md")).ok()?).ok()?;
        (s.name == name).then(|| SkillRow { on: !off.iter().any(|o| o == name), name: name.into(), description: s.description, built_in: false, files: list_files(&d), has_scripts: skills::has_scripts(&d) })
    }

    /// One skill's row (built-in or Ali's own).
    pub fn row(&self, name: &str) -> Option<SkillRow> {
        let off = self.state().off;
        if let Some((n, t)) = BUILT_IN.iter().find(|b| b.0 == name) {
            return skills::parse(t).ok().map(|s| SkillRow { on: !off.contains(&s.name), name: n.to_string(), description: s.description, built_in: true, files: vec![], has_scripts: false });
        }
        self.user_row(name, &off)
    }

    /// Skills switched on (what the AI may pick from).
    pub fn enabled(&self) -> Vec<SkillRow> { self.list().into_iter().filter(|r| r.on).collect() }

    /// A skill's SKILL.md, read and checked (level 2 of loading).
    pub fn read(&self, name: &str) -> Result<Skill, StoreError> {
        if let Some((_, t)) = BUILT_IN.iter().find(|b| b.0 == name) { return skills::parse(t).map_err(StoreError::Bad); }
        let d = self.user_dir(name).ok_or(StoreError::NotFound)?;
        skills::parse(&std::fs::read_to_string(d.join("SKILL.md")).map_err(disk)?).map_err(StoreError::Bad)
    }

    /// One extra text file of a skill (level 3): only a file the folder really holds, ≤ 64 KB, UTF-8.
    pub fn read_file(&self, name: &str, rel: &str) -> Result<String, StoreError> {
        let d = self.user_dir(name).ok_or(StoreError::NotFound)?;
        if !list_files(&d).iter().any(|f| f == rel) { return Err(StoreError::NotFound); }
        let parts = safe_rel(rel).ok_or_else(|| StoreError::UnsafePath(rel.into()))?;
        let p = parts.iter().fold(d, |p, s| p.join(s));
        let b = std::fs::read(&p).map_err(disk)?;
        if b.len() > MAX_READ { return Err(StoreError::TooBig); }
        String::from_utf8(b).map_err(|_| StoreError::NotFound)
    }

    pub fn set_on(&self, name: &str, on: bool) -> Result<(), StoreError> {
        if self.row(name).is_none() { return Err(StoreError::NotFound); }
        let mut s = self.state();
        s.off.retain(|n| n != name);
        if !on { s.off.push(name.to_string()); }
        self.save_state(&s)
    }

    /// Move a skill folder to `.trash/<name>-<time>` (the screen asks Ali first).
    pub fn remove(&self, name: &str) -> Result<(), StoreError> {
        if BUILT_IN.iter().any(|b| b.0 == name) { return Err(StoreError::BuiltIn(name.into())); }
        let d = self.user_dir(name).ok_or(StoreError::NotFound)?;
        let trash = self.root.join(".trash");
        std::fs::create_dir_all(&trash).map_err(disk)?;
        // a unique name even for two removes in the same millisecond
        let t = now_ms();
        let to = (0..).map(|k| trash.join(if k == 0 { format!("{name}-{t}") } else { format!("{name}-{t}-{k}") })).find(|p| !p.exists()).unwrap();
        std::fs::rename(&d, to).map_err(disk)
    }

    /// Save a new skill from files already checked: (relative path parts, bytes). Written to a temp
    /// folder, then moved into place; `replace` sends the old one to the trash first.
    fn install(&self, skill: &Skill, files: Vec<(Vec<String>, Vec<u8>)>, replace: bool) -> Result<String, StoreError> {
        let name = skill.name.clone();
        if BUILT_IN.iter().any(|b| b.0 == name) { return Err(StoreError::BuiltIn(name)); }
        if self.user_dir(&name).is_some() || self.root.join(&name).exists() {
            if !replace { return Err(StoreError::Exists(name)); }
            if self.user_dir(&name).is_some() { self.remove(&name)?; } else { return Err(StoreError::Exists(name)); }
        }
        let tmp = self.root.join(format!(".tmp-{name}-{}", now_ms()));
        let write = || -> Result<(), StoreError> {
            for (parts, bytes) in &files {
                let p = parts.iter().fold(tmp.clone(), |p, s| p.join(s));
                if let Some(dir) = p.parent() { std::fs::create_dir_all(dir).map_err(disk)?; }
                std::fs::File::create(&p).and_then(|mut f| f.write_all(bytes)).map_err(disk)?;
            }
            std::fs::rename(&tmp, self.root.join(&name)).map_err(disk)
        };
        std::fs::create_dir_all(&tmp).map_err(disk)?;
        write().inspect_err(|_| { let _ = std::fs::remove_dir_all(&tmp); })?;
        // a new skill starts on
        let mut s = self.state();
        if s.off.contains(&name) { s.off.retain(|n| n != &name); self.save_state(&s)?; }
        Ok(name)
    }

    /// A single SKILL.md (uploaded, or written by the skill creator in the chat and saved by Ali's tap).
    pub fn import_md(&self, text: &str, replace: bool) -> Result<String, StoreError> {
        let s = skills::parse(text).map_err(StoreError::Bad)?;
        self.install(&s, vec![(vec!["SKILL.md".into()], text.as_bytes().to_vec())], replace)
    }

    /// A `.zip` as Claude makes it: one folder with SKILL.md at its top (or SKILL.md at the zip's top).
    pub fn import_zip(&self, bytes: &[u8], replace: bool) -> Result<String, StoreError> {
        if bytes.len() > MAX_ZIP { return Err(StoreError::TooBig); }
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| StoreError::NotZip)?;
        if z.len() > MAX_FILES { return Err(StoreError::TooManyFiles); }
        let mut entries: Vec<(Vec<String>, Vec<u8>)> = vec![];
        let mut total: u64 = 0;
        for i in 0..z.len() {
            let mut f = z.by_index(i).map_err(|_| StoreError::NotZip)?;
            if f.is_dir() { continue; }
            let fname = f.name().map_err(|_| StoreError::NotZip)?.to_string();
            if f.is_symlink() { return Err(StoreError::UnsafePath(fname)); }
            let parts = safe_rel(&fname).ok_or_else(|| StoreError::UnsafePath(fname.clone()))?;
            // Mac zips carry junk folders; skip them
            if parts[0] == "__MACOSX" || parts.last().is_some_and(|p| p == ".DS_Store") { continue; }
            // refuse at once if the zip says it is too big; then count the real bytes too (a "zip bomb" can lie)
            let room = MAX_UNPACKED.saturating_sub(total);
            if f.size() > room { return Err(StoreError::TooBig); }
            let mut buf = vec![];
            (&mut f).take(room + 1).read_to_end(&mut buf).map_err(|_| StoreError::NotZip)?;
            total += buf.len() as u64;
            if total > MAX_UNPACKED { return Err(StoreError::TooBig); }
            entries.push((parts, buf));
        }
        // where is SKILL.md? at the top, or at the top of one folder
        let tops: Vec<usize> = entries.iter().enumerate().filter(|(_, (p, _))| p.last().is_some_and(|l| l == "SKILL.md") && p.len() <= 2).map(|(i, _)| i).collect();
        let at = match tops.as_slice() { [] => return Err(StoreError::NoSkillFile), [i] => *i, _ => return Err(StoreError::TwoSkills) };
        let prefix: Vec<String> = entries[at].0[..entries[at].0.len() - 1].to_vec();
        let text = String::from_utf8(entries[at].1.clone()).map_err(|_| StoreError::Bad(SkillError::NoHeader))?;
        let skill = skills::parse(&text).map_err(StoreError::Bad)?;
        let files: Vec<(Vec<String>, Vec<u8>)> = entries.into_iter().filter(|(p, _)| p.starts_with(&prefix)).map(|(p, b)| (p[prefix.len()..].to_vec(), b)).collect();
        if files.len() > MAX_FILES { return Err(StoreError::TooManyFiles); }
        self.install(&skill, files, replace)
    }

    /// The skill as a `.zip` Claude can upload: `<name>/SKILL.md` and its files.
    pub fn export_zip(&self, name: &str) -> Result<Vec<u8>, StoreError> {
        let mut files: Vec<(String, Vec<u8>)> = vec![];
        if let Some((_, t)) = BUILT_IN.iter().find(|b| b.0 == name) {
            files.push(("SKILL.md".into(), t.as_bytes().to_vec()));
        } else {
            let d = self.user_dir(name).ok_or(StoreError::NotFound)?;
            files.push(("SKILL.md".into(), std::fs::read(d.join("SKILL.md")).map_err(disk)?));
            for rel in list_files(&d) {
                let p = rel.split('/').fold(d.clone(), |p, s| p.join(s));
                files.push((rel, std::fs::read(&p).map_err(disk)?));
            }
        }
        let mut out = std::io::Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut out);
            let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            for (rel, b) in files {
                w.start_file(format!("{name}/{rel}"), opt).map_err(|e| StoreError::Disk(e.to_string()))?;
                w.write_all(&b).map_err(disk)?;
            }
            w.finish().map_err(|e| StoreError::Disk(e.to_string()))?;
        }
        Ok(out.into_inner())
    }

    /// Save the export in `dir` as `<name>.zip`, or `<name> (2).zip` … if that exists (never replaces).
    pub fn export_to(&self, name: &str, dir: &Path) -> Result<PathBuf, StoreError> {
        let bytes = self.export_zip(name)?;
        std::fs::create_dir_all(dir).map_err(disk)?;
        for n in 1..1000 {
            let p = dir.join(if n == 1 { format!("{name}.zip") } else { format!("{name} ({n}).zip") });
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&p) {
                Ok(mut f) => { f.write_all(&bytes).map_err(disk)?; return Ok(p); }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(disk(e)),
            }
        }
        Err(StoreError::Exists(name.into()))
    }
}
