//! The Models screen's desk (agreed design: `docs/MODELS_SCREEN.md`). It joins the engine parts:
//! the model list (catalog), safe downloads, the automatic chooser and the engine's loaded models,
//! and keeps the "What the app decided" log (U6). Every decision here is code, and every one is logged.

use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use superapp_engine::catalog::{self, Model};
use superapp_engine::choose::{decide, ChooseError, Job, Why, ALL_JOBS};
use superapp_engine::download::{self, DlError, Fetch};
use superapp_engine::memory::Loaded;

/// One model as the screen shows it.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ItemOut {
    pub id: String,
    pub name: String,
    pub jobs: Vec<String>,
    pub helper_of: Option<String>,
    pub size_mb: u64,
    pub licence: String,
    pub note_en: String,
    pub note_ar: String,
    pub pinned: bool,
    /// "loaded" | "loading" | "installed" | "downloading" | "failed" | "paused" | "missing"
    pub state: &'static str,
    pub have_mb: u64,
    pub eta_s: Option<u64>,
    /// For "failed": no_space | checksum | size | network | disk | move
    pub error: String,
}

/// What the app would use for each job right now (the chooser, run for real).
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct PlanOut {
    pub job: String,
    pub model: Option<String>,
    /// "manual" | "best" | "fallback" | "" (none)
    pub why: &'static str,
    pub unload: Vec<String>,
    pub suggest: Option<String>,
    /// "" | "nothing_downloaded" | "manual_too_big" | "nothing_fits"
    pub error: &'static str,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct DecisionOut {
    pub at_ms: u64,
    /// download_started | download_paused | download_failed | arrived | engine_restarted | picked | automatic
    pub kind: &'static str,
    pub model: String,
    pub detail: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct ViewOut {
    pub items: Vec<ItemOut>,
    pub plans: Vec<PlanOut>,
    pub manual: Option<String>,
    pub log: Vec<DecisionOut>,
}

/// A download in progress (or stopped) in this session.
#[derive(Clone, Debug, Default)]
pub struct Dl {
    pub have: u64,
    pub total: u64,
    pub running: bool,
    pub error: Option<String>,
    /// Bytes per second, measured since this run started.
    pub speed: u64,
}

/// Reads free disk space (the app: Windows' own number; tests give their own).
pub type FreeFn = Arc<dyn Fn(&Path) -> Option<u64> + Send + Sync>;
/// Runs when a model has moved in (the app restarts the engine so it sees it).
pub type Arrived = Arc<dyn Fn(&str) + Send + Sync>;

const MB: u64 = 1024 * 1024;
const LOG_MAX: usize = 200;

/// The states, decided in one place. Order matters: what the engine reports wins, then a running
/// download, then a failure, then what is on disk.
pub fn item_state(
    loaded_state: Option<&str>,
    installed: bool,
    dl: Option<&Dl>,
    partial_bytes: u64,
) -> &'static str {
    match loaded_state {
        Some("loaded") => return "loaded",
        Some("loading") => return "loading",
        _ => {}
    }
    if let Some(d) = dl {
        if d.running {
            return "downloading";
        }
        if d.error.is_some() && !installed {
            return "failed";
        }
    }
    if installed {
        "installed"
    } else if partial_bytes > 0 {
        "paused"
    } else {
        "missing"
    }
}

/// Seconds left at the measured speed (None when unknown or nothing left to do).
pub fn eta(have: u64, total: u64, speed: u64) -> Option<u64> {
    if speed == 0 || have >= total {
        None
    } else {
        Some((total - have).div_ceil(speed))
    }
}

pub struct ModelsDesk {
    pub catalog: Vec<Model>,
    pub downloads_dir: PathBuf,
    pub models_dir: PathBuf,
    fetch: Arc<dyn Fetch + Send + Sync>,
    /// Free disk space reader (Windows' own number in the app; tests give their own).
    pub free: FreeFn,
    pub pause: Duration,
    born: Instant,
    dl: Arc<Mutex<HashMap<String, Dl>>>,
    cancels: Mutex<HashMap<String, Arc<AtomicBool>>>,
    manual: Mutex<Option<String>>,
    log: Arc<Mutex<Vec<DecisionOut>>>,
}

impl ModelsDesk {
    pub fn new(
        catalog: Vec<Model>,
        downloads_dir: PathBuf,
        models_dir: PathBuf,
        fetch: Arc<dyn Fetch + Send + Sync>,
    ) -> Self {
        ModelsDesk {
            catalog,
            downloads_dir,
            models_dir,
            fetch,
            free: Arc::new(download::free_space),
            pause: Duration::from_secs(3),
            born: Instant::now(),
            dl: Arc::new(Mutex::new(HashMap::new())),
            cancels: Mutex::new(HashMap::new()),
            manual: Mutex::new(None),
            log: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn note(
        log: &Arc<Mutex<Vec<DecisionOut>>>,
        born: Instant,
        kind: &'static str,
        model: &str,
        detail: String,
    ) {
        let mut l = log.lock().unwrap();
        l.push(DecisionOut {
            at_ms: born.elapsed().as_millis() as u64,
            kind,
            model: model.to_string(),
            detail,
        });
        let n = l.len();
        if n > LOG_MAX {
            l.drain(..n - LOG_MAX);
        }
    }

    /// Bytes already in `<downloads>/<id>/` (finished files and `.part` files).
    pub fn partial_bytes(&self, id: &str) -> u64 {
        std::fs::read_dir(self.downloads_dir.join(id))
            .map(|rd| {
                rd.flatten()
                    .filter_map(|e| e.metadata().ok())
                    .filter(|m| m.is_file())
                    .map(|m| m.len())
                    .sum()
            })
            .unwrap_or(0)
    }

    /// Write one line in "What the app decided" (used by the chat for each answer).
    pub fn log(&self, kind: &'static str, model: &str, detail: String) {
        Self::note(&self.log, self.born, kind, model, detail);
    }

    /// The whole screen in one answer. `loaded`: (id, state) from the engine.
    pub fn view(
        &self,
        loaded: &[(String, &str, Option<u64>)],
        budget_mb: u64,
        reserve_mb: u64,
    ) -> ViewOut {
        let dl = self.dl.lock().unwrap().clone();
        let installed = catalog::installed(&self.catalog, &self.models_dir);
        let items = self
            .catalog
            .iter()
            .map(|m| {
                let d = dl.get(&m.id);
                let inst = installed.iter().any(|(i, _)| i == &m.id);
                let partial = self.partial_bytes(&m.id);
                let state = item_state(
                    loaded
                        .iter()
                        .find(|(i, _, _)| i == &m.id)
                        .map(|(_, s, _)| *s),
                    inst,
                    d,
                    partial,
                );
                let have = match state {
                    "downloading" | "failed" => d.map_or(partial, |d| d.have),
                    "paused" => partial,
                    "missing" => 0,
                    _ => m.total_bytes(),
                };
                ItemOut {
                    id: m.id.clone(),
                    name: m.name.clone(),
                    jobs: m.jobs.iter().map(|j| format!("{j:?}")).collect(),
                    helper_of: m.helper_of.clone(),
                    size_mb: m.size_mb(),
                    licence: m.licence.clone(),
                    note_en: m.licence_note[0].clone(),
                    note_ar: m.licence_note[1].clone(),
                    pinned: m.pinned,
                    state,
                    have_mb: have / MB,
                    eta_s: if state == "downloading" {
                        d.and_then(|d| eta(d.have, d.total, d.speed))
                    } else {
                        None
                    },
                    error: if state == "failed" {
                        d.and_then(|d| d.error.clone()).unwrap_or_default()
                    } else {
                        String::new()
                    },
                }
            })
            .collect();
        let team = catalog::team(&self.catalog);
        let manual = self.manual.lock().unwrap().clone();
        let in_mem: Vec<Loaded> = loaded
            .iter()
            .filter(|(_, s, _)| *s == "loaded" || *s == "loading")
            .map(|(id, _, size)| Loaded {
                id: id.clone(),
                size_mb: size
                    .or_else(|| {
                        self.catalog
                            .iter()
                            .find(|m| &m.id == id)
                            .map(|m| m.size_mb())
                    })
                    .unwrap_or(0),
                pinned: self.catalog.iter().any(|m| &m.id == id && m.pinned),
                last_used: 0,
            })
            .collect();
        let plans = ALL_JOBS
            .iter()
            .map(|job| {
                plan_out(
                    *job,
                    decide(
                        *job,
                        &team,
                        &installed,
                        manual.as_deref(),
                        &in_mem,
                        budget_mb,
                        reserve_mb,
                    ),
                )
            })
            .collect();
        ViewOut {
            items,
            plans,
            manual,
            log: self.log.lock().unwrap().clone(),
        }
    }

    /// "Use a model yourself": Some(id) fixes it, None goes back to Automatic. Only listed models.
    pub fn pick(&self, id: Option<String>) -> Result<(), &'static str> {
        if let Some(i) = &id {
            if !self
                .catalog
                .iter()
                .any(|m| &m.id == i && m.helper_of.is_none())
            {
                return Err("unknown_model");
            }
        }
        let mut g = self.manual.lock().unwrap();
        if *g == id {
            return Ok(());
        }
        *g = id.clone();
        drop(g);
        match id {
            Some(i) => Self::note(&self.log, self.born, "picked", &i, String::new()),
            None => Self::note(&self.log, self.born, "automatic", "", String::new()),
        }
        Ok(())
    }

    /// Start (or resume) a download. Ali already said yes on the screen (ask first).
    /// `arrived` runs after the model is moved in (the app restarts the engine so it sees it).
    pub fn start_download(&self, id: &str, arrived: Arrived) -> Result<(), &'static str> {
        let model = self
            .catalog
            .iter()
            .find(|m| m.id == id)
            .ok_or("unknown_model")?
            .clone();
        if catalog::is_installed(&model, &self.models_dir) {
            return Err("already_installed");
        }
        {
            let d = self.dl.lock().unwrap();
            if d.get(id).is_some_and(|d| d.running) {
                return Err("already_running");
            }
        }
        // Room for everything still missing + the margin, checked before any byte moves.
        let have_now = self.partial_bytes(id);
        if let Some(free) = (self.free)(&self.downloads_dir) {
            if download::space_check(model.total_bytes(), have_now, free).is_err() {
                self.dl.lock().unwrap().insert(
                    id.to_string(),
                    Dl {
                        have: have_now,
                        total: model.total_bytes(),
                        running: false,
                        error: Some("no_space".into()),
                        speed: 0,
                    },
                );
                Self::note(
                    &self.log,
                    self.born,
                    "download_failed",
                    id,
                    "no_space".into(),
                );
                return Err("no_space");
            }
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancels
            .lock()
            .unwrap()
            .insert(id.to_string(), cancel.clone());
        self.dl.lock().unwrap().insert(
            id.to_string(),
            Dl {
                have: have_now,
                total: model.total_bytes(),
                running: true,
                error: None,
                speed: 0,
            },
        );
        Self::note(
            &self.log,
            self.born,
            "download_started",
            id,
            if have_now > 0 {
                format!("resume:{}", have_now / MB)
            } else {
                String::new()
            },
        );
        let (dl, log, born, fetch, pause, free) = (
            self.dl.clone(),
            self.log.clone(),
            self.born,
            self.fetch.clone(),
            self.pause,
            self.free.clone(),
        );
        let (downloads_dir, models_dir) = (self.downloads_dir.clone(), self.models_dir.clone());
        let id = id.to_string();
        std::thread::Builder::new()
            .name(format!("download-{id}"))
            .spawn(move || {
                let jobs = catalog::download_jobs(&model, &downloads_dir);
                let started = Instant::now();
                let mut done_before = 0u64; // bytes of the files already finished in this run
                let mut result: Result<(), DlError> = Ok(());
                for job in &jobs {
                    if let Some(parent) = job.dest.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let base = done_before;
                    let mut progress = |have: u64, _total: u64| {
                        let mut g = dl.lock().unwrap();
                        if let Some(d) = g.get_mut(&id) {
                            d.have = base + have;
                            let secs = started.elapsed().as_secs_f64();
                            d.speed = if secs > 0.5 {
                                ((d.have.saturating_sub(have_now)) as f64 / secs) as u64
                            } else {
                                0
                            };
                        }
                    };
                    match download::download(
                        job,
                        fetch.as_ref(),
                        free(&downloads_dir),
                        &cancel,
                        pause,
                        &mut progress,
                    ) {
                        Ok(_) => done_before += job.size,
                        Err(e) => {
                            result = Err(e);
                            break;
                        }
                    }
                }
                // Finish everything (move in, notes, engine restart) BEFORE saying "not running": otherwise the
                // screen (and a second start) could see a finished download whose model has not arrived yet.
                // (Found by the Windows build: "picked" was logged before "arrived".)
                let set = |error: Option<String>, have: Option<u64>| {
                    let mut g = dl.lock().unwrap();
                    let d = g.entry(id.clone()).or_default();
                    d.error = error;
                    if let Some(h) = have {
                        d.have = h;
                    }
                };
                match result {
                    Ok(()) => match catalog::move_in(&model, &downloads_dir, &models_dir) {
                        Ok(_) => {
                            set(None, Some(model.total_bytes()));
                            let _ = std::fs::remove_dir(downloads_dir.join(&id)); // empty after the move; ignore if not
                            Self::note(&log, born, "arrived", &id, String::new());
                            arrived(&id);
                            Self::note(&log, born, "engine_restarted", &id, String::new());
                        }
                        Err(e) => {
                            set(Some("move".into()), None);
                            Self::note(&log, born, "download_failed", &id, format!("move: {e}"));
                        }
                    },
                    Err(DlError::Cancelled { have }) => {
                        set(None, None);
                        Self::note(&log, born, "download_paused", &id, format!("{}", have / MB));
                    }
                    Err(e) => {
                        let code = match &e {
                            DlError::NoSpace { .. } => "no_space",
                            DlError::ChecksumMismatch { .. } => "checksum",
                            DlError::SizeMismatch { .. } => "size",
                            DlError::Network(_) => "network",
                            _ => "disk",
                        };
                        set(Some(code.into()), None);
                        Self::note(&log, born, "download_failed", &id, format!("{code}: {e:?}"));
                    }
                }
                dl.lock().unwrap().entry(id.clone()).or_default().running = false;
                // last
            })
            .map_err(|_| "no_thread")?;
        Ok(())
    }

    /// Pause: the `.part` stays, so the next start resumes from there.
    pub fn pause_download(&self, id: &str) -> bool {
        match self.cancels.lock().unwrap().get(id) {
            Some(c) => {
                c.store(true, Ordering::SeqCst);
                true
            }
            None => false,
        }
    }

    pub fn download_state(&self, id: &str) -> Option<Dl> {
        self.dl.lock().unwrap().get(id).cloned()
    }
}

fn plan_out(job: Job, r: Result<superapp_engine::choose::Decision, ChooseError>) -> PlanOut {
    let job = format!("{job:?}");
    match r {
        Ok(d) => PlanOut {
            job,
            model: Some(d.model),
            why: match d.why {
                Why::Manual => "manual",
                Why::Best => "best",
                Why::Fallback => "fallback",
            },
            unload: d.unload,
            suggest: d.suggest_download,
            error: "",
        },
        Err(e) => PlanOut {
            job,
            model: None,
            why: "",
            unload: vec![],
            suggest: None,
            error: match e {
                ChooseError::NothingDownloaded => "nothing_downloaded",
                ChooseError::ManualDoesNotFit { .. } => "manual_too_big",
                ChooseError::NothingFits { .. } => "nothing_fits",
            },
        },
    }
}
