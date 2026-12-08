//! "What happened" (A-U1, A-U2, A-U5; Ali's OK 2026-12-06): one list of what the app did — files made,
//! facts remembered or forgotten, prices Ali said No to, code results saved, internet look-ups, model
//! switches, backups. Kept on this laptop only, for 12 months.
//!
//! Exact parts by code (tested in tests/activity_store.rs):
//! - one JSON line per event, in a file per local month (`activity/2026-12.jsonl`), only ever appended;
//!   a damaged line is skipped, never the whole month;
//! - `from_note` is the one shared place where a tool's result becomes a log line (no screen decides);
//! - `prune` removes month files older than 12 months (Ali's A-U5); nothing else is ever deleted;
//! - `local` gives the laptop's own date and time (the 09:15 backup and the day headings use it).

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;

pub const KEEP_MONTHS: i32 = 12;
pub const KINDS: &[&str] = &["files", "memory", "money", "internet", "models", "backups"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct Event {
    pub ms: u64,
    /// files | memory | internet | models | backups
    pub kind: String,
    /// What happened, short: file_made, remembered, forgot, price_no, code_saved, web, model, backup, restore …
    pub what: String,
    /// The main words (a file name, a fact, a question, a model).
    pub text: String,
    /// A second line (5 formulas ✓, 2 sources, 6.1 s, 3.2 MB …), already in plain words from code.
    #[serde(default)]
    pub detail: String,
    /// A money file or a price: shown under the "Money" filter too.
    #[serde(default)]
    pub money: bool,
    /// Open: a saved file's full path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Undo: the memory facts this event saved (to the trash) or forgot (put back).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<u64>,
    /// Undo (DS2b): the assistant this event saved (Undo moves it to the assistants' trash).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assistant: Option<String>,
}

/// The laptop's own date and time for `ms`: ("2026-12-05", "0915", "2026-12", days since 1970).
pub fn local(ms: u64) -> (String, String, String, i64) {
    let ts = jiff::Timestamp::from_millisecond(ms as i64).unwrap_or(jiff::Timestamp::UNIX_EPOCH);
    let z = ts.to_zoned_datetime(jiff::tz::TimeZone::system());
    let d = z.date();
    let days = (d - jiff::civil::date(1970, 1, 1)).get_days() as i64;
    (format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day()), format!("{:02}{:02}", z.hour(), z.minute()), format!("{:04}-{:02}", d.year(), d.month()), days)
}

pub struct ActivityStore { pub dir: PathBuf }

impl ActivityStore {
    pub fn new(dir: PathBuf) -> Self { Self { dir } }

    /// Append one event to its month's file. A disk error is returned but never stops the app's work.
    pub fn add(&self, e: &Event, month: &str) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(self.dir.join(format!("{month}.jsonl"))).map_err(|e| e.to_string())?;
        let mut line = serde_json::to_vec(e).map_err(|e| e.to_string())?;
        line.push(b'\n');
        f.write_all(&line).map_err(|e| e.to_string())
    }

    /// `add` with the laptop's own month.
    pub fn record(&self, e: Event) { let m = local(e.ms).2; let _ = self.add(&e, &m); }

    fn months(&self) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(&self.dir).into_iter().flatten().flatten()
            .filter_map(|e| { let n = e.file_name().to_string_lossy().into_owned(); let m = n.strip_suffix(".jsonl")?.to_string(); month_num(&m).map(|_| m) })
            .collect();
        v.sort();
        v
    }

    /// Newest first. `filter`: "" / "all" or one of KINDS ("money" = money events of any kind);
    /// `query`: every word must be in the text or detail (case and spaces ignored). At most `limit`.
    pub fn list(&self, filter: &str, query: &str, limit: usize) -> Vec<Event> {
        let words: Vec<String> = superapp_engine::jobs::clean(query).split_whitespace().map(str::to_string).collect();
        let mut out = vec![];
        for m in self.months().into_iter().rev() {
            let Ok(s) = std::fs::read_to_string(self.dir.join(format!("{m}.jsonl"))) else { continue };
            let mut evs: Vec<Event> = s.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
            evs.sort_by_key(|e| std::cmp::Reverse(e.ms));
            for e in evs {
                let ok_kind = match filter { "" | "all" => true, "money" => e.money, k => e.kind == k };
                if !ok_kind { continue; }
                if !words.is_empty() { let h = superapp_engine::jobs::clean(&format!("{} {}", e.text, e.detail)); if !words.iter().all(|w| h.contains(w.as_str())) { continue; } }
                out.push(e);
                if out.len() >= limit { return out; }
            }
        }
        out
    }

    /// A-U5: remove month files older than KEEP_MONTHS before `this_month` ("2026-12"). Returns how many.
    pub fn prune(&self, this_month: &str) -> usize {
        let Some(now) = month_num(this_month) else { return 0 };
        let mut n = 0;
        for m in self.months() {
            if month_num(&m).is_some_and(|x| now - x >= KEEP_MONTHS) && std::fs::remove_file(self.dir.join(format!("{m}.jsonl"))).is_ok() { n += 1; }
        }
        n
    }
}

/// "2026-12" → months since year 0; anything else → None.
fn month_num(m: &str) -> Option<i32> {
    let (y, mo) = m.split_once('-')?;
    if y.len() != 4 || mo.len() != 2 { return None; }
    let (y, mo): (i32, i32) = (y.parse().ok()?, mo.parse().ok()?);
    (1..=12).contains(&mo).then_some(y * 12 + mo - 1)
}

/// The one shared place where a tool's result becomes a "What happened" line (None = not logged:
/// maths, recall, refusals — they change nothing on the laptop).
pub fn from_note(n: &crate::tool_box::ToolNote, ms: u64) -> Option<Event> {
    let ev = |kind: &str, what: &str, text: String, detail: String| Event { ms, kind: kind.into(), what: what.into(), text, detail, ..Default::default() };
    match (n.tool.as_str(), n.output.as_str()) {
        ("make_file", "saved" | "saved_with_failures") => {
            let f = n.file.as_ref()?;
            let detail = if !f.failed.is_empty() { format!("{} of {} formulas checked", f.formulas_ok, f.formulas) } else if f.formulas > 0 { format!("{} formulas ✓", f.formulas) } else { String::new() };
            let total = f.money.last().map(|m| format!("{} {}", m[0], m[1]));
            let detail = [Some(detail), total, (!f.money.is_empty()).then(|| "you tapped Looks right".to_string())].into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
            Some(Event { money: !f.money.is_empty(), path: Some(f.path.clone()), ..ev("files", "file_made", f.name.clone(), detail) })
        }
        ("remember", "saved") => {
            let price = crate::memory_store::is_price(&n.input);
            Some(Event { money: price, ids: n.memory_id.into_iter().collect(), ..ev("memory", "remembered", n.input.clone(), if price { "you tapped Remember".into() } else { String::new() }) })
        }
        ("save_assistant", "saved") => Some(Event { assistant: Some(n.group.clone()), ..ev("memory", "assistant_saved", n.input.clone(), "you tapped Save".into()) }),
        ("remember", "price_no") => Some(Event { money: true, ..ev("memory", "price_no", n.input.clone(), "you tapped No".into()) }),
        ("forget", "forgot") => Some(Event { ids: n.forgot.clone(), ..ev("memory", "forgot", n.input.clone(), format!("{} facts, in the Memory trash", n.forgot.len())) }),
        ("run_code", o) if o.starts_with("saved:") => {
            let c = n.code.as_ref()?;
            Some(Event { path: c.saved.first().cloned(), ..ev("files", "code_saved", n.input.clone(), format!("{} files saved", c.saved.len())) })
        }
        _ => None,
    }
}
