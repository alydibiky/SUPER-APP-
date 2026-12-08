//! Web search inside a chat turn (docs/WEB_SEARCH.md: U1–U7, Ali's pick P1).
//!
//! - `decide` (pure, < 1 ms): answer from the laptop, search, or ask Ali first. Off (the start) → ask
//!   every time (A). On → search by itself (B), except when the words hold private things → ask with
//!   a version without them (C). No key → the card says how to add one.
//! - `run`: ask Brave with ONLY the approved words, read up to 3 pages, build the sources note.
//! - `SettingsStore`: the On/Off switch and Ali's own key, in a file in the app's folder on this laptop.
//!   The key is never shown back in full, never logged, never sent anywhere but Brave.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use superapp_engine::web::{needs_web, private_parts, without_private, PrivateKind, WebReason};
use superapp_engine::websearch::{self, Hit, SearchError, PAGES};

/// What Ali chose on the ask card, sent back with his message.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WebChoice {
    /// Search with exactly these words (the ones the card showed, or the version without private things).
    Search { query: String },
    /// "Answer without internet".
    NoWeb,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// No internet needed (or Ali said no): the model answers from the laptop.
    Local,
    /// Search now with these words. `reason`: why (shown on the "Searching…" line).
    Search { query: String, reason: &'static str },
    /// Ask Ali first. `clean`: the words without private things (screen C), if any were found.
    Ask { reason: &'static str, query: String, clean: Option<String>, private: Vec<&'static str>, no_key: bool },
}

pub fn reason_code(r: WebReason) -> &'static str {
    match r {
        WebReason::Asked => "asked", WebReason::Link => "link", WebReason::Rate => "rate", WebReason::PriceNow => "price_now",
        WebReason::News => "news", WebReason::Weather => "weather", WebReason::Results => "results", WebReason::Latest => "latest",
    }
}

fn kind_code(k: PrivateKind) -> &'static str {
    match k { PrivateKind::Phone => "phone", PrivateKind::Money => "money", PrivateKind::Email => "email", PrivateKind::NationalId => "national_id", PrivateKind::Name => "name" }
}

/// The search words for a message: one line, spaces tidied (Ali's text itself is never changed).
pub fn words_of(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Search, ask, or answer from the laptop. Code decides; nothing is sent here.
pub fn decide(text: &str, choice: Option<&WebChoice>, s: &WebSettings, names: &[String]) -> Step {
    let has_key = !s.key.trim().is_empty();
    match choice {
        Some(WebChoice::NoWeb) => return Step::Local,
        Some(WebChoice::Search { query }) if !words_of(query).is_empty() => {
            // Ali saw these exact words and said yes.
            if has_key { return Step::Search { query: words_of(query), reason: "chosen" }; }
            return Step::Ask { reason: "chosen", query: words_of(query), clean: None, private: vec![], no_key: true };
        }
        _ => {}
    }
    let Some(r) = needs_web(text) else { return Step::Local };
    let reason = reason_code(r);
    let query = words_of(text);
    let parts = private_parts(text, names);
    let mut private: Vec<&'static str> = parts.iter().map(|p| kind_code(p.kind)).collect();
    private.dedup();
    private.sort();
    private.dedup();
    let clean = (!parts.is_empty()).then(|| words_of(&without_private(text, &parts)));
    if !has_key || !s.auto || !parts.is_empty() {
        return Step::Ask { reason, query, clean, private, no_key: !has_key };
    }
    Step::Search { query, reason }
}

// ---------- settings (on this laptop only) ----------

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct WebSettings {
    /// "Search the web by myself": Off until Ali turns it on.
    #[serde(default)]
    pub auto: bool,
    /// Ali's own Brave key. Empty = none.
    #[serde(default)]
    pub key: String,
}

/// What the Settings screen sees: never the key itself, only its last 4 characters.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct SettingsOut {
    pub auto: bool,
    pub has_key: bool,
    pub key_end: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum KeyError { Shape, Disk }

#[derive(Default)]
pub struct SettingsStore {
    path: Option<PathBuf>,
    now: Mutex<WebSettings>,
}

impl SettingsStore {
    /// Read the settings file. A missing or broken file means the safe start: Off, no key.
    pub fn open(path: PathBuf) -> Self {
        let now = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Self { path: Some(path), now: Mutex::new(now) }
    }

    pub fn get(&self) -> WebSettings {
        self.now.lock().unwrap().clone()
    }

    pub fn view(&self) -> SettingsOut {
        let s = self.get();
        let k: Vec<char> = s.key.chars().collect();
        SettingsOut { auto: s.auto, has_key: !k.is_empty(), key_end: k[k.len().saturating_sub(4)..].iter().collect() }
    }

    fn write(&self, s: WebSettings) -> Result<(), KeyError> {
        if let Some(p) = &self.path {
            if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|_| KeyError::Disk)?; }
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, serde_json::to_string_pretty(&s).unwrap()).map_err(|_| KeyError::Disk)?;
            std::fs::rename(&tmp, p).map_err(|_| KeyError::Disk)?;
        }
        *self.now.lock().unwrap() = s;
        Ok(())
    }

    pub fn set_auto(&self, on: bool) -> Result<(), KeyError> {
        let mut s = self.get();
        s.auto = on;
        self.write(s)
    }

    /// Save Ali's key (spaces around it removed). Empty removes it. A key is 8–200 visible ASCII
    /// characters with no spaces; anything else (a pasted sentence, Arabic, a line break) is refused.
    pub fn set_key(&self, key: &str) -> Result<(), KeyError> {
        let k = key.trim();
        if !k.is_empty() && !(8..=200).contains(&k.len()) { return Err(KeyError::Shape); }
        if !k.chars().all(|c| c.is_ascii_graphic()) { return Err(KeyError::Shape); }
        let mut s = self.get();
        s.key = k.to_string();
        self.write(s)
    }
}

// ---------- the search itself ----------

/// The part that talks to the internet; tests use a fake one, so no test ever goes online.
pub trait Searcher: Send + Sync {
    fn search(&self, key: &str, query: &str, arabic: bool) -> Result<Vec<Hit>, SearchError>;
    fn page(&self, url: &str) -> Option<String>;
}

pub struct Brave;
impl Searcher for Brave {
    fn search(&self, key: &str, query: &str, arabic: bool) -> Result<Vec<Hit>, SearchError> { websearch::search(key, query, arabic) }
    fn page(&self, url: &str) -> Option<String> { websearch::fetch_page(url) }
}

/// One source as the screen shows it (and as the chat file keeps it).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub title: String,
    pub url: String,
    /// The page itself was opened and read (not only its short summary).
    pub opened: bool,
}

pub struct Found {
    pub sources: Vec<Source>,
    /// What the model reads before answering.
    pub note: String,
}

/// Search, then read the top pages side by side (each has its own 8 s limit). `None` = Ali pressed Stop.
pub fn run(searcher: &dyn Searcher, key: &str, query: &str, arabic: bool, when: &str, cancel: &AtomicBool) -> Option<Result<Found, SearchError>> {
    let hits = match searcher.search(key, query, arabic) { Ok(h) => h, Err(e) => return Some(Err(e)) };
    if cancel.load(Ordering::SeqCst) { return None; }
    let top: Vec<(usize, String)> = hits.iter().take(PAGES).enumerate().map(|(i, h)| (i, h.url.clone())).collect();
    let pages: Vec<(usize, String)> = std::thread::scope(|sc| {
        let jobs: Vec<_> = top.iter().map(|(i, u)| sc.spawn(move || searcher.page(u).map(|t| (*i, t)))).collect();
        jobs.into_iter().filter_map(|j| j.join().ok().flatten()).collect()
    });
    if cancel.load(Ordering::SeqCst) { return None; }
    let sources = hits.iter().enumerate().map(|(i, h)| Source { title: h.title.clone(), url: h.url.clone(), opened: pages.iter().any(|(k, _)| *k == i) }).collect();
    Some(Ok(Found { sources, note: websearch::sources_note(query, &hits, &pages, when) }))
}

/// For the model when the search could not run (U7): answer from what it knows, and say it may be old.
pub const NO_WEB_NOTE: &str = "A web search was needed but could not run. Answer from your own knowledge, and say clearly at the start that it may be old and should be checked.";

/// Everything the chat needs for web search.
pub struct WebDesk {
    pub settings: SettingsStore,
    pub searcher: Arc<dyn Searcher>,
    /// Client names to keep private (from Ali's own lists, once they exist).
    pub names: Vec<String>,
}

impl Default for WebDesk {
    fn default() -> Self {
        Self { settings: SettingsStore::default(), searcher: Arc::new(Brave), names: vec![] }
    }
}
