//! Design studio (Ali's DS-U1–U7): the few things the screen needs from the laptop. The exact parts (units → boards,
//! sheets, hardware, the room fit) live in `src/studio/*.ts` and are tested there; this file only
//! - asks the laptop's own model for a layout (KS2), through the shared idle-only path (`local_model`);
//! - keeps designs in the app's folder (`studio/<id>.json`), never anywhere else;
//! - saves an export (cutting list CSV, …) into Documents/Super App/Design, never replacing a file already there.

use crate::local_model::{AppModel, Model};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// A design's id: letters, digits and dashes only (it becomes a file name).
pub fn valid_id(id: &str) -> bool { !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') }

pub struct StudioDesk { pub dir: PathBuf, pub docs: PathBuf }
impl StudioDesk {
    pub fn save(&self, id: &str, design: &Value) -> Result<(), String> {
        if !valid_id(id) { return Err("bad_id".into()); }
        let b = serde_json::to_vec_pretty(design).map_err(|e| e.to_string())?;
        if b.len() > 2_000_000 { return Err("too_big".into()); }
        crate::phone_app::write_atomic(&self.dir.join(format!("{id}.json")), &b).map_err(|e| e.to_string())
    }
    pub fn load(&self, id: &str) -> Result<Value, String> {
        if !valid_id(id) { return Err("bad_id".into()); }
        serde_json::from_slice(&std::fs::read(self.dir.join(format!("{id}.json"))).map_err(|_| "not_found".to_string())?).map_err(|e| e.to_string())
    }
    pub fn list(&self) -> Vec<Value> {
        let mut v: Vec<(std::time::SystemTime, Value)> = std::fs::read_dir(&self.dir).into_iter().flatten().flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
            .filter_map(|e| {
                let id = e.path().file_stem()?.to_str()?.to_string();
                let d: Value = serde_json::from_slice(&std::fs::read(e.path()).ok()?).ok()?;
                Some((e.metadata().ok()?.modified().ok()?, serde_json::json!({ "id": id, "title": d.get("title").cloned().unwrap_or(Value::Null) })))
            }).collect();
        v.sort_by(|a, b| b.0.cmp(&a.0));
        v.into_iter().map(|x| x.1).collect()
    }
    /// An export file in Documents/Super App/Design (a new name if one is there); returns its path.
    pub fn export(&self, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
        let ext = Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !["csv", "svg", "json", "txt"].contains(&ext.as_str()) { return Err("not_allowed".into()); }
        let dir = self.docs.join("Design");
        let mut clean = crate::phone_inbox::safe_name(name, &format!("design.{ext}"));
        // cleaning can eat the ending ("../...CSV" → "CSV"): the file always keeps its allowed type
        if Path::new(&clean).extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() != Some(ext.as_str()) {
            clean = format!("{} .{ext}", clean.trim_end_matches(['.', ' '])).replace(" .", ".");
        }
        let path = crate::phone_inbox::unique(&dir, &clean, &|p| p.exists());
        crate::phone_app::write_atomic(&path, bytes).map_err(|e| e.to_string())?;
        Ok(path)
    }
}

#[tauri::command]
pub fn studio_list(desk: tauri::State<'_, StudioDesk>) -> Vec<Value> { desk.list() }
#[tauri::command]
pub fn studio_save(desk: tauri::State<'_, StudioDesk>, id: String, design: Value) -> Result<(), String> { desk.save(&id, &design) }
#[tauri::command]
pub fn studio_load(desk: tauri::State<'_, StudioDesk>, id: String) -> Result<Value, String> { desk.load(&id) }
/// Save an export and show it in its folder.
#[tauri::command]
pub fn studio_export(desk: tauri::State<'_, StudioDesk>, name: String, text: String) -> Result<String, String> {
    let p = desk.export(&name, text.as_bytes())?;
    let _ = crate::file_tool::open_saved(&desk.docs, &p.to_string_lossy(), true);
    Ok(p.file_name().and_then(|x| x.to_str()).unwrap_or("").to_string())
}
/// KS2: the laptop's model answers with a layout; the screen checks it (layout.ts `fromAi`) and asks again with the
/// problems when it doesn't fit. Only the messages the screen built go to the model; nothing leaves the laptop.
#[tauri::command]
pub async fn studio_ask(app: tauri::AppHandle, msgs: Value) -> Result<String, String> {
    let m = crate::local_model::msgs_of(&msgs);
    if m.is_empty() || m.len() > 12 { return Err("bad_messages".into()); }
    tauri::async_runtime::spawn_blocking(move || AppModel(app).ask("design", &m, 1800, &AtomicBool::new(false)))
        .await.map_err(|e| e.to_string())?
}
