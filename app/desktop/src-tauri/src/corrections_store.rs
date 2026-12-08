//! L (Ali's OK L-U1–L-U5, 2026-12-06): learning from Ali's corrections (FULL_PLAN §6 "Corrections → examples").
//! "Correct this" under an answer → Ali writes the right answer → saved here, on this laptop only (in the backups).
//!
//! The AI does the work, code checks the exact things (AI1):
//! - `relevant` (code) picks the corrections whose question fits the new one (same words after Arabic/English
//!   folding, singular/plural); only switched-on ones, at most 3. They are given to the AI as examples;
//! - `verdict` (code) reads the answer: a number from Ali's right answer is there → **used** ("📘 Used 1 of your
//!   corrections"); a number only the old wrong answer had is there, and none of the right ones → **contradicts**:
//!   the AI is told once and rewrites before Ali sees it;
//! - L-U4: every correction is also a test (`recheck`): its question is asked again after an update and the
//!   same verdict decides pass / fail. The Corrections screen shows the result.
//!
//! Exact parts: one JSON file written to `.tmp` then renamed (previous copy `.bak`); delete → trash (Undo);
//! text that looks like a password, key or card number is refused (never stored); the same question with the
//! same right answer is kept once.

use crate::assistants_store::{singular, word_fits, words};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use superapp_engine::research::numbers;

pub const MAX_TEXT: usize = 2000;
pub const MAX_ITEMS: usize = 2000;
pub const GIVE_AT_MOST: usize = 3;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct Correction {
    pub id: u64,
    /// Ali's question, exactly as he typed it.
    pub question: String,
    /// The answer that was wrong (kept short: what the app said).
    pub wrong: String,
    /// Ali's right answer, exactly as he wrote it.
    pub right: String,
    pub on: bool,
    pub created_ms: u64,
    pub updated_ms: u64,
    /// How many answers used it (code-checked).
    #[serde(default)]
    pub used: u32,
    #[serde(default)]
    pub last_used_ms: u64,
    /// L-U4: the last re-check: "" (not yet) | pass | fail | no_answer, and when.
    #[serde(default)]
    pub check: String,
    #[serde(default)]
    pub check_ms: u64,
    /// The answer the re-check got (shown when it failed).
    #[serde(default)]
    pub check_answer: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct CorrectionsFile {
    pub version: u32,
    pub next_id: u64,
    pub items: Vec<Correction>,
    pub trash: Vec<Correction>,
    /// L-U4: the app version + models the corrections were last re-checked with ("" = never).
    #[serde(default)]
    pub checked_with: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CorrError { Empty, TooLong(usize), Secret(&'static str), Full, NotFound, Same, Unreadable(String), Disk(String) }

impl CorrError {
    pub fn code(&self) -> String {
        match self {
            CorrError::Empty => "empty".into(),
            CorrError::TooLong(_) => "long".into(),
            CorrError::Secret(k) => format!("secret:{k}"),
            CorrError::Full => "full".into(),
            CorrError::NotFound => "not_found".into(),
            CorrError::Same => "same".into(),
            CorrError::Unreadable(_) | CorrError::Disk(_) => "disk".into(),
        }
    }
}

/// What code read in an answer about one correction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict { Used, Contradicts, Unclear }

const SMALL: &[&str] = &["is", "are", "was", "be", "what", "whats", "how", "much", "many", "which", "who", "when", "where", "why", "do", "does", "did",
    "can", "could", "you", "me", "i", "it", "its", "this", "that", "with", "from", "at", "by", "as", "please", "tell", "give", "about", "per",
    "ايه", "اي", "كام", "كم", "هو", "هي", "في", "من", "على", "عن", "الى", "الي", "ما", "ماذا", "هل", "انا", "انت", "لو", "يا", "ده", "دي", "بتاع", "بتاعه"];

/// The words that carry meaning (small question words dropped), English singular.
pub fn key_words(text: &str) -> Vec<String> {
    let mut out: Vec<String> = words(text).into_iter().filter(|w| !SMALL.contains(&w.as_str()) && !(w.chars().count() == 1 && !w.chars().all(|c| c.is_ascii_digit()))).map(|w| singular(&w).to_string()).collect();
    out.dedup();
    out
}

/// How well a saved question fits a new message: how many of the saved question's key words the message has.
pub fn fit(saved_q: &str, msg: &[String]) -> usize {
    let mut k = key_words(saved_q);
    k.sort();
    k.dedup();
    k.iter().filter(|p| msg.iter().any(|w| word_fits(w, p))).count()
}

/// Corrections for this message (and the one before it, for a follow-up like "and for 3 days?"):
/// switched on, at least 2 key words in common (or all of a short question's), best first, newest on a tie.
pub fn relevant<'a>(items: &'a [Correction], text: &str, before: Option<&str>) -> Vec<&'a Correction> {
    let mut msg = key_words(text);
    if let Some(b) = before { msg.extend(key_words(b)); }
    // the model Ali names now (or, if he names none, the one before): "LTM 1300" is not "LTM 1100"
    let named = if models(text).is_empty() { before.map(models).unwrap_or_default() } else { models(text) };
    let mut scored: Vec<(usize, &Correction)> = items.iter().filter(|c| c.on).filter(|c| !other_model(&c.question, &named)).filter_map(|c| {
        let need = key_words(&c.question).len().clamp(1, 2);
        let f = fit(&c.question, &msg);
        (f >= need).then_some((f, c))
    }).collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.updated_ms.cmp(&a.1.updated_ms)));
    scored.into_iter().take(GIVE_AT_MOST).map(|(_, c)| c).collect()
}

/// Model names in a text: a word followed by a number of 3+ digits ("ltm 1100", "gmk 5250", "qy 50" is too
/// short to tell), as (word, number) after folding (Arabic/Eastern digits → 0-9).
pub fn models(text: &str) -> Vec<(String, String)> {
    let w = words(text);
    w.windows(2).filter(|p| p[0].chars().all(char::is_alphabetic) && p[1].len() >= 3 && p[1].chars().all(|c| c.is_ascii_digit()))
        .map(|p| (p[0].clone(), p[1].clone())).collect()
}

/// The correction is about another model of the same series: same word, other number, and not its own.
fn other_model(question: &str, named: &[(String, String)]) -> bool {
    let mine = models(question);
    if mine.is_empty() || named.is_empty() { return false; }
    let same_series = named.iter().any(|(w, n)| mine.iter().any(|(mw, mn)| mw == w && mn != n));
    let same_model = named.iter().any(|m| mine.contains(m));
    same_series && !same_model
}

/// What the AI reads (the corrections Ali made before, as examples that win over its own idea).
pub fn note(list: &[&Correction]) -> Option<String> {
    if list.is_empty() { return None; }
    let mut s = String::from("Ali corrected you before on questions like this one. His correction is right; use it when it applies (and say so briefly), never the old wrong answer:\n");
    for c in list {
        s.push_str(&format!("- Question: {}\n  Wrong answer given: {}\n  Ali's right answer: {}\n", one_line(&c.question, 300), one_line(&c.wrong, 300), one_line(&c.right, 600)));
    }
    Some(s)
}

fn one_line(s: &str, n: usize) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(n).collect() }

fn plains(t: &str) -> Vec<String> { numbers(t).into_iter().map(|n| n.plain).collect() }

/// Code's reading of an answer (plus the tools' inputs, e.g. the maths "3*850.5") against one correction.
/// The numbers that tell: the right answer's numbers the question didn't already have; the wrong answer's
/// numbers that the right one doesn't have.
pub fn verdict(c: &Correction, answer: &str, tool_texts: &[String]) -> Verdict {
    let q = plains(&c.question);
    let right: Vec<String> = plains(&c.right).into_iter().filter(|n| !q.contains(n)).collect();
    let wrong: Vec<String> = plains(&c.wrong).into_iter().filter(|n| !right.contains(n) && !q.contains(n) && !plains(&c.right).contains(n)).collect();
    let mut seen = plains(answer);
    for t in tool_texts { seen.extend(plains(t)); }
    let has_right = right.iter().any(|n| seen.contains(n));
    let has_wrong = wrong.iter().any(|n| plains(answer).contains(n));
    if has_right { return Verdict::Used; }
    if has_wrong { return Verdict::Contradicts; }
    if right.is_empty() {
        // no numbers: Ali's own words (the ones not in the question) mostly there → used
        let rk = own_words(c);
        let ak = key_words(answer);
        if !rk.is_empty() && rk.iter().filter(|w| ak.iter().any(|a| word_fits(a, w))).count() * 2 >= rk.len() { return Verdict::Used; }
    }
    Verdict::Unclear
}

/// What goes back to the AI when its answer repeats a corrected mistake (once; it rewrites the whole answer).
pub fn fix_message(list: &[&Correction]) -> String {
    let mut s = String::from("Code check: your answer repeats a mistake Ali corrected before. Rewrite your whole answer using his correction (only the answer, no preamble):\n");
    for c in list { s.push_str(&format!("- Ali's right answer: {}\n", one_line(&c.right, 600))); }
    s
}

/// L-U4: asks one correction's question (with the corrections given) → (the answer, the tools' texts).
pub type Asker<'a> = dyn FnMut(&Correction, Option<String>) -> Option<(String, Vec<String>)> + 'a;

pub struct CorrectionStore { path: PathBuf }

impl CorrectionStore {
    pub fn new(path: PathBuf) -> Self { Self { path } }

    pub fn load(&self) -> Result<CorrectionsFile, CorrError> {
        match std::fs::read(&self.path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(CorrectionsFile { version: 1, next_id: 1, ..Default::default() }),
            Err(e) => Err(CorrError::Disk(e.to_string())),
            Ok(b) => {
                let m: CorrectionsFile = serde_json::from_slice(&b).map_err(|e| CorrError::Unreadable(e.to_string()))?;
                let mut ids: Vec<u64> = m.items.iter().chain(&m.trash).map(|f| f.id).collect();
                ids.sort_unstable();
                if ids.windows(2).any(|w| w[0] == w[1]) || ids.last().is_some_and(|&l| l >= m.next_id) {
                    return Err(CorrError::Unreadable("corrections file is not consistent".into()));
                }
                Ok(m)
            }
        }
    }

    fn save(&self, m: &CorrectionsFile) -> Result<(), CorrError> {
        let d = |e: std::io::Error| CorrError::Disk(e.to_string());
        if let Some(dir) = self.path.parent() { std::fs::create_dir_all(dir).map_err(d)?; }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(m).map_err(|e| CorrError::Disk(e.to_string()))?).map_err(d)?;
        if self.path.exists() { std::fs::copy(&self.path, self.path.with_extension("json.bak")).map_err(d)?; }
        std::fs::rename(&tmp, &self.path).map_err(|e| { let _ = std::fs::remove_file(&tmp); CorrError::Disk(e.to_string()) })
    }

    fn checked(text: &str, need: bool) -> Result<String, CorrError> {
        let t = text.trim();
        if t.is_empty() && need { return Err(CorrError::Empty); }
        let n = t.chars().count();
        if n > MAX_TEXT { return Err(CorrError::TooLong(n)); }
        if let Some(k) = crate::memory_store::secret_kind(t) { return Err(CorrError::Secret(k)); }
        Ok(t.to_string())
    }

    /// L-U1: "Save correction". The wrong answer is cut to its first 2,000 characters (it is the app's own text).
    pub fn add(&self, question: &str, wrong: &str, right: &str, now_ms: u64) -> Result<u64, CorrError> {
        let q = Self::checked(question, true)?;
        let r = Self::checked(right, true)?;
        let w: String = wrong.trim().chars().take(MAX_TEXT).collect();
        if let Some(k) = crate::memory_store::secret_kind(&w) { return Err(CorrError::Secret(k)); }
        let mut m = self.load()?;
        let same = |a: &str, b: &str| words(a) == words(b);
        if let Some(c) = m.items.iter().find(|c| same(&c.question, &q) && same(&c.right, &r)) { return Ok(c.id); }
        if m.items.len() >= MAX_ITEMS { return Err(CorrError::Full); }
        let id = m.next_id;
        m.next_id += 1;
        m.items.push(Correction { id, question: q, wrong: w, right: r, on: true, created_ms: now_ms, updated_ms: now_ms, ..Default::default() });
        self.save(&m)?;
        Ok(id)
    }

    /// L-U2 Edit: the question and the right answer (the re-check result is cleared: it was for the old text).
    pub fn edit(&self, id: u64, question: &str, right: &str, now_ms: u64) -> Result<(), CorrError> {
        let q = Self::checked(question, true)?;
        let r = Self::checked(right, true)?;
        let mut m = self.load()?;
        let c = m.items.iter_mut().find(|c| c.id == id).ok_or(CorrError::NotFound)?;
        c.question = q;
        c.right = r;
        c.updated_ms = now_ms;
        c.check.clear();
        c.check_answer.clear();
        self.save(&m)
    }

    pub fn set_on(&self, id: u64, on: bool) -> Result<(), CorrError> {
        let mut m = self.load()?;
        m.items.iter_mut().find(|c| c.id == id).ok_or(CorrError::NotFound)?.on = on;
        self.save(&m)
    }

    /// Delete → trash (Undo puts it back).
    pub fn delete(&self, id: u64) -> Result<(), CorrError> {
        let mut m = self.load()?;
        let i = m.items.iter().position(|c| c.id == id).ok_or(CorrError::NotFound)?;
        let c = m.items.remove(i);
        m.trash.push(c);
        if m.trash.len() > 200 { m.trash.remove(0); }
        self.save(&m)
    }

    pub fn restore(&self, id: u64) -> Result<(), CorrError> {
        let mut m = self.load()?;
        let i = m.trash.iter().position(|c| c.id == id).ok_or(CorrError::NotFound)?;
        let c = m.trash.remove(i);
        m.items.push(c);
        self.save(&m)
    }

    /// Newest first.
    pub fn list(&self) -> Vec<Correction> {
        let mut v = self.load().map(|m| m.items).unwrap_or_default();
        v.sort_by(|a, b| b.updated_ms.cmp(&a.updated_ms).then(b.id.cmp(&a.id)));
        v
    }

    /// An answer used these (code-checked): count them.
    pub fn mark_used(&self, ids: &[u64], now_ms: u64) {
        if ids.is_empty() { return; }
        let Ok(mut m) = self.load() else { return };
        for c in m.items.iter_mut().filter(|c| ids.contains(&c.id)) { c.used += 1; c.last_used_ms = now_ms; }
        let _ = self.save(&m);
    }

    /// L-U4: ask every switched-on correction's question again (`ask` answers it with the corrections given,
    /// as in a real chat) and keep pass / fail. `with` = app version + models, so the screen knows what it
    /// was checked with. → (passed, failed, no answer)
    pub fn recheck(&self, with: &str, now_ms: u64, ask: &mut Asker) -> Result<(usize, usize, usize), CorrError> {
        let m = self.load()?;
        let mut results: Vec<(u64, String, String)> = vec![];
        for c in m.items.iter().filter(|c| c.on) {
            let given = note(&relevant(&m.items, &c.question, None));
            let r = match ask(c, given) {
                None => ("no_answer".to_string(), String::new()),
                Some((a, tools)) => (if verdict(c, &a, &tools) == Verdict::Contradicts || (verdict(c, &a, &tools) == Verdict::Unclear && has_tell(c)) { "fail" } else { "pass" }.to_string(), a.chars().take(600).collect()),
            };
            results.push((c.id, r.0, r.1));
        }
        let mut m = self.load()?; // re-read: Ali may have edited meanwhile
        let (mut pass, mut fail, mut none) = (0, 0, 0);
        for (id, v, a) in results {
            match v.as_str() { "pass" => pass += 1, "fail" => fail += 1, _ => none += 1 }
            if let Some(c) = m.items.iter_mut().find(|c| c.id == id) { c.check = v; c.check_ms = now_ms; c.check_answer = a; }
        }
        m.checked_with = with.to_string();
        self.save(&m)?;
        Ok((pass, fail, none))
    }

    /// Nothing could be asked (the chat was busy): the next quiet moment tries again.
    pub fn clear_checked_with(&self) -> Result<(), CorrError> {
        let mut m = self.load()?;
        m.checked_with.clear();
        self.save(&m)
    }

    pub fn checked_with(&self) -> String { self.load().map(|m| m.checked_with).unwrap_or_default() }
}

/// A correction code can test: its right answer has a number (or words) code can look for.
fn has_tell(c: &Correction) -> bool {
    let q = plains(&c.question);
    plains(&c.right).iter().any(|n| !q.contains(n)) || !own_words(c).is_empty()
}

/// Ali's own words in his right answer (not in the question, 3+ letters): what a no-number answer must hold.
fn own_words(c: &Correction) -> Vec<String> {
    let qk = key_words(&c.question);
    key_words(&c.right).into_iter().filter(|w| !qk.contains(w) && w.chars().count() >= 3).collect()
}
