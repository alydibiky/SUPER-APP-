//! The phone's waiting list (Ali's Q4 / U7, OK 2026-12-08): with no signal, questions, voice notes and photos wait
//! on the phone. Each goes waiting → sent → done, and the phone says when transcripts and answers are back.
//!
//! Rules:
//! - first in, first out: items are sent in the order Ali made them;
//! - a failed send goes back to waiting and is tried again later (5 s, 10 s, 20 s … at most 5 minutes);
//! - every item has its own id, so if the line drops after the laptop got it, sending it again does not make the
//!   laptop do the work twice (the laptop answers "already have it" with the same result);
//! - an item never goes backwards once done.

use serde::{Deserialize, Serialize};

pub const FIRST_WAIT_MS: u64 = 5_000;
pub const MAX_WAIT_MS: u64 = 5 * 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind { Question, Voice, Photo, File }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State { Waiting, Sent, Done }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub kind: Kind,
    /// What the list shows: the question's words, the voice note's name and length, "6 site photos".
    pub label: String,
    pub bytes: u64,
    pub made_ms: u64,
    pub state: State,
    pub tries: u32,
    pub next_ms: u64,
    /// The answer or transcript, once done.
    pub result: Option<String>,
    /// Shown in the "it's back" message once, then marked told.
    pub told: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Queue { pub items: Vec<Item> }

impl Queue {
    pub fn add(&mut self, id: &str, kind: Kind, label: &str, bytes: u64, now: u64) {
        if self.items.iter().any(|i| i.id == id) { return; }
        self.items.push(Item { id: id.into(), kind, label: label.into(), bytes, made_ms: now, state: State::Waiting, tries: 0, next_ms: now, result: None, told: false });
    }
    /// The next item to send now: the oldest waiting one whose wait is over.
    pub fn next(&self, now: u64) -> Option<&Item> {
        self.items.iter().filter(|i| i.state == State::Waiting && i.next_ms <= now).min_by_key(|i| (i.made_ms, i.id.clone()))
    }
    /// The laptop has it (it said "got it").
    pub fn sent(&mut self, id: &str) {
        if let Some(i) = self.items.iter_mut().find(|i| i.id == id) { if i.state == State::Waiting { i.state = State::Sent; } }
    }
    /// The send failed (no signal, line dropped): wait longer each time, then try again.
    pub fn failed(&mut self, id: &str, now: u64) {
        if let Some(i) = self.items.iter_mut().find(|i| i.id == id) {
            if i.state == State::Done { return; }
            i.state = State::Waiting;
            i.tries += 1;
            i.next_ms = now + wait_ms(i.tries);
        }
    }
    /// The answer or transcript is back. Done stays done (a second copy changes nothing).
    pub fn done(&mut self, id: &str, result: &str) {
        if let Some(i) = self.items.iter_mut().find(|i| i.id == id) {
            if i.state != State::Done { i.state = State::Done; i.result = Some(result.into()); }
        }
    }
    /// The line is back: everything waiting may be tried at once.
    /// The line is back: everything waiting may go now. True when anything changed (the caller saves it).
    pub fn online(&mut self, now: u64) -> bool {
        let mut changed = false;
        for i in self.items.iter_mut().filter(|i| i.state == State::Waiting && i.next_ms > now) { i.next_ms = now; changed = true; }
        changed
    }
    /// "3 voice notes written · 1 answer ready" for the items done and not yet told; marks them told.
    pub fn tell(&mut self) -> Option<String> {
        let mut v = 0; let mut q = 0; let mut p = 0; let mut f = 0;
        for i in self.items.iter_mut().filter(|i| i.state == State::Done && !i.told) {
            i.told = true;
            match i.kind { Kind::Voice => v += 1, Kind::Question => q += 1, Kind::Photo => p += 1, Kind::File => f += 1 }
        }
        let mut parts = vec![];
        if v > 0 { parts.push(format!("{v} voice note{} written", if v == 1 { "" } else { "s" })); }
        if q > 0 { parts.push(format!("{q} answer{} ready", if q == 1 { "" } else { "s" })); }
        if p > 0 { parts.push(format!("{p} photo{} saved", if p == 1 { "" } else { "s" })); }
        if f > 0 { parts.push(format!("{f} file{} sent", if f == 1 { "" } else { "s" })); }
        (!parts.is_empty()).then(|| parts.join(" · "))
    }
    /// "Waiting to send · 5 items" (waiting + sent but not done).
    pub fn open(&self) -> usize { self.items.iter().filter(|i| i.state != State::Done).count() }
    pub fn to_json(&self) -> String { serde_json::to_string(self).unwrap() }
    /// A damaged file loses nothing silently: the caller keeps the old file aside when this returns Err.
    pub fn from_json(s: &str) -> Result<Queue, String> { serde_json::from_str(s).map_err(|e| e.to_string()) }
}

/// 5 s, 10 s, 20 s, … at most 5 minutes.
pub fn wait_ms(tries: u32) -> u64 {
    FIRST_WAIT_MS.saturating_mul(1u64 << tries.saturating_sub(1).min(20)).min(MAX_WAIT_MS)
}

/// The laptop's side of "never twice": the ids it has already taken, with their results once ready.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen { pub ids: Vec<(String, Option<String>)> }

impl Seen {
    /// True when this id is new (do the work); false when it was taken before (answer from `result`).
    pub fn take(&mut self, id: &str) -> bool {
        if self.ids.iter().any(|(x, _)| x == id) { return false; }
        self.ids.push((id.into(), None));
        if self.ids.len() > 5_000 { self.ids.remove(0); }
        true
    }
    pub fn finish(&mut self, id: &str, result: &str) {
        if let Some(x) = self.ids.iter_mut().find(|(x, _)| x == id) { x.1 = Some(result.into()); }
    }
    pub fn result(&self, id: &str) -> Option<&str> {
        self.ids.iter().find(|(x, _)| x == id).and_then(|(_, r)| r.as_deref())
    }
}
