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
use superapp_engine::status::{summarize, State};
use superapp_engine::supervisor::{Config, Event, Supervisor};

pub const DEFAULT_BUDGET_MB: u64 = 96 * 1024;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct EventOut {
    pub at_ms: u64,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_ms: Option<u64>,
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
pub fn status_from(installed: bool, events: &[(u64, Event)], run_from: usize, budget_mb: u64) -> StatusOut {
    let only: Vec<Event> = events[run_from.min(events.len())..].iter().map(|(_, e)| e.clone()).collect();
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
    let mut out: Vec<EventOut> = events.iter().map(|(t, e)| { let (k, a) = kind(e); EventOut { at_ms: *t, kind: k, after_ms: a } }).collect();
    if !installed {
        out.insert(0, EventOut { at_ms: 0, kind: "notInstalled", after_ms: None });
    }
    // Keep the list short: the screen shows the last few; "What happened" (later) keeps the full log on disk.
    let drop = out.len().saturating_sub(200);
    out.drain(..drop);
    StatusOut { state, after_ms, restarts: sum.restarts, used_mb: 0, budget_mb, models: Vec::new(), events: out }
}

/// Where to look for llama-server, in order. The first that exists wins.
/// 1. SUPERAPP_LLAMA_SERVER (for development and tests)  2. the app's data folder  3. next to the app.
pub fn find_server(env_path: Option<String>, data_dir: Option<&Path>, exe_dir: Option<&Path>) -> Option<PathBuf> {
    let name = if cfg!(windows) { "llama-server.exe" } else { "llama-server" };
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

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(8790)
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
        let Some(program) = self.program.clone() else { return };
        let mut th = self.thread.lock().unwrap();
        if th.as_ref().is_some_and(|h| !h.is_finished()) {
            return;
        }
        let port = free_port();
        let mut args = vec!["--host".to_string(), "127.0.0.1".to_string(), "--port".to_string(), port.to_string()];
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
        };
        {
            let mut i = self.inner.lock().unwrap();
            i.run_from = i.events.len();
        }
        let inner = self.inner.clone();
        let born = self.born;
        let sup = Supervisor::new(cfg).with_hook(Box::new(move |e| {
            inner.lock().unwrap().events.push((born.elapsed().as_millis() as u64, e.clone()));
        }));
        *self.stop.lock().unwrap() = Some(sup.stop_switch());
        let mut sup = sup;
        *th = Some(std::thread::Builder::new().name("engine".into()).spawn(move || sup.run_until_stopped()).expect("engine thread"));
    }

    /// "Try again" after the engine gave up: forget the old crashes and start fresh.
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
        let inner = self.inner.lock().unwrap();
        status_from(self.program.is_some(), &inner.events, inner.run_from, self.budget_mb)
    }
}

impl Drop for EngineHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}
