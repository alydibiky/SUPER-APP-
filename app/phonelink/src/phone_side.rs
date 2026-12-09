//! The phone app's own side (Ali's U5, U6, U7, OK 2026-12-08): what the phone keeps, what it sends, and what the
//! screens show. No network code here, so every rule is tested on its own; `pump` (below) does one round of sending
//! through the real link.
//!
//! - Chat (U6): a question is shown at once ("waiting"), goes into the waiting list, and is answered on the laptop
//!   in the same chat as the laptop's window (one chat, like Claude). The answer replaces "waiting".
//! - Voice notes (U6): the recording is kept on the phone, sent when there is a line, written on the laptop by the
//!   Transcriber, and its lines come back (with the "not sure" marks).
//! - Saved chats and libraries (U5): a copy of every chat and of the libraries Ali chooses, so with no line the
//!   app still opens, old chats can be read and the saved libraries searched.
//! - Waiting list (U7): first in, first out; a failed send waits longer and is tried again; the same id is never
//!   done twice on the laptop.

use crate::offline::{self, Hit, Saved, SavedChat};
use crate::queue::{Kind, Queue, State};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The largest voice note the laptop takes (the same number as the laptop's `MAX_VOICE`).
pub const MAX_VOICE: usize = 22 * 1024 * 1024;

/// A question as the phone shows it, before and after the laptop answers.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ask {
    pub id: String,
    /// the chat it belongs to (None: a new chat; the laptop names it in its answer)
    pub chat: Option<String>,
    pub text: String,
    pub made_ms: u64,
    pub answer: Option<String>,
    /// why it could not be answered, if it never can be
    pub error: Option<String>,
}

/// A voice note on the phone.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Voice {
    pub id: String,
    pub name: String,
    /// the file on the phone (kept until Ali removes it)
    pub file: String,
    pub bytes: u64,
    pub made_ms: u64,
    /// the laptop's recording id, once it has the file
    pub rec: Option<String>,
    /// "waiting" | "sent" | "reading" | "done" | "failed"
    pub state: String,
    pub error: String,
    /// the written lines, once done (same shape as the laptop's Transcriber lines)
    pub lines: Vec<Value>,
}

/// One library kept on the phone (its name is its id: the laptop's `sync` names libraries).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibCopy {
    pub id: String,
    pub name: String,
    /// where the next piece starts (None: complete)
    pub next: Option<u64>,
    pub total: u64,
}

/// Everything the phone keeps besides the saved copy and the waiting list.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mine {
    pub asks: Vec<Ask>,
    pub voices: Vec<Voice>,
    /// every library on the laptop (from the last sync), and the ones kept here
    pub libs_there: Vec<(String, String)>,
    pub keep: Vec<LibCopy>,
    pub last_sync_ms: u64,
    /// libraries were ticked on the phone (otherwise the laptop's ticks in Settings → Phone link are used)
    #[serde(default)]
    pub chose: bool,
}

/// The phone's state, kept in one folder: `saved.json`, `queue.json`, `mine.json`, `voice/`.
pub struct PhoneCore {
    pub dir: PathBuf,
    pub saved: Saved,
    pub queue: Queue,
    pub mine: Mine,
    /// The word index of `saved.libs` (Task 19), built at the first search and dropped whenever the libraries
    /// change (`on_sync`, `drop_lib`). Change `saved.libs` only through those two.
    index: std::sync::Mutex<Option<offline::Index>>,
}

/// What one round learned about the line (U4). `Quiet`: nothing needed sending this round, so nothing was
/// learned — the screen keeps what it showed (rounds run every 5 s, the sync only every minute).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Line { Connected, NoLine, Quiet }

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

/// Read a kept file; a damaged one is put aside (`.bad`), never lost, and the phone starts that part empty.
fn read_or_default<T: Default + for<'a> Deserialize<'a>>(path: &Path) -> T {
    let Ok(t) = std::fs::read_to_string(path) else { return T::default() };
    match serde_json::from_str(&t) {
        Ok(v) => v,
        Err(_) => { let _ = std::fs::rename(path, path.with_extension("bad")); T::default() }
    }
}

/// A short id that never repeats on this phone: time + a random part.
pub fn new_id(now: u64) -> String {
    let r = crate::pairing::random32();
    format!("p{now:x}{}", crate::pairing::hex(&r[..6]))
}

/// A voice note's name made safe for the laptop's folder (the laptop cleans it again).
fn safe_name(name: &str) -> String {
    let n: String = name.chars().filter(|c| !c.is_control() && !"\\/:*?\"<>|".contains(*c)).collect();
    let n = n.trim().trim_matches('.').to_string();
    if n.is_empty() { "Voice note.m4a".into() } else { n.chars().take(120).collect() }
}

impl PhoneCore {
    pub fn open(dir: &Path) -> PhoneCore {
        let _ = std::fs::create_dir_all(dir.join("voice"));
        PhoneCore {
            dir: dir.into(),
            saved: read_or_default(&dir.join("saved.json")),
            queue: read_or_default(&dir.join("queue.json")),
            mine: read_or_default(&dir.join("mine.json")),
            index: Default::default(),
        }
    }

    pub fn keep(&self) {
        let _ = write_atomic(&self.dir.join("saved.json"), serde_json::to_string(&self.saved).unwrap_or_default().as_bytes());
        let _ = write_atomic(&self.dir.join("queue.json"), self.queue.to_json().as_bytes());
        let _ = write_atomic(&self.dir.join("mine.json"), serde_json::to_string(&self.mine).unwrap_or_default().as_bytes());
    }

    /// Ali asks (in a chat, or a new one). Shown at once; sent when there is a line.
    pub fn ask(&mut self, text: &str, chat: Option<&str>, now: u64) -> Option<String> {
        let t = text.trim();
        if t.is_empty() { return None; }
        let id = new_id(now);
        self.queue.add(&id, Kind::Question, &t.chars().take(80).collect::<String>(), t.len() as u64, now);
        self.mine.asks.push(Ask { id: id.clone(), chat: chat.map(str::to_string), text: text.into(), made_ms: now, answer: None, error: None });
        self.keep();
        Some(id)
    }

    /// A voice note recorded or picked on the phone. Too big or empty: refused here (the laptop would refuse it).
    pub fn add_voice(&mut self, name: &str, bytes: &[u8], now: u64) -> Result<String, &'static str> {
        if bytes.is_empty() { return Err("empty"); }
        if bytes.len() > MAX_VOICE { return Err("too_big"); }
        let id = new_id(now);
        let name = safe_name(name);
        let ext = Path::new(&name).extension().and_then(|e| e.to_str()).unwrap_or("m4a").to_lowercase();
        let file = self.dir.join("voice").join(format!("{id}.{ext}"));
        write_atomic(&file, bytes).map_err(|_| "not_saved")?;
        self.queue.add(&id, Kind::Voice, &name, bytes.len() as u64, now);
        self.mine.voices.push(Voice { id: id.clone(), name, file: file.to_string_lossy().into(), bytes: bytes.len() as u64, made_ms: now, state: "waiting".into(), ..Default::default() });
        self.keep();
        Ok(id)
    }

    /// The next thing to send now (the oldest waiting item whose wait is over), with the request's body.
    pub fn next_send(&self, now: u64) -> Option<(String, Value)> {
        let it = self.queue.next(now)?;
        let body = match it.kind {
            Kind::Question => {
                let a = self.mine.asks.iter().find(|a| a.id == it.id)?;
                let mut b = json!({ "t": "ask", "id": a.id, "text": a.text });
                if let Some(c) = &a.chat { b["chat"] = json!(c); }
                b
            }
            Kind::Voice => {
                use base64::Engine;
                let v = self.mine.voices.iter().find(|v| v.id == it.id)?;
                let data = std::fs::read(&v.file).ok()?;
                json!({ "t": "voice", "id": v.id, "name": v.name, "data": base64::engine::general_purpose::STANDARD.encode(data) })
            }
            Kind::Photo => return None, // photos come next (U6)
        };
        Some((it.id.clone(), body))
    }

    /// The laptop's reply to `next_send`'s request (Err: no line / the line dropped).
    pub fn on_reply(&mut self, id: &str, reply: Result<Vec<Value>, String>, now: u64) {
        let Some(kind) = self.queue.items.iter().find(|i| i.id == id).map(|i| i.kind) else { return };
        let parts = match reply {
            Ok(p) => p,
            Err(_) => { self.queue.failed(id, now); return self.keep(); }
        };
        let err = parts.iter().rev().find_map(|p| p.get("error").and_then(|e| e.as_str()).map(str::to_string));
        match kind {
            Kind::Question => {
                let done = parts.iter().rev().find(|p| p.get("done").and_then(|d| d.as_bool()) == Some(true));
                let a = self.mine.asks.iter_mut().find(|a| a.id == id);
                match (done, a) {
                    (Some(d), Some(a)) => {
                        let answer = d["answer"].as_str().unwrap_or_default().to_string();
                        if let Some(c) = d["chat"].as_str() { a.chat = Some(c.into()); }
                        a.answer = Some(answer.clone());
                        self.queue.done(id, &answer);
                        // the saved copy shows it too, until the next sync brings the laptop's own copy
                        if let Some(c) = a.chat.clone() { let (q, t) = (a.text.clone(), a.made_ms); add_turns(&mut self.saved, &c, &q, &answer, t); }
                    }
                    (None, Some(a)) if err.as_deref() == Some("not_found") => {
                        // the chat was removed on the laptop: ask again as a new chat
                        a.chat = None;
                        self.queue.failed(id, now);
                    }
                    (None, Some(a)) if err.as_deref() == Some("bad") => {
                        a.error = Some("bad".into());
                        self.queue.done(id, "");
                    }
                    _ => self.queue.failed(id, now), // busy, not ready, cut short: try again later
                }
            }
            Kind::Voice => {
                // the laptop answers {"voice": its Transcriber id} (phone_app.rs)
                let rec = parts.iter().rev().find_map(|p| p.get("voice").and_then(|r| r.as_str()).map(str::to_string));
                let Some(v) = self.mine.voices.iter_mut().find(|v| v.id == id) else { return };
                match (rec, err.as_deref()) {
                    (Some(r), _) => { v.rec = Some(r); v.state = "sent".into(); self.queue.sent(id); }
                    (None, Some(e @ ("empty" | "too_big" | "bad" | "not_sound"))) => {
                        v.state = "failed".into(); v.error = e.into(); self.queue.done(id, "");
                    }
                    _ => self.queue.failed(id, now),
                }
            }
            Kind::Photo => {}
        }
        self.keep();
    }

    /// Voice notes the laptop has and is writing: ask how far each one is.
    pub fn polls(&self) -> Vec<(String, Value)> {
        self.mine.voices.iter()
            .filter(|v| matches!(v.state.as_str(), "sent" | "reading"))
            .filter_map(|v| Some((v.id.clone(), json!({ "t": "result", "voice": v.rec.clone()? }))))
            .collect()
    }

    pub fn on_poll(&mut self, id: &str, reply: Result<Vec<Value>, String>, now: u64) {
        let Ok(parts) = reply else { return };
        let Some(last) = parts.last() else { return };
        // {"result": {state, error, lines}} or {"error": …}
        let p = last.get("result").unwrap_or(last);
        let Some(v) = self.mine.voices.iter_mut().find(|v| v.id == id) else { return };
        match p.get("state").and_then(|s| s.as_str()) {
            Some("done") => {
                v.lines = p["lines"].as_array().cloned().unwrap_or_default();
                v.state = "done".into();
                let text = v.lines.iter().filter_map(|l| l["text"].as_str()).collect::<Vec<_>>().join("\n");
                self.queue.done(id, &text);
            }
            Some("failed") => {
                v.state = "failed".into();
                v.error = p["error"].as_str().unwrap_or("failed").into();
                self.queue.done(id, "");
            }
            Some(_) => v.state = "reading".into(),
            None if p.get("error").and_then(|e| e.as_str()) == Some("not_found") => {
                // removed on the laptop: send the file again (a new id, so the laptop takes it)
                let new = new_id(now);
                self.queue.items.retain(|i| i.id != id);
                self.queue.add(&new, Kind::Voice, &v.name.clone(), v.bytes, v.made_ms);
                v.id = new; v.rec = None; v.state = "waiting".into();
            }
            None => {}
        }
        self.keep();
    }

    /// What `sync` asks for: the libraries ticked on the phone, or (never ticked here) the laptop's own ticks
    /// from Settings → Phone link.
    pub fn sync_body(&self) -> Value {
        if self.mine.chose { json!({ "t": "sync", "libs": self.mine.keep.iter().map(|k| &k.name).collect::<Vec<_>>() }) } else { json!({ "t": "sync" }) }
    }

    /// The laptop's offline copy (`sync` → {"saved": {chats, libs}, "libraries": [names]}): the saved copy is
    /// replaced by the laptop's (it holds both sides' turns); questions not answered yet stay on the phone.
    /// Too big for one reply: the old copy stays.
    pub fn on_sync(&mut self, reply: Vec<Value>, now: u64) -> bool {
        let Some(p) = reply.iter().rev().find(|p| p.get("saved").is_some()) else { return false };
        let Ok(saved) = serde_json::from_value::<Saved>(p["saved"].clone()) else { return false };
        self.saved.chats = saved.chats;
        self.saved.updated_ms = now;
        // libraries that came complete replace the old copy; a kept one that didn't come (removed on the
        // laptop, or not readable now) stays as it was
        for l in saved.libs {
            self.saved.libs.retain(|x| x.name != l.name);
            if !self.mine.keep.iter().any(|k| k.name == l.name) {
                if self.mine.chose { continue; }
                self.mine.keep.push(LibCopy { id: l.name.clone(), name: l.name.clone(), next: None, total: 0 });
            }
            if let Some(k) = self.mine.keep.iter_mut().find(|k| k.name == l.name) { k.total = l.passages.len() as u64; k.next = None; }
            self.saved.libs.push(l);
        }
        *self.index.get_mut().unwrap_or_else(|e| e.into_inner()) = None;
        self.mine.libs_there = p["libraries"].as_array().into_iter().flatten().filter_map(|n| n.as_str()).map(|n| (n.to_string(), n.to_string())).collect();
        self.mine.last_sync_ms = now;
        self.keep();
        true
    }

    /// Keep a library on the phone (U5); it comes whole with the next `sync`. `id` is the library's name.
    pub fn keep_lib(&mut self, id: &str) -> bool {
        if !self.mine.libs_there.iter().any(|(i, _)| i == id) { return false; }
        if !self.mine.keep.iter().any(|k| k.id == id) {
            self.mine.keep.push(LibCopy { id: id.into(), name: id.into(), next: Some(0), total: 0 });
        }
        self.mine.chose = true;
        self.mine.last_sync_ms = 0; // ask for it at the next round
        self.keep();
        true
    }

    pub fn drop_lib(&mut self, id: &str) {
        self.saved.libs.retain(|l| l.name != id);
        *self.index.get_mut().unwrap_or_else(|e| e.into_inner()) = None;
        self.mine.keep.retain(|k| k.id != id);
        self.mine.chose = true;
        self.keep();
    }

    /// Chats for the list: the laptop's copy, plus new chats whose first question is still waiting.
    pub fn chats(&self) -> Vec<Value> {
        let mut out: Vec<Value> = self.saved.chats.iter().map(|c| json!({ "id": c.id, "title": c.title, "updated_ms": c.updated_ms })).collect();
        for a in self.mine.asks.iter().filter(|a| a.chat.is_none() && a.answer.is_none() && a.error.is_none()) {
            out.push(json!({ "id": a.id, "title": a.text.chars().take(40).collect::<String>(), "updated_ms": a.made_ms, "waiting": true }));
        }
        out.sort_by_key(|c| std::cmp::Reverse(c["updated_ms"].as_u64()));
        out
    }

    /// One chat's turns, with the questions still waiting at the end.
    pub fn chat(&self, id: &str) -> Vec<Value> {
        let mut out: Vec<Value> = self.saved.chats.iter().find(|c| c.id == id).map(|c| c.turns.iter().map(|t| json!({ "who": t.who, "text": t.text })).collect()).unwrap_or_default();
        for a in self.mine.asks.iter().filter(|a| (a.chat.as_deref() == Some(id) || a.id == id) && a.answer.is_none()) {
            out.push(json!({ "who": "you", "text": a.text, "waiting": a.error.is_none(), "error": a.error }));
        }
        out
    }

    pub fn search(&self, q: &str, lib: Option<&str>) -> Vec<Hit> {
        let mut idx = self.index.lock().unwrap_or_else(|e| e.into_inner());
        offline::search_in(&self.saved, idx.get_or_insert_with(|| offline::Index::new(&self.saved)), q, lib, 20)
    }

    /// "Waiting to send · 3" and "2 voice notes written · 1 answer ready" (U7).
    pub fn waiting(&self) -> usize { self.queue.open() }
    pub fn tell(&mut self) -> Option<String> { let t = self.queue.tell(); if t.is_some() { self.keep(); } t }
    pub fn state_of(&self, id: &str) -> Option<State> { self.queue.items.iter().find(|i| i.id == id).map(|i| i.state) }
}

/// Put an answered question into the saved copy of its chat (so it shows with no line, before the next sync).
fn add_turns(saved: &mut Saved, chat: &str, q: &str, answer: &str, now: u64) {
    let c = match saved.chats.iter_mut().find(|c| c.id == chat) {
        Some(c) => c,
        None => { saved.chats.push(SavedChat { id: chat.into(), title: q.chars().take(40).collect(), updated_ms: now, turns: vec![] }); saved.chats.last_mut().unwrap() }
    };
    c.turns.push(offline::Turn { who: "you".into(), text: q.into() });
    c.turns.push(offline::Turn { who: "app".into(), text: answer.into() });
    c.updated_ms = c.updated_ms.max(now);
}

/// One round with the laptop: sync (every `sync_every_ms`), send what waits (oldest first), ask how far voice
/// notes are, fetch the next piece of kept libraries. `send` is the real link (or a test's fake laptop).
/// Returns whether the laptop answered at all (`Quiet` when nothing was sent).
pub async fn pump<F, Fut>(core: &std::sync::Mutex<PhoneCore>, now: u64, sync_every_ms: u64, send: F) -> Line
where
    F: Fn(Value) -> Fut,
    Fut: std::future::Future<Output = Result<Vec<Value>, String>>,
{
    let due_sync = { let c = core.lock().unwrap(); now.saturating_sub(c.mine.last_sync_ms) >= sync_every_ms || c.mine.last_sync_ms == 0 };
    let mut line = Line::NoLine;
    let mut tried = due_sync;
    if due_sync {
        let body = core.lock().unwrap().sync_body();
        if let Ok(r) = send(body).await { line = Line::Connected; core.lock().unwrap().on_sync(r, now); }
    }
    // a line again: everything waiting may go now
    if line == Line::Connected { core.lock().unwrap().queue.online(now); }
    let mut sent = 0;
    loop {
        let next = core.lock().unwrap().next_send(now);
        let Some((id, body)) = next else { break };
        tried = true;
        let r = send(body).await;
        if r.is_ok() { line = Line::Connected; }
        let failed = r.is_err();
        core.lock().unwrap().on_reply(&id, r, now);
        sent += 1;
        if failed || sent > 50 { break; } // no line: the rest waits for the next round
    }
    if line == Line::Connected || !due_sync {
        let polls = core.lock().unwrap().polls();
        for (id, body) in polls {
            tried = true;
            let r = send(body).await;
            if r.is_ok() { line = Line::Connected; }
            core.lock().unwrap().on_poll(&id, r, now);
        }
    }
    if tried { line } else { Line::Quiet }
}
