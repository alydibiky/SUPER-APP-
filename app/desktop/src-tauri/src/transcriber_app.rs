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
/// JS3: Jais-ASR's own small list (Arabic notes; downloaded only after Ali presses Download, U4).
pub struct JaisDesk(pub ModelsDesk);

pub(crate) fn desk(app: &tauri::AppHandle) -> Result<Arc<TranscriberDesk>, String> {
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
            // JS3: nothing to write: Jais's engine (about 8 GB) is stopped after a quiet while
            if let Some(j) = app.try_state::<Arc<crate::jais_engine::JaisEngine>>() { j.idle(); }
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
    *d.live_s.lock().unwrap() = 0.0;
    it.model = superapp_engine::speech::model().name;
    it.lines.clear();
    it.done_s = 0.0;
    let _ = d.save(it);
    tell(app, it);
    // JS3: Arabic notes go to Jais-ASR when it can be used (engine in the app, model downloaded, not "Always use
    // Qwen3-ASR"); if its engine can't start, Qwen3-ASR writes the note as before (never lost)
    let jais = app.try_state::<Arc<crate::jais_engine::JaisEngine>>().filter(|j| j.usable()).and_then(|j| j.port().ok());
    let (a, id) = (app.clone(), it.id.clone());
    let mut lines: Vec<transcriber_desk::Line> = vec![];
    let r = d.write(it, port, jais, &mut |p| {
        let line = transcriber_desk::lines_from(&json!([p["piece"]])).pop();
        if let Some(l) = &line { lines.push(l.clone()); }
        let _ = a.emit("transcriber", json!({ "id": id, "line": line, "done_s": p["done_s"], "total_s": p["total_s"] }));
        if let Some(x) = p["done_s"].as_f64() { *d.live_s.lock().unwrap() = x; }
    });
    match r {
        Ok(()) => {
            name_speakers(app, d, it);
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

/// TR-U6: with the speaker pack installed, each line gets its speaker ("Speaker 1"…; Ali renames them).
/// Without it, or if it fails, the text stays as written (never lost), and `names_error` says why.
fn name_speakers(app: &tauri::AppHandle, d: &TranscriberDesk, it: &mut Item) {
    let Some(pack) = app.try_state::<Arc<crate::speaker_pack::SpeakerPack>>() else { return };
    if !pack.installed() || it.lines.is_empty() { return; }
    let Some(wav) = d.sound_path(&it.id) else { return };
    it.state = "naming".into();
    let _ = d.save(it);
    tell(app, it);
    match pack.name(&wav, &it.lines) {
        Ok(lines) => { it.lines = lines; it.names_error.clear(); }
        Err(e) => it.names_error = e,
    }
}

/// After the pack's download: recordings already written get their names too (one at a time, in the background).
pub fn name_all_done(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        let Ok(d) = desk(&app) else { return };
        for mut it in d.items().into_iter().filter(|i| i.state == "done" && !i.lines.is_empty() && i.lines.iter().all(|l| l.speaker.is_empty())) {
            if *d.busy.lock().unwrap() == it.id { continue; }
            name_speakers(&app, &d, &mut it);
            it.state = "done".into();
            let _ = d.save(&it);
            tell(&app, &it);
        }
    });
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

/// JS3 (U4): Jais-ASR's row (size, licence, free space, download progress), like the speech model's.
#[tauri::command]
pub fn jais_model_view(host: tauri::State<'_, EngineHost>, m: tauri::State<'_, JaisDesk>) -> Option<models::ItemOut> {
    m.0.view(&[], host.budget_mb(), host.reserve_mb).items.into_iter().next()
}

/// Ali pressed Download (6.7 GB, Apache-2.0, free space shown first). Until it arrives, Qwen3-ASR writes every note.
#[tauri::command]
pub fn jais_download(m: tauri::State<'_, JaisDesk>) -> Result<(), String> {
    m.0.start_download(superapp_engine::speech::JAIS_ID, Arc::new(|_id: &str| {})).map_err(String::from)
}

#[tauri::command]
pub fn jais_download_pause(m: tauri::State<'_, JaisDesk>) -> bool {
    m.0.pause_download(superapp_engine::speech::JAIS_ID)
}

// ---------- TR-U2/U3: recordings sent in the chat ----------

/// A recording longer than this (5 minutes) is not waited for in the chat: it goes on in the 🎙 Transcriber list.
pub const CHAT_WAIT_S: f64 = 300.0;
/// Waiting behind another recording longer than this: the same (Ali keeps chatting).
pub const CHAT_QUEUE_WAIT: std::time::Duration = std::time::Duration::from_secs(20);

pub enum Hear {
    /// written out (none = nothing to hear): answer now
    Ready(Vec<transcriber_desk::Heard>),
    /// goes on in the Transcriber; the screen asks again when it is done
    Later,
    /// can't: the speech model is missing ("speech_model"), or every recording failed ("heard_failed")
    Stop(String),
}

/// A sound file the Transcriber reads (by its ending).
pub fn is_sound_path(p: &std::path::Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| transcriber_desk::SOUND_ENDS.contains(&e.to_lowercase().as_str()))
}

/// TR-U2/U3: the recordings in a chat message (new files, or `ids` already in the list) are written out first.
/// Short ones are waited for with progress in the chat; a long one, or one stuck behind another recording, goes on
/// in the Transcriber and the chat says so (HearLater).
pub fn hear_for_chat(app: &tauri::AppHandle, paths: &[PathBuf], ids: &[String], text: &str, emit: &mut dyn FnMut(crate::chat::ChatEvent)) -> Hear {
    use crate::chat::ChatEvent;
    let Ok(d) = desk(app) else { return Hear::Ready(vec![]) };
    let mut ids: Vec<String> = ids.iter().filter(|i| d.get(i).is_some()).cloned().collect();
    let sounds: Vec<PathBuf> = paths.iter().filter(|p| p.is_file() && is_sound_path(p)).cloned().collect();
    if !sounds.is_empty() { ids.extend(add_paths(app, &sounds, "chat").into_iter().map(|v| v.id)); }
    if ids.is_empty() { return Hear::Ready(vec![]); }
    let t0 = std::time::Instant::now();
    let mut last = (-1.0f64, -1.0f64);
    loop {
        let items: Vec<Item> = ids.iter().filter_map(|i| d.get(i)).collect();
        if items.is_empty() { return Hear::Ready(vec![]); }
        let name = items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>().join(", ");
        if items.iter().any(|i| i.state == "needs_model") && !speech_installed(app) { return Hear::Stop("speech_model".into()); }
        if items.iter().all(|i| i.state == "done" || i.state == "failed") {
            let done: Vec<transcriber_desk::Heard> = items.iter().filter(|i| i.state == "done").map(transcriber_desk::Heard::of).collect();
            if done.is_empty() { return Hear::Stop("heard_failed".into()); }
            for h in &done { emit(ChatEvent::Heard { heard: h.clone() }); }
            return Hear::Ready(done);
        }
        let busy = d.busy.lock().unwrap().clone();
        let behind = !busy.is_empty() && !ids.contains(&busy);
        let total: f64 = items.iter().map(|i| i.seconds).sum();
        if items.iter().any(|i| i.seconds > CHAT_WAIT_S && i.state != "done") || (behind && t0.elapsed() > CHAT_QUEUE_WAIT) {
            emit(ChatEvent::HearLater { ids: ids.clone(), name, seconds: total, text: text.to_string() });
            return Hear::Later;
        }
        let live = *d.live_s.lock().unwrap();
        let done_s: f64 = items.iter().map(|i| if i.state == "done" { i.seconds } else if i.id == busy { live.min(i.seconds) } else { 0.0 }).sum();
        if (done_s, total) != last {
            last = (done_s, total);
            emit(ChatEvent::Hearing { name, done_s, total_s: total });
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}

// ---------- TR-U8–U10: WhatsApp / Telegram chat exports (W1 + W2 + W3) ----------

fn exports(app: &tauri::AppHandle) -> Result<Arc<crate::chat_exports::ExportDesk>, String> {
    app.try_state::<Arc<crate::chat_exports::ExportDesk>>().map(|d| d.inner().clone()).ok_or_else(|| "no_helper".to_string())
}

/// One record as the screen shows it: the chat, and each sent voice note's state and lines.
fn export_full(app: &tauri::AppHandle, e: crate::chat_exports::Export) -> serde_json::Value {
    let d = desk(app).ok();
    let heard: serde_json::Map<String, serde_json::Value> = e.voices.iter().filter(|v| !v.item.is_empty())
        .filter_map(|v| {
            let it = d.as_ref()?.get(&v.item)?;
            Some((v.n.to_string(), json!({ "id": it.id, "state": it.state, "error": it.error, "seconds": it.seconds, "done_s": it.done_s, "lines": it.lines })))
        })
        .collect();
    json!({ "view": e.view(), "export": e, "heard": heard })
}

#[tauri::command]
pub async fn chatx_list(app: tauri::AppHandle) -> Result<Vec<crate::chat_exports::ExportView>, String> {
    tauri::async_runtime::spawn_blocking(move || Ok(exports(&app)?.list())).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn chatx_get(app: tauri::AppHandle, id: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let e = exports(&app)?.get(&id).ok_or("unknown")?;
        Ok(export_full(&app, e))
    }).await.map_err(|e| e.to_string())?
}

/// W1: "Process a chat…": the export's zip, its chat file (.txt / result.json) or its folder.
/// `path` comes from a drop on the screen; with none, Windows' own picker opens.
#[tauri::command]
pub async fn chatx_open(app: tauri::AppHandle, folder: bool, dropped: bool) -> Result<Option<serde_json::Value>, String> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let x = exports(&app)?;
        let path = if dropped {
            app.state::<crate::attach::AttachDesk>().take().into_iter().flat_map(|c| c.paths).map(PathBuf::from).next()
        } else if folder {
            app.dialog().file().blocking_pick_folder().and_then(|p| p.into_path().ok())
        } else {
            app.dialog().file().add_filter("Chat export", &["zip", "txt", "json"]).blocking_pick_file().and_then(|p| p.into_path().ok())
        };
        let Some(path) = path else { return Ok(None) };
        let e = x.open(&path, crate::chats::now_ms())?;
        Ok(Some(export_full(&app, e)))
    }).await.map_err(|e| e.to_string())?
}

/// W2: point at the phone's Voice Notes folder → voice notes without a file are matched by time.
#[tauri::command]
pub async fn chatx_folder(app: tauri::AppHandle, id: String) -> Result<Option<serde_json::Value>, String> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let x = exports(&app)?;
        let Some(dir) = app.dialog().file().blocking_pick_folder().and_then(|p| p.into_path().ok()) else { return Ok(None) };
        let e = x.with_folder(&id, &dir)?;
        Ok(Some(export_full(&app, e)))
    }).await.map_err(|e| e.to_string())?
}

/// W1 "Transcribe N voice notes": each usable file joins the Transcriber's queue (marked as this chat's).
#[tauri::command]
pub async fn chatx_transcribe(app: tauri::AppHandle, id: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let x = exports(&app)?;
        let d = desk(&app)?;
        let e = x.get(&id).ok_or("unknown")?;
        let from = format!("chat:{id}");
        let mut sent = vec![];
        for (n, p) in e.to_send() {
            if let Some(it) = d.add(std::slice::from_ref(&p), &from, crate::chats::now_ms()).into_iter().next() {
                tell(&app, &it);
                sent.push((n, it.id));
            }
        }
        let e = x.set_items(&id, &sent)?;
        Ok(export_full(&app, e))
    }).await.map_err(|e| e.to_string())?
}

/// W3 Right / Wrong on a voice note matched by time.
#[tauri::command]
pub async fn chatx_check(app: tauri::AppHandle, id: String, n: u64, check: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let e = exports(&app)?.check(&id, n, &check)?;
        Ok(export_full(&app, e))
    }).await.map_err(|e| e.to_string())?
}

fn export_items(app: &tauri::AppHandle, e: &crate::chat_exports::Export) -> std::collections::BTreeMap<String, Item> {
    let Ok(d) = desk(app) else { return Default::default() };
    e.voices.iter().filter(|v| !v.item.is_empty()).filter_map(|v| d.get(&v.item).map(|it| (it.id.clone(), it))).collect()
}

/// W3 Save: the readable record as Word / PDF / text, in Documents/Super App/Transcripts (never replacing a file).
#[tauri::command]
pub async fn chatx_save(app: tauri::AppHandle, id: String, kind: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let d = desk(&app)?;
        let e = exports(&app)?.get(&id).ok_or("unknown")?;
        let items = export_items(&app, &e);
        std::fs::create_dir_all(&d.docs).map_err(|x| x.to_string())?;
        match kind.as_str() {
            "txt" => {
                let base = transcriber_desk::safe_file_name(&e.name);
                let mut p = d.docs.join(format!("{base}.txt"));
                let mut k = 2;
                while p.exists() { p = d.docs.join(format!("{base} ({k}).txt")); k += 1; }
                std::fs::write(&p, crate::chat_exports::text(&e, &items)).map_err(|x| x.to_string())?;
                Ok(p.to_string_lossy().to_string())
            }
            "docx" | "pdf" => {
                let chat = app.state::<crate::chat::ChatDesk>();
                let f = chat.tools.files.as_ref().ok_or("no_maker")?;
                let spec = crate::chat_exports::file_spec(&e, &items, &kind);
                let r = crate::file_tool::build(&f.python, &f.maker, &d.docs, &f.templates, f.browser.as_deref(), None, &spec)?;
                r["path"].as_str().map(String::from).ok_or_else(|| r["error"].as_str().unwrap_or("maker").to_string())
            }
            _ => Err("kind".into()),
        }
    }).await.map_err(|e| e.to_string())?
}

/// Remove (asked first on the screen): the app's record, its unpacked copy and its voice notes' transcripts.
/// Ali's export file and his Voice Notes folder are never touched.
#[tauri::command]
pub async fn chatx_remove(app: tauri::AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let e = exports(&app)?.remove(&id)?;
        if let Ok(d) = desk(&app) {
            for v in e.voices.iter().filter(|v| !v.item.is_empty()) {
                // the one being written now is stopped first (else it would be left behind with no chat)
                if *d.busy.lock().unwrap() == v.item {
                    d.stop.store(true, std::sync::atomic::Ordering::SeqCst);
                    for _ in 0..100 { if *d.busy.lock().unwrap() != v.item { break; } std::thread::sleep(std::time::Duration::from_millis(50)); }
                }
                let _ = d.remove(&v.item);
            }
        }
        Ok(())
    }).await.map_err(|e| e.to_string())?
}

/// W2 ▶ on a matched voice note (to check it before Right / Wrong): its own file, read as it is. Only a path the
/// record holds can be read, and only a voice-note size (a big file is no voice note).
#[tauri::command]
pub async fn chatx_sound(app: tauri::AppHandle, id: String, n: u64) -> Result<tauri::ipc::Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let e = exports(&app)?.get(&id).ok_or("unknown")?;
        let p = e.voices.iter().find(|v| v.n == n).and_then(|v| v.path.clone()).ok_or("not_found")?;
        let len = std::fs::metadata(&p).map_err(|_| "not_found".to_string())?.len();
        if len > 64 * 1024 * 1024 { return Err("too_big".into()); }
        std::fs::read(&p).map(tauri::ipc::Response::new).map_err(|_| "not_found".to_string())
    }).await.map_err(|e| e.to_string())?
}

// ---------- TR-U6: the speaker pack (asked first on the screen) ----------

fn pack(app: &tauri::AppHandle) -> Result<Arc<crate::speaker_pack::SpeakerPack>, String> {
    app.try_state::<Arc<crate::speaker_pack::SpeakerPack>>().map(|d| d.inner().clone()).ok_or_else(|| "no_helper".to_string())
}

#[tauri::command]
pub fn speakers_view(app: tauri::AppHandle) -> Result<crate::speaker_pack::PackView, String> { Ok(pack(&app)?.view()) }

/// Ali said yes: download (in the background), then name the recordings already written.
#[tauri::command]
pub fn speakers_download(app: tauri::AppHandle) -> Result<(), String> {
    let p = pack(&app)?;
    if matches!(p.view().state.as_str(), "downloading" | "installing") { return Ok(()); }
    std::thread::spawn(move || {
        let free = superapp_engine::download::free_space(&p.dir.parent().map(|d| d.to_path_buf()).unwrap_or_else(|| p.dir.clone()));
        if p.get(&superapp_engine::download::Web::default(), free, std::time::Duration::from_secs(3)).is_ok() {
            name_all_done(app);
        }
    });
    Ok(())
}

#[tauri::command]
pub fn speakers_pause(app: tauri::AppHandle) -> Result<(), String> {
    pack(&app)?.cancel.store(true, std::sync::atomic::Ordering::SeqCst);
    Ok(())
}

/// One recording again (e.g. after the pack arrived, or to try once more after names_failed).
#[tauri::command]
pub async fn transcriber_name(app: tauri::AppHandle, id: String) -> Result<Item, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let d = desk(&app)?;
        let mut it = d.get(&id).ok_or("unknown")?;
        if it.state != "done" { return Err("busy".into()); }
        if !pack(&app)?.installed() { return Err("no_pack".into()); }
        name_speakers(&app, &d, &mut it);
        it.state = "done".into();
        d.save(&it)?;
        tell(&app, &it);
        Ok(it)
    }).await.map_err(|e| e.to_string())?
}

// ---------- TR-U5 / TR-U10: Summary / To do / Decisions / Translate (the AI writes; code checks every [time]) ----------

/// Ask the AI for a tab; the last error (e.g. "busy": the chat is answering) is kept to tell the screen.
fn tab_write(app: &tauri::AppHandle, kind: &str, src: &[crate::tabs::Src], chat: bool) -> Result<crate::tabs::Tab, String> {
    let max = if kind == "translate" { 9000 } else { 1500 };
    let mut last = String::new();
    let r = crate::tabs::write(kind, src, chat, &mut |what: &str, body: &str| {
        let desk = app.state::<crate::chat::ChatDesk>();
        match desk.ask_long(&app.state::<EngineHost>(), &app.state::<ModelsDesk>(), &format!("{body}\n\n{what}"), max) {
            Ok(a) => Some(a),
            Err(e) => { last = e; None }
        }
    });
    r.map_err(|e| if e == "no_answer" && !last.is_empty() { last } else { e })
}

/// The tab, written once and kept; written again when asked or when the text changed since (a rename).
#[tauri::command]
pub async fn transcriber_tab(app: tauri::AppHandle, id: String, kind: String, again: bool) -> Result<crate::tabs::Tab, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let d = desk(&app)?;
        let it = d.get(&id).ok_or("unknown")?;
        if it.state != "done" || it.lines.is_empty() { return Err("empty".into()); }
        let src = transcriber_desk::tab_source(&it);
        let hash = crate::tabs::source_hash(&src);
        if !again {
            if let (Some(text), Some(info)) = (it.tabs.get(&kind), it.tabs_info.get(&kind)) {
                if info.source_hash == hash { return Ok(crate::tabs::Tab { text: text.clone(), ..info.clone() }); }
            }
        }
        let tab = tab_write(&app, &kind, &src, false)?;
        let mut it = d.get(&id).ok_or("unknown")?;
        it.tabs.insert(kind.clone(), tab.text.clone());
        it.tabs_info.insert(kind, crate::tabs::Tab { text: String::new(), ..tab.clone() });
        d.save(&it)?;
        Ok(tab)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn chatx_tab(app: tauri::AppHandle, id: String, kind: String, again: bool) -> Result<crate::tabs::Tab, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if kind == "translate" { return Err("kind".into()); }
        let x = exports(&app)?;
        let e = x.get(&id).ok_or("unknown")?;
        let items = export_items(&app, &e);
        let src = crate::chat_exports::tab_source(&e, &items);
        let hash = crate::tabs::source_hash(&src);
        if !again {
            if let Some(t) = e.tabs.get(&kind).filter(|t| t.source_hash == hash) { return Ok(t.clone()); }
        }
        let tab = tab_write(&app, &kind, &src, true)?;
        x.set_tab(&id, &kind, tab.clone())?;
        Ok(tab)
    }).await.map_err(|e| e.to_string())?
}
