//! T2 (Ali's pick, 2026-12-06): "the big brain thinks, but just Jais writes the answer in Arabic".
//! For an Egyptian Arabic question the big brain works it out first (with the tools, code checks),
//! then Jais writes the reply in Egyptian Arabic from the brain's work. Code then checks the numbers:
//! every number of the brain's result must be in Jais's reply, and Jais may not bring a number of its
//! own. On a mismatch Jais is told exactly which and writes it again (once); if it is still wrong, Ali
//! gets the brain's own answer, and the screen says so.

use crate::research::{numbers, plain};
use crate::stream::Msg;

/// The brain ends its work with this line, so code knows which numbers are the result.
pub const RESULT: &str = "RESULT:";

/// Who thinks for this question, when it is two steps. Only for an Egyptian Arabic question, only
/// when a different big brain is installed, and never when Ali picked a model himself (his pick wins).
pub fn thinker(job: &str, writer: &str, brain: Option<&str>, ali_pick: bool) -> Option<String> {
    let b = brain?.trim();
    (job == "EgyptianArabic" && !ali_pick && !b.is_empty() && b != writer.trim()).then(|| b.to_string())
}

/// Added to the brain's instructions in step 1.
pub fn brain_note() -> String {
    format!(
        "Another model will write Ali's reply in Egyptian Arabic from your work, so: work the question out fully and correctly \
         (use the tools for sums), keep it short, and end with one line that starts with \"{RESULT}\" and gives the final facts \
         and numbers, each number written with digits exactly once."
    )
}

/// The brain's work without its RESULT line marker (as Ali sees it under step 1).
/// Hidden anywhere in a line (found by the screen's generator: a marker in the middle of a line showed).
pub fn shown_work(work: &str) -> String {
    let line = |l: &str| {
        let parts: Vec<&str> = l.split(RESULT).collect();
        let mut out = parts[0].trim_end().to_string();
        for p in &parts[1..] {
            let p = p.trim_start();
            if !out.trim().is_empty() && !p.is_empty() { out.push(' '); }
            out.push_str(p);
        }
        if out.trim().is_empty() { String::new() } else if parts[0].trim().is_empty() { out.trim_start().to_string() } else { out }
    };
    work.lines().map(line).collect::<Vec<_>>().join("\n").trim().to_string()
}

/// The result part of the brain's work: after the last RESULT line, else its last non-empty line.
pub fn result_part(work: &str) -> String {
    if let Some(i) = work.rfind(RESULT) {
        return work[i + RESULT.len()..].trim().to_string();
    }
    work.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string()
}

/// Step 2: what Jais is given. Ali's question as he typed it, the brain's work, and the rules.
pub fn writer_messages(today: Option<&str>, history: &[Msg], question: &str, work: &str) -> Vec<Msg> {
    let mut sys = String::from(
        "You write Ali's reply in Egyptian Arabic (عامية مصرية), warm and clear. The thinking is already done: use the work \
         below as the only source of facts. Keep every number exactly as it is there, written with digits; never round, \
         change or add a number. Don't show the working or mention another model.",
    );
    if let Some(d) = today.filter(|d| !d.trim().is_empty()) {
        sys.push_str(&format!(" Today is {d}."));
    }
    let mut out = vec![Msg { role: "system".into(), content: sys }];
    out.extend(history.iter().cloned());
    out.push(Msg { role: "user".into(), content: format!("{question}\n\n--- The work (from the big brain) ---\n{}", work.trim()) });
    out
}

/// Code's check of Jais's reply.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Check {
    /// Numbers of the brain's result that the reply lost (as the brain wrote them).
    pub missing: Vec<String>,
    /// Numbers in the reply that are nowhere in the work or the question (as the reply wrote them).
    pub new: Vec<String>,
}
impl Check {
    pub fn ok(&self) -> bool { self.missing.is_empty() && self.new.is_empty() }
}

/// Plain forms of every number in a text, plus the parts of real dates ("2026-12-06" or "6/12/2026"
/// → 2026, 12, 06). Only dates: the pieces of a decimal ("726.45" → 45) are not numbers of their own
/// (found by the generator: a new "45" in the reply slipped through).
fn known(texts: &[&str]) -> Vec<String> {
    let digitish = |c: char| c.is_ascii_digit() || ('٠'..='٩').contains(&c) || ('۰'..='۹').contains(&c);
    let mut k: Vec<String> = texts.iter().flat_map(|t| numbers(t)).map(|n| n.plain).collect();
    for t in texts {
        for tok in t.split(|c: char| !(digitish(c) || c == '-' || c == '/')) {
            let parts: Vec<&str> = tok.split(['-', '/']).collect();
            if parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(digitish)) {
                k.extend(parts.iter().map(|p| plain(p)));
            }
        }
    }
    k
}

pub fn check(question: &str, work: &str, reply: &str) -> Check {
    let got: Vec<String> = numbers(reply).into_iter().map(|n| n.plain).collect();
    let mut c = Check::default();
    for n in numbers(&result_part(work)) {
        if !got.contains(&n.plain) && !c.missing.iter().any(|m| plain(m) == n.plain) { c.missing.push(n.shown); }
    }
    let k = known(&[question, work]);
    for n in numbers(reply) {
        if !k.contains(&n.plain) && !c.new.iter().any(|m| plain(m) == n.plain) { c.new.push(n.shown); }
    }
    c
}

/// What Jais is told when the check fails (exact, so it can fix it).
pub fn fix_message(c: &Check) -> String {
    let mut s = String::from("Code checked your reply against the work and found a number problem.");
    if !c.missing.is_empty() { s.push_str(&format!(" These numbers from the result are missing: {}.", c.missing.join(", "))); }
    if !c.new.is_empty() { s.push_str(&format!(" These numbers are not in the work (changed, rounded or added): {}.", c.new.join(", "))); }
    s.push_str(" Write the whole reply again in Egyptian Arabic, with every number exactly as in the work.");
    s
}
