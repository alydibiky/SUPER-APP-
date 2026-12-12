//! Attune tests (Ali's QA2 + QU1–QU8, 2026-12-12): say what to test → the AI writes the steps (checked) → Run → the
//! phone does them, ticking live with its screen → the report. The engine is sidecar/attune_test (probe.py + the
//! runner attune_test_app.py); THIS file decides the exact things:
//! - which steps ask first (QU6): taps that send, pay, delete, approve or confirm, by the same rules as website actions
//!   (sites_store::act_kind, one shared place); passwords and card numbers are never typed;
//! - a test is only kept when every step is understood and it checks something;
//! - adb (Google's platform-tools) is downloaded only after Ali's Yes, checked by size and SHA-256 (QU7).
use crate::local_model::Model;
use crate::sites_store::{act_kind, Act, ActKind};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub const MAX_STEPS: usize = 60;
/// Google's platform-tools for Windows, pinned (helper Task 34 checked it): size and SHA-256.
pub const ADB_URL: &str = "https://dl.google.com/android/repository/platform-tools_r37.0.3-win.zip";
pub const ADB_SIZE: u64 = 8_188_601;
pub const ADB_SHA256: &str = "89d108360a3bf2924d3bea837239edaccc22fd6ff5befd3787c4348a9fe4f09d";

/// One step as the engine read it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct StepJ { pub kind: String, pub said: String, #[serde(default)] pub a: String, #[serde(default)] pub b: String }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag { Go, Ask(&'static str), Refuse(&'static str) }

/// QU6: what a step needs before it runs.
pub fn step_flag(s: &StepJ) -> Flag {
    match s.kind.as_str() {
        "open" | "tap" => match act_kind(&Act { act: "click".into(), target: s.a.clone(), text: String::new() }, "") {
            ActKind::Outward(w) => Flag::Ask(w),
            ActKind::Refuse("payments_never") => Flag::Ask("pay"),
            _ => Flag::Go,
        },
        "type" => {
            if let Some(k) = crate::memory_store::secret_kind(&s.a) { return Flag::Refuse(if k == "card" { "payments_never" } else { "passwords_never" }); }
            if !s.b.trim().is_empty() {
                if let ActKind::Refuse(w @ ("passwords_never" | "payments_never")) = act_kind(&Act { act: "type".into(), target: s.b.clone(), text: "x".into() }, "") { return Flag::Refuse(w); }
            }
            Flag::Go
        }
        _ => Flag::Go,
    }
}

/// A test may be kept and run: every step understood, at most MAX_STEPS, something checked, nothing refused.
/// Ok = the step numbers that ask first.
pub fn check_steps(steps: &[StepJ]) -> Result<Vec<usize>, String> {
    if steps.is_empty() { return Err("no steps".into()); }
    if steps.len() > MAX_STEPS { return Err(format!("more than {MAX_STEPS} steps")); }
    if let Some((i, s)) = steps.iter().enumerate().find(|(_, s)| s.kind == "unclear") { return Err(format!("step {} isn't understood: “{}”", i + 1, s.said)); }
    if !steps.iter().any(|s| s.kind == "check" || s.kind == "shows") { return Err("nothing is checked: add a step like “check the total says 1,250”".into()); }
    let mut asks = vec![];
    for (i, s) in steps.iter().enumerate() {
        match step_flag(s) {
            Flag::Refuse(w) => return Err(format!("step {} would type a {}: never", i + 1, if w == "payments_never" { "card number" } else { "password or code" })),
            Flag::Ask(_) => asks.push(i + 1),
            Flag::Go => {}
        }
    }
    Ok(asks)
}

pub const WRITE_SYSTEM: &str = "You write a test of a phone app (Attune: budgets and tasks) as steps, one per line, in English. \
Use only these step kinds: open SCREEN · tap BUTTON · type TEXT · type TEXT in FIELD · go back · wait N seconds · screenshot · \
check THING says VALUE · check the screen shows TEXT. Use the words exactly as the app shows them. Every test must check \
something. Never type a password, a code or a card number. Answer with the steps only, one per line, no numbers.";

/// The AI writes the steps; the engine reads them (`parse`); code checks them; one more try with the problem told.
pub fn write_steps(m: &dyn Model, words: &str, parse: &dyn Fn(&str) -> Result<Vec<StepJ>, String>, cancel: &AtomicBool) -> Result<(String, Vec<StepJ>), String> {
    use superapp_engine::stream::Msg;
    let mut msgs = vec![Msg { role: "system".into(), content: WRITE_SYSTEM.into() }, Msg { role: "user".into(), content: format!("Test this: {words}") }];
    let mut problem = String::new();
    for _ in 0..2 {
        let a = m.ask("attune_test", &msgs, 800, cancel)?;
        let script: String = a.lines().map(|l| l.trim().trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ')' || c == '-' || c == '•').trim())
            .filter(|l| !l.is_empty() && !l.starts_with("```")).collect::<Vec<_>>().join("\n");
        match parse(&script).and_then(|s| check_steps(&s).map(|_| s)) {
            Ok(s) => return Ok((script, s)),
            Err(p) => {
                problem = p;
                msgs.push(Msg { role: "assistant".into(), content: a });
                msgs.push(Msg { role: "user".into(), content: format!("The check refused it: {problem}. Write all the steps again.") });
            }
        }
    }
    Err(format!("no_steps: {problem}"))
}

// ---------- the kept tests ----------

#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Last { pub at_ms: u64, pub passed: bool, pub ok: usize, pub total: usize, pub dir: String }

#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Test { pub id: String, pub name: String, pub words: String, pub script: String, pub made_ms: u64, pub last: Option<Last> }

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Store { pub tests: Vec<Test>, pub n: u64, pub package: String, pub serial: String }

/// A run in progress (or just finished).
#[derive(Clone, Debug, Serialize, Default)]
pub struct RunView { pub test: String, pub steps: Vec<Value>, pub asking: Option<(usize, String)>, pub done: Option<Value>, pub error: String, pub running: bool, pub dir: String }

pub struct AttuneTestDesk {
    pub python: PathBuf,
    pub script: PathBuf,
    pub dir: PathBuf,
    store: Mutex<Store>,
    run: Arc<Mutex<RunView>>,
    child: Arc<Mutex<Option<(Child, ChildStdin)>>>,
}

impl AttuneTestDesk {
    pub fn new(python: PathBuf, script: PathBuf, dir: PathBuf) -> Self {
        let store = std::fs::read(dir.join("attune_tests.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { python, script, dir, store: Mutex::new(store), run: Arc::default(), child: Arc::default() }
    }
    fn keep(&self, s: &Store) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        crate::phone_app::write_atomic(&self.dir.join("attune_tests.json"), &serde_json::to_vec_pretty(s).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    }
    pub fn store(&self) -> Store { self.store.lock().unwrap_or_else(|e| e.into_inner()).clone() }
    pub fn run_view(&self) -> RunView { self.run.lock().unwrap_or_else(|e| e.into_inner()).clone() }

    /// One request to the runner that answers with one line (parse, devices).
    pub fn call(&self, req: Value) -> Result<Value, String> {
        let mut c = crate::code_tool::py_cmd(&self.python).arg(&self.script).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("helper: {e}"))?;
        c.stdin.take().ok_or("helper: no stdin")?.write_all(format!("{req}\n").as_bytes()).map_err(|e| e.to_string())?;
        let out = c.wait_with_output().map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_slice(&out.stdout).map_err(|_| format!("helper: {}", String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("no answer")))?;
        if v["ok"] != true { return Err(v["refused"].as_str().unwrap_or("refused").to_string()); }
        Ok(v["out"].clone())
    }
    pub fn parse(&self, script: &str) -> Result<Vec<StepJ>, String> {
        serde_json::from_value(self.call(json!({ "op": "parse", "script": script }))?["steps"].clone()).map_err(|e| e.to_string())
    }

    /// Keep a test (new or changed): its steps checked first.
    pub fn save(&self, id: &str, name: &str, words: &str, script: &str, now: u64) -> Result<Test, String> {
        let steps = self.parse(script)?;
        check_steps(&steps)?;
        let name = crate::action_gate::clean(name).trim().chars().take(60).collect::<String>();
        if name.is_empty() { return Err("no_name".into()); }
        let mut s = self.store.lock().unwrap_or_else(|e| e.into_inner());
        let t = if let Some(t) = s.tests.iter_mut().find(|t| t.id == id && !id.is_empty()) {
            t.name = name; t.words = words.trim().into(); t.script = script.trim().into(); t.clone()
        } else {
            s.n += 1;
            let t = Test { id: format!("t{now}-{}", s.n), name, words: words.trim().into(), script: script.trim().into(), made_ms: now, last: None };
            s.tests.push(t.clone());
            t
        };
        self.keep(&s)?;
        Ok(t)
    }
    pub fn delete(&self, id: &str) -> Result<(), String> {
        let mut s = self.store.lock().unwrap_or_else(|e| e.into_inner());
        let before = s.tests.len();
        s.tests.retain(|t| t.id != id);
        if s.tests.len() == before { return Err("not_found".into()); }
        self.keep(&s)
    }
    pub fn settings(&self, package: &str, serial: &str) -> Result<(), String> {
        let mut s = self.store.lock().unwrap_or_else(|e| e.into_inner());
        let p = package.trim();
        if !p.is_empty() && !p.chars().all(|c| c.is_ascii_alphanumeric() || "._/".contains(c)) { return Err("bad_package".into()); }
        if serial.chars().any(|c| c.is_whitespace() || c.is_control()) { return Err("bad_serial".into()); }
        s.package = p.into();
        s.serial = serial.trim().into();
        self.keep(&s)
    }

    /// Run a kept test in the background. `device`: "adb" (the phone) or "sample:<bug>" (the made-up app, tests).
    pub fn start(&self, id: &str, adb: &str, device: &str, now: u64) -> Result<(), String> {
        if self.run.lock().unwrap_or_else(|e| e.into_inner()).running { return Err("busy".into()); }
        let st = self.store();
        let t = st.tests.iter().find(|t| t.id == id).cloned().ok_or("not_found")?;
        let asks = check_steps(&self.parse(&t.script)?)?;
        let out_dir = self.dir.join("attune_reports").join(&t.id).join(now.to_string());
        let req = json!({ "op": "run", "script": t.script, "adb": adb, "serial": st.serial, "package": st.package, "out_dir": out_dir.to_string_lossy(), "ask": asks, "device": device });
        let mut c = crate::code_tool::py_cmd(&self.python).arg(&self.script).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("helper: {e}"))?;
        let mut input = c.stdin.take().ok_or("helper: no stdin")?;
        input.write_all(format!("{req}\n").as_bytes()).map_err(|e| e.to_string())?;
        let out = c.stdout.take().ok_or("helper: no stdout")?;
        *self.run.lock().unwrap_or_else(|e| e.into_inner()) = RunView { test: t.id.clone(), running: true, dir: out_dir.to_string_lossy().into(), ..Default::default() };
        *self.child.lock().unwrap_or_else(|e| e.into_inner()) = Some((c, input));
        let (run, child) = (self.run.clone(), self.child.clone());
        let file = self.dir.join("attune_tests.json");
        let tid = t.id.clone();
        let dir = out_dir.to_string_lossy().to_string();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                let mut r = run.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(s) = v.get("step") { r.steps.push(s.clone()); r.asking = None; }
                else if let Some(n) = v.get("ask").and_then(Value::as_u64) { r.asking = Some((n as usize, v["said"].as_str().unwrap_or("").to_string())); }
                else if v.get("ok").is_some() {
                    if v["ok"] == true { r.done = Some(v["out"].clone()); } else { r.error = v["refused"].as_str().unwrap_or("failed").to_string(); }
                }
            }
            let mut r = run.lock().unwrap_or_else(|e| e.into_inner());
            r.running = false;
            r.asking = None;
            if r.done.is_none() && r.error.is_empty() { r.error = "stopped".into(); }
            // the test's last result, kept
            if let Some(d) = &r.done {
                let steps = d["steps"].as_array().cloned().unwrap_or_default();
                let last = Last { at_ms: now, passed: d["passed"] == true, ok: steps.iter().filter(|s| s["ok"] == true).count(), total: steps.len(), dir };
                let mut s: Store = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
                if let Some(t) = s.tests.iter_mut().find(|t| t.id == tid) { t.last = Some(last); }
                if let Ok(b) = serde_json::to_vec_pretty(&s) { let _ = crate::phone_app::write_atomic(&file, &b); }
            }
            if let Some((mut c, _)) = child.lock().unwrap_or_else(|e| e.into_inner()).take() { let _ = c.wait(); }
        });
        Ok(())
    }
    /// Ali's Allow once / Skip it on the step that asks first.
    pub fn answer(&self, yes: bool) -> Result<(), String> {
        if self.run.lock().unwrap_or_else(|e| e.into_inner()).asking.is_none() { return Err("nothing_asked".into()); }
        let mut g = self.child.lock().unwrap_or_else(|e| e.into_inner());
        let (_, input) = g.as_mut().ok_or("not_running")?;
        input.write_all(if yes { b"yes\n" } else { b"no\n" }).map_err(|e| e.to_string())?;
        input.flush().map_err(|e| e.to_string())?;
        self.run.lock().unwrap_or_else(|e| e.into_inner()).asking = None;
        Ok(())
    }
    pub fn stop(&self) {
        if let Some((c, _)) = self.child.lock().unwrap_or_else(|e| e.into_inner()).as_mut() { let _ = c.kill(); }
    }
    /// Reload after a run finished (the background thread wrote the last result to disk).
    pub fn reload(&self) {
        if let Some(s) = std::fs::read(self.dir.join("attune_tests.json")).ok().and_then(|b| serde_json::from_slice::<Store>(&b).ok()) {
            *self.store.lock().unwrap_or_else(|e| e.into_inner()) = s;
        }
    }
    /// A screenshot from this app's own reports folder only.
    pub fn shot(&self, path: &str) -> Result<Vec<u8>, String> {
        let p = PathBuf::from(path);
        let base = self.dir.join("attune_reports");
        let real = p.canonicalize().map_err(|_| "not_found".to_string())?;
        if !real.starts_with(base.canonicalize().map_err(|_| "not_found".to_string())?) || real.extension().and_then(|e| e.to_str()) != Some("png") { return Err("not_allowed".into()); }
        std::fs::read(real).map_err(|e| e.to_string())
    }
}

/// Where adb is once downloaded (inside the app's tools folder), or the one on the PATH.
pub fn adb_in(tools: &Path) -> Option<PathBuf> {
    let p = tools.join("platform-tools").join(if cfg!(windows) { "adb.exe" } else { "adb" });
    p.is_file().then_some(p)
}

/// QU7: download Google's platform-tools (after Ali's Yes), checked by size + SHA-256, unpacked into tools/.
pub fn get_adb(tools: &Path, fetch: &dyn superapp_engine::download::Fetch, cancel: &AtomicBool) -> Result<PathBuf, String> {
    use superapp_engine::download::{self, Job};
    let dl = tools.join("_downloads");
    std::fs::create_dir_all(&dl).map_err(|e| format!("disk: {e}"))?;
    let zip = dl.join("platform-tools_r37.0.3-win.zip");
    let job = Job { url: ADB_URL.into(), dest: zip.clone(), size: ADB_SIZE, sha256: ADB_SHA256.into() };
    download::download(&job, fetch, download::free_space(&dl), cancel, std::time::Duration::from_secs(3), &mut |_, _| {}).map_err(|e| format!("{e:?}").chars().take(200).collect::<String>())?;
    let f = std::fs::File::open(&zip).map_err(|e| e.to_string())?;
    let mut a = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    for i in 0..a.len() {
        let mut e = a.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = e.enclosed_name() else { continue };  // never outside the tools folder
        let to = tools.join(rel);
        if e.is_dir() { std::fs::create_dir_all(&to).map_err(|e| e.to_string())?; continue; }
        if let Some(d) = to.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        let mut w = std::fs::File::create(&to).map_err(|e| e.to_string())?;
        std::io::copy(&mut e, &mut w).map_err(|e| e.to_string())?;
    }
    let _ = std::fs::remove_file(&zip);
    adb_in(tools).ok_or_else(|| "adb missing after unpacking".into())
}

// ---------- the screen's commands ----------

fn desk(app: &tauri::AppHandle) -> Arc<AttuneTestDesk> { use tauri::Manager; app.state::<Arc<AttuneTestDesk>>().inner().clone() }
fn tools(app: &tauri::AppHandle) -> PathBuf { use tauri::Manager; app.path().app_data_dir().unwrap_or_default().join("tools") }
fn now() -> u64 { crate::duet_desk::now_ms() }

#[tauri::command]
pub fn at_view(app: tauri::AppHandle) -> Value {
    let d = desk(&app);
    d.reload();
    let adb = adb_in(&tools(&app));
    json!({ "store": d.store(), "run": d.run_view(), "adb": adb.map(|p| p.to_string_lossy().to_string()) })
}

#[tauri::command]
pub async fn at_write(app: tauri::AppHandle, words: String) -> Result<Value, String> {
    let d = desk(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let (script, steps) = write_steps(&crate::local_model::AppModel(app), &words, &|s| d.parse(s), &AtomicBool::new(false))?;
        let asks = check_steps(&steps)?;
        Ok(json!({ "script": script, "steps": steps, "asks": asks }))
    }).await.map_err(|e| e.to_string())?
}

/// The steps as Ali changed them: read and checked again (shown before saving).
#[tauri::command]
pub async fn at_check(app: tauri::AppHandle, script: String) -> Result<Value, String> {
    let d = desk(&app);
    tauri::async_runtime::spawn_blocking(move || { let steps = d.parse(&script)?; let asks = check_steps(&steps)?; Ok(json!({ "steps": steps, "asks": asks })) }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn at_save(app: tauri::AppHandle, id: String, name: String, words: String, script: String) -> Result<Test, String> { desk(&app).save(&id, &name, &words, &script, now()) }
#[tauri::command]
pub fn at_delete(app: tauri::AppHandle, id: String) -> Result<(), String> { desk(&app).delete(&id) }
#[tauri::command]
pub fn at_settings(app: tauri::AppHandle, package: String, serial: String) -> Result<(), String> { desk(&app).settings(&package, &serial) }

#[tauri::command]
pub fn at_run(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let adb = adb_in(&tools(&app)).ok_or("no_adb")?;
    desk(&app).start(&id, &adb.to_string_lossy(), "adb", now())
}
#[tauri::command]
pub fn at_answer(app: tauri::AppHandle, yes: bool) -> Result<(), String> { desk(&app).answer(yes) }
#[tauri::command]
pub fn at_stop(app: tauri::AppHandle) { desk(&app).stop() }
#[tauri::command]
pub fn at_shot(app: tauri::AppHandle, path: String) -> Result<tauri::ipc::Response, String> { desk(&app).shot(&path).map(tauri::ipc::Response::new) }

#[tauri::command]
pub async fn at_devices(app: tauri::AppHandle) -> Result<Value, String> {
    let adb = adb_in(&tools(&app)).ok_or("no_adb")?;
    let d = desk(&app);
    tauri::async_runtime::spawn_blocking(move || d.call(json!({ "op": "devices", "adb": adb.to_string_lossy() }))).await.map_err(|e| e.to_string())?
}

/// QU7: Ali said yes on the card (8.2 MB from Google, its licence named): download, check, unpack.
#[tauri::command]
pub async fn at_adb_get(app: tauri::AppHandle) -> Result<String, String> {
    let t = tools(&app);
    tauri::async_runtime::spawn_blocking(move || get_adb(&t, &superapp_engine::download::Web::default(), &AtomicBool::new(false)).map(|p| p.to_string_lossy().to_string()))
        .await.map_err(|e| e.to_string())?
}
