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

pub struct AutoDesk { pub python: PathBuf, pub script: PathBuf, pub file: PathBuf, pub lock: Mutex<()>, pub docs: PathBuf }

/// What the screen may send (the ticker sends "due" itself).
pub const CMDS: [&str; 12] = ["view", "check", "dry", "save", "switch", "auto", "auto_all", "delete", "run", "answer", "undo", "folders"];

impl AutoDesk {
    pub fn call(&self, mut req: Value) -> Result<Value, String> {
        let _one = self.lock.lock().unwrap_or_else(|e| e.into_inner()); // one change at a time (the file)
        req["file"] = json!(self.file.to_string_lossy());
        req["docs"] = json!(self.docs.to_string_lossy());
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

/// One request with what the laptop can really do now (AE3: "send_email" only while Gmail sending is allowed in
/// Settings → Connections); then every email step that Ali allowed (or "Do everything" allowed) goes out here, through
/// Connections (the same one-approval-per-exact-email path as the support helper) and Gmail, and its result is logged.
pub fn request(app: &tauri::AppHandle, mut req: Value) -> Result<Value, String> {
    use tauri::Manager;
    let desk = app.try_state::<AutoDesk>().ok_or("no_helper")?;
    let conn = app.try_state::<crate::connections::ConnDesk>();
    let sending = conn.as_ref().map(|c| c.0.lock().unwrap_or_else(|e| e.into_inner()).may("gmail", crate::connections::Action::Send) == crate::connections::May::Ask).unwrap_or(false);
    req["connected"] = json!(if sending { vec!["send_email"] } else { vec![] });
    let mut out = desk.call(req.clone())?;
    let today = out["today"].as_str().unwrap_or("").to_string();
    let autos = out["state"]["automations"].as_array().cloned().unwrap_or_default();
    for a in &autos {
        for r in a["runs"].as_array().into_iter().flatten() {
            for s in r["steps"].as_array().into_iter().flatten().filter(|s| s["state"] == "to_send") {
                let m = &s["mail"];
                let card = crate::connections::Card { app: "gmail".into(), from: String::new(),
                    to: m["to"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect(),
                    subject: m["subject"].as_str().unwrap_or("").into(), text: m["text"].as_str().unwrap_or("").into(), files: vec![] };
                let res: Result<(), String> = (|| {
                    let c = conn.as_ref().ok_or("no_connections")?;
                    let gm = app.try_state::<std::sync::Arc<crate::gmail_desk::GmailDesk>>().ok_or("gmail_not_connected")?;
                    let mut c = c.0.lock().unwrap_or_else(|e| e.into_inner());
                    if s["by"] == "auto" { c.approve_by_rule(&card, &format!("automation: {}", a["rule"]["name"].as_str().unwrap_or("")))?; } else { c.press_send(&card)?; }
                    c.take_approval(&card, &today)?;
                    use crate::support_desk::Mail;
                    crate::gmail_desk::GmailMail { secrets: gm.secrets.clone(), http: Box::new(crate::google::Web) }.send(&card)
                })();
                let why = res.as_ref().err().cloned().unwrap_or_default();
                out = desk.call(json!({ "cmd": "sent", "id": a["id"], "run": r["id"], "n": s["n"], "ok": res.is_ok(), "why": why, "connected": req["connected"] }))?;
            }
        }
    }
    Ok(out)
}

#[tauri::command]
pub fn automations(app: tauri::AppHandle, req: Value) -> Result<Value, String> {
    if !CMDS.contains(&req["cmd"].as_str().unwrap_or("")) { return Err("bad_cmd".into()); }
    request(&app, req)
}

/// AU-U2: the model writes a rule from Ali's words (the screen checks it with "check" / "dry" before anything is saved).
#[tauri::command]
pub async fn auto_ask(app: tauri::AppHandle, msgs: Value) -> Result<String, String> {
    let m = crate::local_model::msgs_of(&msgs);
    if m.is_empty() || m.len() > 12 { return Err("bad_messages".into()); }
    tauri::async_runtime::spawn_blocking(move || AppModel(app).ask("automation", &m, 1200, &AtomicBool::new(false)))
        .await.map_err(|e| e.to_string())?
}

/// AE1: the newest Gmail emails (only while reading is allowed), for the email automations (each email once).
fn new_mail(app: &tauri::AppHandle) -> Option<Value> {
    use tauri::Manager;
    let conn = app.try_state::<crate::connections::ConnDesk>()?;
    if conn.0.lock().unwrap_or_else(|e| e.into_inner()).may("gmail", crate::connections::Action::Read) != crate::connections::May::Yes { return None; }
    let gm = app.try_state::<std::sync::Arc<crate::gmail_desk::GmailDesk>>()?;
    use crate::support_desk::Mail;
    let mails = crate::gmail_desk::GmailMail { secrets: gm.secrets.clone(), http: Box::new(crate::google::Web) }.fetch().ok()?;
    Some(json!(mails))
}

/// Every minute: time rules that are due and new files in watched folders run (risky steps wait for Ali), due
/// reminders are shown; every 5 minutes, new Gmail emails start the email automations (AE1, AE2).
pub fn start_ticker(app: tauri::AppHandle) {
    use tauri::Emitter;
    std::thread::spawn(move || for tick in 1u64.. {
        std::thread::sleep(std::time::Duration::from_secs(60));
        if tick % 5 == 0 {
            if let Some(events) = new_mail(&app) {
                if let Ok(out) = request(&app, json!({ "cmd": "events", "events": events })) {
                    if out["ran"].as_array().is_some_and(|a| !a.is_empty()) { let _ = app.emit("auto", json!({ "ran": out["ran"], "reminders": [] })); }
                }
            }
        }
        if let Ok(out) = request(&app, json!({ "cmd": "due" })) {
            let ran = out["ran"].as_array().map(|a| a.len()).unwrap_or(0);
            let rem = out["reminders"].as_array().map(|a| a.len()).unwrap_or(0);
            if ran + rem > 0 { let _ = app.emit("auto", json!({ "ran": out["ran"], "reminders": out["reminders"] })); }
        }
    });
}
