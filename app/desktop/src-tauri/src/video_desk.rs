//! VI1 on the laptop: pick a video, give its bytes to the screen's engine, transcribe it (the Transcriber, for
//! subtitles), ask the AI for the plan (checked in video_plan.rs), and save the new video in Documents/Super App/Videos
//! (a new file every time; the original is never changed).
use crate::video_plan::{self, Cue, Edit, Part};
use std::path::PathBuf;
use std::sync::Mutex;

pub const VIDEO_ENDS: [&str; 5] = ["mp4", "m4v", "mov", "webm", "mkv"];
const MAX_SAVE: usize = 4 * 1024 * 1024 * 1024 - 1;

#[derive(Default)]
pub struct VideoDesk { pub picked: Mutex<Vec<PathBuf>> }

fn desk(app: &tauri::AppHandle) -> &VideoDesk { use tauri::Manager; app.state::<VideoDesk>().inner() }

/// A name for the new video next to Ali's others: "<original> · 45 s · reels.mp4", never over an existing file.
pub fn new_name(dir: &std::path::Path, stem: &str, total: f64, platform: &str, ext: &str) -> PathBuf {
    let clean: String = stem.chars().filter(|c| !"<>:\"/\\|?*".contains(*c) && !c.is_control()).take(80).collect();
    let base = format!("{} · {} s{}", clean.trim(), total.round() as i64, if platform.is_empty() { String::new() } else { format!(" · {platform}") });
    let mut p = dir.join(format!("{base}.{ext}"));
    let mut k = 2;
    while p.exists() { p = dir.join(format!("{base} ({k}).{ext}")); k += 1; }
    p
}

#[tauri::command]
pub async fn video_pick(app: tauri::AppHandle) -> Result<Option<serde_json::Value>, String> {
    use tauri_plugin_dialog::DialogExt;
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().add_filter("Video", &VIDEO_ENDS).pick_file(move |f| { let _ = tx.send(f); });
    let picked = tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten()).await.map_err(|e| e.to_string())?;
    let Some(f) = picked else { return Ok(None) };
    let p = f.into_path().map_err(|e| e.to_string())?;
    let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
    desk(&app).picked.lock().unwrap().push(p.clone());
    Ok(Some(serde_json::json!({ "path": p.to_string_lossy(), "name": p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), "bytes": size })))
}

pub const MUSIC_ENDS: [&str; 6] = ["mp3", "m4a", "aac", "wav", "ogg", "flac"];
const MAX_MUSIC: u64 = 200 * 1024 * 1024;

/// Music for the video: Ali picks a sound file (only that file may then be read, through video_source).
#[tauri::command]
pub async fn video_music_pick(app: tauri::AppHandle) -> Result<Option<serde_json::Value>, String> {
    use tauri_plugin_dialog::DialogExt;
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().add_filter("Music", &MUSIC_ENDS).pick_file(move |f| { let _ = tx.send(f); });
    let picked = tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten()).await.map_err(|e| e.to_string())?;
    let Some(f) = picked else { return Ok(None) };
    let p = f.into_path().map_err(|e| e.to_string())?;
    let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
    if size > MAX_MUSIC { return Err("music_too_big".into()); }
    desk(&app).picked.lock().unwrap().push(p.clone());
    Ok(Some(serde_json::json!({ "path": p.to_string_lossy(), "name": p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), "bytes": size })))
}

/// The picked video's bytes for the screen's engine (only a file Ali picked in this run).
#[tauri::command]
pub async fn video_source(app: tauri::AppHandle, path: String) -> Result<tauri::ipc::Response, String> {
    let p = PathBuf::from(&path);
    if !desk(&app).picked.lock().unwrap().contains(&p) { return Err("not_picked".into()); }
    tauri::async_runtime::spawn_blocking(move || std::fs::read(&p).map(tauri::ipc::Response::new).map_err(|e| e.to_string())).await.map_err(|e| e.to_string())?
}

/// Subtitles: the Transcriber writes the video's words (its own queue; the screen asks for the item until done).
#[tauri::command]
pub fn video_transcribe(app: tauri::AppHandle, path: String) -> Result<String, String> {
    let p = PathBuf::from(&path);
    if !desk(&app).picked.lock().unwrap().contains(&p) { return Err("not_picked".into()); }
    crate::transcriber_app::add_paths(&app, &[p], "video").into_iter().next().map(|v| v.id).ok_or_else(|| "not_added".into())
}

/// The plan: the AI picks the parts; code checks them (video_plan::make_edit), one more try with the problem told.
#[tauri::command]
pub async fn video_plan(app: tauri::AppHandle, words: String, duration: f64, width: u32, height: u32, rms: Vec<f32>, step: f64, cues: Vec<Cue>) -> Result<Edit, String> {
    if !(duration.is_finite() && duration > 0.0) { return Err("no_duration".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let quiet: Vec<Part> = video_plan::silences(&rms, step, 0.02, 0.6);
        video_plan::plan_with(&crate::local_model::AppModel(app), &words, duration, &quiet, &cues, &std::sync::atomic::AtomicBool::new(false)).map(|e| e.with_crop(width, height))
    }).await.map_err(|e| e.to_string())?
}

/// The edit list again after Ali moved a part on the timeline: the same checks, no AI.
#[tauri::command]
pub fn video_check(edit: Edit, duration: f64, width: u32, height: u32, cues: Vec<Cue>, platform: String) -> Result<Edit, String> {
    let (parts, total) = video_plan::check_parts(&edit.parts, duration, None)?;
    let subtitles = if edit.subtitles.is_empty() || cues.is_empty() { vec![] } else { video_plan::retime(&cues, &parts) };
    let size = if platform.is_empty() { edit.size } else { Some(video_plan::platform(&platform).ok_or("unknown platform")?) };
    let texts = edit.texts.into_iter().filter(|t| t.from < total).map(|t| Cue { to: t.to.min(total), ..t }).collect();
    Ok(Edit { parts, total, subtitles, size, texts, ..edit }.with_crop(width, height))
}

/// Save the made video (bytes from the screen's engine) as a new file in Documents/Super App/Videos.
#[tauri::command]
pub async fn video_save(app: tauri::AppHandle, request: tauri::ipc::Request<'_>) -> Result<String, String> {
    use tauri::Manager;
    let docs = app.path().document_dir().map_err(|e| e.to_string())?;
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else { return Err("bad_body".into()) };
    if bytes.len() < 8 || bytes.len() > MAX_SAVE || &bytes[4..8] != b"ftyp" { return Err("not_an_mp4".into()); }
    let h = |k: &str| request.headers().get(k).and_then(|v| v.to_str().ok()).map(percent).unwrap_or_default();
    let (stem, platform) = (h("x-stem"), h("x-platform"));
    let total: f64 = h("x-total").parse().unwrap_or(0.0);
    let bytes = bytes.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let dir = docs.join("Super App").join("Videos");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let p = new_name(&dir, if stem.is_empty() { "Video" } else { &stem }, total, &platform, "mp4");
        std::fs::write(&p, &bytes).map_err(|e| e.to_string())?;
        Ok(p.to_string_lossy().to_string())
    }).await.map_err(|e| e.to_string())?
}

/// The brand kit's logo (Settings → Brand), for the corner of the video; "no_logo" when there is none.
#[tauri::command]
pub fn video_logo(app: tauri::AppHandle) -> Result<tauri::ipc::Response, String> {
    use tauri::Manager;
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("brand");
    ["logo.png", "logo.jpg"].iter().find_map(|n| std::fs::read(dir.join(n)).ok()).map(tauri::ipc::Response::new).ok_or_else(|| "no_logo".into())
}

/// The header values come encodeURIComponent'd from the screen (Arabic names).
pub fn percent(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() + 1 && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) { out.push(v); i += 3; continue; }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}
