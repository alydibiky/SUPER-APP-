//! Memory (FULL_PLAN §6): what the app remembers about Ali's prices, clients, companies, people and
//! preferences. Kept only on this laptop, in one file, and Ali can see, edit and delete everything.
//! The Memory screen (M-U3) and the chat's asks (M-U2 prices, M-U4 forget) sit on this store.
//!
//! Exact parts by code:
//! - one JSON file, written to `memory.json.tmp` then renamed, the previous copy kept as `memory.json.bak`;
//! - a delete moves the fact to a trash list (Undo), and "empty trash" is a separate, asked step;
//! - the same fact twice (Arabic spelling variants and spaces ignored) is kept once;
//! - text that looks like a password, a key or a bank card number is refused (never stored);
//! - `is_price` tells the screen a fact holds money (M4 suggests asking first for those);
//! - `forget` only *finds* the facts about something; the screen shows them and asks before deleting.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use superapp_engine::jobs::clean;

pub const GROUPS: &[&str] = &["prices", "clients", "companies", "people", "preferences", "other"];
pub const MAX_TEXT: usize = 1000;
pub const MAX_FACTS: usize = 5000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub id: u64,
    pub group: String,
    pub text: String,
    /// "chat" (the app noticed it) or "ali" (he typed it on the Memory screen).
    pub source: String,
    pub created_ms: u64,
    pub updated_ms: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryFile {
    pub version: u32,
    pub next_id: u64,
    pub facts: Vec<Fact>,
    /// Deleted facts, newest last: Undo puts one back.
    pub trash: Vec<Fact>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MemError {
    Empty,
    TooLong(usize),
    BadGroup(String),
    /// Looks like a password, a key or a card number: never stored.
    Secret(&'static str),
    Full,
    NotFound,
    /// The same fact (spelling variants and spaces ignored) is already saved.
    Same,
    Unreadable(String),
    Disk(String),
}

/// What the Memory screen shows (M-U3): the facts that match, the trash (newest first), how many in all.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct MemoryView { pub facts: Vec<Fact>, pub trash: Vec<Fact>, pub total: usize }

/// What `add` did.
#[derive(Debug, PartialEq, Eq)]
pub enum Added { New(u64), Already(u64) }

pub struct MemoryStore { path: PathBuf }

/// One change at a time across the whole app: the laptop's chat and the phone's chat share this file, and each change
/// reads, changes and saves it; two at once would lose one of them.
static WRITE: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn write_lock() -> std::sync::MutexGuard<'static, ()> { WRITE.lock().unwrap_or_else(|e| e.into_inner()) }

/// Luhn check for card numbers (13–19 digits, spaces/dashes allowed).
fn card_like(text: &str) -> bool {
    let t: String = text.chars().map(|c| match c {
        '\u{0660}'..='\u{0669}' => char::from_u32('0' as u32 + (c as u32 - 0x0660)).unwrap(),
        '\u{06F0}'..='\u{06F9}' => char::from_u32('0' as u32 + (c as u32 - 0x06F0)).unwrap(),
        c => c,
    }).collect();
    let luhn = |d: &str| {
        if !(13..=19).contains(&d.len()) { return false; }
        let sum: u32 = d.bytes().rev().enumerate().map(|(i, b)| { let mut v = (b - b'0') as u32; if i % 2 == 1 { v *= 2; if v > 9 { v -= 9; } } v }).sum();
        sum.is_multiple_of(10)
    };
    // groups of digits joined by spaces or dashes ("4111 1111 1111 1111"); a card may sit next to other numbers
    // ("INV 291 4111 1111 1111 1111 61"), so every run of neighbouring groups is checked, not only the whole line
    let mut groups: Vec<String> = vec![];
    let mut cur = String::new();
    let flush = |groups: &mut Vec<String>| -> bool {
        for i in 0..groups.len() {
            let mut d = String::new();
            for g in &groups[i..] { d.push_str(g); if d.len() > 19 { break; } if luhn(&d) { return true; } }
        }
        groups.clear();
        false
    };
    for c in t.chars().chain(std::iter::once('x')) {
        if c.is_ascii_digit() { cur.push(c); continue; }
        if !cur.is_empty() { groups.push(std::mem::take(&mut cur)); }
        if (c == ' ' || c == '-') && !groups.is_empty() { continue; }
        if flush(&mut groups) { return true; }
    }
    false
}

/// " word word … " (cleaned, single spaces, padded) so phrases match only as whole words.
fn padded(text: &str) -> String {
    let c = clean(text);
    format!(" {} ", c.split(|ch: char| !ch.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "))
}

fn has_phrase(pad: &str, phrase: &str) -> bool { let p = padded(phrase); !p.trim().is_empty() && pad.contains(&p) }

/// Refuse what must never be remembered. Returns the kind found.
pub fn secret_kind(text: &str) -> Option<&'static str> {
    let pad = padded(text);
    const WORDS: &[&str] = &["password", "passwords", "passwd", "pass word", "pin", "pin code", "otp", "cvv", "cvc", "api key", "secret key", "access token", "token",
        "كلمة السر", "كلمة المرور", "الباسورد", "باسورد", "الرقم السري", "رقم سري", "كود التحقق", "الرمز السري"];
    if WORDS.iter().any(|w| has_phrase(&pad, w)) { return Some("password"); }
    // long key-looking strings: 24+ letters/digits in one word with both letters and digits
    if text.split_whitespace().any(|w| w.len() >= 24 && w.chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c)) && w.chars().any(|c| c.is_ascii_digit()) && w.chars().any(|c| c.is_ascii_alphabetic())) { return Some("key"); }
    if card_like(text) { return Some("card"); }
    None
}

/// A fact holds money: a number and a currency (code, name, or $ € £) in the same text.
pub fn is_price(text: &str) -> bool {
    let c = clean(text);
    if !c.chars().any(|ch| ch.is_ascii_digit()) { return false; }
    if c.contains(['$', '€', '£']) { return true; }
    let pad = padded(text);
    superapp_tools::money::CURRENCIES.iter().any(|cur| has_phrase(&pad, cur.code) || cur.words.iter().any(|w| w.chars().any(char::is_alphabetic) && has_phrase(&pad, w)))
}

/// The same fact (Arabic spelling variants and spaces ignored): what `add` keeps once.
pub fn same_fact(a: &str, b: &str) -> bool { same(a, b) }

fn same(a: &str, b: &str) -> bool { clean(a).split_whitespace().collect::<Vec<_>>() == clean(b).split_whitespace().collect::<Vec<_>>() }

impl MemoryStore {
    pub fn new(path: PathBuf) -> Self { Self { path } }

    pub fn load(&self) -> Result<MemoryFile, MemError> {
        match std::fs::read(&self.path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(MemoryFile { version: 1, next_id: 1, ..Default::default() }),
            Err(e) => Err(MemError::Disk(e.to_string())),
            Ok(b) => {
                let m: MemoryFile = serde_json::from_slice(&b).map_err(|e| MemError::Unreadable(e.to_string()))?;
                // a hand-edited file is checked whole: unique ids below next_id, known groups
                let mut ids: Vec<u64> = m.facts.iter().chain(&m.trash).map(|f| f.id).collect();
                ids.sort_unstable();
                if ids.windows(2).any(|w| w[0] == w[1]) || ids.last().is_some_and(|&l| l >= m.next_id) || m.facts.iter().any(|f| !GROUPS.contains(&f.group.as_str())) {
                    return Err(MemError::Unreadable("memory file is not consistent".into()));
                }
                Ok(m)
            }
        }
    }

    fn save(&self, m: &MemoryFile) -> Result<(), MemError> {
        let d = |e: std::io::Error| MemError::Disk(e.to_string());
        if let Some(dir) = self.path.parent() { std::fs::create_dir_all(dir).map_err(d)?; }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(m).map_err(|e| MemError::Disk(e.to_string()))?).map_err(d)?;
        if self.path.exists() { std::fs::copy(&self.path, self.path.with_extension("json.bak")).map_err(d)?; }
        std::fs::rename(&tmp, &self.path).map_err(|e| { let _ = std::fs::remove_file(&tmp); MemError::Disk(e.to_string()) })
    }

    fn checked(group: &str, text: &str) -> Result<String, MemError> {
        let t = text.trim();
        if t.is_empty() { return Err(MemError::Empty); }
        let n = t.chars().count();
        if n > MAX_TEXT { return Err(MemError::TooLong(n)); }
        if !GROUPS.contains(&group) { return Err(MemError::BadGroup(group.into())); }
        if let Some(k) = secret_kind(t) { return Err(MemError::Secret(k)); }
        Ok(t.to_string())
    }

    pub fn add(&self, group: &str, text: &str, source: &str, now_ms: u64) -> Result<Added, MemError> {
        let _one = write_lock();
        let t = Self::checked(group, text)?;
        let mut m = self.load()?;
        if let Some(f) = m.facts.iter().find(|f| same(&f.text, &t)) { return Ok(Added::Already(f.id)); }
        if m.facts.len() >= MAX_FACTS { return Err(MemError::Full); }
        let id = m.next_id;
        m.next_id += 1;
        m.facts.push(Fact { id, group: group.into(), text: t, source: if source == "ali" { "ali".into() } else { "chat".into() }, created_ms: now_ms, updated_ms: now_ms });
        self.save(&m)?;
        Ok(Added::New(id))
    }

    pub fn edit(&self, id: u64, group: &str, text: &str, now_ms: u64) -> Result<(), MemError> {
        let _one = write_lock();
        let t = Self::checked(group, text)?;
        let mut m = self.load()?;
        if m.facts.iter().any(|f| f.id != id && same(&f.text, &t)) { return Err(MemError::Same); }
        let f = m.facts.iter_mut().find(|f| f.id == id).ok_or(MemError::NotFound)?;
        f.group = group.into();
        f.text = t;
        f.updated_ms = now_ms;
        self.save(&m)
    }

    /// Delete = move to trash (Undo with `restore`).
    pub fn delete(&self, ids: &[u64]) -> Result<usize, MemError> {
        let _one = write_lock();
        let mut m = self.load()?;
        let (gone, keep): (Vec<Fact>, Vec<Fact>) = m.facts.into_iter().partition(|f| ids.contains(&f.id));
        if gone.is_empty() { return Err(MemError::NotFound); }
        let n = gone.len();
        m.facts = keep;
        m.trash.extend(gone);
        self.save(&m)?;
        Ok(n)
    }

    pub fn restore(&self, id: u64) -> Result<(), MemError> {
        let _one = write_lock();
        let mut m = self.load()?;
        let p = m.trash.iter().position(|f| f.id == id).ok_or(MemError::NotFound)?;
        let f = m.trash.remove(p);
        if !m.facts.iter().any(|x| same(&x.text, &f.text)) { m.facts.push(f); }
        m.facts.sort_by_key(|f| f.id);
        self.save(&m)
    }

    /// Empty the trash for good (the screen asks first). Returns how many were removed.
    pub fn empty_trash(&self) -> Result<usize, MemError> {
        let _one = write_lock();
        let mut m = self.load()?;
        let n = m.trash.len();
        m.trash.clear();
        self.save(&m)?;
        Ok(n)
    }

    /// The Memory screen's list (M-U3).
    pub fn view(&self, query: &str) -> Result<MemoryView, MemError> {
        let m = self.load()?;
        let facts = self.search(query)?;
        Ok(MemoryView { facts, trash: m.trash.into_iter().rev().collect(), total: m.facts.len() })
    }

    /// Facts whose text has every word of `query` (Arabic spelling variants match), newest first.
    /// Empty query = all. Also used by "forget everything about X": the screen lists these and asks.
    pub fn search(&self, query: &str) -> Result<Vec<Fact>, MemError> {
        let words: Vec<String> = clean(query).split_whitespace().map(str::to_string).collect();
        let mut out: Vec<Fact> = self.load()?.facts.into_iter().filter(|f| { let h = clean(&f.text); words.iter().all(|w| h.contains(w.as_str())) }).collect();
        out.sort_by(|a, b| b.updated_ms.cmp(&a.updated_ms).then(b.id.cmp(&a.id)));
        Ok(out)
    }
}

impl MemError {
    /// A short code for the screen (memText.ts `memError`).
    pub fn code(&self) -> String {
        match self {
            MemError::Empty => "empty".into(),
            MemError::TooLong(_) => "long".into(),
            MemError::BadGroup(_) => "group".into(),
            MemError::Secret(k) => format!("secret:{k}"),
            MemError::Full => "full".into(),
            MemError::NotFound => "not_found".into(),
            MemError::Same => "same".into(),
            MemError::Unreadable(_) | MemError::Disk(_) => "disk".into(),
        }
    }
}
