//! The router's manager (PLAN Phase 1 "Router + model team", AI1: the AI understands, code checks).
//! Code's job finder (`jobs::detect`) answers in under a millisecond and says when it is not sure
//! (weak or mixed signs). Only then the model that is ALREADY loaded is asked for one word: which job.
//! It is never loaded just for this (a switch costs ~10 s). Code accepts only one of the known job
//! names, said once; anything else (two names, a cut-off word, a slow answer) keeps code's own guess.

use crate::choose::Job;
use crate::jobs::Detected;
use crate::stream::Msg;

/// Longest the manager may take before code's guess is used (the answer must not wait on it).
pub const WAIT_MS: u64 = 4_000;
/// Enough for one word, plus a little room for a model that opens with a short phrase.
pub const MAX_TOKENS: u32 = 24;

/// The jobs the manager may choose. Second opinion is only ever chosen by Ali's own words.
const CHOICES: [(Job, &str); 5] = [
    (Job::General, "General"),
    (Job::EgyptianArabic, "EgyptianArabic"),
    (Job::Coding, "Coding"),
    (Job::Search, "Search"),
    (Job::Photos, "Photos"),
];

/// What the loaded model is given: the rules and Ali's message as he typed it (cut at 1,500 characters).
pub fn messages(text: &str) -> Vec<Msg> {
    let cut: String = text.chars().take(1500).collect();
    vec![
        Msg {
            role: "system".into(),
            content: "Sort the user's message into exactly one job and answer with its name only:\n\
                      General: any everyday question, maths, writing, advice, formal Arabic or English.\n\
                      EgyptianArabic: the message is written in Egyptian colloquial Arabic (عامية مصرية) or Franco-Arabic, so the reply should be Egyptian.\n\
                      Coding: programming, code, scripts, formulas in a programming language.\n\
                      Search: find something in the user's OWN files, notes or documents.\n\
                      Photos: about a photo or picture.\n\
                      Answer with one of: General, EgyptianArabic, Coding, Search, Photos."
                .into(),
        },
        Msg { role: "user".into(), content: cut },
    ]
}

/// Lower-case letters only, so "Egyptian Arabic", "egyptian_arabic" and "**EgyptianArabic**" are alike.
fn letters(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphabetic()).map(|c| c.to_ascii_lowercase()).collect()
}

/// The job in the model's answer, only if exactly one known name is in it (a "thinking" part is ignored).
pub fn parse(answer: &str) -> Option<Job> {
    // a model that writes its reasoning inline: only what comes after the last </think> counts
    let a = answer.rsplit("</think>").next().unwrap_or(answer);
    if a.contains("<think>") { return None; } // still thinking when it was cut off
    // whole words of letters; the two-word name ("Egyptian Arabic", "egyptian_arabic") is found in `joined`
    let words: Vec<String> = a.split(|c: char| !c.is_ascii_alphabetic()).map(letters).collect();
    let joined = letters(a);
    let mut found: Vec<Job> = Vec::new();
    for (job, name) in CHOICES {
        let n = name.to_ascii_lowercase();
        // whole word ("coding"), or the two-word Egyptian name anywhere ("egyptianarabic")
        let hit = words.contains(&n) || (job == Job::EgyptianArabic && joined.contains(&n));
        if hit && !found.contains(&job) { found.push(job); }
    }
    // "General" inside "EgyptianArabic" can't happen; "Arabic" alone is not a name
    (found.len() == 1).then(|| found[0])
}

/// The job used: code's when it is sure; else the manager's (if it gave one), else code's guess.
/// The second value says who decided, for "What the app decided".
pub fn decide(code: &Detected, manager: Option<Job>) -> (Job, &'static str) {
    if code.sure { return (code.job, "code"); }
    match manager {
        Some(j) => (j, "manager"),
        None => (code.job, "code_guess"),
    }
}
