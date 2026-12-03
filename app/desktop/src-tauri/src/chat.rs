//! One chat turn, from Ali's message to the last word:
//! 0. a date question or a calculation? Code answers it exactly, with no model.
//! 1. which job is it? (`jobs::detect`, code, < 1 ms)
//! 2. which model does that job right now? (`choose::decide` through the Models desk: Ali's own pick wins)
//! 3. load it, unloading others only as the memory plan says (pinned Brain is never unloaded)
//! 4. stream the answer word by word (`stream::chat`), with Stop
//! 5. write the choice and its timing in "What the app decided".
//!
//! Everything stays on this computer: the engine listens on 127.0.0.1 only.

use crate::host::EngineHost;
use crate::models::ModelsDesk;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use superapp_engine::jobs::detect;
use superapp_engine::stream::{self, ChatError, Msg, Piece};

/// What the screen hears during one turn (sent as Tauri events "chat").
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChatEvent {
    /// The plan: job, model and why (before any loading).
    Plan { job: String, sure: bool, model: String, why: String, unload: Vec<String> },
    /// The model is being loaded (can take seconds for a big one).
    Loading { model: String },
    Token { text: String },
    /// A calculation that can be read two ways (ton, kilo, comma, percent): the app asks instead of guessing.
    Ask { code: String, detail: String },
    Thinking { text: String },
    Done { model: String, finish: String, first_ms: Option<u64>, total_ms: u64, load_ms: u64 },
    /// code: engine_not_ready | busy | empty | nothing_downloaded | nothing_fits | manual_too_big | load | engine | in_stream
    Error { code: String, detail: String },
}

/// Ali's private assistant: the instructions every model gets first.
pub const SYSTEM: &str = "You are Ali's private assistant inside the Super App, running fully on his own laptop. \
Answer in the same language and dialect he writes in: Egyptian Arabic gets Egyptian Arabic, English gets English. \
Be clear and short unless he asks for detail. Never invent numbers, names, prices or facts; if you are not sure, say so.";

/// Keep the conversation small enough for the model's memory: the newest turns, up to this many characters.
pub const HISTORY_CHARS: usize = 24_000;

#[derive(Default)]
pub struct ChatDesk {
    history: Mutex<Vec<Msg>>,
    cancel: Mutex<Option<Arc<AtomicBool>>>,
    busy: AtomicBool,
}

/// The newest messages that fit in `limit` characters (whole messages only, oldest dropped first).
pub fn trim_history(h: &[Msg], limit: usize) -> Vec<Msg> {
    let mut out = Vec::new();
    let mut used = 0;
    for m in h.iter().rev() {
        let n = m.content.chars().count();
        if used + n > limit && !out.is_empty() { break; }
        used += n;
        out.push(m.clone());
    }
    out.reverse();
    out
}

impl ChatDesk {
    pub fn stop(&self) -> bool {
        match self.cancel.lock().unwrap().as_ref() {
            Some(c) => { c.store(true, Ordering::SeqCst); true }
            None => false,
        }
    }

    pub fn clear(&self) {
        self.history.lock().unwrap().clear();
    }

    pub fn history(&self) -> Vec<Msg> {
        self.history.lock().unwrap().clone()
    }

    /// Run one turn. Blocks until the answer is finished: call it off the window's thread.
    pub fn send(&self, host: &EngineHost, desk: &ModelsDesk, text: &str, has_image: bool, max_tokens: Option<u32>, emit: &mut dyn FnMut(ChatEvent)) {
        if text.trim().is_empty() && !has_image { return emit(ChatEvent::Error { code: "empty".into(), detail: String::new() }); }
        if self.busy.swap(true, Ordering::SeqCst) { return emit(ChatEvent::Error { code: "busy".into(), detail: String::new() }); }
        self.turn(host, desk, text, has_image, max_tokens, emit);
        *self.cancel.lock().unwrap() = None;
        self.busy.store(false, Ordering::SeqCst);
    }

    /// A turn answered by code (calculator or calendar): keep it in the history, log it, say done.
    #[allow(clippy::too_many_arguments)]
    fn finish_tool(&self, desk: &ModelsDesk, text: &str, answer: String, tool: &str, why: &str, t0: std::time::Instant, emit: &mut dyn FnMut(ChatEvent)) {
        let ms = t0.elapsed().as_millis() as u64;
        let mut h = self.history.lock().unwrap();
        h.push(Msg { role: "user".into(), content: text.to_string() });
        h.push(Msg { role: "assistant".into(), content: answer });
        drop(h);
        desk.log("answered", tool, format!("job:Tool why:{why} first_ms:{ms}"));
        emit(ChatEvent::Done { model: tool.into(), finish: "stop".into(), first_ms: Some(ms), total_ms: ms, load_ms: 0 })
    }

    fn turn(&self, host: &EngineHost, desk: &ModelsDesk, text: &str, has_image: bool, max_tokens: Option<u32>, emit: &mut dyn FnMut(ChatEvent)) {
        let cancel = Arc::new(AtomicBool::new(false));
        *self.cancel.lock().unwrap() = Some(cancel.clone());
        // 0: only a calculation? The calculator answers exactly, at once, with no model (code decides exact things).
        let t0 = std::time::Instant::now();
        // 0a: a date question ("how many days between…", "add 30 days to…", working days with Egypt's
        // Friday + Saturday weekend): the calendar answers exactly, in the language Ali wrote in.
        if let Some(r) = superapp_tools::quick::quick_date(text) {
            let arabic = text.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c) && !('\u{0660}'..='\u{0669}').contains(&c));
            let (answer, why) = match r {
                Ok(a) => {
                    let shown = if arabic { a.ar } else { a.en };
                    emit(ChatEvent::Plan { job: "Tool".into(), sure: true, model: "calendar".into(), why: "tool_date".into(), unload: vec![] });
                    emit(ChatEvent::Token { text: shown.clone() });
                    (shown, "tool_date")
                }
                Err((code, detail)) => {
                    emit(ChatEvent::Plan { job: "Tool".into(), sure: true, model: "calendar".into(), why: "tool_ask".into(), unload: vec![] });
                    emit(ChatEvent::Ask { code: code.into(), detail: detail.clone() });
                    (detail, "tool_ask")
                }
            };
            return self.finish_tool(desk, text, answer, "calendar", why, t0, emit);
        }
        if let Some(q) = superapp_tools::quick::quick(text) {
            let (answer, why) = match q {
                superapp_tools::quick::Quick::Answer { value, exact, .. } => {
                    emit(ChatEvent::Plan { job: "Tool".into(), sure: true, model: "calculator".into(), why: if exact { "tool_exact" } else { "tool_rounded" }.into(), unload: vec![] });
                    emit(ChatEvent::Token { text: value.clone() });
                    (value, if exact { "tool_exact" } else { "tool_rounded" })
                }
                superapp_tools::quick::Quick::Ask { error, detail, .. } => {
                    emit(ChatEvent::Plan { job: "Tool".into(), sure: true, model: "calculator".into(), why: "tool_ask".into(), unload: vec![] });
                    emit(ChatEvent::Ask { code: error.into(), detail: detail.clone() });
                    (detail, "tool_ask")
                }
            };
            return self.finish_tool(desk, text, answer, "calculator", why, t0, emit);
        }
        let (Some(port), "ready") = (host.port(), host.status().state) else {
            return emit(ChatEvent::Error { code: "engine_not_ready".into(), detail: host.status().state.into() });
        };
        // 1–2: job, then model (the same chooser the Models screen shows)
        let d = detect(text, has_image);
        let job = format!("{:?}", d.job);
        let engine = host.models();
        let loaded: Vec<(String, &str, Option<u64>)> = engine.iter().map(|m| (m.id.clone(), m.state, m.size_mb)).collect();
        let view = desk.view(&loaded, host.budget_mb(), host.reserve_mb);
        let Some(plan) = view.plans.into_iter().find(|p| p.job == job) else {
            return emit(ChatEvent::Error { code: "nothing_downloaded".into(), detail: job });
        };
        let Some(model) = plan.model.clone() else {
            desk.log("answer_failed", "", format!("{job}: {}", plan.error));
            return emit(ChatEvent::Error { code: plan.error.into(), detail: job });
        };
        emit(ChatEvent::Plan { job: job.clone(), sure: d.sure, model: model.clone(), why: plan.why.into(), unload: plan.unload.clone() });
        // 3: load (the host's manager unloads per the memory plan)
        let mut load_ms = 0;
        if !engine.iter().any(|m| m.id == model && m.state == "loaded") {
            emit(ChatEvent::Loading { model: model.clone() });
            let l = host.load(&model);
            if !l.ok {
                desk.log("answer_failed", &model, format!("load: {} {}", l.error, l.detail));
                return emit(ChatEvent::Error { code: "load".into(), detail: format!("{} {}", l.error, l.detail).trim().to_string() });
            }
            load_ms = l.took_ms;
            if !l.unloaded.is_empty() { desk.log("unloaded", &l.unloaded.join(", "), format!("for:{model}")); }
        }
        // 4: stream
        let mut msgs = vec![Msg { role: "system".into(), content: SYSTEM.into() }];
        let mut past = trim_history(&self.history(), HISTORY_CHARS.saturating_sub(text.chars().count()));
        msgs.append(&mut past);
        msgs.push(Msg { role: "user".into(), content: text.to_string() });
        let r = stream::chat(port, &model, &msgs, max_tokens, &cancel, &mut |p| match p {
            Piece::Text(t) => emit(ChatEvent::Token { text: t.clone() }),
            Piece::Thinking(t) => emit(ChatEvent::Thinking { text: t.clone() }),
            _ => {}
        });
        match r {
            Ok(a) => {
                // Ali's own words are kept exactly as typed; a stopped answer is kept as far as it got.
                let mut h = self.history.lock().unwrap();
                h.push(Msg { role: "user".into(), content: text.to_string() });
                h.push(Msg { role: "assistant".into(), content: a.text.clone() });
                drop(h);
                desk.log("answered", &model, format!("job:{job} why:{} first_ms:{} load_ms:{load_ms}", plan.why, a.first_ms.map_or("-".into(), |v| v.to_string())));
                emit(ChatEvent::Done { model, finish: a.finish, first_ms: a.first_ms, total_ms: a.total_ms, load_ms });
            }
            Err(e) => {
                let (code, detail) = match e { ChatError::Engine(d) => ("engine", d), ChatError::InStream(d) => ("in_stream", d) };
                desk.log("answer_failed", &model, format!("{code}: {detail}"));
                emit(ChatEvent::Error { code: code.into(), detail });
            }
        }
    }
}
