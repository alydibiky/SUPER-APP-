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

/// What an export may be: the cutting list and drawings as text, and a rendered picture (PNG, checked by its first bytes).
pub const EXPORT_TYPES: [&str; 7] = ["csv", "svg", "json", "txt", "png", "pdf", "dxf"];
/// Ali's own materials (RM1): at most this many, and this many bytes in all (each photo is shrunk by the screen first).
pub const MATERIALS_MAX: usize = 200;
pub const MATERIALS_BYTES: usize = 8_000_000;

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
    /// Ali's own materials, as saved (the screen checks each one again with `materialProblems` before using it).
    pub fn materials(&self) -> Vec<Value> {
        std::fs::read(self.dir.join("materials.json")).ok().and_then(|b| serde_json::from_slice::<Vec<Value>>(&b).ok()).unwrap_or_default()
    }
    pub fn save_materials(&self, list: &[Value]) -> Result<(), String> {
        if list.len() > MATERIALS_MAX { return Err("too_many".into()); }
        let mut ids = std::collections::HashSet::new();
        for m in list {
            let id = m.get("id").and_then(|x| x.as_str()).unwrap_or("");
            if !id.starts_with("own-") || !valid_id(id) || !ids.insert(id.to_string()) { return Err("bad_id".into()); }
        }
        let b = serde_json::to_vec(list).map_err(|e| e.to_string())?;
        if b.len() > MATERIALS_BYTES { return Err("too_big".into()); }
        crate::phone_app::write_atomic(&self.dir.join("materials.json"), &b).map_err(|e| e.to_string())
    }
    /// An export file in Documents/Super App/Design (a new name if one is there); returns its path.
    pub fn export(&self, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
        let ext = Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !EXPORT_TYPES.contains(&ext.as_str()) { return Err("not_allowed".into()); }
        if ext == "png" && !bytes.starts_with(b"\x89PNG\r\n\x1a\n") { return Err("not_a_png".into()); }
        // HD1 drawings: a real PDF / DXF only (made by home/drawings.ts), never anything else under that name
        if ext == "pdf" && !(bytes.starts_with(b"%PDF-1.") && bytes.trim_ascii_end().ends_with(b"%%EOF")) { return Err("not_a_pdf".into()); }
        if ext == "dxf" && !(bytes.starts_with(b"0\r\nSECTION") && bytes.trim_ascii_end().ends_with(b"EOF")) { return Err("not_a_dxf".into()); }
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
#[tauri::command]
pub fn studio_materials(desk: tauri::State<'_, StudioDesk>) -> Vec<Value> { desk.materials() }
#[tauri::command]
pub fn studio_materials_save(desk: tauri::State<'_, StudioDesk>, list: Vec<Value>) -> Result<(), String> { desk.save_materials(&list) }
/// RR1: save a rendered picture (sent as base64 PNG) and show it in its folder.
#[tauri::command]
pub fn studio_export_image(desk: tauri::State<'_, StudioDesk>, name: String, b64: String) -> Result<String, String> {
    use base64::Engine;
    if b64.len() > 80_000_000 { return Err("too_big".into()); }
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).map_err(|_| "not_base64".to_string())?;
    let p = desk.export(&name, &bytes)?;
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
