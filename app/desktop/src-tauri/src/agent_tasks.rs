//! The daily agent's tasks (Ali's LC2 + LC3, OK 2026-12-09).
//!
//! LC2 "each task at its own time" (WT1): a name, Ali's instruction, the time, and the days: every day, working days
//! (Egypt's weekend Friday + Saturday and its official holidays), or days he picks. If the laptop was asleep at the
//! time, the task runs ONCE when it wakes and says it ran late (never once per missed day).
//! LC3 "it does what you told it; asks before send, submit, sign-up or buy" (WD2): the instruction is the plan; the
//! run is a chat turn whose outward steps wait as exact actions for Ali's Yes (phone or laptop, PA3) — the same
//! "defer" the phone uses — and payments are refused by the gate. This file is the exact part: the days, the time,
//! the list, the words the run starts with and the notice it ends with.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

pub const MAX_TASKS: usize = 60;
pub const MAX_RUNS: usize = 20;
pub const LATE_AFTER_MS: u64 = 30 * 60 * 1000;
/// how far back a missed time is still run once (a laptop off for a fortnight doesn't run last month's task)
pub const LOOK_BACK_DAYS: i64 = 14;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Days {
    Every,
    /// Egypt's working days: not Friday or Saturday, not an official holiday
    Working,
    /// days Ali picked: 0 = Monday … 6 = Sunday
    Pick { days: Vec<u8> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Run { pub at_ms: u64, pub late: bool, pub answer: String, #[serde(default)] pub chat: Option<String>, #[serde(default)] pub waiting: usize, #[serde(default)] pub failed: bool,
    /// TLD: the exact steps this run left waiting for Ali's Yes (ids in the waiting list)
    #[serde(default)] pub actions: Vec<String>,
    /// TLD: when Ali tapped "Mark complete" (0 = not yet). Only Ali marks a run complete.
    #[serde(default)] pub done_ms: u64 }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub name: String,
    pub instruction: String,
    /// minutes since midnight, Egypt time
    pub at: u32,
    pub days: Days,
    pub on: bool,
    pub made_ms: u64,
    #[serde(default)]
    pub last_run_ms: u64,
    #[serde(default)]
    pub runs: Vec<Run>,
    /// TLD: archived (kept, not run, shown under All → Archived)
    #[serde(default)]
    pub archived: bool,
}

// ---------- days and times ----------

fn tz() -> jiff::tz::TimeZone { jiff::tz::TimeZone::get("Africa/Cairo").unwrap_or_else(|_| jiff::tz::TimeZone::system()) }

fn at_ms(d: jiff::civil::Date, minute: u32) -> u64 {
    let m = minute.min(1439);
    tz().to_timestamp(d.at((m / 60) as i8, (m % 60) as i8, 0, 0)).map(|t| t.as_millisecond().max(0) as u64).unwrap_or(0)
}

/// Monday = 0 … Sunday = 6
pub fn weekday(d: jiff::civil::Date) -> u8 { d.weekday().to_monday_zero_offset() as u8 }

/// Egypt's official holidays for these years (the app's one list, tools/hijri.rs, with Ali's calendar choice).
pub fn holidays(years: &[i16], calc: superapp_tools::hijri::Calc, fixes: &superapp_tools::hijri::Fixes) -> Vec<jiff::civil::Date> {
    let mut v: Vec<jiff::civil::Date> = years.iter().flat_map(|y| superapp_tools::hijri::egypt_holiday_dates(*y, calc, fixes)).collect();
    v.sort();
    v.dedup();
    v
}

pub fn runs_on(days: &Days, d: jiff::civil::Date, holidays: &[jiff::civil::Date]) -> bool {
    match days {
        Days::Every => true,
        // Friday (4) and Saturday (5) are Egypt's weekend; `holidays` is sorted
        Days::Working => !matches!(weekday(d), 4 | 5) && holidays.binary_search(&d).is_err(),
        Days::Pick { days } => days.contains(&weekday(d)),
    }
}

/// The latest time this task should have run, at or before `now` (within the look-back), in ms.
pub fn last_slot(t: &Task, now: u64, holidays: &[jiff::civil::Date]) -> Option<u64> {
    let today = jiff::Timestamp::from_millisecond(now as i64).ok()?.to_zoned_datetime(tz()).date();
    for back in 0..=LOOK_BACK_DAYS {
        let d = today.checked_sub(jiff::Span::new().days(back)).ok()?;
        if !runs_on(&t.days, d, holidays) { continue; }
        let s = at_ms(d, t.at);
        if s <= now { return Some(s); }
    }
    None
}

/// The next time it will run, after `now`.
pub fn next_slot(t: &Task, now: u64, holidays: &[jiff::civil::Date]) -> Option<u64> {
    let today = jiff::Timestamp::from_millisecond(now as i64).ok()?.to_zoned_datetime(tz()).date();
    for ahead in 0..=400 {
        let d = today.checked_add(jiff::Span::new().days(ahead)).ok()?;
        if !runs_on(&t.days, d, holidays) { continue; }
        let s = at_ms(d, t.at);
        if s > now { return Some(s); }
    }
    None
}

/// Run now? `Some(late)` once per missed time: its latest time has come, it hasn't run since, and that time is after
/// the task was made (a task made at 10:00 for 09:00 waits for tomorrow).
pub fn due(t: &Task, now: u64, holidays: &[jiff::civil::Date]) -> Option<(u64, bool)> {
    if t.archived { return None; }
    if !t.on { return None; }
    let s = last_slot(t, now, holidays)?;
    if t.last_run_ms >= s || s < t.made_ms { return None; }
    Some((s, now - s > LATE_AFTER_MS))
}

// ---------- the words ----------

pub fn days_words(d: &Days) -> String {
    const N: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    match d {
        Days::Every => "every day".into(),
        Days::Working => "working days (Egypt)".into(),
        Days::Pick { days } => {
            let mut v = days.clone();
            v.sort();
            v.iter().filter_map(|x| N.get(*x as usize)).copied().collect::<Vec<_>>().join(", ")
        }
    }
}

pub fn hhmm(m: u32) -> String { format!("{:02}:{:02}", m / 60 % 24, m % 60) }

/// What the chat is told when the task runs: Ali's instruction is the plan; outward steps wait for his Yes (LC3).
pub fn run_text(t: &Task, late: bool) -> String {
    format!("Scheduled task \"{}\" ({} at {}{}). Do exactly this, nothing more:\n{}\n\nRules: reading and looking things up need no OK. \
Anything that sends to people, submits a form, makes an account or buys waits for Ali's Yes; never pay. \
End with a short report of what you found and what is waiting for his Yes.",
        t.name, days_words(&t.days), hhmm(t.at), if late { ", running late because the laptop was asleep" } else { "" }, t.instruction)
}

/// The notice in Needs you when a run ends (source "tasks"). Told once per run time.
pub fn notice(t: &Task, slot: u64, run: &Run) -> crate::duet::New {
    let first: String = crate::action_gate::clean(&run.answer).split_whitespace().collect::<Vec<_>>().join(" ").chars().take(150).collect();
    let title = if run.failed { format!("{}: couldn't run", t.name) }
        else if run.waiting > 0 { format!("{}: {} waiting for your Yes", t.name, run.waiting) }
        else { format!("{}: done", t.name) };
    crate::duet::New { source: "tasks".into(), key: format!("task:{}:{slot}", t.id), kind: "task".into(), who: t.name.clone(), title,
        detail: format!("{}{}", if run.late { "Ran late (the laptop was asleep). " } else { "" }, if first.is_empty() { "No answer.".into() } else { first }),
        open: run.chat.as_ref().map(|c| format!("chat:{c}")).unwrap_or_default(), days: None, urgent: run.waiting > 0, prepared: None }
}

// ---------- the kept list ----------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct State { pub tasks: Vec<Task>, #[serde(default)] pub n: u64,
    /// TLD: "Pause all scheduled tasks" (Settings): nothing runs at its time; Run now still works
    #[serde(default)] pub paused: bool }

pub struct Tasks { file: Option<PathBuf>, st: Mutex<State> }

fn clean_text(s: &str, max: usize) -> String {
    crate::action_gate::clean(s).lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n").trim().chars().take(max).collect()
}

pub fn check(name: &str, instruction: &str, at: u32, days: &Days) -> Result<(String, String, Days), &'static str> {
    let (n, i) = (clean_text(name, 60).replace('\n', " "), clean_text(instruction, 2000));
    if n.is_empty() { return Err("no_name"); }
    if i.is_empty() { return Err("no_instruction"); }
    if at >= 24 * 60 { return Err("bad_time"); }
    let days = match days {
        Days::Pick { days } => {
            let mut v: Vec<u8> = days.iter().copied().filter(|d| *d < 7).collect();
            v.sort();
            v.dedup();
            // a day sent twice counts once; a number that isn't a day (7+) is a mistake
            if v.is_empty() || days.iter().any(|d| *d >= 7) { return Err("bad_days"); }
            Days::Pick { days: v }
        }
        d => d.clone(),
    };
    Ok((n, i, days))
}

impl Tasks {
    pub fn open(file: Option<PathBuf>) -> Self {
        let st = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { file, st: Mutex::new(st) }
    }
    fn keep(&self, s: &State) {
        let Some(f) = &self.file else { return };
        if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
        if let Ok(b) = serde_json::to_vec_pretty(s) { let _ = crate::phone_app::write_atomic(f, &b); }
    }
    pub fn list(&self) -> Vec<Task> { self.st.lock().unwrap().tasks.clone() }
    pub fn get(&self, id: &str) -> Option<Task> { self.st.lock().unwrap().tasks.iter().find(|t| t.id == id).cloned() }

    /// Add (id empty) or change a task. A changed time or days doesn't run a time that already passed today.
    pub fn save(&self, id: &str, name: &str, instruction: &str, at: u32, days: &Days, now: u64) -> Result<Task, &'static str> {
        let (name, instruction, days) = check(name, instruction, at, days)?;
        let mut s = self.st.lock().unwrap();
        let out = if id.is_empty() {
            if s.tasks.len() >= MAX_TASKS { return Err("too_many"); }
            s.n += 1;
            let t = Task { id: format!("t{now}-{}", s.n), name, instruction, at, days, on: true, made_ms: now, last_run_ms: 0, runs: vec![], archived: false };
            s.tasks.push(t.clone());
            t
        } else {
            let t = s.tasks.iter_mut().find(|t| t.id == id).ok_or("not_found")?;
            if t.at != at || t.days != days { t.made_ms = now; }
            t.name = name; t.instruction = instruction; t.at = at; t.days = days;
            t.clone()
        };
        self.keep(&s);
        Ok(out)
    }
    pub fn switch(&self, id: &str, on: bool, now: u64) -> Result<Task, &'static str> {
        let mut s = self.st.lock().unwrap();
        let t = s.tasks.iter_mut().find(|t| t.id == id).ok_or("not_found")?;
        // switched back on: a time missed while it was off is not run
        if on && !t.on { t.made_ms = now; }
        t.on = on;
        let out = t.clone();
        self.keep(&s);
        Ok(out)
    }
    pub fn delete(&self, id: &str) -> Option<Task> {
        let mut s = self.st.lock().unwrap();
        let i = s.tasks.iter().position(|t| t.id == id)?;
        let t = s.tasks.remove(i);
        self.keep(&s);
        Some(t)
    }
    /// Mark the time as taken BEFORE running (a crash mid-run never runs it twice), then record the result.
    pub fn start(&self, id: &str, slot: u64) -> bool {
        let mut s = self.st.lock().unwrap();
        let Some(t) = s.tasks.iter_mut().find(|t| t.id == id) else { return false };
        if t.last_run_ms >= slot { return false; }
        t.last_run_ms = slot;
        self.keep(&s);
        true
    }
    /// The run couldn't start (the engine was busy): the time is given back, to be tried again.
    pub fn unstart(&self, id: &str, before: u64) {
        let mut s = self.st.lock().unwrap();
        if let Some(t) = s.tasks.iter_mut().find(|t| t.id == id) { t.last_run_ms = before; }
        self.keep(&s);
    }
    pub fn paused(&self) -> bool { self.st.lock().unwrap().paused }
    pub fn set_paused(&self, on: bool) { let mut s = self.st.lock().unwrap(); s.paused = on; self.keep(&s); }
    /// Archive (or bring back). An archived task never runs; bringing it back doesn't run times missed meanwhile.
    pub fn archive(&self, id: &str, archived: bool, now: u64) -> Result<Task, &'static str> {
        let mut s = self.st.lock().unwrap();
        let t = s.tasks.iter_mut().find(|t| t.id == id).ok_or("not_found")?;
        if !archived && t.archived { t.made_ms = now; }
        t.archived = archived;
        let out = t.clone();
        self.keep(&s);
        Ok(out)
    }
    /// "Mark complete" on one run (found by its time): it moves to Resolved. Only Ali does this.
    pub fn complete(&self, id: &str, run_at: u64, now: u64) -> Result<(), &'static str> {
        let mut s = self.st.lock().unwrap();
        let t = s.tasks.iter_mut().find(|t| t.id == id).ok_or("not_found")?;
        let r = t.runs.iter_mut().find(|r| r.at_ms == run_at).ok_or("not_found")?;
        if r.done_ms == 0 { r.done_ms = now.max(1); }
        self.keep(&s);
        Ok(())
    }
    pub fn record(&self, id: &str, run: Run) {
        let mut s = self.st.lock().unwrap();
        if let Some(t) = s.tasks.iter_mut().find(|t| t.id == id) {
            t.runs.insert(0, run);
            t.runs.truncate(MAX_RUNS);
        }
        self.keep(&s);
    }
}

// ---------- TLD: the Tasks screen's lists, like Claude Duet (Ali's OK 2026-12-12) ----------

/// Where a run belongs. Waiting on you: Ali hasn't marked it complete AND it left steps for his Yes or it failed.
/// A run that only reported (nothing to decide) is resolved by itself. Marked complete → resolved.
pub fn run_waits(r: &Run) -> bool { r.done_ms == 0 && (!r.actions.is_empty() || r.waiting > 0 || r.failed) }

/// The five lists in one place: Waiting on you · Active · Upcoming · Resolved · All (= the four together), plus
/// Scheduled (every task not archived, with its switch) and Archived. `next` gives a task's next time (None = off,
/// archived or paused); `running` is the task running now.
pub fn board(tasks: &[Task], next: &dyn Fn(&Task) -> Option<u64>, running: Option<&str>, paused: bool) -> serde_json::Value {
    use serde_json::json;
    let item = |t: &Task, r: &Run| json!({ "task_id": t.id, "name": t.name, "at_ms": r.at_ms, "late": r.late, "answer": r.answer, "chat": r.chat,
        "actions": r.actions, "failed": r.failed, "done_ms": r.done_ms });
    let mut waiting: Vec<(u64, serde_json::Value)> = vec![];
    let mut resolved: Vec<(u64, serde_json::Value)> = vec![];
    for t in tasks {
        for r in &t.runs {
            if run_waits(r) { waiting.push((r.at_ms, item(t, r))); } else { resolved.push((r.done_ms.max(r.at_ms), item(t, r))); }
        }
    }
    waiting.sort_by(|a, b| b.0.cmp(&a.0));
    resolved.sort_by(|a, b| b.0.cmp(&a.0));
    resolved.truncate(30);
    let active: Vec<_> = tasks.iter().filter(|t| Some(t.id.as_str()) == running).map(|t| json!({ "task_id": t.id, "name": t.name })).collect();
    let mut upcoming: Vec<(u64, serde_json::Value)> = if paused { vec![] } else {
        tasks.iter().filter(|t| !t.archived && t.on && Some(t.id.as_str()) != running).filter_map(|t| next(t).map(|n| (n, json!({ "task_id": t.id, "name": t.name, "next_ms": n })))).collect()
    };
    upcoming.sort_by_key(|x| x.0);
    let scheduled: Vec<&str> = tasks.iter().filter(|t| !t.archived).map(|t| t.id.as_str()).collect();
    let archived: Vec<&str> = tasks.iter().filter(|t| t.archived).map(|t| t.id.as_str()).collect();
    let all = waiting.len() + active.len() + upcoming.len() + resolved.len();
    json!({
        "waiting": waiting.into_iter().map(|x| x.1).collect::<Vec<_>>(), "active": active,
        "upcoming": upcoming.into_iter().map(|x| x.1).collect::<Vec<_>>(), "resolved": resolved.into_iter().map(|x| x.1).collect::<Vec<_>>(),
        "all": all, "scheduled": scheduled, "archived": archived, "paused": paused,
    })
}
