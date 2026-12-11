//! Personal agent PA3 (Ali's OK 2026-12-09, mockups/phase56_combined.html): "Anything that changes or sends: Yes / No
//! buttons. The exact action with its numbers. One press = that one action, once. Answer from the phone or the laptop."
//! A chat turn from the phone can't stop and wait for a tap (the phone hears the turn only when it ends), so a step
//! that needs Ali's OK is not done: it is kept here as one exact waiting action, and the answer says it is waiting.
//! Yes (from the phone or the laptop) runs exactly that step, once; No drops it; a second answer changes nothing.
//! The action gate still checks the step again when it runs (the tool may be off by then, or the stop pressed).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Mutex;

pub const MAX_WAITING: usize = 50;
/// A waiting action older than this is dropped unanswered (a week).
pub const KEEP_MS: u64 = 7 * 24 * 3600 * 1000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Action {
    pub id: String,
    pub made_ms: u64,
    /// "mcp" (an outside tool's step) | "remember" (a price to remember)
    pub kind: String,
    /// what Ali reads: "Notion · API-post-page"
    pub title: String,
    /// the exact details (the step's arguments, or the fact)
    pub detail: String,
    /// what is run on Yes (never shown to the AI again)
    pub payload: Value,
    /// "waiting" | "done" | "failed" | "declined"
    pub state: String,
    #[serde(default)]
    pub result: String,
    #[serde(default)]
    pub by: String,
}

pub struct PendingActions { file: Option<PathBuf>, list: Mutex<Vec<Action>>, n: Mutex<u64> }

impl PendingActions {
    pub fn open(file: Option<PathBuf>) -> Self {
        let list: Vec<Action> = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        Self { file, list: Mutex::new(list), n: Mutex::new(0) }
    }
    fn keep(&self, l: &[Action]) {
        let Some(f) = &self.file else { return };
        if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
        if let Ok(b) = serde_json::to_vec_pretty(l) { let _ = crate::phone_app::write_atomic(f, &b); }
    }
    /// A step waits for Ali. The same exact step already waiting is not added twice (its id is returned).
    pub fn add(&self, kind: &str, title: &str, detail: &str, payload: Value, now_ms: u64) -> Result<String, &'static str> {
        let mut l = self.list.lock().unwrap();
        l.retain(|a| a.state != "waiting" || now_ms.saturating_sub(a.made_ms) < KEEP_MS);
        if let Some(a) = l.iter().find(|a| a.state == "waiting" && a.kind == kind && a.payload == payload) { return Ok(a.id.clone()); }
        if l.iter().filter(|a| a.state == "waiting").count() >= MAX_WAITING { return Err("too_many_waiting"); }
        let mut n = self.n.lock().unwrap();
        *n += 1;
        let id = format!("a{now_ms}-{}", *n);
        l.push(Action { id: id.clone(), made_ms: now_ms, kind: kind.into(), title: title.into(), detail: detail.into(), payload, state: "waiting".into(), result: String::new(), by: String::new() });
        // the answered ones: the last 100 are kept for the log
        let answered: Vec<usize> = l.iter().enumerate().filter(|(_, a)| a.state != "waiting").map(|(i, _)| i).collect();
        if answered.len() > 100 { let cut = answered[answered.len() - 100]; let mut i = 0; l.retain(|a| { i += 1; a.state == "waiting" || i > cut }); }
        self.keep(&l);
        Ok(id)
    }
    pub fn waiting(&self) -> Vec<Action> { self.list.lock().unwrap().iter().filter(|a| a.state == "waiting").cloned().collect() }
    pub fn all(&self) -> Vec<Action> { self.list.lock().unwrap().clone() }
    /// Ali's Yes / No, once. `run` does the step on Yes (Ok = what happened, Err = why it couldn't).
    /// The action leaves "waiting" BEFORE it runs, so a second press (the other device) can't run it twice.
    pub fn answer(&self, id: &str, yes: bool, by: &str, run: &mut dyn FnMut(&Action) -> Result<String, String>) -> Result<Action, &'static str> {
        let a = {
            let mut l = self.list.lock().unwrap();
            let a = l.iter_mut().find(|a| a.id == id).ok_or("no_item")?;
            if a.state != "waiting" { return Err("already_answered"); }
            a.state = if yes { "running".into() } else { "declined".into() };
            a.by = by.into();
            let c = a.clone();
            self.keep(&l);
            c
        };
        if !yes { return Ok(a); }
        let r = run(&a);
        let mut l = self.list.lock().unwrap();
        let x = l.iter_mut().find(|x| x.id == id).ok_or("no_item")?;
        match r { Ok(s) => { x.state = "done".into(); x.result = s; } Err(e) => { x.state = "failed".into(); x.result = e; } }
        let out = x.clone();
        self.keep(&l);
        Ok(out)
    }
}

// ---- the laptop's screen (the same list and the same once-only answer as the phone) ------------------------------

#[tauri::command]
pub fn actions_list(desk: tauri::State<'_, crate::chat::ChatDesk>) -> Vec<Action> { desk.tools.pending.as_ref().map(|p| p.waiting()).unwrap_or_default() }

#[tauri::command]
pub async fn actions_answer(app: tauri::AppHandle, id: String, yes: bool) -> Result<Action, String> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || {
        let desk = app.state::<crate::chat::ChatDesk>();
        let p = desk.tools.pending.as_ref().ok_or("not_yet")?;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
        p.answer(&id, yes, "laptop", &mut |a| desk.tools.run_pending(a, now)).map_err(str::to_string)
    }).await.map_err(|e| e.to_string())?
}
