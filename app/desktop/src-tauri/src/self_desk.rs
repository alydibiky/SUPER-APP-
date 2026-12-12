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
struct Saved { changes: Changes, source: String, build: AppBuild }

/// "Make the new app": where it is (idle / building / ready / failed), the step now, and the installer when ready.
#[derive(serde::Serialize, serde::Deserialize, Default, Clone)]
#[serde(default)]
pub struct AppBuild { pub state: String, pub step: String, pub installer: String, pub why: String, pub at_ms: u64 }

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
        json!({ "source": s.source, "list": s.changes.list, "busy": *self.busy.lock().unwrap_or_else(|e| e.into_inner()), "build": s.build })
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

// ---------- "Make the new app" ----------

fn quiet_run(cmd: &[String], dir: &std::path::Path) -> Result<String, String> {
    let (prog, args) = cmd.split_first().ok_or("no_command")?;
    let mut c = std::process::Command::new(prog);
    crate::code_tool::quiet(&mut c);  // no black window on Windows
    let out = c.args(args).current_dir(dir).output().map_err(|e| format!("{prog}: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    if out.status.success() { Ok(text) } else { Err(text.lines().rev().take(6).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n")) }
}

fn has_tool(t: &str) -> bool {
    let dir = std::env::temp_dir();
    if t == "msvc" {
        if !cfg!(windows) { return quiet_run(&["cc".into(), "--version".into()], &dir).is_ok(); }
        let vswhere = std::path::PathBuf::from(std::env::var("ProgramFiles(x86)").unwrap_or_default()).join("Microsoft Visual Studio/Installer/vswhere.exe");
        return quiet_run(&[vswhere.to_string_lossy().to_string(), "-latest".into(), "-requires".into(), "Microsoft.VisualStudio.Component.VC.Tools.x86.x64".into(), "-property".into(), "installationPath".into()], &dir)
            .is_ok_and(|o| !o.trim().is_empty());
    }
    let cmd: Vec<String> = if cfg!(windows) { vec!["cmd".into(), "/C".into(), t.into(), "--version".into()] } else { vec![t.into(), "--version".into()] };
    quiet_run(&cmd, &dir).is_ok()
}

fn copy_tree(from: &std::path::Path, to: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(from).map_err(|e| e.to_string())?.flatten() {
        let (a, b) = (e.path(), to.join(e.file_name()));
        if a.is_dir() { copy_tree(&a, &b)? } else { std::fs::copy(&a, &b).map_err(|e| e.to_string())?; }
    }
    Ok(())
}

/// The build tools on this laptop: [{id, name, ok}].
#[tauri::command]
pub async fn changes_tools() -> Value {
    tauri::async_runtime::spawn_blocking(|| json!(TOOLS.iter().map(|(id, name, _)| json!({ "id": id, "name": name, "ok": has_tool(id) })).collect::<Vec<_>>()))
        .await.unwrap_or(json!([]))
}

/// Ali pressed Install on a missing tool (the screen asked first): Windows' own installer, a fixed line.
#[tauri::command]
pub async fn changes_install_tool(tool: String) -> Result<Value, String> {
    let line = winget_line(&tool).ok_or("unknown_tool")?;
    tauri::async_runtime::spawn_blocking(move || quiet_run(&line, &std::env::temp_dir())).await.map_err(|e| e.to_string())??;
    Ok(json!({ "ok": has_tool(&tool) }))
}

/// "Get the app's code": a Git copy from GitHub into the folder Ali chose (Git asks him to sign in to GitHub in
/// the browser if the code is private). The folder must be new or empty; then it becomes the source folder.
#[tauri::command]
pub async fn changes_clone(app: tauri::AppHandle, url: String, dir: String) -> Result<Value, String> {
    let url = clone_url(&url).map_err(String::from)?;
    let to = PathBuf::from(dir.trim());
    if to.as_os_str().is_empty() || !to.is_absolute() { return Err("choose_a_folder".into()); }
    if to.exists() && std::fs::read_dir(&to).map(|mut r| r.next().is_some()).unwrap_or(true) { return Err("folder_not_empty".into()); }
    let to2 = to.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let parent = to2.parent().ok_or("choose_a_folder")?.to_path_buf();
        std::fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
        quiet_run(&["git".into(), "-c".into(), "core.autocrlf=false".into(), "clone".into(), "--quiet".into(), "-c".into(), "core.autocrlf=false".into(), url, to2.to_string_lossy().to_string()], &parent)
    }).await.map_err(|e| e.to_string())??;
    changes_source(app, to.to_string_lossy().to_string())
}

/// "Make the new app": the fixed build steps, in the background; the newest installer is kept for "Install".
#[tauri::command]
pub fn change_make_app(app: tauri::AppHandle) -> Result<Value, String> {
    let d = desk(&app);
    let src = d.repo()?.dir;
    if d.load().build.state == "building" { return Err("busy".into()); }
    let app_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|x| x.to_path_buf())).ok_or("no_app_folder")?;
    d.with(|s| { s.build = AppBuild { state: "building".into(), step: "starting".into(), at_ms: now(), ..Default::default() }; Ok(()) })?;
    let d2 = d.clone();
    std::thread::spawn(move || {
        let steps = build_steps(&app_dir, src.join("app/desktop/node_modules").is_dir(), cfg!(windows));
        let r = (|| -> Result<String, String> {
            for st in &steps {
                match st {
                    BuildStep::Copy { from, to } => {
                        let _ = d2.with(|s| { s.build.step = format!("copying {to}"); Ok(()) });
                        let f = PathBuf::from(from);
                        if !f.is_dir() { return Err(format!("the running app has no {} folder", f.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default())); }
                        copy_tree(&f, &src.join(to))?;
                    }
                    BuildStep::Python { what, python, args, dir } => {
                        let _ = d2.with(|s| { s.build.step = what.clone(); Ok(()) });
                        let out = crate::code_tool::py_cmd(python).args(args).current_dir(src.join(dir)).output().map_err(|e| format!("{what}: {e}"))?;
                        if !out.status.success() { return Err(format!("{what}: {}", String::from_utf8_lossy(&out.stderr).lines().rev().take(6).collect::<Vec<_>>().join(" / "))); }
                    }
                    BuildStep::Run { what, cmd, dir } => {
                        let _ = d2.with(|s| { s.build.step = what.clone(); Ok(()) });
                        quiet_run(cmd, &src.join(dir)).map_err(|e| format!("{what}: {e}"))?;
                    }
                }
            }
            let nsis = src.join("app/desktop/src-tauri/target/release/bundle/nsis");
            let files: Vec<(String, u64)> = std::fs::read_dir(&nsis).map_err(|e| e.to_string())?.flatten().filter_map(|e| {
                let t = e.metadata().ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64;
                Some((e.file_name().to_string_lossy().to_string(), t))
            }).collect();
            let name = newest_installer(&files).ok_or("no installer was made")?;
            Ok(nsis.join(name).to_string_lossy().to_string())
        })();
        let _ = d2.with(|s| {
            s.build = match &r { Ok(p) => AppBuild { state: "ready".into(), installer: p.clone(), at_ms: now(), ..Default::default() },
                                 Err(e) => AppBuild { state: "failed".into(), why: e.clone(), at_ms: now(), ..Default::default() } };
            Ok(())
        });
    });
    Ok(d.view())
}

/// "Install the new app" (the screen asked first): opens the new installer; it closes this app while it installs.
#[tauri::command]
pub fn change_install_app(app: tauri::AppHandle) -> Result<Value, String> {
    let d = desk(&app);
    let b = d.load().build;
    if b.state != "ready" { return Err("not_ready".into()); }
    let p = PathBuf::from(&b.installer);
    if !p.is_file() || !p.to_string_lossy().to_lowercase().ends_with("-setup.exe") { return Err("installer_missing".into()); }
    std::process::Command::new(&p).spawn().map_err(|e| e.to_string())?;  // the installer's own window is wanted here
    Ok(d.view())
}
