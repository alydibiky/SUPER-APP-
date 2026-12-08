//! S (strength tests, Ali's OK S-U1–S-U5, 2026-12-06): runs the generated questions on this laptop's
//! models, with and without tools, lets code grade every answer, and keeps the results (`strength.json`,
//! last 10 runs, `.tmp` + `.bak` like the other stores, and in the backups).
//! S-U3: "Run again" asks first on the screen; a model change since the last run shows a reminder.
//! S-U4: "Compare models": each model, with and without tools.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use superapp_engine::strength::{self, Question, AREAS, LEVELS};

/// Questions per area × level in one run (4 × 25 cells = 100 questions, each asked with and without tools).
pub const PER_CELL: usize = 4;
/// Until the first real run: the guess per answer (12 s; 200 answers ≈ 40 min), for the button.
pub const GUESS_MS: u64 = 12_000;
const KEEP: usize = 10;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell { pub right: u32, pub total: u32 }

impl Cell {
    /// Share right in whole percent (None when nothing was asked).
    pub fn pct(&self) -> Option<u32> {
        (self.total > 0).then(|| ((self.right as f64 * 100.0) / self.total as f64).round() as u32)
    }
}

/// `cells[area][level - 1]`, areas in `AREAS` order.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Table { pub cells: Vec<Vec<Cell>> }

impl Default for Table {
    fn default() -> Self { Table { cells: vec![vec![Cell::default(); LEVELS as usize]; AREAS.len()] } }
}

impl Table {
    pub fn add(&mut self, q: &Question, right: bool) {
        let a = AREAS.iter().position(|x| *x == q.area).unwrap_or(0);
        let c = &mut self.cells[a][q.level as usize - 1];
        c.total += 1;
        if right { c.right += 1; }
    }
    /// One area, all levels together (for "Without tools: 58 % maths").
    pub fn area(&self, area: &str) -> Cell {
        let a = AREAS.iter().position(|x| *x == area).unwrap_or(0);
        self.cells[a].iter().fold(Cell::default(), |s, c| Cell { right: s.right + c.right, total: s.total + c.total })
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ModelResult {
    /// "auto" = the app's own choice per question (the main table); else a model id (Compare models).
    pub model: String,
    pub with_tools: Table,
    pub without_tools: Table,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Run {
    /// "auto" (Run again) | "compare" (Compare models)
    pub kind: String,
    pub at_ms: u64,
    pub took_ms: u64,
    /// The models on this laptop at the time (sorted), and the app version: a change means "run again".
    pub models: Vec<String>,
    pub version: String,
    /// The questions can be made again from this seed (replay a failure exactly).
    pub seed: u64,
    pub per_cell: usize,
    /// false = stopped by Ali before the end (the table shows only what was asked).
    pub finished: bool,
    pub results: Vec<ModelResult>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct StrengthFile { pub runs: Vec<Run> }

/// Where a run is (the screen polls it).
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Progress { pub kind: String, pub done: usize, pub total: usize, pub model: String }

#[derive(Serialize, Clone, Debug)]
pub struct StrengthView {
    pub latest: Option<Run>,
    pub compare: Option<Run>,
    /// S-U3: the models or the app changed since the latest run.
    pub stale: bool,
    pub running: Option<Progress>,
    /// Minutes "Run again" should take (measured on the last run, else the guess).
    pub minutes: u64,
    /// Minutes "Compare models" should take for the models here now.
    pub compare_minutes: u64,
    pub models: Vec<String>,
}

pub struct StrengthStore {
    path: PathBuf,
    lock: Mutex<()>,
    pub progress: Mutex<Option<Progress>>,
    pub cancel: AtomicBool,
}

impl StrengthStore {
    pub fn new(path: PathBuf) -> Self { StrengthStore { path, lock: Mutex::new(()), progress: Mutex::new(None), cancel: AtomicBool::new(false) } }

    pub fn load(&self) -> StrengthFile {
        let read = |p: &PathBuf| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<StrengthFile>(&t).ok());
        read(&self.path).or_else(|| read(&self.path.with_extension("json.bak"))).unwrap_or_default()
    }

    fn save(&self, f: &StrengthFile) -> Result<(), String> {
        if let Some(d) = self.path.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(f).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        if self.path.exists() { let _ = std::fs::copy(&self.path, self.path.with_extension("json.bak")); }
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }

    pub fn add(&self, run: Run) -> Result<(), String> {
        let _g = self.lock.lock().unwrap();
        let mut f = self.load();
        f.runs.push(run);
        let n = f.runs.len();
        if n > KEEP { f.runs.drain(..n - KEEP); }
        self.save(&f)
    }

    pub fn view(&self, models: &[String], version: &str) -> StrengthView {
        let f = self.load();
        let latest = f.runs.iter().rev().find(|r| r.kind == "auto").cloned();
        let compare = f.runs.iter().rev().find(|r| r.kind == "compare").cloned();
        let mut now: Vec<String> = models.to_vec();
        now.sort();
        let stale = latest.as_ref().is_some_and(|r| r.models != now || r.version != version);
        let per_q = latest.as_ref().filter(|r| r.finished && r.took_ms > 0)
            .map(|r| r.took_ms / (2 * r.per_cell * AREAS.len() * LEVELS as usize) as u64).unwrap_or(GUESS_MS);
        let qs = (PER_CELL * AREAS.len() * LEVELS as usize) as u64;
        StrengthView {
            latest, compare, stale,
            running: self.progress.lock().unwrap().clone(),
            minutes: (2 * qs * per_q).div_ceil(60_000),
            compare_minutes: (2 * qs * per_q * now.len().max(1) as u64).div_ceil(60_000),
            models: now,
        }
    }
}

/// The question as the model gets it: the exam line asks for "Answer: …" at the end (in Arabic for Arabic).
pub fn asked(q: &Question) -> String { format!("{}{}", q.text, if q.arabic { strength::ASK_AR } else { strength::ASK_EN }) }

/// One run. `ask(question, model, tools)` returns the model's answer (None = no answer: counted wrong).
/// `models`: ["auto"] for Run again, the model ids for Compare. Stops between questions when `cancel` is set.
pub fn run(
    kind: &str, seed: u64, per_cell: usize, models: &[String],
    ask: &mut dyn FnMut(&Question, &str, bool) -> Option<String>,
    progress: &mut dyn FnMut(Progress), cancel: &AtomicBool,
) -> (Vec<ModelResult>, bool) {
    let qs = strength::test_set(seed, per_cell);
    let total = qs.len() * 2 * models.len();
    let mut done = 0;
    let mut out = Vec::new();
    for m in models {
        let mut r = ModelResult { model: m.clone(), with_tools: Table::default(), without_tools: Table::default() };
        for q in &qs {
            for tools in [true, false] {
                if cancel.load(Ordering::SeqCst) { out.push(r); return (out, false); }
                progress(Progress { kind: kind.into(), done, total, model: m.clone() });
                let right = ask(q, m, tools).is_some_and(|a| strength::grade(q, &a));
                if tools { r.with_tools.add(q, right) } else { r.without_tools.add(q, right) }
                done += 1;
            }
        }
        out.push(r);
    }
    progress(Progress { kind: kind.into(), done, total, model: String::new() });
    (out, true)
}
