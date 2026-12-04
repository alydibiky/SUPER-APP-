//! One chat turn, from Ali's message to the last word:
//! 0. a date question or a calculation? Code answers it exactly, with no model.
//! 0b. does it need the internet? (`web_turn::decide`): ask Ali first, or search with only the words.
//! 1. which job is it? (`jobs::detect`, code, < 1 ms)
//! 2. which model does that job right now? (`choose::decide` through the Models desk: Ali's own pick wins)
//! 3. load it, unloading others only as the memory plan says (pinned Brain is never unloaded)
//! 4. stream the answer word by word (`stream::chat`), with Stop
//! 5. write the choice and its timing in "What the app decided".
//!
//! Everything stays on this computer: the engine listens on 127.0.0.1 only.

use crate::chats::{now_ms, title_of, ChatRow, ChatStore, SavedChat, SavedTurn, SavedWeb, StoreError};
use crate::host::EngineHost;
use crate::models::ModelsDesk;
use crate::web_turn::{self, Source, Step, WebChoice, WebDesk};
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
    /// The question needs the internet and Ali must say yes first (cards A/C). `clean`: the words
    /// without private things; `no_key`: no Brave key saved yet. The turn ends here, unsaved.
    WebAsk { reason: String, query: String, clean: Option<String>, private: Vec<String>, no_key: bool },
    /// Searching the web with exactly these words (the line with Stop).
    Searching { query: String, reason: String },
    /// The pages found; the answer that follows cites them as [1], [2]. `at`: when they were fetched.
    Sources { query: String, at: String, sources: Vec<Source> },
    /// The search could not run (offline | bad_key | limit | no_key | service): the answer comes
    /// from the laptop and is marked "may be old".
    WebFailed { code: String },
    Done { model: String, finish: String, first_ms: Option<u64>, total_ms: u64, load_ms: u64 },
    /// code: engine_not_ready | busy | empty | nothing_downloaded | nothing_fits | manual_too_big | load | engine | in_stream | stopped
    Error { code: String, detail: String },
}

/// Ali's private assistant: the instructions every model gets first.
pub const SYSTEM: &str = "You are Ali's private assistant inside the Super App, running fully on his own laptop. \
Answer in the same language and dialect he writes in: Egyptian Arabic gets Egyptian Arabic, English gets English. \
Be clear and short unless he asks for detail. Never invent numbers, names, prices or facts; if you are not sure, say so.";

/// The instructions plus today's date from Ali's laptop clock (a model can't know the date by itself).
/// A date that can't be read is left out rather than guessed.
pub fn system_prompt(today: Option<&str>) -> String {
    match today.map(superapp_tools::dates::parse_date) {
        Some(Ok(d)) => {
            let (en, _) = superapp_tools::dates::weekday_names(d);
            format!("{SYSTEM} Today is {d} ({en}), from Ali's laptop clock. Your own knowledge stops at your training date: for news, prices, rates or anything that may have changed since, say so instead of guessing.")
        }
        _ => SYSTEM.to_string(),
    }
}

/// What the model reads: ONE system message (instructions, today's date, and the web sources note if
/// any; some models refuse a second system message), the newest history that fits, then Ali's words.
pub fn messages(today: Option<&str>, web_note: Option<&str>, history: &[Msg], text: &str) -> Vec<Msg> {
    let mut system = system_prompt(today);
    if let Some(n) = web_note { system = format!("{system}\n\n{n}"); }
    let web_chars = web_note.map_or(0, |n| n.chars().count());
    let mut msgs = vec![Msg { role: "system".into(), content: system }];
    msgs.extend(trim_history(history, HISTORY_CHARS.saturating_sub(text.chars().count() + web_chars)));
    msgs.push(Msg { role: "user".into(), content: text.to_string() });
    msgs
}

/// Arabic letters in the message (Arabic digits alone don't count).
pub fn is_arabic(text: &str) -> bool {
    text.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c) && !('\u{0660}'..='\u{0669}').contains(&c))
}

/// Keep the conversation small enough for the model's memory: the newest turns, up to this many characters.
pub const HISTORY_CHARS: usize = 24_000;

#[derive(Default)]
pub struct ChatDesk {
    history: Mutex<Vec<Msg>>,
    cancel: Mutex<Option<Arc<AtomicBool>>>,
    busy: AtomicBool,
    /// Where chats are saved (None in tests that don't need saving).
    store: Option<ChatStore>,
    /// Today's date from the laptop's clock (set by the screen with each message).
    today: Mutex<Option<String>>,
    /// The chat on screen; created on its first finished answer.
    current: Mutex<Option<SavedChat>>,
    /// The laptop's clock as Ali sees it ("2026-12-04 10:42"), for "fetched at" under web sources.
    clock: Mutex<Option<String>>,
    /// Web search: settings, the searcher, names to keep private.
    pub web: WebDesk,
}

/// One event changes the turn being saved, the same way the screen's `apply` does.
pub fn record(t: &mut SavedTurn, e: &ChatEvent) {
    match e {
        ChatEvent::Plan { job, model, why, .. } => { t.job = job.clone(); t.model = model.clone(); t.why = why.clone(); }
        ChatEvent::Loading { model } => t.model = model.clone(),
        ChatEvent::Token { text } => t.answer.push_str(text),
        ChatEvent::Thinking { text } => t.thinking.push_str(text),
        ChatEvent::Ask { code, detail } => t.ask = Some((code.clone(), detail.clone())),
        ChatEvent::Searching { query, .. } => t.web = Some(SavedWeb { query: query.clone(), ..Default::default() }),
        ChatEvent::Sources { at, sources, .. } => {
            let w = t.web.get_or_insert_with(Default::default);
            w.at = at.clone();
            w.sources = sources.clone();
        }
        ChatEvent::WebFailed { code } => t.web.get_or_insert_with(Default::default).failed = Some(code.clone()),
        ChatEvent::WebAsk { .. } => {}
        ChatEvent::Done { model, finish, first_ms, total_ms, load_ms } => {
            t.model = model.clone(); t.finish = finish.clone(); t.first_ms = *first_ms; t.total_ms = *total_ms; t.load_ms = *load_ms;
        }
        ChatEvent::Error { .. } => {}
    }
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
    pub fn with_store(store: ChatStore) -> Self {
        Self { store: Some(store), ..Default::default() }
    }

    /// The saved chats, newest first (or only those matching `query`).
    pub fn list(&self, query: &str) -> Vec<ChatRow> {
        match &self.store { Some(s) if query.trim().is_empty() => s.list(), Some(s) => s.search(query), None => vec![] }
    }

    /// Open a saved chat: its turns come back on screen and in the model's memory.
    pub fn open(&self, id: &str) -> Result<SavedChat, StoreError> {
        if self.busy.load(Ordering::SeqCst) { return Err(StoreError::Busy); }
        let chat = self.store.as_ref().ok_or(StoreError::NotFound)?.load(id)?;
        let mut h = self.history.lock().unwrap();
        h.clear();
        for t in &chat.turns {
            h.push(Msg { role: "user".into(), content: t.user.clone() });
            h.push(Msg { role: "assistant".into(), content: t.answer.clone() });
        }
        drop(h);
        *self.current.lock().unwrap() = Some(chat.clone());
        Ok(chat)
    }

    /// Move a saved chat to the trash folder (the screen asks Ali first). If it is open, start a new one.
    pub fn trash(&self, id: &str) -> Result<(), StoreError> {
        self.store.as_ref().ok_or(StoreError::NotFound)?.trash(id)?;
        if self.current_id().as_deref() == Some(id) { self.clear(); }
        Ok(())
    }

    pub fn with_web(mut self, web: WebDesk) -> Self {
        self.web = web;
        self
    }

    pub fn set_today(&self, d: Option<String>) {
        *self.today.lock().unwrap() = d;
    }

    pub fn set_clock(&self, c: Option<String>) {
        *self.clock.lock().unwrap() = c;
    }

    pub fn current_id(&self) -> Option<String> {
        self.current.lock().unwrap().as_ref().map(|c| c.id.clone())
    }

    /// Keep a finished turn in the open chat and save it at once.
    fn keep(&self, turn: SavedTurn) {
        let Some(store) = &self.store else { return };
        let mut cur = self.current.lock().unwrap();
        let now = now_ms();
        let chat = cur.get_or_insert_with(|| SavedChat { id: store.new_id(), title: title_of(&turn.user), created_ms: now, updated_ms: now, turns: vec![] });
        chat.turns.push(turn);
        chat.updated_ms = now;
        if let Err(e) = store.save(chat) { eprintln!("chat not saved: {e:?}"); }
    }

    pub fn stop(&self) -> bool {
        match self.cancel.lock().unwrap().as_ref() {
            Some(c) => { c.store(true, Ordering::SeqCst); true }
            None => false,
        }
    }

    /// "New chat": the next message starts a new saved chat (the old one stays saved).
    pub fn clear(&self) {
        self.history.lock().unwrap().clear();
        *self.current.lock().unwrap() = None;
    }

    pub fn history(&self) -> Vec<Msg> {
        self.history.lock().unwrap().clone()
    }

    /// Run one turn. Blocks until the answer is finished: call it off the window's thread.
    pub fn send(&self, host: &EngineHost, desk: &ModelsDesk, text: &str, has_image: bool, max_tokens: Option<u32>, emit: &mut dyn FnMut(ChatEvent)) {
        self.send_with(host, desk, text, has_image, max_tokens, None, emit)
    }

    /// The same, with Ali's answer to the web card ("search these words" / "answer without internet").
    #[allow(clippy::too_many_arguments)]
    pub fn send_with(&self, host: &EngineHost, desk: &ModelsDesk, text: &str, has_image: bool, max_tokens: Option<u32>, web: Option<WebChoice>, emit: &mut dyn FnMut(ChatEvent)) {
        if text.trim().is_empty() && !has_image { return emit(ChatEvent::Error { code: "empty".into(), detail: String::new() }); }
        if self.busy.swap(true, Ordering::SeqCst) { return emit(ChatEvent::Error { code: "busy".into(), detail: String::new() }); }
        let mut saved = SavedTurn { user: text.to_string(), ..Default::default() };
        let mut done = false;
        self.turn(host, desk, text, has_image, max_tokens, web.as_ref(), &mut |e| {
            record(&mut saved, &e);
            done |= matches!(e, ChatEvent::Done { .. });
            emit(e)
        });
        // Only finished turns are saved (the same ones the model remembers).
        if done { self.keep(saved); }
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

    #[allow(clippy::too_many_arguments)]
    fn turn(&self, host: &EngineHost, desk: &ModelsDesk, text: &str, has_image: bool, max_tokens: Option<u32>, web: Option<&WebChoice>, emit: &mut dyn FnMut(ChatEvent)) {
        let cancel = Arc::new(AtomicBool::new(false));
        *self.cancel.lock().unwrap() = Some(cancel.clone());
        // 0: only a calculation? The calculator answers exactly, at once, with no model (code decides exact things).
        let t0 = std::time::Instant::now();
        // 0a: a date question ("how many days between…", "add 30 days to…", working days with Egypt's
        // Friday + Saturday weekend): the calendar answers exactly, in the language Ali wrote in.
        if let Some(r) = superapp_tools::quick::quick_date(text) {
            let arabic = is_arabic(text);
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
        // 0b: the internet? Code decides; asking needs no model, so the card shows at once.
        let settings = self.web.settings.get();
        let step = web_turn::decide(text, web, &settings, &self.web.names);
        if let Step::Ask { reason, query, clean, private, no_key } = step {
            return emit(ChatEvent::WebAsk { reason: reason.into(), query, clean, private: private.into_iter().map(String::from).collect(), no_key });
        }
        let (Some(port), "ready") = (host.port(), host.status().state) else {
            return emit(ChatEvent::Error { code: "engine_not_ready".into(), detail: host.status().state.into() });
        };
        // Search only once the engine can answer, so a search is never wasted.
        let mut web_note: Option<String> = None;
        if let Step::Search { query, reason } = &step {
            emit(ChatEvent::Searching { query: query.clone(), reason: (*reason).into() });
            let when = self.clock.lock().unwrap().clone().or_else(|| self.today.lock().unwrap().clone()).unwrap_or_default();
            match web_turn::run(&*self.web.searcher, &settings.key, query, is_arabic(text), &when, &cancel) {
                None => {
                    desk.log("web_stopped", "brave", format!("why:{reason}"));
                    return emit(ChatEvent::Error { code: "stopped".into(), detail: String::new() });
                }
                Some(Ok(f)) => {
                    // U6: every search is written down (the words are Ali's own activity, on his laptop).
                    desk.log("web_search", "brave", format!("why:{reason} results:{} opened:{} words:{query}", f.sources.len(), f.sources.iter().filter(|s| s.opened).count()));
                    emit(ChatEvent::Sources { query: query.clone(), at: when, sources: f.sources });
                    web_note = Some(f.note);
                }
                Some(Err(e)) => {
                    desk.log("web_failed", "brave", format!("why:{reason} {}", e.code())); // the code only: never the key
                    emit(ChatEvent::WebFailed { code: e.code().into() });
                    web_note = Some(web_turn::NO_WEB_NOTE.into());
                }
            }
        }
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
        let today = self.today.lock().unwrap().clone();
        let msgs = messages(today.as_deref(), web_note.as_deref(), &self.history(), text);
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
