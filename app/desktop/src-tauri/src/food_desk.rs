//! Food (Ali's OK FO1–FO3): the plan, the shopping list, today's meals and the goal are decided by
//! sidecar/food/food_app.py (tested; USDA table, no made-up prices); this file calls it, asks the laptop's model to
//! write a plan or read a meal in words, and asks the Photos model what a fridge photo shows. Nothing leaves the laptop.
use crate::local_model::{AppModel, Model};
use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::AtomicBool;
use tauri::Manager;

pub struct FoodDesk { pub python: PathBuf, pub script: PathBuf, pub file: PathBuf }
pub const CMDS: [&str; 9] = ["foods", "check_plan", "match", "save_plan", "price", "log", "unlog", "goal", "view"];

impl FoodDesk {
    pub fn call(&self, mut req: Value) -> Result<Value, String> {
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
    [exe_dir.map(|d| d.join("sidecar").join("food").join("food_app.py")),
     Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("food").join("food_app.py"))]
        .into_iter().flatten().find(|p| p.is_file())
}

#[tauri::command]
pub fn food(desk: tauri::State<'_, FoodDesk>, req: Value) -> Result<Value, String> {
    if !CMDS.contains(&req["cmd"].as_str().unwrap_or("")) { return Err("bad_cmd".into()); }
    desk.call(req)
}
#[tauri::command]
pub async fn food_ask(app: tauri::AppHandle, msgs: Value) -> Result<String, String> {
    let m = crate::local_model::msgs_of(&msgs);
    if m.is_empty() || m.len() > 12 { return Err("bad_messages".into()); }
    tauri::async_runtime::spawn_blocking(move || AppModel(app).ask("food", &m, 2400, &AtomicBool::new(false))).await.map_err(|e| e.to_string())?
}
/// FO2: a photo of the fridge or a receipt → the foods the Photos model sees (matched to the table by food_app.py).
#[tauri::command]
pub async fn food_look(app: tauri::AppHandle, b64: String, mime: String) -> Result<Value, String> {
    if b64.is_empty() || b64.len() > 12_000_000 { return Err("too_big".into()); }
    if mime != "image/jpeg" && mime != "image/png" { return Err("not_a_picture".into()); }
    let ask = "List the foods you can see in this photo (a fridge, a table, or a shopping receipt). Answer with a JSON list of short English food names only, e.g. [\"eggs\", \"tomatoes\", \"white cheese\"].";
    let a2 = app.clone();
    let text = tauri::async_runtime::spawn_blocking(move || {
        let (host, desk, chat) = (a2.state::<crate::host::EngineHost>(), a2.state::<crate::models::ModelsDesk>(), a2.state::<crate::chat::ChatDesk>());
        chat.look(&host, &desk, &b64, &mime, ask, 200)
    }).await.map_err(|e| e.to_string())??;
    let names: Vec<String> = text.find('[').and_then(|a| text[a..].find(']').map(|b| &text[a..=a + b])).and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
    let d = app.state::<FoodDesk>();
    let m = d.call(json!({ "cmd": "match", "names": names }))?;
    Ok(json!({ "seen": names, "foods": m["foods"] }))
}
