//! One chat turn, from Ali's message to the last word:
//! - 0. a date question or a calculation? Code answers it exactly, with no model.
//! - 0b. engine not ready and the question needs the internet? (`web_turn::decide`, code only): the card.
//! - 1. which job is it? (`jobs::detect`, code, < 1 ms)
//! - 2. which model does that job right now? (`choose::decide` through the Models desk: Ali's own pick wins)
//! - 3. load it, unloading others only as the memory plan says (pinned Brain is never unloaded)
//! - 3b. the internet (S1–S8): the model reads the chat and plans (`research::parse_plan`, checked by
//!   code); private lines or the switch Off → ask Ali; else `web_turn::research` (known sources,
//!   free search, read pages, "enough?", ≤ 3 rounds, deep ≤ 5).
//! - 4. stream the answer word by word (`stream::chat`), with Stop
//! - 4b. every number in the answer is looked for in the sources (`research::check_numbers`).
//! - 5. write the choice and its timing in "What the app decided".
//!
//! Everything stays on this computer: the engine listens on 127.0.0.1 only.

use crate::chats::{
    now_ms, title_of, ChatRow, ChatStore, CheckedCite, CheckedNum, SavedChat, SavedFrom, SavedTurn,
    StoreError,
};
use crate::host::EngineHost;
use crate::models::ModelsDesk;
use crate::money_turn::{self, MoneyFix, Reading};
use crate::web_turn::{self, Job, Source, Step, WebChoice, WebDesk};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use superapp_engine::jobs::detect;
use superapp_engine::research::{self, Plan, Route};
use superapp_engine::stream::{self, ChatError, Msg, Piece};
use superapp_engine::web::needs_web;

/// What the screen hears during one turn (sent as Tauri events "chat").
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChatEvent {
    /// TR-U2/U3: the recordings in this message being written out (all of them together).
    Hearing { name: String, done_s: f64, total_s: f64 },
    /// TR-U2: one recording written out: its exact text (made by code), shown above the answer.
    Heard { heard: crate::transcriber_desk::Heard },
    /// TR-U3: long (or waiting behind another): it goes on in the 🎙 Transcriber; the screen asks Ali's words
    /// again by itself when it is done. The turn ends here.
    HearLater { ids: Vec<String>, name: String, seconds: f64, text: String },
    /// The plan: job, model and why (before any loading).
    Plan {
        job: String,
        sure: bool,
        model: String,
        why: String,
        unload: Vec<String>,
    },
    /// The model is being loaded (can take seconds for a big one).
    Loading {
        model: String,
    },
    Token {
        text: String,
    },
    /// A calculation that can be read two ways (ton, kilo, comma, percent): the app asks instead of guessing.
    Ask {
        code: String,
        detail: String,
    },
    Thinking {
        text: String,
    },
    /// The question needs the internet and Ali must say yes first (cards A/C). `queries`: the lines
    /// that would be searched; `clean`: the same without private things (empty = nothing private).
    /// `understood`: the model's one line (empty when code alone decided). The turn ends here, unsaved.
    WebAsk {
        reason: String,
        understood: String,
        queries: Vec<String>,
        clean: Vec<String>,
        private: Vec<String>,
    },
    /// What the model understood Ali wants (S1), and where it will look: local | search | weather | rate.
    /// `depth`: speed | balanced | deep (R2), empty for local.
    Understood {
        text: String,
        route: String,
        deep: bool,
        depth: String,
    },
    /// One research step as it happens (S3): known | search | read | round | blocked | cleaned.
    WebStep {
        step: String,
        detail: String,
    },
    /// Numbers in the answer, each with the sources that hold it (S4). Empty sources = couldn't confirm.
    Checked {
        numbers: Vec<CheckedNum>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        cites: Vec<CheckedCite>,
        /// C1 on screen (U9): (copy, original) — "[3] is a copy of [2], counted once".
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        copies: Vec<(usize, usize)>,
    },
    /// Some sources came from the copies saved on this laptop (R6): how many, how many were fetched now,
    /// the oldest saved time (unix seconds) and whether an old copy stood in for a failed internet.
    WebSaved {
        from_saved: usize,
        fetched: usize,
        oldest: u64,
        stale: bool,
    },
    /// Searching the web with exactly these words (the line with Stop).
    /// `depth`: speed | balanced | deep; `picked`: Ali chose it (else the model did); `rounds`: at most.
    Searching {
        query: String,
        reason: String,
        depth: String,
        picked: bool,
        rounds: usize,
    },
    /// The pages found; the answer that follows cites them as [1], [2]. `at`: when they were fetched.
    Sources {
        query: String,
        at: String,
        sources: Vec<Source>,
    },
    /// The search could not run (offline | blocked | service): the answer comes
    /// from the laptop and is marked "may be old".
    WebFailed {
        code: String,
    },
    /// R (R-U1, R-U3): the model that answers this question, the seconds it took to load (0 = it was
    /// already loaded, so no switch line), and the big brain to offer instead (None when it IS the big brain).
    Route {
        model: String,
        job: String,
        load_ms: u64,
        other: Option<String>,
        /// T2: 0 = one model answers; 1 = the big brain works it out; 2 = Jais writes the reply.
        step: u8,
    },
    /// T2: the big brain's work in step 1, as it comes (`all`: replaces what was there).
    Work {
        text: String,
        all: bool,
    },
    /// T2: code's number check of Jais's reply: ok | fixed (told once, fixed) | brain (still wrong:
    /// the brain's own answer is shown) | load (Jais could not answer: the brain's own answer).
    Writer {
        state: String,
    },
    Done {
        model: String,
        finish: String,
        first_ms: Option<u64>,
        total_ms: u64,
        load_ms: u64,
    },
    /// A money conversion worked out by code with a web rate (U1): the card.
    Money {
        card: Box<crate::money_turn::MoneyCard>,
    },
    /// A money question that can be read more than one way: the app asks with buttons (U5).
    MoneyAsk {
        ask: crate::money_turn::MoneyAsk,
    },
    /// A Hijri date, holiday or working-days answer computed by code (H1–H5).
    Date {
        card: Box<crate::date_turn::DateCard>,
    },
    /// A skill step (K-U2): step = read (SKILL.md read) | file (an extra file read, detail = its path)
    /// | scripts_wait (the skill has scripts; they wait for the locked code box).
    Skill {
        step: String,
        name: String,
        #[serde(default)]
        detail: String,
    },
    /// The answer holds a new skill written by the skill creator (K-U3): checked by code; Ali's tap saves it.
    SkillMade {
        name: String,
        description: String,
        text: String,
    },
    /// A tool the AI used (AI1, X-AI, M-AI): phase = call (asked, running) | done (with its result).
    Tool {
        phase: String,
        note: crate::tool_box::ToolNote,
    },
    /// The answer after a tool ran is held while code checks its numbers (Ali, 2026-12-05: "Yes",
    /// hold it, so a wrong number is never shown).
    Checking {},
    /// The whole answer, rewritten by the model after code found a number that wasn't in the tools'
    /// results; it replaces everything shown so far.
    Replace {
        text: String,
    },
    /// C-U2: the code wants the internet, or to save files into Ali's folder: Allow once / No.
    CodeAsk {
        ask: crate::code_tool::CodeAsk,
    },
    /// DS2c: the assistant this answer uses ("Using: …" with Change). how: auto | chosen | asked
    Using {
        chip: crate::chats::UsingChip,
    },
    /// DS2c: two or more assistants fit equally; Ali picks one (or none) before the answer starts.
    AssistantAsk {
        id: u64,
        options: Vec<(String, String)>,
    },
    /// DS3/DS3b: the deck's first slide in three looks; Ali taps Use this / Mix / 3 more.
    LooksAsk {
        ask: crate::file_tool::LooksAsk,
    },
    /// L-U3: Ali's corrections this answer used (code-checked): [id, question]; `fixed`: the first answer
    /// repeated a corrected mistake and was rewritten.
    Corrections {
        used: Vec<(u64, String)>,
        fixed: bool,
    },
    /// Code checked the answer's numbers against the tools' results (AI1).
    ToolCheck {
        check: crate::tool_box::ToolCheck,
    },
    /// LIB-U1: the library this answer reads ("📚 Using Crane manuals · Change").
    Library {
        using: crate::library_desk::LibUse,
    },
    /// LIB-U2–U6: every 📖 of the answer, checked by code (after up to 3 rewrites).
    Citations {
        citations: crate::library_desk::Citations,
    },
    /// code: engine_not_ready | busy | empty | nothing_downloaded | nothing_fits | manual_too_big | load | engine | in_stream | stopped
    Error {
        code: String,
        detail: String,
    },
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
pub fn messages(
    today: Option<&str>,
    web_note: Option<&str>,
    history: &[Msg],
    text: &str,
) -> Vec<Msg> {
    let mut system = system_prompt(today);
    if let Some(n) = web_note {
        system = format!("{system}\n\n{n}");
    }
    let web_chars = web_note.map_or(0, |n| n.chars().count());
    let mut msgs = vec![Msg {
        role: "system".into(),
        content: system,
    }];
    msgs.extend(trim_history(
        history,
        HISTORY_CHARS.saturating_sub(text.chars().count() + web_chars),
    ));
    msgs.push(Msg {
        role: "user".into(),
        content: text.to_string(),
    });
    msgs
}

/// Arabic letters in the message (Arabic digits alone don't count).
pub fn is_arabic(text: &str) -> bool {
    text.chars()
        .any(|c| ('\u{0600}'..='\u{06FF}').contains(&c) && !('\u{0660}'..='\u{0669}').contains(&c))
}

/// Keep the conversation small enough for the model's memory: the newest turns, up to this many characters.
pub const HISTORY_CHARS: usize = 24_000;

/// LIB-U1: the library an answer read: the library, how it was picked ("chosen" / "auto"), "everything" asked,
/// books read and books with nothing.
type LibUsed = (crate::library_desk::Library, &'static str, bool, u32, u32);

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
    /// Web search: settings, the web, names to keep private.
    pub web: WebDesk,
    /// The model's plan behind the card on screen (Ali's message, plan): reused when he answers it.
    pending: Mutex<Option<(String, Plan)>>,
    /// The last turn used the web: a short follow-up ("and tomorrow?") is planned by the model too.
    last_web: AtomicBool,
    /// Ali pressed "Search again now" (R6): the next search skips the saved copies.
    refresh_next: AtomicBool,
    /// Ali's depth for the next question (R2); None = Auto.
    depth_next: Mutex<Option<research::Depth>>,
    /// R-U3: "Answer with the big brain instead" fixes this model for the next question only.
    model_next: Mutex<Option<String>>,
    /// Ali tapped a money button ("Change" / a choice) for the next question.
    money_fix: Mutex<Option<MoneyFix>>,
    /// Settings → Dates: calendar, Ali's "Egypt announced" fixes, the Hijri line (on this laptop).
    pub dates: crate::date_turn::DateStore,
    /// Ali's skills (K-U1–U5); None in tests that don't use them.
    pub skills: Option<crate::skills_store::SkillStore>,
    /// The tools the AI can call (maths, remember, recall).
    pub tools: crate::tool_box::ToolBox,
    /// C-U2: the code box's question waiting for Ali's tap (id, where the answer goes).
    code_ask: Mutex<Option<(u64, std::sync::mpsc::Sender<bool>)>>,
    code_ask_n: std::sync::atomic::AtomicU64,
    /// K-U5 / SK-U2: the skills the model read this answer (more than one may be used), whose files
    /// run_code may copy into the box (after Ali allows it).
    turn_skills: Mutex<Vec<String>>,
    /// SK-U3 "Not this skill": skills left out of the next question only (then of this answer).
    skip_next: Mutex<Vec<String>>,
    turn_skip: Mutex<Vec<String>>,
    /// A-U1: "What happened" (None in tests that don't use it).
    pub activity: Option<crate::activity_store::ActivityStore>,
    /// DS2c: Ali's choice for this chat (Change, or his answer when two fitted): None = the app picks,
    /// Some(None) = no assistant, Some(Some(id)) = that one.
    asst_choice: Mutex<Option<Option<String>>>,
    /// The assistants already counted for this chat ("Used in N chats" counts a chat once).
    asst_counted: Mutex<Vec<String>>,
    /// DOC-U5: the chips sent with the message being answered (saved with its turn).
    turn_files: Mutex<Vec<crate::attach::AttachView>>,
    /// TR-U2: the recordings of the message being answered, written out (their text goes to the model as a note
    /// and is saved with the turn).
    turn_heard: Mutex<Vec<crate::transcriber_desk::Heard>>,
    /// DS2c: the "which assistant?" question waiting for Ali's tap.
    choice_ask: Mutex<Option<(u64, std::sync::mpsc::Sender<Option<String>>)>>,
    /// L (L-U1–U5): Ali's corrections, given to the AI when they fit (None in tests that don't use them).
    pub corrections: Option<crate::corrections_store::CorrectionStore>,
    /// LIB (LIB-U1–U12): Ali's libraries (None in tests that don't use them).
    pub library: Option<std::sync::Arc<crate::library_desk::LibraryDesk>>,
    /// LIB-U1: Ali's 📚 pick for this chat (None = the AI picks the library that fits).
    lib_choice: Mutex<Option<String>>,
    /// Lesson 69: the meaning model for the library search during this answer (set when it fits in memory).
    lib_meaning: Mutex<Option<std::sync::Arc<crate::library_meaning::Embed>>>,
}

/// One event changes the turn being saved, the same way the screen's `apply` does.
pub fn record(t: &mut SavedTurn, e: &ChatEvent) {
    match e {
        ChatEvent::Plan {
            job, model, why, ..
        } => {
            t.job = job.clone();
            t.model = model.clone();
            t.why = why.clone();
        }
        ChatEvent::Loading { model } => t.model = model.clone(),
        ChatEvent::Route { model, load_ms, step: 1, .. } => {
            t.think = Some(crate::chats::SavedThink { model: model.clone(), load_ms: *load_ms, text: String::new() })
        }
        ChatEvent::Route {
            model,
            load_ms,
            other,
            ..
        } => {
            t.model = model.clone();
            t.load_ms = *load_ms;
            t.other = other.clone();
        }
        ChatEvent::Work { text, all } => {
            let w = t.think.get_or_insert_with(Default::default);
            if *all { w.text = text.clone() } else { w.text.push_str(text) }
        }
        ChatEvent::Writer { state } => t.writer = state.clone(),
        ChatEvent::Token { text } => t.answer.push_str(text),
        ChatEvent::Thinking { text } => t.thinking.push_str(text),
        ChatEvent::Ask { code, detail } => t.ask = Some((code.clone(), detail.clone())),
        ChatEvent::Searching { query, depth, .. } => {
            let w = t.web.get_or_insert_with(Default::default);
            w.query = query.clone();
            w.depth = depth.clone();
        }
        ChatEvent::Sources { at, sources, .. } => {
            let w = t.web.get_or_insert_with(Default::default);
            w.at = at.clone();
            w.sources = sources.clone();
        }
        ChatEvent::WebFailed { code } => {
            t.web.get_or_insert_with(Default::default).failed = Some(code.clone())
        }
        ChatEvent::WebAsk { .. } => {}
        ChatEvent::Understood { text, route, .. } if route != "local" => {
            t.web.get_or_insert_with(Default::default).understood = text.clone()
        }
        ChatEvent::Understood { .. } => {}
        ChatEvent::WebStep { step, detail } => t
            .web
            .get_or_insert_with(Default::default)
            .steps
            .push((step.clone(), detail.clone())),
        ChatEvent::Checked {
            numbers,
            cites,
            copies,
        } => {
            let w = t.web.get_or_insert_with(Default::default);
            w.checked = numbers.clone();
            w.cites = cites.clone();
            w.copies = copies.clone();
        }
        ChatEvent::WebSaved {
            from_saved,
            fetched,
            oldest,
            stale,
        } => {
            t.web.get_or_insert_with(Default::default).saved = Some(SavedFrom {
                from_saved: *from_saved,
                fetched: *fetched,
                oldest: *oldest,
                stale: *stale,
            })
        }
        ChatEvent::Done {
            model,
            finish,
            first_ms,
            total_ms,
            load_ms,
        } => {
            t.model = model.clone();
            t.finish = finish.clone();
            t.first_ms = *first_ms;
            t.total_ms = *total_ms;
            t.load_ms = *load_ms;
        }
        ChatEvent::Money { card } => t.money = Some((**card).clone()),
        ChatEvent::MoneyAsk { ask } => t.money_ask = Some(ask.clone()),
        ChatEvent::Date { card } => t.date = Some((**card).clone()),
        ChatEvent::Skill { step, name, detail } => t.skills.push(crate::chats::SkillStep {
            step: step.clone(),
            name: name.clone(),
            detail: detail.clone(),
        }),
        ChatEvent::SkillMade { name, description, text } => t.skill_made = Some((name.clone(), description.clone(), text.clone())),
        ChatEvent::Tool { phase, note } if phase == "done" => t.tools.push(note.clone()),
        ChatEvent::Using { chip } => t.using = Some(chip.clone()),
        ChatEvent::Tool { .. } | ChatEvent::Checking {} | ChatEvent::CodeAsk { .. } | ChatEvent::AssistantAsk { .. } | ChatEvent::LooksAsk { .. } => {}
        ChatEvent::Replace { text } => t.answer = text.clone(),
        ChatEvent::ToolCheck { check } => {
            t.tool_check = Some(check.clone())
        }
        ChatEvent::Library { using } => t.library = Some(using.clone()),
        ChatEvent::Citations { citations } => t.citations = Some(citations.clone()),
        ChatEvent::Corrections { used, fixed } => {
            t.corrections = used.clone();
            t.corrections_fixed = *fixed;
        }
        ChatEvent::Error { .. } => {}
        ChatEvent::Heard { heard } => t.heard.push(heard.clone()),
        ChatEvent::Hearing { .. } | ChatEvent::HearLater { .. } => {}
    }
}

/// The newest messages that fit in `limit` characters (whole messages only, oldest dropped first).
pub fn trim_history(h: &[Msg], limit: usize) -> Vec<Msg> {
    let mut out = Vec::new();
    let mut used = 0;
    for m in h.iter().rev() {
        let n = m.content.chars().count();
        if used + n > limit && !out.is_empty() {
            break;
        }
        used += n;
        out.push(m.clone());
    }
    out.reverse();
    out
}

/// One question to the engine on `port` with these exact messages: the answer's text (tool-call text removed), or
/// Err "stopped" (cancelled), "empty", "engine_…". Nothing leaves this computer (127.0.0.1).
pub fn ask_port(port: u16, model: &str, msgs: &[Msg], max_tokens: u32, cancel: &AtomicBool) -> Result<String, String> {
    let a = stream::chat(port, model, msgs, Some(max_tokens), cancel, &mut |_| {}).map_err(|e| format!("engine_{e:?}"))?;
    if a.finish == "stopped_by_you" || cancel.load(Ordering::SeqCst) { return Err("stopped".into()); }
    let t = superapp_engine::agent::text_calls(&a.text).0;
    if t.trim().is_empty() { Err("empty".into()) } else { Ok(t.trim().to_string()) }
}

impl ChatDesk {
    pub fn with_store(store: ChatStore) -> Self {
        Self {
            store: Some(store),
            ..Default::default()
        }
    }

    /// The saved chats, newest first (or only those matching `query`).
    pub fn list(&self, query: &str) -> Vec<ChatRow> {
        match &self.store {
            Some(s) if query.trim().is_empty() => s.list(),
            Some(s) => s.search(query),
            None => vec![],
        }
    }

    /// Open a saved chat: its turns come back on screen and in the model's memory.
    pub fn open(&self, id: &str) -> Result<SavedChat, StoreError> {
        if self.busy.load(Ordering::SeqCst) {
            return Err(StoreError::Busy);
        }
        let chat = self.store.as_ref().ok_or(StoreError::NotFound)?.load(id)?;
        let mut h = self.history.lock().unwrap();
        h.clear();
        for t in &chat.turns {
            h.push(Msg {
                role: "user".into(),
                content: t.user.clone(),
            });
            h.push(Msg {
                role: "assistant".into(),
                content: t.answer.clone(),
            });
        }
        drop(h);
        // a reopened chat knows only its own files again
        if let Some(o) = &self.tools.own { o.reset(chat.turns.iter().flat_map(|t| t.files.clone()).collect()); }
        *self.current.lock().unwrap() = Some(chat.clone());
        *self.asst_choice.lock().unwrap() = None;
        *self.lib_choice.lock().unwrap() = None;
        *self.asst_counted.lock().unwrap() = chat.turns.iter().filter_map(|t| t.using.as_ref().map(|u| u.id.clone())).collect();
        Ok(chat)
    }

    /// Move a saved chat to the trash folder (the screen asks Ali first). If it is open, start a new one.
    pub fn trash(&self, id: &str) -> Result<(), StoreError> {
        self.store.as_ref().ok_or(StoreError::NotFound)?.trash(id)?;
        if self.current_id().as_deref() == Some(id) {
            self.clear();
        }
        Ok(())
    }

    /// "Search again now" (R6): the next web search skips the saved copies and saves fresh ones.
    pub fn search_again(&self) {
        self.refresh_next.store(true, Ordering::SeqCst);
    }

    /// R-U3: the model for the next question only (Ali's "Answer with the big brain instead").
    pub fn set_model_once(&self, m: Option<String>) {
        *self.model_next.lock().unwrap() = m;
    }

    /// Ali's tap on the depth row (R2) for the next question; None = Auto (the model picks).
    pub fn set_depth(&self, d: Option<research::Depth>) {
        *self.depth_next.lock().unwrap() = d;
    }

    /// Ali's money button (U2 "Change", U5 choices) for the next question.
    pub fn set_money_fix(&self, f: Option<MoneyFix>) {
        *self.money_fix.lock().unwrap() = f;
    }

    /// The money step (U1–U6): Ali's question already read and checked by code. Asks with buttons, or
    /// fetches the rate from the web (direct → opposite → via USD) and lets code do the maths.
    fn money_turn(
        &self,
        desk: &ModelsDesk,
        text: &str,
        reading: Reading,
        t0: std::time::Instant,
        emit: &mut dyn FnMut(ChatEvent),
    ) {
        let arabic = is_arabic(text);
        let (from, to, amount, amount_text, read, by, others) = match reading {
            Reading::Ask(a) => {
                emit(ChatEvent::Plan {
                    job: "Tool".into(),
                    sure: false,
                    model: "money".into(),
                    why: "money_ask".into(),
                    unload: vec![],
                });
                let line = money_turn::ask_line(&a, arabic);
                emit(ChatEvent::MoneyAsk { ask: a });
                emit(ChatEvent::Token { text: line.clone() });
                self.last_web.store(true, Ordering::SeqCst);
                return self.finish_tool(desk, text, line, "money", "money_ask", t0, emit);
            }
            Reading::Sure {
                amount,
                amount_text,
                from,
                to,
                read,
                by,
                others,
            } => (from, to, amount, amount_text, read, by, others),
        };
        emit(ChatEvent::Plan {
            job: "Tool".into(),
            sure: true,
            model: "money".into(),
            why: format!("money_{by}"),
            unload: vec![],
        });
        emit(ChatEvent::WebStep {
            step: "known".into(),
            detail: "open.er-api.com".into(),
        });
        let now_unix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let refresh = self.refresh_next.swap(false, Ordering::SeqCst);
        let sess =
            self.web.cache.as_deref().map(|c| {
                superapp_engine::webcache::Session::new(c, &*self.web.web, now_unix, refresh)
            });
        let webref: &dyn superapp_engine::freesearch::Web = match &sess {
            Some(s) => s,
            None => &*self.web.web,
        };
        let got = money_turn::fetch(webref, &from, &to);
        let used = sess.as_ref().map(|s| s.used()).unwrap_or_default();
        let made = got.as_ref().and_then(|(rates, route, updated)| {
            money_turn::card(&amount, &amount_text, &from, &to, rates, route, updated).ok()
        });
        self.last_web.store(true, Ordering::SeqCst);
        let Some(mut card) = made else {
            desk.log("money_failed", "open.er-api.com", format!("{from}->{to}"));
            emit(ChatEvent::WebFailed {
                code: "offline".into(),
            });
            let line = money_turn::cant_line(&from, &to, arabic);
            emit(ChatEvent::Token { text: line.clone() });
            return self.finish_tool(desk, text, line, "money", "money_none", t0, emit);
        };
        card.old = used.stale;
        // ✓✓ (a second site): only when the internet answered now (a saved copy can't be checked against today's pages)
        if !used.stale {
            if let Some(one) = superapp_tools::money::plain_number(&card.rate.replace(',', "")) {
                emit(ChatEvent::WebStep {
                    step: "search".into(),
                    detail: format!("1 {from} to {to}"),
                });
                card.second = money_turn::second_site(webref, &from, &to, &one);
            }
            // U1 bank line: an Egyptian bank's buy/sell, only when one side is EGP (checked by code)
            let foreign = if to == "EGP" && from != "EGP" { Some(from.as_str()) } else if from == "EGP" && to != "EGP" { Some(to.as_str()) } else { None };
            if let Some(foreign) = foreign {
                // 1 FOREIGN = mid EGP, from the rate the card used
                let mid = superapp_tools::money::plain_number(&card.rate.replace(',', ""))
                    .map(|r| if to == "EGP" { r } else { r.inv() });
                if let Some(mid) = mid {
                    emit(ChatEvent::WebStep {
                        step: "search".into(),
                        detail: format!("{foreign} EGP bank buy sell rate"),
                    });
                    if let Some((site, buy, sell)) = money_turn::find_bank(webref, foreign, &mid) {
                        card.bank = money_turn::bank_line(&amount, &from, &to, &site, &buy, &sell);
                    }
                }
            }
        }
        card.read = read;
        card.by = by.into();
        card.others = others;
        desk.log(
            "money",
            "open.er-api.com",
            format!(
                "{from}->{to} route:{} second:{} bank:{} old:{} by:{by}",
                card.route,
                card.second.as_deref().unwrap_or("-"),
                card.bank.as_ref().map_or("-", |b| b.site.as_str()),
                card.old
            ),
        );
        let line = money_turn::answer(&card, arabic);
        emit(ChatEvent::Money {
            card: Box::new(card),
        });
        emit(ChatEvent::Token { text: line.clone() });
        self.finish_tool(desk, text, line, "money", "money", t0, emit)
    }

    /// L: Ali's corrections (on this laptop, in the backups).
    pub fn with_corrections(mut self, c: crate::corrections_store::CorrectionStore) -> Self {
        self.corrections = Some(c);
        self
    }

    /// A-U1: write what the AI's tools did into "What happened".
    pub fn with_activity(mut self, a: crate::activity_store::ActivityStore) -> Self {
        self.activity = Some(a);
        self
    }

    pub fn with_tools(mut self, tools: crate::tool_box::ToolBox) -> Self {
        self.tools = tools;
        self
    }

    /// 4 (with tools, like Claude): the model answers and may call tools; the app runs them and gives
    /// the results back, up to `agent::MAX_ROUNDS`. Then code checks every number of the answer against
    /// the tools' results and Ali's words; a number it can't find goes back to the model once, which
    /// corrects it (shown as "✎") or says it is right. With no tools, a plain answer as before.
    #[allow(clippy::too_many_arguments)]
    pub fn answer_with_tools(
        &self,
        send: &mut superapp_engine::agent::SendFn,
        model: &str,
        msgs: &[Msg],
        text: &str,
        max_tokens: Option<u32>,
        cancel: &AtomicBool,
        emit: &mut dyn FnMut(ChatEvent),
    ) -> Result<stream::Answer, ChatError> {
        use crate::tool_box::{self, ToolCheck};
        use superapp_engine::agent::{self, Step};
        let mut specs = self.tools.specs();
        // SK-U2 (like Claude): the switched-on skills, minus "Not this skill", by name + description only;
        // the model opens one with read_skill when it fits (more than one may be used)
        let skip = self.turn_skip.lock().unwrap().clone();
        for n in &skip { emit(ChatEvent::Skill { step: "skipped".into(), name: n.clone(), detail: String::new() }); }
        let skill_menu: Vec<(String, String)> = self.skills.as_ref().map(|s| s.enabled()).unwrap_or_default().into_iter()
            .filter(|r| !skip.contains(&r.name)).map(|r| (r.name, r.description)).collect();
        let skill_names: Vec<String> = skill_menu.iter().map(|m| m.0.clone()).collect();
        if !skill_names.is_empty() { specs.push(superapp_engine::skills::read_skill_spec(&skill_names)); }
        let skills_note = superapp_engine::skills::available_note(&skill_menu);
        let skill_ev: std::cell::RefCell<Vec<ChatEvent>> = Default::default();
        // LIB-U1: the library tool, when Ali has a library with books (only his 📚 pick when he made one)
        let lib_pick = self.library_choice();
        let lib_views: Vec<crate::library_desk::LibView> = self.library.as_ref().map(|d| d.views()).unwrap_or_default().into_iter()
            .filter(|l| l.books > 0 && lib_pick.as_ref().is_none_or(|p| &l.id == p)).collect();
        if !lib_views.is_empty() { specs.push(crate::library_desk::spec(&lib_views)); }
        let mut values: Vec<serde_json::Value> = msgs.iter().map(|m| agent::msg(&m.role, &m.content)).collect();
        if specs.is_empty() {
            return send(agent::request_body(model, &values, &[], max_tokens), &mut |p| match p {
                Piece::Text(t) => emit(ChatEvent::Token { text: t.clone() }),
                Piece::Thinking(t) => emit(ChatEvent::Thinking { text: t.clone() }),
                _ => {}
            });
        }
        if let Some(sys) = values.first_mut().filter(|v| v["role"] == "system") {
            let files = self.tools.own.as_ref().map(|o| o.note()).unwrap_or_default();
            let lib_note = match (&lib_pick, lib_views.first()) {
                (Some(_), Some(l)) => format!("\n\nAli chose his library \"{}\" for this chat: use library_search for anything these books may answer, and cite every fact.", l.name),
                _ => String::new(),
            };
            let skills_note = if skills_note.is_empty() { String::new() } else { format!("\n\n{skills_note}") };
            sys["content"] = format!("{}\n\n{}{}{lib_note}{skills_note}", sys["content"].as_str().unwrap_or(""), tool_box::TOOLS_NOTE, if files.is_empty() { String::new() } else { format!("\n\n{files}") }).into();
        }
        let now = now_ms();
        let last_note: std::cell::RefCell<Option<tool_box::ToolNote>> = Default::default();
        let code_failed = std::cell::RefCell::new(0usize); // C-U4: failed runs this answer
        let file_failed = std::cell::RefCell::new(0usize); // F-U2: tries with failed formulas this answer
        // LIB-U1: the library this answer reads (first one used), how it was picked, and "everything" counts
        let lib_used: std::cell::RefCell<Option<LibUsed>> = Default::default();
        let emit_cell = std::cell::RefCell::new(&mut *emit);
        // text written after a tool ran is held until code has checked its numbers
        let called = std::cell::Cell::new(false);
        let held = std::cell::RefCell::new(String::new());
        let end = agent::run(
            send,
            model,
            values.clone(),
            &specs,
            max_tokens,
            &mut |c| {
                let mut n = None;
                let o = match (&self.tools.code, c.name.as_str()) {
                    (Some(ct), "run_code") => {
                        let ali: Vec<&str> = msgs.iter().filter(|m| m.role == "user").map(|m| m.content.as_str()).chain(Some(text)).collect();
                        let mut ask = |q: crate::code_tool::CodeAsk| self.wait_code_answer(q, cancel, &mut |e| (emit_cell.borrow_mut())(e));
                        let skill_file = |rel: &str| self.turn_skill_file(rel);
                        ct.run(c, &ali, &skill_file, &mut code_failed.borrow_mut(), &mut ask, &mut n)
                    }
                    _ if c.name == "make_file" && self.tools.files.is_some() => {
                        let mut ask = |q: crate::code_tool::CodeAsk| self.wait_code_answer(q, cancel, &mut |e| (emit_cell.borrow_mut())(e));
                        let mut choose = |q: crate::file_tool::LooksAsk| self.wait_choice(|id| ChatEvent::LooksAsk { ask: crate::file_tool::LooksAsk { id, ..q } }, cancel, &mut |e| (emit_cell.borrow_mut())(e));
                        self.tools.files.as_ref().unwrap().run(c, &mut file_failed.borrow_mut(), &mut ask, &mut choose, &mut n)
                    }
                    _ if c.name == "own_file" && self.tools.own.is_some() => {
                        // DOC-U5: a file Ali didn't give is used only after his "Use these" (U5)
                        let mut ask = |q: crate::code_tool::CodeAsk| self.wait_code_answer(q, cancel, &mut |e| (emit_cell.borrow_mut())(e));
                        let args: serde_json::Value = serde_json::from_str(&c.arguments).unwrap_or_default();
                        let mut detail = None;
                        let o = self.tools.own.as_ref().unwrap().run(&args, &mut ask, &mut detail);
                        n = Some(tool_box::ToolNote { tool: "own_file".into(), ok: o.ok, input: tool_box::call_input(c), output: if o.ok { args["op"].as_str().unwrap_or("").into() } else { crate::own_tool::refused_code(&o) }, own: detail.map(Box::new), ..Default::default() });
                        o
                    }
                    _ if c.name == "library_search" && self.library.is_some() => {
                        let args: serde_json::Value = serde_json::from_str(&c.arguments).unwrap_or_default();
                        let before = lib_used.borrow().is_some();
                        let o = self.run_library(&args, &mut lib_used.borrow_mut());
                        if !before {
                            if let Some((l, how, ..)) = lib_used.borrow().as_ref() {
                                (emit_cell.borrow_mut())(ChatEvent::Library { using: crate::library_desk::LibUse { id: l.id.clone(), name: l.name.clone(), how: (*how).into() } });
                            }
                        }
                        n = Some(tool_box::ToolNote { tool: "library_search".into(), ok: o.ok, input: tool_box::call_input(c), output: if o.ok { lib_used.borrow().as_ref().map(|u| u.0.name.clone()).unwrap_or_default() } else { "refused".into() }, ..Default::default() });
                        o
                    }
                    _ if matches!(c.name.as_str(), "remember" | "forget" | "save_assistant") => {
                        // M-U2 / M-U4: a price or a forget waits for Ali's tap, through the same ask channel
                        let mut ask = |q: crate::code_tool::CodeAsk| self.wait_code_answer(q, cancel, &mut |e| (emit_cell.borrow_mut())(e));
                        self.tools.exec_asking(c, now, &mut ask, &mut n)
                    }
                    _ if c.name == superapp_engine::skills::READ_SKILL && !skill_names.is_empty() => {
                        let (o, ev) = self.read_skill(c, &skill_names);
                        *skill_ev.borrow_mut() = ev;
                        o
                    }
                    _ => self.tools.exec(c, now, &mut n),
                };
                *last_note.borrow_mut() = n;
                o
            },
            &mut |st| {
                let mut e = emit_cell.borrow_mut();
                match st {
                    Step::Text(t) if called.get() => held.borrow_mut().push_str(&t),
                    Step::Text(t) => e(ChatEvent::Token { text: t }),
                    Step::Thinking(t) => e(ChatEvent::Thinking { text: t }),
                    // SK-U3: reading a skill shows as a skill step ("Read skill …"), not as a tool line
                    Step::Call(c) if c.name == superapp_engine::skills::READ_SKILL => { if !called.replace(true) { e(ChatEvent::Checking {}) } }
                    Step::Result(c, _) if c.name == superapp_engine::skills::READ_SKILL => { last_note.borrow_mut().take(); for ev in skill_ev.borrow_mut().drain(..) { e(ev) } }
                    Step::Call(c) => { if !called.replace(true) { e(ChatEvent::Checking {}) } e(ChatEvent::Tool { phase: "call".into(), note: tool_box::ToolNote { tool: c.name.clone(), input: tool_box::call_input(&c), ..Default::default() } }) }
                    Step::Result(c, o) => {
                        let note = last_note.borrow_mut().take().unwrap_or(tool_box::ToolNote { tool: c.name.clone(), ok: o.ok, input: tool_box::call_input(&c), output: if o.ok { "ok".into() } else { "refused".into() }, ..Default::default() });
                        if let (Some(a), Some(ev)) = (&self.activity, crate::activity_store::from_note(&note, now)) { a.record(ev); }
                        e(ChatEvent::Tool { phase: "done".into(), note })
                    }
                }
            },
        )?;
        let emit = emit_cell.into_inner();
        let held = held.into_inner();
        let mut answer = stream::Answer { text: end.text.clone(), thinking: String::new(), finish: end.finish.clone(), first_ms: end.first_ms, total_ms: end.total_ms, pieces: 0, tool_calls: vec![] };
        let show_held = |emit: &mut dyn FnMut(ChatEvent)| if !held.is_empty() { emit(ChatEvent::Token { text: held.clone() }) };
        if end.calls.is_empty() || end.finish == "stopped_by_you" || cancel.load(Ordering::SeqCst) {
            show_held(emit);
            return Ok(answer);
        }
        // AI1: code checks the numbers; a mismatch goes back to the model once
        let results: Vec<String> = end.calls.iter().filter(|(_, o)| o.ok).map(|(c, o)| format!("{} {}", c.arguments, o.content)).collect();
        let today = self.today.lock().unwrap().clone().unwrap_or_default();
        let (numbers, unknown) = tool_box::unknown_numbers(&end.text, &results, &[text, &today]);
        let mut check = ToolCheck { numbers, unknown: unknown.clone(), verdict: "ok".into(), fix: String::new() };
        if !unknown.is_empty() {
            let mut v = values.clone();
            v.push(agent::msg("assistant", &end.text));
            v.push(agent::msg("user", &tool_box::check_message(&unknown)));
            check.verdict = match send(agent::request_body(model, &v, &[], max_tokens), &mut |_| {}) {
                Ok(r) => match tool_box::fix_of(&superapp_engine::agent::text_calls(&r.text).0) {
                    Some(f) => {
                        // the rewrite is checked too; a number still not found is shown as ⚠
                        let (_, still) = tool_box::unknown_numbers(&f, &results, &[text, &today]);
                        check.fix = f.clone();
                        answer.text = f.clone();
                        emit(ChatEvent::Replace { text: f });
                        if still.is_empty() { "fixed".into() } else { check.unknown = still; "still_unknown".into() }
                    }
                    None => "model_says_ok".into(),
                },
                Err(_) => "unchecked".into(),
            };
        }
        let mut shown = check.verdict == "fixed" || check.verdict == "still_unknown";
        // LIB-U4/U5: every 📖 is checked against the library's pages before Ali sees the answer; a wrong one goes
        // back to the AI (with the passages it had) up to 3 times; what is still wrong is shown in coral, never hidden
        if let (Some(desk), Some((lib, _, every, books, nothing))) = (&self.library, lib_used.into_inner()) {
            let passages: Vec<String> = end.calls.iter().filter(|(c, o)| o.ok && c.name == "library_search").map(|(_, o)| o.content.clone()).collect();
            let mut text = answer.text.clone();
            let mut error = String::new();
            let check = |t: &str, error: &mut String| match desk.check(&lib.id, t) { Ok(c) => { error.clear(); c } Err(e) => { *error = e; vec![] } };
            let mut cites = check(&text, &mut error);
            let mut tries = 0u32;
            while error.is_empty() && cites.iter().any(|c| !c.ok) && (tries as usize) < crate::library_desk::CITE_TRIES && !cancel.load(Ordering::SeqCst) {
                let bad: Vec<_> = cites.iter().filter(|c| !c.ok).cloned().collect();
                let mut v = values.clone();
                v.push(agent::msg("user", &format!("The passages the library gave:\n{}", passages.join("\n").chars().take(60_000).collect::<String>())));
                v.push(agent::msg("assistant", &text));
                v.push(agent::msg("user", &crate::library_desk::check_message(&bad)));
                tries += 1;
                let Ok(r) = send(agent::request_body(model, &v, &[], max_tokens), &mut |_| {}) else { break };
                let f = superapp_engine::agent::text_calls(&r.text).0.trim().to_string();
                if f.is_empty() { break; }
                text = f;
                emit(ChatEvent::Replace { text: text.clone() });
                shown = true;
                cites = check(&text, &mut error);
            }
            answer.text = text;
            if !shown { show_held(emit); shown = true; }
            // OCR-U2: scanned pages that weren't searched are said, never left silent
            let unread = desk.books(&lib.id).map(|l| crate::library_desk::unread_of(&l)).unwrap_or_default();
            emit(ChatEvent::Citations { citations: crate::library_desk::Citations { library: lib.id.clone(), name: lib.name.clone(), cites, tries, books: if every { books } else { 0 }, nothing: if every { nothing } else { 0 }, error, unread } });
        }
        if !shown {
            show_held(emit);
        }
        if check.numbers > 0 || !check.unknown.is_empty() {
            emit(ChatEvent::ToolCheck { check });
        }
        Ok(answer)
    }

    /// C-U2: show Ali the code box's question and wait for his tap (Stop counts as No).
    fn wait_code_answer(&self, mut q: crate::code_tool::CodeAsk, cancel: &AtomicBool, emit: &mut dyn FnMut(ChatEvent)) -> bool {
        // PA3: a phone message can't wait for a tap: anything else that asks counts as No (outside steps and prices
        // were already put on the waiting list by the tool box)
        if self.tools.defer.load(Ordering::SeqCst) { return false; }
        let (tx, rx) = std::sync::mpsc::channel();
        q.id = self.code_ask_n.fetch_add(1, Ordering::SeqCst) + 1;
        *self.code_ask.lock().unwrap() = Some((q.id, tx));
        emit(ChatEvent::CodeAsk { ask: q });
        let answer = loop {
            match rx.recv_timeout(std::time::Duration::from_millis(100)) {
                Ok(a) => break a,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) if !cancel.load(Ordering::SeqCst) => continue,
                Err(_) => break false,
            }
        };
        *self.code_ask.lock().unwrap() = None;
        answer
    }

    /// DS2c / DS3: show Ali a question with choices and wait for his tap (Stop counts as none).
    fn wait_choice(&self, event: impl FnOnce(u64) -> ChatEvent, cancel: &AtomicBool, emit: &mut dyn FnMut(ChatEvent)) -> Option<String> {
        let (tx, rx) = std::sync::mpsc::channel();
        let qid = self.code_ask_n.fetch_add(1, Ordering::SeqCst) + 1;
        *self.choice_ask.lock().unwrap() = Some((qid, tx));
        emit(event(qid));
        let picked = loop {
            match rx.recv_timeout(std::time::Duration::from_millis(100)) {
                Ok(p) => break p,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) if !cancel.load(Ordering::SeqCst) => continue,
                Err(_) => break None,
            }
        };
        *self.choice_ask.lock().unwrap() = None;
        if cancel.load(Ordering::SeqCst) { None } else { picked }
    }

    /// DS3: Ali's tap on the looks question `id` ("use:…", "mix:…+…", "more"; None = stop).
    pub fn looks_answer(&self, id: u64, answer: Option<String>) -> bool { self.assistant_answer(id, answer) }

    /// K-U5: the skill whose files run_code may use this answer (set when the model reads a skill; tests set it directly).
    pub fn set_turn_skill(&self, name: Option<String>) { *self.turn_skills.lock().unwrap() = name.into_iter().collect(); }

    /// The start of a question: a fresh list of skills read; "Not this skill" applies to this question only (SK-U2/U3).
    pub fn start_turn(&self) {
        self.turn_skills.lock().unwrap().clear();
        *self.turn_skip.lock().unwrap() = std::mem::take(&mut *self.skip_next.lock().unwrap());
    }

    /// SK-U3 "Not this skill": answer the next question without these skills (that question only).
    pub fn skip_skills_once(&self, names: Vec<String>) { *self.skip_next.lock().unwrap() = names; }

    /// A file of a skill read this answer, for run_code: "name/rel" or just "rel" (the first skill read that holds it).
    pub fn turn_skill_file(&self, rel: &str) -> Option<std::path::PathBuf> {
        let store = self.skills.as_ref()?;
        let used = self.turn_skills.lock().unwrap().clone();
        let rel = rel.trim().replace('\\', "/");
        if let Some((n, r)) = rel.split_once('/') {
            if used.iter().any(|u| u == n) { if let Some(p) = store.script_path(n, r) { return Some(p); } }
        }
        used.iter().find_map(|n| store.script_path(n, &rel))
    }

    /// SK-U2: one `read_skill` call, checked by code. Returns what the model reads and the steps to show.
    fn read_skill(&self, c: &superapp_engine::stream::ToolCall, on: &[String]) -> (superapp_engine::agent::ToolOut, Vec<ChatEvent>) {
        use superapp_engine::{agent::ToolOut, skills};
        let Some(store) = self.skills.as_ref() else { return (ToolOut::err("skills aren't available"), vec![]) };
        let args: serde_json::Value = serde_json::from_str(&c.arguments).unwrap_or_default();
        let (name, file) = match skills::read_args(&args, on) { Ok(x) => x, Err(e) => return (ToolOut::err(&e), vec![]) };
        let Some(row) = store.row(&name) else { return (ToolOut::err("that skill can't be read now"), vec![]) };
        let first = !self.turn_skills.lock().unwrap().contains(&name);
        let mut ev = vec![];
        if first {
            self.turn_skills.lock().unwrap().push(name.clone());
            ev.push(ChatEvent::Skill { step: "read".into(), name: name.clone(), detail: String::new() });
        }
        if let Some(f) = file {
            if !row.files.contains(&f) {
                return (ToolOut::err(&format!("\"{f}\" is not a file of {name}; its files: {}", row.files.join(", "))), ev);
            }
            return match store.read_file(&name, &f) {
                Ok(text) => {
                    ev.push(ChatEvent::Skill { step: "file".into(), name: name.clone(), detail: f.clone() });
                    (ToolOut::ok(serde_json::json!({ "skill": name, "file": f, "text": text })), ev)
                }
                Err(crate::skills_store::StoreError::TooBig) => (ToolOut::err(&format!("{f} is too big to read here (over 64 KB); open it with run_code and skill_files [\"{name}/{f}\"]")), ev),
                Err(_) => (ToolOut::err(&format!("{f} isn't a text file; open it with run_code and skill_files [\"{name}/{f}\"]")), ev),
            };
        }
        let Ok(skill) = store.read(&name) else { return (ToolOut::err("that skill can't be read now"), ev) };
        let can_run = self.tools.code.is_some();
        if row.has_scripts && first {
            let py = row.files.iter().any(|f| f.to_ascii_lowercase().ends_with(".py"));
            ev.push(ChatEvent::Skill { step: if can_run && py { "scripts_ready".into() } else { "scripts_wait".into() }, name: name.clone(), detail: String::new() });
        }
        (ToolOut::ok(skills::read_result(&name, &skill.body, &row.files, can_run)), ev)
    }

    /// DS2c "Change": Ali's assistant for this chat from the next message (None = no assistant, the brief).
    pub fn choose_assistant(&self, id: Option<String>) { *self.asst_choice.lock().unwrap() = Some(id); }

    /// DS2c "Let the app pick" again.
    pub fn auto_assistant(&self) { *self.asst_choice.lock().unwrap() = None; }

    /// LIB-U1: Ali's 📚 button or "Change": this library for this chat (None = the AI picks again).
    pub fn choose_library(&self, id: Option<String>) { *self.lib_choice.lock().unwrap() = id; }
    pub fn library_choice(&self) -> Option<String> { self.lib_choice.lock().unwrap().clone() }
    /// Lesson 69: the meaning model the library search may use (None = words only).
    pub fn set_library_meaning(&self, e: Option<std::sync::Arc<crate::library_meaning::Embed>>) { *self.lib_meaning.lock().unwrap_or_else(|e| e.into_inner()) = e; }

    pub fn with_library(mut self, d: std::sync::Arc<crate::library_desk::LibraryDesk>) -> Self {
        self.library = Some(d);
        self
    }
    pub fn with_library_opt(self, d: Option<std::sync::Arc<crate::library_desk::LibraryDesk>>) -> Self {
        match d { Some(d) => self.with_library(d), None => self }
    }

    /// LIB-U1: one `library_search` call. Ali's pick wins; else the library the AI named; else the only one.
    fn run_library(&self, args: &serde_json::Value, used: &mut Option<(crate::library_desk::Library, &'static str, bool, u32, u32)>) -> superapp_engine::agent::ToolOut {
        use crate::library_desk::{find_named, for_model};
        use superapp_engine::agent::ToolOut;
        let Some(desk) = &self.library else { return ToolOut::err("no libraries") };
        let libs = desk.list();
        let q = args["question"].as_str().unwrap_or("").trim();
        if q.is_empty() { return ToolOut::err("question"); }
        let chosen = self.library_choice().and_then(|id| libs.iter().find(|l| l.id == id).cloned());
        let (lib, how) = match (&chosen, used.as_ref()) {
            (Some(l), _) => (l.clone(), "chosen"),
            // one answer reads one library: the first one used stays (its chips are checked against it)
            (None, Some(u)) => (u.0.clone(), u.1),
            (None, None) => match args["library"].as_str().and_then(|n| find_named(n, &libs)).or(if libs.len() == 1 { libs.first() } else { None }) {
                Some(l) => (l.clone(), "auto"),
                None => return ToolOut::err(&format!("library: name one of {}", libs.iter().map(|l| format!("\"{}\"", l.name)).collect::<Vec<_>>().join(", "))),
            },
        };
        let everything = args["everything"] == true;
        let mut spec = if everything { serde_json::json!({ "op": "by_book", "question": q, "per_book": 2, "books": 12 }) } else { serde_json::json!({ "op": "search", "question": q, "limit": 8 }) };
        // Lesson 69: the passages closest in meaning, when the meaning model is ready and every passage has its
        // fingerprint (made now, a little at a time); otherwise by words, and the AI is told
        let embed = self.lib_meaning.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let how_found = match embed {
            None => "words (the meaning model is not available now)".to_string(),
            Some(e) => match desk.meaning_list(&lib, q, &*e, crate::library_meaning::SYNC_BUDGET) {
                Ok((Some(list), _)) => { spec["meaning"] = serde_json::json!(list); "words + meaning".to_string() }
                Ok((None, p)) => format!("words (meaning still being prepared: {} of {} passages)", p.done, p.total),
                Err(_) => "words (the meaning model did not answer)".to_string(),
            },
        };
        match desk.call(&lib, &spec) {
            Ok(r) => {
                let (books, nothing) = (r["books_in_library"].as_u64().unwrap_or(0) as u32, r["books_with_nothing"].as_u64().unwrap_or(0) as u32);
                let keep_every = everything || used.as_ref().is_some_and(|u| u.2);
                *used = Some((lib.clone(), how, keep_every, if everything { books } else { used.as_ref().map(|u| u.3).unwrap_or(0) }, if everything { nothing } else { used.as_ref().map(|u| u.4).unwrap_or(0) }));
                let mut out = for_model(&r, everything, &lib);
                out["found_by"] = serde_json::json!(how_found);
                ToolOut::ok(out)
            }
            Err(e) => ToolOut::err(&e),
        }
    }

    /// Ali tapped one of the assistants (or None) on the "which assistant?" question `id`.
    pub fn assistant_answer(&self, id: u64, pick: Option<String>) -> bool {
        match self.choice_ask.lock().unwrap().as_ref() {
            Some((i, tx)) if *i == id => tx.send(pick).is_ok(),
            _ => false,
        }
    }

    /// DS2a–c: which assistant this message uses (Ali's choice for this chat, else code's pick from
    /// his "used when" words; two equal → he is asked). Sets the files' theme and returns the note
    /// for the model. Stop while asking counts as no assistant.
    pub fn assistant_step(&self, text: &str, cancel: &AtomicBool, emit: &mut dyn FnMut(ChatEvent)) -> Option<String> {
        use crate::assistants_store::{self, Pick};
        let set_theme = |t: Option<String>| if let Some(f) = &self.tools.files { *f.theme.lock().unwrap_or_else(|e| e.into_inner()) = t; };
        set_theme(None);
        let store = self.tools.assistants.as_ref()?;
        let list = store.list();
        let choice = self.asst_choice.lock().unwrap().clone();
        let (a, how) = match choice {
            Some(None) => return None,
            Some(Some(id)) => (list.iter().find(|a| a.id == id && a.on).cloned(), "chosen"),
            None => match assistants_store::pick(&list, text) {
                Pick::None => return None,
                Pick::One(id) => (list.iter().find(|a| a.id == id).cloned(), "auto"),
                Pick::Ask(ids) => {
                    let options: Vec<(String, String)> = ids.iter().filter_map(|i| list.iter().find(|a| &a.id == i)).map(|a| (a.id.clone(), a.name.clone())).collect();
                    let opts = options.clone();
                    let picked = self.wait_choice(|id| ChatEvent::AssistantAsk { id, options: opts }, cancel, emit);
                    // only an assistant that was offered counts; his answer holds for this chat
                    let picked = picked.filter(|p| options.iter().any(|o| &o.0 == p));
                    if !cancel.load(Ordering::SeqCst) { *self.asst_choice.lock().unwrap() = Some(picked.clone()); }
                    (picked.and_then(|p| list.iter().find(|a| a.id == p).cloned()), "asked")
                }
            },
        };
        let a = a?;
        set_theme(Some(a.theme.clone()));
        let mut counted = self.asst_counted.lock().unwrap();
        if !counted.contains(&a.id) { counted.push(a.id.clone()); store.used(&a.id); }
        drop(counted);
        emit(ChatEvent::Using { chip: crate::chats::UsingChip { id: a.id.clone(), name: a.name.clone(), theme: a.theme.clone(), how: how.into() } });
        Some(assistants_store::note(&a))
    }

    /// Ali tapped Allow once (true) or No (false) on the code box's question `id`.
    pub fn code_answer(&self, id: u64, allow: bool) -> bool {
        match self.code_ask.lock().unwrap().as_ref() {
            Some((i, tx)) if *i == id => tx.send(allow).is_ok(),
            _ => false,
        }
    }

    pub fn with_skills(mut self, skills: crate::skills_store::SkillStore) -> Self {
        self.skills = Some(skills);
        self
    }

    pub fn with_dates(mut self, dates: crate::date_turn::DateStore) -> Self {
        self.dates = dates;
        self
    }

    /// Today from the laptop's clock, as the screen sent it.
    pub fn today_date(&self) -> Option<superapp_tools::jiff::civil::Date> {
        self.today
            .lock()
            .unwrap()
            .as_deref()
            .and_then(|t| superapp_tools::dates::parse_date(t).ok())
    }

    /// A Hijri / holiday question (H1–H4), answered by code. Today's date: internet first (U1).
    #[allow(clippy::too_many_arguments)]
    fn date_turn(
        &self,
        desk: &ModelsDesk,
        text: &str,
        r: Result<superapp_tools::hijri_quick::Question, (&'static str, String)>,
        today: superapp_tools::jiff::civil::Date,
        web: Option<&WebChoice>,
        t0: std::time::Instant,
        emit: &mut dyn FnMut(ChatEvent),
    ) {
        use superapp_tools::hijri_quick::{self as hq, Question};
        let arabic = is_arabic(text);
        let s = self.dates.get();
        let fx = s.fixes();
        let ctx = hq::Ctx {
            today,
            calc: s.calc(),
            fixes: &fx,
        };
        let q = match r {
            Ok(q) => q,
            Err((code, detail)) => {
                emit(ChatEvent::Plan {
                    job: "Tool".into(),
                    sure: true,
                    model: "calendar".into(),
                    why: "tool_ask".into(),
                    unload: vec![],
                });
                emit(ChatEvent::Ask {
                    code: code.into(),
                    detail: detail.clone(),
                });
                return self.finish_tool(desk, text, detail, "calendar", "tool_ask", t0, emit);
            }
        };
        let (card, en, ar, why) = if q == Question::Today {
            // U1: internet first, following Settings → Internet (asks first when it's Off)
            let settings = self.web.settings.get();
            let use_web = match web {
                Some(WebChoice::NoWeb) => false,
                Some(c) if !c.lines().is_empty() => true,
                _ => settings.auto,
            };
            if !use_web && web.is_none() {
                *self.pending.lock().unwrap() = None;
                return emit(ChatEvent::WebAsk {
                    reason: "hijri_today".into(),
                    understood: String::new(),
                    queries: vec![crate::date_turn::QUERY.into()],
                    clean: vec![],
                    private: vec![],
                });
            }
            emit(ChatEvent::Plan {
                job: "Tool".into(),
                sure: true,
                model: "calendar".into(),
                why: if use_web { "hijri_web" } else { "hijri_laptop" }.into(),
                unload: vec![],
            });
            let got = if use_web {
                emit(ChatEvent::WebStep {
                    step: "search".into(),
                    detail: crate::date_turn::QUERY.into(),
                });
                let now_unix = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let refresh = self.refresh_next.swap(false, Ordering::SeqCst);
                let sess = self.web.cache.as_deref().map(|c| {
                    superapp_engine::webcache::Session::new(c, &*self.web.web, now_unix, refresh)
                });
                let webref: &dyn superapp_engine::freesearch::Web = match &sess {
                    Some(x) => x,
                    None => &*self.web.web,
                };
                crate::date_turn::from_web(webref, today, s.calc())
            } else {
                Err(())
            };
            let a = hq::answer(&q, &ctx).ok();
            let card = crate::date_turn::today_card(today, &s, got, use_web);
            let (en, ar) = a.map(|a| (a.en, a.ar)).unwrap_or_default();
            let why = if card.source == "web" {
                "hijri_web"
            } else {
                "hijri_laptop"
            };
            (card, en, ar, why)
        } else {
            emit(ChatEvent::Plan {
                job: "Tool".into(),
                sure: true,
                model: "calendar".into(),
                why: "hijri".into(),
                unload: vec![],
            });
            match hq::answer(&q, &ctx) {
                Ok(a) => (crate::date_turn::card(&a, &s.calc), a.en, a.ar, "hijri"),
                Err((code, detail)) => {
                    emit(ChatEvent::Ask {
                        code: code.into(),
                        detail: detail.clone(),
                    });
                    return self.finish_tool(desk, text, detail, "calendar", "tool_ask", t0, emit);
                }
            }
        };
        let line = crate::date_turn::line(&card, &en, &ar, arabic);
        desk.log(
            "hijri",
            &card.source,
            format!(
                "kind:{} why:{} sites:{}",
                card.kind,
                card.why,
                card.sites.join("+")
            ),
        );
        emit(ChatEvent::Date {
            card: Box::new(card),
        });
        emit(ChatEvent::Token { text: line.clone() });
        self.finish_tool(desk, text, line, "calendar", why, t0, emit)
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

    /// Rename a saved chat (the Organizer, or Ali). The open chat is changed in memory too, so its next
    /// save keeps the new name. Not while an answer is being written.
    pub fn rename(&self, id: &str, title: &str) -> Result<String, StoreError> {
        let t = crate::chats::clean_title(title).ok_or(StoreError::Unreadable("empty title".into()))?;
        self.change(id, |c| c.title = t.clone())?;
        Ok(t)
    }

    /// Move a saved chat into a project ("" = out of every project).
    pub fn move_to(&self, id: &str, project: &str) -> Result<(), StoreError> {
        if !project.is_empty() && !crate::chats::PROJECTS.contains(&project) {
            return Err(StoreError::Unreadable(format!("unknown project {project}")));
        }
        self.change(id, |c| c.project = project.to_string())
    }

    fn change(&self, id: &str, f: impl Fn(&mut SavedChat)) -> Result<(), StoreError> {
        if self.busy.load(Ordering::SeqCst) { return Err(StoreError::Busy); }
        let store = self.store.as_ref().ok_or(StoreError::NotFound)?;
        let mut cur = self.current.lock().unwrap();
        let mut chat = match cur.as_ref().filter(|c| c.id == id) { Some(c) => c.clone(), None => store.load(id)? };
        f(&mut chat);
        store.save(&chat)?;
        if cur.as_ref().is_some_and(|c| c.id == id) { *cur = Some(chat); }
        Ok(())
    }

    /// Where this desk saves its chats (the phone lists and opens the same ones).
    pub fn store(&self) -> Option<&ChatStore> {
        self.store.as_ref()
    }

    pub fn current_id(&self) -> Option<String> {
        self.current.lock().unwrap().as_ref().map(|c| c.id.clone())
    }

    /// Like Claude, the laptop and the phone share their chats (Ali, 2026-12-08): a chat can be continued on
    /// either. Before a turn, the open chat is read again from its file when the other side added turns since,
    /// so the model sees the whole conversation. True when it changed.
    pub fn refresh(&self) -> bool {
        let Some(store) = &self.store else { return false };
        let said = self.history.lock().unwrap().len();
        let disk = {
            let cur = self.current.lock().unwrap();
            let Some(c) = cur.as_ref() else { return false };
            match store.load(&c.id) {
                // the file has turns this side has not got, or that its model has not seen yet (a turn of the
                // other side merged in by keep)
                Ok(d) if d.turns.len() > c.turns.len() || d.updated_ms > c.updated_ms || said < 2 * d.turns.len() => d,
                _ => return false,
            }
        };
        let mut h = self.history.lock().unwrap();
        h.clear();
        for t in &disk.turns {
            h.push(Msg { role: "user".into(), content: t.user.clone() });
            h.push(Msg { role: "assistant".into(), content: t.answer.clone() });
        }
        drop(h);
        let mut cur = self.current.lock().unwrap();
        // keep a newer title or project from this side; the turns come from the file
        if let Some(c) = cur.as_mut() { c.turns = disk.turns; c.updated_ms = c.updated_ms.max(disk.updated_ms); }
        true
    }

    /// Keep a finished turn in the open chat and save it at once. If the other side (laptop or phone) added turns
    /// to this chat meanwhile, they are kept: this turn goes after them. One save at a time in the whole app.
    pub fn keep(&self, turn: SavedTurn) {
        static SAVE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _one = SAVE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(store) = &self.store else { return };
        let mut cur = self.current.lock().unwrap();
        if let Some(c) = cur.as_mut() {
            if let Ok(d) = store.load(&c.id) {
                if d.turns.len() > c.turns.len() { c.turns = d.turns; }
            }
        }
        let now = now_ms();
        let chat = cur.get_or_insert_with(|| SavedChat {
            id: store.new_id(),
            title: title_of(&turn.user),
            created_ms: now,
            updated_ms: now,
            turns: vec![],
            project: String::new(),
        });
        chat.turns.push(turn);
        chat.updated_ms = now;
        if let Err(e) = store.save(chat) {
            eprintln!("chat not saved: {e:?}");
        }
    }

    pub fn stop(&self) -> bool {
        match self.cancel.lock().unwrap().as_ref() {
            Some(c) => {
                c.store(true, Ordering::SeqCst);
                true
            }
            None => false,
        }
    }

    /// TR-U3: the message did not become a turn (it goes on in the Transcriber): its chips and recordings are not
    /// carried into the next message.
    pub fn forget_turn(&self) {
        self.turn_files.lock().unwrap().clear();
        self.turn_heard.lock().unwrap().clear();
    }

    /// TR-U2: the recordings of the next message, written out.
    pub fn hear_turn(&self, heard: Vec<crate::transcriber_desk::Heard>) {
        *self.turn_heard.lock().unwrap() = heard;
    }

    /// DOC-U5: the chips Ali sends with his next message: this chat's files from now on (U7).
    pub fn attach_turn(&self, chips: Vec<crate::attach::AttachView>) {
        if let Some(o) = &self.tools.own { o.give(&chips); }
        *self.turn_files.lock().unwrap() = chips;
    }

    /// "New chat": the next message starts a new saved chat (the old one stays saved).
    pub fn clear(&self) {
        if let Some(o) = &self.tools.own { o.reset(vec![]); }
        self.history.lock().unwrap().clear();
        *self.current.lock().unwrap() = None;
        *self.asst_choice.lock().unwrap() = None;
        *self.lib_choice.lock().unwrap() = None;
        self.asst_counted.lock().unwrap().clear();
    }

    pub fn history(&self) -> Vec<Msg> {
        self.history.lock().unwrap().clone()
    }

    /// Run one turn. Blocks until the answer is finished: call it off the window's thread.
    pub fn send(
        &self,
        host: &EngineHost,
        desk: &ModelsDesk,
        text: &str,
        has_image: bool,
        max_tokens: Option<u32>,
        emit: &mut dyn FnMut(ChatEvent),
    ) {
        self.send_with(host, desk, text, has_image, max_tokens, None, emit)
    }

    /// The same, with Ali's answer to the web card ("search these words" / "answer without internet").
    #[allow(clippy::too_many_arguments)]
    pub fn send_with(
        &self,
        host: &EngineHost,
        desk: &ModelsDesk,
        text: &str,
        has_image: bool,
        max_tokens: Option<u32>,
        web: Option<WebChoice>,
        emit: &mut dyn FnMut(ChatEvent),
    ) {
        if text.trim().is_empty() && !has_image {
            return emit(ChatEvent::Error {
                code: "empty".into(),
                detail: String::new(),
            });
        }
        if self.busy.swap(true, Ordering::SeqCst) {
            return emit(ChatEvent::Error {
                code: "busy".into(),
                detail: String::new(),
            });
        }
        self.start_turn();
        // the chat may have been continued on the other device: the model sees every turn
        self.refresh();
        let mut saved = SavedTurn {
            user: text.to_string(),
            files: std::mem::take(&mut *self.turn_files.lock().unwrap()),
            heard: self.turn_heard.lock().unwrap().clone(),
            ..Default::default()
        };
        let mut done = false;
        self.turn(
            host,
            desk,
            text,
            has_image,
            max_tokens,
            web.as_ref(),
            &mut |e| {
                record(&mut saved, &e);
                done |= matches!(e, ChatEvent::Done { .. });
                emit(e)
            },
        );
        // Only finished turns are saved (the same ones the model remembers).
        if done {
            self.keep(saved);
        }
        *self.cancel.lock().unwrap() = None;
        self.turn_heard.lock().unwrap().clear();
        self.busy.store(false, Ordering::SeqCst);
    }

    /// L-U4: one correction's question asked again, the way a chat would (same model choice, its
    /// corrections given), with no history and nothing saved. None = the engine or model isn't ready, or
    /// the chat is busy (the re-check waits for a quiet moment).
    pub fn quick_answer(&self, host: &EngineHost, desk: &ModelsDesk, text: &str, note: Option<&str>) -> Option<String> {
        self.quick_answer_with(host, desk, text, note, None)
    }

    /// The same, with `model` fixed for this one question (S-U4 "Compare models", without tools).
    pub fn quick_answer_with(&self, host: &EngineHost, desk: &ModelsDesk, text: &str, note: Option<&str>, model: Option<&str>) -> Option<String> {
        if self.busy.swap(true, Ordering::SeqCst) { return None; }
        let out = (|| {
            let port = host.port().filter(|_| host.status().state == "ready")?;
            let d = detect(text, false);
            let job = format!("{:?}", d.job);
            let engine = host.models();
            let loaded: Vec<(String, &str, Option<u64>)> = engine.iter().map(|m| (m.id.clone(), m.state, m.size_mb)).collect();
            let model = desk.view_for(&loaded, host.budget_mb(), host.reserve_mb, model).plans.into_iter().find(|p| p.job == job)?.model?;
            if !engine.iter().any(|m| m.id == model && m.state == "loaded") && !host.load(&model).ok { return None; }
            let today = self.today.lock().unwrap().clone();
            let msgs = messages(today.as_deref(), note, &[], text);
            let cancel = AtomicBool::new(false);
            stream::chat(port, &model, &msgs, Some(800), &cancel, &mut |_| {}).ok().map(|a| superapp_engine::agent::text_calls(&a.text).0).filter(|t| !t.trim().is_empty())
        })();
        self.busy.store(false, Ordering::SeqCst);
        out
    }

    /// PDF app U7: Ali's handwriting (a picture of his ink) read by the Photos model → a typed note.
    /// Err: "busy" (the chat is answering), "not_ready", "no_model", "not_writing", "cant_read", "engine_…".
    pub fn read_ink(&self, host: &EngineHost, desk: &ModelsDesk, png_b64: &str) -> Result<String, String> {
        if self.busy.swap(true, Ordering::SeqCst) { return Err("busy".into()); }
        let out = (|| {
            let port = host.port().filter(|_| host.status().state == "ready").ok_or("not_ready")?;
            let engine = host.models();
            let loaded: Vec<(String, &str, Option<u64>)> = engine.iter().map(|m| (m.id.clone(), m.state, m.size_mb)).collect();
            let model = desk.view_for(&loaded, host.budget_mb(), host.reserve_mb, None).plans.into_iter().find(|p| p.job == "Photos").and_then(|p| p.model).ok_or("no_model")?;
            if !engine.iter().any(|m| m.id == model && m.state == "loaded") && !host.load(&model).ok { return Err("no_model".to_string()); }
            let cancel = AtomicBool::new(false);
            let a = stream::post(port, crate::ink_read::body(&model, png_b64), &cancel, &mut |_| {}).map_err(|e| format!("engine_{e:?}"))?;
            crate::ink_read::clean(&a.text).map_err(str::to_string)
        })();
        self.busy.store(false, Ordering::SeqCst);
        out
    }

    /// A picture + a question for the Photos model (FO2 fridge, SC1 screen helper): its plain answer.
    pub fn look(&self, host: &EngineHost, desk: &ModelsDesk, b64: &str, mime: &str, ask: &str, max_tokens: u32) -> Result<String, String> {
        if self.busy.swap(true, Ordering::SeqCst) { return Err("busy".into()); }
        let out = (|| {
            let port = host.port().filter(|_| host.status().state == "ready").ok_or("not_ready")?;
            let engine = host.models();
            let loaded: Vec<(String, &str, Option<u64>)> = engine.iter().map(|m| (m.id.clone(), m.state, m.size_mb)).collect();
            let model = desk.view_for(&loaded, host.budget_mb(), host.reserve_mb, None).plans.into_iter().find(|p| p.job == "Photos").and_then(|p| p.model).ok_or("no_model")?;
            if !engine.iter().any(|m| m.id == model && m.state == "loaded") && !host.load(&model).ok { return Err("no_model".to_string()); }
            let cancel = AtomicBool::new(false);
            let a = stream::post(port, crate::ink_read::look_body(&model, b64, mime, ask, max_tokens), &cancel, &mut |_| {}).map_err(|e| format!("engine_{e:?}"))?;
            Ok(a.text)
        })();
        self.busy.store(false, Ordering::SeqCst);
        out
    }

    /// TR tabs (Summary / To do / Decisions / Translate): one question with room for a long answer, no history,
    /// nothing saved. Err("busy") while the chat is answering (the screen says to try again in a moment).
    pub fn ask_long(&self, host: &EngineHost, desk: &ModelsDesk, text: &str, max_tokens: u32) -> Result<String, String> {
        if self.busy.swap(true, Ordering::SeqCst) { return Err("busy".into()); }
        let out = (|| {
            let port = host.port().filter(|_| host.status().state == "ready").ok_or("not_ready")?;
            let job = format!("{:?}", detect(text, false).job);
            let engine = host.models();
            let loaded: Vec<(String, &str, Option<u64>)> = engine.iter().map(|m| (m.id.clone(), m.state, m.size_mb)).collect();
            let model = desk.view_for(&loaded, host.budget_mb(), host.reserve_mb, None).plans.into_iter().find(|p| p.job == job).and_then(|p| p.model).ok_or("no_model")?;
            if !engine.iter().any(|m| m.id == model && m.state == "loaded") && !host.load(&model).ok { return Err("no_model".to_string()); }
            let today = self.today.lock().unwrap().clone();
            let msgs = messages(today.as_deref(), None, &[], text);
            let cancel = AtomicBool::new(false);
            stream::chat(port, &model, &msgs, Some(max_tokens), &cancel, &mut |_| {}).map_err(|e| format!("engine_{e:?}"))
                .map(|a| superapp_engine::agent::text_calls(&a.text).0)
        })();
        self.busy.store(false, Ordering::SeqCst);
        out
    }

    /// Support drafts and Attune questions: these exact messages (the caller built them; no history, no memory,
    /// no files, nothing saved), only while the engine is idle. `job_text` picks the model the way a chat would
    /// (an Arabic email gets the Arabic writer). Err: "busy" (the chat or another helper is answering),
    /// "not_ready" (engine off or starting), "no_model", "stopped" (cancelled), "empty", "engine_…".
    pub fn ask_msgs(&self, host: &EngineHost, desk: &ModelsDesk, job_text: &str, msgs: &[Msg], max_tokens: u32, cancel: &AtomicBool) -> Result<String, String> {
        if self.busy.swap(true, Ordering::SeqCst) { return Err("busy".into()); }
        let out = (|| {
            let port = host.port().filter(|_| host.status().state == "ready").ok_or("not_ready")?;
            let job = format!("{:?}", detect(job_text, false).job);
            let engine = host.models();
            let loaded: Vec<(String, &str, Option<u64>)> = engine.iter().map(|m| (m.id.clone(), m.state, m.size_mb)).collect();
            let model = desk.view_for(&loaded, host.budget_mb(), host.reserve_mb, None).plans.into_iter().find(|p| p.job == job).and_then(|p| p.model).ok_or("no_model")?;
            if !engine.iter().any(|m| m.id == model && m.state == "loaded") && !host.load(&model).ok { return Err("no_model".to_string()); }
            ask_port(port, &model, msgs, max_tokens, cancel)
        })();
        self.busy.store(false, Ordering::SeqCst);
        out
    }

    /// S (strength tests, with tools): the whole answer pipeline on this desk, no internet, the model fixed
    /// for this question when given; returns the final text (after any checks) and forgets the question.
    /// Used on a separate desk with only the maths and code tools, so Ali's chats, memory and files are never touched.
    pub fn answer_once(&self, host: &EngineHost, desk: &ModelsDesk, text: &str, model: Option<&str>) -> Option<String> {
        self.set_model_once(model.map(str::to_string));
        let mut answer = String::new();
        let mut failed = false;
        self.send_with(host, desk, text, false, Some(1200), Some(WebChoice::NoWeb), &mut |e| match e {
            ChatEvent::Token { text } => answer.push_str(&text),
            ChatEvent::Replace { text } => answer = text,
            ChatEvent::Error { .. } | ChatEvent::WebAsk { .. } => failed = true,
            _ => {}
        });
        self.clear();
        (!failed && !answer.trim().is_empty()).then_some(answer)
    }

    /// L-U3: the corrections that fit this message (and the one before it, for a follow-up), at most 3.
    pub fn corrections_for(&self, text: &str) -> Vec<crate::corrections_store::Correction> {
        self.corrections.as_ref().map(|s| {
            let all = s.list();
            let before = self.history().iter().rev().find(|m| m.role == "user").map(|m| m.content.clone());
            crate::corrections_store::relevant(&all, text, before.as_deref()).into_iter().cloned().collect()
        }).unwrap_or_default()
    }

    /// L-U3 (AI1): code reads `answer` against the corrections given. If it repeats a corrected mistake (and
    /// uses none), `rewrite` gets the fix message once and its answer replaces `answer`. The used ones are
    /// counted; → the "📘 Used N of your corrections" event (None when none was used or fixed).
    pub fn check_corrections(&self, fixes: &[crate::corrections_store::Correction], answer: &mut String, tool_texts: &[String], rewrite: &mut dyn FnMut(String) -> Option<String>) -> Option<ChatEvent> {
        use crate::corrections_store::{fix_message, verdict, Verdict};
        if fixes.is_empty() { return None; }
        let v: Vec<Verdict> = fixes.iter().map(|c| verdict(c, answer, tool_texts)).collect();
        let mut fixed = false;
        if v.contains(&Verdict::Contradicts) && !v.contains(&Verdict::Used) {
            let bad: Vec<&crate::corrections_store::Correction> = fixes.iter().zip(&v).filter(|(_, x)| **x == Verdict::Contradicts).map(|(c, _)| c).collect();
            if let Some(f) = rewrite(fix_message(&bad)).filter(|f| !f.trim().is_empty()) {
                *answer = f;
                fixed = true;
            }
        }
        let used: Vec<(u64, String)> = fixes.iter().filter(|c| verdict(c, answer, tool_texts) == Verdict::Used).map(|c| (c.id, c.question.chars().take(120).collect())).collect();
        if let Some(s) = &self.corrections { s.mark_used(&used.iter().map(|u| u.0).collect::<Vec<_>>(), crate::chats::now_ms()); }
        (!used.is_empty() || fixed).then_some(ChatEvent::Corrections { used, fixed })
    }

    /// A turn answered by code (calculator or calendar): keep it in the history, log it, say done.
    #[allow(clippy::too_many_arguments)]
    fn finish_tool(
        &self,
        desk: &ModelsDesk,
        text: &str,
        answer: String,
        tool: &str,
        why: &str,
        t0: std::time::Instant,
        emit: &mut dyn FnMut(ChatEvent),
    ) {
        let ms = t0.elapsed().as_millis() as u64;
        let mut h = self.history.lock().unwrap();
        h.push(Msg {
            role: "user".into(),
            content: text.to_string(),
        });
        h.push(Msg {
            role: "assistant".into(),
            content: answer,
        });
        drop(h);
        desk.log(
            "answered",
            tool,
            format!("job:Tool why:{why} first_ms:{ms}"),
        );
        emit(ChatEvent::Done {
            model: tool.into(),
            finish: "stop".into(),
            first_ms: Some(ms),
            total_ms: ms,
            load_ms: 0,
        })
    }

    /// T2 step 2, part 1: load Jais (unloading the brain if the memory plan says so). None = it couldn't
    /// load (the brain's own answer is used); Some(ms) = how long the switch took (0 = already loaded).
    fn load_writer(&self, host: &EngineHost, desk: &ModelsDesk, writer: &str, emit: &mut dyn FnMut(ChatEvent)) -> Option<u64> {
        if host.models().iter().any(|m| m.id == writer && m.state == "loaded") {
            return Some(0);
        }
        emit(ChatEvent::Loading { model: writer.to_string() });
        let l = host.load(writer);
        if !l.ok {
            desk.log("answer_failed", writer, format!("write step load: {} {}", l.error, l.detail));
            return None;
        }
        if let Some(a) = &self.activity {
            a.record(crate::activity_store::Event { ms: now_ms(), kind: "models".into(), what: "model".into(), text: writer.to_string(), detail: format!("loaded in {:.1} s", l.took_ms as f64 / 1000.0), ..Default::default() });
        }
        if !l.unloaded.is_empty() {
            desk.log("unloaded", &l.unloaded.join(", "), format!("for:{writer}"));
        }
        Some(l.took_ms)
    }

    /// The router's manager: the loaded `model` is asked which job `text` is (one word, at most
    /// `manager::WAIT_MS`; Ali's Stop also stops it). None when it is slow, fails or gives no single name.
    pub fn ask_manager(&self, port: u16, model: &str, text: &str, cancel: &AtomicBool) -> Option<superapp_engine::choose::Job> {
        // The request runs on its own thread and the chat waits at most WAIT_MS for it: an engine that
        // has not sent its first word yet can't hold the answer up (found by the slow-engine test).
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel();
        let (s2, model, msgs) = (stop.clone(), model.to_string(), superapp_engine::manager::messages(text));
        std::thread::spawn(move || {
            let a = stream::chat(port, &model, &msgs, Some(superapp_engine::manager::MAX_TOKENS), &s2, &mut |_| {});
            let _ = tx.send(a);
        });
        let end = std::time::Instant::now() + std::time::Duration::from_millis(superapp_engine::manager::WAIT_MS);
        loop {
            if cancel.load(Ordering::SeqCst) { stop.store(true, Ordering::SeqCst); return None; }
            let left = end.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() { stop.store(true, Ordering::SeqCst); return None; }
            match rx.recv_timeout(left.min(std::time::Duration::from_millis(50))) {
                Ok(a) => return a.ok().filter(|a| a.finish != "stopped_by_you").and_then(|a| superapp_engine::manager::parse(&a.text)),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => return None,
            }
        }
    }

    /// T2 step 2, part 2: Jais writes the reply in Egyptian Arabic from the brain's work (streamed),
    /// and code checks every number. A mismatch goes back to Jais once, with the exact numbers; still
    /// wrong → the brain's own answer. `loaded`: None = Jais couldn't load → the brain's own answer.
    /// Returns (reply, state ok | fixed | brain | load, finish).
    #[allow(clippy::too_many_arguments)]
    pub fn write_reply(
        &self,
        port: u16,
        writer: &str,
        job: &str,
        question: &str,
        work: &str,
        loaded: Option<u64>,
        max_tokens: Option<u32>,
        cancel: &AtomicBool,
        emit: &mut dyn FnMut(ChatEvent),
    ) -> (String, &'static str, String) {
        use superapp_engine::two_step;
        let brain_own = |emit: &mut dyn FnMut(ChatEvent), state: &'static str| {
            let t = two_step::shown_work(work);
            // the work becomes the reply: shown once, as the answer
            emit(ChatEvent::Work { text: String::new(), all: true });
            emit(ChatEvent::Replace { text: t.clone() });
            (t, state, "stop".to_string())
        };
        let Some(load_ms) = loaded else { return brain_own(emit, "load") };
        emit(ChatEvent::Route { model: writer.to_string(), job: job.to_string(), load_ms, other: None, step: 2 });
        let today = self.today.lock().unwrap().clone();
        let msgs = two_step::writer_messages(today.as_deref(), &self.history(), question, work);
        let r = stream::chat(port, writer, &msgs, max_tokens, cancel, &mut |p| {
            if let Piece::Text(t) = p { emit(ChatEvent::Token { text: t.clone() }) }
        });
        let r = match r {
            Ok(r) if !r.text.trim().is_empty() || r.finish == "stopped_by_you" => r,
            _ => return brain_own(emit, "load"),
        };
        if r.finish == "stopped_by_you" || cancel.load(Ordering::SeqCst) {
            return (r.text, "ok", r.finish);
        }
        let c = two_step::check(question, work, &r.text);
        if c.ok() {
            return (r.text, "ok", r.finish);
        }
        let mut again = msgs;
        again.push(Msg { role: "assistant".into(), content: r.text.clone() });
        again.push(Msg { role: "user".into(), content: two_step::fix_message(&c) });
        match stream::chat(port, writer, &again, max_tokens, cancel, &mut |_| {}) {
            Ok(f) if !f.text.trim().is_empty() && two_step::check(question, work, &f.text).ok() => {
                emit(ChatEvent::Replace { text: f.text.clone() });
                (f.text, "fixed", f.finish)
            }
            _ => brain_own(emit, "brain"),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn turn(
        &self,
        host: &EngineHost,
        desk: &ModelsDesk,
        text: &str,
        has_image: bool,
        max_tokens: Option<u32>,
        web: Option<&WebChoice>,
        emit: &mut dyn FnMut(ChatEvent),
    ) {
        let cancel = Arc::new(AtomicBool::new(false));
        *self.cancel.lock().unwrap() = Some(cancel.clone());
        // 0: only a calculation? The calculator answers exactly, at once, with no model (code decides exact things).
        let t0 = std::time::Instant::now();
        // 0a: a date question ("how many days between…", "add 30 days to…", working days with Egypt's
        // Friday + Saturday weekend): the calendar answers exactly, in the language Ali wrote in.
        // 0a0: a Hijri or holiday question (H1–H4): code answers; today's date tries the internet first.
        let today = self.today_date();
        if let Some(today) = today {
            if let Some(r) = superapp_tools::hijri_quick::read(text, today) {
                return self.date_turn(desk, text, r, today, web, t0, emit);
            }
        }
        let ds = self.dates.get();
        let fx = ds.fixes();
        let ctx = today.map(|t| superapp_tools::hijri_quick::Ctx {
            today: t,
            calc: ds.calc(),
            fixes: &fx,
        });
        if let Some(r) = superapp_tools::quick::quick_date_with(text, ctx.as_ref()) {
            let arabic = is_arabic(text);
            let (answer, why) = match r {
                Ok(a) => {
                    let mut shown = if arabic { a.ar } else { a.en };
                    emit(ChatEvent::Plan {
                        job: "Tool".into(),
                        sure: true,
                        model: "calendar".into(),
                        why: "tool_date".into(),
                        unload: vec![],
                    });
                    // H5: working days skip Egypt's holidays, shown as a card
                    if let Some(w) = &a.working {
                        emit(ChatEvent::Date {
                            card: Box::new(crate::date_turn::working_card(w, &ds.calc)),
                        });
                    }
                    // U6: the Hijri line under a date answer, when Ali turned it on in Settings → Dates
                    if ds.hijri_line {
                        if let Some(line) = a
                            .result
                            .and_then(|d| crate::date_turn::hijri_line(d, &ds, arabic))
                        {
                            shown = format!("{shown}\n{line}");
                        }
                    }
                    emit(ChatEvent::Token {
                        text: shown.clone(),
                    });
                    (shown, "tool_date")
                }
                Err((code, detail)) => {
                    emit(ChatEvent::Plan {
                        job: "Tool".into(),
                        sure: true,
                        model: "calendar".into(),
                        why: "tool_ask".into(),
                        unload: vec![],
                    });
                    emit(ChatEvent::Ask {
                        code: code.into(),
                        detail: detail.clone(),
                    });
                    (detail, "tool_ask")
                }
            };
            return self.finish_tool(desk, text, answer, "calendar", why, t0, emit);
        }
        if let Some(q) = superapp_tools::quick::quick(text) {
            let (answer, why) = match q {
                superapp_tools::quick::Quick::Answer { value, exact, .. } => {
                    emit(ChatEvent::Plan {
                        job: "Tool".into(),
                        sure: true,
                        model: "calculator".into(),
                        why: if exact { "tool_exact" } else { "tool_rounded" }.into(),
                        unload: vec![],
                    });
                    emit(ChatEvent::Token {
                        text: value.clone(),
                    });
                    (value, if exact { "tool_exact" } else { "tool_rounded" })
                }
                superapp_tools::quick::Quick::Ask { error, detail, .. } => {
                    emit(ChatEvent::Plan {
                        job: "Tool".into(),
                        sure: true,
                        model: "calculator".into(),
                        why: "tool_ask".into(),
                        unload: vec![],
                    });
                    emit(ChatEvent::Ask {
                        code: error.into(),
                        detail: detail.clone(),
                    });
                    (detail, "tool_ask")
                }
            };
            return self.finish_tool(desk, text, answer, "calculator", why, t0, emit);
        }
        // 0a2: Ali tapped a money button ("Change" or a choice): his own pick, no model needed
        if let Some(f) = self.money_fix.lock().unwrap().take() {
            if let Some(r) = money_turn::read(text, "", None, None, None, Some(&f)) {
                return self.money_turn(desk, text, r, t0, emit);
            }
        }
        // 0b: the engine isn't ready but the question needs the internet: code alone shows the card at
        // once (no model needed to ask), so Ali is never left waiting.
        let settings = self.web.settings.get();
        let engine_ready = host.port().is_some() && host.status().state == "ready";
        if !engine_ready {
            if let Step::Ask {
                reason,
                queries,
                clean,
                private,
            } = web_turn::decide(text, web, &settings, &self.web.names)
            {
                *self.pending.lock().unwrap() = None;
                return emit(ChatEvent::WebAsk {
                    reason: reason.into(),
                    understood: String::new(),
                    queries,
                    clean,
                    private: private.into_iter().map(String::from).collect(),
                });
            }
        }
        let (Some(port), "ready") = (host.port(), host.status().state) else {
            return emit(ChatEvent::Error {
                code: "engine_not_ready".into(),
                detail: host.status().state.into(),
            });
        };
        // 1–2: job, then model (the same chooser the Models screen shows)
        let d = detect(text, has_image);
        let engine = host.models();
        // 1b: the manager: only when code isn't sure, and only the model that is already loaded is asked
        // (never loaded just for this). Code accepts one known job name; else code's guess stands.
        let manager = (!d.sure)
            .then(|| engine.iter().find(|m| m.state == "loaded" && m.id != superapp_engine::meaning::ID).map(|m| m.id.clone()))
            .flatten();
        let said = manager.as_deref().and_then(|m| self.ask_manager(port, m, text, &cancel));
        let (job_kind, who) = superapp_engine::manager::decide(&d, said);
        if who == "manager" {
            desk.log("manager", manager.as_deref().unwrap_or(""), format!("{:?}>{job_kind:?}", d.job));
        }
        let job = format!("{job_kind:?}");
        let loaded: Vec<(String, &str, Option<u64>)> = engine
            .iter()
            .map(|m| (m.id.clone(), m.state, m.size_mb))
            .collect();
        // R-U3: Ali's one-question pick wins over the automatic choice (and over his chat pick)
        let once = self.model_next.lock().unwrap().take();
        let view = desk.view_for(&loaded, host.budget_mb(), host.reserve_mb, once.as_deref());
        // T2: the big brain's plan, for an Egyptian question it works out first
        let brain_plan = view.plans.iter().find(|p| p.job == "General").filter(|p| p.model.is_some()).cloned();
        let Some(plan) = view.plans.into_iter().find(|p| p.job == job) else {
            return emit(ChatEvent::Error {
                code: "nothing_downloaded".into(),
                detail: job,
            });
        };
        let Some(mut model) = plan.model.clone() else {
            desk.log("answer_failed", "", format!("{job}: {}", plan.error));
            return emit(ChatEvent::Error {
                code: plan.error.into(),
                detail: job,
            });
        };
        // T2 (Ali's pick): an Egyptian Arabic question → the big brain thinks (step 1), Jais writes (step 2).
        // Ali's own model pick (for this question or the chat) wins: then one model answers.
        let writer = superapp_engine::two_step::thinker(&job, &model, brain_plan.as_ref().and_then(|p| p.model.as_deref()), plan.why == "manual")
            .map(|b| std::mem::replace(&mut model, b));
        let unload = match (&writer, &brain_plan) { (Some(_), Some(b)) => b.unload.clone(), _ => plan.unload.clone() };
        emit(ChatEvent::Plan {
            job: job.clone(),
            sure: d.sure,
            model: model.clone(),
            why: plan.why.into(),
            unload,
        });
        // 3: load (the host's manager unloads per the memory plan)
        let mut load_ms = 0;
        if !engine.iter().any(|m| m.id == model && m.state == "loaded") {
            emit(ChatEvent::Loading {
                model: model.clone(),
            });
            let l = host.load(&model);
            if !l.ok {
                desk.log(
                    "answer_failed",
                    &model,
                    format!("load: {} {}", l.error, l.detail),
                );
                return emit(ChatEvent::Error {
                    code: "load".into(),
                    detail: format!("{} {}", l.error, l.detail).trim().to_string(),
                });
            }
            load_ms = l.took_ms;
            if let Some(a) = &self.activity {
                a.record(crate::activity_store::Event { ms: crate::chats::now_ms(), kind: "models".into(), what: "model".into(), text: model.clone(), detail: format!("loaded in {:.1} s", l.took_ms as f64 / 1000.0), ..Default::default() });
            }
            if !l.unloaded.is_empty() {
                desk.log("unloaded", &l.unloaded.join(", "), format!("for:{model}"));
            }
        }
        // R-U1/R-U3: say which model answers, how long a switch took, and offer the big brain
        let brain = desk.brain();
        emit(ChatEvent::Route {
            model: model.clone(),
            job: job.clone(),
            load_ms,
            other: if writer.is_some() { None } else { brain.filter(|b| b != &model) },
            step: if writer.is_some() { 1 } else { 0 },
        });
        // 3b: the internet (S1–S8). The model plans; code checks; Ali is asked when he must be.
        let mut web_note: Option<String> = None;
        let mut checked_texts: Option<Vec<(usize, String)>> = None;
        let mut checked_urls: Vec<String> = Vec::new();
        let mut ask_model = |msgs: Vec<Msg>, max: u32| -> Option<String> {
            let a = stream::chat(port, &model, &msgs, Some(max), &cancel, &mut |_| {}).ok()?;
            (!a.text.trim().is_empty()).then_some(a.text)
        };
        let code_reason = needs_web(text).map(web_turn::reason_code);
        let pending = self
            .pending
            .lock()
            .unwrap()
            .take()
            .filter(|(t, _)| t == text)
            .map(|(_, p)| p);
        // R2: Ali's tap on ⚡ / ⚖ / 🔬 counts for this question only (None = Auto: the model picks)
        let ali_depth = self.depth_next.lock().unwrap().take();
        let wplan: Option<Plan> = match web {
            Some(WebChoice::NoWeb) => None,
            Some(c) => {
                // Ali answered the card: search exactly the lines he saw (the plan behind it gives the route)
                let lines = c.lines();
                let mut p = pending.unwrap_or_else(|| fallback_plan(text));
                if p.route == Route::Local {
                    p.route = Route::Search;
                }
                p.queries = if lines.is_empty() {
                    vec![web_turn::words_of(text)]
                } else {
                    lines
                };
                Some(p)
            }
            None if code_reason.is_some()
                || settings.auto
                || self.last_web.load(Ordering::SeqCst)
                || research::asks_deep(text)
                || ali_depth.is_some() =>
            {
                let today = self.today.lock().unwrap().clone();
                let raw = ask_model(
                    research::plan_messages(today.as_deref(), &self.history(), text, code_reason),
                    400,
                );
                if cancel.load(Ordering::SeqCst) {
                    return emit(ChatEvent::Error {
                        code: "stopped".into(),
                        detail: String::new(),
                    });
                }
                // An unreadable plan falls back to code alone (never stuck): code's reason, Ali's own words.
                raw.and_then(|r| research::parse_plan(&r, text, code_reason))
                    .or_else(|| code_reason.map(|_| fallback_plan(text)))
            }
            None => None,
        };
        // Ali's own pick wins over the model's (kept in the plan, so it survives the card)
        let wplan = wplan.map(|mut p| {
            if let Some(d) = ali_depth {
                p.depth = d;
                if web.is_none() {
                    p.queries.truncate(d.lines());
                }
            }
            p
        });
        let mut used_web = false;
        if let Some(p) = wplan.clone().filter(|p| p.route != Route::Local) {
            let reason: &'static str = if web.is_some() {
                "chosen"
            } else {
                code_reason.unwrap_or("model")
            };
            if !p.understood.is_empty() {
                emit(ChatEvent::Understood {
                    text: p.understood.clone(),
                    route: p.route.code().into(),
                    deep: p.deep(),
                    depth: p.depth.code().into(),
                });
            }
            let mut names = p.names.clone();
            names.extend(self.web.names.iter().cloned());
            let lines = if web.is_some() {
                p.queries.clone()
            } else {
                // S5: code checks every line the model wrote; S6: Off → ask every time
                let (safe, kinds) = research::safe_queries(&p.queries, text, &names);
                // U2 (R4, Ali's OK 2026-12-05): before every Deep search, the plan card (Ali ticks, edits or
                // adds lines, then Start). Private things still get the lock card first: safety before the plan.
                let plan_card = kinds.is_empty() && p.depth == research::Depth::Deep;
                if !settings.auto || !kinds.is_empty() || plan_card {
                    let reason = if plan_card { "deep_plan" } else { reason };
                    let ask = ChatEvent::WebAsk {
                        reason: reason.into(),
                        understood: p.understood.clone(),
                        queries: p.queries.clone(),
                        clean: if kinds.is_empty() { vec![] } else { safe },
                        private: kinds.into_iter().map(String::from).collect(),
                    };
                    *self.pending.lock().unwrap() = Some((text.to_string(), p));
                    return emit(ask);
                }
                safe
            };
            // U1–U6: an amount to convert → the model's reading, checked by code; code does the maths
            if p.route == Route::Rate {
                let chat: String = self
                    .history()
                    .iter()
                    .rev()
                    .take(6)
                    .map(|m| m.content.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                if let Some(r) = money_turn::read(
                    text,
                    &chat,
                    p.money.as_ref(),
                    p.from.as_deref(),
                    p.to.as_deref(),
                    None,
                ) {
                    return self.money_turn(desk, text, r, t0, emit);
                }
            }
            used_web = true;
            emit(ChatEvent::Searching {
                query: lines.join(" · "),
                reason: reason.into(),
                depth: p.depth.code().into(),
                picked: ali_depth.is_some(),
                rounds: p.depth.rounds(),
            });
            let when = self
                .clock
                .lock()
                .unwrap()
                .clone()
                .or_else(|| self.today.lock().unwrap().clone())
                .unwrap_or_default();
            let rjob = Job {
                text: text.to_string(),
                understood: p.understood.clone(),
                route: p.route,
                queries: lines,
                place: p.place.clone(),
                from: p.from.clone(),
                to: p.to.clone(),
                depth: p.depth,
                names,
                arabic: is_arabic(text),
                rounds: p.depth.rounds(),
                meaning_off: "",
                today: self
                    .today
                    .lock()
                    .unwrap()
                    .as_deref()
                    .and_then(superapp_engine::trust::parse_day),
            };
            let t_web = std::time::Instant::now();
            // R6: saved copies first (when fresh), then the internet; "Search again now" skips them
            let now_unix = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let refresh = self.refresh_next.swap(false, Ordering::SeqCst);
            let sess = self.web.cache.as_deref().map(|c| {
                superapp_engine::webcache::Session::new(c, &*self.web.web, now_unix, refresh)
            });
            let webref: &dyn superapp_engine::freesearch::Web = match &sess {
                Some(s) => s,
                None => &*self.web.web,
            };
            // R3: the meaning model, only when it is downloaded and fits without pushing the chat model out
            let now_models: Vec<(String, &str, Option<u64>)> = host
                .models()
                .into_iter()
                .map(|m| (m.id, m.state, m.size_mb))
                .collect();
            let fits = web_turn::meaning_fits(&now_models, host.budget_mb(), host.reserve_mb);
            let meaning_on = fits && {
                let l = if now_models
                    .iter()
                    .any(|m| m.0 == superapp_engine::meaning::ID && m.1 == "loaded")
                {
                    None
                } else {
                    Some(host.load(superapp_engine::meaning::ID))
                };
                if let Some(l) = &l {
                    if !l.unloaded.is_empty() {
                        desk.log(
                            "unloaded",
                            &l.unloaded.join(", "),
                            format!("for:{}", superapp_engine::meaning::ID),
                        );
                    }
                }
                l.is_none_or(|l| l.ok)
            };
            // why not, told to Ali as a step (code decides; the screen only words it)
            let mut rjob = rjob;
            rjob.meaning_off = if meaning_on {
                ""
            } else if !now_models
                .iter()
                .any(|m| m.0 == superapp_engine::meaning::ID)
            {
                "not_downloaded"
            } else if fits {
                "failed"
            } else {
                "no_room"
            };
            let meaning_fn = |t: &[String]| {
                superapp_engine::meaning::embed(
                    port,
                    Some(superapp_engine::meaning::ID),
                    t,
                    std::time::Duration::from_secs(60),
                )
            };
            let mref: Option<&web_turn::MeaningFn> =
                if meaning_on { Some(&meaning_fn) } else { None };
            let found = web_turn::research(
                webref,
                &rjob,
                &when,
                &cancel,
                &mut ask_model,
                &mut |k, d| {
                    emit(ChatEvent::WebStep {
                        step: k.into(),
                        detail: d.into(),
                    })
                },
                mref,
            );
            let used = sess.as_ref().map(|s| s.used()).unwrap_or_default();
            // R6: tell the screen whenever the notebook was used: read from it, or saved into it
            if sess.is_some() && (used.from_saved > 0 || used.fetched > 0) {
                emit(ChatEvent::WebSaved {
                    from_saved: used.from_saved,
                    fetched: used.fetched,
                    oldest: used.oldest.unwrap_or(0),
                    stale: used.stale,
                });
            }
            match found {
                None => {
                    desk.log("web_stopped", "free", format!("why:{reason}"));
                    return emit(ChatEvent::Error {
                        code: "stopped".into(),
                        detail: String::new(),
                    });
                }
                Some(Ok(f)) => {
                    // U6: every search is written down (the words are Ali's own activity, on his laptop).
                    desk.log("web_search", "free", format!("why:{reason} rounds:{} results:{} opened:{} saved:{} fetched:{} ms:{} words:{}", f.rounds, f.sources.len(), f.sources.iter().filter(|s| s.opened).count(), used.from_saved, used.fetched, t_web.elapsed().as_millis(), f.asked.join(" | ")));
                    checked_urls = f.sources.iter().map(|s| s.url.clone()).collect();
                    if let Some(a) = &self.activity {
                        a.record(crate::activity_store::Event { ms: crate::chats::now_ms(), kind: "internet".into(), what: "web".into(), text: text.chars().take(200).collect(), detail: format!("{} sources, numbers checked", f.sources.len()), ..Default::default() });
                    }
                    emit(ChatEvent::Sources {
                        query: f.asked.join(" · "),
                        at: when,
                        sources: f.sources,
                    });
                    web_note = Some(match web_turn::saved_note(&used, now_unix) {
                        Some(n) => format!("{}\n{n}", f.note),
                        None => f.note,
                    });
                    checked_texts = Some(f.texts);
                }
                Some(Err(e)) => {
                    desk.log("web_failed", "free", format!("why:{reason} {}", e.code()));
                    emit(ChatEvent::WebFailed {
                        code: e.code().into(),
                    });
                    web_note = Some(web_turn::NO_WEB_NOTE.into());
                }
            }
        } else if let Some(p) = &wplan {
            if !p.understood.is_empty() {
                emit(ChatEvent::Understood {
                    text: p.understood.clone(),
                    route: "local".into(),
                    deep: false,
                    depth: String::new(),
                });
            }
        }
        self.last_web.store(used_web, Ordering::SeqCst);
        // 4: stream
        // 3c: skills (SK-U2): the answering model sees names + descriptions and opens one with read_skill
        // (in answer_with_tools); the old separate pick request is archived in archive/skill-prepick/
        // DS2c: the assistant for this kind of work (code picks from Ali's words; two equal → he picks)
        let asst_note = self.assistant_step(text, &cancel, emit);
        if cancel.load(Ordering::SeqCst) {
            return emit(ChatEvent::Error {
                code: "stopped".into(),
                detail: String::new(),
            });
        }
        // L-U3: Ali's corrections whose question fits this one (code picks; the AI is given them as examples)
        let fixes = self.corrections_for(text);
        let corr_note = crate::corrections_store::note(&fixes.iter().collect::<Vec<_>>());
        let two_note = writer.as_ref().map(|_| superapp_engine::two_step::brain_note());
        // TR-U2: the recordings' text (code wrote it out; the AI answers from it)
        let heard_note = Some(crate::transcriber_desk::heard_note(&self.turn_heard.lock().unwrap())).filter(|n| !n.is_empty());
        let note = [heard_note, asst_note, corr_note, web_note, two_note].into_iter().flatten().collect::<Vec<_>>();
        let note = (!note.is_empty()).then(|| note.join("\n\n"));
        let today = self.today.lock().unwrap().clone();
        let msgs = messages(today.as_deref(), note.as_deref(), &self.history(), text);
        let mut tool_texts: Vec<String> = vec![];
        // Lesson 69: a library with books → the meaning model helps its search, only when it fits next to the chat
        // model without pushing anything out (the same rule as the web search, R3)
        let has_books = self.library.as_ref().is_some_and(|d| !d.list().is_empty()); // (a quick look: no helper call)
        let lib_embed: Option<std::sync::Arc<crate::library_meaning::Embed>> = if has_books {
            let now_models: Vec<(String, &str, Option<u64>)> = host.models().into_iter().map(|m| (m.id, m.state, m.size_mb)).collect();
            let loaded = now_models.iter().any(|m| m.0 == superapp_engine::meaning::ID && m.1 == "loaded");
            let ok = loaded || (web_turn::meaning_fits(&now_models, host.budget_mb(), host.reserve_mb) && {
                let l = host.load(superapp_engine::meaning::ID);
                l.ok && l.unloaded.is_empty()
            });
            ok.then(|| std::sync::Arc::new(move |t: &[String]| superapp_engine::meaning::embed(port, Some(superapp_engine::meaning::ID), t, std::time::Duration::from_secs(60))) as std::sync::Arc<crate::library_meaning::Embed>)
        } else { None };
        self.set_library_meaning(lib_embed);
        let r = self.answer_with_tools(
            &mut |body, on| stream::post(port, body, &cancel, on),
            &model,
            &msgs,
            text,
            max_tokens,
            &cancel,
            &mut |e| {
                if let ChatEvent::Tool { phase, note } = &e {
                    if phase == "done" { tool_texts.push(format!("{} {}", note.input, note.output)); }
                }
                // T2: in step 1 the brain's words are its work (shown under its line), not the reply
                match e {
                    ChatEvent::Token { text } if writer.is_some() => emit(ChatEvent::Work { text, all: false }),
                    ChatEvent::Replace { text } if writer.is_some() => emit(ChatEvent::Work { text, all: true }),
                    e => emit(e),
                }
            },
        );
        match r {
            Ok(mut a) => {
                // L-U3 (AI1): code reads the answer against the corrections given; a repeated mistake goes back once
                if !fixes.is_empty() && a.finish != "stopped_by_you" && !cancel.load(Ordering::SeqCst) {
                    let mut rewrite = |fix: String| {
                        let mut again = msgs.clone();
                        again.push(Msg { role: "assistant".into(), content: a.text.clone() });
                        again.push(Msg { role: "user".into(), content: fix });
                        stream::chat(port, &model, &again, max_tokens, &cancel, &mut |_| {}).ok().map(|f| superapp_engine::agent::text_calls(&f.text).0)
                    };
                    let mut text_now = a.text.clone();
                    let ev = self.check_corrections(&fixes, &mut text_now, &tool_texts, &mut rewrite);
                    if text_now != a.text {
                        a.text = text_now.clone();
                        emit(if writer.is_some() { ChatEvent::Work { text: text_now, all: true } } else { ChatEvent::Replace { text: text_now } });
                    }
                    if let Some(e) = ev { emit(e); }
                }
                // T2 step 2: Jais writes the reply from the brain's work; code checks every number
                let mut answered_by = model.clone();
                if let Some(w) = writer.as_ref() {
                    if a.finish == "stopped_by_you" || cancel.load(Ordering::SeqCst) {
                        // stopped while the brain worked: what it had is the answer
                        a.text = superapp_engine::two_step::shown_work(&a.text);
                        emit(ChatEvent::Work { text: String::new(), all: true });
                        emit(ChatEvent::Replace { text: a.text.clone() });
                    } else {
                        let loaded = self.load_writer(host, desk, w, emit);
                        let (reply, state, finish) = self.write_reply(port, w, &job, text, &a.text, loaded, max_tokens, &cancel, emit);
                        // the meta line names who wrote what Ali reads: Jais, or the brain when its own answer is shown
                        if state == "ok" || state == "fixed" { answered_by = w.clone(); }
                        if let Some(ms) = loaded { load_ms = ms; }
                        a.text = reply;
                        a.finish = finish;
                        emit(ChatEvent::Writer { state: state.into() });
                    }
                }
                // Ali's own words are kept exactly as typed; a stopped answer is kept as far as it got.
                let mut h = self.history.lock().unwrap();
                h.push(Msg {
                    role: "user".into(),
                    content: text.to_string(),
                });
                h.push(Msg {
                    role: "assistant".into(),
                    content: a.text.clone(),
                });
                drop(h);
                desk.log(
                    "answered",
                    &answered_by,
                    format!(
                        "job:{job} why:{} first_ms:{} load_ms:{load_ms}",
                        plan.why,
                        a.first_ms.map_or("-".into(), |v| v.to_string())
                    ),
                );
                if let Some(texts) = &checked_texts {
                    // S4: code looks for every number of the answer in the sources (Ali's own words and the date count as known)
                    let today = self.today.lock().unwrap().clone().unwrap_or_default();
                    let clock = self.clock.lock().unwrap().clone().unwrap_or_default();
                    // R4 B2: ✓✓ only when 2+ different sites hold the number (the same site in two countries counts once)
                    let urls: Vec<(usize, String)> = checked_urls
                        .iter()
                        .cloned()
                        .enumerate()
                        .map(|(i, u)| (i + 1, u))
                        .collect();
                    // C1 (Claude's own check): a page copied from another is the same voice, so it doesn't add a ✓
                    let pages: Vec<(usize, String, String)> = urls
                        .iter()
                        .map(|(n, u)| {
                            (
                                *n,
                                u.clone(),
                                texts
                                    .iter()
                                    .find(|t| t.0 == *n)
                                    .map(|t| t.1.clone())
                                    .unwrap_or_default(),
                            )
                        })
                        .collect();
                    let numbers: Vec<CheckedNum> =
                        research::check_numbers(&a.text, texts, &[text, &today, &clock])
                            .into_iter()
                            .map(|n| CheckedNum {
                                sites: superapp_engine::crosscheck::independent_sites(
                                    &n.sources, &pages,
                                ),
                                shown: n.shown,
                                sources: n.sources,
                            })
                            .collect();
                    // R4 B5: every sentence that cites [n] is checked against page n
                    let cites: Vec<CheckedCite> = superapp_engine::trust::check_cites(
                        &a.text,
                        texts,
                        &[text, &today, &clock],
                    )
                    .into_iter()
                    .map(CheckedCite::from)
                    .collect();
                    let copies = superapp_engine::crosscheck::copies(&pages);
                    if !numbers.is_empty() || !cites.is_empty() || !copies.is_empty() {
                        emit(ChatEvent::Checked {
                            numbers,
                            cites,
                            copies,
                        });
                    }
                }
                // K-U3: a skill written in the answer, checked by code; only Ali's tap saves it
                if let Some(made) = superapp_engine::skills::created_in(&a.text) {
                    if let Ok(sk) = superapp_engine::skills::parse(&made) {
                        emit(ChatEvent::SkillMade {
                            name: sk.name,
                            description: sk.description,
                            text: made,
                        });
                    }
                }
                emit(ChatEvent::Done {
                    model: answered_by,
                    finish: a.finish,
                    first_ms: a.first_ms,
                    total_ms: a.total_ms,
                    load_ms,
                });
            }
            Err(e) => {
                let (code, detail) = match e {
                    ChatError::Engine(d) => ("engine", d),
                    ChatError::InStream(d) => ("in_stream", d),
                };
                desk.log("answer_failed", &model, format!("{code}: {detail}"));
                emit(ChatEvent::Error {
                    code: code.into(),
                    detail,
                });
            }
        }
    }
}

/// When the model's plan can't be read (or the card was shown by code alone): a plain search of
/// Ali's own words, deep only if he asked for it.
fn fallback_plan(text: &str) -> Plan {
    Plan {
        understood: String::new(),
        route: Route::Search,
        queries: vec![web_turn::words_of(text)],
        place: None,
        from: None,
        to: None,
        names: vec![],
        depth: if research::asks_deep(text) {
            research::Depth::Deep
        } else {
            research::Depth::Balanced
        },
        money: None,
    }
}
