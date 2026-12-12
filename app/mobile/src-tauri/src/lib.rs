//! The phone app (Ali's U5, U6, U7, OK 2026-12-08). The screens are the laptop app's own (`MobileApp.tsx`, built
//! with `--mode phone`); this file joins them to the phone's side of the link:
//! - `superapp_phonelink::phone_side::PhoneCore` keeps the chats, the voice notes, the kept libraries and the
//!   waiting list in the app's own folder on the phone (tested against a pretend laptop, 10,000 days + held-out);
//! - a quiet loop sends what waits every few seconds through the encrypted link (iroh: same Wi-Fi direct, the
//!   built-in tunnel away), and says on the status line whether the laptop answered.
//! Pairing: scan the laptop's QR code (U1); the laptop still asks Allow with 4 emojis.

use base64::Engine;
use iroh::{EndpointAddr, EndpointId};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use superapp_phonelink::link::{laptop_endpoint, PairEnd, Phone};
use superapp_phonelink::pairing::{self, Proof};
use superapp_phonelink::phone_side::{pump, Line, PhoneCore};
use tauri::Manager;

/// "Share › Super App" (Task 26): the inbox the Android share activity fills.
pub mod share_in;

/// The laptop this phone is paired with (kept in `laptop.json`).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Paired { pub id: String, pub name: String }

pub struct App {
    dir: PathBuf,
    core: Arc<Mutex<PhoneCore>>,
    paired: Mutex<Option<Paired>>,
    phone: tokio::sync::OnceCell<Phone>,
    /// "connected" | "none" (the laptop didn't answer the last round)
    line: Mutex<&'static str>,
}

fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }

impl App {
    pub fn new(dir: PathBuf) -> App {
        let paired = std::fs::read_to_string(dir.join("laptop.json")).ok().and_then(|t| serde_json::from_str(&t).ok());
        App { core: Arc::new(Mutex::new(PhoneCore::open(&dir))), dir, paired: Mutex::new(paired), phone: tokio::sync::OnceCell::new(), line: Mutex::new("none") }
    }

    /// The phone's own key: made once, kept only on the phone (never sent, never in the repository).
    async fn phone(&self) -> Result<&Phone, String> {
        self.phone.get_or_try_init(|| async {
            let f = self.dir.join("phone.key");
            let key: [u8; 32] = match std::fs::read(&f).ok().and_then(|b| b.try_into().ok()) {
                Some(k) => k,
                None => { let k = pairing::random32(); std::fs::write(&f, k).map_err(|e| e.to_string())?; k }
            };
            Ok(Phone { ep: laptop_endpoint(key).await? })
        }).await
    }

    fn laptop_addr(&self) -> Option<EndpointAddr> {
        let p = self.paired.lock().unwrap().clone()?;
        let id = EndpointId::from_bytes(&pairing::unhex32(&p.id)?).ok()?;
        Some(EndpointAddr::new(id))
    }

    /// One round: send what waits, ask how far voice notes are, fetch library pieces; sync every minute.
    pub async fn round(&self) {
        let Some(addr) = self.laptop_addr() else { return };
        let Ok(phone) = self.phone().await else { *self.line.lock().unwrap() = "none"; return };
        // D5: the core decides what may go on this line from the way the last round went (Wi-Fi or tunnel)
        { let last = *self.line.lock().unwrap(); if matches!(last, "wifi" | "tunnel") { self.core.lock().unwrap().set_way(last); } }
        let way = std::sync::Mutex::new("connected");
        let line = pump(&self.core, now_ms(), 60_000, |b| {
            let a = addr.clone();
            let way = &way;
            async move { phone.request_on(a, b).await.map(|(out, w)| { *way.lock().unwrap() = w; out }) }
        }).await;
        // U4: "Connected · Wi-Fi" at home, "Connected · tunnel" away; a quiet round keeps what was shown
        let w = *way.lock().unwrap();
        match line { Line::Connected => *self.line.lock().unwrap() = w, Line::NoLine => *self.line.lock().unwrap() = "none", Line::Quiet => {} }
        if matches!(w, "wifi" | "tunnel") { self.core.lock().unwrap().set_way(w); }
    }

    pub fn state(&self) -> Value {
        let mut c = self.core.lock().unwrap();
        let paired = self.paired.lock().unwrap().clone();
        let line = if paired.is_none() { "unpaired" } else { *self.line.lock().unwrap() };
        json!({ "line": line, "laptop": paired.map(|p| p.name).unwrap_or_default(), "waiting": c.waiting(), "tell": c.tell(), "saved_ms": c.saved.updated_ms })
    }

    pub fn libs(&self) -> Value {
        let c = self.core.lock().unwrap();
        let mb = |name: &str| c.saved.libs.iter().find(|l| l.name == name)
            .map(|l| (serde_json::to_vec(l).map(|v| v.len()).unwrap_or(0) as f64 / 100_000.0).round() / 10.0).unwrap_or(0.0);
        let mut out: Vec<Value> = c.mine.libs_there.iter().map(|(id, name)| {
            let k = c.mine.keep.iter().find(|k| &k.id == id);
            let have = c.saved.libs.iter().find(|l| &l.name == name).map(|l| l.passages.len()).unwrap_or(0);
            json!({ "id": id, "name": name, "kept": k.is_some(), "have": have, "total": k.map(|k| k.total).unwrap_or(0), "mb": mb(name) })
        }).collect();
        // kept here but no longer on the laptop: still on the phone until Ali unticks it
        for k in c.mine.keep.iter().filter(|k| !c.mine.libs_there.iter().any(|(i, _)| i == &k.id)) {
            out.push(json!({ "id": k.id, "name": k.name, "kept": true, "have": k.total, "total": k.total, "mb": mb(&k.name) }));
        }
        json!(out)
    }

    /// Pair by the QR's text (U1). A 6-digit code alone can't say which laptop to reach (finding the laptop by
    /// itself was U2, not picked), so the code works for a laptop this phone has paired with before.
    pub async fn pair(&self, proof: &str, phone_name: &str) -> Value {
        let (laptop_id, proof) = if let Some(q) = pairing::read_qr(proof) {
            (q.laptop_id, Proof::Qr(q.token))
        } else if let Some(code) = pairing::clean_code(proof) {
            match self.paired.lock().unwrap().as_ref().and_then(|p| pairing::unhex32(&p.id)) {
                Some(id) => (id, Proof::Code(code)),
                None => return json!({ "ok": false, "emojis": "", "why": "scan_first" }),
            }
        } else {
            return json!({ "ok": false, "emojis": "", "why": "not_a_code" });
        };
        let Ok(id) = EndpointId::from_bytes(&laptop_id) else { return json!({ "ok": false, "emojis": "", "why": "not_a_code" }) };
        let phone = match self.phone().await { Ok(p) => p, Err(e) => return json!({ "ok": false, "emojis": "", "why": e }) };
        match phone.pair(EndpointAddr::new(id), phone_name, proof, |_| {}).await {
            Ok(PairEnd::Paired { emojis, laptop }) => {
                let p = Paired { id: pairing::hex(&laptop_id), name: laptop };
                let _ = std::fs::write(self.dir.join("laptop.json"), serde_json::to_string(&p).unwrap_or_default());
                *self.paired.lock().unwrap() = Some(p);
                json!({ "ok": true, "emojis": pairing::emoji_line(&emojis), "why": "" })
            }
            Ok(PairEnd::Refused { why, .. }) => json!({ "ok": false, "emojis": "", "why": why }),
            Err(e) => json!({ "ok": false, "emojis": "", "why": e }),
        }
    }
}

type St<'a> = tauri::State<'a, Arc<App>>;

#[tauri::command] fn mobile_state(s: St) -> Value { s.state() }
#[tauri::command] fn mobile_chats(s: St) -> Value { json!(s.core.lock().unwrap().chats()) }
#[tauri::command] fn mobile_chat(s: St, id: String) -> Value { json!(s.core.lock().unwrap().chat(&id)) }
#[tauri::command] fn mobile_ask(s: St, text: String, chat: Option<String>) -> Option<String> {
    let id = s.core.lock().unwrap().ask(&text, chat.as_deref(), now_ms())?;
    Some(chat.unwrap_or(id))
}
#[tauri::command] fn mobile_voices(s: St) -> Value {
    let c = s.core.lock().unwrap();
    let mut v: Vec<Value> = c.mine.voices.iter().map(|v| json!({ "id": v.id, "name": v.name, "bytes": v.bytes, "made_ms": v.made_ms, "state": v.state, "error": v.error, "lines": v.lines })).collect();
    v.reverse(); // newest first
    json!(v)
}
#[tauri::command] fn mobile_voice(s: St, name: String, data: String) -> Result<String, String> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(data.as_bytes()).map_err(|_| "bad".to_string())?;
    s.core.lock().unwrap().add_voice(&name, &bytes, now_ms()).map_err(str::to_string)
}
#[tauri::command] fn mobile_libs(s: St) -> Value { s.libs() }
/// The waiting list (U7), newest first: questions and voice notes, waiting → sent → done.
#[tauri::command] fn mobile_queue(s: St) -> Value {
    let c = s.core.lock().unwrap();
    json!(c.queue.items.iter().rev().take(50).map(|i| json!({ "id": i.id, "kind": i.kind, "label": i.label, "state": i.state, "made_ms": i.made_ms })).collect::<Vec<_>>())
}
#[tauri::command] fn mobile_keep(s: St, id: String, keep: bool) -> Value {
    { let mut c = s.core.lock().unwrap(); if keep { c.keep_lib(&id); } else { c.drop_lib(&id); } }
    s.libs()
}
#[tauri::command] fn mobile_search(s: St, q: String, lib: Option<String>) -> Value {
    let c = s.core.lock().unwrap();
    let name = lib.and_then(|id| c.mine.keep.iter().find(|k| k.id == id).map(|k| k.name.clone()));
    json!(c.search(&q, name.as_deref()).into_iter().map(|h| json!({ "lib": h.lib, "book": h.book, "page": h.page, "text": h.text })).collect::<Vec<_>>())
}
/// PF1: a batch of photos, the site typed once and the choice (ask, report, library, save).
#[tauri::command] fn mobile_photos(s: St, names: Vec<String>, datas: Vec<String>, site: String, choice: String) -> Result<Vec<String>, String> {
    if names.len() != datas.len() { return Err("bad".into()); }
    let mut photos = vec![];
    for (n, d) in names.into_iter().zip(datas) {
        photos.push((n, base64::engine::general_purpose::STANDARD.decode(d.as_bytes()).map_err(|_| "bad".to_string())?));
    }
    s.core.lock().unwrap().add_photos(&photos, &site, &choice, now_ms()).map_err(str::to_string)
}
/// S5: the choice offered first for this site (the last one used there).
#[tauri::command] fn mobile_last_choice(s: St, site: String) -> Option<String> { s.core.lock().unwrap().last_choice(&site) }
/// PF6: "+ Pick a file" (and, later, Share › Super App).
#[tauri::command] fn mobile_file(s: St, name: String, data: String) -> Result<String, String> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(data.as_bytes()).map_err(|_| "bad".to_string())?;
    s.core.lock().unwrap().add_file(&name, &bytes, now_ms()).map_err(str::to_string)
}
/// PF8: photos and files on their way, newest first, each with what it waits for.
#[tauri::command] fn mobile_outs(s: St) -> Value { outs(&s.core.lock().unwrap()) }
/// PF8: "Send all now on 4G".
#[tauri::command] fn mobile_send_all(s: St) -> Value { let mut c = s.core.lock().unwrap(); c.send_all_now(now_ms()); outs(&c) }
/// PF7 (B4): the files the laptop made in this chat, kept on the phone.
#[tauri::command] fn mobile_backs(s: St, chat: String) -> Value {
    json!(s.core.lock().unwrap().backs(&chat).into_iter().map(|b| json!({ "ask": b.ask, "name": b.name, "bytes": b.bytes })).collect::<Vec<_>>())
}
/// One kept file's bytes (base64), to open it on the phone.
#[tauri::command] fn mobile_back(s: St, chat: String, ask: String, name: String) -> Result<String, String> {
    let b = s.core.lock().unwrap().backs(&chat).into_iter().find(|b| b.ask == ask && b.name == name).ok_or("not_found")?;
    std::fs::read(&b.file).map(|d| base64::engine::general_purpose::STANDARD.encode(d)).map_err(|_| "not_found".into())
}

/// Task 26: the share inbox folder (the share activity's own, on Android; the app folder's `shared_in` elsewhere).
fn inbox(app: &tauri::AppHandle, s: &App) -> PathBuf {
    app.try_state::<tauri_plugin_share_in::Inbox>().and_then(|i| i.0.clone()).unwrap_or_else(|| s.dir.join("shared_in"))
}
/// What was shared into the app and waits for Ali's "Add" (photos: the site + choice sheet; PDFs/files: one tap).
#[tauri::command] fn mobile_shared(app: tauri::AppHandle, s: St) -> Value {
    let dir = inbox(&app, &s);
    share_in::sweep(&dir, std::time::SystemTime::now());
    let (items, skipped) = share_in::list(&dir);
    share_in::to_json(&items, skipped)
}
/// Add the shared items to the waiting list, through the same core calls as `mobile_photos` / `mobile_file`.
#[tauri::command] fn mobile_shared_take(app: tauri::AppHandle, s: St, ids: Vec<String>, site: String, choice: String, dest: Option<String>) -> Result<Vec<String>, String> {
    let dir = inbox(&app, &s);
    let mut c = s.core.lock().unwrap();
    share_in::take_to(&dir, &mut c, &ids, &site, &choice, dest.as_deref().unwrap_or(""), now_ms()).map_err(str::to_string)
}
/// "Don't add": the app's copies are removed (Ali's originals in the other app are not touched).
#[tauri::command] fn mobile_shared_drop(app: tauri::AppHandle, s: St, ids: Vec<String>) { share_in::remove(&inbox(&app, &s), &ids) }

fn outs(c: &superapp_phonelink::phone_side::PhoneCore) -> Value {
    let wifi = c.mine.way == "wifi" || c.mine.all_now;
    json!({ "way": c.mine.way, "all_now": c.mine.all_now, "wifi_waiting": c.wifi_waiting(), "outs": c.mine.outs.iter().rev().take(80).map(|o| {
        let waiting = c.queue.items.iter().any(|i| i.id == o.id && i.state == superapp_phonelink::queue::State::Waiting);
        let waits_wifi = !wifi && o.state != "done" && o.state != "failed"
            && superapp_phonelink::phone_side::go_rule(o, waiting, false).is_none() && (waiting || o.small_sent);
        json!({ "id": o.id, "kind": o.kind, "name": o.name, "bytes": o.bytes, "small_bytes": o.small_bytes, "small_sent": o.small_sent,
            "state": o.state, "error": o.error, "note": o.note, "site": o.site, "batch": o.batch, "choice": o.choice,
            "n": o.n, "i": o.i, "made_ms": o.made_ms, "waits_wifi": waits_wifi })
    }).collect::<Vec<_>>() })
}

/// PQ2: the Attune money cards waiting for Ali (from the laptop, every round), Send / Not now, and how many are new
/// since the last notification (0 = none to tell). The phone's unlock is asked by the screen before Send.
#[tauri::command] fn mobile_attune(s: St) -> Value { json!(s.core.lock().unwrap().attune_asks()) }
#[tauri::command] fn mobile_attune_answer(s: St, id: String, yes: bool) -> Result<(), String> { s.core.lock().unwrap().attune_answer(&id, yes).map_err(str::to_string) }
#[tauri::command] fn mobile_attune_tell(s: St) -> usize { s.core.lock().unwrap().attune_tell() }
// PA3: steps waiting for Ali's Yes / No (the laptop runs each once)
#[tauri::command] fn mobile_actions(s: St) -> Vec<Value> { s.core.lock().unwrap().actions() }
#[tauri::command] fn mobile_action_answer(s: St, id: String, yes: bool) -> Result<(), String> { s.core.lock().unwrap().action_answer(&id, yes).map_err(str::to_string) }
// DU-U1: the assistant's messages on the phone and Ali's buttons
#[tauri::command] fn mobile_duet(s: St) -> Vec<Value> { s.core.lock().unwrap().duet() }
#[tauri::command] fn mobile_duet_answer(s: St, id: String, act: String) -> Result<(), String> { s.core.lock().unwrap().duet_answer(&id, &act).map_err(str::to_string) }
// LP1: the morning card + Practice on the phone (FSRS runs on the laptop when the answer arrives)
#[tauri::command] fn mobile_learn(s: St) -> Value { s.core.lock().unwrap().learn() }
#[tauri::command] fn mobile_learn_answer(s: St, id: i64, rating: String) -> Result<(), String> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    s.core.lock().unwrap().learn_answer(id, &rating, now).map_err(str::to_string)
}

#[tauri::command] async fn mobile_pair(s: St<'_>, proof: String) -> Result<Value, String> { Ok(s.pair(&proof, "Phone").await) }

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let b = tauri::Builder::default().plugin(tauri_plugin_share_in::init());
    #[cfg(mobile)]
    let b = b.plugin(tauri_plugin_barcode_scanner::init()).plugin(tauri_plugin_notification::init()).plugin(tauri_plugin_biometric::init());
    b.setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let a = Arc::new(App::new(dir));
            app.manage(a.clone());
            tauri::async_runtime::spawn(async move {
                loop {
                    a.round().await;
                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![mobile_state, mobile_chats, mobile_chat, mobile_ask, mobile_voices, mobile_voice, mobile_libs, mobile_queue, mobile_keep, mobile_search, mobile_pair,
            mobile_photos, mobile_last_choice, mobile_file, mobile_outs, mobile_send_all, mobile_backs, mobile_back,
            mobile_shared, mobile_shared_take, mobile_shared_drop, mobile_attune, mobile_attune_answer, mobile_attune_tell, mobile_learn, mobile_learn_answer, mobile_actions, mobile_action_answer, mobile_duet, mobile_duet_answer])
        .run(tauri::generate_context!())
        .expect("the phone app could not start");
}
