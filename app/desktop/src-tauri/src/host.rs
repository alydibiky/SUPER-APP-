//! Engine host: finds the AI server, runs the supervisor in a background thread, keeps a live copy
//! of what happened, and turns it into the status the screens show. No Tauri code here, so it can be
//! tested on its own.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use superapp_engine::backoff::RestartPolicy;
use superapp_engine::router::{Backend, HttpRouter, LoadError, Manager, ModelState};
use superapp_engine::status::{summarize, State};
use superapp_engine::supervisor::{Config, Event, Supervisor, Variant};

pub const DEFAULT_BUDGET_MB: u64 = 96 * 1024;
/// Kept free for Windows and the app itself (Team P plan: 4 GB).
pub const DEFAULT_RESERVE_MB: u64 = 4 * 1024;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct EventOut {
    pub at_ms: u64,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_ms: Option<u64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ModelOut {
    pub id: String,
    /// "unloaded" | "loading" | "loaded" | "failed"
    pub state: &'static str,
    pub size_mb: Option<u64>,
    pub pinned: bool,
}

/// Turn a load error into a short code + the facts the screen needs to explain it in both languages.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct LoadOut {
    pub ok: bool,
    /// "" | "unknown" | "size_unknown" | "too_big" | "pinned_in_the_way" | "broken" | "timed_out" | "engine" | "not_running"
    pub error: &'static str,
    pub unloaded: Vec<String>,
    pub took_ms: u64,
    pub need_mb: u64,
    pub usable_mb: u64,
    pub detail: String,
}

pub fn load_out(r: Result<superapp_engine::router::LoadReport, LoadError>) -> LoadOut {
    use superapp_engine::memory::PlanError;
    let mut o = LoadOut {
        ok: false,
        error: "",
        unloaded: vec![],
        took_ms: 0,
        need_mb: 0,
        usable_mb: 0,
        detail: String::new(),
    };
    match r {
        Ok(rep) => {
            o.ok = true;
            o.unloaded = rep.unloaded;
            o.took_ms = rep.took_ms;
        }
        Err(LoadError::UnknownModel(id)) => {
            o.error = "unknown";
            o.detail = id;
        }
        Err(LoadError::SizeUnknown(id)) => {
            o.error = "size_unknown";
            o.detail = id;
        }
        Err(LoadError::WontFit(PlanError::TooBig { need_mb, usable_mb })) => {
            o.error = "too_big";
            o.need_mb = need_mb;
            o.usable_mb = usable_mb;
        }
        Err(LoadError::WontFit(PlanError::PinnedInTheWay {
            need_mb,
            free_after_unpinned_mb,
        })) => {
            o.error = "pinned_in_the_way";
            o.need_mb = need_mb;
            o.usable_mb = free_after_unpinned_mb;
        }
        Err(LoadError::Broken(id)) => {
            o.error = "broken";
            o.detail = id;
        }
        Err(LoadError::TimedOut(id)) => {
            o.error = "timed_out";
            o.detail = id;
        }
        Err(LoadError::Engine(e)) => {
            o.error = "engine";
            o.detail = e;
        }
    }
    o
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct StatusOut {
    pub state: &'static str,
    pub after_ms: u64,
    pub restarts: u32,
    pub used_mb: u64,
    pub budget_mb: u64,
    pub models: Vec<String>,
    pub events: Vec<EventOut>,
}

fn kind(e: &Event) -> (&'static str, Option<u64>) {
    match e {
        Event::Started => ("started", None),
        Event::Healthy => ("healthy", None),
        Event::Exited(_) => ("exited", None),
        Event::StoppedAnswering => ("stoppedAnswering", None),
        Event::NeverHealthy => ("neverHealthy", None),
        Event::Restarting { after_ms } => ("restarting", Some(*after_ms)),
        Event::GaveUp => ("gaveUp", None),
        Event::Stopped => ("stopped", None),
    }
}

/// The exact status the screen shows, worked out from the events (shared rule in `superapp_engine::status`).
/// `run_from` is where the current run starts in the list: after "Try again", older crashes and the old
/// "gave up" stay in the history but no longer decide the state.
pub fn status_from(
    installed: bool,
    events: &[(u64, Event)],
    run_from: usize,
    budget_mb: u64,
) -> StatusOut {
    let only: Vec<Event> = events[run_from.min(events.len())..]
        .iter()
        .map(|(_, e)| e.clone())
        .collect();
    let sum = summarize(&only);
    let (state, after_ms) = if !installed {
        ("not_installed", 0)
    } else {
        match sum.state {
            State::NotInstalled => ("not_installed", 0),
            State::Starting => ("starting", 0),
            State::Ready => ("ready", 0),
            State::Restarting { after_ms } => ("restarting", after_ms),
            State::GaveUp => ("gave_up", 0),
            State::Stopped => ("stopped", 0),
        }
    };
    let mut out: Vec<EventOut> = events
        .iter()
        .map(|(t, e)| {
            let (k, a) = kind(e);
            EventOut {
                at_ms: *t,
                kind: k,
                after_ms: a,
            }
        })
        .collect();
    if !installed {
        out.insert(
            0,
            EventOut {
                at_ms: 0,
                kind: "notInstalled",
                after_ms: None,
            },
        );
    }
    // Keep the list short: the screen shows the last few; "What happened" (later) keeps the full log on disk.
    let drop = out.len().saturating_sub(200);
    out.drain(..drop);
    StatusOut {
        state,
        after_ms,
        restarts: sum.restarts,
        used_mb: 0,
        budget_mb,
        models: Vec::new(),
        events: out,
    }
}

/// Where to look for llama-server, in order. The first that exists wins.
/// 1. SUPERAPP_LLAMA_SERVER (for development and tests)  2. the app's data folder  3. next to the app.
pub fn find_server(
    env_path: Option<String>,
    data_dir: Option<&Path>,
    exe_dir: Option<&Path>,
) -> Option<PathBuf> {
    let name = if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    };
    let mut tries: Vec<PathBuf> = Vec::new();
    if let Some(p) = env_path.filter(|p| !p.trim().is_empty()) {
        tries.push(PathBuf::from(p.trim()));
    }
    if let Some(d) = data_dir {
        tries.push(d.join("engine").join(name));
    }
    if let Some(d) = exe_dir {
        tries.push(d.join("engine").join(name));
    }
    tries.into_iter().find(|p| p.is_file())
}

/// The start-up ladder for a server at `program` (PX13, 2026-12-03: the Vulkan engine closed ~3 s after
/// every start inside the app, but ran fine started by hand). Rung 0 = normal (Vulkan, job object);
/// 1 = without the job object; 2 = the CPU-only build in `engine-cpu/` next to `engine/`, if shipped.
/// Every rung starts in the engine's own folder (llama.cpp also loads its parts from the current folder).
pub fn ladder_for(program: &Path) -> (Option<PathBuf>, Vec<Variant>) {
    let cwd = program.parent().map(Path::to_path_buf);
    let mut rungs = vec![Variant {
        label: "without the job object".into(),
        program: None,
        extra_args: vec![],
        env: vec![],
        use_job: false,
    }];
    let cpu = program.parent().and_then(Path::parent).map(|d| {
        d.join("engine-cpu")
            .join(program.file_name().unwrap_or_default())
    });
    if let Some(cpu) = cpu.filter(|p| p.is_file()) {
        rungs.push(Variant {
            label: "cpu engine (slower, no graphics chip)".into(),
            program: Some(cpu.to_string_lossy().into_owned()),
            extra_args: vec![],
            env: vec![],
            use_job: true,
        });
    }
    (cwd, rungs)
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .unwrap_or(8790)
}

#[derive(Default)]
struct Inner {
    events: Vec<(u64, Event)>,
    run_from: usize,
}

pub struct EngineHost {
    program: Option<PathBuf>,
    extra_args: Vec<String>,
    budget_mb: u64,
    pub reserve_mb: u64,
    /// Folder with the GGUF model files (router mode). None = plain single-server mode (tests).
    pub models_dir: Option<PathBuf>,
    pub pinned: Vec<String>,
    /// The engine's own messages are saved here (`<app data>/logs/engine.log`), so a crash can be explained.
    pub log_path: Option<PathBuf>,
    port: Mutex<Option<u16>>,
    manager: Mutex<Option<Manager<HttpRouter>>>,
    born: Instant,
    inner: Arc<Mutex<Inner>>,
    stop: Mutex<Option<Arc<AtomicBool>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
    pub policy: RestartPolicy,
    /// How often to ask the server "are you OK?" (2 s in the app; tests use less).
    pub check_every: Duration,
}

impl EngineHost {
    pub fn new(program: Option<PathBuf>, extra_args: Vec<String>, budget_mb: u64) -> Self {
        EngineHost {
            program,
            extra_args,
            budget_mb,
            reserve_mb: DEFAULT_RESERVE_MB,
            models_dir: None,
            pinned: Vec::new(),
            log_path: None,
            port: Mutex::new(None),
            manager: Mutex::new(None),
            born: Instant::now(),
            inner: Arc::new(Mutex::new(Inner::default())),
            stop: Mutex::new(None),
            thread: Mutex::new(None),
            policy: RestartPolicy::default(),
            check_every: Duration::from_secs(2),
        }
    }

    /// Start the supervisor in the background. Does nothing if no server is installed or one is running.
    pub fn start(&self) {
        let Some(program) = self.program.clone() else {
            return;
        };
        let mut th = self.thread.lock().unwrap();
        if th.as_ref().is_some_and(|h| !h.is_finished()) {
            return;
        }
        let port = free_port();
        let mut args = vec![
            "--host".to_string(),
            "127.0.0.1".to_string(),
            "--port".to_string(),
            port.to_string(),
        ];
        if let Some(dir) = &self.models_dir {
            let _ = std::fs::create_dir_all(dir);
            // Router mode. The router's own unloading is off: the app's planner is the one decider.
            for a in [
                "--models-dir",
                &dir.to_string_lossy(),
                "--models-max",
                "0",
                "--no-models-autoload",
            ] {
                args.push(a.to_string());
            }
            // R3: the meaning model needs its own settings (embeddings on). Written only when it is
            // installed: a preset for a missing model would show up as a broken model.
            if let Some(file) = superapp_engine::meaning::installed_file(dir) {
                let preset = dir.with_file_name("router_preset.ini");
                if std::fs::write(&preset, superapp_engine::meaning::router_preset(&file)).is_ok() {
                    args.push("--models-preset".to_string());
                    args.push(preset.to_string_lossy().into_owned());
                }
            }
            let mut m = Manager::new(
                HttpRouter {
                    port,
                    timeout: Duration::from_secs(10),
                    base_dir: dir.clone(),
                },
                self.budget_mb,
                self.reserve_mb,
            );
            m.pinned = self.pinned.iter().cloned().collect();
            *self.manager.lock().unwrap() = Some(m);
        }
        *self.port.lock().unwrap() = Some(port);
        args.extend(self.extra_args.iter().cloned());
        let cfg = Config {
            program: program.to_string_lossy().into_owned(),
            args,
            port,
            // Loading a big model can take a while on first start.
            startup_timeout: Duration::from_secs(120),
            check_every: self.check_every,
            fails_allowed: 3,
            policy: self.policy,
            log_path: self.log_path.clone(),
            cwd: ladder_for(&program).0,
            fallbacks: ladder_for(&program).1,
        };
        {
            let mut i = self.inner.lock().unwrap();
            i.run_from = i.events.len();
        }
        let inner = self.inner.clone();
        let born = self.born;
        let sup = Supervisor::new(cfg).with_hook(Box::new(move |e| {
            inner
                .lock()
                .unwrap()
                .events
                .push((born.elapsed().as_millis() as u64, e.clone()));
        }));
        *self.stop.lock().unwrap() = Some(sup.stop_switch());
        let mut sup = sup;
        *th = Some(
            std::thread::Builder::new()
                .name("engine".into())
                .spawn(move || sup.run_until_stopped())
                .expect("engine thread"),
        );
    }

    /// "Try again" after the engine gave up: forget the old crashes and start fresh.
    pub fn budget_mb(&self) -> u64 {
        self.budget_mb
    }

    pub fn try_again(&self) {
        self.shutdown();
        self.start();
    }

    /// Stop the server and wait for the thread to finish (called when the app closes).
    pub fn shutdown(&self) {
        if let Some(s) = self.stop.lock().unwrap().take() {
            s.store(true, Ordering::SeqCst);
        }
        if let Some(h) = self.thread.lock().unwrap().take() {
            let _ = h.join();
        }
    }

    pub fn status(&self) -> StatusOut {
        let mut out = {
            let inner = self.inner.lock().unwrap();
            status_from(
                self.program.is_some(),
                &inner.events,
                inner.run_from,
                self.budget_mb,
            )
        };
        if out.state == "ready" {
            if let Some(list) = self.list_quick() {
                let (used, ids) = Manager::<HttpRouter>::in_use(&list);
                out.used_mb = used;
                out.models = ids;
            }
        }
        out
    }

    /// Ask the router for its model list with a short timeout (the screen asks every 2 s).
    fn list_quick(&self) -> Option<Vec<superapp_engine::router::ModelInfo>> {
        let port = (*self.port.lock().unwrap())?;
        let dir = self.models_dir.clone()?;
        HttpRouter {
            port,
            timeout: Duration::from_millis(800),
            base_dir: dir,
        }
        .list()
        .ok()
    }

    /// The port the engine listens on (127.0.0.1 only), once started.
    pub fn port(&self) -> Option<u16> {
        *self.port.lock().unwrap()
    }

    /// Every model in the models folder, with its state and size.
    pub fn models(&self) -> Vec<ModelOut> {
        let list = self.list_quick().unwrap_or_default();
        list.into_iter()
            .map(|m| ModelOut {
                pinned: self.pinned.contains(&m.id),
                state: match m.state {
                    ModelState::Unloaded => "unloaded",
                    ModelState::Loading => "loading",
                    ModelState::Loaded => "loaded",
                    ModelState::Failed => "failed",
                },
                size_mb: m.size_mb,
                id: m.id,
            })
            .collect()
    }

    /// Load a model, unloading others first if the plan says so. Can take a while: call off the UI thread.
    pub fn load(&self, id: &str) -> LoadOut {
        if self.status().state != "ready" {
            return LoadOut {
                ok: false,
                error: "not_running",
                unloaded: vec![],
                took_ms: 0,
                need_mb: 0,
                usable_mb: 0,
                detail: String::new(),
            };
        }
        let mut g = self.manager.lock().unwrap();
        match g.as_mut() {
            Some(m) => load_out(m.ensure_loaded(id)),
            None => LoadOut {
                ok: false,
                error: "not_running",
                unloaded: vec![],
                took_ms: 0,
                need_mb: 0,
                usable_mb: 0,
                detail: String::new(),
            },
        }
    }

    pub fn unload(&self, id: &str) -> LoadOut {
        let mut g = self.manager.lock().unwrap();
        match g.as_mut() {
            Some(m) => load_out(m.unload(id).map(|_| superapp_engine::router::LoadReport {
                unloaded: vec![id.to_string()],
                took_ms: 0,
            })),
            None => LoadOut {
                ok: false,
                error: "not_running",
                unloaded: vec![],
                took_ms: 0,
                need_mb: 0,
                usable_mb: 0,
                detail: String::new(),
            },
        }
    }
}

impl Drop for EngineHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}
