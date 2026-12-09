//! The engine as a quiet background service on Windows: starts when Ali signs in, repairs itself,
//! and can be removed again exactly.
//!
//! This file only DECIDES and WRITES the set-up (task XML, command lines, the steps to run). It runs
//! nothing itself: the app runs the steps, after asking Ali (CLAUDE.md: ask before install).
//!
//! Which way (Microsoft docs, checked 2026-12-08):
//! - **Per-user Scheduled Task (chosen).** A logon trigger for your own user, `LogonType` =
//!   `InteractiveToken`, `RunLevel` = `LeastPrivilege` needs no admin; only boot triggers are limited to
//!   Administrators (TaskFolder.RegisterTask docs). Asking for `HighestAvailable` is what gives
//!   "Access is denied", so we never do. The task also has a restart rule built in (`RestartOnFailure`:
//!   Count ≥ 1, Interval 1 minute … 31 days), runs on battery, and `IgnoreNew` stops a second copy.
//! - **Run key (fallback only).** `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` needs no admin
//!   either, but its command line may be at most 260 characters (Run and RunOnce Registry Keys docs),
//!   which long OneDrive or Arabic folder names can pass, and it has no restart rule. Used only when a
//!   company policy refuses the task.
//!
//! Self-repair has two layers. Inside the service, `supervisor` restarts llama-server with the
//! `CrashGuard` rules (1 s, 2 s, 4 s … then gives up). Outside, the app's `Watch` asks Windows to start
//! the task again when the service stops answering, with the same `CrashGuard` rules, so it never loops.

use crate::backoff::{CrashGuard, Decision, RestartPolicy};
use crate::supervisor;
use serde_json::{json, Value};
use std::time::Duration;

/// Task name, at the root of the Task Scheduler library (no folder, so "undo" leaves nothing behind).
pub const TASK_NAME: &str = "Super App Engine";
pub const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
pub const RUN_VALUE: &str = "SuperAppEngine";
/// Run key: the whole command line, at most this many characters (Microsoft docs).
pub const RUN_KEY_MAX: usize = 260;
/// Windows starts a program by its path; without long-path support a path must stay under MAX_PATH (260,
/// including the closing NUL). We refuse longer paths with a clear reason instead of a task that never starts.
pub const PATH_MAX: usize = 259;
/// The argument the app's own program gets when Windows starts it as the quiet engine.
pub const SERVICE_ARG: &str = "--engine-service";
/// How the Task Scheduler restarts the service if it fails (its own rule, on top of `supervisor`).
pub const TASK_RESTART_COUNT: u32 = 3;
pub const TASK_RESTART_INTERVAL: &str = "PT1M";
/// Wait a little after sign-in so Windows can settle first.
pub const LOGON_DELAY: &str = "PT15S";

/// What to start, and for whom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setup {
    /// Full path of the app's program, e.g. `C:\Users\علي\AppData\Local\Programs\Super App\super-app.exe`.
    pub exe: String,
    /// Extra arguments after `--engine-service`.
    pub args: Vec<String>,
    /// The Windows user: `PC\name`, `name`, `name@domain` or a SID `S-1-5-21-…`.
    pub user: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Task,
    RunKey,
}

/// Why the set-up can't be written, in words the app can show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    NotFullPath,
    BadCharInPath(char),
    PathTooLong(usize),
    BadUser,
    BadArg,
    CommandTooLongForRunKey(usize),
}

impl Refused {
    pub fn words(&self) -> String {
        match self {
            Refused::NotFullPath => "The app's path must be a full path, like C:\\…".into(),
            Refused::BadCharInPath(c) => format!("The app's path has a character Windows does not allow: {c:?}"),
            Refused::PathTooLong(n) => format!("The app's folder path is too long ({n} characters, the limit is {PATH_MAX}). Install it in a shorter folder."),
            Refused::BadUser => "The Windows user name could not be read.".into(),
            Refused::BadArg => "A start setting has a character that can't be passed on.".into(),
            Refused::CommandTooLongForRunKey(n) => format!("Windows refused the background task, and the other way allows only {RUN_KEY_MAX} characters (this needs {n})."),
        }
    }
}

/// Length as Windows counts it (UTF-16 units: an Arabic letter is 1, an emoji 2).
pub fn wlen(s: &str) -> usize {
    s.encode_utf16().count()
}

fn bad_text(s: &str) -> bool {
    // XML 1.0 can't carry control characters, and Windows never puts them in names or paths.
    s.chars().any(|c| (c as u32) < 0x20 || c == '\u{7f}' || c == '\u{fffe}' || c == '\u{ffff}')
}

/// A full Windows path to a program: `X:\…` or `\\server\share\…`, no forbidden characters.
pub fn check_exe(p: &str) -> Result<(), Refused> {
    let b: Vec<char> = p.chars().collect();
    let drive = b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == ':' && b[2] == '\\';
    let rest: &str = if drive {
        &p[3..]
    } else if let Some(r) = p.strip_prefix(r"\\") {
        r
    } else {
        return Err(Refused::NotFullPath);
    };
    if let Some(c) = rest.chars().find(|c| matches!(c, '"' | '<' | '>' | '|' | '?' | '*' | ':' | '/') || (*c as u32) < 0x20) {
        return Err(Refused::BadCharInPath(c));
    }
    let parts: Vec<&str> = rest.split('\\').collect();
    // UNC needs \\server\share\file at least; every part a real name (Windows drops a trailing space or dot).
    if (!drive && parts.len() < 3) || parts.iter().any(|x| x.is_empty() || x.ends_with(' ') || x.ends_with('.')) {
        return Err(Refused::NotFullPath);
    }
    if wlen(p) > PATH_MAX {
        return Err(Refused::PathTooLong(wlen(p)));
    }
    Ok(())
}

pub fn check_user(u: &str) -> Result<(), Refused> {
    let t = u.trim();
    if t.is_empty() || t != u || bad_text(u) || u.chars().any(|c| matches!(c, '"' | '/' | '[' | ']' | ':' | ';' | '|' | '=' | ',' | '+' | '*' | '?' | '<' | '>')) {
        return Err(Refused::BadUser);
    }
    let parts: Vec<&str> = u.split('\\').collect();
    if parts.len() > 2 || parts.iter().any(|p| p.is_empty() || p.trim() != *p) {
        return Err(Refused::BadUser);
    }
    Ok(())
}

/// Quote one argument the way Windows splits command lines (CommandLineToArgvW rules): wrap it in
/// quotes when needed, double the backslashes that come before a quote or the closing quote.
pub fn quote_arg(a: &str) -> String {
    if !a.is_empty() && !a.chars().any(|c| matches!(c, ' ' | '\t' | '"' | '\n' | '\x0b')) {
        return a.to_string();
    }
    let mut out = String::from("\"");
    let mut slashes = 0usize;
    for c in a.chars() {
        match c {
            '\\' => slashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(slashes * 2 + 1));
                out.push('"');
                slashes = 0;
            }
            _ => {
                out.push_str(&"\\".repeat(slashes));
                out.push(c);
                slashes = 0;
            }
        }
    }
    out.push_str(&"\\".repeat(slashes * 2));
    out.push('"');
    out
}

/// All arguments, `--engine-service` first.
pub fn all_args(s: &Setup) -> Vec<String> {
    let mut v = vec![SERVICE_ARG.to_string()];
    v.extend(s.args.iter().cloned());
    v
}

/// The arguments as one line (the task's `<Arguments>`).
pub fn args_line(s: &Setup) -> String {
    all_args(s).iter().map(|a| quote_arg(a)).collect::<Vec<_>>().join(" ")
}

/// The full command line (the Run key's value): the program path always in quotes.
pub fn command_line(s: &Setup) -> String {
    format!("\"{}\" {}", s.exe, args_line(s))
}

/// The folder the program lives in (the task's `<WorkingDirectory>`).
pub fn exe_dir(exe: &str) -> String {
    let i = exe.rfind('\\').unwrap_or(0);
    let d = &exe[..i];
    if d.len() == 2 && d.ends_with(':') { format!("{d}\\") } else { d.to_string() }
}

pub fn check(s: &Setup) -> Result<(), Refused> {
    check_exe(&s.exe)?;
    check_user(&s.user)?;
    if s.args.iter().any(|a| bad_text(a)) {
        return Err(Refused::BadArg);
    }
    Ok(())
}

/// Pick the way: the task when Windows allows it, else the Run key if the command fits, else refuse.
pub fn choose(s: &Setup, task_allowed: bool) -> Result<Way, Refused> {
    check(s)?;
    if task_allowed {
        return Ok(Way::Task);
    }
    let n = wlen(&command_line(s));
    if n > RUN_KEY_MAX {
        return Err(Refused::CommandTooLongForRunKey(n));
    }
    Ok(Way::RunKey)
}

/// Escape text for XML (element text and attribute values).
pub fn xml_escape(t: &str) -> String {
    let mut o = String::with_capacity(t.len());
    for c in t.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            _ => o.push(c),
        }
    }
    o
}

/// The exact Task Scheduler XML (schema 1.2, Windows 7 and later).
pub fn task_xml(s: &Setup) -> Result<String, Refused> {
    check(s)?;
    let e = xml_escape;
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>Super App</Author>
    <Description>Keeps the Super App's local AI engine running in the background. Remove it in Super App, Settings.</Description>
    <URI>\{name}</URI>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{user}</UserId>
      <Delay>{delay}</Delay>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>true</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>7</Priority>
    <RestartOnFailure>
      <Interval>{interval}</Interval>
      <Count>{count}</Count>
    </RestartOnFailure>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{exe}</Command>
      <Arguments>{args}</Arguments>
      <WorkingDirectory>{dir}</WorkingDirectory>
    </Exec>
  </Actions>
</Task>
"#,
        name = e(TASK_NAME),
        user = e(&s.user),
        delay = LOGON_DELAY,
        interval = TASK_RESTART_INTERVAL,
        count = TASK_RESTART_COUNT,
        exe = e(&s.exe),
        args = e(&args_line(s)),
        dir = e(&exe_dir(&s.exe)),
    ))
}

/// The XML as the file `schtasks /XML` reads: UTF-16 little-endian with its byte-order mark,
/// matching `encoding="UTF-16"` (the format Task Scheduler itself exports).
pub fn task_xml_file(s: &Setup) -> Result<Vec<u8>, Refused> {
    let x = task_xml(s)?;
    let mut b = vec![0xFF, 0xFE];
    for u in x.encode_utf16() {
        b.extend_from_slice(&u.to_le_bytes());
    }
    Ok(b)
}

/// One program to run, with its arguments as separate items (the app passes them to
/// `std::process::Command`, which quotes them; nothing is pasted into a shell).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub program: String,
    pub args: Vec<String>,
}

fn step(p: &str, a: &[&str]) -> Step {
    Step { program: p.to_string(), args: a.iter().map(|s| s.to_string()).collect() }
}

/// What was added, kept by the app so "undo" removes exactly that and nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Receipt {
    Task { name: String },
    RunKey { key: String, value: String },
}

impl Receipt {
    pub fn to_json(&self) -> Value {
        match self {
            Receipt::Task { name } => json!({"way": "task", "name": name}),
            Receipt::RunKey { key, value } => json!({"way": "run_key", "key": key, "value": value}),
        }
    }
    /// Read a saved receipt. Only our own names are accepted, so a changed file can't make undo
    /// delete someone else's task or start-up entry.
    pub fn from_json(v: &Value) -> Option<Receipt> {
        match v.get("way")?.as_str()? {
            "task" if v.get("name")?.as_str()? == TASK_NAME => Some(Receipt::Task { name: TASK_NAME.into() }),
            "run_key" if v.get("key")?.as_str()? == RUN_KEY && v.get("value")?.as_str()? == RUN_VALUE => {
                Some(Receipt::RunKey { key: RUN_KEY.into(), value: RUN_VALUE.into() })
            }
            _ => None,
        }
    }
}

/// The steps to add the service, and the receipt for undo. `xml_path` = where the app saved
/// `task_xml_file` (in the app's own folder). `/F` is not used: if a task with our name is already
/// there, Windows refuses and the app asks Ali instead of overwriting it.
pub fn install(s: &Setup, way: Way, xml_path: &str) -> Result<(Vec<Step>, Receipt), Refused> {
    check(s)?;
    Ok(match way {
        Way::Task => (
            vec![step("schtasks.exe", &["/Create", "/TN", TASK_NAME, "/XML", xml_path])],
            Receipt::Task { name: TASK_NAME.into() },
        ),
        Way::RunKey => {
            let line = command_line(s);
            if wlen(&line) > RUN_KEY_MAX {
                return Err(Refused::CommandTooLongForRunKey(wlen(&line)));
            }
            (
                vec![step("reg.exe", &["add", RUN_KEY, "/v", RUN_VALUE, "/t", "REG_SZ", "/d", &line])],
                Receipt::RunKey { key: RUN_KEY.into(), value: RUN_VALUE.into() },
            )
        }
    })
}

/// Start it now (after install, or when `Watch` says so).
pub fn start_now(r: &Receipt, s: &Setup) -> Step {
    match r {
        Receipt::Task { name } => step("schtasks.exe", &["/Run", "/TN", name]),
        Receipt::RunKey { .. } => Step { program: s.exe.clone(), args: all_args(s) },
    }
}

/// Undo: remove exactly what the receipt says was added. The task is ended first, then deleted.
pub fn undo(r: &Receipt) -> Vec<Step> {
    match r {
        Receipt::Task { name } => vec![step("schtasks.exe", &["/End", "/TN", name]), step("schtasks.exe", &["/Delete", "/TN", name, "/F"])],
        Receipt::RunKey { key, value } => vec![step("reg.exe", &["delete", key, "/v", value, "/f"])],
    }
}

/// The supervisor settings inside the service: the same rules the app uses today (health check
/// every 2 s, 3 misses in a row = stopped answering, CrashGuard restarts).
pub fn supervisor_config(program: &str, args: Vec<String>, port: u16) -> supervisor::Config {
    supervisor::Config {
        program: program.to_string(),
        args,
        port,
        startup_timeout: Duration::from_secs(120),
        check_every: Duration::from_secs(2),
        fails_allowed: 3,
        policy: RestartPolicy::default(),
        log_path: None,
        cwd: None,
        fallbacks: Vec::new(),
    }
}

/// What the app should do after a health check of the service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Nothing,
    /// Ask Windows to start the task again (`start_now`) after this many ms.
    StartAgainAfter(u64),
    /// Too many restarts: stop trying and tell Ali (with a "Try again" button).
    TellAli,
}

/// The app's watch on the service: the same "misses in a row" and `CrashGuard` rules as `supervisor`.
pub struct Watch {
    misses: u32,
    fails_allowed: u32,
    policy: RestartPolicy,
    guard: CrashGuard,
    gave_up: bool,
}

impl Watch {
    pub fn new(cfg: &supervisor::Config) -> Self {
        Watch { misses: 0, fails_allowed: cfg.fails_allowed.max(1), policy: cfg.policy, guard: CrashGuard::new(cfg.policy), gave_up: false }
    }
    /// `healthy` = the answer of `health::is_healthy` at time `now_ms`.
    pub fn saw(&mut self, healthy: bool, now_ms: u64) -> Act {
        if self.gave_up {
            return Act::Nothing;
        }
        if healthy {
            self.misses = 0;
            return Act::Nothing;
        }
        self.misses += 1;
        if self.misses < self.fails_allowed {
            return Act::Nothing;
        }
        self.misses = 0;
        match self.guard.on_crash(now_ms) {
            Decision::RestartAfter(ms) => Act::StartAgainAfter(ms),
            Decision::GiveUp => {
                self.gave_up = true;
                Act::TellAli
            }
        }
    }
    /// Ali pressed "Try again": forget the old restarts.
    pub fn reset(&mut self) {
        self.misses = 0;
        self.guard = CrashGuard::new(self.policy);
        self.gave_up = false;
    }
}
