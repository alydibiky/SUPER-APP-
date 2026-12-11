//! Files organizer (Ali's OK OR1–OR4 + LC8, mockups/phase56_combined.html + like_claude_combined.html): the laptop
//! side. The exact parts live in sidecar/organizer/organizer.py (tested: plan → move → undo, never overwrites, never
//! deletes; exact copies by fingerprint; the Recycle Bin and back). This file only
//! - lets the screen work on a folder inside Ali's own user folder (Downloads, Documents, Desktop…), never Windows,
//!   the programs, AppData, a drive's root or the app's own data;
//! - keeps the undo logs in the app's folder (organizer/), named by the app, so the screen can't point at other files;
//! - asks the laptop's own model to suggest groups from the file names (code checks and does the moving).
//! Nothing leaves the laptop.

use crate::local_model::{AppModel, Model};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::AtomicBool;

pub struct OrganizeDesk { pub python: PathBuf, pub script: PathBuf, pub logs: PathBuf, pub home: PathBuf, pub app_data: PathBuf }

/// Why this folder can't be organized (None = it can). Pure, so it is tested without Windows.
pub fn folder_problem(folder: &Path, home: &Path, app_data: &Path) -> Option<&'static str> {
    if !folder.is_absolute() { return Some("not_a_full_path"); }
    let s = folder.to_string_lossy().replace('\\', "/").to_lowercase();
    if s.split('/').any(|p| p == "..") { return Some("not_a_full_path"); }
    if folder.parent().is_none() || s.trim_end_matches('/').len() <= 3 { return Some("a_whole_drive"); }
    let under = |base: &Path| { let b = base.to_string_lossy().replace('\\', "/").to_lowercase(); let b = b.trim_end_matches('/'); !b.is_empty() && (s == b || s.starts_with(&format!("{b}/"))) };
    if under(app_data) { return Some("the_apps_own_folder"); }
    let h = home.to_string_lossy().replace('\\', "/").to_lowercase();
    let h = h.trim_end_matches('/');
    if !under(home) || s.trim_end_matches('/') == h { return Some("outside_your_folders"); }
    // inside Ali's own folder, the programs' hidden data (AppData, ".something") is never organized; everything else
    // that is a system folder (Windows, Program Files, ProgramData, $Recycle.Bin) is outside his folder anyway
    let first = s[h.len()..].trim_start_matches('/').split('/').next().unwrap_or("");
    if first == "appdata" || first.starts_with('.') { return Some("a_system_folder"); }
    if !folder.is_dir() { return Some("no_such_folder"); }
    None
}

/// A log name the app made ("org-<ms>.json" / "del-<ms>.json"); anything else is refused.
pub fn log_ok(name: &str) -> bool {
    let n = name.strip_suffix(".json").unwrap_or("");
    (n.starts_with("org-") || n.starts_with("del-")) && n.len() > 4 && n[4..].chars().all(|c| c.is_ascii_digit())
}

pub const CMDS: [&str; 7] = ["plan", "apply", "undo", "undo_one", "dups", "trash", "restore"];

impl OrganizeDesk {
    fn py(&self, req: &Value) -> Result<Value, String> {
        let mut c = crate::code_tool::py_cmd(&self.python).arg(&self.script)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("helper: {e}"))?;
        c.stdin.take().ok_or("helper: no stdin")?.write_all(req.to_string().as_bytes()).map_err(|e| e.to_string())?;
        let out = c.wait_with_output().map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&out.stdout).map_err(|_| format!("helper: {}", String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("no answer")))?;
        if v["ok"] != true { return Err(v["error"].as_str().unwrap_or("refused").to_string()); }
        Ok(v["out"].clone())
    }
    fn check_folder(&self, f: &str) -> Result<(), String> {
        folder_problem(Path::new(f), &self.home, &self.app_data).map_or(Ok(()), |p| Err(p.to_string()))
    }
    /// One request from the screen, checked here first.
    pub fn call(&self, mut req: Value, now_ms: u64) -> Result<Value, String> {
        let cmd = req["cmd"].as_str().unwrap_or("").to_string();
        if !CMDS.contains(&cmd.as_str()) { return Err("bad_cmd".into()); }
        std::fs::create_dir_all(&self.logs).map_err(|e| e.to_string())?;
        match cmd.as_str() {
            "plan" | "dups" => self.check_folder(req["folder"].as_str().unwrap_or(""))?,
            "apply" | "trash" => {
                let f = req["plan"]["folder"].as_str().unwrap_or("").to_string();
                self.check_folder(&f)?;
                // every path in the plan must be inside that folder
                let inside = |p: &str| Path::new(p).starts_with(&f) && !p.replace('\\', "/").split('/').any(|x| x == "..");
                let paths: Vec<String> = if cmd == "apply" {
                    req["plan"]["moves"].as_array().cloned().unwrap_or_default().iter().flat_map(|m| [m["from"].as_str().unwrap_or("").to_string(), m["to"].as_str().unwrap_or("").to_string()]).collect()
                } else {
                    req["plan"]["groups"].as_array().cloned().unwrap_or_default().iter().flat_map(|g| std::iter::once(g["keep"].as_str().unwrap_or("").to_string()).chain(g["copies"].as_array().cloned().unwrap_or_default().iter().map(|c| c["path"].as_str().unwrap_or("").to_string()).collect::<Vec<_>>())).collect()
                };
                if paths.iter().any(|p| !inside(p)) { return Err("outside_the_folder".into()); }
                let name = format!("{}-{now_ms}.json", if cmd == "apply" { "org" } else { "del" });
                req["log"] = json!(self.logs.join(&name).to_string_lossy());
                let mut out = self.py(&req)?;
                out["log_id"] = json!(name);
                return Ok(out);
            }
            _ => {
                let id = req["log_id"].as_str().unwrap_or("");
                if !log_ok(id) { return Err("bad_log".into()); }
                req["log"] = json!(self.logs.join(id).to_string_lossy());
            }
        }
        self.py(&req)
    }
}

/// organizer.py next to the app (or the source folder while developing).
pub fn find_script(exe_dir: Option<PathBuf>) -> Option<PathBuf> {
    [
        exe_dir.map(|d| d.join("sidecar").join("organizer").join("organizer.py")),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("organizer").join("organizer.py")),
    ]
    .into_iter().flatten().find(|p| p.is_file())
}

fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }

#[tauri::command]
pub async fn organize(desk: tauri::State<'_, std::sync::Arc<OrganizeDesk>>, req: Value) -> Result<Value, String> {
    let d = desk.inner().clone();
    tauri::async_runtime::spawn_blocking(move || d.call(req, now_ms())).await.map_err(|e| e.to_string())?
}

/// OR1: the model suggests groups from the file names (the screen built the messages; code checks the answer).
#[tauri::command]
pub async fn organize_ask(app: tauri::AppHandle, msgs: Value) -> Result<String, String> {
    let m = crate::local_model::msgs_of(&msgs);
    if m.is_empty() || m.len() > 8 { return Err("bad_messages".into()); }
    tauri::async_runtime::spawn_blocking(move || AppModel(app).ask("organize", &m, 3000, &AtomicBool::new(false))).await.map_err(|e| e.to_string())?
}

/// The user's own folders the screen offers first (the ones that exist).
#[tauri::command]
pub fn organize_places(desk: tauri::State<'_, std::sync::Arc<OrganizeDesk>>) -> Vec<String> {
    ["Downloads", "Desktop", "Documents", "Pictures"].iter().map(|n| desk.home.join(n)).filter(|p| p.is_dir()).map(|p| p.to_string_lossy().to_string()).collect()
}

// ---- LC6 (Ali's NO1): files in the app like Notion. Every file is a row with Project, Crane, Type, Date and Tags;
// Type and Date come from the file (code), Project / Crane / Tags from the AI or Ali. The files stay where they are:
// only the app's own list (organizer/props.json) changes.

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Props { #[serde(default)] pub project: String, #[serde(default)] pub crane: String, #[serde(default)] pub tags: Vec<String>, #[serde(default)] pub by: String }

/// A row: the file's own facts + the kept props (props are kept per path; a file that changed keeps them).
#[derive(Debug, Clone, serde::Serialize)]
pub struct Row { pub path: String, pub name: String, pub size: u64, pub modified_ms: u64, pub kind: String, pub props: Props }

pub const KINDS: [(&str, &[&str]); 7] = [
    ("PDF", &["pdf"]), ("Document", &["doc", "docx", "txt", "rtf", "odt", "md"]), ("Spreadsheet", &["xls", "xlsx", "xlsm", "csv", "ods"]),
    ("Image", &["jpg", "jpeg", "png", "gif", "webp", "heic", "bmp", "tif", "tiff"]), ("Drawing", &["dwg", "dxf", "skp"]),
    ("Audio", &["mp3", "m4a", "wav", "ogg", "opus"]), ("Video", &["mp4", "mov", "mkv", "avi"]),
];
pub fn kind_of(name: &str) -> &'static str {
    let ext = Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    KINDS.iter().find(|(_, ex)| ex.contains(&ext.as_str())).map(|(k, _)| *k).unwrap_or("Other")
}

/// Clean props from the AI or the screen: short, no control marks, at most 8 tags (each once, case ignored).
pub fn clean_props(p: &Props) -> Props {
    // invisible direction marks / zero-width (the gate's own list) and control marks go first
    let c = |s: &str, n: usize| -> String { crate::action_gate::clean(s).chars().filter(|ch| !ch.is_control()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(n).collect() };
    let mut tags: Vec<String> = vec![];
    for t in &p.tags { let t = c(t.trim_start_matches('#'), 30); if !t.is_empty() && !tags.iter().any(|x| x.to_lowercase() == t.to_lowercase()) && tags.len() < 8 { tags.push(t); } }
    Props { project: c(&p.project, 60), crane: c(&p.crane, 60), tags, by: if p.by == "ai" { "ai".into() } else { "ali".into() } }
}

impl OrganizeDesk {
    fn props_file(&self) -> PathBuf { self.logs.join("props.json") }
    pub fn props_all(&self) -> std::collections::BTreeMap<String, Props> {
        std::fs::read_to_string(self.props_file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }
    /// The rows of a folder (and its sub-folders), at most 2,000, newest first.
    pub fn rows(&self, folder: &str) -> Result<Vec<Row>, String> {
        self.check_folder(folder)?;
        let kept = self.props_all();
        let mut out = vec![];
        let mut stack = vec![PathBuf::from(folder)];
        while let Some(d) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let Ok(ft) = e.file_type() else { continue };
                if ft.is_symlink() { continue; }
                let p = e.path();
                if ft.is_dir() { stack.push(p); continue; }
                let Ok(m) = e.metadata() else { continue };
                let name = e.file_name().to_string_lossy().to_string();
                let path = p.to_string_lossy().to_string();
                let modified_ms = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64).unwrap_or(0);
                out.push(Row { kind: kind_of(&name).into(), props: kept.get(&path).cloned().unwrap_or_default(), path, name, size: m.len(), modified_ms });
                if out.len() >= 2000 { break; }
            }
        }
        out.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms).then(a.path.cmp(&b.path)));
        Ok(out)
    }
    /// Keep props for files inside an allowed folder (the files themselves are never touched).
    pub fn set_props(&self, folder: &str, items: &[(String, Props)]) -> Result<usize, String> {
        self.check_folder(folder)?;
        let mut all = self.props_all();
        let mut n = 0;
        for (path, p) in items {
            if !Path::new(path).starts_with(folder) || path.replace('\\', "/").split('/').any(|x| x == "..") || !Path::new(path).is_file() { continue; }
            all.insert(path.clone(), clean_props(p));
            n += 1;
        }
        std::fs::create_dir_all(&self.logs).map_err(|e| e.to_string())?;
        crate::phone_app::write_atomic(&self.props_file(), &serde_json::to_vec_pretty(&all).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        Ok(n)
    }
}

#[tauri::command]
pub async fn files_rows(desk: tauri::State<'_, std::sync::Arc<OrganizeDesk>>, folder: String) -> Result<Vec<Row>, String> {
    let d = desk.inner().clone();
    tauri::async_runtime::spawn_blocking(move || d.rows(&folder)).await.map_err(|e| e.to_string())?
}
#[tauri::command]
pub fn files_set(desk: tauri::State<'_, std::sync::Arc<OrganizeDesk>>, folder: String, items: Vec<(String, Props)>) -> Result<usize, String> { desk.set_props(&folder, &items) }
