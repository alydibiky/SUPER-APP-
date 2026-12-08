//! The phone app's side over the REAL encrypted link (two endpoints on this machine, no internet): pair by QR,
//! ask while the laptop is off (waits), laptop back → answered once, voice note written, a library kept and
//! searched. The laptop here answers like `phone_app.rs` (same request names and replies).
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use superapp_phonelink::link::*;
use superapp_phonelink::offline::{words, SavedChat, Turn};
use superapp_phonelink::pairing::{self, Devices, Proof};
use superapp_phonelink::phone_side::{pump, Line, PhoneCore};
use superapp_phonelink::queue::Seen;
use tokio::sync::{mpsc, oneshot};
use iroh::{Endpoint, EndpointAddr, RelayMode, endpoint::presets};

#[derive(Default)]
struct Lap { chats: Mutex<Vec<SavedChat>>, seen: Mutex<Seen>, asked: Mutex<u32>, voices: Mutex<u32> }
impl Host for Lap {
    fn ask_allow(&self, _n: &str, _i: &str, _e: [usize; 4], a: oneshot::Sender<bool>) { let _ = a.send(true); }
    fn save_devices(&self, _d: &Devices) {}
    fn handle(&self, _p: &str, b: Value, parts: mpsc::UnboundedSender<Value>) {
        let id = b["id"].as_str().unwrap_or("").to_string();
        let out = match b["t"].as_str().unwrap_or("") {
            "sync" => {
                let t = "LTM 1100 load chart 12 m radius 18.6 t";
                let want = b["libs"].as_array().is_some_and(|a| a.iter().any(|x| x == "Crane manuals"));
                let libs = if want { json!([{"name": "Crane manuals", "passages": [{"book": "LTM 1100 manual", "page": "187", "text": t, "words": words(t)}]}]) } else { json!([]) };
                json!({ "saved": {"updated_ms": 0, "chats": *self.chats.lock().unwrap(), "libs": libs}, "libraries": ["Crane manuals"] })
            }
            "ask" if !self.seen.lock().unwrap().take(&id) => serde_json::from_str(self.seen.lock().unwrap().result(&id).unwrap()).unwrap(),
            "ask" => {
                *self.asked.lock().unwrap() += 1;
                let q = b["text"].as_str().unwrap().to_string();
                let a = "18.6 t at 12 m (p. 187)".to_string();
                self.chats.lock().unwrap().push(SavedChat { id: "c1".into(), title: q.clone(), updated_ms: 5, turns: vec![Turn { who: "you".into(), text: q }, Turn { who: "app".into(), text: a.clone() }] });
                let r = json!({"done": true, "chat": "c1", "answer": a});
                self.seen.lock().unwrap().finish(&id, &r.to_string());
                let _ = parts.send(json!({"ev": "Piece"}));
                r
            }
            "voice" => { *self.voices.lock().unwrap() += 1; assert!(b["data"].as_str().unwrap().len() > 100); json!({"voice": "r1", "state": "waiting"}) }
            "result" => json!({"result": {"voice": "r1", "state": "done", "lines": [{"start": 0.0, "end": 2.0, "text": "الحمل 48 طن", "sure": false, "doubt": [1]}]}}),
            _ => json!({"error": "not_yet"}),
        };
        let _ = parts.send(out);
    }
    fn now_ms(&self) -> u64 { 1_000 }
}

async fn local_ep() -> Endpoint {
    Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).alpns(vec![ALPN.to_vec()]).bind_addr("127.0.0.1:0").unwrap().bind().await.unwrap()
}
fn addr_of(ep: &Endpoint) -> EndpointAddr {
    EndpointAddr::new(ep.id()).with_ip_addr(ep.bound_sockets().into_iter().find(|s| s.is_ipv4()).unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn phone_app_over_the_real_link() {
    let dir = std::env::temp_dir().join(format!("psl_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let host = Arc::new(Lap::default());
    let state = Arc::new(State { invite: Mutex::new(None), devices: Mutex::new(Devices::default()), laptop_name: "PX13".into() });
    let phone = Phone { ep: local_ep().await };
    let core = Mutex::new(PhoneCore::open(&dir));

    // the laptop is off: the question and the voice note wait on the phone
    let q = core.lock().unwrap().ask("Load at 12 m?", None, 1).unwrap();
    let v = core.lock().unwrap().add_voice("Site call.m4a", &vec![7u8; 5000], 1).unwrap();
    let dead = EndpointAddr::new(local_ep().await.id());
    let line = tokio::time::timeout(std::time::Duration::from_secs(60), pump(&core, 1, 60_000, |b| { let p = &phone; let d = dead.clone(); async move { tokio::time::timeout(std::time::Duration::from_secs(3), p.request(d, b)).await.unwrap_or(Err("timeout".into())) } })).await.unwrap();
    assert_eq!(line, Line::NoLine);
    assert_eq!(core.lock().unwrap().waiting(), 2);

    // the laptop is on; the phone pairs by QR (Allow pressed) and sends what waited
    let lap = Laptop::start(local_ep().await, state.clone(), host.clone());
    let la = addr_of(lap.router.endpoint());
    let qr = pairing::read_qr(&lap.new_invite(1_000).qr_text()).unwrap();
    assert!(matches!(phone.pair(la.clone(), "Ali's Honor", Proof::Qr(qr.token), |_| {}).await.unwrap(), PairEnd::Paired { .. }));
    let send = |b: Value| { let p = &phone; let a = la.clone(); async move { p.request(a, b).await } };
    assert_eq!(pump(&core, 10 * 60_000, 60_000, send).await, Line::Connected);
    assert!(core.lock().unwrap().keep_lib("Crane manuals"));
    pump(&core, 20 * 60_000, 60_000, send).await;
    pump(&core, 21 * 60_000, 60_000, send).await;
    // U4: on the same network the phone says "Wi-Fi" (here both ends are on this machine, straight, no relay)
    let (_, way) = phone.request_on(la.clone(), serde_json::json!({ "t": "ping" })).await.unwrap();
    assert_eq!(way, "wifi");
    // …and the laptop notes the same for its status bar ("Phone: Wi-Fi")
    let mut lap_way = String::new();
    for _ in 0..40 {
        lap_way = state.devices.lock().unwrap().list[0].way.clone();
        if !lap_way.is_empty() { break; }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert_eq!(lap_way, "wifi");

    {
    let c = core.lock().unwrap();
    assert_eq!(c.waiting(), 0);
    assert_eq!(c.mine.asks.iter().find(|a| a.id == q).unwrap().answer.as_deref(), Some("18.6 t at 12 m (p. 187)"));
    assert_eq!(*host.asked.lock().unwrap(), 1);
    assert_eq!(*host.voices.lock().unwrap(), 1);
    let voice = c.mine.voices.iter().find(|x| x.id == v).unwrap();
    assert_eq!((voice.state.as_str(), voice.lines[0]["doubt"][0].as_u64()), ("done", Some(1)));
    assert_eq!(c.chat("c1").len(), 2, "the answered chat is in the saved copy");
    assert_eq!(c.search("load at 12 m", None)[0].page, "187", "the kept library is searched on the phone");
    }
    lap.stop().await;
    let _ = std::fs::remove_dir_all(&dir);
}
