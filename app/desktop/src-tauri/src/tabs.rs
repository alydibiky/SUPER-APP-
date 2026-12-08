//! TR-U5 / TR-U10 tabs (Ali's OK 2026-12-07): Summary, To do, Decisions and Translate for a recording or a chat.
//! The AI writes them (Ali's rule AI1); code checks the exact things before Ali sees them:
//! - every [time] the AI cites must be a real moment of this recording / chat (so ▶ on it plays the right place);
//! - Translate keeps every line, in order, with its own time (nothing dropped, nothing invented);
//! a mismatch goes back to the AI once with what is wrong; what is still wrong is marked ⚠, never hidden.
//! Long sources are cut into parts that fit the model; each part is written, then the Summary is joined once more.
use serde::{Deserialize, Serialize};

/// One line of the source as the AI sees it: "[0:13] Hany: text" (a chat: "[2026-12-07 10:02] Hany: text").
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Src {
    pub at: String,
    pub who: String,
    pub text: String,
}

/// The parts the AI gets at once (characters; the answer and instructions need room too).
pub const PART_CHARS: usize = 24_000;

pub const KINDS: [&str; 4] = ["summary", "todo", "decisions", "translate"];

pub fn line(s: &Src) -> String {
    let text = s.text.replace(['\n', '\r'], " ");
    if s.who.is_empty() { format!("[{}] {}", s.at, text) } else { format!("[{}] {}: {}", s.at, s.who, text) }
}

/// Mostly Arabic → the translation goes to English; otherwise to Arabic.
pub fn to_english(src: &[Src]) -> bool {
    let (mut ar, mut la) = (0usize, 0usize);
    for s in src {
        for c in s.text.chars() {
            if ('\u{0600}'..='\u{06FF}').contains(&c) { ar += 1 } else if c.is_ascii_alphabetic() { la += 1 }
        }
    }
    ar > la
}

/// The source cut into parts of at most PART_CHARS (a line is never split; one very long line is its own part).
pub fn parts(src: &[Src]) -> Vec<Vec<Src>> {
    let mut out: Vec<Vec<Src>> = vec![];
    let mut cur: Vec<Src> = vec![];
    let mut size = 0;
    for s in src {
        let n = line(s).chars().count() + 1;
        if !cur.is_empty() && size + n > PART_CHARS {
            out.push(std::mem::take(&mut cur));
            size = 0;
        }
        cur.push(s.clone());
        size += n;
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

/// What the AI is asked to do (the instructions; the source follows).
pub fn instructions(kind: &str, english: bool, chat: bool) -> String {
    let what = if chat { "a WhatsApp/Telegram chat (each line: [date time] who: message; voice notes are written out)" } else { "a recording written out (each line: [time] speaker: words)" };
    let cite = "End every point with the [time] of the line it comes from, copied exactly as it appears in the text (for example [0:13] or [2026-12-07 10:02]). Use only times that appear in the text. Write in the language most of the text is in (Egyptian Arabic stays Egyptian). Use plain lines starting with \"- \", no headings, no bold.";
    match kind {
        "summary" => format!("Summarise {what} in 3 to 8 short points: what it is about, the facts and numbers said, and what happens next. {cite}"),
        "todo" => format!("List every task, request or promise in {what}: \"- the task — who should do it (if said) [time]\". If there is none, write exactly: - none. {cite}"),
        "decisions" => format!("List every decision or agreement reached in {what}: \"- the decision [time]\". If there is none, write exactly: - none. {cite}"),
        "translate" => format!(
            "Translate {what} into {}. Translate every line, one output line per input line, in the same order, each starting with the same [time] and speaker name, exactly as in the input. Keep numbers, names and units as they are. Translate only; add nothing.",
            if english { "English" } else { "Egyptian Arabic" }
        ),
        _ => String::new(),
    }
}

/// The [..] stamps cited in a line of the AI's answer.
pub fn cited(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut rest = s;
    while let Some(i) = rest.find('[') {
        let Some(j) = rest[i + 1..].find(']') else { break };
        let inner = rest[i + 1..i + 1 + j].trim();
        // a time: digits and ':' (0:13, 1:02:05) or a chat's date and time
        if !inner.is_empty() && inner.chars().all(|c| c.is_ascii_digit() || c == ':' || c == '-' || c == ' ') && inner.contains(':') {
            out.push(inner.to_string());
        }
        rest = &rest[i + 1 + j + 1..];
    }
    out
}

/// What code found wrong in a list answer: the points whose [time] is not in the source, or that cite none.
pub fn check_list(answer: &str, src: &[Src]) -> Vec<String> {
    let have: std::collections::HashSet<&str> = src.iter().map(|s| s.at.as_str()).collect();
    answer.lines().map(str::trim).filter(|l| l.starts_with("- ") && *l != "- none")
        .filter(|l| { let c = cited(l); c.is_empty() || c.iter().any(|t| !have.contains(t.as_str())) })
        .map(String::from).collect()
}

/// Translate: the same number of lines, in order, each with its own [time]. Returns the problems (empty = right).
pub fn check_translation(answer: &str, src: &[Src]) -> Vec<String> {
    let got: Vec<&str> = answer.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let mut bad = vec![];
    if got.len() != src.len() { bad.push(format!("{} lines given for {} lines", got.len(), src.len())); }
    for (k, (g, s)) in got.iter().zip(src).enumerate() {
        if !g.starts_with(&format!("[{}]", s.at)) { bad.push(format!("line {} must start with [{}]", k + 1, s.at)); }
        if bad.len() > 20 { break; }
    }
    bad
}

/// Only the points ("- …"), trimmed; anything else the AI added (a heading, a chat line) is dropped.
pub fn clean_list(answer: &str) -> String {
    let pts: Vec<String> = answer.lines().map(str::trim).filter_map(|l| {
        let l = l.strip_prefix("- ").or_else(|| l.strip_prefix("• ")).or_else(|| l.strip_prefix("* "))?;
        let l = l.replace("**", "");
        (!l.trim().is_empty()).then(|| format!("- {}", l.trim()))
    }).collect();
    pts.join("\n")
}

/// The points still wrong after the fix are marked ⚠ (kept, so nothing is hidden).
pub fn mark(answer: &str, bad: &[String]) -> String {
    answer.lines().map(|l| if bad.iter().any(|b| b == l.trim()) { format!("{l} ⚠ time not found in the text") } else { l.to_string() }).collect::<Vec<_>>().join("\n")
}

/// The fix message: what code found, for the AI to correct once.
pub fn fix_message(kind: &str, bad: &[String]) -> String {
    let list = bad.iter().take(20).map(|b| format!("  {b}")).collect::<Vec<_>>().join("\n");
    if kind == "translate" {
        format!("Your translation does not line up with the text:\n{list}\nWrite it again: exactly one line per input line, in order, each starting with that line's own [time] and speaker.")
    } else {
        format!("These points cite no time, or a time that is not in the text:\n{list}\nWrite the whole list again; end every point with a [time] copied exactly from the text.")
    }
}

/// The result of one tab.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Tab {
    pub text: String,
    /// points or lines code could not confirm (marked ⚠ in the text)
    pub unchecked: usize,
    /// the source changed since (a rename, a new voice note): "Write again" is offered
    #[serde(default)]
    pub source_hash: String,
}

/// A short fingerprint of the source, so a tab written before a change is known to be old.
pub fn source_hash(src: &[Src]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for s in src { h.update(line(s).as_bytes()); h.update(b"\n"); }
    h.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Write one tab. `ask(instructions, text)` asks the AI (None = it couldn't answer); every part is checked.
pub fn write(kind: &str, src: &[Src], chat: bool, ask: &mut dyn FnMut(&str, &str) -> Option<String>) -> Result<Tab, String> {
    if !KINDS.contains(&kind) { return Err("kind".into()); }
    if src.is_empty() { return Err("empty".into()); }
    let english = to_english(src);
    let what = instructions(kind, english, chat);
    let mut texts = vec![];
    let mut unchecked = 0;
    for part in parts(src) {
        let body = part.iter().map(line).collect::<Vec<_>>().join("\n");
        let mut ans = ask(&what, &body).ok_or("no_answer")?;
        if kind == "translate" {
            let mut bad = check_translation(&ans, &part);
            if !bad.is_empty() {
                if let Some(again) = ask(&what, &format!("{body}\n\n{}", fix_message(kind, &bad))) { ans = again; bad = check_translation(&ans, &part); }
            }
            if !bad.is_empty() {
                // still not lined up: the lines that are right are kept; each missing one shows the original, marked
                let got: Vec<&str> = ans.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
                let fixed: Vec<String> = part.iter().map(|s| {
                    match got.iter().find(|g| g.starts_with(&format!("[{}]", s.at))) {
                        Some(g) => g.to_string(),
                        None => { unchecked += 1; format!("{} ⚠ not translated", line(s)) }
                    }
                }).collect();
                ans = fixed.join("\n");
            } else {
                ans = ans.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n");
            }
            texts.push(ans);
        } else {
            let mut list = clean_list(&ans);
            let mut bad = check_list(&list, &part);
            if !bad.is_empty() {
                if let Some(again) = ask(&what, &format!("{body}\n\n{}", fix_message(kind, &bad))) { list = clean_list(&again); bad = check_list(&list, &part); }
            }
            unchecked += bad.len();
            texts.push(mark(&list, &bad));
        }
    }
    let mut text = if kind == "translate" { texts.join("\n") } else {
        // the parts' points together; "- none" only when every part had none
        let pts: Vec<&str> = texts.iter().flat_map(|t| t.lines()).filter(|l| l.trim() != "- none" && !l.trim().is_empty()).collect();
        if pts.is_empty() { "- none".into() } else { pts.join("\n") }
    };
    // a long Summary: its parts' points joined into one short summary (checked the same way)
    if kind == "summary" && texts.len() > 1 {
        let all: Vec<Src> = src.to_vec();
        let join = "Join these summary points of one long recording or chat into 5 to 10 points, keeping each point's [time] exactly as given. Use plain lines starting with \"- \".";
        if let Some(ans) = ask(join, &text) {
            let list = clean_list(&ans);
            let bad = check_list(&list, &all);
            if !list.is_empty() && bad.is_empty() { text = list; }
        }
    }
    Ok(Tab { text, unchecked, source_hash: source_hash(src) })
}
