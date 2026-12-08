//! The small ask box (Ali's Q1, OK S1–S9): questions asked from any program with Ctrl+Alt+Space.
//! It has its own chat desk, so the chat open in the main window is never touched (S5):
//! - the first question after the box opens starts a new saved chat, like any other chat;
//! - more questions while it stays open continue that chat;
//! - "Open in the app" opens that chat in the main window.
//!
//! The answer itself is the same as the window's (same models and checks): lib.rs passes `answer`, the same
//! `send_with` the window uses.

use std::sync::{Arc, Mutex};

use crate::chat::{ChatDesk, ChatEvent};

pub type Answer<'a> = &'a dyn Fn(&ChatDesk, &str, &mut dyn FnMut(ChatEvent));

pub struct AskBox {
    recipe: Arc<dyn Fn() -> ChatDesk + Send + Sync>,
    desk: Mutex<Option<ChatDesk>>,
    /// set when the box opens: the next question starts a new chat
    fresh: Mutex<bool>,
    /// one question at a time
    one: Mutex<()>,
}

impl AskBox {
    pub fn new(recipe: Arc<dyn Fn() -> ChatDesk + Send + Sync>) -> Self {
        AskBox { recipe, desk: Mutex::new(None), fresh: Mutex::new(true), one: Mutex::new(()) }
    }

    /// The box was opened (the shortcut was pressed): the next question is a new chat.
    pub fn opened(&self) {
        *self.fresh.lock().unwrap() = true;
    }

    /// Ask one question. Blocks until the answer is finished. Returns the chat it was saved in.
    pub fn ask(&self, text: &str, today: Option<String>, clock: Option<String>, answer: Answer, emit: &mut dyn FnMut(ChatEvent)) -> Option<String> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let _one = self.one.lock().unwrap_or_else(|e| e.into_inner());
        let mut d = self.desk.lock().unwrap_or_else(|e| e.into_inner());
        {
            let mut fresh = self.fresh.lock().unwrap();
            if *fresh || d.is_none() {
                *d = Some((self.recipe)());
                *fresh = false;
            }
        }
        let desk = d.as_ref().expect("made above");
        desk.set_today(today);
        desk.set_clock(clock);
        answer(desk, text, emit);
        desk.current_id()
    }

    /// The chat the box is on (for "Open in the app"); None before the first question.
    pub fn chat_id(&self) -> Option<String> {
        self.desk.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|d| d.current_id())
    }
}
