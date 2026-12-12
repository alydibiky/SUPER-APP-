//! The daily agent on the laptop (Ali's LC2 + LC3): every minute, the tasks whose time came run as one chat turn with
//! the app's tools (sites read with Ali's sign-in, Excel, files, outside tools). Like a phone message, any step that
//! changes something waits as an exact action for Ali's Yes (PA3 "defer"); payments are refused by the gate. The
//! report lands in Needs you (source "tasks") and the chat keeps the whole turn. The exact rules: agent_tasks.rs.

use crate::agent_tasks::{self, Days, Run, Task, Tasks};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager};

/// Engine busy at the task's time: tried again every minute for this long.
const RETRY_MS: u64 = 2 * 3600 * 1000;

pub struct AgentDesk {
    pub tasks: Tasks,
    recipe: Arc<dyn Fn() -> crate::chat::ChatDesk + Send + Sync>,
    dates_file: PathBuf,
    one: Mutex<()>,
}

impl AgentDesk {
    pub fn new(file: Option<PathBuf>, recipe: Arc<dyn Fn() -> crate::chat::ChatDesk + Send + Sync>, dates_file: PathBuf) -> Self {
        Self { tasks: Tasks::open(file), recipe, dates_file, one: Mutex::new(()) }
    }

    /// Egypt's holidays for last year, this year and next (Ali's calendar choice in Settings → Dates).
    pub fn holidays(&self, now: u64) -> Vec<jiff::civil::Date> {
        let ds = crate::date_turn::DateStore::open(self.dates_file.clone()).get();
        let y = crate::duet::egypt(now).0.year();
        agent_tasks::holidays(&[y - 1, y, y + 1], ds.calc(), &ds.fixes())
    }

    pub fn view(&self, now: u64) -> Value {
        let h = self.holidays(now);
        let v: Vec<Value> = self.tasks.list().into_iter().map(|t| {
            let next = if t.on { agent_tasks::next_slot(&t, now, &h) } else { None };
            json!({ "task": t, "next_ms": next, "days_words": agent_tasks::days_words(&t.days), "time": agent_tasks::hhmm(t.at) })
        }).collect();
        json!({ "tasks": v })
    }

    /// One run: the instruction as a chat turn (outward steps wait for Ali's Yes), then the report.
    fn run(&self, app: &AppHandle, t: &Task, late: bool) -> Result<Run, String> {
        let _one = self.one.lock().unwrap_or_else(|e| e.into_inner());
        if app.try_state::<crate::StrengthDesk>().is_some_and(|s| s.store.progress.lock().unwrap().is_some()) { return Err("busy".into()); }
        let desk = (self.recipe)();
        desk.tools.defer.store(true, std::sync::atomic::Ordering::SeqCst);
        let waiting_before = desk.tools.pending.as_ref().map(|p| p.waiting().len()).unwrap_or(0);
        let (host, models) = (app.state::<crate::EngineHost>(), app.state::<crate::models::ModelsDesk>());
        let mut done = false;
        let mut err = None;
        desk.send_with(&host, &models, &agent_tasks::run_text(t, late), false, None, None, &mut |e| match e {
            crate::chat::ChatEvent::Done { .. } => done = true,
            crate::chat::ChatEvent::Error { code, .. } => err = Some(code),
            _ => {}
        });
        if !done { return Err(err.unwrap_or_else(|| "not_ready".into())); }
        let chat = desk.current_id();
        let answer = chat.as_ref().and_then(|c| desk.store()?.load(c).ok()).and_then(|c| c.turns.last().map(|x| x.answer.clone())).unwrap_or_default();
        let waiting = desk.tools.pending.as_ref().map(|p| p.waiting().len()).unwrap_or(0).saturating_sub(waiting_before);
        if chat.is_some() { use tauri::Emitter; let _ = app.emit("chats_changed", json!({ "id": chat, "from": "task" })); }
        Ok(Run { at_ms: crate::duet_desk::now_ms(), late, answer, chat, waiting, failed: false })
    }

    /// The minute's check: each due task once (marked before it runs, so a crash never runs it twice).
    pub fn tick(&self, app: &AppHandle, now: u64) {
        let h = self.holidays(now);
        for t in self.tasks.list() {
            let Some((slot, late)) = agent_tasks::due(&t, now, &h) else { continue };
            if !self.tasks.start(&t.id, slot) { continue; }
            let r = match self.run(app, &t, late) {
                Ok(r) => r,
                // the engine was busy or loading: give the time back and try again next minute (for 2 hours)
                Err(e) if crate::local_model::is_wait(&e) && now.saturating_sub(slot) < RETRY_MS => { self.tasks.unstart(&t.id, t.last_run_ms); continue; }
                Err(e) => Run { at_ms: now, late, answer: format!("Couldn't run: {e}"), chat: None, waiting: 0, failed: true },
            };
            if let Some(d) = crate::duet_desk::DESK.get() {
                d.offer_one(agent_tasks::notice(&t, slot, &r), now);
                use tauri::Emitter;
                let _ = app.emit("duet_changed", json!({ "needs": d.duet.needs_you().len(), "new": 1 }));
            }
            self.tasks.record(&t.id, r);
        }
    }
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(45));
        loop {
            if let Some(d) = app.try_state::<Arc<AgentDesk>>() { d.tick(&app, crate::duet_desk::now_ms()); }
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
    });
}

// ---------- the screen's commands ----------

fn desk(app: &AppHandle) -> Result<Arc<AgentDesk>, String> { app.try_state::<Arc<AgentDesk>>().map(|s| s.inner().clone()).ok_or_else(|| "not_ready".to_string()) }

#[tauri::command]
pub fn tasks_view(app: AppHandle) -> Result<Value, String> { Ok(desk(&app)?.view(crate::duet_desk::now_ms())) }

#[tauri::command]
pub fn tasks_save(app: AppHandle, id: String, name: String, instruction: String, at: u32, days: Days) -> Result<Value, String> {
    let d = desk(&app)?;
    let now = crate::duet_desk::now_ms();
    d.tasks.save(&id, &name, &instruction, at, &days, now).map_err(String::from)?;
    Ok(d.view(now))
}

#[tauri::command]
pub fn tasks_switch(app: AppHandle, id: String, on: bool) -> Result<Value, String> {
    let d = desk(&app)?;
    let now = crate::duet_desk::now_ms();
    d.tasks.switch(&id, on, now).map_err(String::from)?;
    Ok(d.view(now))
}

#[tauri::command]
pub fn tasks_delete(app: AppHandle, id: String) -> Result<Value, String> {
    let d = desk(&app)?;
    d.tasks.delete(&id).ok_or("not_found")?;
    Ok(d.view(crate::duet_desk::now_ms()))
}

/// "Run now": the same run, now (its daily time is not used up).
#[tauri::command]
pub async fn tasks_run_now(app: AppHandle, id: String) -> Result<Value, String> {
    let d = desk(&app)?;
    let t = d.tasks.get(&id).ok_or("not_found")?;
    let r = tauri::async_runtime::spawn_blocking({ let (app, d) = (app.clone(), d.clone()); move || d.run(&app, &t, false) }).await.map_err(|e| e.to_string())??;
    d.tasks.record(&id, r);
    Ok(d.view(crate::duet_desk::now_ms()))
}
