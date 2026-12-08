//! TR-U6 (Ali's OK 2026-12-07): the speaker pack — who spoke when, so each line of a transcript gets a name.
//! About 54 MB, downloaded only after Ali says yes (the screen asks first, with each part, its size and licence).
//!
//! Where things live: `<app data>/packs/speakers/`
//! - `segmentation.onnx`, `embedding.onnx`, `LICENSE-segmentation`: the two small models (checked by SHA-256);
//! - `wheels/*.whl`: the speaker library for Python (checked by SHA-256), unpacked into `site/` by `speakers.py`
//!   (a wheel is a zip: nothing is installed into Windows or into the app's own Python);
//! - `installed.json`: written last, only when every file is there and checked; until then the pack is "missing".
//! Every file goes through `superapp_engine::download` (resume, size check, SHA-256 before use).
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use superapp_engine::download::{self, Fetch, Job};

pub const CATALOG: &str = include_str!("../../../engine/catalog/speakers.json");

#[derive(Clone, Debug, PartialEq)]
pub struct PackFile {
    pub url: String,
    /// the name inside the pack folder ("wheels/…" for the Python parts)
    pub save_as: String,
    pub size: u64,
    pub sha256: String,
}

/// One row of the "Name the speakers?" ask: what it does, its size and licence.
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
    pub error: String,
    pub parts: Vec<Part>,
}

/// The pack's files and the ask's rows, from the catalog (`app/engine/catalog/speakers.json`).
pub fn from_catalog(json: &str) -> Result<(Vec<PackFile>, Vec<Part>), String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let m = &v["models"][0];
    let (mut files, mut parts) = (vec![], vec![]);
    for p in m["parts"].as_array().ok_or("parts")? {
        let (repo, commit) = (p["repo"].as_str().ok_or("repo")?, p["commit"].as_str().ok_or("commit")?);
        let mut size = 0;
        for f in p["files"].as_array().ok_or("files")? {
            let path = f["path"].as_str().ok_or("path")?;
            let file = PackFile {
                url: format!("https://huggingface.co/{repo}/resolve/{commit}/{path}"),
                save_as: f["save_as"].as_str().unwrap_or(path).to_string(),
                size: f["size"].as_u64().ok_or("size")?,
                sha256: f["sha256"].as_str().ok_or("sha256")?.to_string(),
            };
            size += file.size;
            files.push(file);
        }
        parts.push(Part { what: p["what"].as_str().unwrap_or("").into(), size, licence: p["licence"].as_str().unwrap_or("").into() });
    }
    let py = &m["python"];
    let mut size = 0;
    for w in py["wheels"].as_array().ok_or("wheels")? {
        let file = PackFile {
            url: w["url"].as_str().ok_or("url")?.to_string(),
            save_as: format!("wheels/{}", w["file"].as_str().ok_or("file")?),
            size: w["size"].as_u64().ok_or("size")?,
            sha256: w["sha256"].as_str().ok_or("sha256")?.to_string(),
        };
        size += file.size;
        files.push(file);
    }
    parts.insert(0, Part { what: "Speaker finder (sherpa-onnx)".into(), size, licence: py["licence"].as_str().unwrap_or("").into() });
    Ok((files, parts))
}

pub struct SpeakerPack {
    pub dir: PathBuf,
    pub files: Vec<PackFile>,
    pub parts: Vec<Part>,
    pub python: PathBuf,
    /// speakers.py
    pub script: PathBuf,
    state: Mutex<PackView>,
    pub cancel: AtomicBool,
}

impl SpeakerPack {
    pub fn new(dir: PathBuf, files: Vec<PackFile>, parts: Vec<Part>, python: PathBuf, script: PathBuf) -> Self {
        let p = SpeakerPack { dir, files, parts, python, script, state: Mutex::new(PackView::default()), cancel: AtomicBool::new(false) };
        let s = if p.installed() { "installed" } else { "missing" };
        *p.state.lock().unwrap() = PackView { state: s.into(), total: p.total(), ..Default::default() };
        p
    }

    pub fn total(&self) -> u64 { self.files.iter().map(|f| f.size).sum() }
    pub fn site(&self) -> PathBuf { self.dir.join("site") }

    /// Installed = the marker written after every check, the models at their sizes, and the unpacked library.
    pub fn installed(&self) -> bool {
        self.dir.join("installed.json").is_file()
            && self.site().join("sherpa_onnx").join("__init__.py").is_file()
            && self.files.iter().filter(|f| !f.save_as.starts_with("wheels/")).all(|f| std::fs::metadata(self.dir.join(&f.save_as)).map(|m| m.len() == f.size).unwrap_or(false))
    }

    pub fn view(&self) -> PackView {
        let mut v = self.state.lock().unwrap().clone();
        v.parts = self.parts.clone();
        v
    }

    fn set(&self, f: impl FnOnce(&mut PackView)) { f(&mut self.state.lock().unwrap()); }

    /// Download every file (resuming), check each, unpack the Python parts, then write the marker.
    /// `free` = the disk's free bytes (None = not checked).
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

    fn unpack(&self) -> Result<(), String> {
        self.set(|v| v.state = "installing".into());
        let wheels: Vec<PathBuf> = self.files.iter().filter(|f| f.save_as.starts_with("wheels/")).map(|f| self.dir.join(&f.save_as)).collect();
        let mut cmd = std::process::Command::new(&self.python);
        cmd.arg("-I").arg(&self.script);
        let spec = serde_json::json!({ "op": "install", "wheels": wheels, "site": self.site() });
        let r = crate::file_tool::run_json(cmd, &spec.to_string(), Duration::from_secs(600))?;
        if let Some(e) = r["error"].as_str() { return Err(e.to_string()); }
        std::fs::write(self.dir.join("installed.json"), serde_json::to_vec(&serde_json::json!({ "files": self.files.iter().map(|f| (&f.save_as, &f.sha256)).collect::<Vec<_>>() })).unwrap())
            .map_err(|e| e.to_string())
    }

    /// Remove the pack (asked first on the screen): its folder only. Transcripts keep the names they already have.
    pub fn remove(&self) -> Result<(), String> {
        let _ = std::fs::remove_file(self.dir.join("installed.json"));
        std::fs::remove_dir_all(&self.dir).map_err(|e| e.to_string())?;
        self.set(|v| { v.state = "missing".into(); v.have = 0; v.error.clear(); });
        Ok(())
    }

    /// Who spoke when in `wav`; the lines come back with "speaker" set (text and times unchanged).
    pub fn name(&self, wav: &Path, lines: &[crate::transcriber_desk::Line]) -> Result<Vec<crate::transcriber_desk::Line>, String> {
        if !self.installed() { return Err("no_pack".into()); }
        let mut cmd = std::process::Command::new(&self.python);
        cmd.arg("-I").arg(&self.script);
        let spec = serde_json::json!({ "op": "name", "wav": wav, "lines": lines, "site": self.site(), "models": self.dir });
        let r = crate::file_tool::run_json(cmd, &spec.to_string(), Duration::from_secs(6 * 60 * 60))?;
        if let Some(e) = r["error"].as_str() { return Err(e.to_string()); }
        let got: Vec<crate::transcriber_desk::Line> = serde_json::from_value(r["lines"].clone()).map_err(|e| e.to_string())?;
        // code checks: the same lines, in the same order, with the same text and times; only names added
        if got.len() != lines.len() || got.iter().zip(lines).any(|(a, b)| a.text != b.text || a.start != b.start || a.end != b.end) {
            return Err("names_changed_text".into());
        }
        Ok(got)
    }
}
