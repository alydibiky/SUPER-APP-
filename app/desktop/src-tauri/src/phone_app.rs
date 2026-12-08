//! Settings → Phone link (Ali's U1, U3, U4, OK 2026-12-08): the laptop side.
//! - `phone_view`: what the section shows (on/off, the QR + code while pairing, a phone asking, paired phones);
//! - `phone_on`: the one button "Turn on phone link" (and Turn off);
//! - `phone_pair` / `phone_cancel`: a new QR + code, or stop showing it;
//! - `phone_answer`: Allow or Refuse for the phone that asks;
//! - `phone_remove`: forget a paired phone (the screen asks first).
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
}

struct AppHost {
    dir: PathBuf,
    asking: Arc<Mutex<Option<Asking>>>,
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
        // First version of the requests; chat, voice notes and the saved copies come with the phone app (U5–U7).
        match body.get("t").and_then(|t| t.as_str()) {
            Some("ping") => { let _ = parts.send(serde_json::json!({ "pong": laptop_name() })); }
            _ => { let _ = parts.send(serde_json::json!({ "error": "not_yet" })); }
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
            let host = Arc::new(AppHost { dir: self.dir.clone(), asking: self.asking.clone() });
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
    let desk = Arc::new(PhoneDesk::new(dir));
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
        let host = AppHost { dir: dir.clone(), asking: Arc::new(Mutex::new(None)) };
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
        let host = AppHost { dir: std::env::temp_dir(), asking: Arc::new(Mutex::new(None)) };
        let (t1, mut r1) = oneshot::channel();
        host.ask_allow("first", "aa", [0, 1, 2, 3], t1);
        let (t2, _r2) = oneshot::channel();
        host.ask_allow("second", "bb", [4, 5, 6, 7], t2);
        assert_eq!(r1.try_recv(), Ok(false));
        assert_eq!(host.asking.lock().unwrap().as_ref().unwrap().name, "second");
    }
}
