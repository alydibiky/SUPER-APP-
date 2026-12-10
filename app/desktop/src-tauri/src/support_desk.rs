//! The support helper (Ali's IN2 + AS2 + DS1, OK'd lines SU-U1…SU-U5, 2026-12-09): the laptop side.
//!
//! `sidecar/support/board.py` decides where each email goes, the 20-OK trust count and the morning numbers (tested with
//! 10,000 generated days there). This file only:
//! - keeps the board's state in the app's own folder (support.json), so emails and answers stay on the laptop (SU-U5);
//! - reads Gmail only through Connections: no read unless `may("gmail", Read)` says yes (SU-U5);
//! - sends only through Connections: Ali's press is `press_send` for that exact email, an approved answer that earned
//!   its 20 OKs is `approve_by_rule`, and both are taken once by `take_approval` (one approval = one exact email).
//!   If the send fails the card goes back (board.py `unsend`), so nothing is counted that didn't go.
//!
//! - drafts by the AI: a new question's card is queued; `start_drafter` lets the laptop's model write it, one card
//!   at a time, only while the engine is idle (`local_model`), and board.py checks it (drafts.py) before Ali sees
//!   it. A draft is never sent by itself.
//!
//! Gmail's own sign-in is not built yet (Connections U9: its registration first), so `NoMail` is used and the board
//! says "Connect Gmail (reading only) in Settings → Connections". Tests use fake inboxes only.

use crate::connections::{Action, Card, Connections, May};
use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Where the mail comes from and goes to. The real one is Gmail through the Connections helper (workspace-mcp).
pub trait Mail: Send {
    /// New support emails since the last read: [{id, from, subject, body, at}]
    fn fetch(&mut self) -> Result<Vec<Value>, String>;
    /// Send one reply exactly as on the card.
    fn send(&mut self, card: &Card) -> Result<(), String>;
}

/// Until Gmail's sign-in is built (U9) nothing is read or sent.
pub struct NoMail;
impl Mail for NoMail {
    fn fetch(&mut self) -> Result<Vec<Value>, String> { Err("gmail_sign_in_not_built".into()) }
    fn send(&mut self, _card: &Card) -> Result<(), String> { Err("gmail_sign_in_not_built".into()) }
}

pub struct Support {
    pub python: PathBuf,
    pub script: PathBuf,
    /// support.json in the app's data folder (None: kept in memory only, for tests)
    pub file: Option<PathBuf>,
    pub mem: Mutex<Value>,
    /// the support address the replies come from
    pub from: String,
    /// the card the model is writing now, and its stop flag (Ali opening that card stops it)
    pub writing: Mutex<Option<(String, Arc<AtomicBool>)>>,
}

fn empty() -> Value { json!({ "emails": {}, "order": [], "answers": {} }) }

impl Support {
    pub fn new(python: PathBuf, script: PathBuf, file: Option<PathBuf>) -> Self {
        let st = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(empty);
        Support { python, script, file, mem: Mutex::new(st), from: "support@attune".into(), writing: Mutex::new(None) }
    }

    /// One call to board.py with the current state; the new state is kept only when it answered ok.
    pub fn call(&self, mut req: Value) -> Result<Value, String> {
        let mut st = self.mem.lock().unwrap_or_else(|e| e.into_inner());
        req["state"] = st.clone();
        let mut c = crate::code_tool::py_cmd(&self.python).arg(&self.script)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("helper: {e}"))?;
        c.stdin.take().ok_or("helper: no stdin")?.write_all(req.to_string().as_bytes()).map_err(|e| e.to_string())?;
        let out = c.wait_with_output().map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&out.stdout).map_err(|_| format!("helper: {}", String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("no answer")))?;
        if v["ok"] != true { return Err(v["refused"].as_str().unwrap_or("refused").to_string()); }
        *st = v["state"].clone();
        if let Some(f) = &self.file {
            let b = serde_json::to_vec(&*st).map_err(|e| e.to_string())?;
            crate::phone_app::write_atomic(f, &b).map_err(|e| e.to_string())?;
        }
        Ok(v["out"].clone())
    }

    fn card_of(&self, id: &str) -> Option<Value> { self.mem.lock().unwrap_or_else(|e| e.into_inner())["emails"].get(id).cloned() }

    fn reply(&self, c: &Value, text: &str) -> Card {
        let subject = c["subject"].as_str().unwrap_or("");
        let re = if subject.to_lowercase().starts_with("re:") { subject.to_string() } else { format!("Re: {subject}") };
        Card { app: "gmail".into(), from: self.from.clone(), to: vec![c["from"].as_str().unwrap_or("").to_string()], subject: re, text: text.into(), files: vec![] }
    }

    /// The board, yesterday's card and Gmail's state (SU-U1, SU-U4).
    pub fn view(&self, yesterday: &str, conn: &Connections) -> Result<Value, String> {
        let summary = self.call(json!({ "cmd": "summary", "day": yesterday }))?;
        let st = self.mem.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let cards: Vec<Value> = st["order"].as_array().into_iter().flatten().filter_map(|i| i.as_str()).filter_map(|i| st["emails"].get(i).cloned()).collect();
        let answers: Vec<Value> = st["answers"].as_object().map(|o| o.values().cloned().collect()).unwrap_or_default();
        Ok(json!({ "cards": cards, "answers": answers, "summary": summary, "gmail": conn.state("gmail") }))
    }

    /// Read new emails (only with Gmail reading allowed) and sort them; approved answers that earned their 20 OKs go
    /// out through Connections, one approval each. The number sorted.
    pub fn fetch(&self, conn: &mut Connections, mail: &mut dyn Mail, today: &str) -> Result<usize, String> {
        if conn.may("gmail", Action::Read) != May::Yes { return Err("gmail_not_connected".into()); }
        let emails = mail.fetch()?;
        conn.record_read("gmail", emails.len() as u32, today);
        let sending_on = conn.may("gmail", Action::Send) == May::Ask;
        let cards = self.call(json!({ "cmd": "sort", "emails": emails, "sending_on": sending_on }))?;
        for c in cards.as_array().into_iter().flatten().filter(|c| c["sent_by"] == "rule") {
            let card = self.reply(c, c["sent_text"].as_str().unwrap_or(""));
            let sent = conn.approve_by_rule(&card, c["answer"].as_str().unwrap_or("")).map_err(String::from)
                .and_then(|_| conn.take_approval(&card, today).map_err(String::from))
                .and_then(|_| mail.send(&card));
            if sent.is_err() { self.call(json!({ "cmd": "unsend", "id": c["id"] }))?; }
        }
        Ok(cards.as_array().map(|a| a.len()).unwrap_or(0))
    }

    /// Ali's Send · Edit · Don't send (SU-U3). Send and Edit go out only after his press, for that exact text.
    pub fn decide(&self, conn: &mut Connections, mail: &mut dyn Mail, id: &str, act: &str, text: Option<String>, today: &str) -> Result<Value, String> {
        if act == "dont" { return self.call(json!({ "cmd": "decide", "id": id, "act": "dont" })); }
        let c = self.card_of(id).ok_or("no_card")?;
        let out = if act == "send" { c["draft"].as_str().unwrap_or("").to_string() } else { text.clone().unwrap_or_default() };
        if out.trim().is_empty() { return Err("empty".into()); }
        if conn.may("gmail", Action::Send) != May::Ask { return Err("sending_off".into()); }
        let card = self.reply(&c, &out);
        // the board first (it may refuse: already answered), then Ali's press is the one approval for this exact
        // email, taken once, and the email sent
        let done = self.call(json!({ "cmd": "decide", "id": id, "act": act, "text": text }))?;
        let sent = conn.press_send(&card).map_err(String::from)
            .and_then(|_| conn.take_approval(&card, today).map_err(String::from)).and_then(|_| mail.send(&card));
        if let Err(e) = sent { self.call(json!({ "cmd": "unsend", "id": id }))?; return Err(e); }
        Ok(done)
    }
}

/// What one drafting step did (for the worker and the tests).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drafted {
    /// nothing queued
    Nothing,
    /// the engine is busy or off: the card waits in the queue
    Wait(String),
    /// done | needs_you | hard | cancelled, and how many times the model was asked
    Card { id: String, state: String, asks: u32 },
}

pub const DRAFT_TOKENS: u32 = 700;

impl Support {
    /// One queued card: the model writes the draft (board.py built the messages), code checks it (board.py
    /// `draft_done` → drafts.check), one rewrite with the exact problem told, else "Draft needs you". Never sends:
    /// a draft is text on a card; Send stays Ali's press (`decide`). One card at a time.
    pub fn draft_one(&self, model: &dyn crate::local_model::Model) -> Result<Drafted, String> {
        let job = self.call(json!({ "cmd": "draft_next" }))?;
        let Some(id) = job["id"].as_str().map(String::from) else { return Ok(Drafted::Nothing) };
        let stop = Arc::new(AtomicBool::new(false));
        *self.writing.lock().unwrap_or_else(|e| e.into_inner()) = Some((id.clone(), stop.clone()));
        let job_text = job["messages"][1]["content"].as_str().unwrap_or("").to_string();
        let mut msgs = crate::local_model::msgs_of(&job["messages"]);
        let mut asks = 0;
        let out = loop {
            if stop.load(Ordering::SeqCst) { break Ok(Drafted::Card { id: id.clone(), state: "cancelled".into(), asks }); }
            asks += 1;
            let text = match model.ask(&job_text, &msgs, DRAFT_TOKENS, &stop) {
                Ok(t) => t,
                Err(e) if e == "stopped" || stop.load(Ordering::SeqCst) => break Ok(Drafted::Card { id: id.clone(), state: "cancelled".into(), asks }),
                Err(e) if crate::local_model::is_wait(&e) => { self.call(json!({ "cmd": "draft_wait", "id": id }))?; break Ok(Drafted::Wait(e)); }
                Err(_) => String::new(), // "empty": the model had nothing: HARD (Needs you + Ask Claude)
            };
            let done = self.call(json!({ "cmd": "draft_done", "id": id, "text": text }))?;
            match done["state"].as_str().unwrap_or("") {
                "fix" => { msgs = crate::local_model::msgs_of(&done["messages"]); }
                st => break Ok(Drafted::Card { id: id.clone(), state: st.to_string(), asks }),
            }
        };
        *self.writing.lock().unwrap_or_else(|e| e.into_inner()) = None;
        out
    }

    /// Ali opened a card: if the model is writing it, it stops now; a queued one is not written (board.py
    /// `draft_cancel`). He can ask again with "Write a draft with the AI".
    pub fn open(&self, id: &str) -> Result<Value, String> {
        if let Some((w, stop)) = self.writing.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            if w == id { stop.store(true, Ordering::SeqCst); }
        }
        self.call(json!({ "cmd": "draft_cancel", "id": id }))
    }

    pub fn queued(&self) -> usize {
        let st = self.mem.lock().unwrap_or_else(|e| e.into_inner());
        st["emails"].as_object().map(|o| o.values().filter(|c| c["ai"]["state"] == "queued").count()).unwrap_or(0)
    }
}

/// The background writer: one card at a time, only while the engine is idle; when it is busy or off the card
/// waits and is tried again later. Wakes when rung (new emails, "Write a draft with the AI") or every 20 s.
pub fn start_drafter(app: tauri::AppHandle, bell: crate::local_model::Bell) {
    std::thread::spawn(move || {
        use tauri::{Emitter, Manager};
        let model = crate::local_model::AppModel(app.clone());
        loop {
            bell.wait(std::time::Duration::from_secs(20));
            let Some(desk) = app.try_state::<SupportDesk>() else { continue };
            // nothing queued, engine busy (tried again in 20 s) or the helper failed: wait for the next round
            while let Ok(Drafted::Card { id, state, .. }) = desk.0.draft_one(&model) {
                let _ = app.emit("support_changed", json!({ "id": id, "state": state }));
            }
        }
    });
}

/// Rings the drafter (new emails were sorted, or Ali asked for a draft again).
pub struct DraftBell(pub crate::local_model::Bell);

pub struct SupportDesk(pub Support);

/// Yesterday for the DS1 card is the screen's date minus one day.
fn day_before(today: &str) -> String {
    today.parse::<jiff::civil::Date>().ok()
        .and_then(|d| d.yesterday().ok()).map(|d| d.to_string()).unwrap_or_default()
}

#[tauri::command]
pub fn support_view(desk: tauri::State<'_, SupportDesk>, conn: tauri::State<'_, crate::connections::ConnDesk>, today: String) -> Result<Value, String> {
    let c = conn.0.lock().unwrap_or_else(|e| e.into_inner());
    desk.0.view(&day_before(&today), &c)
}
#[tauri::command]
pub fn support_fetch(desk: tauri::State<'_, SupportDesk>, conn: tauri::State<'_, crate::connections::ConnDesk>, gm: tauri::State<'_, Arc<crate::gmail_desk::GmailDesk>>, bell: tauri::State<'_, DraftBell>, today: String) -> Result<usize, String> {
    let mut c = conn.0.lock().unwrap_or_else(|e| e.into_inner());
    let mut mail = crate::gmail_desk::GmailMail { secrets: gm.secrets.clone(), http: Box::new(crate::google::Web) };
    let n = desk.0.fetch(&mut c, &mut mail, &today)?;
    bell.0.ring();
    Ok(n)
}
#[tauri::command]
pub fn support_decide(desk: tauri::State<'_, SupportDesk>, conn: tauri::State<'_, crate::connections::ConnDesk>, gm: tauri::State<'_, Arc<crate::gmail_desk::GmailDesk>>, id: String, act: String, text: Option<String>, today: String) -> Result<Value, String> {
    let mut c = conn.0.lock().unwrap_or_else(|e| e.into_inner());
    let mut mail = crate::gmail_desk::GmailMail { secrets: gm.secrets.clone(), http: Box::new(crate::google::Web) };
    desk.0.decide(&mut c, &mut mail, &id, &act, text, &today)
}
/// Ali opened a card: the AI stops writing it (SU drafts: "cancel if Ali opens the card").
#[tauri::command]
pub fn support_open(desk: tauri::State<'_, SupportDesk>, id: String) -> Result<Value, String> { desk.0.open(&id) }
/// "Write a draft with the AI": queued again; the drafter writes it when the engine is idle.
#[tauri::command]
pub fn support_draft(desk: tauri::State<'_, SupportDesk>, bell: tauri::State<'_, DraftBell>, id: String) -> Result<Value, String> {
    let out = desk.0.call(json!({ "cmd": "draft_again", "id": id }))?;
    bell.0.ring();
    Ok(out)
}
#[tauri::command]
pub fn support_move(desk: tauri::State<'_, SupportDesk>, id: String, to: String) -> Result<Value, String> {
    desk.0.call(json!({ "cmd": "move", "id": id, "to": to }))
}
#[tauri::command]
pub fn support_stop(desk: tauri::State<'_, SupportDesk>, id: String, on: bool) -> Result<Value, String> {
    desk.0.call(json!({ "cmd": "stop", "id": id, "on": on }))
}
#[tauri::command]
pub fn support_approve(desk: tauri::State<'_, SupportDesk>, id: String, name: String) -> Result<Value, String> {
    desk.0.call(json!({ "cmd": "approve", "id": id, "name": name }))
}

/// board.py next to the app (or the source folder while developing).
pub fn find_board(exe_dir: Option<PathBuf>) -> Option<PathBuf> {
    [
        exe_dir.map(|d| d.join("sidecar").join("support").join("board.py")),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("support").join("board.py")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_file())
}
