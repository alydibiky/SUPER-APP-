//! DOC-U5 (Ali's OK U1–U7, 2026-12-06): the files and folders Ali gives the chat — by the 📎 menu (Files… / A
//! folder…), by dropping them on the window, or from Recent files. Any type is accepted (U3). A folder brings every
//! file inside it, subfolders too, up to 200 files (U2), shown as ONE chip. The screen only ever gets names, kinds,
//! sizes and counts; the paths stay here and go only to the own_file tool, and only for this chat (U7).
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

pub const MAX_FILES: usize = 200;
const MAX_DEPTH: usize = 12;
const RECENT_MAX: usize = 8;

/// One chip: a file, or a folder with its files.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct AttachView {
    pub id: u64,
    pub name: String,
    /// pdf | docx | xlsx | pptx | csv | text | image | other | folder
    pub kind: String,
    /// bytes (a folder: all its files)
    pub size: u64,
    /// a folder: how many files it brought (≤ 200)
    #[serde(default)]
    pub files: u32,
    /// PDF pages (a folder: all its PDFs' pages); 0 when not counted
    #[serde(default)]
    pub pages: u32,
    /// a folder: [kind, how many], most first, e.g. [["pdf", 12]]
    #[serde(default)]
    pub counts: Vec<(String, u32)>,
    /// a folder had more than 200 files: only the first 200 (by name) came
    #[serde(default)]
    pub more: bool,
    /// the real files (kept with the chat on this laptop so a reopened chat still knows them)
    #[serde(default)]
    pub paths: Vec<String>,
    /// a folder: where it is (so its files can be named "Folder/sub/name")
    #[serde(default)]
    pub root: String,
}

/// pdf / docx / … by the file name's ending (the Python side checks the real bytes before any job).
pub fn kind_of(p: &Path) -> &'static str {
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    match ext.as_str() {
        "pdf" => "pdf",
        "docx" => "docx",
        "xlsx" => "xlsx",
        "pptx" => "pptx",
        "csv" | "tsv" => "csv",
        "txt" | "md" | "json" | "log" | "xml" | "html" | "htm" | "yaml" | "yml" | "ini" | "py" | "js" | "ts" | "tsx" | "rs" | "java" | "c" | "cpp" | "h" | "cs" | "sql" | "css" | "bat" | "ps1" | "sh" => "text",
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "tif" | "tiff" | "heic" => "image",
        _ => "other",
    }
}

fn hidden(p: &Path) -> bool {
    p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with('.') || n.eq_ignore_ascii_case("desktop.ini") || n.eq_ignore_ascii_case("thumbs.db") || n.starts_with("~$"))
}

/// Every plain file under `dir` (subfolders too), sorted by path; hidden files, links and Office lock files are
/// skipped. → (files, more than `max`?)
pub fn walk(dir: &Path, max: usize) -> (Vec<PathBuf>, bool) {
    let mut out = vec![];
    let mut stack = vec![(dir.to_path_buf(), 0usize)];
    while let Some((d, depth)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| !hidden(p)).collect();
        entries.sort();
        for p in entries.into_iter().rev() {
            let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
            if m.file_type().is_symlink() { continue; } // a shortcut is never followed
            if m.is_dir() {
                if depth < MAX_DEPTH { stack.push((p, depth + 1)); }
            } else if m.is_file() {
                out.push(p);
            }
        }
    }
    out.sort();
    let more = out.len() > max;
    out.truncate(max);
    (out, more)
}

/// A dropped or picked path → one chip (pages are counted afterwards by `count_pages`).
pub fn view_of(path: &Path) -> Result<AttachView, String> {
    let m = std::fs::symlink_metadata(path).map_err(|_| "no_file".to_string())?;
    if m.file_type().is_symlink() { return Err("no_file".into()); }
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").chars().take(200).collect::<String>();
    if m.is_file() {
        return Ok(AttachView { name, kind: kind_of(path).into(), size: m.len(), files: 1, paths: vec![path.to_string_lossy().into()], ..Default::default() });
    }
    if !m.is_dir() { return Err("no_file".into()); }
    let (files, more) = walk(path, MAX_FILES);
    if files.is_empty() { return Err("empty_folder".into()); }
    let mut counts: Vec<(String, u32)> = vec![];
    let mut size = 0u64;
    for f in &files {
        size += std::fs::metadata(f).map(|m| m.len()).unwrap_or(0);
        let k = kind_of(f);
        match counts.iter_mut().find(|(c, _)| c == k) { Some(c) => c.1 += 1, None => counts.push((k.into(), 1)) }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    Ok(AttachView { name, kind: "folder".into(), size, files: files.len() as u32, counts, more, paths: files.iter().map(|p| p.to_string_lossy().into()).collect(), root: path.to_string_lossy().into(), ..Default::default() })
}

/// PDF paths → their page counts (own_files.py "count").
pub type PageCounter = Box<dyn Fn(&[String]) -> Vec<u32> + Send + Sync>;

/// The chips waiting in the type box, and the recent list.
pub struct AttachDesk {
    pending: Mutex<Vec<AttachView>>,
    next: AtomicU64,
    /// <data>/recent_files.json: the last files Ali gave (paths on this laptop only)
    recent_file: Option<PathBuf>,
    /// Documents/Super App
    save_dir: PathBuf,
    /// own_files.py "count" for PDF pages (None while testing without Python)
    pub counter: Option<PageCounter>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecentView { pub name: String, pub kind: String, pub size: u64, pub when: u64 }

impl AttachDesk {
    pub fn new(save_dir: PathBuf, recent_file: Option<PathBuf>) -> Self {
        AttachDesk { pending: Mutex::new(vec![]), next: AtomicU64::new(1), recent_file, save_dir, counter: None }
    }

    /// Picked or dropped paths → chips added to the type box. Bad paths are skipped and reported.
    pub fn add(&self, paths: &[PathBuf]) -> (Vec<AttachView>, Vec<String>) {
        let (mut added, mut skipped) = (vec![], vec![]);
        for p in paths {
            match view_of(p) {
                Ok(mut v) => {
                    let pdfs: Vec<String> = v.paths.iter().filter(|x| kind_of(Path::new(x)) == "pdf").cloned().collect();
                    if let (Some(c), false) = (&self.counter, pdfs.is_empty()) { v.pages = c(&pdfs).iter().sum(); }
                    let mut pend = self.pending.lock().unwrap();
                    if pend.iter().any(|x| x.paths == v.paths) { continue; } // the same file twice is one chip
                    v.id = self.next.fetch_add(1, Ordering::SeqCst);
                    pend.push(v.clone());
                    added.push(v);
                }
                Err(e) => skipped.push(format!("{}: {e}", p.file_name().and_then(|n| n.to_str()).unwrap_or("?"))),
            }
        }
        (added, skipped)
    }

    pub fn pending(&self) -> Vec<AttachView> { self.pending.lock().unwrap().clone() }

    pub fn remove(&self, id: u64) { self.pending.lock().unwrap().retain(|v| v.id != id); }

    /// On Send: the chips go with the message (and are remembered as recent files).
    pub fn take(&self) -> Vec<AttachView> {
        let taken: Vec<AttachView> = std::mem::take(&mut *self.pending.lock().unwrap());
        let files: Vec<String> = taken.iter().filter(|v| v.kind != "folder").flat_map(|v| v.paths.clone()).collect();
        if !files.is_empty() { self.remember(&files); }
        taken
    }

    fn load_recent(&self) -> Vec<(String, u64)> {
        self.recent_file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    fn remember(&self, files: &[String]) {
        let Some(f) = &self.recent_file else { return };
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let mut r = self.load_recent();
        r.retain(|(p, _)| !files.contains(p));
        r.extend(files.iter().map(|p| (p.clone(), now)));
        r.sort_by_key(|x| std::cmp::Reverse(x.1));
        r.truncate(50);
        if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
        let tmp = f.with_extension("json.new");
        if std::fs::write(&tmp, serde_json::to_string(&r).unwrap_or_default()).is_ok() { let _ = std::fs::rename(&tmp, f); }
    }

    /// U4: files directly in Documents/Super App and files Ali gave before, newest first, still there.
    fn recent_paths(&self) -> Vec<(PathBuf, u64)> {
        let mut all: Vec<(PathBuf, u64)> = vec![];
        if let Ok(rd) = std::fs::read_dir(&self.save_dir) {
            for e in rd.flatten() {
                let p = e.path();
                let Ok(m) = std::fs::symlink_metadata(&p) else { continue };
                if !m.is_file() || hidden(&p) { continue; }
                let when = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                all.push((p, when));
            }
        }
        for (p, when) in self.load_recent() {
            let p = PathBuf::from(p);
            if std::fs::symlink_metadata(&p).map(|m| m.is_file()).unwrap_or(false) && !all.iter().any(|(x, _)| *x == p) { all.push((p, when)); }
        }
        all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        all
    }

    pub fn recent(&self) -> Vec<RecentView> {
        self.recent_paths().into_iter().take(RECENT_MAX).map(|(p, when)| RecentView {
            name: p.file_name().and_then(|n| n.to_str()).unwrap_or("").into(),
            kind: kind_of(&p).into(),
            size: std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0),
            when,
        }).collect()
    }

    /// Tap on a recent file → its chip (by name: the screen never sends a path).
    pub fn add_recent(&self, name: &str) -> Result<AttachView, String> {
        let p = self.recent_paths().into_iter().take(RECENT_MAX).map(|(p, _)| p).find(|p| p.file_name().and_then(|n| n.to_str()) == Some(name)).ok_or("no_file")?;
        let (mut a, s) = self.add(&[p]);
        a.pop().ok_or_else(|| s.first().cloned().unwrap_or_else(|| "already".into()))
    }
}

/// Each given file with the name the AI uses: a single file by its name, a folder's file as
/// "Folder/sub/name.pdf". → (label, path, folder name if it came in a folder)
pub fn labels(given: &[AttachView]) -> Vec<(String, PathBuf, Option<String>)> {
    let mut out = vec![];
    for v in given {
        if v.kind == "folder" {
            for p in &v.paths {
                let path = PathBuf::from(p);
                let rel = path.strip_prefix(&v.root).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_else(|_| path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string());
                out.push((format!("{}/{}", v.name, rel), path, Some(v.name.clone())));
            }
        } else if let Some(p) = v.paths.first() {
            out.push((v.name.clone(), PathBuf::from(p), None));
        }
    }
    out
}

fn day(path: &Path) -> String {
    std::fs::metadata(path).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|d| jiff::Timestamp::from_second(d.as_secs() as i64).ok()).map(|t| t.strftime("%Y-%m-%d").to_string()).unwrap_or_default()
}

/// What the AI reads about the files Ali gave this chat (names, kinds, dates; never full paths).
pub fn note_for_model(given: &[AttachView]) -> String {
    if given.is_empty() { return String::new(); }
    let mut s = String::from("Files the user gave this chat. Use the own_file tool with these names exactly (a folder's name alone means all its files, in the order listed); never ask for a path:\n");
    let all = labels(given);
    for v in given {
        if v.kind == "folder" {
            s.push_str(&format!("- folder \"{}\": {} files{}{}\n", v.name, v.files, if v.pages > 0 { format!(", {} PDF pages", v.pages) } else { String::new() }, if v.more { " (only the first 200, by name)" } else { "" }));
            for (label, path, _) in all.iter().filter(|(_, _, f)| f.as_deref() == Some(v.name.as_str())) {
                s.push_str(&format!("  - \"{label}\" ({}, modified {})\n", kind_of(path), day(path)));
            }
        } else {
            let path = PathBuf::from(v.paths.first().cloned().unwrap_or_default());
            s.push_str(&format!("- \"{}\" ({}, {} bytes{}, modified {})\n", v.name, v.kind, v.size, if v.pages > 0 { format!(", {} pages", v.pages) } else { String::new() }, day(&path)));
        }
    }
    s.push_str("Pictures and other kinds can't be opened yet: say so plainly.");
    s
}
