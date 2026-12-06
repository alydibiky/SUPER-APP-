//! W (first-run wizard, Ali's OK W-U1–W-U5, 2026-12-06): Welcome (language, your name) → Laptop check →
//! Your AI models. Kept in `<data>/settings/wizard.json` (so it is in the backups). W-U3: nothing downloads
//! before Ali taps; downloads resume and every file is checked (the Models desk does that). W-U4: the
//! Arabic model first, so he can chat soon; the big brain after it, in the background. W-U5: Settings
//! opens the wizard again.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;
use superapp_engine::catalog::Model;
use superapp_engine::choose::Job;
use superapp_engine::hardware::{self, Hw};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct WizardFile {
    pub done: bool,
    pub name: String,
    #[serde(default)]
    pub done_ms: u64,
}

pub struct WizardStore { path: PathBuf }

impl WizardStore {
    pub fn new(path: PathBuf) -> Self { WizardStore { path } }
    pub fn load(&self) -> WizardFile {
        let read = |p: &PathBuf| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok());
        read(&self.path).or_else(|| read(&self.path.with_extension("json.bak"))).unwrap_or_default()
    }
    /// The name as Ali typed it (trimmed, at most 60 characters, no line breaks).
    pub fn save(&self, name: &str, done: bool, now_ms: u64) -> Result<WizardFile, String> {
        let clean: String = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect();
        let f = WizardFile { done, name: clean, done_ms: if done { now_ms } else { 0 } };
        if let Some(d) = self.path.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(&f).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        if self.path.exists() { let _ = std::fs::copy(&self.path, self.path.with_extension("json.bak")); }
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())?;
        Ok(f)
    }
}

/// W-U4: the Arabic expert first, then the big brain (the first model the list gives each job).
pub fn order(catalog: &[Model]) -> Vec<String> {
    let first = |j: Job| catalog.iter().find(|m| m.helper_of.is_none() && m.jobs.contains(&j)).map(|m| m.id.clone());
    let mut v: Vec<String> = [first(Job::EgyptianArabic), first(Job::General)].into_iter().flatten().collect();
    v.dedup();
    v
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct RowOut { pub key: &'static str, pub mb: Option<u64>, pub name: Option<String>, pub state: &'static str, pub need_mb: Option<u64> }

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ModelOut {
    pub id: String, pub name: String, pub job: String, pub size_mb: u64, pub licence: String, pub note_en: String, pub note_ar: String,
    /// installed | downloading | paused | failed | missing (from the Models desk)
    pub state: String, pub have_mb: u64, pub eta_s: Option<u64>, pub error: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct WizardView {
    pub done: bool,
    pub name: String,
    pub rows: Vec<RowOut>,
    pub gpu_target_gb: u64,
    pub models: Vec<ModelOut>,
    pub total_mb: u64,
    /// The queue is running (W-U4).
    pub queue: bool,
}

pub fn view(f: &WizardFile, hw: &Hw, models: Vec<ModelOut>, queue: bool) -> WizardView {
    let total_mb: u64 = models.iter().map(|m| m.size_mb).sum();
    let need_mb: u64 = models.iter().filter(|m| m.state != "installed").map(|m| m.size_mb.saturating_sub(m.have_mb)).sum();
    let need = hardware::need_for(need_mb);
    let rows = hardware::check(hw, need).into_iter().map(|r| {
        let n = match r.key { "ram" => Some(need.ram_mb), "gpu_mem" => Some(need.gpu_mb), "disk" => Some(need.disk_mb), _ => None };
        RowOut { key: r.key, mb: r.mb, name: r.name, state: r.state, need_mb: n }
    }).collect();
    WizardView { done: f.done, name: f.name.clone(), rows, gpu_target_gb: hardware::GPU_TARGET_GB, models, total_mb, queue }
}

/// W-U4: download `ids` one after the other. `start(id)` begins one (Ok also when it is already there),
/// `state(id)` says (running, error). Stops at the first failure or when `stop()` says so.
/// Returns the ids finished.
pub fn run_queue(
    ids: &[String],
    start: &mut dyn FnMut(&str) -> Result<(), String>,
    state: &mut dyn FnMut(&str) -> (bool, Option<String>),
    stop: &dyn Fn() -> bool,
    tick: Duration,
) -> Result<Vec<String>, (String, String)> {
    let mut done = Vec::new();
    for id in ids {
        if stop() { break; }
        match start(id) {
            Ok(()) => {}
            Err(e) if e == "already_installed" => { done.push(id.clone()); continue; }
            Err(e) if e == "already_running" => {}
            Err(e) => return Err((id.clone(), e)),
        }
        loop {
            let (running, error) = state(id);
            if !running {
                if let Some(e) = error { return Err((id.clone(), e)); }
                break;
            }
            if stop() { return Ok(done); }
            std::thread::sleep(tick);
        }
        done.push(id.clone());
    }
    Ok(done)
}
