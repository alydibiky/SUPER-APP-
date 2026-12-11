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
    for bad in ["/windows", "/program files", "/program files (x86)", "/programdata", "/appdata", "/$recycle.bin", "/system volume information"] {
        if s.contains(&format!("{bad}/")) || s.ends_with(bad) { return Some("a_system_folder"); }
    }
    if !under(home) || s.trim_end_matches('/') == home.to_string_lossy().replace('\\', "/").to_lowercase().trim_end_matches('/') { return Some("outside_your_folders"); }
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
