//! TR-U5 / TR-U10 tabs (Ali's OK 2026-12-07): Summary, To do, Decisions and Translate for a recording or a chat.
//! The AI writes them (Ali's rule AI1); code checks the exact things before Ali sees them:
//! - every [time] the AI cites must be a real moment of this recording / chat (so ▶ on it plays the right place);
//! - Translate keeps every line, in order, with its own time (nothing dropped, nothing invented);
//! - every number in a point (tonnes, pounds, hours, sizes) must be in the line it cites, and a translated line keeps
//!   the same numbers as its original (Arabic digits and number words like "عشر" / "ten" count);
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

/// Mostly Arabic letters (true) or Latin (false) in an answer, its [times] left out; None if it has too few letters.
pub fn written_in_arabic(answer: &str) -> Option<bool> {
    let t = without_times(answer);
    let ar = t.chars().filter(|c| ('\u{0600}'..='\u{06FF}').contains(c)).count();
    let la = t.chars().filter(|c| c.is_ascii_alphabetic()).count();
    (ar + la >= 12).then_some(ar > la)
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

/// Arabic-Indic and Persian digits → 0-9; Arabic decimal and thousands marks → "." and nothing.
fn ascii_digits(s: &str) -> String {
    s.chars().filter(|c| *c != '\u{066C}').map(|c| match c {
        '\u{0660}'..='\u{0669}' => char::from(b'0' + (c as u32 - 0x0660) as u8),
        '\u{06F0}'..='\u{06F9}' => char::from(b'0' + (c as u32 - 0x06F0) as u8),
        '\u{066B}' => '.',
        _ => c,
    }).collect()
}

/// The text with every [time] taken out (a cited time is checked as a time, not as a number).
fn without_times(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('[') {
        out.push_str(&rest[..i]);
        match rest[i + 1..].find(']') {
            Some(j) if !cited(&rest[i..i + j + 2]).is_empty() => rest = &rest[i + j + 2..],
            _ => { out.push('['); rest = &rest[i + 1..]; }
        }
    }
    out.push_str(rest);
    out
}

/// The numbers written with digits: "6,820" = 6820, "1.2" = 1.2, "٣٤" = 34; a clock "7:00" = 7 (and "7:30" = 7, 30).
pub fn numbers(s: &str) -> Vec<f64> {
    let t = ascii_digits(&without_times(s));
    let b = t.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        if !b[i].is_ascii_digit() { i += 1; continue; }
        let mut j = i;
        let mut num = String::new();
        loop {
            while j < b.len() && b[j].is_ascii_digit() { num.push(b[j] as char); j += 1; }
            // "6,820": a comma followed by exactly three digits is a thousands mark
            if j + 4 <= b.len() && b[j] == b',' && b[j + 1..j + 4].iter().all(u8::is_ascii_digit) && !b.get(j + 4).is_some_and(u8::is_ascii_digit) { j += 1; continue; }
            break;
        }
        if j + 1 < b.len() && b[j] == b'.' && b[j + 1].is_ascii_digit() {
            num.push('.'); j += 1;
            while j < b.len() && b[j].is_ascii_digit() { num.push(b[j] as char); j += 1; }
        }
        if let Ok(v) = num.parse::<f64>() {
            out.push(v);
            // a clock "7:00" → 7 only; "7:30" → 7 and 30
            if j < b.len() && b[j] == b':' && b.get(j + 1).is_some_and(u8::is_ascii_digit) {
                let mut k = j + 1;
                let mut m = String::new();
                while k < b.len() && b[k].is_ascii_digit() { m.push(b[k] as char); k += 1; }
                if let Ok(mv) = m.parse::<f64>() { if mv != 0.0 { out.push(mv); } }
                j = k;
            }
        }
        i = j.max(i + 1);
    }
    out
}

/// Numbers written as words (Egyptian and formal Arabic, English), so "عشر دقايق" may become "10 minutes".
fn word_numbers(s: &str) -> Vec<f64> {
    const W: &[(&str, f64)] = &[
        ("zero", 0.0), ("one", 1.0), ("two", 2.0), ("three", 3.0), ("four", 4.0), ("five", 5.0), ("six", 6.0), ("seven", 7.0), ("eight", 8.0), ("nine", 9.0), ("ten", 10.0),
        ("eleven", 11.0), ("twelve", 12.0), ("fifteen", 15.0), ("twenty", 20.0), ("thirty", 30.0), ("forty", 40.0), ("fifty", 50.0), ("hundred", 100.0), ("thousand", 1000.0),
        ("half", 0.5), ("quarter", 0.25), ("noon", 12.0), ("midnight", 12.0),
        ("واحد", 1.0), ("واحدة", 1.0), ("اتنين", 2.0), ("اثنين", 2.0), ("اثنان", 2.0), ("تلاتة", 3.0), ("تلات", 3.0), ("ثلاثة", 3.0), ("ثلاث", 3.0), ("اربعة", 4.0), ("أربعة", 4.0), ("اربع", 4.0), ("أربع", 4.0),
        ("خمسة", 5.0), ("خمس", 5.0), ("ستة", 6.0), ("ست", 6.0), ("سبعة", 7.0), ("سبع", 7.0), ("تمانية", 8.0), ("ثمانية", 8.0), ("تمن", 8.0), ("تسعة", 9.0), ("تسع", 9.0),
        ("عشرة", 10.0), ("عشر", 10.0), ("حداشر", 11.0), ("اتناشر", 12.0), ("خمستاشر", 15.0), ("عشرين", 20.0), ("عشرون", 20.0), ("تلاتين", 30.0), ("ثلاثين", 30.0), ("اربعين", 40.0), ("أربعين", 40.0),
        ("خمسين", 50.0), ("مية", 100.0), ("ميت", 100.0), ("مائة", 100.0), ("مئة", 100.0), ("ألف", 1000.0), ("الف", 1000.0), ("نص", 0.5), ("نصف", 0.5), ("ربع", 0.25), ("الضهر", 12.0), ("الظهر", 12.0),
    ];
    let low = s.to_lowercase();
    low.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).flat_map(|w| {
        // Arabic words may carry و / ال / ب / ل in front
        let mut forms = vec![w.to_string()];
        for pre in ["و", "ال", "بال", "وال", "ب", "ل", "لل"] { if let Some(x) = w.strip_prefix(pre) { forms.push(x.to_string()); } }
        W.iter().filter(move |(k, _)| forms.iter().any(|f| f == k)).map(|(_, v)| *v).collect::<Vec<_>>()
    }).collect()
}

fn same(a: f64, b: f64) -> bool { (a - b).abs() < 1e-9 }

/// The numbers in `said` that `source` does not have (as digits or as words). `at`: the cited times, allowed too.
pub fn numbers_not_in(said: &str, source: &str) -> Vec<f64> {
    let have: Vec<f64> = numbers(source).into_iter().chain(word_numbers(source)).collect();
    let mut out: Vec<f64> = numbers(said).into_iter().filter(|v| !have.iter().any(|h| same(*h, *v))).collect();
    out.dedup_by(|a, b| same(*a, *b));
    out
}

fn show(v: f64) -> String { if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{v}") } }

/// Why a point is not confirmed: "time" (no time, or one not in the text) or "number" (a number not in its line).
pub fn why(point: &str, src: &[Src]) -> Option<&'static str> {
    let c = cited(point);
    if c.is_empty() || c.iter().any(|t| !src.iter().any(|s| s.at == *t)) { return Some("time"); }
    (!numbers_not_in(point, &cited_lines(&c, src)).is_empty()).then_some("number")
}

/// The lines a point cites, plus every speaker's label (a point may name "Speaker 2" while citing another line).
fn cited_lines(c: &[String], src: &[Src]) -> String {
    let mut out: Vec<String> = src.iter().filter(|s| c.contains(&s.at)).map(|s| format!("{} {} {}", s.at, s.who, s.text)).collect();
    let mut who: Vec<&str> = src.iter().map(|s| s.who.as_str()).collect();
    who.sort(); who.dedup();
    out.push(who.join(" "));
    out.join("\n")
}

/// A chat time cited short ("[09:33]" or "[9:33]" for "[2026-12-07 09:33]"): written out in full when exactly one line
/// of the text has that time (a reference's format, not a fact; two lines with that time → left as it is, and checked).
pub fn full_times(answer: &str, src: &[Src]) -> String {
    let hm = |t: &str| t.rsplit(' ').next().unwrap_or(t).trim_start_matches('0').to_string();
    answer.lines().map(|l| {
        let mut out = l.to_string();
        for c in cited(l) {
            if c.contains(' ') || src.iter().any(|s| s.at == c) { continue; }
            let m: Vec<&Src> = src.iter().filter(|s| s.at.contains(' ') && hm(&s.at) == hm(&c)).collect();
            if m.len() == 1 { out = out.replacen(&format!("[{c}]"), &format!("[{}]", m[0].at), 1); }
        }
        out
    }).collect::<Vec<_>>().join("\n")
}

/// What code found wrong in a list answer: the points whose [time] is not in the source, or that cite none.
pub fn check_list(answer: &str, src: &[Src]) -> Vec<String> {
    let have: std::collections::HashSet<&str> = src.iter().map(|s| s.at.as_str()).collect();
    let _ = &have;
    answer.lines().map(str::trim).filter(|l| l.starts_with("- ") && *l != "- none")
        .filter(|l| why(l, src).is_some())
        .map(String::from).collect()
}

/// Translate: the same number of lines, in order, each with its own [time]. Returns the problems (empty = right).
pub fn check_translation(answer: &str, src: &[Src]) -> Vec<String> {
    let got: Vec<&str> = answer.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let mut bad = vec![];
    if got.len() != src.len() { bad.push(format!("{} lines given for {} lines", got.len(), src.len())); }
    for (k, (g, s)) in got.iter().zip(src).enumerate() {
        if !g.starts_with(&format!("[{}]", s.at)) { bad.push(format!("line {} must start with [{}]", k + 1, s.at)); continue; }
        if let Some(n) = number_problem(g, s) { bad.push(format!("line {} [{}]: {n}", k + 1, s.at)); }
        if bad.len() > 20 { break; }
    }
    bad
}

/// A translated line whose numbers differ from its original: what differs (None = the same numbers).
/// A number the original wrote with digits must stay; one it wrote only as a word may become digits but is not
/// required (Egyptian "مية" is also water, "تمن" price, "نص" text, so a word alone can't be trusted as a number).
pub fn number_problem(translated: &str, s: &Src) -> Option<String> {
    let orig = format!("{} {}", s.who, s.text);
    let extra = numbers_not_in(translated, &orig);
    let missing = numbers_not_in(&orig, translated);
    if extra.is_empty() && missing.is_empty() { return None; }
    let list = |v: &[f64]| v.iter().map(|x| show(*x)).collect::<Vec<_>>().join(", ");
    Some(match (extra.is_empty(), missing.is_empty()) {
        (false, true) => format!("{} is not in the original", list(&extra)),
        (true, false) => format!("the original's {} is missing", list(&missing)),
        _ => format!("{} is not in the original and its {} is missing", list(&extra), list(&missing)),
    })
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
pub fn mark(answer: &str, bad: &[String], src: &[Src]) -> String {
    answer.lines().map(|l| if bad.iter().any(|b| b == l.trim()) {
        if why(l, src) == Some("number") { format!("{l} ⚠ number not in that line") } else { format!("{l} ⚠ time not found in the text") }
    } else { l.to_string() }).collect::<Vec<_>>().join("\n")
}

/// The fix message: what code found, for the AI to correct once.
pub fn fix_message(kind: &str, bad: &[String], src: &[Src]) -> String {
    let list = bad.iter().take(20).map(|b| {
        if kind != "translate" && why(b, src) == Some("number") {
            let miss = numbers_not_in(b, &cited_lines(&cited(b), src));
            let n = miss.iter().map(|x| show(*x)).collect::<Vec<_>>().join(", ");
            // where those numbers are said (at most 3 lines), so the AI can cite the right one
            let has: Vec<String> = src.iter()
                .filter(|s| miss.iter().all(|v| numbers_not_in(&show(*v), &format!("{} {}", s.who, s.text)).is_empty()))
                .take(3).map(|s| format!("[{}]", s.at)).collect();
            if has.is_empty() { format!("  {b}   (the number {n} is not in the line it cites, nor anywhere in the text)") }
            else { format!("  {b}   (the number {n} is not in the line it cites; it is said at {})", has.join(", ")) }
        } else { format!("  {b}") }
    }).collect::<Vec<_>>().join("\n");
    if kind == "translate" {
        format!("Your translation does not line up with the text:\n{list}\nWrite it again: exactly one line per input line, in order, each starting with that line's own [time] and speaker, keeping every number of the original.")
    } else {
        format!("These points cite no time, a time that is not in the text, or a number that is not in the line they cite:\n{list}\nWrite the whole list again; end every point with a [time] copied exactly from the text, and use only numbers that line says.")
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
                if let Some(again) = ask(&what, &format!("{body}\n\n{}", fix_message(kind, &bad, &part))) { ans = again; bad = check_translation(&ans, &part); }
            }
            if !bad.is_empty() {
                // still not lined up: the lines that are right are kept; each missing one shows the original, marked
                let got: Vec<&str> = ans.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
                let fixed: Vec<String> = part.iter().map(|s| {
                    match got.iter().find(|g| g.starts_with(&format!("[{}]", s.at))) {
                        Some(g) => match number_problem(g, s) {
                            // translated, but a number differs: kept, marked, with the original's words beside it
                            Some(_) => { unchecked += 1; format!("{g} ⚠ numbers differ from the original: {}", s.text.replace(['\n', '\r'], " ")) }
                            None => g.to_string(),
                        },
                        None => { unchecked += 1; format!("{} ⚠ not translated", line(s)) }
                    }
                }).collect();
                ans = fixed.join("\n");
            } else {
                ans = ans.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n");
            }
            texts.push(ans);
        } else {
            let mut list = full_times(&clean_list(&ans), &part);
            let mut bad = check_list(&list, &part);
            // the list must be in the language most of the text is in (to_english = the text is mostly Arabic)
            let arabic = to_english(&part);
            let wrong_lang = |l: &str| written_in_arabic(l).is_some_and(|a| a != arabic);
            if !bad.is_empty() || wrong_lang(&list) {
                let mut msg = if bad.is_empty() { String::new() } else { fix_message(kind, &bad, &part) };
                if wrong_lang(&list) {
                    msg.push_str(if arabic { "\nWrite the whole list in Arabic (Egyptian Arabic stays Egyptian), the language most of the text is in." } else { "\nWrite the whole list in English, the language most of the text is in." });
                }
                if let Some(again) = ask(&what, &format!("{body}\n\n{}", msg.trim())) {
                    let (l2, b2) = { let l = full_times(&clean_list(&again), &part); let b = check_list(&l, &part); (l, b) };
                    // kept only if it is not worse: not empty, and no more points code can't confirm
                    if !l2.is_empty() && b2.len() <= bad.len() { list = l2; bad = b2; }
                }
            }
            unchecked += bad.len();
            texts.push(mark(&list, &bad, &part));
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
            let list = full_times(&clean_list(&ans), &all);
            let bad = check_list(&list, &all);
            if !list.is_empty() && bad.is_empty() { text = list; }
        }
    }
    Ok(Tab { text, unchecked, source_hash: source_hash(src) })
}
