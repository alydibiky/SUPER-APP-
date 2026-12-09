//! OCR-U4/U5 (Ali's OK 2026-12-08 on the combined page): the scanned-page reader, downloaded only after Ali says yes.
//! 122.6 MB, every part pinned in `app/engine/catalog/ocr.json` (exact version, size, SHA-256; all MIT / BSD / Apache-2.0).
//!
//! Where things live: `<app data>/packs/ocr/`
//! - `wheels/*.whl`: the reader's Python parts (checked by SHA-256), unpacked here by Rust into `lib/`
//!   (a wheel is a zip: nothing is installed into Windows or into the app's own Python);
//! - `models/`: the Arabic + English model (PP-OCRv5) and its letter list (`inference.yml`);
//! - `installed.json`: written last, only when every file is there and checked; until then the pack is "missing".
//! Removing the pack deletes only this folder: every page already read stays in its library.
use serde::Serialize;
use serde_json::Value;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use superapp_engine::download::{self, Fetch, Job};

pub const CATALOG: &str = include_str!("../../../engine/catalog/ocr.json");
/// A wheel may hold at most this much unpacked (OpenCV is the biggest, ~120 MB) and this many files.
const MAX_UNPACKED: u64 = 600 * 1024 * 1024;
const MAX_FILES: usize = 20_000;

#[derive(Clone, Debug, PartialEq)]
pub struct PackFile {
    pub url: String,
    /// the name inside the pack folder: "wheels/…" or "models/…"
    pub save_as: String,
    pub size: u64,
    pub sha256: String,
}

/// One row of the ask sheet (D2): what it is, its size and licence. The rows add up to the real download.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Part {
    pub what: String,
    pub size: u64,
    pub licence: String,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct PackView {
    /// missing | downloading | installing | installed | failed | paused
    pub state: String,
    pub have: u64,
    pub total: u64,
    /// "" | checksum | size | network | no_space | unpack | …
    pub error: String,
    pub parts: Vec<Part>,
    /// bytes on disk once installed (Settings · Add-ons: "Downloaded · 380 MB on disk")
    pub on_disk: u64,
}

/// The pack's files and the ask's rows, from the catalog.
pub fn from_catalog(json: &str) -> Result<(Vec<PackFile>, Vec<Part>), String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let rows = v["rows"].as_array().ok_or("rows")?;
    let mut parts: Vec<(String, Part)> = rows.iter().map(|r| {
        (r["id"].as_str().unwrap_or("").to_string(),
         Part { what: r["what"].as_str().unwrap_or("").into(), size: 0, licence: r["licence"].as_str().unwrap_or("").into() })
    }).collect();
    let mut files = vec![];
    for f in v["files"].as_array().ok_or("files")? {
        let save_as = f["save_as"].as_str().ok_or("save_as")?.to_string();
        if !safe_rel(&save_as) || !(save_as.starts_with("wheels/") || save_as.starts_with("models/")) { return Err(format!("bad save_as {save_as}")); }
        let file = PackFile {
            url: f["url"].as_str().ok_or("url")?.to_string(),
            save_as,
            size: f["size"].as_u64().ok_or("size")?,
            sha256: f["sha256"].as_str().ok_or("sha256")?.to_string(),
        };
        let row = f["row"].as_str().ok_or("row")?;
        let p = parts.iter_mut().find(|(id, _)| id == row).ok_or_else(|| format!("no row {row}"))?;
        p.1.size += file.size;
        files.push(file);
    }
    Ok((files, parts.into_iter().map(|(_, p)| p).collect()))
}

/// A relative path with no "..", no drive and no root: it can only land inside the folder it is joined to. Every
/// piece must also be a name Windows can hold (no NUL, no trailing space…), so such a wheel is refused cleanly.
fn safe_rel(p: &str) -> bool {
    let p = p.replace('\\', "/");
    // every piece a real name: no "", "." or ".." (a zip name "a/." or "a//b" is refused, not guessed at), no drive
    !p.is_empty() && !p.contains(':') && !p.contains('\0')
        && p.split('/').all(|s| !s.is_empty() && s != "." && s != ".." && crate::winname::windows_can_hold(s))
        && Path::new(&p).components().all(|c| matches!(c, Component::Normal(_)))
}

fn dir_size(p: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(p) else { return 0 };
    rd.flatten().map(|e| match e.file_type() {
        Ok(t) if t.is_dir() => dir_size(&e.path()),
        Ok(_) => e.metadata().map(|m| m.len()).unwrap_or(0),
        Err(_) => 0,
    }).sum()
}

/// Unpack one wheel into `out`: names that would climb out (../, C:\, /abs) are refused, sizes are capped.
pub fn unzip_into(wheel: &Path, out: &Path, budget: &mut u64) -> Result<usize, String> {
    let f = std::fs::File::open(wheel).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|_| "unpack".to_string())?;
    if z.len() > MAX_FILES { return Err("unpack".into()); }
    let mut n = 0;
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|_| "unpack".to_string())?;
        if e.is_dir() { continue; }
        let name = e.name().map_err(|_| "unpack".to_string())?.to_string();
        if !safe_rel(&name) { return Err("unpack".into()); }
        let dest = out.join(name.replace('\\', "/"));
        if let Some(d) = dest.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        let mut w = std::fs::File::create(&dest).map_err(|e| e.to_string())?;
        // the sizes inside a zip can lie: count what is really written
        let got = std::io::copy(&mut e.by_ref().take(*budget + 1), &mut w).map_err(|e| e.to_string())?;
        if got > *budget { return Err("unpack".into()); }
        *budget -= got;
        n += 1;
    }
    Ok(n)
}

pub struct OcrPack {
    pub dir: PathBuf,
    pub files: Vec<PackFile>,
    pub parts: Vec<Part>,
    state: Mutex<PackView>,
    pub cancel: AtomicBool,
}

impl OcrPack {
    pub fn new(dir: PathBuf, files: Vec<PackFile>, parts: Vec<Part>) -> Self {
        let p = OcrPack { dir, files, parts, state: Mutex::new(PackView::default()), cancel: AtomicBool::new(false) };
        let s = if p.installed() { "installed" } else { "missing" };
        *p.state.lock().unwrap() = PackView { state: s.into(), total: p.total(), ..Default::default() };
        p
    }

    pub fn total(&self) -> u64 { self.files.iter().map(|f| f.size).sum() }
    /// what library.py gets as `ocr_dir` (it reads lib/ and models/)
    pub fn lib(&self) -> PathBuf { self.dir.join("lib") }

    /// Installed = the marker written after every check, the unpacked reader, and the model files at their sizes.
    pub fn installed(&self) -> bool {
        self.dir.join("installed.json").is_file()
            && self.lib().join("rapidocr").join("__init__.py").is_file()
            && self.files.iter().filter(|f| f.save_as.starts_with("models/")).all(|f| std::fs::metadata(self.dir.join(&f.save_as)).map(|m| m.len() == f.size).unwrap_or(false))
    }

    pub fn view(&self) -> PackView {
        let mut v = self.state.lock().unwrap().clone();
        v.parts = self.parts.clone();
        if v.state == "installed" { v.on_disk = dir_size(&self.dir); }
        v
    }

    fn set(&self, f: impl FnOnce(&mut PackView)) { f(&mut self.state.lock().unwrap()); }

    /// Download every file (resuming), check each, unpack the wheels, then write the marker.
    /// A file that fails its check is deleted by the downloader and nothing is marked installed.
    pub fn get(&self, fetch: &dyn Fetch, free: Option<u64>, pause: Duration) -> Result<(), String> {
        if self.installed() { self.set(|v| v.state = "installed".into()); return Ok(()); }
        self.cancel.store(false, Ordering::SeqCst);
        let total = self.total();
        self.set(|v| { v.state = "downloading".into(); v.error.clear(); v.total = total; });
        let r = self.fetch_all(fetch, free, pause).and_then(|_| self.unpack());
        match &r {
            Ok(()) => self.set(|v| { v.state = "installed".into(); v.have = total; }),
            Err(e) if e == "cancelled" => self.set(|v| v.state = "paused".into()),
            Err(e) => { let e = e.clone(); self.set(|v| { v.state = "failed".into(); v.error = e; }) }
        }
        r
    }

    fn fetch_all(&self, fetch: &dyn Fetch, free: Option<u64>, pause: Duration) -> Result<(), String> {
        std::fs::create_dir_all(self.dir.join("wheels")).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(self.dir.join("models")).map_err(|e| e.to_string())?;
        let mut done = 0u64;
        for f in &self.files {
            let job = Job { url: f.url.clone(), dest: self.dir.join(&f.save_as), size: f.size, sha256: f.sha256.clone() };
            let base = done;
            let r = download::download(&job, fetch, free, &self.cancel, pause, &mut |have, _| self.set(|v| v.have = base + have));
            match r {
                Ok(_) => {}
                Err(download::DlError::Cancelled { .. }) => return Err("cancelled".into()),
                Err(download::DlError::ChecksumMismatch { .. }) => return Err("checksum".into()),
                Err(download::DlError::SizeMismatch { .. }) => return Err("size".into()),
                Err(download::DlError::NoSpace { .. }) => return Err("no_space".into()),
                Err(download::DlError::Network(_)) => return Err("network".into()),
                Err(e) => return Err(format!("{e:?}")),
            }
            done += f.size;
            self.set(|v| v.have = done);
        }
        Ok(())
    }

    /// Every wheel into `lib.new/`, then swapped in whole: a half unpack is never used.
    fn unpack(&self) -> Result<(), String> {
        self.set(|v| v.state = "installing".into());
        let new = self.dir.join("lib.new");
        let _ = std::fs::remove_dir_all(&new);
        std::fs::create_dir_all(&new).map_err(|e| e.to_string())?;
        let mut budget = MAX_UNPACKED;
        for f in self.files.iter().filter(|f| f.save_as.starts_with("wheels/")) {
            // checked once more right before use: the file on disk is the one that passed the check
            if crate_sha(&self.dir.join(&f.save_as))? != f.sha256 { let _ = std::fs::remove_dir_all(&new); return Err("checksum".into()); }
            if let Err(e) = unzip_into(&self.dir.join(&f.save_as), &new, &mut budget) { let _ = std::fs::remove_dir_all(&new); return Err(e); }
        }
        if !new.join("rapidocr").join("__init__.py").is_file() { let _ = std::fs::remove_dir_all(&new); return Err("unpack".into()); }
        let _ = std::fs::remove_dir_all(self.lib());
        std::fs::rename(&new, self.lib()).map_err(|e| e.to_string())?;
        // the wheels are not needed once unpacked (the lib/ copy is what runs)
        let _ = std::fs::remove_dir_all(self.dir.join("wheels"));
        let marker = serde_json::json!({ "files": self.files.iter().map(|f| (&f.save_as, &f.sha256)).collect::<Vec<_>>() });
        std::fs::write(self.dir.join("installed.json"), serde_json::to_vec(&marker).unwrap()).map_err(|e| e.to_string())
    }

    /// Remove… (asked first on the screen): this folder only. Pages already read stay in their libraries.
    pub fn remove(&self) -> Result<(), String> {
        let _ = std::fs::remove_file(self.dir.join("installed.json"));
        if self.dir.exists() { std::fs::remove_dir_all(&self.dir).map_err(|e| e.to_string())?; }
        self.set(|v| { v.state = "missing".into(); v.have = 0; v.error.clear(); });
        Ok(())
    }
}

fn crate_sha(p: &Path) -> Result<String, String> {
    use sha2::Digest;
    let mut f = std::fs::File::open(p).map_err(|e| e.to_string())?;
    let mut h = sha2::Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect())
}
