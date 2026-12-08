//! OCR-U1–U7 (Ali's OK 2026-12-08): the screen's buttons for the scanned-page reader.
//! - `ocr_view` / `ocr_download` / `ocr_pause_download` / `ocr_remove`: the pack (Settings · Add-ons and the ask sheet);
//! - `ocr_read` / `ocr_pause` / `ocr_now`: reading a library's scanned books, one at a time, with "ocr" events:
//!   `{ id, book, title, page, pages }` while reading, `{ id, book, done: { read, empty: [labels] } }` after each book,
//!   `{ id, finished: true, read, empty }` at the end, `{ id, book, error }` if a book can't be read.
//! Nothing is downloaded or read by itself: every start comes from a button Ali pressed (OCR-U6).
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};

use crate::ocr_pack::{OcrPack, PackView};

/// What is being read right now (the bottom bar, OCR-U7), and the Pause switch.
#[derive(Default)]
pub struct OcrReading {
    pub stop: AtomicBool,
    pub now: Mutex<Option<ReadNow>>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct ReadNow {
    pub id: String,
    pub book: i64,
    pub title: String,
    pub page: u32,
    pub pages: u32,
    /// books still waiting after this one
    pub left: Vec<i64>,
}

pub fn manage(app: &tauri::App, data: Option<&std::path::Path>) {
    if let Ok((files, parts)) = crate::ocr_pack::from_catalog(crate::ocr_pack::CATALOG) {
        let dir = data.map(|d| d.join("packs").join("ocr")).unwrap_or_else(|| std::path::PathBuf::from("packs/ocr"));
        app.manage(Arc::new(OcrPack::new(dir, files, parts)));
    }
    app.manage(Arc::new(OcrReading::default()));
}

fn pack(app: &tauri::AppHandle) -> Result<Arc<OcrPack>, String> {
    app.try_state::<Arc<OcrPack>>().map(|p| p.inner().clone()).ok_or_else(|| "no_helper".to_string())
}
fn reading(app: &tauri::AppHandle) -> Arc<OcrReading> { app.state::<Arc<OcrReading>>().inner().clone() }

#[tauri::command]
pub fn ocr_view(app: tauri::AppHandle) -> Result<PackView, String> { Ok(pack(&app)?.view()) }

/// Ali pressed "Download and read N pages" (or Settings' Download…): download in the background; with `id` +
/// `books`, reading starts at once after the download passed its checks (no second ask, OCR-U6).
#[tauri::command]
pub fn ocr_download(app: tauri::AppHandle, id: Option<String>, books: Option<Vec<i64>>) -> Result<(), String> {
    let p = pack(&app)?;
    if matches!(p.view().state.as_str(), "downloading" | "installing") { return Ok(()); }
    std::thread::spawn(move || {
        let free = superapp_engine::download::free_space(p.dir.parent().unwrap_or(&p.dir));
        let ok = p.get(&superapp_engine::download::Web::default(), free, std::time::Duration::from_secs(3)).is_ok();
        let _ = app.emit("ocr_pack", p.view());
        if ok {
            if let (Some(id), Some(books)) = (id, books) { start(&app, id, books); }
        }
    });
    Ok(())
}

#[tauri::command]
pub fn ocr_pause_download(app: tauri::AppHandle) -> Result<(), String> {
    pack(&app)?.cancel.store(true, Ordering::SeqCst);
    Ok(())
}

/// Settings · Add-ons → Remove… (asked first): the reader's folder only; pages already read stay searchable.
#[tauri::command]
pub fn ocr_remove(app: tauri::AppHandle) -> Result<PackView, String> {
    if reading(&app).now.lock().unwrap().is_some() { return Err("busy".into()); }
    let p = pack(&app)?;
    p.remove()?;
    Ok(p.view())
}

/// "Read them" / "Resume": read these books' scanned pages, one book after another.
#[tauri::command]
pub fn ocr_read(app: tauri::AppHandle, id: String, books: Vec<i64>) -> Result<(), String> {
    if !pack(&app)?.installed() { return Err("no_pack".into()); }
    if reading(&app).now.lock().unwrap().is_some() { return Err("busy".into()); }
    start(&app, id, books);
    Ok(())
}

/// Pause: stops after the page being read now is saved (Resume goes on from the next page).
#[tauri::command]
pub fn ocr_pause(app: tauri::AppHandle) -> Result<(), String> {
    reading(&app).stop.store(true, Ordering::SeqCst);
    Ok(())
}

/// The bottom bar asks what is being read (e.g. after the screen was opened again).
#[tauri::command]
pub fn ocr_now(app: tauri::AppHandle) -> Option<ReadNow> { reading(&app).now.lock().unwrap().clone() }

fn start(app: &tauri::AppHandle, id: String, books: Vec<i64>) {
    let r = reading(app);
    {
        let mut now = r.now.lock().unwrap();
        if now.is_some() || books.is_empty() { return; }
        *now = Some(ReadNow { id: id.clone(), book: books[0], left: books[1..].to_vec(), ..Default::default() });
    }
    r.stop.store(false, Ordering::SeqCst);
    let app = app.clone();
    std::thread::spawn(move || {
        let r = reading(&app);
        let (mut read, mut empty) = (0u64, 0u64);
        let mut paused = false;
        let titles = crate::lib_desk_of(&app).ok().and_then(|d| d.books(&id).ok()).unwrap_or_default();
        for (k, &book) in books.iter().enumerate() {
            let title = titles["books"].as_array().into_iter().flatten().find(|b| b["book"] == book)
                .and_then(|b| b["title"].as_str()).unwrap_or("").to_string();
            *r.now.lock().unwrap() = Some(ReadNow { id: id.clone(), book, title: title.clone(), page: 0, pages: 0, left: books[k + 1..].to_vec() });
            let (Ok(d), Ok(p)) = (crate::lib_desk_of(&app), pack(&app)) else { break };
            let a = app.clone();
            let (lid, t2) = (id.clone(), title.clone());
            let rr = r.clone();
            let res = d.read_scanned(&id, book, &p.dir, &r.stop, &mut |line| {
                let (page, pages) = (line["page"].as_u64().unwrap_or(0) as u32, line["pages"].as_u64().unwrap_or(0) as u32);
                if let Some(n) = rr.now.lock().unwrap().as_mut() { n.page = page; n.pages = pages; }
                let _ = a.emit("ocr", serde_json::json!({ "id": lid, "book": book, "title": t2, "page": page, "pages": pages }));
            });
            match res {
                Ok(v) => {
                    let pages = v["pages"].as_array().cloned().unwrap_or_default();
                    let low: Vec<String> = pages.iter().filter(|p| p["words"].as_u64().unwrap_or(0) < 3)
                        .map(|p| p["label"].as_str().unwrap_or("").to_string()).collect();
                    read += pages.len() as u64;
                    empty += low.len() as u64;
                    let _ = app.emit("ocr", serde_json::json!({ "id": id, "book": book, "title": title, "done": { "read": pages.len(), "empty": low } }));
                }
                Err(e) if e == "stopped" => { paused = true; let _ = app.emit("ocr", serde_json::json!({ "id": id, "book": book, "paused": true, "left": books[k..].to_vec() })); break; }
                Err(e) => { let _ = app.emit("ocr", serde_json::json!({ "id": id, "book": book, "title": title, "error": e })); }
            }
        }
        *r.now.lock().unwrap() = None;
        if !paused { let _ = app.emit("ocr", serde_json::json!({ "id": id, "finished": true, "read": read, "empty": empty })); }
    });
}
