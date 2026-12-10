//! Saved chats: every chat is one JSON file on Ali's laptop (`<app data>/chats/<id>.json`).
//! Nothing leaves the computer. Ali's own words are saved exactly as typed.
//! - Saving writes `<id>.json.tmp` and then renames it over the old file, so a crash mid-save never
//!   leaves a half-written chat.
//! - A file that cannot be read is skipped in the list and kept as it is (never deleted or overwritten).
//! - "Delete" moves the file into `chats/trash/` (a backup), it does not erase it.
//! - Chat ids are made by code from digits and letters only; any other id is refused (no `..\` paths).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use superapp_engine::jobs::clean;

/// T2 step 1: which big brain worked it out, how long its switch took, and its work.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct SavedThink {
    pub model: String,
    #[serde(default)]
    pub load_ms: u64,
    #[serde(default)]
    pub text: String,
}

/// One question and its answer, with what the screen shows under it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct SavedTurn {
    pub user: String,
    pub answer: String,
    #[serde(default)]
    pub thinking: String,
    #[serde(default)]
    pub job: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub finish: String,
    #[serde(default)]
    pub first_ms: Option<u64>,
    #[serde(default)]
    pub total_ms: u64,
    #[serde(default)]
    pub load_ms: u64,
    /// R-U3: the big brain offered for "Answer with the big brain instead" (None = it answered, or a tool did).
    #[serde(default)]
    pub other: Option<String>,
    /// T2: step 1 of a two-step answer (the big brain worked it out, then Jais wrote the reply).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub think: Option<SavedThink>,
    /// T2: code's number check of Jais's reply: ok | fixed | brain | load ("" = one step).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub writer: String,
    /// The calculator or calendar asked instead of guessing: (code, detail).
    #[serde(default)]
    pub ask: Option<(String, String)>,
    /// The web search behind this answer, if any: the exact words sent, when, and the sources.
    #[serde(default)]
    pub web: Option<SavedWeb>,
    /// The Money card (U1) or the money question asked back (U5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub money: Option<crate::money_turn::MoneyCard>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub money_ask: Option<crate::money_turn::MoneyAsk>,
    /// The Hijri / holiday / working-days card (Ali's OK 2026-12-05).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<crate::date_turn::DateCard>,
    /// The skill steps of this answer (K-U2): read, file, scripts_wait.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<SkillStep>,
    /// A skill written in this answer by the skill creator (K-U3): name, description, SKILL.md text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill_made: Option<(String, String, String)>,
    /// The tools the AI used in this answer (maths, remember, recall), and code's number check.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<crate::tool_box::ToolNote>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_check: Option<crate::tool_box::ToolCheck>,
    /// DS2c: the assistant this answer used ("Using: …").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub using: Option<UsingChip>,
    /// DOC-U5: the files and folders Ali gave with this message (chips; paths stay on this laptop).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<crate::attach::AttachView>,
    /// TR-U2: recordings sent with this message, written out (their exact text, shown above the answer).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heard: Vec<crate::transcriber_desk::Heard>,
    /// L-U3: Ali's corrections this answer used ([id, question]); `corrections_fixed`: rewritten once by code's check.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub corrections: Vec<(u64, String)>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub corrections_fixed: bool,
    /// LIB-U1: the library this answer read ("📚 Using …").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library: Option<crate::library_desk::LibUse>,
    /// LIB-U2–U6: the answer's 📖 citations as code checked them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citations: Option<crate::library_desk::Citations>,
}

/// DS2c: "Using: Crane quotes · Gulf clients" above an answer.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct UsingChip {
    pub id: String,
    pub name: String,
    pub theme: String,
    /// auto (code picked it) | chosen (Ali's Change) | asked (Ali picked when two fitted)
    pub how: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct SkillStep {
    pub step: String,
    pub name: String,
    #[serde(default)]
    pub detail: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct SavedWeb {
    pub query: String,
    #[serde(default)]
    pub at: String,
    #[serde(default)]
    pub sources: Vec<crate::web_turn::Source>,
    /// Why it could not run (offline, blocked…), if it failed.
    #[serde(default)]
    pub failed: Option<String>,
    /// What the model understood Ali wants (S1).
    #[serde(default)]
    pub understood: String,
    /// R2 depth of this search (speed | balanced | deep): a reopened Deep answer shows as a report (U1).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub depth: String,
    /// The steps as they happened: (kind, detail), e.g. ("search", "سعر الدولار اليوم").
    #[serde(default)]
    pub steps: Vec<(String, String)>,
    /// Numbers in the answer and the sources that hold them (S4).
    #[serde(default)]
    pub checked: Vec<CheckedNum>,
    /// Sentences that cite sources, checked by code (R4 B5).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cites: Vec<CheckedCite>,
    /// C1 (U9): pages copied from another, as (copy, original).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copies: Vec<(usize, usize)>,
    /// Sources taken from the copies saved on this laptop (R6), if any.
    #[serde(default)]
    pub saved: Option<SavedFrom>,
}

/// How much of a web answer came from the saved copies (R6). `oldest`: unix seconds.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct SavedFrom {
    pub from_saved: usize,
    pub fetched: usize,
    pub oldest: u64,
    pub stale: bool,
}

/// A number from the answer and the sources ([1] = 1) whose text holds it. Empty = couldn't confirm.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct CheckedNum {
    pub shown: String,
    pub sources: Vec<usize>,
    /// R4 B2: how many different sites hold it ("✓✓" from 2). Old saved chats have 0 here.
    #[serde(default)]
    pub sites: usize,
}

/// R4 B5: one sentence of the answer that cites sources, checked against them by code.
/// state: "ok" | "unknown_source" | "number_missing" | "words_missing" | "unchecked".
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CheckedCite {
    pub sentence: String,
    pub cited: Vec<usize>,
    pub state: String,
    /// number_missing: the number as the answer wrote it; other_thing: "number|model";
    /// qualifier_dropped: "number|up_to|about|from".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
}

impl From<superapp_engine::trust::CiteCheck> for CheckedCite {
    fn from(c: superapp_engine::trust::CiteCheck) -> Self {
        use superapp_engine::trust::CiteState as S;
        let (state, detail) = match c.state {
            S::Ok => ("ok", String::new()),
            S::UnknownSource => ("unknown_source", String::new()),
            S::NumberMissing(n) => ("number_missing", n),
            S::WordsMissing => ("words_missing", String::new()),
            S::Unchecked => ("unchecked", String::new()),
            // C2: "number|model" ; C3: "number|up_to" (the page's kind)
            S::OtherThing(n, m) => ("other_thing", format!("{n}|{m}")),
            S::QualifierDropped(n, q) => ("qualifier_dropped", format!("{n}|{}", q.code())),
        };
        CheckedCite {
            sentence: c.sentence,
            cited: c.cited,
            state: state.into(),
            detail,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SavedChat {
    pub id: String,
    pub title: String,
    pub created_ms: u64,
    pub updated_ms: u64,
    pub turns: Vec<SavedTurn>,
    /// The project it belongs to (one of `PROJECTS`), "" = just a chat. Set by Ali or the Organizer.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub project: String,
}

/// The projects on the rail (docs/MAIN_SCREEN.md): a chat can be moved into one.
pub const PROJECTS: [&str; 5] = ["adrighem", "attune", "study", "life", "ai"];

/// Characters that show nothing: control characters and direction / zero-width marks.
fn invisible(c: char) -> bool {
    c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2066}'..='\u{2069}' | '\u{202a}'..='\u{202e}' | '\u{feff}')
}

/// A chat title as Ali gives it: one line, single spaces, at most TITLE_CHARS characters; None if empty.
/// Control characters go; a "word" that shows nothing at all goes too (found by the generator: a lone
/// control character between spaces left a double space).
pub fn clean_title(t: &str) -> Option<String> {
    let words: Vec<String> = t.split_whitespace()
        .map(|w| w.chars().filter(|c| !c.is_control()).collect::<String>())
        .filter(|w| w.chars().any(|c| !invisible(c)))
        .collect();
    let one: String = words.join(" ").chars().take(TITLE_CHARS).collect();
    let one = one.trim().to_string();
    (!one.is_empty()).then_some(one)
}

/// One row of the chat list.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ChatRow {
    pub id: String,
    pub title: String,
    pub updated_ms: u64,
    pub turns: usize,
    pub project: String,
}

/// One question that used a skill (SK-U5 "Used in").
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SkillUse {
    pub chat: String,
    pub title: String,
    pub updated_ms: u64,
    pub turn: usize,
    pub question: String,
}

pub const TITLE_CHARS: usize = 60;

/// The title: Ali's first message on one line, cut at 60 characters (with "…" if cut).
pub fn title_of(first: &str) -> String {
    let one_line = first.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= TITLE_CHARS {
        return one_line;
    }
    let cut: String = one_line.chars().take(TITLE_CHARS).collect();
    format!("{}…", cut.trim_end())
}

/// Ids are made by code: only a–z, 0–9 and "-", 1 to 40 long.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 40
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub struct ChatStore {
    dir: PathBuf,
    counter: std::sync::atomic::AtomicU64,
}

#[derive(Debug, PartialEq)]
pub enum StoreError {
    BadId,
    /// An answer is still being written; open another chat after it finishes (or Stop).
    Busy,
    NotFound,
    Unreadable(String),
    Disk(String),
}

impl ChatStore {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            counter: std::sync::atomic::AtomicU64::new(0),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// A new id: the time in ms and a counter, so two chats made in the same ms still differ. The counter is
    /// shared by every store in the app (the window, the phone and the ask box each have their own store on the
    /// same folder: one counter each gave two new chats the same id, and the second overwrote the first), and an id
    /// whose file is already there is never given out.
    pub fn new_id(&self) -> String {
        static SHARED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        loop {
            self.counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let n = SHARED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let id = format!("c{}-{n}", now_ms());
            if !self.path(&id).map(|p| p.exists()).unwrap_or(false) {
                return id;
            }
        }
    }

    fn path(&self, id: &str) -> Result<PathBuf, StoreError> {
        if !valid_id(id) {
            return Err(StoreError::BadId);
        }
        Ok(self.dir.join(format!("{id}.json")))
    }

    pub fn save(&self, chat: &SavedChat) -> Result<(), StoreError> {
        let path = self.path(&chat.id)?;
        std::fs::create_dir_all(&self.dir).map_err(|e| StoreError::Disk(e.to_string()))?;
        let tmp = self.dir.join(format!("{}.json.tmp", chat.id));
        let body = serde_json::to_vec_pretty(chat).map_err(|e| StoreError::Disk(e.to_string()))?;
        std::fs::write(&tmp, body).map_err(|e| StoreError::Disk(e.to_string()))?;
        std::fs::rename(&tmp, &path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            StoreError::Disk(e.to_string())
        })
    }

    pub fn load(&self, id: &str) -> Result<SavedChat, StoreError> {
        let path = self.path(id)?;
        let body = std::fs::read(&path).map_err(|_| StoreError::NotFound)?;
        let chat: SavedChat =
            serde_json::from_slice(&body).map_err(|e| StoreError::Unreadable(e.to_string()))?;
        if chat.id != id {
            return Err(StoreError::Unreadable(
                "id does not match the file name".into(),
            ));
        }
        Ok(chat)
    }

    /// Every readable chat, newest first. Unreadable files are skipped (and left untouched).
    pub fn list(&self) -> Vec<ChatRow> {
        let mut rows: Vec<ChatRow> = self
            .all()
            .into_iter()
            .map(|c| ChatRow {
                id: c.id,
                title: c.title,
                updated_ms: c.updated_ms,
                turns: c.turns.len(),
                project: c.project,
            })
            .collect();
        rows.sort_by(|a, b| {
            b.updated_ms
                .cmp(&a.updated_ms)
                .then_with(|| b.id.cmp(&a.id))
        });
        rows
    }

    fn all(&self) -> Vec<SavedChat> {
        let Ok(rd) = std::fs::read_dir(&self.dir) else {
            return vec![];
        };
        rd.flatten()
            .filter_map(|e| {
                e.file_name()
                    .to_str()
                    .and_then(|n| n.strip_suffix(".json"))
                    .map(str::to_string)
            })
            .filter_map(|id| self.load(&id).ok())
            .collect()
    }

    /// SK-U5 "Used in": every question in which the AI read skill `name` (newest first): the chat, its
    /// title and Ali's own words. Code reads the saved chats; nothing is guessed.
    pub fn skill_uses(&self, name: &str) -> Vec<SkillUse> {
        let mut out: Vec<SkillUse> = self.all().into_iter().flat_map(|c| {
            let (id, title, ms) = (c.id.clone(), c.title.clone(), c.updated_ms);
            c.turns.into_iter().enumerate().filter(|(_, t)| t.skills.iter().any(|k| k.step == "read" && k.name == name))
                .map(move |(i, t)| SkillUse { chat: id.clone(), title: title.clone(), updated_ms: ms, turn: i, question: t.user.chars().take(120).collect() })
        }).collect();
        out.sort_by(|a, b| b.updated_ms.cmp(&a.updated_ms).then_with(|| b.chat.cmp(&a.chat)).then_with(|| b.turn.cmp(&a.turn)));
        out
    }

    /// Search titles and every message. Arabic spelling variants match (أ/ا/إ, ة/ه, ى/ي, marks,
    /// Eastern digits), and every word of the query must appear. Newest first.
    pub fn search(&self, query: &str) -> Vec<ChatRow> {
        let words: Vec<String> = clean(query)
            .split_whitespace()
            .map(str::to_string)
            .collect();
        if words.is_empty() {
            return self.list();
        }
        let mut hits: Vec<ChatRow> = self
            .all()
            .into_iter()
            .filter(|c| {
                let mut hay = clean(&c.title);
                for t in &c.turns {
                    hay.push(' ');
                    hay.push_str(&clean(&t.user));
                    hay.push(' ');
                    hay.push_str(&clean(&t.answer));
                }
                words.iter().all(|w| hay.contains(w.as_str()))
            })
            .map(|c| ChatRow {
                id: c.id,
                title: c.title,
                updated_ms: c.updated_ms,
                turns: c.turns.len(),
                project: c.project,
            })
            .collect();
        hits.sort_by(|a, b| {
            b.updated_ms
                .cmp(&a.updated_ms)
                .then_with(|| b.id.cmp(&a.id))
        });
        hits
    }

    /// Move a chat to `chats/trash/` (kept as a backup). The screen asks Ali before calling this.
    pub fn trash(&self, id: &str) -> Result<(), StoreError> {
        let path = self.path(id)?;
        if !path.exists() {
            return Err(StoreError::NotFound);
        }
        let bin = self.dir.join("trash");
        std::fs::create_dir_all(&bin).map_err(|e| StoreError::Disk(e.to_string()))?;
        let mut dest = bin.join(format!("{id}.json"));
        let mut k = 1;
        while dest.exists() {
            dest = bin.join(format!("{id}-{k}.json"));
            k += 1;
        }
        std::fs::rename(&path, &dest).map_err(|e| StoreError::Disk(e.to_string()))
    }
}
