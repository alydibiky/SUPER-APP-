//! Automations (Ali's OK AU-U1–U5): the rules, their check, dry runs, who decides risky steps, runs, the log and
//! Undo live in sidecar/automation/automation_app.py (tested); this file
//! - calls it with one JSON request (automations.json in the app's folder);
//! - asks the laptop's own model to write a rule from Ali's words (the helper checks it; nothing runs until he
//!   switches it on);
//! - every minute runs the time rules whose time came and shows the reminders that are due ("auto" events).
//! Nothing leaves the laptop: risky steps are never done until their connection is ready, and the log says so.

use crate::local_model::{AppModel, Model};
use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

pub struct AutoDesk { pub python: PathBuf, pub script: PathBuf, pub file: PathBuf, pub lock: Mutex<()> }

/// What the screen may send (the ticker sends "due" itself).
pub const CMDS: [&str; 11] = ["view", "check", "dry", "save", "switch", "auto", "auto_all", "delete", "run", "answer", "undo"];

impl AutoDesk {
    pub fn call(&self, mut req: Value) -> Result<Value, String> {
        let _one = self.lock.lock().unwrap_or_else(|e| e.into_inner()); // one change at a time (the file)
        req["file"] = json!(self.file.to_string_lossy());
        let mut c = crate::code_tool::py_cmd(&self.python).arg(&self.script)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("helper: {e}"))?;
        c.stdin.take().ok_or("helper: no stdin")?.write_all(req.to_string().as_bytes()).map_err(|e| e.to_string())?;
        let out = c.wait_with_output().map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&out.stdout).map_err(|_| format!("helper: {}", String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("no answer")))?;
        if v["ok"] != true { return Err(v["refused"].as_str().unwrap_or("refused").to_string()); }
        Ok(v["out"].clone())
    }
}

pub fn find_script(exe_dir: Option<PathBuf>) -> Option<PathBuf> {
    [
        exe_dir.map(|d| d.join("sidecar").join("automation").join("automation_app.py")),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("automation").join("automation_app.py")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_file())
}

#[tauri::command]
pub fn automations(desk: tauri::State<'_, AutoDesk>, req: Value) -> Result<Value, String> {
    if !CMDS.contains(&req["cmd"].as_str().unwrap_or("")) { return Err("bad_cmd".into()); }
    desk.call(req)
}

/// AU-U2: the model writes a rule from Ali's words (the screen checks it with "check" / "dry" before anything is saved).
#[tauri::command]
pub async fn auto_ask(app: tauri::AppHandle, msgs: Value) -> Result<String, String> {
    let m = crate::local_model::msgs_of(&msgs);
    if m.is_empty() || m.len() > 12 { return Err("bad_messages".into()); }
    tauri::async_runtime::spawn_blocking(move || AppModel(app).ask("automation", &m, 1200, &AtomicBool::new(false)))
        .await.map_err(|e| e.to_string())?
}

/// Every minute: time rules that are due run (safe steps only, risky ones wait for Ali), and due reminders are shown.
pub fn start_ticker(app: tauri::AppHandle) {
    use tauri::{Emitter, Manager};
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(60));
        let Some(d) = app.try_state::<AutoDesk>() else { continue };
        if let Ok(out) = d.call(json!({ "cmd": "due" })) {
            let ran = out["ran"].as_array().map(|a| a.len()).unwrap_or(0);
            let rem = out["reminders"].as_array().map(|a| a.len()).unwrap_or(0);
            if ran + rem > 0 { let _ = app.emit("auto", json!({ "ran": out["ran"], "reminders": out["reminders"] })); }
        }
    });
}
