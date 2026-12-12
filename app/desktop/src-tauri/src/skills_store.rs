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
    /// SK-U5: the group on the Skills screen: work | papers | learning | other (Ali can change it).
    pub group: String,
    /// Where it came from: built_in | file | zip | folder | chat | "" (before this was kept).
    pub source: String,
    /// SKILL.md size in bytes (at most 256 KB).
    pub size: u64,
    /// Files that could run (programs and scripts): they run only in the code box, after Ali allows.
    pub programs: Vec<String>,
}

/// SK-U5 groups (the screen shows them in this order).
pub const GROUPS: &[&str] = &["work", "papers", "learning", "other"];

/// A first group from the skill's own words, until Ali picks one (SL3).
pub fn guess_group(name: &str, description: &str) -> &'static str {
    if name == "skill-creator" { return "other"; }
    let w = skills::words(&format!("{} {description}", name.replace('-', " ")));
    let has = |list: &[&str]| w.iter().any(|x| list.contains(&x.as_str()));
    if has(&["learn", "learning", "practice", "quiz", "lesson", "study", "language", "turkish", "english", "vocabulary", "phrase", "تعلم", "درس", "مذاكره", "كلمات"]) { "learning" }
    else if has(&["pdf", "form", "paper", "letter", "report", "document", "invoice", "photo", "word", "excel", "scan", "ورق", "خطاب", "فاتوره", "تقرير", "مستند"]) { "papers" }
    else { "work" }
}

/// SK-U6: what the check card shows before a skill is added (nothing is saved yet).
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SkillCheck {
    pub name: String,
    pub description: String,
    pub desc_chars: usize,
    /// SKILL.md size (max 256 KB) and all files together (max 20 MB).
    pub md_bytes: u64,
    pub total_bytes: u64,
    pub files: Vec<String>,
    pub programs: Vec<String>,
    /// A skill with this name is already there (Add then asks "Replace?").
    pub exists: bool,
    /// The SKILL.md text, for "Show the file".
    pub text: String,
    /// SK-U1: Claude's stricter reader needs quotes around the name or description; the app adds them when saving.
    pub claude_fix: bool,
}

/// A skill read from an upload and checked, not yet saved: the skill, its SKILL.md text and its files.
pub struct Unpacked { skill: Skill, text: String, files: Vec<(Vec<String>, Vec<u8>)> }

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
struct State {
    /// the library skills already offered once (so one Ali removed is never added back)
    #[serde(default)] library_done: Vec<String>,
    #[serde(default)] off: Vec<String>,
    #[serde(default)] groups: std::collections::BTreeMap<String, String>,
    #[serde(default)] source: std::collections::BTreeMap<String, String>,
    /// the four recommended library skills were switched on once (Ali, 2026-12-12: "do the library thing")
    #[serde(default)] recommended_done: bool,
}

/// Switched on once, the first time the library is added after Ali's OK; only the library's own copies (never a skill
/// of his with the same name), and never again after that (if he switches one off, it stays off).
pub const RECOMMENDED: [&str; 4] = ["frontend-design", "humanizer", "security-audit", "diagram-design"];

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

/// The files of an upload (already safe relative paths), wherever SKILL.md sits: at the top, or at the
/// top of one folder. Only that folder's files are kept; limits checked; SKILL.md read and checked.
fn from_entries(entries: Vec<(Vec<String>, Vec<u8>)>) -> Result<Unpacked, StoreError> {
    let tops: Vec<usize> = entries.iter().enumerate().filter(|(_, (p, _))| p.last().is_some_and(|l| l == "SKILL.md") && p.len() <= 2).map(|(i, _)| i).collect();
    let at = match tops.as_slice() { [] => return Err(StoreError::NoSkillFile), [i] => *i, _ => return Err(StoreError::TwoSkills) };
    let prefix: Vec<String> = entries[at].0[..entries[at].0.len() - 1].to_vec();
    if entries[at].1.len() > skills::MAX_BYTES { return Err(StoreError::Bad(SkillError::TooBig(entries[at].1.len()))); }
    let text = String::from_utf8(entries[at].1.clone()).map_err(|_| StoreError::Bad(SkillError::NoHeader))?;
    let skill = skills::parse(&text).map_err(StoreError::Bad)?;
    let files: Vec<(Vec<String>, Vec<u8>)> = entries.into_iter().filter(|(p, _)| p.starts_with(&prefix)).map(|(p, b)| (p[prefix.len()..].to_vec(), b)).collect();
    if files.len() > MAX_FILES { return Err(StoreError::TooManyFiles); }
    Ok(Unpacked { skill, text, files })
}

/// A single SKILL.md text.
pub fn unpack_md(text: &str) -> Result<Unpacked, StoreError> {
    let skill = skills::parse(text).map_err(StoreError::Bad)?;
    Ok(Unpacked { skill, text: text.to_string(), files: vec![(vec!["SKILL.md".into()], text.as_bytes().to_vec())] })
}

/// A `.zip` (as Claude makes it), with its limits: size, number of files, no paths outside, no links, no zip bombs.
pub fn unpack_zip(bytes: &[u8]) -> Result<Unpacked, StoreError> {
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
    from_entries(entries)
}

/// A folder's files (from the screen's folder picker or a drop): the same checks as a zip.
pub fn unpack_files(files: Vec<(String, Vec<u8>)>) -> Result<Unpacked, StoreError> {
    if files.len() > MAX_FILES { return Err(StoreError::TooManyFiles); }
    let mut total: u64 = 0;
    let mut entries: Vec<(Vec<String>, Vec<u8>)> = vec![];
    for (name, b) in files {
        let parts = safe_rel(&name).ok_or_else(|| StoreError::UnsafePath(name.clone()))?;
        if parts[0] == "__MACOSX" || parts.last().is_some_and(|p| p == ".DS_Store") { continue; }
        total += b.len() as u64;
        if total > MAX_UNPACKED { return Err(StoreError::TooBig); }
        if entries.iter().any(|(p, _)| *p == parts) { return Err(StoreError::UnsafePath(name)); }
        entries.push((parts, b));
    }
    from_entries(entries)
}

/// SK-U6 "Drop here": a dropped file (.zip / SKILL.md) or folder, read with the same limits (links skipped).
pub fn unpack_path(p: &Path) -> Result<Unpacked, StoreError> {
    let meta = std::fs::symlink_metadata(p).map_err(disk)?;
    if meta.file_type().is_symlink() { return Err(StoreError::UnsafePath(p.display().to_string())); }
    if meta.is_file() {
        if meta.len() > MAX_ZIP as u64 { return Err(StoreError::TooBig); }
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        return unpack_upload(name, &std::fs::read(p).map_err(disk)?);
    }
    let top = p.file_name().and_then(|n| n.to_str()).unwrap_or("skill").to_string();
    let mut files: Vec<(String, Vec<u8>)> = vec![];
    let mut total = 0u64;
    fn walk(d: &Path, rel: &str, depth: u32, files: &mut Vec<(String, Vec<u8>)>, total: &mut u64) -> Result<(), StoreError> {
        if depth > 8 { return Err(StoreError::TooManyFiles); }
        let mut es: Vec<_> = std::fs::read_dir(d).map_err(disk)?.flatten().collect();
        es.sort_by_key(|e| e.file_name());
        for e in es {
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() { continue; } // a link could point anywhere: never followed
            let n = e.file_name().to_string_lossy().into_owned();
            let r = format!("{rel}/{n}");
            if ft.is_dir() { walk(&e.path(), &r, depth + 1, files, total)?; continue; }
            if files.len() >= MAX_FILES { return Err(StoreError::TooManyFiles); }
            *total += e.metadata().map(|m| m.len()).unwrap_or(0);
            if *total > MAX_UNPACKED { return Err(StoreError::TooBig); }
            files.push((r, std::fs::read(e.path()).map_err(disk)?));
        }
        Ok(())
    }
    walk(p, &top, 0, &mut files, &mut total)?;
    unpack_files(files)
}

/// What Ali picked or dropped (a `.zip`, or a SKILL.md / .md text), told apart by its name and first bytes.
pub fn unpack_upload(file_name: &str, bytes: &[u8]) -> Result<Unpacked, StoreError> {
    if file_name.to_ascii_lowercase().ends_with(".zip") || bytes.starts_with(b"PK") { return unpack_zip(bytes); }
    if bytes.len() > skills::MAX_BYTES { return Err(StoreError::Bad(SkillError::TooBig(bytes.len()))); }
    unpack_md(std::str::from_utf8(bytes).map_err(|_| StoreError::Bad(SkillError::NoHeader))?)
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

    /// Ali's skill library (2026-12-11: "download these skills to my app"): the collections shipped in
    /// sidecar/skills-library are added once, each through the same checks as any import, switched OFF so Ali turns on
    /// the ones he wants (with 177 on, the laptop's model would read a very long list for every message). A skill with
    /// the same name as one Ali has is not replaced; one he removed is never added back. Returns (added, skipped).
    pub fn install_library(&self, lib: &Path) -> (usize, Vec<(String, String)>) {
        let Ok(idx) = std::fs::read_to_string(lib.join("library.json")) else { return (0, vec![]) };
        let Ok(cols) = serde_json::from_str::<serde_json::Value>(&idx) else { return (0, vec![]) };
        let mut st = self.state();
        let (mut added, mut skipped) = (0, vec![]);
        for c in cols.as_array().into_iter().flatten() {
            let col = c["collection"].as_str().unwrap_or("");
            for sk in c["skills"].as_array().into_iter().flatten() {
                let name = sk["name"].as_str().unwrap_or("").to_string();
                if name.is_empty() || st.library_done.contains(&name) { continue; }
                st.library_done.push(name.clone());
                if self.list().iter().any(|r| r.name == name) { skipped.push((name, "you already have a skill with this name".into())); continue; }
                let r = unpack_path(&lib.join(col).join(&name)).and_then(|u| self.add(u, false, &format!("library:{col}")));
                match r {
                    Ok(n) => { added += 1; if !st.off.contains(&n) { st.off.push(n); } }
                    Err(e) => skipped.push((name, format!("{e:?}"))),
                }
            }
        }
        // keep what add() wrote (sources), plus the offered list and the switches
        let mut now = self.state();
        now.library_done = st.library_done;
        for o in st.off { if !now.off.contains(&o) { now.off.push(o); } }
        if !now.recommended_done {
            for r in RECOMMENDED {
                if now.source.get(r).is_some_and(|s| s.starts_with("library:")) { now.off.retain(|o| o != r); }
            }
            now.recommended_done = true;
        }
        let _ = self.save_state(&now);
        (added, skipped)
    }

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
        let st = self.state();
        let mut out: Vec<SkillRow> = BUILT_IN.iter().filter_map(|(n, _)| self.built_in_row(n, &st)).collect();
        let mut mine = vec![];
        if let Ok(rd) = std::fs::read_dir(&self.root) {
            for e in rd.flatten() {
                let Some(name) = e.file_name().to_str().map(str::to_string) else { continue };
                if BUILT_IN.iter().any(|b| b.0 == name) { continue; }
                if let Some(r) = self.user_row(&name, &st) { mine.push(r); }
            }
        }
        mine.sort_by(|a, b| a.name.cmp(&b.name));
        out.extend(mine);
        out
    }

    /// One of Ali's own skills, if its folder holds a valid SKILL.md with the same name.
    fn user_row(&self, name: &str, st: &State) -> Option<SkillRow> {
        let d = self.user_dir(name)?;
        let text = std::fs::read_to_string(d.join("SKILL.md")).ok()?;
        let s = skills::parse(&text).ok()?;
        if s.name != name { return None; }
        let files = list_files(&d);
        Some(SkillRow {
            on: !st.off.iter().any(|o| o == name), name: name.into(), built_in: false, has_scripts: skills::has_scripts(&d),
            group: st.groups.get(name).cloned().unwrap_or_else(|| guess_group(name, &s.description).into()),
            source: st.source.get(name).cloned().unwrap_or_default(), size: text.len() as u64,
            programs: files.iter().filter(|f| skills::is_program(f)).cloned().collect(), files, description: s.description,
        })
    }

    fn built_in_row(&self, name: &str, st: &State) -> Option<SkillRow> {
        let (n, t) = BUILT_IN.iter().find(|b| b.0 == name)?;
        let s = skills::parse(t).ok()?;
        Some(SkillRow {
            on: !st.off.contains(&s.name), name: n.to_string(), built_in: true, files: vec![], has_scripts: false, programs: vec![],
            group: st.groups.get(*n).cloned().unwrap_or_else(|| guess_group(n, &s.description).into()), source: "built_in".into(), size: t.len() as u64, description: s.description,
        })
    }

    /// One skill's row (built-in or Ali's own).
    pub fn row(&self, name: &str) -> Option<SkillRow> {
        let st = self.state();
        if BUILT_IN.iter().any(|b| b.0 == name) { return self.built_in_row(name, &st); }
        self.user_row(name, &st)
    }

    /// The whole SKILL.md as written (header too), for the skill page's File tab.
    pub fn text(&self, name: &str) -> Result<String, StoreError> {
        if let Some((_, t)) = BUILT_IN.iter().find(|b| b.0 == name) { return Ok(t.to_string()); }
        let d = self.user_dir(name).ok_or(StoreError::NotFound)?;
        std::fs::read_to_string(d.join("SKILL.md")).map_err(disk)
    }

    /// SK-U5: put a skill in a group (one of GROUPS).
    pub fn set_group(&self, name: &str, group: &str) -> Result<(), StoreError> {
        if self.row(name).is_none() || !GROUPS.contains(&group) { return Err(StoreError::NotFound); }
        let mut s = self.state();
        s.groups.insert(name.into(), group.into());
        self.save_state(&s)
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
    fn install(&self, skill: &Skill, mut files: Vec<(Vec<String>, Vec<u8>)>, replace: bool, source: &str) -> Result<String, StoreError> {
        let name = skill.name.clone();
        // SK-U1: saved so Claude can read it too (quotes only where its YAML reader needs them)
        for (p, b) in files.iter_mut() {
            if p.len() == 1 && p[0] == "SKILL.md" {
                if let Some(fixed) = std::str::from_utf8(b).ok().and_then(skills::claude_safe) { *b = fixed.into_bytes(); }
            }
        }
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
        // a new skill starts on; where it came from is kept for its page
        let mut s = self.state();
        s.off.retain(|n| n != &name);
        s.source.insert(name.clone(), source.into());
        self.save_state(&s)?;
        Ok(name)
    }

    /// A single SKILL.md (uploaded, or written by the skill creator in the chat and saved by Ali's tap).
    pub fn import_md(&self, text: &str, replace: bool) -> Result<String, StoreError> {
        self.add(unpack_md(text)?, replace, "file")
    }

    /// SK-U6 "Make one from a chat": the skill the skill creator wrote, after Ali read it and tapped Save.
    pub fn import_made(&self, text: &str, replace: bool) -> Result<String, StoreError> {
        self.add(unpack_md(text)?, replace, "chat")
    }

    /// A `.zip` as Claude makes it: one folder with SKILL.md at its top (or SKILL.md at the zip's top).
    pub fn import_zip(&self, bytes: &[u8], replace: bool) -> Result<String, StoreError> {
        self.add(unpack_zip(bytes)?, replace, "zip")
    }

    /// A folder Ali picked or dropped: (path inside it, bytes) for each file, checked like a zip.
    pub fn import_files(&self, files: Vec<(String, Vec<u8>)>, replace: bool) -> Result<String, StoreError> {
        self.add(unpack_files(files)?, replace, "folder")
    }

    /// Save a checked upload (the one way in for every kind: SK-U6's "same check every time").
    pub fn add(&self, u: Unpacked, replace: bool, source: &str) -> Result<String, StoreError> {
        self.install(&u.skill, u.files, replace, source)
    }

    /// SK-U6 check card: what the upload holds, before anything is saved.
    pub fn check(&self, u: &Unpacked) -> SkillCheck {
        let files: Vec<String> = u.files.iter().map(|(p, _)| p.join("/")).filter(|f| f != "SKILL.md").collect();
        SkillCheck {
            name: u.skill.name.clone(), description: u.skill.description.clone(), desc_chars: u.skill.description.chars().count(),
            md_bytes: u.text.len() as u64, total_bytes: u.files.iter().map(|(_, b)| b.len() as u64).sum(),
            programs: files.iter().filter(|f| skills::is_program(f)).cloned().collect(), files,
            exists: self.row(&u.skill.name).is_some() || self.root.join(&u.skill.name).exists(), text: u.text.clone(),
            claude_fix: skills::claude_safe(&u.text).is_some(),
        }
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

    /// Export as a folder Claude Code can use (`~/.claude/skills/<name>/`): `dir/<name>` or `<name> (2)` …,
    /// every file byte for byte (never replaces anything).
    pub fn export_folder(&self, name: &str, dir: &Path) -> Result<PathBuf, StoreError> {
        let bytes = self.export_zip(name)?;
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| StoreError::NotZip)?;
        std::fs::create_dir_all(dir).map_err(disk)?;
        let to = (1..1000).map(|n| dir.join(if n == 1 { name.to_string() } else { format!("{name} ({n})") })).find(|p| !p.exists()).ok_or_else(|| StoreError::Exists(name.into()))?;
        std::fs::create_dir(&to).map_err(disk)?;
        for i in 0..z.len() {
            let mut f = z.by_index(i).map_err(|_| StoreError::NotZip)?;
            let parts = safe_rel(&f.name().map_err(|_| StoreError::NotZip)?).ok_or(StoreError::NotZip)?;
            let p = parts[1..].iter().fold(to.clone(), |p, s| p.join(s));
            if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(disk)?; }
            let mut buf = vec![];
            f.read_to_end(&mut buf).map_err(disk)?;
            std::fs::write(&p, buf).map_err(disk)?;
        }
        Ok(to)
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
