//! Screen helper (Ali's OK SC1 + SC2, mockups/rest_combined.html): Ctrl+Shift+Space takes a picture of the screen
//! (Windows' own GDI, no extra library), the app shows it full screen; Ali draws a box around anything and asks (SC1),
//! or asks "where do I click to …" and the app draws an arrow on the picture, step by step (SC2) — it only shows, it
//! never clicks. The laptop's Photos model reads the picture on 127.0.0.1; the picture is kept in memory only.
//! The exact parts are here and tested: cutting the box out, and checking the model's answer is a box inside the
//! picture (else "not found", nothing drawn).

use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::Manager;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rect { pub x: u32, pub y: u32, pub w: u32, pub h: u32 }

/// The last picture of the screen: width, height, RGBA.
#[derive(Default)]
pub struct Shot(pub Mutex<Option<(u32, u32, Vec<u8>)>>);

/// Cut the box out of an RGBA picture and make it a PNG (the box is first kept inside the picture).
pub fn crop_png(w: u32, h: u32, rgba: &[u8], r: Rect) -> Result<Vec<u8>, String> {
    if rgba.len() != (w as usize) * (h as usize) * 4 { return Err("bad_picture".into()); }
    let x = r.x.min(w.saturating_sub(1)); let y = r.y.min(h.saturating_sub(1));
    let cw = r.w.min(w - x).max(1); let ch = r.h.min(h - y).max(1);
    let mut out = Vec::with_capacity((cw * ch * 4) as usize);
    for row in y..y + ch {
        let a = ((row * w + x) * 4) as usize;
        out.extend_from_slice(&rgba[a..a + (cw * 4) as usize]);
    }
    let img = image::RgbaImage::from_raw(cw, ch, out).ok_or("bad_picture")?;
    let mut png = Vec::new();
    image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(png)
}

/// The model's answer for "where is …" → a box inside the picture, or None ("NOT_FOUND", no box, a box outside the
/// picture, a box of zero size or nearly the whole screen — none of these is drawn).
pub fn parse_box(answer: &str, w: u32, h: u32) -> Option<Rect> {
    if answer.contains("NOT_FOUND") { return None; }
    let a = answer.find('{')?; let b = answer[a..].find('}')? + a;
    let v: serde_json::Value = serde_json::from_str(&answer[a..=b]).ok()?;
    let n = |k: &str| v.get(k).and_then(|x| x.as_f64()).filter(|x| x.is_finite() && *x >= 0.0);
    let (x, y, bw, bh) = (n("x")?, n("y")?, n("w")?, n("h")?);
    if bw < 2.0 || bh < 2.0 || x + bw > w as f64 + 1.0 || y + bh > h as f64 + 1.0 { return None; }
    if bw * bh > 0.8 * (w as f64) * (h as f64) { return None; } // "the whole screen" isn't an answer
    Some(Rect { x: x.round() as u32, y: y.round() as u32, w: bw.round() as u32, h: bh.round() as u32 })
}

/// A picture of the whole screen (all monitors), RGBA.
#[cfg(windows)]
pub fn grab() -> Result<(u32, u32, Vec<u8>), String> {
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let (x, y) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
        let (w, h) = (GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN));
        if w <= 0 || h <= 0 { return Err("no_screen".into()); }
        let screen = GetDC(std::ptr::null_mut());
        let mem = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(mem, bmp as _);
        let ok = BitBlt(mem, 0, 0, w, h, screen, x, y, SRCCOPY | CAPTUREBLT);
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -h; // top row first
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB as _;
        let mut buf = vec![0u8; (w as usize) * (h as usize) * 4];
        let lines = GetDIBits(mem, bmp, 0, h as u32, buf.as_mut_ptr() as _, &mut bi, DIB_RGB_COLORS);
        SelectObject(mem, old);
        DeleteObject(bmp as _);
        DeleteDC(mem);
        ReleaseDC(std::ptr::null_mut(), screen);
        if ok == 0 || lines == 0 { return Err("capture_failed".into()); }
        for px in buf.chunks_exact_mut(4) { px.swap(0, 2); px[3] = 255; } // BGRA → RGBA
        Ok((w as u32, h as u32, buf))
    }
}
#[cfg(not(windows))]
pub fn grab() -> Result<(u32, u32, Vec<u8>), String> { Err("windows_only".into()) }

pub const WINDOW: &str = "screen";

/// The shortcut: take the picture first (before our window covers anything), then show it full screen.
pub fn start(app: &tauri::AppHandle) {
    let shot = grab();
    let ok = shot.is_ok();
    if let Ok(s) = shot { *app.state::<Shot>().0.lock().unwrap_or_else(|e| e.into_inner()) = Some(s); }
    if let Some(w) = app.get_webview_window(WINDOW) {
        let _ = w.show(); let _ = w.set_focus();
        use tauri::Emitter;
        let _ = w.emit("screen-shot", ok);
    }
}

fn png_b64(png: &[u8]) -> String { use base64::Engine; base64::engine::general_purpose::STANDARD.encode(png) }

/// The picture, smaller, for showing (the screen's own size can be 2880 × 1800 on the PX13).
#[tauri::command]
pub fn screen_picture(shot: tauri::State<'_, Shot>) -> Result<serde_json::Value, String> {
    let g = shot.0.lock().unwrap_or_else(|e| e.into_inner());
    let (w, h, rgba) = g.as_ref().ok_or("no_picture")?;
    let png = crop_png(*w, *h, rgba, Rect { x: 0, y: 0, w: *w, h: *h })?;
    Ok(serde_json::json!({ "w": w, "h": h, "png": png_b64(&png) }))
}
/// SC1: the box Ali drew (screen pixels) + his question → the Photos model's answer.
#[tauri::command]
pub async fn screen_ask(app: tauri::AppHandle, rect: Rect, question: String) -> Result<String, String> {
    if question.trim().is_empty() || question.chars().count() > 500 { return Err("question".into()); }
    let png = { let s = app.state::<Shot>(); let g = s.0.lock().unwrap_or_else(|e| e.into_inner()); let (w, h, rgba) = g.as_ref().ok_or("no_picture")?; crop_png(*w, *h, rgba, rect)? };
    let ask = format!("This is part of a Windows screen. {} Answer briefly and simply, in the question's language.", question.trim());
    let b64 = png_b64(&png);
    tauri::async_runtime::spawn_blocking(move || {
        let (host, desk, chat) = (app.state::<crate::host::EngineHost>(), app.state::<crate::models::ModelsDesk>(), app.state::<crate::chat::ChatDesk>());
        chat.look(&host, &desk, &b64, "image/png", &ask, 400)
    }).await.map_err(|e| e.to_string())?
}
/// SC2: "where do I click to …" → a box on the picture (checked), or None when the model can't find it.
#[tauri::command]
pub async fn screen_find(app: tauri::AppHandle, target: String) -> Result<Option<Rect>, String> {
    if target.trim().is_empty() || target.chars().count() > 200 { return Err("question".into()); }
    let (w, h, png) = { let s = app.state::<Shot>(); let g = s.0.lock().unwrap_or_else(|e| e.into_inner()); let (w, h, rgba) = g.as_ref().ok_or("no_picture")?; (*w, *h, crop_png(*w, *h, rgba, Rect { x: 0, y: 0, w: *w, h: *h })?) };
    let ask = format!("This picture of a Windows screen is {w} × {h} pixels. Where should the person click next to: {}? \
Answer ONLY a JSON box in this picture's pixels: {{\"x\":…,\"y\":…,\"w\":…,\"h\":…}}, or NOT_FOUND.", target.trim());
    let b64 = png_b64(&png);
    let a = tauri::async_runtime::spawn_blocking(move || {
        let (host, desk, chat) = (app.state::<crate::host::EngineHost>(), app.state::<crate::models::ModelsDesk>(), app.state::<crate::chat::ChatDesk>());
        chat.look(&host, &desk, &b64, "image/png", &ask, 80)
    }).await.map_err(|e| e.to_string())??;
    Ok(parse_box(&a, w, h))
}
/// "Next step": hide our window, take a new picture, show it again (SC2 goes step by step).
#[tauri::command]
pub async fn screen_again(app: tauri::AppHandle) -> Result<bool, String> {
    if let Some(w) = app.get_webview_window(WINDOW) { let _ = w.hide(); }
    std::thread::sleep(std::time::Duration::from_millis(250)); // the window is really gone before the picture
    let ok = grab().map(|s| { *app.state::<Shot>().0.lock().unwrap_or_else(|e| e.into_inner()) = Some(s); }).is_ok();
    if let Some(w) = app.get_webview_window(WINDOW) { let _ = w.show(); let _ = w.set_focus(); }
    Ok(ok)
}
#[tauri::command]
pub fn screen_close(app: tauri::AppHandle) {
    *app.state::<Shot>().0.lock().unwrap_or_else(|e| e.into_inner()) = None; // the picture isn't kept
    if let Some(w) = app.get_webview_window(WINDOW) { let _ = w.hide(); }
}
#[tauri::command]
pub fn screen_start(app: tauri::AppHandle) {
    if let Some(m) = app.get_webview_window("main") { let _ = m.minimize(); }
    std::thread::sleep(std::time::Duration::from_millis(300));
    start(&app);
}
