//! Supervisor: starts the AI server, waits until it is healthy, watches it, and restarts it when it
//! crashes or stops answering, following the `CrashGuard` rules. Everything it does is written to an
//! event list, which the app shows in "What happened".

use crate::backoff::{CrashGuard, Decision, RestartPolicy};
use crate::health::is_healthy;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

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
}

pub struct Supervisor {
    cfg: Config,
    guard: CrashGuard,
    child: Option<Child>,
    start: Instant,
    pub events: Vec<Event>,
}

impl Supervisor {
    pub fn new(cfg: Config) -> Self {
        let guard = CrashGuard::new(cfg.policy);
        Supervisor { cfg, guard, child: None, start: Instant::now(), events: Vec::new() }
    }

    fn now_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    fn spawn(&mut self) -> bool {
        match Command::new(&self.cfg.program).args(&self.cfg.args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
            Ok(c) => {
                self.child = Some(c);
                self.events.push(Event::Started);
                true
            }
            Err(_) => {
                self.events.push(Event::Exited(None));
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
                    return Err(Event::Exited(st.code()));
                }
            }
            if is_healthy(self.cfg.port, Duration::from_millis(300)) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(Event::NeverHealthy);
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    /// Run for at most `limit`, then stop the server. Returns early if it gives up.
    pub fn run_for(&mut self, limit: Duration) {
        let end = Instant::now() + limit;
        'outer: while Instant::now() < end {
            if !self.spawn() {
                if !self.after_problem() {
                    break;
                }
                continue;
            }
            match self.wait_healthy() {
                Ok(()) => self.events.push(Event::Healthy),
                Err(e) => {
                    self.kill();
                    self.events.push(e);
                    if !self.after_problem() {
                        break;
                    }
                    continue;
                }
            }
            let mut fails = 0;
            while Instant::now() < end {
                std::thread::sleep(self.cfg.check_every);
                if let Some(c) = self.child.as_mut() {
                    if let Ok(Some(st)) = c.try_wait() {
                        self.child = None;
                        self.events.push(Event::Exited(st.code()));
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
                        self.events.push(Event::StoppedAnswering);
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
            self.events.push(Event::Stopped);
        }
    }

    /// Ask the crash guard what to do. Returns false when it is time to give up.
    fn after_problem(&mut self) -> bool {
        match self.guard.on_crash(self.now_ms()) {
            Decision::RestartAfter(ms) => {
                self.events.push(Event::Restarting { after_ms: ms });
                std::thread::sleep(Duration::from_millis(ms));
                true
            }
            Decision::GiveUp => {
                self.events.push(Event::GaveUp);
                false
            }
        }
    }
}
