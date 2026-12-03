//! Supervisor: starts the AI server, waits until it is healthy, watches it, and restarts it when it
//! crashes or stops answering, following the `CrashGuard` rules. Everything it does is written to an
//! event list, which the app shows in "What happened".

use crate::backoff::{CrashGuard, Decision, RestartPolicy};
use crate::health::is_healthy;
use crate::winjob::KillOnClose;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Called for every event the moment it happens, so the app window can show it live.
pub type EventHook = Box<dyn FnMut(&Event) + Send>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Started,
    Healthy,
    Exited(Option<i32>),
    StoppedAnswering,
    NeverHealthy,
    Restarting { after_ms: u64 },
    GaveUp,
    Stopped,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub program: String,
    pub args: Vec<String>,
    pub port: u16,
    pub startup_timeout: Duration,
    pub check_every: Duration,
    /// Failed health checks in a row before the server counts as "stopped answering".
    pub fails_allowed: u32,
    pub policy: RestartPolicy,
    /// Where the server's own messages (stdout + stderr) are saved. None = thrown away (tests).
    pub log_path: Option<PathBuf>,
    /// Folder the server starts in. llama.cpp also looks for its parts in this folder, so it is set
    /// on purpose (the engine's own folder) instead of whatever folder the app was started from.
    pub cwd: Option<PathBuf>,
    /// The start-up ladder: safer ways to start, tried in order when the server keeps closing
    /// BEFORE it was ever ready (rung 0 is `program` + `args` above). Empty = no ladder.
    pub fallbacks: Vec<Variant>,
}

/// One safer way to start the server (a rung of the start-up ladder).
#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    /// Short name for the log, e.g. "cpu engine".
    pub label: String,
    /// Another program (e.g. the CPU build); None = the same program.
    pub program: Option<String>,
    pub extra_args: Vec<String>,
    pub env: Vec<(String, String)>,
    /// Put the server in the Windows job object (it then dies with the app).
    pub use_job: bool,
}

/// Start-up failures in a row on one rung (before it was ever ready) before the next rung is tried.
pub const SWITCH_AFTER: u32 = 2;

/// The log is started afresh (old one kept as `.old`) once it passes this size, so it never fills the disk.
pub const LOG_MAX_BYTES: u64 = 2 * 1024 * 1024;

pub struct Supervisor {
    cfg: Config,
    guard: CrashGuard,
    child: Option<Child>,
    start: Instant,
    pub events: Vec<Event>,
    hook: Option<EventHook>,
    stop: Arc<AtomicBool>,
    job: Option<KillOnClose>,
    /// Current rung of the start-up ladder (0 = the normal way).
    rung: usize,
    rung_fails: u32,
    /// Once the server was ready on a rung, the app stays on that rung.
    ever_ready: bool,
}

impl Supervisor {
    pub fn new(cfg: Config) -> Self {
        let guard = CrashGuard::new(cfg.policy);
        Supervisor { cfg, guard, child: None, start: Instant::now(), events: Vec::new(), hook: None, stop: Arc::new(AtomicBool::new(false)), job: KillOnClose::new(), rung: 0, rung_fails: 0, ever_ready: false }
    }

    /// The rung in use: 0 = normal, 1 = the first fallback, …
    pub fn rung(&self) -> usize {
        self.rung
    }

    /// A start-up failed. After SWITCH_AFTER failures on one rung, move to the next one (if any)
    /// with a fresh crash count, so the ladder is never cut short by "too many crashes".
    fn startup_failed(&mut self) {
        if self.ever_ready || self.rung >= self.cfg.fallbacks.len() {
            return;
        }
        self.rung_fails += 1;
        if self.rung_fails >= SWITCH_AFTER {
            self.rung += 1;
            self.rung_fails = 0;
            self.guard = CrashGuard::new(self.cfg.policy);
            let label = self.cfg.fallbacks[self.rung - 1].label.clone();
            self.note(&format!("start-up ladder: trying rung {} ({label})", self.rung));
        }
    }

    /// Get told about every event as it happens (the app uses this for its status bar).
    pub fn with_hook(mut self, hook: EventHook) -> Self {
        self.hook = Some(hook);
        self
    }

    /// A switch another thread can flip to stop the supervisor (and the server) cleanly.
    pub fn stop_switch(&self) -> Arc<AtomicBool> {
        self.stop.clone()
    }

    fn emit(&mut self, e: Event) {
        if let Some(h) = self.hook.as_mut() {
            h(&e);
        }
        self.events.push(e);
    }

    fn stopping(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    /// Sleep in small steps so a stop request is noticed within ~50 ms, even during a 30 s wait.
    fn nap(&self, d: Duration) {
        let end = Instant::now() + d;
        while !self.stopping() {
            let now = Instant::now();
            if now >= end {
                break;
            }
            std::thread::sleep((end - now).min(Duration::from_millis(50)));
        }
    }

    fn now_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    /// Open the log for appending (rotating it when too big) and write a header for this start.
    fn open_log(&self) -> Option<File> {
        let path = self.cfg.log_path.as_ref()?;
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if std::fs::metadata(path).map(|m| m.len() > LOG_MAX_BYTES).unwrap_or(false) {
            let _ = std::fs::rename(path, path.with_extension("old.log"));
        }
        let mut f = OpenOptions::new().create(true).append(true).open(path).ok()?;
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = writeln!(f, "\n=== start (unix {secs}, rung {}): {} {}", self.rung, self.cfg.program, self.cfg.args.join(" "));
        Some(f)
    }

    /// Add one line to the log (exit codes etc.). Quietly does nothing without a log.
    fn note(&self, line: &str) {
        if let Some(path) = &self.cfg.log_path {
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
                let _ = writeln!(f, "=== {line}");
            }
        }
    }

    fn spawn(&mut self) -> bool {
        let (program, extra, env, use_job) = match self.rung.checked_sub(1).and_then(|i| self.cfg.fallbacks.get(i)) {
            Some(v) => (v.program.clone().unwrap_or_else(|| self.cfg.program.clone()), v.extra_args.clone(), v.env.clone(), v.use_job),
            None => (self.cfg.program.clone(), Vec::new(), Vec::new(), true),
        };
        let mut cmd = Command::new(&program);
        cmd.args(&self.cfg.args).args(&extra).envs(env).stdin(Stdio::null());
        if let Some(dir) = &self.cfg.cwd {
            cmd.current_dir(dir);
        }
        match self.open_log().and_then(|f| f.try_clone().ok().map(|g| (f, g))) {
            Some((out, err)) => cmd.stdout(Stdio::from(out)).stderr(Stdio::from(err)),
            None => cmd.stdout(Stdio::null()).stderr(Stdio::null()),
        };
        #[cfg(windows)]
        {
            // CREATE_NO_WINDOW (run quietly, no black window) + CREATE_NEW_PROCESS_GROUP (console Ctrl+C /
            // close signals aimed at others don't reach it). The same flags Jan uses to start llama.cpp
            // on Windows (janhq/jan, Apache-2.0, utils/src/system.rs; idea only, no code copied).
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000 | 0x0000_0200);
        }
        match cmd.spawn() {
            Ok(c) => {
                if use_job {
                    if let Some(j) = &self.job {
                        j.add(&c);
                    }
                }
                self.child = Some(c);
                self.emit(Event::Started);
                true
            }
            Err(e) => {
                self.note(&format!("could not start: {e}"));
                self.emit(Event::Exited(None));
                false
            }
        }
    }

    fn kill(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait(); // always reap, so no zombie processes are left behind
        }
    }

    /// Wait until healthy, or until the process exits or the start-up time runs out.
    fn wait_healthy(&mut self) -> Result<(), Event> {
        let deadline = Instant::now() + self.cfg.startup_timeout;
        loop {
            if let Some(c) = self.child.as_mut() {
                if let Ok(Some(st)) = c.try_wait() {
                    self.note(&format!("exited while starting, code {:?}", st.code()));
                    return Err(Event::Exited(st.code()));
                }
            }
            if is_healthy(self.cfg.port, Duration::from_millis(300)) {
                return Ok(());
            }
            if Instant::now() >= deadline || self.stopping() {
                return Err(Event::NeverHealthy);
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    /// Run for at most `limit`, then stop the server. Returns early if it gives up.
    pub fn run_for(&mut self, limit: Duration) {
        let end = Instant::now() + limit;
        self.run_while(&|| Instant::now() < end);
    }

    /// Run until the stop switch is flipped (the app does this when it closes).
    pub fn run_until_stopped(&mut self) {
        self.run_while(&|| true);
    }

    fn run_while(&mut self, more: &dyn Fn() -> bool) {
        let go = |s: &Self| more() && !s.stopping();
        'outer: while go(self) {
            if !self.spawn() {
                self.startup_failed();
                if !self.after_problem() {
                    break;
                }
                continue;
            }
            match self.wait_healthy() {
                Ok(()) => {
                    if !self.ever_ready && self.rung > 0 {
                        self.note(&format!("ready on rung {}", self.rung));
                    }
                    self.ever_ready = true;
                    self.emit(Event::Healthy)
                }
                Err(e) => {
                    self.kill();
                    if self.stopping() {
                        break;
                    }
                    self.startup_failed();
                    self.emit(e);
                    if !self.after_problem() {
                        break;
                    }
                    continue;
                }
            }
            let mut fails = 0;
            while go(self) {
                self.nap(self.cfg.check_every);
                if !go(self) {
                    break;
                }
                if let Some(c) = self.child.as_mut() {
                    if let Ok(Some(st)) = c.try_wait() {
                        self.child = None;
                        self.note(&format!("exited, code {:?}", st.code()));
                        self.emit(Event::Exited(st.code()));
                        if !self.after_problem() {
                            break 'outer;
                        }
                        continue 'outer;
                    }
                }
                if is_healthy(self.cfg.port, Duration::from_millis(300)) {
                    fails = 0;
                } else {
                    fails += 1;
                    if fails >= self.cfg.fails_allowed {
                        self.kill();
                        self.emit(Event::StoppedAnswering);
                        if !self.after_problem() {
                            break 'outer;
                        }
                        continue 'outer;
                    }
                }
            }
        }
        if self.child.is_some() {
            self.kill();
            self.emit(Event::Stopped);
        }
    }

    /// Ask the crash guard what to do. Returns false when it is time to give up.
    fn after_problem(&mut self) -> bool {
        match self.guard.on_crash(self.now_ms()) {
            Decision::RestartAfter(ms) => {
                self.emit(Event::Restarting { after_ms: ms });
                self.nap(Duration::from_millis(ms));
                true
            }
            Decision::GiveUp => {
                self.emit(Event::GaveUp);
                false
            }
        }
    }
}
