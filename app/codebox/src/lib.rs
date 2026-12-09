//! The locked code box (Ali's picks C-AI + C-U1–U4, 2026-12-05: "exactly like Claude").
//!
//! The AI writes Python; this crate runs it where it can't hurt Ali's laptop:
//! - a fresh folder per run: `main.py`, `in/` (read-only COPIES of the files Ali named, never the
//!   originals), `out/` (the only place the code may write), `tmp/`;
//! - the operating system locks the process (the real wall): Windows = AppContainer (no network
//!   unless Ali allowed it, no access to his files) inside a Job Object (time, memory, one process);
//!   Linux (the build server's tests) = bubblewrap (`bwrap`);
//! - `runner.py` (app/sidecar/codebox) adds a second wall inside Python (no programs, no ctypes,
//!   no network unless allowed, no writing outside `out/`);
//! - time limit (10 s by default), memory limit, output kept to 64 KB.
//!
//! Nothing here copies anything back into Ali's folders: the app does that only after he says
//! "Allow once", and never over an existing file.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
mod linux;
#[cfg(windows)]
mod windows;

pub const MAX_INPUTS: usize = 20;
pub const MAX_INPUT_BYTES: u64 = 50 * 1024 * 1024;
pub const MAX_CODE_BYTES: usize = 200 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Limits {
    pub seconds: u64,
    pub memory_mb: u64,
    pub output_kb: usize,
    /// Internet inside the box: only after Ali said "Allow once" for this run.
    pub network: bool,
}

impl Default for Limits {
    fn default() -> Self { Self { seconds: 10, memory_mb: 1024, output_kb: 64, network: false } }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutFile {
    /// Path inside `out/`, with `/` between folders.
    pub name: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Outcome {
    /// The program's exit code (None if it was stopped).
    pub exit: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    /// Output was longer than the limit and was cut.
    pub cut: bool,
    pub ms: u64,
    pub out_files: Vec<OutFile>,
    /// The run's folder (the app copies from `out/` only after Ali allows it, then deletes it).
    #[serde(skip)]
    pub dir: PathBuf,
}

impl Outcome {
    pub fn ok(&self) -> bool { self.exit == Some(0) && !self.timed_out }
}

#[derive(Debug, PartialEq)]
pub enum BoxError {
    /// The lock isn't available on this computer (e.g. no bwrap on Linux): the code is NOT run.
    NoLock(String),
    NoPython(String),
    Input(String),
    Code(String),
    Disk(String),
}

impl std::fmt::Display for BoxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BoxError::NoLock(s) => write!(f, "the locked box isn't available on this computer: {s}"),
            BoxError::NoPython(s) => write!(f, "Python isn't available: {s}"),
            BoxError::Input(s) => write!(f, "file not usable: {s}"),
            BoxError::Code(s) => write!(f, "code refused: {s}"),
            BoxError::Disk(s) => write!(f, "disk: {s}"),
        }
    }
}

/// Where the parts are: the Python to run, `runner.py`, and the folder for runs.
#[derive(Clone, Debug)]
pub struct CodeBox {
    pub python: PathBuf,
    pub runner: PathBuf,
    pub root: PathBuf,
}

static RUN: AtomicU64 = AtomicU64::new(0);

impl CodeBox {
    /// Run `code`. `inputs`: Ali's files, copied read-only into `in/` under their own names.
    pub fn run(&self, code: &str, inputs: &[PathBuf], limits: &Limits) -> Result<Outcome, BoxError> {
        if code.trim().is_empty() { return Err(BoxError::Code("empty".into())); }
        if code.len() > MAX_CODE_BYTES { return Err(BoxError::Code(format!("longer than {} KB", MAX_CODE_BYTES / 1024))); }
        if inputs.len() > MAX_INPUTS { return Err(BoxError::Input(format!("at most {MAX_INPUTS} files"))); }
        if !self.runner.is_file() { return Err(BoxError::NoLock(format!("runner.py not found at {}", self.runner.display()))); }
        let dir = self.new_dir()?;
        let result = self.prepare(&dir, code, inputs, limits).and_then(|_| {
            let t0 = std::time::Instant::now();
            let mut o = self.spawn(&dir, limits)?;
            o.ms = t0.elapsed().as_millis() as u64;
            o.out_files = list_out(&dir.join("out"));
            o.dir = dir.clone();
            Ok(o)
        });
        if result.is_err() { let _ = remove_dir(&dir); }
        result
    }

    /// Delete a run's folder (after its outputs were copied, or refused).
    pub fn clean(&self, o: &Outcome) { if o.dir.starts_with(&self.root) { let _ = remove_dir(&o.dir); } }

    fn new_dir(&self) -> Result<PathBuf, BoxError> {
        std::fs::create_dir_all(&self.root).map_err(|e| BoxError::Disk(e.to_string()))?;
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let dir = self.root.join(format!("run-{}-{stamp}-{}", std::process::id(), RUN.fetch_add(1, Ordering::SeqCst)));
        std::fs::create_dir(&dir).map_err(|e| BoxError::Disk(e.to_string()))?;
        Ok(dir)
    }

    fn prepare(&self, dir: &Path, code: &str, inputs: &[PathBuf], limits: &Limits) -> Result<(), BoxError> {
        let disk = |e: std::io::Error| BoxError::Disk(e.to_string());
        for sub in ["in", "out", "tmp"] { std::fs::create_dir(dir.join(sub)).map_err(disk)?; }
        std::fs::write(dir.join("main.py"), code).map_err(disk)?;
        std::fs::write(dir.join("limits.json"), serde_json::to_string(limits).unwrap()).map_err(disk)?;
        let mut names: Vec<String> = vec![];
        for p in inputs {
            let meta = std::fs::symlink_metadata(p).map_err(|_| BoxError::Input(format!("{} not found", p.display())))?;
            if !meta.file_type().is_file() { return Err(BoxError::Input(format!("{} is not a plain file", p.display()))); }
            if meta.len() > MAX_INPUT_BYTES { return Err(BoxError::Input(format!("{} is over {} MB", p.display(), MAX_INPUT_BYTES / 1024 / 1024))); }
            let base = p.file_name().and_then(|n| n.to_str()).filter(|n| !n.is_empty()).unwrap_or("file").to_string();
            let name = unique(&names, &base);
            let to = dir.join("in").join(&name);
            std::fs::copy(p, &to).map_err(disk)?;
            let mut perm = std::fs::metadata(&to).map_err(disk)?.permissions();
            perm.set_readonly(true);
            std::fs::set_permissions(&to, perm).map_err(disk)?;
            names.push(name);
        }
        Ok(())
    }

    fn spawn(&self, dir: &Path, limits: &Limits) -> Result<Outcome, BoxError> {
        #[cfg(unix)]
        { linux::spawn(self, dir, limits) }
        #[cfg(windows)]
        { windows::spawn(self, dir, limits) }
    }
}

/// The full path of the Python to run: as given if it is a path, else looked up in PATH
/// ("python3", or "python" + ".exe" on Windows).
/// The environment block for a Windows process started with `CREATE_UNICODE_ENVIRONMENT`: `NAME=value`
/// strings, each ending in a NUL, sorted by name without regard to case (CreateProcess docs require the
/// order), and one more NUL at the end. A name given twice keeps the last value.
pub fn env_block(vars: &[(String, String)]) -> Vec<u16> {
    let mut v: Vec<(String, String)> = Vec::new();
    for (k, val) in vars {
        v.retain(|(old, _)| !old.eq_ignore_ascii_case(k));
        v.push((k.clone(), val.clone()));
    }
    v.sort_by_key(|(k, _)| k.to_uppercase());
    let mut out: Vec<u16> = v.iter().flat_map(|(k, val)| format!("{k}={val}").encode_utf16().chain(Some(0)).collect::<Vec<u16>>()).collect();
    if out.is_empty() {
        out.push(0);
    }
    out.push(0);
    out
}

pub fn resolve_python(p: &Path) -> Result<PathBuf, BoxError> {
    let found = if p.components().count() > 1 || p.is_absolute() {
        Some(p.to_path_buf())
    } else {
        let exts: &[&str] = if cfg!(windows) { &["", ".exe"] } else { &[""] };
        std::env::var_os("PATH").and_then(|path| {
            std::env::split_paths(&path).flat_map(|d| exts.iter().map(move |e| d.join(format!("{}{e}", p.display())))).find(|f| f.is_file())
        })
    };
    found.and_then(|f| std::fs::canonicalize(f).ok()).ok_or_else(|| BoxError::NoPython(format!("{} not found", p.display())))
}

/// "rates.xlsx" taken → "rates (2).xlsx".
pub fn unique(taken: &[String], name: &str) -> String {
    if !taken.iter().any(|t| t.eq_ignore_ascii_case(name)) { return name.to_string(); }
    let (stem, ext) = match name.rfind('.') { Some(i) if i > 0 => (&name[..i], &name[i..]), _ => (name, "") };
    (2..).map(|n| format!("{stem} ({n}){ext}")).find(|c| !taken.iter().any(|t| t.eq_ignore_ascii_case(c))).unwrap()
}

fn list_out(out: &Path) -> Vec<OutFile> {
    let mut v = vec![];
    let mut stack = vec![(out.to_path_buf(), String::new())];
    while let Some((d, pre)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            let name = format!("{pre}{}", e.file_name().to_string_lossy());
            if ft.is_dir() && v.len() < 500 { stack.push((e.path(), format!("{name}/"))); }
            else if ft.is_file() { v.push(OutFile { name, size: e.metadata().map(|m| m.len()).unwrap_or(0) }); }
            // links are never listed: the app copies plain files only
        }
    }
    v.sort_by(|a, b| a.name.cmp(&b.name));
    v.truncate(200);
    v
}

fn remove_dir(d: &Path) -> std::io::Result<()> {
    // read-only copies must be made writable before Windows lets them go
    let mut stack = vec![d.to_path_buf()];
    while let Some(x) = stack.pop() {
        if let Ok(rd) = std::fs::read_dir(&x) {
            for e in rd.flatten() {
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) { stack.push(e.path()); }
                else if let Ok(m) = e.metadata() { let mut p = m.permissions(); if p.readonly() { #[allow(clippy::permissions_set_readonly_false)] p.set_readonly(false); let _ = std::fs::set_permissions(e.path(), p); } }
            }
        }
    }
    std::fs::remove_dir_all(d)
}

/// Reads a pipe to the end, keeping at most `cap` bytes (the rest is read and dropped, so the
/// program never blocks on a full pipe). Returns (text, was cut). Line ends come back as "\n" on
/// every computer (Windows writes "\r\n"), so the AI, the checks and the tests see the same text.
pub(crate) fn read_capped(mut r: impl std::io::Read, cap: usize) -> (String, bool) {
    let mut kept = Vec::new();
    let mut buf = [0u8; 8192];
    let mut cut = false;
    while let Ok(n) = r.read(&mut buf) {
        if n == 0 { break; }
        let room = cap.saturating_sub(kept.len());
        if n > room { cut = true; }
        kept.extend_from_slice(&buf[..n.min(room)]);
    }
    (one_line_end(&String::from_utf8_lossy(&kept)), cut)
}

/// "\r\n" (Windows) → "\n". A lone "\r" (a progress line that rewrites itself) is kept.
pub fn one_line_end(s: &str) -> String { s.replace("\r\n", "\n") }
