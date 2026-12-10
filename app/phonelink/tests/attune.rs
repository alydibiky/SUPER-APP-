//! The Attune link (AT-U2, AT-U5, AT-U6): its own channel on the paired, encrypted link, and the phone's waiting
//! list. Checked on the real link between two endpoints on this machine (no internet), and with 10,000 generated days
//! of the laptop going off and on, lines dropping after the laptop got an item, and Attune sending the same item twice:
//! every item must be done once, in the order it was made, with its words unchanged.
//! ATTUNE_N (default 2,500), ATTUNE_SEED (held-out: another seed).
use iroh::{endpoint::presets, Endpoint, EndpointAddr, RelayMode};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use superapp_phonelink::attune::*;
use superapp_phonelink::link::{Host, Laptop, PairEnd, Phone, State, ALPN};
use superapp_phonelink::pairing::{Devices, Proof};
use tokio::sync::{mpsc, oneshot};

struct FakeHost { got: Mutex<Vec<String>> }
impl Host for FakeHost {
    fn ask_allow(&self, _n: &str, _id: &str, _e: [usize; 4], a: oneshot::Sender<bool>) { let _ = a.send(true); }
    fn save_devices(&self, _d: &Devices) {}
    fn handle(&self, _p: &str, _b: Value, parts: mpsc::UnboundedSender<Value>) { let _ = parts.send(json!({ "phone": true })); }
    fn now_ms(&self) -> u64 { 1_000 }
    fn handle_attune(&self, _p: &str, body: Value) -> Value {
        self.got.lock().unwrap().push(body["id"].as_str().unwrap_or("").into());
        json!({ "got": body["id"] })
    }
}

async fn ep() -> Endpoint {
    Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).alpns(vec![ALPN.to_vec(), ATTUNE_ALPN.to_vec()])
        .bind_addr("127.0.0.1:0").unwrap().bind().await.unwrap()
}
fn addr_of(ep: &Endpoint) -> EndpointAddr {
    EndpointAddr::new(ep.id()).with_ip_addr(ep.bound_sockets().into_iter().find(|s| s.is_ipv4()).unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn attune_only_through_a_paired_phone() {
    let host = Arc::new(FakeHost { got: Mutex::new(vec![]) });
    let state = Arc::new(State { invite: Mutex::new(None), devices: Mutex::new(Devices::default()), laptop_name: "PX13".into() });
    let lap = Laptop::start(ep().await, state.clone(), host.clone());
    let la = addr_of(lap.router.endpoint());
    let phone = Phone { ep: ep().await };
    // not paired: nothing
    assert_eq!(phone.attune(la.clone(), json!({ "id": "t1" })).await, Err("not_paired".into()));
    assert!(host.got.lock().unwrap().is_empty());
    // pairing only happens on the phone's own channel, never on Attune's
    let inv = lap.new_invite(1_000);
    let end = phone.pair(la.clone(), "Ali's Honor", Proof::Code(inv.code_at(1_000)), |_| {}).await.unwrap();
    assert!(matches!(end, PairEnd::Paired { .. }));
    assert_eq!(phone.attune(la.clone(), json!({ "id": "t1" })).await.unwrap(), vec![json!({ "got": "t1" })]);
    // a second, unpaired phone still gets nothing
    let other = Phone { ep: ep().await };
    assert_eq!(other.attune(la.clone(), json!({ "id": "t2" })).await, Err("not_paired".into()));
    // remove the device with one tap: Attune stops at once
    let id = superapp_phonelink::pairing::hex(phone.ep.id().as_bytes());
    assert!(state.devices.lock().unwrap().remove(&id));
    assert_eq!(phone.attune(la.clone(), json!({ "id": "t3" })).await, Err("not_paired".into()));
    assert_eq!(*host.got.lock().unwrap(), vec!["t1".to_string()]);
    lap.stop().await;
}

// ------------------------------------------------------------------------------------------ the format
fn msg(kind: Kind, id: &str, made: u64, body: Value, by: Option<ApprovedBy>) -> Msg { Msg { v: 1, kind, id: id.into(), made, body, approved_by: by } }

#[test]
fn format_v1() {
    let m = msg(Kind::Task, "t-1", 5, json!({ "title": "Call the crane yard" }), Some(ApprovedBy::Rule));
    assert_eq!(serde_json::to_value(&m).unwrap(), json!({ "v": 1, "kind": "task", "id": "t-1", "made": 5, "body": { "title": "Call the crane yard" }, "approved_by": "rule" }));
    assert_eq!(check(&m), Ok(()));
    assert_eq!(check(&Msg { v: 2, ..m.clone() }), Err("version"));
    assert_eq!(check(&Msg { id: "a b".into(), ..m.clone() }), Err("bad_id"));
    let r = msg(Kind::Receipt, "r-1", 5, json!({ "label": "Safety shoes ×4", "amount": "2370.00", "budget": "Site materials" }), Some(ApprovedBy::Rule));
    assert_eq!(check(&r), Err("money_needs_ali"), "a receipt never goes by a rule");
    assert_eq!(check(&Msg { approved_by: Some(ApprovedBy::Ali), ..r }), Ok(()));
    let a: Msg = serde_json::from_str(r#"{"v":1,"kind":"ask_model","id":"q1","made":9,"body":{"question":"كام فاضل في الميزانية؟"}}"#).unwrap();
    assert_eq!(check_from_attune(&a), Ok(()));
    assert!(serde_json::from_str::<Msg>(r#"{"v":1,"kind":"payment","id":"x","made":1,"body":{}}"#).is_err(), "an unknown kind is refused");
}

// ------------------------------------------------------------------------------------------ the waiting list (AT-U5)
struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
}
const WORDS: [&str; 10] = ["Call the crane yard", "اتصل بمكتب الونش", "كلم  م. سمير بكرة", "Pay‏ the diesel", "شراء جزمة سيفتي ×٤", "Check load chart 🏗️",
    "Review quote Q-2026-0147", "ميعاد المعاينة الساعة ١٠", "ask Hossam about the\nSokhna site", "Ehna 3ayzeen el report"];

/// One day: Attune makes items (some twice), the laptop is off for a while, the line drops (before or after the
/// laptop got the item). Returns the problems found.
fn day(seed: u64, mutant: u8) -> (Vec<String>, String) {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut w = Waiting::default();
    let mut seen = Seen::default();
    let mut done: Vec<(String, String)> = vec![];
    let mut made: Vec<(u64, String, String)> = vec![];
    let mut on = r.u(2) == 0;
    let mut clock = 1_000;
    let mut shape = String::new();
    let mut fails = vec![];
    for step in 0..(5 + r.u(25)) {
        clock += r.u(3) * 1000; // sometimes two items in the same ms
        match r.u(6) {
            0 | 1 => {
                let id = format!("i{}", r.u(40));
                let text = WORDS[r.u(WORDS.len() as u64) as usize].to_string();
                let kind = if r.u(2) == 0 { Kind::Task } else { Kind::AskModel };
                let body = if kind == Kind::Task { json!({ "title": text }) } else { json!({ "question": text }) };
                let by = if kind == Kind::Task { Some(ApprovedBy::Ali) } else { None };
                if w.add(msg(kind, &id, clock, body, by)) { made.push((clock, id, text)); shape.push('a'); } else { shape.push('d'); }
            }
            2 => { on = !on; shape.push(if on { 'N' } else { 'F' }); }
            _ => {
                // the phone tries to send what waits (as the link does when the laptop answers)
                let Some(m) = w.next().cloned() else { shape.push('-'); continue };
                if !on { w.failed(&m.id); shape.push('x'); continue; }
                let drop = r.u(5);
                // the laptop gets it (unless the line drops before) …
                if drop != 0 {
                    let first = if mutant == 1 { true } else { seen.take(&m.id) };
                    if first {
                        let t = m.body.get("title").or(m.body.get("question")).and_then(|v| v.as_str()).unwrap_or("").to_string();
                        done.push((m.id.clone(), t));
                    }
                }
                // … and its answer reaches the phone, unless the line drops after
                if drop >= 2 { if mutant != 2 { w.sent(&m.id); } shape.push('s'); } else { w.failed(&m.id); shape.push('r'); }
            }
        }
        let _ = step;
    }
    // the laptop is back for good: everything left goes
    let mut guard = 0;
    while let Some(m) = w.next().cloned() {
        guard += 1;
        if guard > 200 { fails.push("never ends".into()); break; }
        if seen.take(&m.id) || mutant == 1 {
            let t = m.body.get("title").or(m.body.get("question")).and_then(|v| v.as_str()).unwrap_or("").to_string();
            done.push((m.id.clone(), t));
        }
        if mutant != 2 { w.sent(&m.id); } else if guard > 50 { break; }
    }
    // each once, oldest first, words unchanged
    let ids: Vec<&String> = done.iter().map(|d| &d.0).collect();
    let uniq: HashSet<&&String> = ids.iter().collect();
    if uniq.len() != ids.len() { fails.push(format!("done twice: {ids:?}")); }
    let mut want = made.clone();
    want.sort_by_key(|a| a.0); // stable: the same ms keeps the order they were made
    let order: Vec<&String> = want.iter().map(|m| &m.1).collect();
    if ids != order { fails.push(format!("order {ids:?} != {order:?}")); }
    for (id, t) in &done { if let Some(m) = made.iter().find(|m| &m.1 == id) { if &m.2 != t { fails.push(format!("{id} words changed")); } } }
    if w.left() != 0 && mutant == 0 { fails.push("left waiting".into()); }
    (fails, shape)
}

fn run(seed: u64, n: u64, mutant: u8) -> (usize, f64) {
    let mut fails = 0;
    let mut shapes = HashSet::new();
    for i in 0..n {
        let (f, s) = day(seed * 1_000_003 + i, mutant);
        if !f.is_empty() && fails < 5 && mutant == 0 { eprintln!("day {i}: {f:?}"); }
        fails += f.len();
        shapes.insert(s);
    }
    (fails, shapes.len() as f64 / n as f64)
}

#[test]
fn waiting_list_generated() {
    let n: u64 = std::env::var("ATTUNE_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2_500);
    let seed: u64 = std::env::var("ATTUNE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(20_261_210);
    let (fails, shapes) = run(seed, n, 0);
    println!("attune waiting list: {n} days, failures {fails}, shapes {:.0} %", shapes * 100.0);
    assert_eq!(fails, 0);
    assert!(shapes >= 0.60, "shapes {shapes}");
}

#[test]
fn broken_versions_are_caught() {
    // 1: the laptop forgets the ids it has done; 2: the phone never marks an item sent
    for m in [1u8, 2] {
        let (fails, _) = run(777, 1_500, m);
        println!("mutant {m}: {fails} failures");
        assert!(fails > 0, "mutant {m} not caught");
    }
}
