//! Transcriber (TR-U1–U11): the screen's commands and the worker that writes one recording at a time.
//! Events to the screen ("transcriber"): `{ id, view }` when an item changes, `{ id, line, done_s, total_s }`
//! for each line as soon as it is written. Errors come back as short codes (i18n "tr.err.*").
use crate::host::EngineHost;
use crate::models::{self, ModelsDesk};
use crate::transcriber_desk::{self, Item, ItemView, TranscriberDesk};
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Emitter, Manager};

/// The speech model's own small list (never chosen to chat), like the meaning model's.
pub struct SpeechDesk(pub ModelsDesk);

fn desk(app: &tauri::AppHandle) -> Result<Arc<TranscriberDesk>, String> {
    app.try_state::<Arc<TranscriberDesk>>().map(|d| d.inner().clone()).ok_or_else(|| "no_helper".to_string())
}

fn tell(app: &tauri::AppHandle, it: &Item) {
    let _ = app.emit("transcriber", json!({ "id": it.id, "view": it.view() }));
}

/// The speech model is downloaded (every file in place and checked).
pub fn speech_installed(app: &tauri::AppHandle) -> bool {
    app.state::<EngineHost>().models_dir.as_ref().is_some_and(|d| superapp_engine::catalog::is_installed(&superapp_engine::speech::model(), d))
}

/// The worker: one recording at a time, in the order added; long ones keep going while Ali chats (TR-U3).
pub fn start_worker(app: tauri::AppHandle) {
    std::thread::spawn(move || loop {
        let Ok(d) = desk(&app) else { return };
        let Some(id) = d.next() else {
            std::thread::sleep(std::time::Duration::from_millis(400));
            continue;
        };
        let Some(mut it) = d.get(&id) else { continue };
        *d.busy.lock().unwrap() = it.id.clone();
        d.stop.store(false, std::sync::atomic::Ordering::SeqCst);
        work(&app, &d, &mut it);
        *d.busy.lock().unwrap() = String::new();
    });
}

fn fail(app: &tauri::AppHandle, d: &TranscriberDesk, it: &mut Item, code: &str) {
    it.state = "failed".into();
    it.error = code.into();
    let _ = d.save(it);
    tell(app, it);
}

fn work(app: &tauri::AppHandle, d: &TranscriberDesk, it: &mut Item) {
    it.error.clear();
    // 1. the sound (WAV and Opus here; m4a/mp3/video by Windows' own reader in the window)
    if d.sound_path(&it.id).is_none() {
        match d.read_sound(it) {
            Ok(true) => {}
            Ok(false) => {
                it.state = "needs_reader".into();
                let _ = d.save(it);
                tell(app, it);
                return;
            }
            Err(e) => return fail(app, d, it, &e),
        }
    }
    // 2. the speech model: downloaded (the screen asks first) and loaded by the memory planner
    if !speech_installed(app) {
        it.state = "needs_model".into();
        let _ = d.save(it);
        tell(app, it);
        return;
    }
    let host = app.state::<EngineHost>();
    let l = host.load(superapp_engine::speech::ID);
    let Some(port) = host.port().filter(|_| l.ok) else { return fail(app, d, it, &format!("engine_{}", l.error)) };
    it.state = "reading".into();
    it.model = superapp_engine::speech::model().name;
    it.lines.clear();
    it.done_s = 0.0;
    let _ = d.save(it);
    tell(app, it);
    let (a, id) = (app.clone(), it.id.clone());
    let mut lines: Vec<transcriber_desk::Line> = vec![];
    let r = d.write(it, port, &mut |p| {
        let line = transcriber_desk::lines_from(&json!([p["piece"]])).pop();
        if let Some(l) = &line { lines.push(l.clone()); }
        let _ = a.emit("transcriber", json!({ "id": id, "line": line, "done_s": p["done_s"], "total_s": p["total_s"] }));
    });
    match r {
        Ok(()) => {
            it.state = "done".into();
            let _ = d.save(it);
            tell(app, it);
        }
        Err(e) => {
            // what was written is kept; the item says where it stopped
            it.lines = lines;
            it.done_s = it.lines.last().map(|l| l.end).unwrap_or(0.0);
            fail(app, d, it, if e == "slow" || e == "stopped" { &e } else { "helper" });
        }
    }
}

/// The models' download finished: recordings waiting for the speech model go back in the queue.
pub fn requeue_needs_model(app: &tauri::AppHandle) {
    if let Ok(d) = desk(app) {
        for mut it in d.items().into_iter().filter(|i| i.state == "needs_model") {
            it.state = "waiting".into();
            if d.save(&it).is_ok() { d.requeue(&it.id); tell(app, &it); }
        }
    }
}

// ---------- commands ----------

#[tauri::command]
pub async fn transcriber_list(app: tauri::AppHandle) -> Result<Vec<ItemView>, String> {
    tauri::async_runtime::spawn_blocking(move || Ok(desk(&app)?.views())).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn transcriber_get(app: tauri::AppHandle, id: String) -> Result<Item, String> {
    tauri::async_runtime::spawn_blocking(move || desk(&app)?.get(&id).ok_or_else(|| "unknown".to_string())).await.map_err(|e| e.to_string())?
}

/// TR-U4: Add files… / A folder… — Windows' own picker, from Rust (the screen gets no file access).
#[tauri::command]
pub async fn transcriber_pick(app: tauri::AppHandle, folder: bool) -> Result<Vec<ItemView>, String> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let picked = if folder {
            app.dialog().file().blocking_pick_folder().map(|p| vec![p])
        } else {
            app.dialog().file().add_filter("Recordings", &transcriber_desk::SOUND_ENDS).blocking_pick_files()
        };
        let paths: Vec<PathBuf> = picked.unwrap_or_default().into_iter().filter_map(|p| p.into_path().ok()).collect();
        Ok(add_paths(&app, &paths, "screen"))
    }).await.map_err(|e| e.to_string())?
}

/// Files and folders → the recordings inside (a folder: its sound files, not its sub-folders).
pub fn sound_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = vec![];
    let is_sound = |p: &std::path::Path| p.extension().and_then(|e| e.to_str()).is_some_and(|e| transcriber_desk::SOUND_ENDS.contains(&e.to_lowercase().as_str()));
    for p in paths {
        if p.is_dir() {
            let mut v: Vec<PathBuf> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).filter(|f| f.is_file() && is_sound(f)).collect();
            v.sort();
            out.extend(v);
        } else if p.is_file() {
            out.push(p.clone());
        }
    }
    out.dedup();
    out
}

pub fn add_paths(app: &tauri::AppHandle, paths: &[PathBuf], from: &str) -> Vec<ItemView> {
    let Ok(d) = desk(app) else { return vec![] };
    let items = d.add(&sound_files(paths), from, crate::chats::now_ms());
    for it in &items { tell(app, it); }
    items.iter().map(Item::view).collect()
}

/// TR-U4 (dropped on the screen): the files waiting in the drop box.
#[tauri::command]
pub async fn transcriber_add_chips(app: tauri::AppHandle) -> Result<Vec<ItemView>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let chips = app.state::<crate::attach::AttachDesk>().take();
        let paths: Vec<PathBuf> = chips.iter().flat_map(|c| c.paths.iter().map(PathBuf::from)).collect();
        Ok(add_paths(&app, &paths, "screen"))
    }).await.map_err(|e| e.to_string())?
}

/// TR-U4 ● Record: the window records (16 kHz mono WAV) and sends the bytes; saved in
/// Documents/Super App/Recordings, then written like any file.
#[tauri::command]
pub async fn transcriber_record(app: tauri::AppHandle, request: tauri::ipc::Request<'_>) -> Result<Vec<ItemView>, String> {
    let tauri::ipc::InvokeBody::Raw(wav) = request.body() else { return Err("bad_body".into()) };
    let wav = wav.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if superapp_engine::audio::kind(&wav) != superapp_engine::audio::Kind::Wav { return Err("not_sound".to_string()); }
        let d = desk(&app)?;
        let dir = d.docs.with_file_name("Recordings");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        // "Recording 2026-12-07 21.40.wav" (the laptop's own date and time)
        let (day, hm, _, _) = crate::activity_store::local(crate::chats::now_ms());
        let stem = format!("Recording {day} {}.{}", &hm[..2], &hm[2..]);
        let mut p = dir.join(format!("{stem}.wav"));
        let mut k = 2;
        while p.exists() { p = dir.join(format!("{stem} ({k}).wav")); k += 1; }
        std::fs::write(&p, &wav).map_err(|e| e.to_string())?;
        Ok(add_paths(&app, &[p], "record"))
    }).await.map_err(|e| e.to_string())?
}

/// Windows' own reader (in the window) needs the original file's bytes.
#[tauri::command]
pub async fn transcriber_source(app: tauri::AppHandle, id: String) -> Result<tauri::ipc::Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let it = desk(&app)?.get(&id).ok_or("unknown")?;
        std::fs::read(&it.source).map(tauri::ipc::Response::new).map_err(|_| "not_found".to_string())
    }).await.map_err(|e| e.to_string())?
}

/// …and hands back the sound (16 kHz mono 16-bit WAV); `ok: false` when Windows couldn't read it either.
#[tauri::command]
pub async fn transcriber_put_sound(app: tauri::AppHandle, request: tauri::ipc::Request<'_>) -> Result<ItemView, String> {
    let id = request.headers().get("x-id").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let body = match request.body() { tauri::ipc::InvokeBody::Raw(b) => b.clone(), _ => vec![] };
    tauri::async_runtime::spawn_blocking(move || {
        let d = desk(&app)?;
        let it = if body.is_empty() { d.reader_failed(&id)? } else { d.put_sound(&id, &body)? };
        tell(&app, &it);
        Ok(it.view())
    }).await.map_err(|e| e.to_string())?
}

/// ▶ on a line: the sound as the model heard it (WAV), played by the window.
#[tauri::command]
pub async fn transcriber_sound(app: tauri::AppHandle, id: String) -> Result<tauri::ipc::Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let p = desk(&app)?.sound_path(&id).ok_or("no_sound")?;
        std::fs::read(p).map(tauri::ipc::Response::new).map_err(|e| e.to_string())
    }).await.map_err(|e| e.to_string())?
}

/// TR-U4 Remove… (the screen asked first): out of the Transcriber; the original file is never touched.
#[tauri::command]
pub async fn transcriber_remove(app: tauri::AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || desk(&app)?.remove(&id)).await.map_err(|e| e.to_string())?
}

/// Stop the one being written (what was written is kept).
#[tauri::command]
pub fn transcriber_stop(app: tauri::AppHandle) {
    if let Ok(d) = desk(&app) { d.stop.store(true, std::sync::atomic::Ordering::SeqCst); }
}

/// Try a failed one again.
#[tauri::command]
pub async fn transcriber_retry(app: tauri::AppHandle, id: String) -> Result<ItemView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let d = desk(&app)?;
        let mut it = d.get(&id).ok_or("unknown")?;
        if it.state != "failed" && it.state != "needs_model" { return Err("not_failed".into()); }
        it.state = "waiting".into();
        it.error.clear();
        d.save(&it)?;
        d.requeue(&it.id);
        tell(&app, &it);
        Ok(it.view())
    }).await.map_err(|e| e.to_string())?
}

/// TR-U5: tap a name to rename it everywhere in this recording.
#[tauri::command]
pub async fn transcriber_rename(app: tauri::AppHandle, id: String, label: String, name: String) -> Result<Item, String> {
    tauri::async_runtime::spawn_blocking(move || desk(&app)?.rename_speaker(&id, &label, &name)).await.map_err(|e| e.to_string())?
}

/// TR-U7: Save as Word / PDF / Subtitles (SRT) / text, in Documents/Super App/Transcripts (never replacing a file).
#[tauri::command]
pub async fn transcriber_save(app: tauri::AppHandle, id: String, kind: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let d = desk(&app)?;
        let it = d.get(&id).ok_or("unknown")?;
        if it.lines.is_empty() { return Err("empty".into()); }
        std::fs::create_dir_all(&d.docs).map_err(|e| e.to_string())?;
        let free = |ext: &str| {
            let base = transcriber_desk::safe_file_name(&it.name);
            let mut p = d.docs.join(format!("{base}.{ext}"));
            let mut k = 2;
            while p.exists() { p = d.docs.join(format!("{base} ({k}).{ext}")); k += 1; }
            p
        };
        match kind.as_str() {
            "srt" | "txt" => {
                let p = free(&kind);
                let body = if kind == "srt" { transcriber_desk::srt(&it) } else { transcriber_desk::text(&it) };
                std::fs::write(&p, body).map_err(|e| e.to_string())?;
                Ok(p.to_string_lossy().to_string())
            }
            "docx" | "pdf" => {
                let chat = app.state::<crate::chat::ChatDesk>();
                let f = chat.tools.files.as_ref().ok_or("no_maker")?;
                let spec = transcriber_desk::file_spec(&it, &kind);
                let r = crate::file_tool::build(&f.python, &f.maker, &d.docs, &f.templates, f.browser.as_deref(), None, &spec)?;
                r["path"].as_str().map(String::from).ok_or_else(|| r["error"].as_str().unwrap_or("maker").to_string())
            }
            _ => Err("kind".into()),
        }
    }).await.map_err(|e| e.to_string())?
}

/// TR-U7 Add to a library: the transcript (text with times and names) becomes a book in that library.
#[tauri::command]
pub async fn transcriber_to_library(app: tauri::AppHandle, id: String, library: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let d = desk(&app)?;
        let it = d.get(&id).ok_or("unknown")?;
        if it.lines.is_empty() { return Err("empty".into()); }
        let lib = app.state::<crate::chat::ChatDesk>().library.clone().ok_or("no_helper")?;
        // the book is a text file kept with the transcript (the library reads it; it is never changed)
        let p = d.root.join(&it.id).join(format!("{}.txt", transcriber_desk::safe_file_name(&it.name)));
        std::fs::write(&p, transcriber_desk::text(&it)).map_err(|e| e.to_string())?;
        let a = app.clone();
        lib.add(&library, &[p], &mut |step| { let _ = a.emit("library", json!({ "id": library, "step": step })); })
    }).await.map_err(|e| e.to_string())?
}

// ---------- the speech model (TR-U1): its row and its download (the screen asks first) ----------

#[tauri::command]
pub fn speech_view(host: tauri::State<'_, EngineHost>, m: tauri::State<'_, SpeechDesk>) -> Option<models::ItemOut> {
    let engine = host.models();
    let loaded: Vec<(String, &str, Option<u64>)> = engine.iter().map(|x| (x.id.clone(), x.state, x.size_mb)).collect();
    m.0.view(&loaded, host.budget_mb(), host.reserve_mb).items.into_iter().next()
}

/// Ali said yes (size, licence and source shown first). When the files are checked, the engine restarts so it
/// reads the speech model's settings, and recordings waiting for it go back in the queue.
#[tauri::command]
pub fn speech_download(app: tauri::AppHandle, m: tauri::State<'_, SpeechDesk>) -> Result<(), String> {
    let arrived: models::Arrived = Arc::new(move |_id: &str| {
        app.state::<EngineHost>().try_again();
        requeue_needs_model(&app);
    });
    m.0.start_download(superapp_engine::speech::ID, arrived).map_err(String::from)
}

#[tauri::command]
pub fn speech_download_pause(m: tauri::State<'_, SpeechDesk>) -> bool {
    m.0.pause_download(superapp_engine::speech::ID)
}
