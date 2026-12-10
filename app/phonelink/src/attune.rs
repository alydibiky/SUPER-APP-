//! The Attune link's message format and its waiting list on the phone (Ali's W3 + H1 + P1 + A3, OK'd lines
//! AT-U1…AT-U6, 2026-12-09). Spec: docs/ATTUNE_LINK.md. Attune itself is not changed now; this is the Super App side.
//!
//! - Attune reaches the laptop only over the paired, encrypted phone link, on its own channel `ATTUNE_ALPN`
//!   (AT-U2). A phone that isn't paired gets nothing.
//! - Every message is `{"v":1,"kind":"task|budget|receipt|ask_model","id","made","body","approved_by":"rule|ali"}`.
//! - Laptop off (AT-U5): items wait on the phone (`Waiting`) and go once each, oldest first, when it is back; the
//!   laptop remembers the ids it has done (`Seen`), so a copy sent again after a dropped line is not done twice.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// The Attune channel: its own name in the handshake, next to the phone's `superapp/phone/1`.
pub const ATTUNE_ALPN: &[u8] = b"superapp/attune/1";
/// The only version there is now. A message of another version is refused, never guessed.
pub const VERSION: u32 = 1;
pub const ID_MAX: usize = 80;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Kind { Task, Budget, Receipt, AskModel }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovedBy { Rule, Ali }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Msg {
    pub v: u32,
    pub kind: Kind,
    pub id: String,
    /// when it was made, ms since 1970 (oldest first uses it)
    pub made: u64,
    pub body: Value,
    /// who let it go: a rule (tasks) or Ali's press (every budget and receipt). None only for ask_model from Attune.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_by: Option<ApprovedBy>,
}

/// Why a message is refused.
pub fn check(m: &Msg) -> Result<(), &'static str> {
    if m.v != VERSION { return Err("version"); }
    if m.id.is_empty() || m.id.len() > ID_MAX || !m.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') { return Err("bad_id"); }
    let s = |k: &str| m.body.get(k).and_then(|v| v.as_str()).map(str::trim).unwrap_or("");
    match m.kind {
        Kind::Task => if s("title").is_empty() { return Err("no_title") },
        Kind::Receipt => if s("label").is_empty() || s("amount").is_empty() || s("budget").is_empty() { return Err("bad_receipt") },
        Kind::Budget => for k in ["name", "total", "spent_before", "spent_now", "left"] { if s(k).is_empty() { return Err("bad_budget"); } },
        Kind::AskModel => if s("question").is_empty() { return Err("no_question") },
    }
    // A3: money never goes by a rule
    if matches!(m.kind, Kind::Budget | Kind::Receipt) && m.approved_by != Some(ApprovedBy::Ali) { return Err("money_needs_ali"); }
    if m.kind == Kind::Task && m.approved_by.is_none() { return Err("not_approved"); }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State { Waiting, Sent }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item { pub msg: Msg, pub state: State, pub tries: u32 }

/// What waits on the phone while the laptop is off (AT-U5). Oldest first; each id once.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Waiting { pub items: Vec<Item> }

impl Waiting {
    /// false: refused (bad message) or already in the list (the same id twice is one item)
    pub fn add(&mut self, m: Msg) -> bool {
        if check_from_attune(&m).is_err() || self.items.iter().any(|i| i.msg.id == m.id) { return false; }
        self.items.push(Item { msg: m, state: State::Waiting, tries: 0 });
        true
    }
    /// The next to send: the oldest waiting one (by made; two made in the same ms go in the order they were added).
    pub fn next(&self) -> Option<&Msg> {
        self.items.iter().enumerate().filter(|(_, i)| i.state == State::Waiting).min_by_key(|(k, i)| (i.msg.made, *k)).map(|(_, i)| &i.msg)
    }
    /// The laptop said it has it: never sent again.
    pub fn sent(&mut self, id: &str) { if let Some(i) = self.items.iter_mut().find(|i| i.msg.id == id) { i.state = State::Sent; } }
    /// The line dropped before the laptop answered: it stays waiting, tried again later.
    pub fn failed(&mut self, id: &str) { if let Some(i) = self.items.iter_mut().find(|i| i.msg.id == id && i.state == State::Waiting) { i.tries += 1; } }
    pub fn left(&self) -> usize { self.items.iter().filter(|i| i.state == State::Waiting).count() }
}

/// What Attune may send to the laptop: questions for the laptop's model, and tasks Ali made in Attune.
pub fn check_from_attune(m: &Msg) -> Result<(), &'static str> {
    match m.kind {
        Kind::AskModel => { let mut x = m.clone(); x.approved_by = None; check(&x) }
        Kind::Task => check(m),
        _ => Err("not_from_attune"),
    }
}

/// The ids the laptop has already done (AT-U5): a copy that comes again is answered "already have it".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Seen { pub ids: BTreeSet<String> }
impl Seen {
    /// true the first time only
    pub fn take(&mut self, id: &str) -> bool { self.ids.insert(id.to_string()) }
}
