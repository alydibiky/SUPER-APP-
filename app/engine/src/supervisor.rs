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
}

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
}

impl Supervisor {
    pub fn new(cfg: Config) -> Self {
        let guard = CrashGuard::new(cfg.policy);
        Supervisor { cfg, guard, child: None, start: Instant::now(), events: Vec::new(), hook: None, stop: Arc::new(AtomicBool::new(false)), job: KillOnClose::new() }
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
        let _ = writeln!(f, "\n=== start (unix {secs}): {} {}", self.cfg.program, self.cfg.args.join(" "));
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
        let mut cmd = Command::new(&self.cfg.program);
        cmd.args(&self.cfg.args).stdin(Stdio::null());
        match self.open_log().and_then(|f| f.try_clone().ok().map(|g| (f, g))) {
            Some((out, err)) => cmd.stdout(Stdio::from(out)).stderr(Stdio::from(err)),
            None => cmd.stdout(Stdio::null()).stderr(Stdio::null()),
        };
        #[cfg(windows)]
        {
            // CREATE_NO_WINDOW: run quietly, with no black console window popping up.
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        match cmd.spawn() {
            Ok(c) => {
                if let Some(j) = &self.job {
                    j.add(&c);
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
                if !self.after_problem() {
                    break;
                }
                continue;
            }
            match self.wait_healthy() {
                Ok(()) => self.emit(Event::Healthy),
                Err(e) => {
                    self.kill();
                    if self.stopping() {
                        break;
                    }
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
