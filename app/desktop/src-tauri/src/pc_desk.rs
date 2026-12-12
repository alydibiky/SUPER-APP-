//! PC control (Ali's OK PC1–PC5 + LC4, mockups/phase56_combined.html + like_claude_combined.html), like Claude:
//! - PC1: the whole plan first (every rename, every move); Ali presses "Do it"; then a step list ticks ✓ as each step is
//!   done;
//! - PC2/LC4: looking and reading don't ask; after the OK on the plan it does every ordinary step in it (renaming,
//!   moving, making a folder, opening a file or an app); anything not in the plan, and installing or settings, asks on
//!   its own; passwords and payments are refused; nothing is ever deleted here (deleting is the organizer's, LC8);
//! - PC3: a folder or app it hasn't used before is asked the first time: Always / Just this job / No (Always goes on a
//!   list in Settings → PC control, where Ali can remove it);
//! - PC4: three ways to stop at once: Ctrl+Alt+Backspace, the red Stop button that stays on top, the mouse pushed into the
//!   top-left corner (Windows);
//! - PC5: every rule above is decided by the action gate (`action_gate.rs`); this file only plans, asks and does.
//! A rename or a move never writes over a file (a taken name stops that step and says so).

use crate::action_gate::{norm_path, Gate, Kind, Mode, Step, Verdict};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub const MAX_STEPS: usize = 300;
/// PC4: the small always-on-top window with the red Stop.
pub const STOP_WINDOW: &str = "pcstop";
pub const DOS: [&str; 5] = ["rename", "move", "make_folder", "open", "open_app"];

/// One step of a plan, as the AI wrote it and Ali sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PcStep {
    #[serde(rename = "do")]
    pub what: String,
    #[serde(default)]
    pub path: String,
    /// rename: the new name (no folder); move: the folder it goes into
    #[serde(default)]
    pub to: String,
    #[serde(default)]
    pub app: String,
}

impl PcStep {
    /// The step as the action gate sees it (server "pc"; the paths in path-named arguments, so they are checked).
    pub fn gate_step(&self) -> Step {
        let mut a = serde_json::Map::new();
        if !self.path.is_empty() { a.insert("path".into(), json!(self.path)); }
        if self.what == "move" && !self.to.is_empty() { a.insert("destination".into(), json!(self.to)); }
        if self.what == "rename" && !self.to.is_empty() { a.insert("new_name".into(), json!(self.to)); }
        if !self.app.is_empty() { a.insert("app".into(), json!(self.app)); }
        Step { server: "pc".into(), tool: self.what.clone(), args: Value::Object(a), read_only_hint: None, destructive_hint: None }
    }
    /// The folders this step works in (each needs Ali's OK the first time).
    pub fn folders(&self) -> Vec<String> {
        let parent = |p: &str| norm_path(p).and_then(|n| n.rsplit_once('/').map(|(a, _)| if a.len() == 2 { format!("{a}/") } else { a.to_string() }));
        let mut v = vec![];
        match self.what.as_str() {
            "make_folder" => { if let Some(p) = parent(&self.path) { v.push(p); } }
            "move" => { if let Some(p) = parent(&self.path) { v.push(p); } if let Some(t) = norm_path(&self.to) { v.push(t); } }
            "rename" | "open" => { if let Some(p) = parent(&self.path) { v.push(p); } }
            _ => {}
        }
        v
    }
}

/// Why a step can't even be shown as part of a plan (None = it can).
pub fn step_problem(s: &PcStep) -> Option<&'static str> {
    if !DOS.contains(&s.what.as_str()) { return Some("unknown_step"); }
    if s.what == "open_app" {
        let a = s.app.trim();
        if a.is_empty() || a.len() > 80 || a.contains(['/', '\\', ':', '"', '<', '>', '|', '*', '?']) { return Some("bad_app"); }
        return None;
    }
    if norm_path(&s.path).is_none() { return Some("not_a_full_path"); }
    match s.what.as_str() {
        "rename" => { let t = s.to.trim(); if t.is_empty() || t.len() > 200 || t.contains(['/', '\\', ':', '"', '<', '>', '|', '*', '?']) || t.chars().all(|c| c == '.' || c == ' ') { return Some("bad_new_name"); } }
        "move" => { if norm_path(&s.to).is_none() { return Some("not_a_full_path"); } }
        _ => {}
    }
    None
}

/// The plan the AI wrote → steps (at most MAX_STEPS), or why not.
pub fn parse_plan(answer: &str) -> Result<Vec<PcStep>, String> {
    let s = answer.find('{').ok_or("no plan")?;
    let e = answer.rfind('}').ok_or("no plan")?;
    let v: Value = serde_json::from_str(&answer[s..=e]).map_err(|_| "the plan isn't JSON".to_string())?;
    let steps: Vec<PcStep> = serde_json::from_value(v["steps"].clone()).map_err(|_| "no steps".to_string())?;
    if steps.is_empty() { return Err("no steps".into()); }
    if steps.len() > MAX_STEPS { return Err(format!("more than {MAX_STEPS} steps")); }
    for (i, s) in steps.iter().enumerate() { if let Some(p) = step_problem(s) { return Err(format!("step {}: {p}", i + 1)); } }
    Ok(steps)
}

pub const PLAN_SYSTEM: &str = "You plan work on a Windows PC as steps. Answer with ONE JSON object and nothing else: {\"steps\":[{\"do\":\"rename\"|\"move\"|\"make_folder\"|\"open\"|\"open_app\",\"path\":\"C:\\\\full\\\\path\",\"to\":\"new name (rename) or C:\\\\folder (move)\",\"app\":\"app name (open_app)\"}]}. Full paths only. Never delete anything, never install, never type passwords or pay. Use the exact file names you were given.";

// ---- the disk (real, or a test's folder standing in for C:\) ----------------------------------------------------

/// Where "c:/..." really is: on Windows the path itself; in tests a folder per drive.
#[derive(Clone)]
pub struct Disk { pub root: Option<PathBuf> }
impl Disk {
    /// The real place of a full Windows path. Like Windows, names match whatever their capital letters: an existing
    /// folder or file is found as it is written on disk; a new name keeps Ali's own letters.
    pub fn real(&self, p: &str) -> Option<PathBuf> {
        let n = norm_path(p)?;
        let Some(r) = &self.root else { return Some(PathBuf::from(p)) };
        let orig = p.trim().replace('\\', "/");
        let mut at = r.join(&n[..1]);
        for seg in orig[3..].split('/').map(|x| x.trim_end_matches([' ', '.'])).filter(|x| !x.is_empty()) {
            let found = std::fs::read_dir(&at).ok().and_then(|rd| rd.flatten().map(|e| e.file_name()).find(|f| f.to_string_lossy().to_lowercase() == seg.to_lowercase()));
            at = at.join(found.unwrap_or_else(|| seg.into()));
        }
        Some(at)
    }
}

/// What happened to one step.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tick { pub n: usize, pub state: String, pub why: String }

pub trait Opener: Send + Sync { fn open(&self, what: &str, app: bool) -> Result<(), String>; }
/// Windows opens the file or the app with its own program (explorer / start); elsewhere it is only recorded.
pub struct ShellOpener;
impl Opener for ShellOpener {
    fn open(&self, what: &str, app: bool) -> Result<(), String> {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let mut c = if app { let mut c = std::process::Command::new("cmd"); c.args(["/C", "start", "", what]); c } else { let mut c = std::process::Command::new("explorer.exe"); c.arg(what); c };
            c.creation_flags(0x0800_0000);
            return c.spawn().map(|_| ()).map_err(|e| e.to_string());
        }
        #[cfg(not(windows))]
        { let _ = (what, app); Err("opening needs Windows".into()) }
    }
}

/// Do one step on the disk. Never writes over anything; never deletes.
pub fn do_step(disk: &Disk, s: &PcStep, opener: &dyn Opener) -> Result<(), String> {
    match s.what.as_str() {
        "open_app" => opener.open(s.app.trim(), true),
        "open" => { let p = disk.real(&s.path).ok_or("bad path")?; if !p.exists() { return Err("not there".into()); } opener.open(&p.to_string_lossy(), false) }
        "make_folder" => {
            let p = disk.real(&s.path).ok_or("bad path")?;
            if p.exists() { return if p.is_dir() { Ok(()) } else { Err("a file has that name".into()) }; }
            std::fs::create_dir_all(&p).map_err(|e| e.to_string())
        }
        "rename" | "move" => {
            let src = disk.real(&s.path).ok_or("bad path")?;
            let meta = std::fs::symlink_metadata(&src).map_err(|_| "not there".to_string())?;
            if meta.file_type().is_symlink() { return Err("a link: not moved".into()); }
            let dst = if s.what == "rename" { src.with_file_name(s.to.trim()) } else { disk.real(&s.to).ok_or("bad path")?.join(src.file_name().ok_or("bad path")?) };
            if dst == src { return Ok(()); }
            if s.what == "move" && !dst.parent().is_some_and(|d| d.is_dir()) { return Err("the folder isn't there (make it first)".into()); }
            // never over a file: a name taken (other letters' case too, as Windows sees it) stops this step
            let taken = dst.parent().and_then(|d| std::fs::read_dir(d).ok()).is_some_and(|rd| rd.flatten().any(|e| e.file_name().to_string_lossy().to_lowercase() == dst.file_name().unwrap_or_default().to_string_lossy().to_lowercase() && e.path() != src));
            // a rename that only changes capital letters ("Report.pdf" → "report.pdf") is the same file: Windows says the
            // new name "exists" (it ignores case), but nothing is written over (found by the Windows build, run 48897655986)
            let low = |p: &std::path::Path| p.to_string_lossy().to_lowercase();
            let same_file = low(&dst) == low(&src);
            if taken || dst.exists() && dst != src && !same_file { return Err("that name is taken: nothing written over".into()); }
            std::fs::rename(&src, &dst).map_err(|e| if e.kind() == std::io::ErrorKind::PermissionDenied { "open in another program".into() } else { e.to_string() })
        }
        _ => Err("unknown step".into()),
    }
}

// ---- the desk ------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Allowed { pub folders: Vec<String>, pub apps: Vec<String> }

#[derive(Debug, Clone, Serialize)]
pub struct Job { pub id: u64, pub steps: Vec<PcStep>, pub ticks: Vec<Tick>, pub state: String, pub once_folders: Vec<String>, pub once_apps: Vec<String>, pub no_folders: Vec<String>, pub no_apps: Vec<String>, pub covered: usize, pub asks_alone: usize }

pub struct PcDesk {
    file: Option<PathBuf>,
    pub disk: Disk,
    pub opener: Box<dyn Opener>,
    pub gate: Mutex<Gate>,
    allowed: Mutex<Allowed>,
    job: Mutex<Option<Job>>,
    pub stop: AtomicBool,
    n: Mutex<u64>,
    /// a step that asks on its own while running: its number, and Ali's answer comes back here
    pub asking: Mutex<Option<(usize, std::sync::mpsc::Sender<bool>)>>,
}

impl PcDesk {
    pub fn open(file: Option<PathBuf>, disk: Disk, opener: Box<dyn Opener>) -> Self {
        let allowed: Allowed = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let mut gate = Gate::new();
        gate.set("pc", Mode::AskForChanges, false);
        Self { file, disk, opener, gate: Mutex::new(gate), allowed: Mutex::new(allowed), job: Mutex::new(None), stop: AtomicBool::new(false), n: Mutex::new(0), asking: Mutex::new(None) }
    }
    pub fn allowed(&self) -> Allowed { self.allowed.lock().unwrap().clone() }
    fn keep(&self, a: &Allowed) { if let Some(f) = &self.file { if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); } if let Ok(b) = serde_json::to_vec_pretty(a) { let _ = crate::phone_app::write_atomic(f, &b); } } }
    /// Settings → PC control: remove a folder or app from the Always list.
    pub fn forget(&self, item: &str) { let mut a = self.allowed.lock().unwrap(); a.folders.retain(|f| f != item); a.apps.retain(|x| x != item); self.keep(&a); }

    /// A new plan: shown to Ali with what it needs the first time (folders / apps not on the Always list).
    pub fn new_job(&self, steps: Vec<PcStep>) -> Result<(Job, Vec<String>, Vec<String>), String> {
        if self.job.lock().unwrap().as_ref().is_some_and(|j| j.state == "running") { return Err("a job is running".into()); }
        for (i, s) in steps.iter().enumerate() { if let Some(p) = step_problem(s) { return Err(format!("step {}: {p}", i + 1)); } }
        let a = self.allowed();
        let mut need_f: Vec<String> = steps.iter().flat_map(|s| s.folders()).filter(|f| !crate::action_gate::inside(f, &a.folders)).collect();
        need_f.sort(); need_f.dedup();
        let mut need_a: Vec<String> = steps.iter().filter(|s| s.what == "open_app").map(|s| s.app.trim().to_string()).filter(|x| !a.apps.iter().any(|y| y.eq_ignore_ascii_case(x))).collect();
        need_a.sort(); need_a.dedup();
        let id = { let mut n = self.n.lock().unwrap(); *n += 1; *n };
        let job = Job { id, ticks: steps.iter().enumerate().map(|(i, _)| Tick { n: i + 1, state: "planned".into(), why: String::new() }).collect(), steps, state: "planned".into(), once_folders: vec![], once_apps: vec![], no_folders: vec![], no_apps: vec![], covered: 0, asks_alone: 0 };
        *self.job.lock().unwrap() = Some(job.clone());
        Ok((job, need_f, need_a))
    }
    /// PC3: Ali's answer for a folder or app: "always" | "once" | "no".
    pub fn permit(&self, item: &str, app: bool, how: &str) -> Result<(), String> {
        let mut j = self.job.lock().unwrap();
        let job = j.as_mut().ok_or("no job")?;
        match how {
            "always" => { let mut a = self.allowed.lock().unwrap(); if app { if !a.apps.iter().any(|x| x.eq_ignore_ascii_case(item)) { a.apps.push(item.into()); } } else if !a.folders.contains(&item.to_string()) { a.folders.push(item.into()); } self.keep(&a); }
            "once" => { if app { job.once_apps.push(item.into()); } else { job.once_folders.push(item.into()); } }
            "no" => { if app { job.no_apps.push(item.into()); } else { job.no_folders.push(item.into()); } }
            _ => return Err("bad answer".into()),
        }
        Ok(())
    }
    fn rules(&self, job: &Job) -> crate::action_gate::PcRules {
        let a = self.allowed();
        crate::action_gate::PcRules { folders: a.folders.into_iter().chain(job.once_folders.iter().cloned()).collect(), apps: a.apps.into_iter().chain(job.once_apps.iter().cloned()).collect() }
    }
    /// PC1/LC4: "Do it": one OK on the plan through the gate. A step the gate refuses (a folder Ali said No to, a password)
    /// refuses the whole plan; install / settings steps will still ask one by one.
    pub fn ok_plan(&self) -> Result<(usize, usize), String> {
        let mut j = self.job.lock().unwrap();
        let job = j.as_mut().ok_or("no job")?;
        // a No always wins, even inside a folder that is allowed (PC3)
        for s in &job.steps {
            if let Some(f) = s.folders().into_iter().find(|f| crate::action_gate::inside(f, &job.no_folders)) { return Err(format!("you said No to {f}")); }
            if s.what == "open_app" && job.no_apps.iter().any(|a| a.eq_ignore_ascii_case(s.app.trim())) { return Err(format!("you said No to {}", s.app.trim())); }
        }
        let mut g = self.gate.lock().unwrap();
        g.resume();
        self.stop.store(false, Ordering::SeqCst);
        g.pc = self.rules(job);
        let steps: Vec<Step> = job.steps.iter().map(|s| s.gate_step()).collect();
        let (c, a) = g.press_plan(&steps).map_err(str::to_string)?;
        job.covered = c; job.asks_alone = a; job.state = "ok".into();
        Ok((c, a))
    }
    /// Run the OK'd plan, one step at a time; `ask` is Ali's tap for a step that still asks on its own (install /
    /// settings / not covered). Stops at once on Stop. Returns the job as it ended.
    pub fn run(&self, ask: &mut dyn FnMut(&PcStep, Kind) -> bool) -> Result<Job, String> {
        let steps = {
            let mut j = self.job.lock().unwrap();
            let job = j.as_mut().ok_or("no job")?;
            if job.state != "ok" { return Err("press Do it first".into()); }
            job.state = "running".into();
            job.steps.clone()
        };
        for (i, s) in steps.iter().enumerate() {
            if self.stop.load(Ordering::SeqCst) { self.set_rest(i, "stopped", "you pressed Stop"); return self.end("stopped"); }
            let gs = s.gate_step();
            let verdict = { let mut g = self.gate.lock().unwrap(); g.check(&gs) };
            if let Verdict::Ask { kind, .. } = verdict {
                // covered by the plan's OK → no question; otherwise Ali is asked for this one step
                let covered = Gate::plan_covers(&gs);
                if !covered {
                    if !ask(s, kind) { self.set(i, "skipped", "you said No"); continue; }
                    if let Err(w) = self.gate.lock().unwrap().press_allow(&gs) { self.set(i, "refused", w); continue; }
                }
            }
            let may = self.gate.lock().unwrap().may_run(&gs);
            if let Err(w) = may { self.set(i, "refused", w); if w == "stopped" { self.set_rest(i + 1, "stopped", "you pressed Stop"); return self.end("stopped"); } continue; }
            match do_step(&self.disk, s, self.opener.as_ref()) { Ok(()) => self.set(i, "done", ""), Err(e) => self.set(i, "failed", &e) }
        }
        self.end("finished")
    }
    fn set(&self, i: usize, state: &str, why: &str) { if let Some(j) = self.job.lock().unwrap().as_mut() { j.ticks[i] = Tick { n: i + 1, state: state.into(), why: why.into() }; } }
    fn set_rest(&self, from: usize, state: &str, why: &str) { if let Some(j) = self.job.lock().unwrap().as_mut() { for t in j.ticks.iter_mut().skip(from) { if t.state == "planned" { t.state = state.into(); t.why = why.into(); } } } }
    fn end(&self, state: &str) -> Result<Job, String> { let mut j = self.job.lock().unwrap(); let job = j.as_mut().ok_or("no job")?; job.state = state.into(); Ok(job.clone()) }
    pub fn job(&self) -> Option<Job> { self.job.lock().unwrap().clone() }
    /// PC4: Stop (any of the three ways): the running step finishes, nothing after it runs, the gate refuses all.
    pub fn press_stop(&self) { self.stop.store(true, Ordering::SeqCst); self.gate.lock().unwrap().stop(); }
}

// ---- the screen's commands ---------------------------------------------------------------------------------------

type St<'a> = tauri::State<'a, std::sync::Arc<PcDesk>>;

/// The plan for what Ali asked (the laptop's model writes it, code checks every step).
#[tauri::command]
pub async fn pc_plan(app: tauri::AppHandle, desk: St<'_>, text: String) -> Result<Value, String> {
    use crate::local_model::Model;
    if text.trim().is_empty() || text.len() > 4000 { return Err("say what to do".into()); }
    let msgs = crate::local_model::msgs_of(&json!([{ "role": "system", "content": PLAN_SYSTEM }, { "role": "user", "content": text }]));
    let answer = tauri::async_runtime::spawn_blocking(move || crate::local_model::AppModel(app).ask("pc", &msgs, 3000, &AtomicBool::new(false))).await.map_err(|e| e.to_string())??;
    let steps = parse_plan(&answer)?;
    let (job, f, a) = desk.new_job(steps)?;
    Ok(json!({ "job": job, "need_folders": f, "need_apps": a }))
}
#[tauri::command]
pub fn pc_permit(desk: St<'_>, item: String, app: bool, how: String) -> Result<(), String> { desk.permit(&item, app, &how) }
#[tauri::command]
pub fn pc_ok(desk: St<'_>) -> Result<(usize, usize), String> { desk.ok_plan() }
/// "Do it": runs in the background; the screen follows `pc_job` (ticks, a step that asks).
#[tauri::command]
pub fn pc_run(app: tauri::AppHandle, desk: St<'_>) -> Result<(), String> {
    use tauri::Manager;
    let d = desk.inner().clone();
    if d.job().map(|j| j.state) != Some("ok".into()) { return Err("press Do it first".into()); }
    let stop_win = app.get_webview_window(STOP_WINDOW);
    if let Some(w) = &stop_win { let _ = w.show(); }
    std::thread::spawn(move || {
        // PC4 (Windows): the mouse pushed into the top-left corner stops everything
        #[cfg(windows)]
        {
            let w = d.clone();
            std::thread::spawn(move || loop {
                let st = w.job().map(|j| j.state).unwrap_or_default();
                if st != "running" && st != "ok" { break; }
                let mut p = windows_sys::Win32::Foundation::POINT { x: 9, y: 9 };
                // SAFETY: GetCursorPos writes one POINT we own.
                if unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p) } != 0 && p.x <= 0 && p.y <= 0 { w.press_stop(); break; }
                std::thread::sleep(std::time::Duration::from_millis(50));
            });
        }
        let d2 = d.clone();
        let _ = d.run(&mut |s, _k| {
            let (tx, rx) = std::sync::mpsc::channel();
            let n = d2.job().map(|j| j.steps.iter().position(|x| x == s).unwrap_or(0)).unwrap_or(0);
            *d2.asking.lock().unwrap() = Some((n, tx));
            let a = loop {
                match rx.recv_timeout(std::time::Duration::from_millis(100)) {
                    Ok(a) => break a,
                    Err(_) if !d2.stop.load(Ordering::SeqCst) => continue,
                    Err(_) => break false,
                }
            };
            *d2.asking.lock().unwrap() = None;
            a
        });
        if let Some(w) = stop_win { let _ = w.hide(); }
    });
    Ok(())
}
#[tauri::command]
pub fn pc_job(desk: St<'_>) -> Value { json!({ "job": desk.job(), "asking": desk.asking.lock().unwrap().as_ref().map(|(n, _)| *n) }) }
#[tauri::command]
pub fn pc_answer(desk: St<'_>, yes: bool) -> bool { desk.asking.lock().unwrap().as_ref().is_some_and(|(_, tx)| tx.send(yes).is_ok()) }
#[tauri::command]
pub fn pc_stop(desk: St<'_>) { desk.press_stop() }
#[tauri::command]
pub fn pc_allowed(desk: St<'_>) -> Allowed { desk.allowed() }
#[tauri::command]
pub fn pc_forget(desk: St<'_>, item: String) { desk.forget(&item) }
