//! The encrypted link between the phone and the laptop (Ali's U1, U3, U4).
//!
//! iroh dials a device by its public key. Both ends prove their key in the TLS handshake, so the
//! line is encrypted end to end and nobody can pretend to be the laptop or a paired phone. At home it
//! goes straight over the Wi-Fi; away it goes through a relay, which only passes sealed packets along.
//!
//! Every message is one frame: 4 bytes of length, then JSON. One request per stream; the laptop may
//! answer with several frames (a chat answer arrives in pieces) and then closes the stream.

use crate::pairing::{self, Devices, Hello, Invite, Proof, Refuse};
use iroh::endpoint::{Connection, RecvStream, SendStream};
use iroh::protocol::{AcceptError, ProtocolHandler, Router};
use iroh::{Endpoint, EndpointAddr, SecretKey};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};

/// The name both ends must agree on, or the connection stops at the handshake.
pub const ALPN: &[u8] = b"superapp/phone/1";
/// The largest frame: 32 MB (a photo or a voice note fits; anything bigger is refused).
pub const MAX_FRAME: usize = 32 * 1024 * 1024;
/// How long the laptop waits for Ali to press Allow.
pub const ALLOW_WAIT: Duration = Duration::from_secs(120);

/// Messages, as JSON frames.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Msg {
    // pairing (phone → laptop, then laptop → phone)
    Pair { name: String, qr: Option<String>, code: Option<String>, seal: String },
    Nonce { nonce: String },
    Reveal { nonce: String },
    Paired { emojis: [usize; 4], laptop: String },
    Refused { why: String, left: Option<u32> },
    // after pairing
    Req { body: Value },
    Part { body: Value },
    Done,
    NotPaired,
}

pub async fn write_msg(s: &mut SendStream, m: &Msg) -> Result<(), String> {
    let b = serde_json::to_vec(m).map_err(|e| e.to_string())?;
    if b.len() > MAX_FRAME { return Err("too_big".into()); }
    s.write_all(&(b.len() as u32).to_be_bytes()).await.map_err(|e| e.to_string())?;
    s.write_all(&b).await.map_err(|e| e.to_string())
}

pub async fn read_msg(r: &mut RecvStream) -> Result<Msg, String> {
    let mut n = [0u8; 4];
    r.read_exact(&mut n).await.map_err(|e| e.to_string())?;
    let n = u32::from_be_bytes(n) as usize;
    if n > MAX_FRAME { return Err("too_big".into()); }
    let mut b = vec![0u8; n];
    r.read_exact(&mut b).await.map_err(|e| e.to_string())?;
    serde_json::from_slice(&b).map_err(|e| e.to_string())
}

/// What the laptop app does with the link: asks Ali, saves the list, answers requests.
pub trait Host: Send + Sync + 'static {
    /// Show "Allow <name>?" with the 4 emojis; send Ali's answer on `answer`.
    fn ask_allow(&self, phone_name: &str, phone_id: &str, emojis: [usize; 4], answer: oneshot::Sender<bool>);
    /// Save the paired phones (after Allow or Remove).
    fn save_devices(&self, devices: &Devices);
    /// Answer one request from a paired phone; send any number of parts, then return.
    fn handle(&self, phone_id: &str, body: Value, parts: mpsc::UnboundedSender<Value>);
    /// Milliseconds since 1970 (tests pass a fixed clock).
    fn now_ms(&self) -> u64;
    /// The Attune channel (AT-U2): one request from Attune on a paired phone, one answer. Off unless the app says so.
    fn handle_attune(&self, _phone_id: &str, _body: Value) -> Value { serde_json::json!({ "refused": "attune_off" }) }
}

/// Shared between the listener and the app's screens.
pub struct State {
    pub invite: Mutex<Option<Invite>>,
    pub devices: Mutex<Devices>,
    pub laptop_name: String,
}

struct Handler<H: Host> {
    state: Arc<State>,
    host: Arc<H>,
    /// true on the Attune channel (`attune::ATTUNE_ALPN`): no pairing there, only requests from a paired phone
    attune: bool,
}

// by hand: `derive` would ask the host itself to be copyable; only the shared pointers are copied
impl<H: Host> Clone for Handler<H> {
    fn clone(&self) -> Self { Handler { state: self.state.clone(), host: self.host.clone(), attune: self.attune } }
}

impl<H: Host> std::fmt::Debug for Handler<H> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("phone link") }
}

impl<H: Host> ProtocolHandler for Handler<H> {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        let peer = *conn.remote_id().as_bytes();
        loop {
            let Ok((mut send, mut recv)) = conn.accept_bi().await else { break };
            let me = self.clone();
            let c = conn.clone();
            tokio::spawn(async move {
                let _ = me.one(peer, &mut send, &mut recv).await;
                let _ = send.finish();
                // U4: after answering, the way it came (a straight path may only open after the first packets)
                let way = way_of(c.paths().iter().map(|p| p.remote_addr().clone()));
                me.state.devices.lock().unwrap().set_way(&peer, way);
            });
        }
        Ok(())
    }
}

/// AT-U2: the one check for the Attune channel: only a phone Ali paired (and not removed) is answered.
pub fn attune_allowed(devices: &crate::pairing::Devices, peer: &[u8; 32]) -> bool { devices.is_paired(peer) }

impl<H: Host> Handler<H> {
    async fn one(&self, peer: [u8; 32], send: &mut SendStream, recv: &mut RecvStream) -> Result<(), String> {
        match read_msg(recv).await? {
            Msg::Pair { name, qr, code, seal } if !self.attune => self.pair(peer, name, qr, code, seal, send, recv).await,
            Msg::Req { body } if self.attune => {
                // AT-U2: only a phone Ali paired; Attune has no address of its own on the Wi-Fi
                if !attune_allowed(&self.state.devices.lock().unwrap(), &peer) {
                    return write_msg(send, &Msg::NotPaired).await;
                }
                let now = self.host.now_ms();
                self.state.devices.lock().unwrap().seen(&peer, now);
                let host = self.host.clone();
                let id = pairing::hex(&peer);
                let out = tokio::task::spawn_blocking(move || host.handle_attune(&id, body)).await.map_err(|e| e.to_string())?;
                write_msg(send, &Msg::Part { body: out }).await?;
                write_msg(send, &Msg::Done).await
            }
            Msg::Req { body } => {
                if !self.state.devices.lock().unwrap().is_paired(&peer) {
                    return write_msg(send, &Msg::NotPaired).await;
                }
                let now = self.host.now_ms();
                self.state.devices.lock().unwrap().seen(&peer, now);
                let (tx, mut rx) = mpsc::unbounded_channel();
                let host = self.host.clone();
                let id = pairing::hex(&peer);
                tokio::task::spawn_blocking(move || host.handle(&id, body, tx));
                while let Some(p) = rx.recv().await { write_msg(send, &Msg::Part { body: p }).await?; }
                write_msg(send, &Msg::Done).await
            }
            _ => write_msg(send, &Msg::Refused { why: "bad_start".into(), left: None }).await,
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn pair(&self, peer: [u8; 32], name: String, qr: Option<String>, code: Option<String>, seal: String,
                  send: &mut SendStream, recv: &mut RecvStream) -> Result<(), String> {
        let refuse = |r: Refuse| match r {
            Refuse::Expired => Msg::Refused { why: "expired".into(), left: None },
            Refuse::Closed => Msg::Refused { why: "closed".into(), left: None },
            Refuse::Wrong { left } => Msg::Refused { why: "wrong".into(), left: Some(left) },
            Refuse::SealBroken => Msg::Refused { why: "seal".into(), left: None },
        };
        let Some(seal) = pairing::unhex32(&seal) else {
            return write_msg(send, &Msg::Refused { why: "bad_start".into(), left: None }).await;
        };
        let proof = match (qr.as_deref().and_then(pairing::unhex32), code) {
            (Some(t), _) => Proof::Qr(t),
            (None, Some(c)) => Proof::Code(c),
            _ => Proof::Code(String::new()),
        };
        // the phone's id is the key it proved in the handshake, never one it merely names
        let hello = Hello { phone_id: peer, name: pairing::clean_name(&name), proof, seal };
        let now = self.host.now_ms();
        // decide while holding the lock, answer after letting go of it
        let checked: Result<([u8; 32], Invite), Refuse> = {
            let mut g = self.state.invite.lock().unwrap();
            match g.as_mut() {
                None => Err(Refuse::Closed),
                Some(inv) => pairing::check_hello(inv, &hello, now).map(|n| {
                    // one phone at a time: nobody else may use this invite while Ali decides
                    let snapshot = inv.clone();
                    inv.closed = true;
                    (n, snapshot)
                }),
            }
        };
        let (nonce, inv) = match checked {
            Ok(x) => x,
            Err(r) => return write_msg(send, &refuse(r)).await,
        };
        write_msg(send, &Msg::Nonce { nonce: pairing::hex(&nonce) }).await?;
        let pn = match read_msg(recv).await? {
            Msg::Reveal { nonce } => pairing::unhex32(&nonce).ok_or("bad reveal")?,
            _ => return Err("expected reveal".into()),
        };
        let emojis = match pairing::open_seal(&inv, &hello, &pn) {
            Ok(e) => e,
            Err(r) => return write_msg(send, &refuse(r)).await,
        };
        let (tx, rx) = oneshot::channel();
        self.host.ask_allow(&hello.name, &pairing::hex(&peer), emojis, tx);
        let allowed = matches!(tokio::time::timeout(ALLOW_WAIT, rx).await, Ok(Ok(true)));
        if !allowed {
            return write_msg(send, &Msg::Refused { why: "not_allowed".into(), left: None }).await;
        }
        let saved = {
            let mut d = self.state.devices.lock().unwrap();
            let r = d.allow(&peer, &hello.name, self.host.now_ms());
            if r.is_ok() { self.host.save_devices(&d); }
            r
        };
        match saved {
            Ok(()) => {
                *self.state.invite.lock().unwrap() = None;
                write_msg(send, &Msg::Paired { emojis, laptop: self.state.laptop_name.clone() }).await
            }
            Err(e) => write_msg(send, &Msg::Refused { why: e.into(), left: None }).await,
        }
    }
}

/// The laptop's listener. Keep it alive while the phone link is on; drop or `stop` it to turn it off.
pub struct Laptop {
    pub router: Router,
    pub state: Arc<State>,
}

impl Laptop {
    /// `ep` is a bound endpoint with `ALPN` in its list (see `laptop_endpoint`).
    pub fn start<H: Host>(ep: Endpoint, state: Arc<State>, host: Arc<H>) -> Laptop {
        let router = Router::builder(ep)
            .accept(ALPN, Handler { state: state.clone(), host: host.clone(), attune: false })
            .accept(crate::attune::ATTUNE_ALPN, Handler { state: state.clone(), host, attune: true })
            .spawn();
        Laptop { router, state }
    }
    pub fn addr(&self) -> EndpointAddr { self.router.endpoint().addr() }
    pub fn id(&self) -> [u8; 32] { *self.router.endpoint().id().as_bytes() }
    /// "Pair a phone": a fresh QR + code (any older one stops working).
    pub fn new_invite(&self, now_ms: u64) -> Invite {
        let inv = Invite::fresh(self.id(), now_ms);
        *self.state.invite.lock().unwrap() = Some(inv.clone());
        inv
    }
    pub fn cancel_invite(&self) { *self.state.invite.lock().unwrap() = None; }
    pub async fn stop(self) { let _ = self.router.shutdown().await; }
}

/// An endpoint with the normal setup: relays and address lookup by n0 (no account), so the phone
/// finds the laptop at home and away. `key` is the laptop's saved secret key (32 bytes).
pub async fn laptop_endpoint(key: [u8; 32]) -> Result<Endpoint, String> {
    Endpoint::builder(iroh::endpoint::presets::N0)
        .secret_key(SecretKey::from_bytes(&key))
        .alpns(vec![ALPN.to_vec(), crate::attune::ATTUNE_ALPN.to_vec()])
        .bind()
        .await
        .map_err(|e| e.to_string())
}

/// The phone side (also used by tests and by the laptop's own check).
pub struct Phone {
    pub ep: Endpoint,
}

/// What a pairing attempt ended with, on the phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PairEnd {
    Paired { emojis: [usize; 4], laptop: String },
    Refused { why: String, left: Option<u32> },
}

impl Phone {
    /// Pair. `shown` is called with the 4 emojis as soon as the phone knows them, so it can show them
    /// while Ali compares and presses Allow on the laptop.
    pub async fn pair(&self, laptop: EndpointAddr, name: &str, proof: Proof, shown: impl FnOnce([usize; 4])) -> Result<PairEnd, String> {
        let laptop_id = *laptop.id.as_bytes();
        let conn = self.ep.connect(laptop, ALPN).await.map_err(|e| e.to_string())?;
        let (mut s, mut r) = conn.open_bi().await.map_err(|e| e.to_string())?;
        let my_nonce = pairing::random32();
        let (qr, code) = match proof { Proof::Qr(t) => (Some(pairing::hex(&t)), None), Proof::Code(c) => (None, Some(c)) };
        write_msg(&mut s, &Msg::Pair { name: name.into(), qr, code, seal: pairing::hex(&pairing::seal(&my_nonce)) }).await?;
        let ln = match read_msg(&mut r).await? {
            Msg::Nonce { nonce } => pairing::unhex32(&nonce).ok_or("bad nonce")?,
            Msg::Refused { why, left } => return Ok(PairEnd::Refused { why, left }),
            m => return Err(format!("unexpected {m:?}")),
        };
        let mine = pairing::emojis(&laptop_id, self.ep.id().as_bytes(), &ln, &my_nonce);
        write_msg(&mut s, &Msg::Reveal { nonce: pairing::hex(&my_nonce) }).await?;
        shown(mine);
        let end = match read_msg(&mut r).await? {
            Msg::Paired { emojis, laptop } if emojis == mine => PairEnd::Paired { emojis, laptop },
            Msg::Paired { .. } => PairEnd::Refused { why: "emojis_differ".into(), left: None },
            Msg::Refused { why, left } => PairEnd::Refused { why, left },
            m => return Err(format!("unexpected {m:?}")),
        };
        let _ = s.finish();
        conn.close(0u32.into(), b"paired");
        Ok(end)
    }

    /// One request; every part the laptop sends, in order. Err("not_paired") when the laptop does not know us.
    pub async fn request(&self, laptop: EndpointAddr, body: Value) -> Result<Vec<Value>, String> {
        self.request_on(laptop, body).await.map(|(out, _)| out)
    }

    /// The same, and which way it went (U4): "wifi" = straight to the laptop on the home network,
    /// "tunnel" = away from home (through the relay, or straight over the internet).
    pub async fn request_on(&self, laptop: EndpointAddr, body: Value) -> Result<(Vec<Value>, &'static str), String> {
        self.request_alpn(laptop, ALPN, body).await
    }

    /// One request on the Attune channel (AT-U2), from Attune on this paired phone.
    pub async fn attune(&self, laptop: EndpointAddr, body: Value) -> Result<Vec<Value>, String> {
        self.request_alpn(laptop, crate::attune::ATTUNE_ALPN, body).await.map(|(out, _)| out)
    }

    async fn request_alpn(&self, laptop: EndpointAddr, alpn: &[u8], body: Value) -> Result<(Vec<Value>, &'static str), String> {
        let conn = self.ep.connect(laptop, alpn).await.map_err(|e| e.to_string())?;
        let (mut s, mut r) = conn.open_bi().await.map_err(|e| e.to_string())?;
        write_msg(&mut s, &Msg::Req { body }).await?;
        let _ = s.finish();
        let mut out = vec![];
        loop {
            match read_msg(&mut r).await? {
                Msg::Part { body } => out.push(body),
                Msg::Done => break,
                Msg::NotPaired => { conn.close(0u32.into(), b"x"); return Err("not_paired".into()) }
                m => return Err(format!("unexpected {m:?}")),
            }
        }
        let way = way_of(conn.paths().iter().map(|p| p.remote_addr().clone()));
        conn.close(0u32.into(), b"done");
        Ok((out, way))
    }
}

/// Which way a connection goes, from its open paths: "wifi" when one goes straight to an address on the home
/// network (private, link-local or this machine), otherwise "tunnel".
pub fn way_of(paths: impl IntoIterator<Item = iroh::TransportAddr>) -> &'static str {
    let home = |ip: std::net::IpAddr| match ip {
        std::net::IpAddr::V4(a) => a.is_private() || a.is_link_local() || a.is_loopback(),
        std::net::IpAddr::V6(a) => match a.to_ipv4_mapped() {
            Some(m) => m.is_private() || m.is_link_local() || m.is_loopback(),
            None => a.is_unique_local() || a.is_unicast_link_local() || a.is_loopback(),
        },
    };
    let any_home = paths.into_iter().any(|p| matches!(p, iroh::TransportAddr::Ip(sa) if home(sa.ip())));
    if any_home { "wifi" } else { "tunnel" }
}
