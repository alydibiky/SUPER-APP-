//! Web search inside a chat turn: smart and free (docs/WEB_SEARCH.md, Ali's OK S1–S8, 2026-12-04).
//!
//! - `decide` (code only, < 1 ms): used when the engine is not ready yet (the card still shows at
//!   once): answer from the laptop, or ask Ali first. Off (the start) → ask every time; private things
//!   → ask with a version without them.
//! - `research`: the loop. Known sources first (weather, rates), then free search lines in parallel,
//!   read the best pages, ask the model "enough?", search again (≤ 3 rounds; deep ≤ 5). Every new
//!   line is checked by code for private things before it is sent. Each step is told to the screen.
//! - `SettingsStore`: the On/Off switch, in a file in the app's folder on this laptop. No key: the
//!   search is free (Brave and its key are archived in `archive/brave_search/`).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use superapp_engine::freesearch::{self, RealWeb, Web};
use superapp_engine::research::{
    self, best_chunks, more_messages, parse_more, research_note_with, safe_queries, Depth, Route,
};
use superapp_engine::stream::Msg;
use superapp_engine::trust;
use superapp_engine::web::{needs_web, private_parts, without_private, PrivateKind, WebReason};
use superapp_engine::websearch::SearchError;

/// What Ali chose on the ask card, sent back with his message.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WebChoice {
    /// Search with exactly these lines (the ones the card showed, or the ones without private things).
    /// `query` is the older one-line form, still read.
    Search {
        #[serde(default)]
        query: String,
        #[serde(default)]
        queries: Vec<String>,
    },
    /// "Answer without internet".
    NoWeb,
}

/// The most search lines one choice may send. U2 (R4): the Deep plan card lets Ali add questions to
/// the model's 4, up to 6 (the card stops at 6 too; found by the real-engine test: a 5th was cut).
pub const MAX_LINES: usize = 6;

impl WebChoice {
    /// The approved lines, tidied, empty ones dropped.
    /// At most MAX_LINES lines, in Ali's order, tidied, empty ones dropped.
    pub fn lines(&self) -> Vec<String> {
        match self {
            WebChoice::NoWeb => vec![],
            WebChoice::Search { query, queries } => {
                let mut v: Vec<String> = queries
                    .iter()
                    .map(|q| research::tidy(q))
                    .filter(|q| !q.is_empty())
                    .collect();
                if v.is_empty() && !research::tidy(query).is_empty() {
                    v.push(research::tidy(query));
                }
                v.truncate(MAX_LINES);
                v
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// No internet needed (or Ali said no): the model answers from the laptop.
    Local,
    /// Search now with these lines. `reason`: why (shown on the "Searching…" line).
    Search {
        queries: Vec<String>,
        reason: &'static str,
    },
    /// Ask Ali first. `clean`: the lines without private things (screen C), if any were found.
    Ask {
        reason: &'static str,
        queries: Vec<String>,
        clean: Vec<String>,
        private: Vec<&'static str>,
    },
}

pub fn reason_code(r: WebReason) -> &'static str {
    match r {
        WebReason::Asked => "asked",
        WebReason::Link => "link",
        WebReason::Rate => "rate",
        WebReason::PriceNow => "price_now",
        WebReason::News => "news",
        WebReason::Weather => "weather",
        WebReason::Results => "results",
        WebReason::Latest => "latest",
    }
}

fn kind_code(k: PrivateKind) -> &'static str {
    match k {
        PrivateKind::Phone => "phone",
        PrivateKind::Money => "money",
        PrivateKind::Email => "email",
        PrivateKind::NationalId => "national_id",
        PrivateKind::Name => "name",
    }
}

/// The search words for a message: one line, spaces tidied (Ali's text itself is never changed).
pub fn words_of(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Code alone (no model): search, ask, or answer from the laptop. Nothing is sent here.
pub fn decide(text: &str, choice: Option<&WebChoice>, s: &WebSettings, names: &[String]) -> Step {
    match choice {
        Some(WebChoice::NoWeb) => return Step::Local,
        Some(c) if !c.lines().is_empty() => {
            return Step::Search {
                queries: c.lines(),
                reason: "chosen",
            }
        } // Ali saw these exact lines and said yes
        _ => {}
    }
    let Some(r) = needs_web(text) else {
        return Step::Local;
    };
    let reason = reason_code(r);
    let query = words_of(text);
    let parts = private_parts(text, names);
    let mut private: Vec<&'static str> = parts.iter().map(|p| kind_code(p.kind)).collect();
    private.sort();
    private.dedup();
    let clean = if parts.is_empty() {
        vec![]
    } else {
        vec![words_of(&without_private(text, &parts))]
    };
    if !s.auto || !parts.is_empty() {
        return Step::Ask {
            reason,
            queries: vec![query],
            clean,
            private,
        };
    }
    Step::Search {
        queries: vec![query],
        reason,
    }
}

// ---------- settings (on this laptop only) ----------

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct WebSettings {
    /// "Search the web by myself": Off until Ali turns it on.
    #[serde(default)]
    pub auto: bool,
}

/// What the Settings screen sees.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct SettingsOut {
    pub auto: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SettingsError {
    Disk,
}

#[derive(Default)]
pub struct SettingsStore {
    path: Option<PathBuf>,
    now: Mutex<WebSettings>,
}

impl SettingsStore {
    /// Read the settings file. A missing or broken file means the safe start: Off. (An old file with a
    /// Brave key still opens; the key is no longer used and is left out the next time it is saved.)
    pub fn open(path: PathBuf) -> Self {
        let now = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Self {
            path: Some(path),
            now: Mutex::new(now),
        }
    }

    pub fn get(&self) -> WebSettings {
        self.now.lock().unwrap().clone()
    }

    pub fn view(&self) -> SettingsOut {
        SettingsOut {
            auto: self.get().auto,
        }
    }

    pub fn set_auto(&self, on: bool) -> Result<(), SettingsError> {
        let s = WebSettings { auto: on };
        if let Some(p) = &self.path {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d).map_err(|_| SettingsError::Disk)?;
            }
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, serde_json::to_string_pretty(&s).unwrap())
                .map_err(|_| SettingsError::Disk)?;
            std::fs::rename(&tmp, p).map_err(|_| SettingsError::Disk)?;
        }
        *self.now.lock().unwrap() = s;
        Ok(())
    }
}

// ---------- the research loop ----------

/// One source as the screen shows it (and as the chat file keeps it).
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq, Eq)]
pub struct Source {
    pub title: String,
    pub url: String,
    /// The page itself was opened and read (not only its short summary).
    pub opened: bool,
    /// R4 (B3/B4, worked out by code): kind of site, the page's own date, reliability and why.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub level: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub old: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub why: Vec<String>,
}

/// What one research job needs (from the model's plan, checked by code).
#[derive(Clone, Debug)]
pub struct Job {
    pub text: String,
    pub understood: String,
    pub route: Route,
    pub queries: Vec<String>,
    pub place: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    /// How hard to search (R2): limits come from `Depth`.
    pub depth: Depth,
    /// Names to keep out of new search lines (the model's and Ali's lists).
    pub names: Vec<String>,
    pub arabic: bool,
    /// Rounds allowed (the model's "search more" may add rounds up to this).
    pub rounds: usize,
    /// Why the meaning model is not used, when it isn't (R3): "not_downloaded" | "no_room" | "".
    /// Told to Ali as a step, so he always knows how the paragraphs were picked.
    pub meaning_off: &'static str,
    /// Today from Ali's laptop clock, to check page dates (R4 B3). None = dates not used.
    pub today: Option<superapp_engine::trust::Day>,
}

/// A step told to the screen as it happens: kind = known | search | engines | blocked | read | round |
/// cleaned | meaning.
pub type StepFn<'a> = dyn FnMut(&str, &str) + 'a;
/// Ask the model (messages, max words) → its raw text. None = no answer (stopped or engine trouble).
pub type AskFn<'a> = dyn FnMut(Vec<Msg>, u32) -> Option<String> + 'a;
/// R3: asks the meaning model on this laptop for fingerprints (query first, then paragraphs).
pub type MeaningFn<'a> = superapp_engine::meaning::FingerprintFn<'a>;

pub struct Found {
    pub sources: Vec<Source>,
    /// What the answering model reads.
    pub note: String,
    /// Every source's text (page, summary or known data), numbered as shown, for the number check.
    pub texts: Vec<(usize, String)>,
    /// Every line that was searched.
    pub asked: Vec<String>,
    pub rounds: usize,
}

/// What the model reads after a source's address: "maker site · dated 2024-03-05 · reliability high".
/// A page that was not opened has only its short summary, and the date can't be known.
pub fn trust_tag(t: &trust::Trust, opened: bool) -> String {
    let kind = match t.kind {
        trust::Kind::Official => "official site",
        trust::Kind::Maker => "maker's or own site",
        trust::Kind::Market => "marketplace",
        trust::Kind::News => "news site",
        trust::Kind::Reference => "encyclopedia",
        trust::Kind::Forum => "forum or social media",
        trust::Kind::Unknown => "other site",
    };
    let date = match (t.date, opened) {
        (Some(d), _) => format!(
            "dated {:04}-{:02}-{:02}{}",
            d.day.0,
            d.day.1,
            d.day.2,
            if t.old { ", old" } else { "" }
        ),
        (None, true) => "date unknown".into(),
        (None, false) => "summary only".into(),
    };
    format!("{kind} · {date} · reliability {}", t.level.code())
}

/// A search site's name → the address shown on screen.
fn site_host(name: &str) -> String {
    match name {
        "duckduckgo" => "duckduckgo.com",
        "yahoo" => "search.yahoo.com",
        "mojeek" => "mojeek.com",
        "wikipedia" => "en.wikipedia.org",
        "wikipedia-ar" => "ar.wikipedia.org",
        n => n,
    }
    .to_string()
}

fn host_of(url: &str) -> String {
    url.split("://")
        .nth(1)
        .unwrap_or(url)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .trim_start_matches("www.")
        .to_string()
}

/// R3: may the meaning model be used now? Yes when it is loaded, or when it is downloaded and fits
/// in memory next to what is loaded WITHOUT pushing anything out (the chat model must stay).
/// `models`: (id, state, size in MB) as the engine lists them. Same sum as the memory planner.
pub fn meaning_fits(
    models: &[(String, &str, Option<u64>)],
    budget_mb: u64,
    reserve_mb: u64,
) -> bool {
    let Some((_, state, size)) = models.iter().find(|m| m.0 == superapp_engine::meaning::ID) else {
        return false;
    };
    if *state == "loaded" {
        return true;
    }
    if *state == "failed" {
        return false;
    }
    let Some(size) = size else { return false };
    let used: u128 = models
        .iter()
        .filter(|m| m.1 == "loaded" || m.1 == "loading")
        .map(|m| m.2.unwrap_or(u64::MAX / 4) as u128)
        .sum();
    used + *size as u128 <= budget_mb.saturating_sub(reserve_mb) as u128
}

/// Research. `None` = Ali pressed Stop. An error only when nothing at all could be found.
/// `meaning`: the meaning model when it is ready (R3); None = choose paragraphs by words.
pub fn research(
    web: &dyn Web,
    job: &Job,
    when: &str,
    cancel: &AtomicBool,
    ask: &mut AskFn,
    step: &mut StepFn,
    meaning: Option<&MeaningFn>,
) -> Option<Result<Found, SearchError>> {
    let stopped = || cancel.load(Ordering::SeqCst);
    let mut srcs: Vec<(String, String, String)> = Vec::new(); // title, url, snippet
    let mut opened: Vec<bool> = Vec::new();
    let mut dates: Vec<Option<trust::PageDate>> = Vec::new();
    let mut pages: Vec<(usize, String)> = Vec::new(); // source number (1-based), text
    let mut asked: Vec<String> = Vec::new();
    let mut first_err: Option<SearchError> = None;
    let deep = job.depth == Depth::Deep;
    let max_src = job.depth.sources();
    let per_round = job.depth.pages();

    // 1) known sources first: exact numbers, fast
    let known = match job.route {
        Route::Weather => job.place.as_deref().and_then(|p| {
            step("known", "open-meteo.com");
            freesearch::weather(web, p, job.arabic)
        }),
        Route::Rate => match (&job.from, &job.to) {
            (Some(f), Some(t)) => {
                step("known", "open.er-api.com");
                freesearch::rate(web, f, t)
            }
            _ => None,
        },
        _ => None,
    };
    if stopped() {
        return None;
    }
    let known_ok = known.is_some();
    if let Some((title, url, text)) = known {
        srcs.push((title, url, String::new()));
        opened.push(true);
        dates.push(None);
        pages.push((1, text));
    }
    // weather from Open-Meteo is complete on its own; rates also look at the banks
    let mut lines: Vec<String> = if job.route == Route::Weather && known_ok {
        vec![]
    } else {
        job.queries.clone()
    };
    let mut round = 0;
    while !lines.is_empty() && round < job.rounds {
        round += 1;
        if round > 1 {
            step("round", &format!("{round}/{}", job.rounds));
        }
        for q in &lines {
            step("search", q);
        }
        // the lines of one round side by side
        let results: Vec<Result<freesearch::Merged, SearchError>> = std::thread::scope(|sc| {
            let jobs: Vec<_> = lines
                .iter()
                .map(|q| sc.spawn(move || freesearch::search(web, q, job.arabic)))
                .collect();
            jobs.into_iter()
                .map(|j| {
                    j.join()
                        .unwrap_or(Err(SearchError::Service("thread".into())))
                })
                .collect()
        });
        asked.extend(lines.iter().cloned());
        if stopped() {
            return None;
        }
        let before = srcs.len();
        // what each site did (R1), told once per round: "duckduckgo:8,yahoo:blocked,mojeek:7|both:5"
        let mut blocked_sites: Vec<&'static str> = Vec::new();
        for r in &results {
            match r {
                Ok(m) => {
                    let parts: Vec<String> = m
                        .engines
                        .iter()
                        .map(|(n, o)| {
                            format!(
                                "{n}:{}",
                                match o {
                                    Ok(k) => k.to_string(),
                                    Err(e) => e.code().to_string(),
                                }
                            )
                        })
                        .collect();
                    step(
                        "engines",
                        &format!(
                            "{}|both:{}|merged:{}",
                            parts.join(","),
                            m.both,
                            m.hits.len()
                        ),
                    );
                    for (n, o) in &m.engines {
                        if *o == Err(SearchError::Blocked) && !blocked_sites.contains(n) {
                            blocked_sites.push(n);
                        }
                    }
                }
                Err(SearchError::Blocked) => {
                    for n in ["duckduckgo", "yahoo"] {
                        if !blocked_sites.contains(&n) {
                            blocked_sites.push(n);
                        }
                    }
                }
                Err(_) => {}
            }
        }
        for n in &blocked_sites {
            step("blocked", &site_host(n));
        }
        // interleave results (1st of each line, then 2nd…) so every line gets its best pages in
        let lists: Vec<Vec<superapp_engine::websearch::Hit>> = results
            .into_iter()
            .map(|r| match r {
                Ok(m) => m.hits,
                Err(e) => {
                    first_err.get_or_insert(e);
                    vec![]
                }
            })
            .collect();
        for k in 0..freesearch::MERGED {
            for l in &lists {
                if let Some(h) = l.get(k) {
                    if srcs.len() < max_src && !srcs.iter().any(|(_, u, _)| *u == h.url) {
                        srcs.push((h.title.clone(), h.url.clone(), h.snippet.clone()));
                        opened.push(false);
                        dates.push(None);
                    }
                }
            }
        }
        // read the best new pages side by side
        // R4 (Ali: "accurate from the first time"): the most reliable sites are read first; the
        // search order decides among equals
        let mut new: Vec<usize> = (before..srcs.len()).collect();
        new.sort_by_key(|&i| -trust::kind_of(&srcs[i].1, &job.text).points());
        let to_read: Vec<(usize, String)> = new
            .into_iter()
            .take(per_round)
            .map(|i| (i, srcs[i].1.clone()))
            .collect();
        for (_, u) in &to_read {
            step("read", &host_of(u));
        }
        let read: Vec<(usize, (String, Option<trust::PageDate>))> = std::thread::scope(|sc| {
            let jobs: Vec<_> = to_read
                .iter()
                .map(|(i, u)| {
                    sc.spawn(move || freesearch::page_dated(web, u, job.today).map(|t| (*i, t)))
                })
                .collect();
            jobs.into_iter()
                .filter_map(|j| j.join().ok().flatten())
                .collect()
        });
        let mut read = read;
        read.sort_by_key(|r| r.0);
        for (i, (t, d)) in read {
            opened[i] = true;
            dates[i] = d;
            pages.push((i + 1, t));
        }
        if stopped() {
            return None;
        }
        if round >= job.rounds || srcs.is_empty() {
            break;
        }
        // Balanced (R2, Ali: "accurate and very thorough"): enough without asking the model only when
        // 4+ pages from 4+ different sites were read; otherwise the model says "enough" or gives new
        // lines (each ask costs a model call, ~10–50 s on a CPU). Deep always asks (S3 + Ali's note).
        if job.depth == Depth::Balanced {
            let mut sites: Vec<String> = srcs
                .iter()
                .zip(&opened)
                .filter(|(_, o)| **o)
                .map(|(s, _)| host_of(&s.1))
                .collect();
            sites.sort();
            sites.dedup();
            if sites.len() >= Depth::BALANCED_SITES {
                break;
            }
        }
        // the model: enough, or search more?
        let summary: Vec<(usize, String)> =
            best_chunks(&pages, &format!("{} {}", job.text, asked.join(" ")), 6_000)
                .into_iter()
                .map(|c| (c.src, c.text))
                .chain(
                    srcs.iter()
                        .enumerate()
                        .filter(|(i, _)| !opened[*i])
                        .map(|(i, s)| (i + 1, format!("{} — {}", s.0, s.2))),
                )
                .collect();
        let Some(raw) = ask(
            more_messages(&job.text, &job.understood, &asked, &summary, round, deep),
            300,
        ) else {
            break;
        };
        if stopped() {
            return None;
        }
        let (enough, more) = parse_more(&raw, &asked);
        if enough {
            break;
        }
        // every new line is checked by code; private things are cut out before anything is sent
        let (safe, kinds) = safe_queries(&more, &job.text, &job.names);
        if !kinds.is_empty() {
            step("cleaned", &kinds.join(","));
        }
        lines = safe
            .into_iter()
            .filter(|q| {
                !asked
                    .iter()
                    .any(|a| research::tidy(a).to_lowercase() == q.to_lowercase())
            })
            .collect();
    }
    if srcs.is_empty() {
        return Some(Err(
            first_err.unwrap_or(SearchError::Service("nothing found".into()))
        ));
    }
    let budget = job.depth.budget();
    let terms = format!("{} {}", job.text, asked.join(" "));
    // R3: by meaning when the model is ready (measured better, tests/meaning.rs); any failure → words
    let chunks = match meaning.filter(|_| superapp_engine::meaning::USE_MEANING) {
        Some(f) => match research::best_chunks_by_meaning(&pages, &terms, &job.text, budget, f) {
            Ok(c) => {
                step("meaning", &format!("on:{}", c.len()));
                c
            }
            Err(e) => {
                step("meaning", &format!("off:{e}"));
                best_chunks(&pages, &terms, budget)
            }
        },
        None => {
            let c = best_chunks(&pages, &terms, budget);
            if !pages.is_empty() && !asked.is_empty() {
                step(
                    "meaning",
                    &format!(
                        "words:{}:{}",
                        if job.meaning_off.is_empty() {
                            "not_downloaded"
                        } else {
                            job.meaning_off
                        },
                        c.len()
                    ),
                );
            }
            c
        }
    };
    // R4 (B3/B4): every source's reliability, by code; the model is told it with each source
    let trusts: Vec<trust::Trust> = srcs
        .iter()
        .zip(&dates)
        .map(|(s, d)| trust::trust(&s.1, *d, &job.text, job.today.unwrap_or((1970, 1, 1))))
        .collect();
    let tags: Vec<String> = trusts
        .iter()
        .zip(&opened)
        .map(|(t, o)| trust_tag(t, *o))
        .collect();
    let note = research_note_with(&asked, &srcs, &chunks, when, deep, &tags);
    let mut texts: Vec<(usize, String)> = srcs
        .iter()
        .enumerate()
        .map(|(i, s)| (i + 1, format!("{} {}", s.0, s.2)))
        .collect();
    for (n, t) in &pages {
        if let Some(x) = texts.iter_mut().find(|(k, _)| k == n) {
            x.1.push('\n');
            x.1.push_str(t);
        }
    }
    let sources = srcs
        .into_iter()
        .zip(opened)
        .zip(trusts)
        .map(|(((title, url, _), o), t)| Source {
            title,
            url,
            opened: o,
            kind: t.kind.code().into(),
            date: t
                .date
                .map(|d| format!("{:04}-{:02}-{:02}", d.day.0, d.day.1, d.day.2)),
            level: t.level.code().into(),
            old: t.old,
            why: t.why,
        })
        .collect();
    Some(Ok(Found {
        sources,
        note,
        texts,
        asked,
        rounds: round.max(1),
    }))
}

/// For the model, when some sources came from the saved copies (R6): how old they are, and, if the
/// internet failed now, that they may be old (code decides this, the model only says it).
pub fn saved_note(used: &superapp_engine::webcache::Used, now: u64) -> Option<String> {
    if used.from_saved == 0 {
        return None;
    }
    let hours = used
        .oldest
        .map(|o| now.saturating_sub(o) / 3_600)
        .unwrap_or(0);
    let age = if hours == 0 {
        "less than an hour ago".to_string()
    } else if hours < 48 {
        format!("about {hours} hours ago")
    } else {
        format!("about {} days ago", hours / 24)
    };
    Some(if used.stale {
        format!("Some sources are copies saved on this laptop {age}, because the internet failed now. Say clearly at the start that the information may be old.")
    } else {
        format!("Some sources are copies saved on this laptop {age} (still fresh for their kind).")
    })
}

/// For the model when the search could not run (U7): answer from what it knows, and say it may be old.
pub const NO_WEB_NOTE: &str = "A web search was needed but could not run. Answer from your own knowledge, and say clearly at the start that it may be old and should be checked.";

/// Everything the chat needs for web search.
pub struct WebDesk {
    pub settings: SettingsStore,
    pub web: Arc<dyn Web>,
    /// Client names to keep private (from Ali's own lists, once they exist).
    pub names: Vec<String>,
    /// Saved searches on this laptop (R6). None = nothing is saved (tests, or no app folder).
    pub cache: Option<Arc<superapp_engine::webcache::Cache>>,
}

impl Default for WebDesk {
    fn default() -> Self {
        Self {
            settings: SettingsStore::default(),
            web: Arc::new(RealWeb),
            names: vec![],
            cache: None,
        }
    }
}
