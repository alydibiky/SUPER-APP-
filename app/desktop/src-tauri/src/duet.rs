//! The assistant that writes first (Ali's picks 2026-12-12 on mockups/duet_options.html: DW1, DS1–DS5, DA1, DQ1,
//! DL1 + DL2; "Most important is to be like Claude in everything"). This file is the exact part, kept by code:
//!
//! - a **notice** is one thing that needs Ali ("Delta Steel hasn't paid", from the Excel folder), with where it was
//!   seen (to open it) and, when the AI prepared something, the prepared step. A prepared step never runs here: Do it
//!   puts it in "waiting for your Yes" (pending_actions.rs) and the action gate checks it again when it runs (DA1).
//! - the same thing is told once (its `key`), a source Ali didn't tick is never read (DS), and the assistant can be
//!   switched off as a whole.
//! - **quiet times** (DQ1), Egypt time: 23:00–07:00 every night and Friday 11:30–13:30. Urgent ones still come; the
//!   others wait and arrive together as one message when the quiet time ends.
//! - **rules** (DL1 + DL2): "Stop telling me this" adds Ali's own rule; the assistant also learns from what he opens,
//!   answers and ignores, but everything it learns is written as a visible rule with its reason and numbers, which he
//!   can Keep or Remove (a removed learned rule is never learned again). Code applies the rules, exactly.
//!
//! What a notice says, and the drafts, are written by the AI (watchers); the money and dates in them are checked by
//! code there (duet_watch.rs). Nothing here sends, pays or deletes.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

pub const SOURCES: [&str; 6] = ["gmail", "excel", "files", "attune", "web", "tasks"];
/// The same key is not told again for this long (a paper that ends in a month is told once, not every day).
pub const KEY_MEMORY_MS: u64 = 45 * DAY_MS;
pub const DAY_MS: u64 = 24 * 3600 * 1000;
pub const HOUR_MS: u64 = 3600 * 1000;
/// A notice shown and not touched for this long counts as "ignored" (for learning).
pub const IGNORED_AFTER_MS: u64 = 48 * HOUR_MS;
/// "Not now": told again after this long (then quiet times apply as usual).
pub const LATER_MS: u64 = 4 * HOUR_MS;
/// Learning needs this many outcomes in a row of the same kind.
pub const LEARN_IGNORED: usize = 5;
pub const LEARN_FAST: usize = 4;
pub const MAX_OPEN: usize = 200;

// ---------- Egypt time ----------

/// Egypt's clock for a moment: (date, minutes since midnight, Friday?). Uses the bundled time-zone data (Africa/Cairo,
/// summer time included); if that is missing, the laptop's own time zone.
pub fn egypt(ms: u64) -> (jiff::civil::Date, u32, bool) {
    let tz = jiff::tz::TimeZone::get("Africa/Cairo").unwrap_or_else(|_| jiff::tz::TimeZone::system());
    let z = jiff::Timestamp::from_millisecond(ms as i64).unwrap_or(jiff::Timestamp::UNIX_EPOCH).to_zoned_datetime(tz);
    (z.date(), z.hour() as u32 * 60 + z.minute() as u32, z.weekday() == jiff::civil::Weekday::Friday)
}

fn egypt_ms(d: jiff::civil::Date, minute: u32) -> Option<u64> {
    let tz = jiff::tz::TimeZone::get("Africa/Cairo").unwrap_or_else(|_| jiff::tz::TimeZone::system());
    let dt = d.at((minute / 60) as i8, (minute % 60) as i8, 0, 0);
    tz.to_timestamp(dt).ok().map(|t| t.as_millisecond().max(0) as u64)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quiet {
    pub on: bool,
    /// minutes since midnight, Egypt time
    pub night_from: u32,
    pub night_to: u32,
    pub friday_from: u32,
    pub friday_to: u32,
}
impl Default for Quiet {
    fn default() -> Self { Self { on: true, night_from: 23 * 60, night_to: 7 * 60, friday_from: 11 * 60 + 30, friday_to: 13 * 60 + 30 } }
}
impl Quiet {
    pub fn is_quiet(&self, ms: u64) -> bool {
        if !self.on { return false; }
        let (_, m, fri) = egypt(ms);
        let night = if self.night_from > self.night_to { m >= self.night_from || m < self.night_to } else { m >= self.night_from && m < self.night_to };
        night || (fri && m >= self.friday_from && m < self.friday_to)
    }
    /// The first moment at or after `ms` that is not quiet.
    pub fn next_open(&self, ms: u64) -> u64 {
        if !self.is_quiet(ms) { return ms; }
        let (d, _, _) = egypt(ms);
        let mut best: Option<u64> = None;
        for add in -1i64..=2 {
            let Ok(day) = d.checked_add(jiff::Span::new().days(add)) else { continue };
            for m in [self.night_to, self.friday_to] {
                if let Some(t) = egypt_ms(day, m) {
                    if t > ms && !self.is_quiet(t) && best.map_or(true, |b| t < b) { best = Some(t); }
                }
            }
        }
        best.unwrap_or(ms + HOUR_MS)
    }
}

// ---------- notices and rules ----------

/// What the AI prepared (DA1): run only after Ali's Yes, through "waiting for your Yes".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Prepared { pub kind: String, pub title: String, pub detail: String, pub payload: serde_json::Value }

/// A thing a watcher found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct New {
    /// gmail | excel | files | attune | web
    pub source: String,
    /// told once: "excel:Invoices.xlsx:INV-2026-0212:late"
    pub key: String,
    /// rfq | late_invoice | paper_ending | support | web_change | mail
    pub kind: String,
    /// who it is about, for rules and learning ("Delta Steel Co."); may be empty
    pub who: String,
    pub title: String,
    pub detail: String,
    /// where it was seen, to open it (a file path, a mail id, a page)
    pub open: String,
    /// days late (an invoice) or days left (a paper); rules like "only after 7 days" use it
    #[serde(default)]
    pub days: Option<i64>,
    #[serde(default)]
    pub urgent: bool,
    #[serde(default)]
    pub prepared: Option<Prepared>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Notice {
    pub id: String,
    #[serde(flatten)]
    pub new: New,
    pub made_ms: u64,
    /// held (quiet time or once-a-day) | shown | later | done
    pub state: String,
    /// when it is (or will be) told
    pub at_ms: u64,
    #[serde(default)]
    pub opened: bool,
    /// why it is urgent or held: the rule's id
    #[serde(default)]
    pub by_rule: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    /// "you" (Ali's own) | "learned"
    pub by: String,
    /// "" = any
    pub source: String,
    /// "" = any
    pub kind: String,
    /// "" = anyone; else matched without case
    pub who: String,
    /// mute | urgent | daily | min_days | max_days
    pub effect: String,
    #[serde(default)]
    pub days: i64,
    /// the plain words Ali reads ("Late invoices only after 7 days")
    pub words: String,
    /// for a learned rule: the reason with its numbers
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub kept: bool,
    pub made_ms: u64,
}

impl Rule {
    fn fits(&self, n: &New) -> bool {
        (self.source.is_empty() || self.source == n.source) && (self.kind.is_empty() || self.kind == n.kind)
            && (self.who.is_empty() || same_who(&self.who, &n.who))
    }
}

/// Names compared the way Ali writes them: no case, no extra spaces, no invisible direction marks.
pub fn same_who(a: &str, b: &str) -> bool {
    let k = |s: &str| crate::action_gate::clean(s).split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let (a, b) = (k(a), k(b));
    !a.is_empty() && a == b
}

/// Outcome history per group (source · kind · who), the newest last: 'o' opened, 'f' answered within an hour,
/// 'a' answered later, 'i' ignored.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Seen { pub last: String }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub on: bool,
    pub sources: BTreeMap<String, bool>,
    pub quiet: Quiet,
    pub notices: Vec<Notice>,
    pub rules: Vec<Rule>,
    /// told keys and when (so the same thing isn't told twice)
    pub told: BTreeMap<String, u64>,
    pub seen: BTreeMap<String, Seen>,
    /// learned rules Ali removed: never learned again (group + effect)
    pub forgot: Vec<String>,
    pub n: u64,
    /// DW1: a Windows notification when a new message arrives (default on; off in Settings → Assistant)
    #[serde(default = "yes")]
    pub toast: bool,
}

fn yes() -> bool { true }

/// DW1: the Windows notification for messages that just arrived: one notification for all of them. Only the titles
/// (the details stay in the app); urgent first.
pub fn toast_text(new: &[Notice]) -> Option<(String, String)> {
    let mut v: Vec<&Notice> = new.iter().collect();
    if v.is_empty() { return None; }
    v.sort_by(|a, b| b.new.urgent.cmp(&a.new.urgent));
    let line = |n: &Notice| crate::action_gate::clean(&n.new.title).split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect::<String>();
    if v.len() == 1 { return Some(("Super App · Needs you".into(), line(v[0]))); }
    let more = v.len() - 2;
    let mut body = v.iter().take(2).map(|n| line(n)).collect::<Vec<_>>().join("\n");
    if more > 0 { body.push_str(&format!("\n+ {more} more")); }
    Some((format!("Super App · {} new in Needs you", v.len()), body))
}
impl Default for State {
    fn default() -> Self {
        Self { on: true, sources: SOURCES.iter().map(|s| (s.to_string(), true)).collect(), quiet: Quiet::default(), notices: vec![], rules: vec![],
            told: BTreeMap::new(), seen: BTreeMap::new(), forgot: vec![], n: 0, toast: true }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Offer { Told(String), Held(String), Again, Muted(String), SourceOff, Off }

#[derive(Debug, Clone, PartialEq)]
pub enum Answered { Prepared(Prepared), Done, Later(u64), Stopped(Rule), Opened(String) }

fn group(n: &New) -> String { format!("{}·{}·{}", n.source, n.kind, crate::action_gate::clean(&n.who).trim().to_lowercase()) }

pub struct Duet { file: Option<PathBuf>, st: Mutex<State> }

impl Duet {
    pub fn open(file: Option<PathBuf>) -> Self {
        let mut st: State = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        // a source added later (the agent's tasks, LC2) starts on, like the others did when the assistant was new
        for s in SOURCES { st.sources.entry(s.to_string()).or_insert(true); }
        Self { file, st: Mutex::new(st) }
    }
    fn keep(&self, s: &State) {
        let Some(f) = &self.file else { return };
        if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
        if let Ok(b) = serde_json::to_vec_pretty(s) { let _ = crate::phone_app::write_atomic(f, &b); }
    }
    pub fn state(&self) -> State { self.st.lock().unwrap().clone() }
    pub fn watching(&self, source: &str) -> bool {
        let s = self.st.lock().unwrap();
        s.on && s.sources.get(source).copied().unwrap_or(false)
    }

    /// A watcher found something. Told now, held for later (quiet time or once a day), or not told (already told, a
    /// rule says no, the source is off).
    pub fn offer(&self, mut n: New, now: u64) -> Offer {
        let mut s = self.st.lock().unwrap();
        if !s.on { return Offer::Off; }
        if !s.sources.get(&n.source).copied().unwrap_or(false) { return Offer::SourceOff; }
        s.told.retain(|_, t| now.saturating_sub(*t) < KEY_MEMORY_MS);
        if s.told.contains_key(&n.key) || s.notices.iter().any(|x| x.new.key == n.key && x.state != "done") { return Offer::Again; }
        let mut daily = false;
        let mut by_rule = String::new();
        // Ali's own rules first, then learned ones; a mute or a day limit wins over urgent
        let mut rules: Vec<&Rule> = s.rules.iter().filter(|r| r.fits(&n)).collect();
        rules.sort_by_key(|r| (r.by != "you", match r.effect.as_str() { "mute" => 0, "min_days" | "max_days" => 1, "daily" => 2, _ => 3 }));
        for r in rules {
            match r.effect.as_str() {
                "mute" => return Offer::Muted(r.id.clone()),
                // "Late invoices only after 7 days": not yet (told later when a watcher offers it again with more days)
                "min_days" if n.days.map_or(false, |d| d < r.days) => return Offer::Muted(r.id.clone()),
                // "Insurance: 14 days before": not yet
                "max_days" if n.days.map_or(false, |d| d > r.days) => return Offer::Muted(r.id.clone()),
                "daily" if !n.urgent => { daily = true; if by_rule.is_empty() { by_rule = r.id.clone(); } }
                "urgent" => { if !daily { n.urgent = true; by_rule = r.id.clone(); } }
                _ => {}
            }
        }
        s.n += 1;
        let id = format!("d{now}-{}", s.n);
        let at = if daily { next_daily(&s.quiet, now) } else if n.urgent { now } else { s.quiet.next_open(now) };
        let state = if at > now { "held" } else { "shown" };
        s.told.insert(n.key.clone(), now);
        s.notices.push(Notice { id: id.clone(), new: n, made_ms: now, state: state.into(), at_ms: at, opened: false, by_rule });
        trim(&mut s.notices);
        self.keep(&s);
        if state == "held" { Offer::Held(id) } else { Offer::Told(id) }
    }

    /// Time passes: held ones whose time came are shown, all together (one message: the ids returned); "Not now" ones
    /// come back; untouched ones count as ignored; and the assistant learns.
    pub fn tick(&self, now: u64) -> Vec<String> {
        let mut s = self.st.lock().unwrap();
        let quiet = s.quiet.clone();
        let mut out = vec![];
        for n in s.notices.iter_mut() {
            if (n.state == "held" || n.state == "later") && n.at_ms <= now {
                if n.state == "later" && !n.new.urgent && quiet.is_quiet(now) { n.at_ms = quiet.next_open(now); continue; }
                n.state = "shown".into();
                n.at_ms = now;
                out.push(n.id.clone());
            }
        }
        let mut ignored = vec![];
        for n in s.notices.iter_mut() {
            if n.state == "shown" && !n.opened && now.saturating_sub(n.at_ms) >= IGNORED_AFTER_MS {
                n.state = "done".into();
                ignored.push(group(&n.new));
            }
        }
        for g in ignored { s.seen.entry(g).or_default().last.push('i'); }
        learn(&mut s, now);
        self.keep(&s);
        out
    }

    /// What "Needs you" shows: urgent first, then the newest.
    pub fn needs_you(&self) -> Vec<Notice> {
        let s = self.st.lock().unwrap();
        let mut v: Vec<Notice> = s.notices.iter().filter(|n| n.state == "shown").cloned().collect();
        v.sort_by(|a, b| b.new.urgent.cmp(&a.new.urgent).then(b.at_ms.cmp(&a.at_ms)));
        v
    }

    /// Ali's button: do (Do it / Show the draft) · later (Not now) · stop (Stop telling me this) · open (he looked).
    pub fn answer(&self, id: &str, act: &str, now: u64) -> Result<Answered, &'static str> {
        let mut s = self.st.lock().unwrap();
        let i = s.notices.iter().position(|n| n.id == id).ok_or("not_found")?;
        if s.notices[i].state == "done" { return Err("already_answered"); }
        let g = group(&s.notices[i].new);
        let fast = now.saturating_sub(s.notices[i].at_ms) <= HOUR_MS;
        let r = match act {
            "open" => { s.notices[i].opened = true; s.seen.entry(g).or_default().last.push('o'); Answered::Opened(s.notices[i].new.open.clone()) }
            "do" => {
                s.notices[i].state = "done".into();
                s.seen.entry(g).or_default().last.push(if fast { 'f' } else { 'a' });
                match s.notices[i].new.prepared.clone() { Some(p) => Answered::Prepared(p), None => Answered::Done }
            }
            "later" => {
                let at = now + LATER_MS;
                s.notices[i].state = "later".into();
                s.notices[i].at_ms = at;
                Answered::Later(at)
            }
            "stop" => {
                let n = s.notices[i].new.clone();
                s.notices[i].state = "done".into();
                s.n += 1;
                let who = crate::action_gate::clean(&n.who).trim().to_string();
                let words = if who.is_empty() { format!("Don't tell me about {} ({})", kind_words(&n.kind), source_words(&n.source)) }
                    else { format!("Don't tell me about {} from {who}", kind_words(&n.kind)) };
                let r = Rule { id: format!("r{now}-{}", s.n), by: "you".into(), source: n.source.clone(), kind: n.kind.clone(), who, effect: "mute".into(),
                    days: 0, words, why: String::new(), kept: true, made_ms: now };
                s.rules.push(r.clone());
                Answered::Stopped(r)
            }
            _ => return Err("bad_act"),
        };
        trim_seen(&mut s);
        self.keep(&s);
        Ok(r)
    }

    /// Ali's own rule from Settings (DL1), e.g. late invoices only after 7 days.
    pub fn add_rule(&self, source: &str, kind: &str, who: &str, effect: &str, days: i64, words: &str, now: u64) -> Result<Rule, &'static str> {
        if !["mute", "urgent", "daily", "min_days", "max_days"].contains(&effect) { return Err("bad_effect"); }
        if !source.is_empty() && !SOURCES.contains(&source) { return Err("bad_source"); }
        if (effect == "min_days" || effect == "max_days") && !(0..=365).contains(&days) { return Err("bad_days"); }
        let words = crate::action_gate::clean(words).trim().to_string();
        if words.is_empty() { return Err("no_words"); }
        let mut s = self.st.lock().unwrap();
        s.n += 1;
        let r = Rule { id: format!("r{now}-{}", s.n), by: "you".into(), source: source.into(), kind: kind.into(), who: crate::action_gate::clean(who).trim().into(),
            effect: effect.into(), days, words, why: String::new(), kept: true, made_ms: now };
        s.rules.push(r.clone());
        self.keep(&s);
        Ok(r)
    }

    /// Keep a learned rule (it stays, marked kept) or remove any rule (a learned one is never learned again).
    pub fn rule(&self, id: &str, keep: bool) -> Result<(), &'static str> {
        let mut s = self.st.lock().unwrap();
        let i = s.rules.iter().position(|r| r.id == id).ok_or("not_found")?;
        if keep { s.rules[i].kept = true; } else {
            let r = s.rules.remove(i);
            if r.by == "learned" { s.forgot.push(format!("{}·{}·{}|{}", r.source, r.kind, r.who.to_lowercase(), r.effect)); }
        }
        self.keep(&s);
        Ok(())
    }

    pub fn set_toast(&self, on: bool) { let mut s = self.st.lock().unwrap(); s.toast = on; self.keep(&s); }
    pub fn set(&self, on: Option<bool>, source: Option<(&str, bool)>, quiet: Option<Quiet>) -> Result<State, &'static str> {
        let mut s = self.st.lock().unwrap();
        if let Some(o) = on { s.on = o; }
        if let Some((k, v)) = source {
            if !SOURCES.contains(&k) { return Err("bad_source"); }
            s.sources.insert(k.into(), v);
        }
        if let Some(q) = quiet {
            if [q.night_from, q.night_to, q.friday_from, q.friday_to].iter().any(|m| *m >= 24 * 60) { return Err("bad_time"); }
            s.quiet = q;
        }
        self.keep(&s);
        Ok(s.clone())
    }
}

/// Once a day: at the end of the next morning quiet time (07:00), or now + a day if quiet times are off.
fn next_daily(q: &Quiet, now: u64) -> u64 {
    let (d, m, _) = egypt(now);
    let day = if m < q.night_to { d } else { d.checked_add(jiff::Span::new().days(1)).unwrap_or(d) };
    let t = egypt_ms(day, q.night_to).unwrap_or(now + DAY_MS);
    q.next_open(t)
}

fn trim(v: &mut Vec<Notice>) {
    if v.len() <= MAX_OPEN { return; }
    // the answered ones go first, oldest first
    while v.len() > MAX_OPEN {
        if let Some(i) = v.iter().position(|n| n.state == "done") { v.remove(i); } else { v.remove(0); }
    }
}
fn trim_seen(s: &mut State) {
    for v in s.seen.values_mut() { if v.last.len() > 20 { v.last = v.last[v.last.len() - 20..].to_string(); } }
}

pub fn kind_words(k: &str) -> &'static str {
    match k { "rfq" => "price requests", "late_invoice" => "late invoices", "paper_ending" => "papers ending", "support" => "support messages",
        "web_change" => "website changes", "task" => "task reports", "payment" => "payments", _ => "messages" }
}
pub fn source_words(s: &str) -> &'static str {
    match s { "gmail" => "Gmail", "excel" => "Excel folder", "files" => "Files", "attune" => "Attune", "web" => "websites", "tasks" => "your tasks", _ => "the app" }
}

/// DL2: learn from what Ali does, as a visible rule with its reason. Five ignored in a row → once a day;
/// four answered within an hour in a row → urgent. Never against Ali's own rule, never again after he removed it.
fn learn(s: &mut State, now: u64) {
    let groups: Vec<(String, String)> = s.seen.iter().map(|(g, v)| (g.clone(), v.last.clone())).collect();
    for (g, last) in groups {
        let mut parts = g.splitn(3, '·');
        let (src, kind, who) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
        let tail = |n: usize, c: char| last.len() >= n && last.chars().rev().take(n).all(|x| x == c);
        let (effect, why) = if tail(LEARN_IGNORED, 'i') { ("daily", format!("you opened 0 of the last {LEARN_IGNORED}")) }
            else if tail(LEARN_FAST, 'f') { ("urgent", format!("you answered {LEARN_FAST} of {LEARN_FAST} within an hour")) }
            else { continue };
        if s.forgot.contains(&format!("{g}|{effect}")) { continue; }
        if s.rules.iter().any(|r| r.source == src && r.kind == kind && r.who.to_lowercase() == who) { continue; }
        s.n += 1;
        let about = if who.is_empty() { format!("{} ({})", kind_words(&kind), source_words(&src)) } else { format!("{} from {who}", kind_words(&kind)) };
        let words = if effect == "daily" { format!("Tell me about {about} once a day") } else { format!("{about}: urgent", ) };
        let words = words[..1].to_uppercase() + &words[1..];
        s.rules.push(Rule { id: format!("r{now}-{}", s.n), by: "learned".into(), source: src, kind, who, effect: effect.into(), days: 0, words, why, kept: false, made_ms: now });
    }
}
