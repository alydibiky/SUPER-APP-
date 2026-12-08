//! Settings → Phone link (Ali's U1, U3, U4, OK 2026-12-08): the laptop side.
//! - `phone_view`: what the section shows (on/off, the QR + code while pairing, a phone asking, paired phones);
//! - `phone_on`: the one button "Turn on phone link" (and Turn off);
//! - `phone_pair` / `phone_cancel`: a new QR + code, or stop showing it;
//! - `phone_answer`: Allow or Refuse for the phone that asks;
//! - `phone_remove`: forget a paired phone (the screen asks first).
//!
//! Nothing connects without Allow. The laptop's key, the on switch and the paired phones are kept in the app's
//! data folder (`phone/`); nothing is sent anywhere until Ali turns the link on.
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use superapp_phonelink::link::{self, Host, Laptop, State};
use superapp_phonelink::pairing::{self, Devices, Device, EMOJIS};
use tauri::Manager;
use tokio::sync::{mpsc, oneshot};

/// A phone waiting for Allow.
struct Asking {
    name: String,
    id: String,
    emojis: [usize; 4],
    answer: Option<oneshot::Sender<bool>>,
}

pub struct PhoneDesk {
    dir: PathBuf,
    state: Arc<State>,
    laptop: tokio::sync::Mutex<Option<Laptop>>,
    asking: Arc<Mutex<Option<Asking>>>,
    /// set while the link starts, and the last start error (shown in one line)
    starting: Mutex<bool>,
    error: Mutex<Option<String>>,
    app: Option<tauri::AppHandle>,
}

struct AppHost {
    dir: PathBuf,
    asking: Arc<Mutex<Option<Asking>>>,
    /// the app (None in tests): the phone's questions are answered by its chat desk
    app: Option<tauri::AppHandle>,
}

/// How one question is answered: the real app runs the model; tests give a stand-in.
pub type Answer<'a> = &'a dyn Fn(&crate::chat::ChatDesk, &str, &mut dyn FnMut(crate::chat::ChatEvent));

/// One chat on the laptop and the phone, like Claude (Ali, 2026-12-08). The phone's questions are answered on
/// the laptop by a chat desk of their own, made from the same recipe as the window's: the same saved chats,
/// memory, libraries and settings. A chat started on one side is continued on the other.
/// Requests (JSON, "t"):
/// - `chats`: the chat list, newest first;
/// - `chat` {id}: one saved chat with its turns;
/// - `sync`: every chat (for reading with no connection) and the libraries it can keep;
/// - `lib` {id, after?}: one piece of a library's passages with their search words;
/// - `ask` {id, chat?, text, today?, clock?}: a question, continuing `chat` (or a new chat). Every step of the
///   answer goes back as {"ev": …}; the last part is {"done": true, "chat": id, "answer": …}. The same `id` sent
///   again (the phone lost the line) is never answered twice: the kept result goes back.
/// The biggest voice note the phone may send (the link carries at most 32 MB, base64 makes it a third bigger).
pub const MAX_VOICE: usize = 22 * 1024 * 1024;

pub struct PhoneChat {
    recipe: Arc<dyn Fn() -> crate::chat::ChatDesk + Send + Sync>,
    /// one phone question at a time
    one: Mutex<()>,
    seen: Mutex<superapp_phonelink::queue::Seen>,
    /// where the taken ids are kept, so a restart never answers one twice (None in tests)
    seen_file: Option<PathBuf>,
}

impl PhoneChat {
    pub fn new(recipe: Arc<dyn Fn() -> crate::chat::ChatDesk + Send + Sync>, seen_file: Option<PathBuf>) -> Self {
        let seen = seen_file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        PhoneChat { recipe, one: Mutex::new(()), seen: Mutex::new(seen), seen_file }
    }

    fn keep_seen(&self, seen: &superapp_phonelink::queue::Seen) {
        if let (Some(f), Ok(t)) = (&self.seen_file, serde_json::to_string(seen)) { let _ = write_atomic(f, t.as_bytes()); }
    }

    /// Voice notes from the phone (Ali's U6 / U7): `voice {id, name, data}` keeps the file in
    /// Documents/Super App/Phone voice notes and puts it in the Transcriber's queue, like a recording added on the
    /// laptop; the same `id` sent again is never added twice. `voice_state {rec}` tells how far it is, with the
    /// written lines once done (coral "not sure" lines included).
    pub fn voice(&self, t: &crate::transcriber_desk::TranscriberDesk, inbox: &std::path::Path, body: &serde_json::Value, now: u64, out: &mut dyn FnMut(serde_json::Value)) -> Option<String> {
        use base64::Engine;
        use serde_json::json;
        let s = |k: &str| body.get(k).and_then(|v| v.as_str()).map(str::to_string);
        match s("t").as_deref() {
            Some("voice") => {
                let (Some(qid), Some(data)) = (s("id"), s("data")) else { out(json!({ "error": "bad" })); return None };
                {
                    let mut seen = self.seen.lock().unwrap();
                    if !seen.take(&qid) {
                        match seen.result(&qid).and_then(|r| serde_json::from_str::<serde_json::Value>(r).ok()) {
                            Some(r) => out(r),
                            None => out(json!({ "error": "working" })),
                        }
                        return None;
                    }
                }
                let undo = |me: &Self| me.seen.lock().unwrap().ids.retain(|(x, _)| x != &qid);
                let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data.as_bytes()) else { undo(self); out(json!({ "error": "bad" })); return None };
                if bytes.is_empty() || bytes.len() > MAX_VOICE { undo(self); out(json!({ "error": if bytes.is_empty() { "empty" } else { "too_big" } })); return None; }
                // the phone's own name, made safe; a name already there gets " (2)", " (3)"…
                let name = crate::transcriber_desk::safe_file_name(&s("name").unwrap_or_else(|| "Voice note".into()));
                let (stem, ext) = match name.rsplit_once('.') { Some((a, b)) if !a.is_empty() && b.len() <= 5 => (a.to_string(), format!(".{b}")), _ => (name.clone(), String::new()) };
                let mut path = inbox.join(&name);
                let mut k = 2;
                while path.exists() { path = inbox.join(format!("{stem} ({k}){ext}")); k += 1; }
                if std::fs::create_dir_all(inbox).is_err() || write_atomic(&path, &bytes).is_err() { undo(self); out(json!({ "error": "not_saved" })); return None; }
                let Some(it) = t.add(&[path], "phone", now).into_iter().next() else { undo(self); out(json!({ "error": "not_saved" })); return None };
                let r = json!({ "queued": true, "rec": it.id, "name": it.name });
                let mut seen = self.seen.lock().unwrap();
                seen.finish(&qid, &r.to_string());
                self.keep_seen(&seen);
                drop(seen);
                out(r);
                Some(it.id)
            }
            Some("voice_state") => {
                match s("rec").and_then(|id| t.get(&id)) {
                    Some(it) => out(json!({ "rec": it.id, "state": it.state, "error": it.error, "seconds": it.seconds, "done_s": it.done_s,
                        "lines": if it.state == "done" { serde_json::to_value(&it.lines).unwrap_or_default() } else { json!([]) } })),
                    None => out(json!({ "error": "not_found" })),
                }
                None
            }
            _ => { out(json!({ "error": "not_yet" })); None }
        }
    }

    /// Answer one request. Returns the chat a question changed (the laptop's screen is told).
    pub fn request(&self, body: &serde_json::Value, answer: Answer, out: &mut dyn FnMut(serde_json::Value)) -> Option<String> {
        use serde_json::json;
        let s = |k: &str| body.get(k).and_then(|v| v.as_str()).map(str::to_string);
        match s("t").as_deref() {
            Some("chats") => {
                let desk = (self.recipe)();
                out(json!({ "chats": desk.store().map(|st| st.list()).unwrap_or_default() }));
                None
            }
            Some("chat") => {
                let desk = (self.recipe)();
                match (s("id"), desk.store()) {
                    (Some(id), Some(st)) => match st.load(&id) {
                        Ok(c) => out(json!({ "chat": c })),
                        Err(_) => out(json!({ "error": "not_found" })),
                    },
                    _ => out(json!({ "error": "not_found" })),
                }
                None
            }
            // The phone's offline copy (Ali's F5 / U5): every chat, and the list of libraries it can keep.
            Some("sync") => {
                let desk = (self.recipe)();
                let chats: Vec<superapp_phonelink::offline::SavedChat> = desk.store().map(|st| {
                    st.list().into_iter().filter_map(|r| st.load(&r.id).ok()).map(|c| superapp_phonelink::offline::SavedChat {
                        id: c.id,
                        title: c.title,
                        updated_ms: c.updated_ms,
                        turns: c.turns.into_iter().flat_map(|t| [
                            superapp_phonelink::offline::Turn { who: "you".into(), text: t.user },
                            superapp_phonelink::offline::Turn { who: "app".into(), text: t.answer },
                        ]).collect(),
                    }).collect()
                }).unwrap_or_default();
                let libs: Vec<serde_json::Value> = desk.library.as_ref().map(|d| d.list().into_iter().map(|l| json!({ "id": l.id, "name": l.name })).collect()).unwrap_or_default();
                out(json!({ "chats": chats, "libs": libs }));
                None
            }
            // One piece of a library for the offline copy: its passages after `after`, with the library's own words.
            Some("lib") => {
                let desk = (self.recipe)();
                let after = body.get("after").and_then(|v| v.as_i64()).unwrap_or(0);
                let found = desk.library.as_ref().and_then(|d| s("id").and_then(|id| d.get(&id)).map(|l| (d, l)));
                let Some((d, l)) = found else { out(json!({ "error": "not_found" })); return None };
                match d.call(&l, &json!({ "op": "export", "after": after, "limit": 1000 })) {
                    Ok(r) => {
                        let passages: Vec<superapp_phonelink::offline::Passage> = r["passages"].as_array().into_iter().flatten().map(|p| superapp_phonelink::offline::Passage {
                            book: p["book"].as_str().unwrap_or_default().into(),
                            page: p["page"].as_str().unwrap_or_default().into(),
                            text: p["text"].as_str().unwrap_or_default().into(),
                            words: p["words"].as_array().into_iter().flatten().filter_map(|w| w.as_str().map(str::to_string)).collect(),
                        }).collect();
                        out(json!({ "lib": l.id, "name": l.name, "passages": passages, "next": r["next"], "total": r["total"] }));
                    }
                    Err(why) => out(json!({ "error": why })),
                }
                None
            }
            Some("ask") => {
                let (Some(qid), Some(text)) = (s("id"), s("text")) else { out(json!({ "error": "bad" })); return None };
                {
                    let mut seen = self.seen.lock().unwrap();
                    if !seen.take(&qid) {
                        match seen.result(&qid).and_then(|r| serde_json::from_str::<serde_json::Value>(r).ok()) {
                            Some(r) => out(r),
                            None => out(json!({ "error": "working" })),
                        }
                        return None;
                    }
                }
                let _one = self.one.lock().unwrap_or_else(|e| e.into_inner());
                let desk = (self.recipe)();
                if let Some(c) = s("chat") {
                    if desk.open(&c).is_err() {
                        self.seen.lock().unwrap().ids.retain(|(x, _)| x != &qid);
                        out(json!({ "error": "not_found" }));
                        return None;
                    }
                }
                desk.set_today(s("today"));
                desk.set_clock(s("clock"));
                let mut done = false;
                answer(&desk, &text, &mut |e| {
                    done |= matches!(e, crate::chat::ChatEvent::Done { .. });
                    out(json!({ "ev": e }));
                });
                let chat = desk.current_id();
                let kept = chat.as_ref().and_then(|c| desk.store()?.load(c).ok()).and_then(|c| c.turns.last().cloned());
                if !done || chat.is_none() {
                    // not answered (the engine was busy or not ready): the same id may be asked again
                    self.seen.lock().unwrap().ids.retain(|(x, _)| x != &qid);
                    return None;
                }
                let r = json!({ "done": true, "chat": chat, "answer": kept.map(|t| t.answer).unwrap_or_default() });
                let mut seen = self.seen.lock().unwrap();
                seen.finish(&qid, &r.to_string());
                self.keep_seen(&seen);
                drop(seen);
                out(r);
                chat
            }
            _ => { out(json!({ "error": "not_yet" })); None }
        }
    }
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

impl Host for AppHost {
    fn ask_allow(&self, phone_name: &str, phone_id: &str, emojis: [usize; 4], answer: oneshot::Sender<bool>) {
        // a newer phone asking replaces an older question (the older one is refused)
        let mut g = self.asking.lock().unwrap();
        if let Some(mut old) = g.take() { if let Some(a) = old.answer.take() { let _ = a.send(false); } }
        *g = Some(Asking { name: phone_name.into(), id: phone_id.into(), emojis, answer: Some(answer) });
    }
    fn save_devices(&self, devices: &Devices) {
        let _ = write_atomic(&self.dir.join("devices.json"), devices.to_json().as_bytes());
    }
    fn handle(&self, _phone_id: &str, body: serde_json::Value, parts: mpsc::UnboundedSender<serde_json::Value>) {
        if body.get("t").and_then(|t| t.as_str()) == Some("ping") {
            let _ = parts.send(serde_json::json!({ "pong": laptop_name() }));
            return;
        }
        let Some(app) = &self.app else { let _ = parts.send(serde_json::json!({ "error": "not_yet" })); return };
        let Some(phone) = app.try_state::<PhoneChat>() else { let _ = parts.send(serde_json::json!({ "error": "not_yet" })); return };
        let answer = |desk: &crate::chat::ChatDesk, text: &str, emit: &mut dyn FnMut(crate::chat::ChatEvent)| {
            // the strength test has the engine: say so, like the window does
            if app.try_state::<crate::StrengthDesk>().is_some_and(|s| s.store.progress.lock().unwrap().is_some()) {
                return emit(crate::chat::ChatEvent::Error { code: "busy_test".into(), detail: String::new() });
            }
            let (host, models) = (app.state::<crate::EngineHost>(), app.state::<crate::ModelsDesk>());
            desk.send_with(&host, &models, text, false, None, None, emit);
        };
        let kind = body.get("t").and_then(|t| t.as_str()).unwrap_or_default().to_string();
        if kind == "voice" || kind == "voice_state" {
            let Some(t) = app.try_state::<Arc<crate::transcriber_desk::TranscriberDesk>>() else { let _ = parts.send(serde_json::json!({ "error": "no_helper" })); return };
            let inbox = t.docs.parent().map(|d| d.join("Phone voice notes")).unwrap_or_else(|| PathBuf::from("Phone voice notes"));
            if let Some(id) = phone.voice(&t, &inbox, &body, now_ms(), &mut |v| { let _ = parts.send(v); }) {
                // the Transcriber screen shows it at once, like a recording added on the laptop
                use tauri::Emitter;
                if let Some(it) = t.get(&id) { let _ = app.emit("transcriber", serde_json::json!({ "id": it.id, "view": it.view() })); }
            }
            return;
        }
        let changed = phone.request(&body, &answer, &mut |v| { let _ = parts.send(v); });
        if let Some(id) = changed {
            // the laptop's screen shows the phone's turn too (its chat list, and the chat if it is open)
            use tauri::Emitter;
            let _ = app.emit("chats_changed", serde_json::json!({ "id": id, "from": "phone" }));
        }
    }
    fn now_ms(&self) -> u64 { now_ms() }
}

fn laptop_name() -> String {
    std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_else(|_| "Laptop".into())
}

/// Write to a side file, then rename over the real one: a crash never leaves half a file.
fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = path.parent() { std::fs::create_dir_all(d)?; }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct EmojiView { pub e: String, pub name: String }

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct PairView {
    pub qr_svg: String,
    /// "482 913"
    pub code: String,
    /// seconds before the code changes
    pub code_left: u64,
    /// seconds before the QR stops working
    pub left: u64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct AskView { pub name: String, pub id: String, pub emojis: Vec<EmojiView> }

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct PhoneView {
    pub on: bool,
    pub starting: bool,
    pub ready: bool,
    pub error: Option<String>,
    pub pair: Option<PairView>,
    pub asking: Option<AskView>,
    pub devices: Vec<Device>,
}

impl PhoneDesk {
    pub fn new(dir: PathBuf) -> PhoneDesk {
        let devices = std::fs::read_to_string(dir.join("devices.json")).map(|s| Devices::from_json(&s)).unwrap_or_default();
        PhoneDesk {
            state: Arc::new(State { invite: Mutex::new(None), devices: Mutex::new(devices), laptop_name: laptop_name() }),
            dir,
            laptop: tokio::sync::Mutex::new(None),
            asking: Arc::new(Mutex::new(None)),
            starting: Mutex::new(false),
            error: Mutex::new(None),
            app: None,
        }
    }
    fn on_file(&self) -> PathBuf { self.dir.join("on.txt") }
    pub fn wants_on(&self) -> bool { std::fs::read_to_string(self.on_file()).map(|s| s.trim() == "on").unwrap_or(false) }

    /// The laptop's own secret key: made once, kept in the app's data folder (never in the repository).
    fn key(&self) -> Result<[u8; 32], String> {
        let p = self.dir.join("laptop.key");
        if let Ok(b) = std::fs::read(&p) {
            if let Ok(k) = <[u8; 32]>::try_from(b.as_slice()) { return Ok(k); }
        }
        let k = pairing::random32();
        write_atomic(&p, &k).map_err(|e| e.to_string())?;
        Ok(k)
    }

    pub async fn start(&self) -> Result<(), String> {
        let mut g = self.laptop.lock().await;
        if g.is_some() { return Ok(()); }
        *self.starting.lock().unwrap() = true;
        let r = async {
            let ep = link::laptop_endpoint(self.key()?).await?;
            let host = Arc::new(AppHost { dir: self.dir.clone(), asking: self.asking.clone(), app: self.app.clone() });
            Ok::<Laptop, String>(Laptop::start(ep, self.state.clone(), host))
        }.await;
        *self.starting.lock().unwrap() = false;
        match r {
            Ok(l) => { *g = Some(l); *self.error.lock().unwrap() = None; Ok(()) }
            Err(e) => { *self.error.lock().unwrap() = Some(e.clone()); Err(e) }
        }
    }

    pub async fn stop(&self) {
        if let Some(l) = self.laptop.lock().await.take() { l.stop().await; }
        *self.state.invite.lock().unwrap() = None;
        if let Some(mut a) = self.asking.lock().unwrap().take() { if let Some(t) = a.answer.take() { let _ = t.send(false); } }
    }

    pub async fn view(&self) -> PhoneView {
        let now = now_ms();
        let ready = self.laptop.lock().await.is_some();
        let pair = {
            let g = self.state.invite.lock().unwrap();
            g.as_ref().filter(|i| i.left_ms(now) > 0).map(|i| PairView {
                qr_svg: qr_svg(&i.qr_text()),
                code: i.code_shown(now),
                code_left: i.code_left_s(now),
                left: i.left_ms(now).div_ceil(1000),
            })
        };
        let asking = self.asking.lock().unwrap().as_ref().map(|a| AskView {
            name: a.name.clone(),
            id: a.id.clone(),
            emojis: a.emojis.iter().map(|&i| EmojiView { e: EMOJIS[i].0.into(), name: EMOJIS[i].1.into() }).collect(),
        });
        PhoneView {
            on: self.wants_on(),
            starting: *self.starting.lock().unwrap(),
            ready,
            error: self.error.lock().unwrap().clone(),
            pair,
            asking,
            devices: self.state.devices.lock().unwrap().list.clone(),
        }
    }
}

/// The QR code as an SVG picture (dark squares on white, a quiet edge around it).
pub fn qr_svg(text: &str) -> String {
    match qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::M) {
        Ok(c) => c.render::<qrcode::render::svg::Color>().min_dimensions(200, 200).quiet_zone(true).build(),
        Err(_) => String::new(),
    }
}

pub fn manage(app: &tauri::App, data: Option<&std::path::Path>) {
    let dir = data.map(|d| d.join("phone")).unwrap_or_else(|| PathBuf::from("phone"));
    let mut d = PhoneDesk::new(dir);
    d.app = Some(app.handle().clone());
    let desk = Arc::new(d);
    if desk.wants_on() {
        let d = desk.clone();
        tauri::async_runtime::spawn(async move { let _ = d.start().await; });
    }
    app.manage(desk);
}

fn desk(app: &tauri::AppHandle) -> Arc<PhoneDesk> { app.state::<Arc<PhoneDesk>>().inner().clone() }

#[tauri::command]
pub async fn phone_view(app: tauri::AppHandle) -> Result<PhoneView, String> { Ok(desk(&app).view().await) }

/// The one button (U3). On: remember it and start; Off: stop and forget any QR on screen.
#[tauri::command]
pub async fn phone_on(app: tauri::AppHandle, on: bool) -> Result<PhoneView, String> {
    let d = desk(&app);
    write_atomic(&d.on_file(), if on { b"on" } else { b"off" }).map_err(|e| e.to_string())?;
    if on { let _ = d.start().await; } else { d.stop().await; }
    Ok(d.view().await)
}

#[tauri::command]
pub async fn phone_pair(app: tauri::AppHandle) -> Result<PhoneView, String> {
    let d = desk(&app);
    {
        let g = d.laptop.lock().await;
        let l = g.as_ref().ok_or("off")?;
        l.new_invite(now_ms());
    }
    Ok(d.view().await)
}

#[tauri::command]
pub async fn phone_cancel(app: tauri::AppHandle) -> Result<PhoneView, String> {
    let d = desk(&app);
    *d.state.invite.lock().unwrap() = None;
    Ok(d.view().await)
}

/// Allow or Refuse. `id` must be the phone on screen, so a press never answers a newer question by mistake.
#[tauri::command]
pub async fn phone_answer(app: tauri::AppHandle, id: String, allow: bool) -> Result<PhoneView, String> {
    let d = desk(&app);
    {
        let mut g = d.asking.lock().unwrap();
        if g.as_ref().map(|a| a.id != id).unwrap_or(true) { return Err("gone".into()); }
        if let Some(mut a) = g.take() { if let Some(t) = a.answer.take() { let _ = t.send(allow); } }
    }
    // the pairing finishes on the link's side; give it a moment so the list shows the new phone
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    Ok(d.view().await)
}

#[tauri::command]
pub async fn phone_remove(app: tauri::AppHandle, id: String) -> Result<PhoneView, String> {
    let d = desk(&app);
    {
        let mut devs = d.state.devices.lock().unwrap();
        if !devs.remove(&id) { return Err("gone".into()); }
        write_atomic(&d.dir.join("devices.json"), devs.to_json().as_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(d.view().await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_is_an_svg_that_holds_the_text() {
        let s = qr_svg("SUPERAPP1-00-11");
        assert!(s.starts_with("<?xml") && s.contains("<svg") && s.contains("</svg>"));
        // the same text always gives the same picture
        assert_eq!(s, qr_svg("SUPERAPP1-00-11"));
        assert_ne!(s, qr_svg("SUPERAPP1-00-12"));
    }

    #[test]
    fn saved_list_and_switch_survive_a_restart() {
        let dir = std::env::temp_dir().join(format!("phone-desk-{}", pairing::hex(&pairing::random32()[..6])));
        let d = PhoneDesk::new(dir.clone());
        assert!(!d.wants_on());
        write_atomic(&d.on_file(), b"on").unwrap();
        let host = AppHost { dir: dir.clone(), asking: Arc::new(Mutex::new(None)), app: None };
        let mut devs = Devices::default();
        devs.allow(&[3; 32], "Ali's Honor", 5).unwrap();
        host.save_devices(&devs);
        // the key is made once and then kept
        let k = d.key().unwrap();
        let d2 = PhoneDesk::new(dir.clone());
        assert!(d2.wants_on());
        assert_eq!(d2.key().unwrap(), k);
        assert_eq!(d2.state.devices.lock().unwrap().list, devs.list);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_newer_phone_refuses_the_older_question() {
        let host = AppHost { dir: std::env::temp_dir(), asking: Arc::new(Mutex::new(None)), app: None };
        let (t1, mut r1) = oneshot::channel();
        host.ask_allow("first", "aa", [0, 1, 2, 3], t1);
        let (t2, _r2) = oneshot::channel();
        host.ask_allow("second", "bb", [4, 5, 6, 7], t2);
        assert_eq!(r1.try_recv(), Ok(false));
        assert_eq!(host.asking.lock().unwrap().as_ref().unwrap().name, "second");
    }
}
