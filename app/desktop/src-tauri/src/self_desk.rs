//! LC5 in the app: Settings → Changes and the chat's "change the app" flow. The rules are in `self_change.rs`;
//! this file keeps the list on disk, runs the slow steps (the model, the tests) away from the screen, and calls Git.
//! The app's source folder is Ali's pick (a Git copy of the Super App's code); with none chosen, nothing can change.
use crate::local_model::AppModel;
use crate::self_change::*;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub struct SelfDesk { pub dir: PathBuf, pub lock: Mutex<()>, pub busy: Mutex<Option<String>> }

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
struct Saved { changes: Changes, source: String }

fn now() -> u64 { crate::duet_desk::now_ms() }

/// The app's own test commands, run in the copy. They are fixed here; the model never chooses them.
pub fn test_commands() -> Vec<Vec<String>> {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let npm: &[&str] = if cfg!(windows) { &["cmd", "/C", "npm", "--prefix", "app/desktop", "test"] } else { &["npm", "--prefix", "app/desktop", "test"] };
    vec![s(npm), s(&["cargo", "test", "--manifest-path", "app/desktop/src-tauri/Cargo.toml"])]
}

impl SelfDesk {
    fn file(&self) -> PathBuf { self.dir.join("changes.json") }
    fn load(&self) -> Saved { std::fs::read(self.file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    fn keep(&self, s: &Saved) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        crate::phone_app::write_atomic(&self.file(), &serde_json::to_vec(s).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    }
    fn with<T>(&self, f: impl FnOnce(&mut Saved) -> Result<T, String>) -> Result<T, String> {
        let _one = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut s = self.load();
        let t = f(&mut s)?;
        self.keep(&s)?;
        Ok(t)
    }
    fn repo(&self) -> Result<Repo, String> {
        let src = self.load().source;
        if src.is_empty() { return Err("no_source".into()); }
        let dir = PathBuf::from(src);
        if !dir.join(".git").exists() { return Err("source_not_git".into()); }
        Ok(Repo { dir })
    }
    pub fn view(&self) -> Value {
        let s = self.load();
        json!({ "source": s.source, "list": s.changes.list, "busy": *self.busy.lock().unwrap_or_else(|e| e.into_inner()) })
    }
    /// The build + test step, run in the background after "OK, build it".
    fn build(&self, app: &tauri::AppHandle, id: &str) -> Result<(), String> {
        let repo = self.repo()?;
        let c = self.load().changes.list.into_iter().find(|c| c.id == id).ok_or("no_change")?;
        let plan = Plan { files: c.read.clone(), understood: c.understood.clone(), preview: String::new() };
        let read = |p: &str| repo.read(p);
        let (edits, _) = write_change(&AppModel(app.clone()), &c.ask, &plan, &read, &AtomicBool::new(false))?;
        let (checked, commit) = repo.build(id, &c.ask, &edits)?;
        self.with(|s| s.changes.built(id, checked, &commit))?;
        let mut all = TestRun { ok: true, ..Default::default() };
        for cmd in test_commands() {
            let r = repo.test(id, &cmd)?;
            all.ok &= r.ok;
            all.passed += r.passed;
            all.failed += r.failed;
            all.names.extend(r.names);
        }
        let good = self.with(|s| s.changes.tested(id, all, now()))?;
        if !good { repo.tidy(id); }
        Ok(())
    }
}

fn desk(app: &tauri::AppHandle) -> Arc<SelfDesk> { use tauri::Manager; app.state::<Arc<SelfDesk>>().inner().clone() }

#[tauri::command]
pub fn changes_view(app: tauri::AppHandle) -> Value { desk(&app).view() }

/// Ali picks the folder with the app's source (a Git copy). Checked: it must be a Git folder with the app in it.
#[tauri::command]
pub fn changes_source(app: tauri::AppHandle, dir: String) -> Result<Value, String> {
    let d = desk(&app);
    let p = PathBuf::from(dir.trim());
    if !p.join(".git").exists() { return Err("source_not_git".into()); }
    if !p.join("app/desktop/src-tauri/Cargo.toml").exists() { return Err("source_not_super_app".into()); }
    d.with(|s| { s.source = p.to_string_lossy().to_string(); Ok(()) })?;
    Ok(d.view())
}

/// Ali asks for a change in words: the model reads the code and makes the plan + preview (nothing changes yet).
#[tauri::command]
pub async fn change_ask(app: tauri::AppHandle, ask: String) -> Result<Value, String> {
    let d = desk(&app);
    let repo = d.repo()?;
    let ask = ask.trim().to_string();
    if ask.is_empty() { return Err("empty".into()); }
    let a2 = app.clone();
    let ask2 = ask.clone();
    let plan = tauri::async_runtime::spawn_blocking(move || {
        let list = repo.files()?;
        plan_change(&AppModel(a2), &ask2, &list, &|p| repo.read(p), &AtomicBool::new(false))
    }).await.map_err(|e| e.to_string())??;
    let id = d.with(|s| {
        let id = s.changes.plan(&ask, plan.understood, plan.preview, now());
        if let Some(c) = s.changes.list.iter_mut().find(|c| c.id == id) { c.read = plan.files; }
        Ok(id)
    })?;
    Ok(json!({ "id": id, "view": d.view() }))
}

/// "OK, build it": builds on a copy and runs every test, in the background. One change at a time.
#[tauri::command]
pub fn change_ok_plan(app: tauri::AppHandle, id: String) -> Result<Value, String> {
    let d = desk(&app);
    {
        let mut b = d.busy.lock().unwrap_or_else(|e| e.into_inner());
        if b.is_some() { return Err("busy".into()); }
        d.with(|s| s.changes.ok_plan(&id))?;
        *b = Some(id.clone());
    }
    let (d2, app2) = (d.clone(), app.clone());
    std::thread::spawn(move || {
        if let Err(e) = d2.build(&app2, &id) { let _ = d2.with(|s| s.changes.failed(&id, &e, now())); }
        *d2.busy.lock().unwrap_or_else(|e| e.into_inner()) = None;
    });
    Ok(d.view())
}

/// One OK on "Switch it on". A red change needs two (SI-5); the second press switches it on.
#[tauri::command]
pub fn change_ok(app: tauri::AppHandle, id: String) -> Result<Value, String> {
    let d = desk(&app);
    if d.with(|s| s.changes.ok_switch(&id))? {
        let commit = d.repo()?.switch_on(&id)?;
        d.with(|s| s.changes.switched_on(&id, now()))?;
        let _ = commit;
    }
    Ok(d.view())
}

/// "Back to before": a Git revert of that change.
#[tauri::command]
pub fn change_back(app: tauri::AppHandle, id: String) -> Result<Value, String> {
    let d = desk(&app);
    let c = d.load().changes.list.into_iter().find(|c| c.id == id).ok_or("no_change")?;
    if c.stage != Stage::On { return Err("not_on".into()); }
    let back = d.repo()?.back(&c.commit)?;
    d.with(|s| s.changes.undone(&id, &back, now()))?;
    Ok(d.view())
}

/// "Change something" / "No": drops a plan or a tested change that wasn't switched on (the copy is tidied away).
#[tauri::command]
pub fn change_drop(app: tauri::AppHandle, id: String) -> Result<Value, String> {
    let d = desk(&app);
    if d.busy.lock().unwrap_or_else(|e| e.into_inner()).as_deref() == Some(id.as_str()) { return Err("busy".into()); }
    d.with(|s| s.changes.drop_plan(&id, now()))?;
    if let Ok(r) = d.repo() { r.tidy(&id); }
    Ok(d.view())
}
