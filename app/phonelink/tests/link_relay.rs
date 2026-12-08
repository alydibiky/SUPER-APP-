//! Away from home (A4): the phone reaches the laptop through the public relay, with no direct path.
//! Needs the internet, so it runs only when asked: cargo test --test link_relay -- --ignored
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use superapp_phonelink::link::*;
use superapp_phonelink::pairing::{Devices, Proof};
use tokio::sync::{mpsc, oneshot};
use iroh::{Endpoint, EndpointAddr, endpoint::presets};

struct H;
impl Host for H {
    fn ask_allow(&self, _: &str, _: &str, _: [usize; 4], a: oneshot::Sender<bool>) { let _ = a.send(true); }
    fn save_devices(&self, _: &Devices) {}
    fn handle(&self, _: &str, b: Value, p: mpsc::UnboundedSender<Value>) { let _ = p.send(b); }
    fn now_ms(&self) -> u64 { 0 }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore]
async fn through_the_relay() {
    let lap_ep = Endpoint::builder(presets::N0).alpns(vec![ALPN.to_vec()]).bind().await.unwrap();
    lap_ep.online().await;
    let relay = lap_ep.addr().relay_urls().next().cloned().expect("a home relay");
    eprintln!("laptop's relay: {relay}");
    let state = Arc::new(State { invite: Mutex::new(None), devices: Mutex::new(Devices::default()), laptop_name: "PX13".into() });
    let lap = Laptop::start(lap_ep, state, Arc::new(H));
    // the phone knows only the laptop's key and relay: no IP address at all
    let only_relay = EndpointAddr::new(iroh::PublicKey::from_bytes(&lap.id()).unwrap()).with_relay_url(relay);
    let phone = Phone { ep: Endpoint::builder(presets::N0).alpns(vec![ALPN.to_vec()]).bind().await.unwrap() };
    let inv = lap.new_invite(0);
    let t = std::time::Instant::now();
    let end = phone.pair(only_relay.clone(), "phone", Proof::Code(inv.code.clone()), |_| {}).await.unwrap();
    assert!(matches!(end, PairEnd::Paired { .. }), "{end:?}");
    eprintln!("paired through the relay in {} ms", t.elapsed().as_millis());
    let t = std::time::Instant::now();
    let back = phone.request(only_relay, json!({"q": "ping"})).await.unwrap();
    assert_eq!(back, vec![json!({"q": "ping"})]);
    eprintln!("request + answer in {} ms", t.elapsed().as_millis());
    lap.stop().await;
}
