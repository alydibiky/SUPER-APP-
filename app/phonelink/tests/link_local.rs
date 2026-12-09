//! The real link between two endpoints on this machine (no internet): pairing with Allow, requests,
//! a stranger refused, Deny, a wrong code, a removed phone.
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use superapp_phonelink::link::*;
use superapp_phonelink::pairing::{self, Devices, Proof};
use tokio::sync::{mpsc, oneshot};
use iroh::{Endpoint, EndpointAddr, RelayMode, endpoint::presets};

struct FakeHost { allow: Mutex<bool>, asked: Mutex<Vec<(String, [usize; 4])>>, saved: Mutex<usize> }
impl Host for FakeHost {
    fn ask_allow(&self, name: &str, _id: &str, e: [usize; 4], a: oneshot::Sender<bool>) {
        self.asked.lock().unwrap().push((name.into(), e));
        let _ = a.send(*self.allow.lock().unwrap());
    }
    fn save_devices(&self, _d: &Devices) { *self.saved.lock().unwrap() += 1; }
    fn handle(&self, _phone: &str, body: Value, parts: mpsc::UnboundedSender<Value>) {
        // a chat answer in 3 pieces
        let q = body["q"].as_str().unwrap_or("").to_string();
        for w in ["You", " asked:", &format!(" {q}")] { let _ = parts.send(json!({ "piece": w })); }
    }
    fn now_ms(&self) -> u64 { 1_000 }
}

async fn local_ep() -> Endpoint {
    Endpoint::builder(presets::Minimal)
        .relay_mode(RelayMode::Disabled)
        .alpns(vec![ALPN.to_vec()])
        .bind_addr("127.0.0.1:0").unwrap()
        .bind().await.unwrap()
}

fn addr_of(ep: &Endpoint) -> EndpointAddr {
    let sock = ep.bound_sockets().into_iter().find(|s| s.is_ipv4()).unwrap();
    EndpointAddr::new(ep.id()).with_ip_addr(sock)
}

#[tokio::test(flavor = "multi_thread")]
async fn pair_then_ask() {
    let host = Arc::new(FakeHost { allow: Mutex::new(true), asked: Mutex::new(vec![]), saved: Mutex::new(0) });
    let state = Arc::new(State::new("PX13", Devices::default()));
    let lap = Laptop::start(local_ep().await, state.clone(), host.clone());
    let la = addr_of(lap.router.endpoint());
    let phone = Phone { ep: local_ep().await };
    let stranger = Phone { ep: local_ep().await };

    // before pairing: no answers
    assert_eq!(phone.request(la.clone(), json!({"q": "hi"})).await, Err("not_paired".into()));

    // no invite yet: refused
    let end = phone.pair(la.clone(), "Ali's Honor", Proof::Code("000000".into()), |_| {}).await.unwrap();
    assert_eq!(end, PairEnd::Refused { why: "closed".into(), left: None });

    // wrong code, then the right code typed in Arabic digits
    let inv = lap.new_invite(1_000);
    let wrong = format!("{:06}", (inv.code_at(1_000).parse::<u32>().unwrap() + 1) % 1_000_000);
    let end = phone.pair(la.clone(), "Ali's Honor", Proof::Code(wrong), |_| {}).await.unwrap();
    assert_eq!(end, PairEnd::Refused { why: "wrong".into(), left: Some(4) });
    let arabic: String = inv.code_at(1_000).chars().map(|c| char::from_u32(0x660 + c.to_digit(10).unwrap()).unwrap()).collect();
    let mut seen = None;
    let end = phone.pair(la.clone(), "Ali's Honor", Proof::Code(arabic), |e| seen = Some(e)).await.unwrap();
    let PairEnd::Paired { emojis, laptop } = end else { panic!("{end:?}") };
    assert_eq!(laptop, "PX13");
    assert_eq!(Some(emojis), seen);
    assert_eq!(host.asked.lock().unwrap().last().unwrap(), &("Ali's Honor".to_string(), emojis));
    assert_eq!(*host.saved.lock().unwrap(), 1);
    // the invite is used up
    assert!(state.invite.lock().unwrap().is_none());

    // paired: the answer comes in pieces, in order
    let parts = phone.request(la.clone(), json!({"q": "wind at 7?"})).await.unwrap();
    assert_eq!(parts, vec![json!({"piece":"You"}), json!({"piece":" asked:"}), json!({"piece":" wind at 7?"})]);

    // a stranger is still refused
    assert_eq!(stranger.request(la.clone(), json!({"q": "hi"})).await, Err("not_paired".into()));

    // QR pairing, but Ali presses Deny
    *host.allow.lock().unwrap() = false;
    let inv = lap.new_invite(1_000);
    let qr = pairing::read_qr(&inv.qr_text()).unwrap();
    assert_eq!(qr.laptop_id, lap.id());
    let end = stranger.pair(la.clone(), "Unknown", Proof::Qr(qr.token), |_| {}).await.unwrap();
    assert_eq!(end, PairEnd::Refused { why: "not_allowed".into(), left: None });
    assert_eq!(stranger.request(la.clone(), json!({})).await, Err("not_paired".into()));

    // U4: after a request the status bar knows the way: on one computer the path is a home address
    let id = pairing::hex(phone.ep.id().as_bytes());
    let mut bar = None;
    for _ in 0..50 { bar = state.bar(true, 1_000); if bar.is_some() { break } tokio::time::sleep(std::time::Duration::from_millis(20)).await; }
    let (name, route) = bar.expect("the status bar shows the phone after a request");
    assert_eq!(route, superapp_phonelink::route::Route::Home, "a direct path to this computer is home");
    assert!(!name.is_empty());
    assert_eq!(state.bar(false, 1_000), None, "link off: nothing shown");
    assert_eq!(state.bar(true, 1_000 + superapp_phonelink::route::FRESH_MS + 1), None, "2 minutes quiet: nothing shown");

    // Remove the phone: it is refused again
    assert!(state.devices.lock().unwrap().remove(&id));
    assert_eq!(phone.request(la.clone(), json!({"q": "hi"})).await, Err("not_paired".into()));
    lap.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn five_wrong_codes_close_the_invite() {
    let host = Arc::new(FakeHost { allow: Mutex::new(true), asked: Mutex::new(vec![]), saved: Mutex::new(0) });
    let state = Arc::new(State::new("PX13", Devices::default()));
    let lap = Laptop::start(local_ep().await, state, host.clone());
    let la = addr_of(lap.router.endpoint());
    let phone = Phone { ep: local_ep().await };
    let inv = lap.new_invite(1_000);
    let wrong = format!("{:06}", (inv.code_at(1_000).parse::<u32>().unwrap() + 7) % 1_000_000);
    for left in (0..5).rev() {
        let end = phone.pair(la.clone(), "x", Proof::Code(wrong.clone()), |_| {}).await.unwrap();
        assert_eq!(end, PairEnd::Refused { why: "wrong".into(), left: Some(left) });
    }
    // now even the right code is refused
    let end = phone.pair(la.clone(), "x", Proof::Code(inv.code_at(1_000)), |_| {}).await.unwrap();
    assert_eq!(end, PairEnd::Refused { why: "closed".into(), left: None });
    assert!(host.asked.lock().unwrap().is_empty());
    lap.stop().await;
}
