//! The model list (`catalog/team_p.json`): which models the app knows, their jobs, licences and
//! files (exact size + SHA-256, pinned to a Hugging Face commit). Code reads it; nothing is guessed.
//!
//! Folders: a download goes to `<downloads>/<id>/`; only when every file is checked does the folder
//! move to `<models>/<id>/` (one rename), where the engine finds it. So the engine never sees half a model.

use crate::choose::{Job, Team, ALL_JOBS};
use crate::download;
use std::path::{Path, PathBuf};

pub const TEAM_P: &str = include_str!("../catalog/team_p.json");
/// The meaning model for web search (R3), apart from Team P so the chooser never picks it for chat.
pub const MEANING: &str = include_str!("../catalog/meaning.json");
/// The Transcriber's speech model (TR-U1), apart from Team P so the chooser never picks it for chat.
pub const SPEECH: &str = include_str!("../catalog/speech.json");
/// JS3: Jais-ASR for Arabic notes; it runs in its own patched engine (engine-jais/), never in the router.
pub const SPEECH_JAIS: &str = include_str!("../catalog/speech_jais.json");

/// Engine settings the app sets itself; a model list may never set them.
const ENGINE_KEYS_APP_SETS: [&str; 10] = ["model", "m", "mmproj", "host", "port", "alias", "a", "api-key", "load-on-startup", "embeddings"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub jobs: Vec<Job>,
    pub helper_of: Option<String>,
    pub pinned: bool,
    pub repo: String,
    pub commit: String,
    pub licence: String,
    pub licence_note: [String; 2], // English, Arabic
    pub files: Vec<FileEntry>,
    /// Extra engine settings for this model only (llama.cpp argument → value), written into the
    /// engine's preset file. B3-U2: the brain keeps its big lookup table in normal memory.
    pub engine: Vec<(String, String)>,
    /// Bytes the engine keeps in normal memory, not on the graphics chip ("cpu_bytes" in the list; 0 = none).
    /// Measured from the GGUF file's own tensor table, never guessed (Ali's PX13, 2026-12-10: the brain's
    /// 78.7 GB download was counted against 64 GB of GPU memory, though 26.8 GB of it stays in normal memory).
    pub cpu_bytes: u64,
}

impl Model {
    pub fn total_bytes(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }
    /// The download size (disk).
    pub fn size_mb(&self) -> u64 {
        self.total_bytes().div_ceil(1024 * 1024)
    }
    /// What the model takes in GPU memory: the download minus what stays in normal memory. The one number
    /// the memory planner uses for a model that is not loaded yet.
    pub fn gpu_mb(&self) -> u64 {
        self.total_bytes().saturating_sub(self.cpu_bytes).div_ceil(1024 * 1024)
    }
    /// Pinned to the commit, so the bytes can never change under us.
    pub fn url(&self, f: &FileEntry) -> String {
        format!("https://huggingface.co/{}/resolve/{}/{}", self.repo, self.commit, f.path)
    }
}

/// The file name on disk: the last part of the path ("Q2_0/x.gguf" → "x.gguf").
pub fn local_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn job_from(s: &str) -> Option<Job> {
    ALL_JOBS.iter().copied().find(|j| format!("{j:?}") == s)
}

fn hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Read and check a model list. Every rule here protects a download or a load.
pub fn parse(text: &str) -> Result<Vec<Model>, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("bad JSON: {e}"))?;
    let list = v.get("models").and_then(|m| m.as_array()).ok_or("no models list")?;
    let mut out: Vec<Model> = Vec::new();
    for m in list {
        let s = |k: &str| m.get(k).and_then(|x| x.as_str()).map(str::to_string);
        let id = s("id").ok_or("a model without id")?;
        let e = |msg: &str| format!("{id}: {msg}");
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
            return Err(e("id must be lower-case letters, digits or '-' (it is a folder name)"));
        }
        if out.iter().any(|o| o.id == id) { return Err(e("id used twice")); }
        let mut jobs = Vec::new();
        for j in m.get("jobs").and_then(|x| x.as_array()).ok_or_else(|| e("no jobs list"))? {
            let name = j.as_str().ok_or_else(|| e("job is not text"))?;
            jobs.push(job_from(name).ok_or_else(|| e(&format!("unknown job {name}")))?);
        }
        let commit = s("commit").ok_or_else(|| e("no commit"))?;
        if !hex(&commit, 40) { return Err(e("commit must be 40 lower-case hex characters")); }
        let note = m.get("licence_note").and_then(|x| x.as_array()).ok_or_else(|| e("no licence_note"))?;
        let note: Vec<String> = note.iter().filter_map(|x| x.as_str().map(str::to_string)).collect();
        if note.len() != 2 { return Err(e("licence_note needs English and Arabic")); }
        let mut files = Vec::new();
        for f in m.get("files").and_then(|x| x.as_array()).ok_or_else(|| e("no files"))? {
            let path = f.get("path").and_then(|x| x.as_str()).ok_or_else(|| e("file without path"))?.to_string();
            let size = f.get("size").and_then(|x| x.as_u64()).filter(|s| *s > 0).ok_or_else(|| e("file size missing or 0"))?;
            let sha256 = f.get("sha256").and_then(|x| x.as_str()).ok_or_else(|| e("file without sha256"))?.to_string();
            if !hex(&sha256, 64) { return Err(e(&format!("{path}: sha256 must be 64 lower-case hex characters"))); }
            if !path.ends_with(".gguf") || path.contains("..") || path.starts_with('/') || path.contains('\\') {
                return Err(e(&format!("{path}: must be a plain .gguf path")));
            }
            files.push(FileEntry { path, size, sha256 });
        }
        if files.is_empty() { return Err(e("no files")); }
        let names: Vec<&str> = files.iter().map(|f| local_name(&f.path)).collect();
        if names.iter().enumerate().any(|(i, n)| names[..i].contains(n)) { return Err(e("two files with the same name")); }
        // llama.cpp: exactly one main file (or a full set of parts); vision files start with "mmproj".
        let main: Vec<&&str> = names.iter().filter(|n| !n.starts_with("mmproj")).collect();
        if main.is_empty() { return Err(e("no main model file")); }
        if names.iter().filter(|n| n.starts_with("mmproj")).count() > 1 { return Err(e("more than one vision file")); }
        // A name like "-00002-of-00002.gguf" is a part: then ALL parts must be there, even if only one
        // file is listed (found by the generator: a lone "part 2 of 2" was accepted).
        let is_part = |n: &str| n.len() > 20 && n.ends_with(".gguf") && n[n.len() - 20..].starts_with('-') && n[n.len() - 14..].starts_with("-of-");
        if main.len() > 1 || main.iter().any(|n| is_part(n)) {
            // all parts "-0000k-of-0000n" present, k = 1..n
            let n = main.len();
            for k in 1..=n {
                let tag = format!("-{k:05}-of-{n:05}.gguf");
                if main.iter().filter(|m| m.ends_with(&tag)).count() != 1 { return Err(e(&format!("part {k} of {n} missing or doubled"))); }
            }
        }
        let mut engine = Vec::new();
        if let Some(map) = m.get("engine") {
            for (k, v) in map.as_object().ok_or_else(|| e("engine must be a map"))? {
                let v = v.as_str().ok_or_else(|| e(&format!("engine {k}: value is not text")))?;
                // keys are plain llama.cpp argument names; never one the app itself sets (which model,
                // where, which port): those would point the engine at the wrong file or the wrong door
                if k.is_empty() || !k.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') || k.starts_with('-') {
                    return Err(e(&format!("engine key {k}: lower-case letters, digits or '-'")));
                }
                if ENGINE_KEYS_APP_SETS.iter().any(|x| k == x || k.starts_with("models-") || k.starts_with("hf-")) {
                    return Err(e(&format!("engine key {k}: the app sets this itself")));
                }
                // one line, nothing that could start a new section or a comment in the preset file
                if v.trim().is_empty() || v.trim() != v || v.chars().any(|c| c.is_control() || c == '[' || c == ']' || c == ';' || c == '#') {
                    return Err(e(&format!("engine {k}: value must be one plain line")));
                }
                engine.push((k.clone(), v.to_string()));
            }
        }
        // cpu_bytes: only with an engine rule that really keeps tensors in normal memory, and never all of it
        let cpu_bytes = match m.get("cpu_bytes") {
            None => 0,
            Some(x) => x.as_u64().ok_or_else(|| e("cpu_bytes must be a whole number of bytes"))?,
        };
        if cpu_bytes > 0 {
            if !engine.iter().any(|(k, v)| k == "override-tensor" && v.contains("=CPU")) {
                return Err(e("cpu_bytes needs an engine override-tensor rule that keeps tensors on the CPU"));
            }
            let total: u64 = files.iter().map(|f| f.size).sum();
            let vision: u64 = files.iter().filter(|f| local_name(&f.path).starts_with("mmproj")).map(|f| f.size).sum();
            if cpu_bytes >= total - vision { return Err(e("cpu_bytes must be less than the model's own files")); }
        }
        out.push(Model {
            id: id.clone(),
            name: s("name").ok_or_else(|| e("no name"))?,
            jobs,
            helper_of: s("helper_of"),
            pinned: m.get("pinned").and_then(|x| x.as_bool()).ok_or_else(|| e("no pinned"))?,
            repo: s("repo").filter(|r| r.split('/').count() == 2).ok_or_else(|| e("repo must be owner/name"))?,
            commit,
            licence: s("licence").ok_or_else(|| e("no licence"))?,
            licence_note: [note[0].clone(), note[1].clone()],
            files,
            engine,
            cpu_bytes,
        });
    }
    for m in &out {
        if let Some(h) = &m.helper_of {
            if !out.iter().any(|o| &o.id == h) { return Err(format!("{}: helper_of {h} is not in the list", m.id)); }
        }
    }
    Ok(out)
}

/// The chooser's team: for each job, the models that list it, in list order.
pub fn team(models: &[Model]) -> Team {
    ALL_JOBS.iter().map(|j| (*j, models.iter().filter(|m| m.jobs.contains(j)).map(|m| m.id.clone()).collect())).collect()
}

/// A model is installed when its folder holds every file with the exact size (the SHA-256 was
/// checked when it was downloaded, before the folder was moved in).
pub fn is_installed(model: &Model, models_dir: &Path) -> bool {
    model.files.iter().all(|f| {
        std::fs::metadata(models_dir.join(&model.id).join(local_name(&f.path))).map(|md| md.is_file() && md.len() == f.size).unwrap_or(false)
    })
}

pub fn installed(models: &[Model], models_dir: &Path) -> Vec<(String, u64)> {
    models.iter().filter(|m| is_installed(m, models_dir)).map(|m| (m.id.clone(), m.gpu_mb())).collect()
}

/// The download jobs for one model (into `<downloads>/<id>/`).
pub fn download_jobs(model: &Model, downloads_dir: &Path) -> Vec<download::Job> {
    model.files.iter().map(|f| download::Job {
        url: model.url(f),
        dest: downloads_dir.join(&model.id).join(local_name(&f.path)),
        size: f.size,
        sha256: f.sha256.clone(),
    }).collect()
}

/// Where an older version of a model is kept: beside the models folder (so the engine never sees it),
/// in `old_models/<id>-<stamp>/`. Nothing is deleted here; freeing that space is Ali's choice.
pub fn old_dir(models_dir: &Path) -> PathBuf {
    models_dir.with_file_name("old_models")
}

/// Files in `<dir>/<id>/` that belong to no file of the current list (and are not its `.part`):
/// an older version's files, or a half download of them. Sorted, so the log is the same every time.
pub fn stray_files(model: &Model, dir: &Path) -> Vec<PathBuf> {
    let ours = |name: &str| model.files.iter().any(|f| { let l = local_name(&f.path); name == l || name.strip_suffix(".part") == Some(l) });
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir.join(&model.id)).map(|rd| {
        rd.flatten().filter(|e| !ours(&e.file_name().to_string_lossy())).map(|e| e.path()).collect()
    }).unwrap_or_default();
    out.sort();
    out
}

fn size_of(p: &Path) -> u64 {
    match std::fs::symlink_metadata(p) {
        Ok(m) if m.is_dir() => std::fs::read_dir(p).map(|rd| rd.flatten().map(|e| size_of(&e.path())).sum()).unwrap_or(0),
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

/// A new, empty-named folder `<old>/<id>-<stamp>` (`-2`, `-3`… if it is taken).
fn fresh(old: &Path, id: &str, stamp: &str) -> PathBuf {
    (1..).map(|k| old.join(if k == 1 { format!("{id}-{stamp}") } else { format!("{id}-{stamp}-{k}") })).find(|p| !p.exists()).unwrap()
}

/// What was kept aside: the folder it is in now, and its size in bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept { pub folder: PathBuf, pub bytes: u64 }

/// Move `paths` (files or folders) into one new folder under `old`, keeping their names. Nothing is
/// deleted: a move that fails leaves the rest where it was and says which.
pub fn set_aside(id: &str, paths: &[PathBuf], old: &Path, stamp: &str) -> Result<Option<Kept>, String> {
    if paths.is_empty() { return Ok(None); }
    let folder = fresh(old, id, stamp);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let mut bytes = 0;
    for p in paths {
        let name = p.file_name().ok_or_else(|| format!("no name: {}", p.display()))?;
        let n = size_of(p);
        std::fs::rename(p, folder.join(name)).map_err(|e| format!("{}: {e}", p.display()))?;
        bytes += n;
    }
    Ok(Some(Kept { folder, bytes }))
}

/// The result of moving a model in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovedIn { pub to: PathBuf, pub kept: Option<Kept> }

/// After every file of `model` is downloaded and checked: move its folder in, in one step.
/// An older version already in the models folder (same id, files that don't match the list) is moved to
/// `old` first, never deleted (found for B3: the 2-bit brain's folder blocked the 3.5-bit one).
pub fn move_in(model: &Model, downloads_dir: &Path, models_dir: &Path, old: &Path, stamp: &str) -> Result<MovedIn, String> {
    let from = downloads_dir.join(&model.id);
    let to = models_dir.join(&model.id);
    if !is_installed(model, downloads_dir) { return Err(format!("{}: not every file is downloaded and checked", model.id)); }
    if is_installed(model, models_dir) { return Err(format!("{}: already in the models folder", model.id)); }
    // nothing else (no .part, no stray files) may be moved in with it
    for entry in std::fs::read_dir(&from).map_err(|e| e.to_string())? {
        let name = entry.map_err(|e| e.to_string())?.file_name().to_string_lossy().to_string();
        if !model.files.iter().any(|f| local_name(&f.path) == name) { return Err(format!("{}: unexpected file {name}", model.id)); }
    }
    let kept = if std::fs::symlink_metadata(&to).is_ok() {
        set_aside(&model.id, std::slice::from_ref(&to), old, stamp).map_err(|e| format!("{}: old version in use? {e}", model.id))?
    } else { None };
    std::fs::create_dir_all(models_dir).map_err(|e| e.to_string())?;
    std::fs::rename(&from, &to).map_err(|e| e.to_string())?;
    Ok(MovedIn { to, kept })
}

/// The engine's preset file (`--models-preset`), one section per installed model. Each section names
/// the model's own files (so an old file left in the folder can never be loaded by mistake) and adds
/// its `engine` settings. Models not installed get no section: llama.cpp would list them as broken.
/// The meaning model's section (R3) is added by the caller. "" when nothing is installed.
pub fn router_presets(models: &[Model], models_dir: &Path) -> String {
    let path = |m: &Model, f: &FileEntry| models_dir.join(&m.id).join(local_name(&f.path)).to_string_lossy().replace('\\', "/");
    let mut out = String::new();
    for m in models.iter().filter(|m| is_installed(m, models_dir)) {
        out.push_str(&format!("[{}]\n", m.id));
        // the main file: part 1 of a split model, else the one file that is not the vision file
        let main = m.files.iter().find(|f| local_name(&f.path).contains("-00001-of-"))
            .or_else(|| m.files.iter().find(|f| !local_name(&f.path).starts_with("mmproj")));
        let vision = m.files.iter().find(|f| local_name(&f.path).starts_with("mmproj"));
        for (k, f) in [("model", main), ("mmproj", vision)] {
            // A path llama.cpp's preset reader would cut short is left out: the engine still finds the
            // files in the model's own folder by itself.
            if let Some(p) = f.map(|f| path(m, f)).filter(|p| ini_safe(p)) {
                out.push_str(&format!("{k} = {p}\n"));
            }
        }
        for (k, v) in &m.engine {
            out.push_str(&format!("{k} = {v}\n"));
        }
        out.push('\n');
    }
    out
}

/// A value llama.cpp's preset reader keeps whole: one line, no `;` or `#` (they start a comment
/// there, even in the middle of a line), no space at either end.
pub fn ini_safe(v: &str) -> bool {
    !v.is_empty() && v.trim() == v && !v.chars().any(|c| c.is_control() || c == ';' || c == '#')
}
