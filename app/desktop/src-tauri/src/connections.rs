//! Connections to other apps (Ali's OK 2026-12-09: AP1–AP5, CN1–CN4, AF1, U1–U9;
//! page `mockups/connect_combined.html`). This file is the one place that decides:
//! - which apps there are and which helper reaches each (U1, U8);
//! - each app's state: not connected → reading only → sending allowed (always asks) (U3). Connecting never allows
//!   sending; sending is its own switch (CN4);
//! - the sign-in permissions asked in each state (CN2 table), so sending rights are never asked while sending is off;
//! - what an app may do right now (`may`), and what the chat offers when it can't (CN3, U5);
//! - the ask-before-send card (AF1, U6): one approval is for one exact email, used once. Any change to the email
//!   (one letter, an invisible mark, another attachment) needs a new press;
//! - what it read and sent today (U4), and Disconnect (U7: the sign-in key is removed from the key store).
//!
//! The key store is reached through `KeyStore` (the real one will be Windows Credential Manager), so the rules are
//! tested without Windows. Nothing here talks to Google, Microsoft or Meta yet: their sign-in needs the app's own
//! registrations first (U9), which Ali makes with the in-app guide when each app is built.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// One app Ali can connect. `read`/`send` are the sign-in permissions (scopes) asked in each state.
#[derive(Debug, Clone, Serialize)]
pub struct App {
    pub id: &'static str,
    pub code: &'static str,
    pub name: &'static str,
    pub provider: &'static str,
    pub helper: &'static str,
    pub version: &'static str,
    pub licence: &'static str,
    pub reads: bool,
    pub read: &'static [&'static str],
    pub send: &'static [&'static str],
    /// rights shown in the table (CN2): read · drafts · send · files
    pub drafts: bool,
    pub files: bool,
}

pub const APPS: [App; 5] = [
    App { id: "onedrive", code: "AP1", name: "Excel and files on OneDrive", provider: "Microsoft", helper: "ms-365-mcp-server", version: "0.202.0", licence: "MIT", reads: true, read: &["Files.Read"], send: &["Files.ReadWrite"], drafts: false, files: true },
    App { id: "gmail", code: "AP2", name: "Gmail", provider: "Google", helper: "workspace-mcp", version: "2.10.0", licence: "MIT", reads: true, read: &["gmail.readonly"], send: &["gmail.send"], drafts: true, files: false },
    App { id: "outlook", code: "AP3", name: "Outlook mail", provider: "Microsoft", helper: "ms-365-mcp-server", version: "0.202.0", licence: "MIT", reads: true, read: &["Mail.Read", "Calendars.Read"], send: &["Mail.Send"], drafts: false, files: false },
    App { id: "drive", code: "AP4", name: "Google Drive", provider: "Google", helper: "workspace-mcp", version: "2.10.0", licence: "MIT", reads: true, read: &["drive.readonly"], send: &["drive.file"], drafts: false, files: true },
    // U1: WhatsApp can only send for now (reading needs a public web address)
    App { id: "whatsapp", code: "AP5", name: "WhatsApp Business", provider: "Meta", helper: "own connector (Meta Cloud API)", version: "", licence: "MIT", reads: false, read: &[], send: &["whatsapp_business_messaging"], drafts: false, files: false },
];

pub fn app(id: &str) -> Option<&'static App> { APPS.iter().find(|a| a.id == id) }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum State { #[default] Off, Reading, Sending }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action { Read, Draft, Send, SaveFile }

/// What an app may do right now. `Ask` = only after Ali presses Send on the card (AF1); never `Yes` for a send.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum May { Yes, Ask, No(&'static str) }

/// What the chat offers when the app can't do it yet (CN3): only the right that task needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Offer { Nothing, Connect, AllowSending, CantDo }

/// The sign-in key store (Windows Credential Manager on the PC). Disconnect must remove the key (U7).
pub trait KeyStore: Send {
    fn has(&self, app: &str) -> bool;
    fn remove(&mut self, app: &str);
}

/// The email (or message) on the ask-before-send card, exactly as Ali sees it (AF1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card { pub app: String, pub from: String, pub to: Vec<String>, pub subject: String, pub text: String, pub files: Vec<String> }

impl Card {
    /// A fingerprint of every byte Ali saw: any change (one letter, an invisible mark, a file) gives another one.
    pub fn print(&self) -> String {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        for part in [&self.app, &self.from, &self.subject, &self.text].into_iter().chain(self.to.iter()).chain(std::iter::once(&"\u{0}files".to_string())).chain(self.files.iter()) {
            h.update((part.len() as u64).to_le_bytes());
            h.update(part.as_bytes());
        }
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Day { pub read: u32, pub sent: Vec<String> }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Saved { state: BTreeMap<String, State>, day: String, today: BTreeMap<String, Day> }

/// One row of the screen (cards and table).
#[derive(Debug, Clone, Serialize)]
pub struct Row { pub app: &'static App, pub state: State, pub scopes: Vec<&'static str>, pub today: Day }

pub struct Connections { file: Option<PathBuf>, s: Saved, keys: Box<dyn KeyStore>, approved: Option<String> }

impl Connections {
    pub fn open(file: Option<PathBuf>, keys: Box<dyn KeyStore>) -> Self {
        let mut s: Saved = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        // a saved state for an app that has no key any more (removed outside the app) is not connected
        s.state.retain(|id, st| app(id).is_some() && *st != State::Off && keys.has(id));
        Self { file, s, keys, approved: None }
    }
    fn keep(&self) {
        if let Some(f) = &self.file {
            if let Ok(b) = serde_json::to_vec_pretty(&self.s) { let _ = crate::phone_app::write_atomic(f, &b); }
        }
    }
    pub fn state(&self, id: &str) -> State { self.s.state.get(id).copied().unwrap_or_default() }

    /// The permissions asked in a state: reading rights only, plus sending rights once sending is allowed (CN2/CN4).
    pub fn scopes(id: &str, st: State) -> Vec<&'static str> {
        let Some(a) = app(id) else { return vec![] };
        match st { State::Off => vec![], State::Reading => a.read.to_vec(), State::Sending => a.read.iter().chain(a.send).copied().collect() }
    }

    /// After the sign-in worked (its key is in the store): reading only, never sending (CN4).
    pub fn connected(&mut self, id: &str) -> Result<State, &'static str> {
        if app(id).is_none() { return Err("unknown_app"); }
        if !self.keys.has(id) { return Err("no_key"); }
        let st = self.s.state.entry(id.into()).or_insert(State::Reading);
        if *st == State::Off { *st = State::Reading; }
        let st = *st;
        self.keep();
        Ok(st)
    }
    /// "Allow sending (always asks)" and its undo. Only a connected app.
    pub fn allow_sending(&mut self, id: &str, on: bool) -> Result<State, &'static str> {
        if self.state(id) == State::Off { return Err("not_connected"); }
        let st = if on { State::Sending } else { State::Reading };
        self.s.state.insert(id.into(), st);
        if !on { self.approved = None; }
        self.keep();
        Ok(st)
    }
    /// Disconnect: the key goes from the store, the app is not connected, a waiting approval is dropped (U7).
    pub fn disconnect(&mut self, id: &str) {
        self.keys.remove(id);
        self.s.state.remove(id);
        self.s.today.remove(id);
        if self.approved.as_deref().is_some_and(|p| p.starts_with(&format!("{id}:"))) { self.approved = None; }
        self.keep();
    }

    pub fn may(&self, id: &str, act: Action) -> May {
        let Some(a) = app(id) else { return May::No("unknown_app") };
        let st = self.state(id);
        if st == State::Off { return May::No("not_connected"); }
        match act {
            Action::Read if !a.reads => May::No("cant_read"),
            Action::Read => May::Yes,
            Action::Draft if !a.drafts => May::No("no_drafts"),
            Action::Draft => May::Yes, // a draft stays in Ali's account; nothing is sent
            Action::SaveFile if !a.files => May::No("no_files"),
            Action::Send | Action::SaveFile if st != State::Sending => May::No("sending_off"),
            Action::Send | Action::SaveFile => May::Ask,
        }
    }
    /// CN3: what the chat offers for a task this app can't do yet. A task the app can never do (WhatsApp reading)
    /// offers nothing to connect.
    pub fn offer(&self, id: &str, act: Action) -> Offer {
        let Some(a) = app(id) else { return Offer::CantDo };
        let able = match act { Action::Read => a.reads, Action::Draft => a.drafts, Action::SaveFile => a.files, Action::Send => true };
        if !able { return Offer::CantDo; }
        match self.may(id, act) {
            May::Yes | May::Ask => Offer::Nothing,
            May::No("not_connected") => Offer::Connect,
            May::No("sending_off") => Offer::AllowSending,
            May::No(_) => Offer::CantDo,
        }
    }

    /// Ali pressed Send on this card: the one approval, for exactly this email.
    pub fn press_send(&mut self, card: &Card) -> Result<(), &'static str> {
        if self.may(&card.app, Action::Send) != May::Ask { return Err("sending_off"); }
        if card.to.iter().all(|t| t.trim().is_empty()) { return Err("no_one_to_send_to"); }
        self.approved = Some(format!("{}:{}", card.app, card.print()));
        Ok(())
    }
    /// SU-U3 (Ali's AS2, OK 2026-12-09): an approved support answer that earned 20 OKs with no edit may go by itself.
    /// It is still one approval for one exact email, only while sending is allowed for that app; the support board
    /// (support/board.py `may_go_alone`) decided the 20 and checked the email is not an "always you" one.
    pub fn approve_by_rule(&mut self, card: &Card, rule: &str) -> Result<(), &'static str> {
        if rule.trim().is_empty() { return Err("no_rule"); }
        self.press_send(card)
    }
    /// The helper is about to send: allowed once, and only for the exact email Ali pressed Send on.
    pub fn take_approval(&mut self, card: &Card, today: &str) -> Result<(), &'static str> {
        if self.may(&card.app, Action::Send) != May::Ask { self.approved = None; return Err("sending_off"); }
        match self.approved.take() {
            Some(p) if p == format!("{}:{}", card.app, card.print()) => { self.record_sent(&card.app, &card.subject, today); Ok(()) }
            Some(p) => { self.approved = Some(p); Err("changed_since_ok") }
            None => Err("not_pressed"),
        }
    }

    fn day_of(&mut self, today: &str) {
        if self.s.day != today { self.s.day = today.into(); self.s.today.clear(); }
    }
    /// U4: what was read today (counted) …
    pub fn record_read(&mut self, id: &str, n: u32, today: &str) {
        self.day_of(today);
        if self.state(id) != State::Off { self.s.today.entry(id.into()).or_default().read += n; self.keep(); }
    }
    fn record_sent(&mut self, id: &str, what: &str, today: &str) {
        self.day_of(today);
        self.s.today.entry(id.into()).or_default().sent.push(what.into());
        self.keep();
    }
    pub fn view(&mut self, today: &str) -> Vec<Row> {
        self.day_of(today);
        APPS.iter().map(|a| { let st = self.state(a.id); Row { app: a, state: st, scopes: Self::scopes(a.id, st), today: self.s.today.get(a.id).cloned().unwrap_or_default() } }).collect()
    }
}

/// Until each app's sign-in is built (U9: its registration first), no key exists, so nothing is connected.
/// The real store is Windows Credential Manager, added with the first app (Excel/OneDrive).
pub struct NoKeys;
impl KeyStore for NoKeys {
    fn has(&self, _app: &str) -> bool { false }
    fn remove(&mut self, _app: &str) {}
}

/// The apps whose sign-in is built (GG2: Gmail).
pub const READY: [&str; 1] = ["gmail"];

/// The screen's view: the five apps, and whether each one's sign-in is built yet (`ready`).
#[derive(Debug, Clone, Serialize)]
pub struct ConnView { pub rows: Vec<Row>, pub ready: Vec<&'static str> }

pub struct ConnDesk(pub std::sync::Mutex<Connections>);
impl ConnDesk {
    pub fn start(file: Option<PathBuf>) -> Self { Self(std::sync::Mutex::new(Connections::open(file, Box::new(NoKeys)))) }
    /// GG2: with the real key store (Gmail's sign-in is built).
    pub fn start_with(file: Option<PathBuf>, keys: Box<dyn KeyStore>) -> Self { Self(std::sync::Mutex::new(Connections::open(file, keys))) }
    fn view(&self, today: &str) -> ConnView {
        let mut c = self.0.lock().unwrap_or_else(|e| e.into_inner());
        ConnView { rows: c.view(today), ready: READY.to_vec() }
    }
}

/// `today` is the laptop's date as the screen knows it ("2026-12-09"); the read/sent lines start again each day.
#[tauri::command]
pub fn connections_view(desk: tauri::State<'_, ConnDesk>, today: String) -> ConnView { desk.view(&today) }

#[tauri::command]
pub fn connections_sending(desk: tauri::State<'_, ConnDesk>, app: String, on: bool, today: String) -> Result<ConnView, String> {
    desk.0.lock().unwrap_or_else(|e| e.into_inner()).allow_sending(&app, on).map_err(String::from)?;
    Ok(desk.view(&today))
}

#[tauri::command]
pub fn connections_disconnect(desk: tauri::State<'_, ConnDesk>, app: String, today: String) -> ConnView {
    desk.0.lock().unwrap_or_else(|e| e.into_inner()).disconnect(&app);
    desk.view(&today)
}
