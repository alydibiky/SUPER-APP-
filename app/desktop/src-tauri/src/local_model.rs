//! The laptop's own model for helpers that work in the background (support drafts, Attune questions).
//!
//! One shared path: the app's chat engine (`ChatDesk::ask_msgs`), only while it is idle, so Ali's own chat always
//! comes first. The helper builds the exact messages it sends (no chat history, no memory, no files), and the answer
//! comes from 127.0.0.1 only: nothing leaves the laptop.

use std::sync::atomic::AtomicBool;
use superapp_engine::stream::Msg;

/// Ask the laptop's model. Err with a reason: "busy" / "not_ready" / "no_model" / "engine_…" (try again later),
/// "stopped" (cancelled), "empty".
pub trait Model: Send + Sync {
    fn ask(&self, job_text: &str, msgs: &[Msg], max_tokens: u32, cancel: &AtomicBool) -> Result<String, String>;
}

/// The engine is busy, off or has no model for this job: the item waits and is tried again when it is idle.
pub fn is_wait(e: &str) -> bool { matches!(e, "busy" | "not_ready" | "no_model") || e.starts_with("engine_") }

/// Messages from a helper's JSON ([{role, content}]); anything else is dropped.
pub fn msgs_of(v: &serde_json::Value) -> Vec<Msg> {
    v.as_array().into_iter().flatten().filter_map(|m| Some(Msg { role: m.get("role")?.as_str()?.to_string(), content: m.get("content")?.as_str()?.to_string() })).collect()
}

/// The app's model: the chat engine, idle only.
pub struct AppModel(pub tauri::AppHandle);
impl Model for AppModel {
    fn ask(&self, job_text: &str, msgs: &[Msg], max_tokens: u32, cancel: &AtomicBool) -> Result<String, String> {
        use tauri::Manager;
        let app = &self.0;
        let chat = app.try_state::<crate::chat::ChatDesk>().ok_or("not_ready")?;
        let host = app.try_state::<crate::host::EngineHost>().ok_or("not_ready")?;
        let models = app.try_state::<crate::models::ModelsDesk>().ok_or("not_ready")?;
        chat.ask_msgs(&host, &models, job_text, msgs, max_tokens, cancel)
    }
}

/// A model on a known port (tests and the PX13 check): the same request the app sends.
pub struct PortModel { pub port: u16, pub model: String }
impl Model for PortModel {
    fn ask(&self, _job_text: &str, msgs: &[Msg], max_tokens: u32, cancel: &AtomicBool) -> Result<String, String> {
        crate::chat::ask_port(self.port, &self.model, msgs, max_tokens, cancel)
    }
}

/// Wakes a background helper at once (new work) instead of at its next round.
#[derive(Clone, Default)]
pub struct Bell(pub std::sync::Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>);
impl Bell {
    pub fn ring(&self) { let (m, cv) = &*self.0; *m.lock().unwrap_or_else(|e| e.into_inner()) = true; cv.notify_one(); }
    /// Wait until rung or `limit` passes.
    pub fn wait(&self, limit: std::time::Duration) {
        let (m, cv) = &*self.0;
        let rung = m.lock().unwrap_or_else(|e| e.into_inner());
        let (mut rung, _) = cv.wait_timeout_while(rung, limit, |r| !*r).unwrap_or_else(|e| e.into_inner());
        *rung = false;
    }
}
