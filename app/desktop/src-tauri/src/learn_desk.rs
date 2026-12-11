//! Learn (Ali's OK LN-U1–U6, mockups/studio_learn_auto_combined.html): lessons like language apps, cards made from
//! anything, FSRS practice, the morning count and the streak. The exact parts live in sidecar/learn/learn_app.py
//! (tested: every lesson exercise has one right answer, grading, dates, streak); this file only
//! - calls it with one JSON request (the cards stay in the app's folder: learn/cards.db);
//! - asks the laptop's own model to write a lesson or a card (the helper checks what comes back);
//! - reads a photo of a sign with the OCR pack, if it is downloaded.
//! Nothing leaves the laptop.

use crate::local_model::{AppModel, Model};
use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::AtomicBool;

pub struct LearnDesk { pub python: PathBuf, pub script: PathBuf, pub dir: PathBuf }

impl LearnDesk {
    /// One request to learn_app.py; its "out" when it answered ok, else the reason it refused.
    pub fn call(&self, mut req: Value) -> Result<Value, String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        req["db"] = json!(self.dir.join("cards.db").to_string_lossy());
        let mut c = crate::code_tool::py_cmd(&self.python).arg(&self.script)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("helper: {e}"))?;
        c.stdin.take().ok_or("helper: no stdin")?.write_all(req.to_string().as_bytes()).map_err(|e| e.to_string())?;
        let out = c.wait_with_output().map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&out.stdout).map_err(|_| format!("helper: {}", String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("no answer")))?;
        if v["ok"] != true { return Err(v["refused"].as_str().unwrap_or("refused").to_string()); }
        Ok(v["out"].clone())
    }
}

/// learn_app.py next to the app (or the source folder while developing).
pub fn find_script(exe_dir: Option<PathBuf>) -> Option<PathBuf> {
    [
        exe_dir.map(|d| d.join("sidecar").join("learn").join("learn_app.py")),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("learn").join("learn_app.py")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_file())
}

/// The commands the screen may send through `learn` (anything else is refused here, before Python).
pub const CMDS: [&str; 11] = ["view", "add", "next", "answer", "undo", "save_lesson", "lesson", "finish", "morning", "due_list", "answer_phone"];
pub const LOCAL_CMDS: [&str; 2] = ["lesson_check", "grade"];

#[tauri::command]
pub fn learn(desk: tauri::State<'_, LearnDesk>, req: Value) -> Result<Value, String> {
    let cmd = req["cmd"].as_str().unwrap_or("");
    if !CMDS.contains(&cmd) && !LOCAL_CMDS.contains(&cmd) { return Err("bad_cmd".into()); }
    desk.call(req)
}

/// The model writes a lesson or a card (the screen sends the messages it built; the helper checks the answer).
#[tauri::command]
pub async fn learn_ask(app: tauri::AppHandle, msgs: Value) -> Result<String, String> {
    let m = crate::local_model::msgs_of(&msgs);
    if m.is_empty() || m.len() > 12 { return Err("bad_messages".into()); }
    tauri::async_runtime::spawn_blocking(move || AppModel(app).ask("learn", &m, 2400, &AtomicBool::new(false)))
        .await.map_err(|e| e.to_string())?
}

/// LN-U4: a photo (base64) → its text, read by the OCR pack (Settings → Libraries → Read scanned pages downloads it).
#[tauri::command]
pub async fn learn_read_photo(app: tauri::AppHandle, desk: tauri::State<'_, LearnDesk>, b64: String) -> Result<String, String> {
    use base64::Engine;
    use tauri::Manager;
    if b64.len() > 20_000_000 { return Err("too_big".into()); }
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).map_err(|_| "not_base64".to_string())?;
    let pack = app.try_state::<std::sync::Arc<crate::ocr_pack::OcrPack>>().map(|p| p.inner().clone()).ok_or("no_ocr_pack")?;
    if !pack.installed() { return Err("no_ocr_pack".into()); }
    std::fs::create_dir_all(&desk.dir).map_err(|e| e.to_string())?;
    let img = desk.dir.join("photo-reading.img");
    std::fs::write(&img, &bytes).map_err(|e| e.to_string())?;
    let (python, script, dir) = (desk.python.clone(), desk.script.clone(), desk.dir.clone());
    let ocr = pack.dir.clone();
    let out = tauri::async_runtime::spawn_blocking(move || {
        LearnDesk { python, script, dir }.call(json!({ "cmd": "read_photo", "ocr_dir": ocr.to_string_lossy(), "image": img.to_string_lossy() }))
    }).await.map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(desk.dir.join("photo-reading.img")); // the photo is not kept
    Ok(out?["text"].as_str().unwrap_or("").to_string())
}
