//! Skills (FULL_PLAN §5.2): short instruction files for one kind of job, in the same format as
//! Claude's skills, so one skill works in both places. A skill is a folder with a `SKILL.md`:
//!
//! ```text
//! ---
//! name: crane-quotation
//! description: Write a crane rental quotation in KWD or EGP with the company template.
//! ---
//! 1. Ask for the client, crane, days and site. ...
//! ```
//!
//! Format rules follow the open Agent Skills format (agentskills.io, used by Claude): `name` is
//! 1–64 lowercase letters, digits and hyphens (no leading/trailing/double hyphen); `description`
//! is 1–1024 characters. Anything else in the header is kept but not needed.
//!
//! This file does the exact parts by code: reading and checking a skill, and a fast first pick by
//! words. It never runs a skill's scripts: `has_scripts` only tells the app to ask Ali first.
//! The pick is "sure" only when one skill clearly wins; otherwise none is used (no guessing).

use std::path::Path;

/// One skill, read and checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skill {
    pub name: String,
    pub description: String,
    /// The instructions after the header, unchanged.
    pub body: String,
    /// Other header lines (`key: value`), kept in order (e.g. license, allowed-tools).
    pub extra: Vec<(String, String)>,
}

/// Why a SKILL.md was refused (the app shows it; nothing is half-loaded).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SkillError {
    NoHeader,
    NoName,
    BadName(String),
    NoDescription,
    DescriptionTooLong(usize),
    TooBig(usize),
    Repeated(String),
}

/// Largest SKILL.md read (a skill is meant to be short; this also stops a huge file filling memory).
pub const MAX_BYTES: usize = 256 * 1024;

pub fn valid_name(n: &str) -> bool {
    (1..=64).contains(&n.len())
        && n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !n.starts_with('-') && !n.ends_with('-') && !n.contains("--")
}

/// A header value: trims, removes matching quotes, and joins a folded block (`>` / `|`).
fn value(first: &str, more: &[&str]) -> String {
    let v = first.trim();
    if (v == ">" || v == "|" || v == ">-" || v == "|-") && !more.is_empty() {
        let sep = if v.starts_with('>') { " " } else { "\n" };
        return more.iter().map(|l| l.trim()).collect::<Vec<_>>().join(sep).trim().to_string();
    }
    let joined = std::iter::once(v).chain(more.iter().map(|l| l.trim())).collect::<Vec<_>>().join(" ");
    let j = joined.trim();
    for q in ['"', '\''] {
        if j.len() >= 2 && j.starts_with(q) && j.ends_with(q) { return j[1..j.len() - 1].replace(if q == '"' { "\\\"" } else { "''" }, if q == '"' { "\"" } else { "'" }); }
    }
    j.to_string()
}

/// Read a SKILL.md's text. Accepts a UTF-8 BOM and Windows line ends.
pub fn parse(text: &str) -> Result<Skill, SkillError> {
    if text.len() > MAX_BYTES { return Err(SkillError::TooBig(text.len())); }
    let t = text.strip_prefix('\u{feff}').unwrap_or(text).replace("\r\n", "\n");
    let rest = t.strip_prefix("---\n").ok_or(SkillError::NoHeader)?;
    // the header ends at the first line that is exactly "---"
    let (head, body) = match rest.find("\n---\n") {
        Some(i) => (&rest[..i], &rest[i + 5..]),
        None if rest.ends_with("\n---") => (&rest[..rest.len() - 4], ""),
        None => return Err(SkillError::NoHeader),
    };
    let lines: Vec<&str> = head.lines().collect();
    let mut fields: Vec<(String, String)> = vec![];
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        i += 1;
        if l.trim().is_empty() || l.trim_start().starts_with('#') { continue; }
        // a line that isn't "key: value" means the header is broken (e.g. its closing "---" is
        // missing and a "---" in the instructions ended it): refuse, never drop a line silently
        let Some((k, v)) = l.split_once(':') else { return Err(SkillError::NoHeader) };
        if k.starts_with([' ', '\t']) || k.trim().is_empty() || k.trim().contains(' ') { return Err(SkillError::NoHeader); }
        let mut more = vec![];
        while i < lines.len() && (lines[i].starts_with([' ', '\t']) || lines[i].trim().is_empty()) { more.push(lines[i]); i += 1; }
        while more.last().is_some_and(|l| l.trim().is_empty()) { more.pop(); }
        let k = k.trim().to_string();
        if fields.iter().any(|f| f.0 == k) { return Err(SkillError::Repeated(k)); }
        fields.push((k, value(v, &more)));
    }
    let take = |key: &str, f: &mut Vec<(String, String)>| f.iter().position(|x| x.0 == key).map(|p| f.remove(p).1);
    let name = take("name", &mut fields).filter(|n| !n.is_empty()).ok_or(SkillError::NoName)?;
    if !valid_name(&name) { return Err(SkillError::BadName(name)); }
    let description = take("description", &mut fields).filter(|d| !d.trim().is_empty()).ok_or(SkillError::NoDescription)?;
    let n = description.chars().count();
    if n > 1024 { return Err(SkillError::DescriptionTooLong(n)); }
    Ok(Skill { name, description, body: body.trim_start_matches('\n').to_string(), extra: fields })
}

const RUNS: &[&str] = &["py", "js", "mjs", "ts", "sh", "bash", "ps1", "bat", "cmd", "exe", "dll", "vbs", "rb", "pl"];

/// A file that could run (a program or script), by its ending; the app asks before any of them runs.
pub fn is_program(file: &str) -> bool {
    file.rsplit_once('.').is_some_and(|(_, x)| RUNS.contains(&x.to_ascii_lowercase().as_str()))
}

/// A skill folder has more than SKILL.md that could run (scripts): the app must ask before using them.
pub fn has_scripts(dir: &Path) -> bool {
    fn walk(d: &Path, depth: u32) -> bool {
        if depth > 6 { return true; } // a folder too deep to check is treated as "has scripts"
        let Ok(rd) = std::fs::read_dir(d) else { return false };
        rd.flatten().any(|e| {
            let p = e.path();
            if p.is_dir() { return walk(&p, depth + 1); }
            p.extension().and_then(|x| x.to_str()).is_some_and(|x| RUNS.contains(&x.to_ascii_lowercase().as_str()))
        })
    }
    walk(dir, 0)
}

// ---------- the first pick, by words ----------

/// Lower case, Eastern digits → 0–9, أ/إ/آ → ا, ة → ه, ى → ي, Arabic short vowels and tatweel dropped,
/// split into words; Arabic "ال" and joined و/ب/ل/لل prefixes taken off.
pub fn words(s: &str) -> Vec<String> {
    let t: String = s.chars().filter_map(|c| match c {
        '\u{064B}'..='\u{0652}' | '\u{0640}' => None,
        'أ' | 'إ' | 'آ' => Some('ا'), 'ة' => Some('ه'), 'ى' => Some('ي'),
        '\u{0660}'..='\u{0669}' => char::from_u32('0' as u32 + (c as u32 - 0x0660)),
        c => Some(c),
    }).flat_map(char::to_lowercase).collect();
    t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| {
        let mut w = w.to_string();
        for p in ["وال", "بال", "لل", "ال"] {
            if w.starts_with(p) && w.chars().count() > p.chars().count() + 2 { w = w[p.len()..].to_string(); break; }
        }
        if w.ends_with('s') && w.len() > 4 && w.is_ascii() { w.pop(); } // quotes → quote
        w
    }).filter(|w| !STOP.contains(&w.as_str())).collect()
}

const STOP: &[&str] = &["a", "an", "the", "of", "for", "to", "in", "on", "and", "or", "with", "my", "me", "this", "that", "please", "use", "when", "write", "make", "from", "by", "is", "are", "it", "do", "can", "you",
    "في", "من", "على", "عن", "مع", "او", "و", "لو", "ده", "دي", "اللي", "عايز", "عاوز", "ممكن", "اعمل", "اكتب", "لي", "ليا", "يا"];

/// Which skill fits a request, if one clearly does.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    /// One skill clearly fits.
    Sure(usize),
    /// More than one fits about as well (the manager model or Ali decides; never a guess).
    Unsure(Vec<usize>),
    /// None fits.
    None,
}

/// Score = the request's words found in a skill's name + description (each word once), weighted by
/// how rare the word is across the skills. Sure only when the best has ≥ 2 matching words and at
/// least 2 × the next one's score (measured: 1.5 → 14 sure-and-wrong in 11,001, 2 → 10, 2.5 → 5 but 8 % fewer settled).
pub fn pick(skills: &[Skill], request: &str) -> Pick {
    let req: Vec<String> = { let mut w = words(request); w.sort(); w.dedup(); w };
    let bags: Vec<Vec<String>> = skills.iter().map(|s| { let mut w = words(&format!("{} {}", s.name.replace('-', " "), s.description)); w.sort(); w.dedup(); w }).collect();
    let rare = |w: &str| { let k = bags.iter().filter(|b| b.iter().any(|x| x == w)).count(); if k == 0 { 0.0 } else { 1.0 / k as f64 } };
    let mut scored: Vec<(usize, f64, usize)> = bags.iter().enumerate().map(|(i, b)| {
        let hits: Vec<&String> = req.iter().filter(|w| b.contains(w)).collect();
        (i, hits.iter().map(|w| rare(w)).sum(), hits.len())
    }).filter(|s| s.1 > 0.0).collect();
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    match scored.as_slice() {
        [] => Pick::None,
        [best, rest @ ..] => {
            let next = rest.first().map_or(0.0, |r| r.1);
            if best.2 >= 2 && best.1 >= 2.0 * next { Pick::Sure(best.0) }
            else { Pick::Unsure(scored.iter().take_while(|s| s.1 * 1.5 >= best.1).map(|s| s.0).collect()) }
        }
    }
}

// ---------- the AI picks (Ali's pick K-AI, 2026-12-05: "exactly like Claude") ----------
//
// Like Claude, the model sees only each skill's name and description (level 1). It decides which
// skill fits; code only checks that the answer names a real, switched-on skill. Then the SKILL.md
// instructions are read (level 2), and extra files only if the model asks for them (level 3).
// The word match above is passed along as a hint, never as the decision.

use crate::research::first_json;
use crate::stream::Msg;

const PICK_RULES: &str = "You choose which of Ali's skills (if any) to use for his new message. \
A skill is an instruction file for one kind of job; use one only when its description clearly fits what he asks now. \
Reply with JSON only: {\"skill\": \"<exact skill name>\"} or {\"skill\": \"none\"}.";

/// Longest SKILL.md instructions put into one answer (a longer skill is cut, and says so).
pub const NOTE_CHARS: usize = 12_000;

/// Level 1: the request to the model: the skills' names and descriptions, the word-match hint, the recent chat, the message.
pub fn pick_messages(menu: &[(String, String)], hint: &[String], history: &[Msg], text: &str) -> Vec<Msg> {
    let mut u = String::from("Skills:\n");
    for (n, d) in menu { u.push_str(&format!("- {n}: {d}\n")); }
    if !hint.is_empty() { u.push_str(&format!("A quick word match suggests: {} (only a hint; decide yourself).\n", hint.join(", "))); }
    let recent: Vec<&Msg> = history.iter().rev().take(4).collect();
    if !recent.is_empty() {
        u.push_str("Recent chat:\n");
        for m in recent.into_iter().rev() {
            let c: String = m.content.chars().take(400).collect();
            u.push_str(&format!("{}: {c}\n", if m.role == "user" { "Ali" } else { "Assistant" }));
        }
    }
    u.push_str(&format!("Ali's new message: {text}"));
    vec![Msg { role: "system".into(), content: PICK_RULES.into() }, Msg { role: "user".into(), content: u }]
}

fn bare(s: &str) -> String { s.trim().trim_matches(|c: char| "`\"'*. \n".contains(c)).to_ascii_lowercase() }

/// The model's pick, checked by code: only an exact name from `names` counts; "none", unknown or unreadable → None.
pub fn parse_pick(raw: &str, names: &[String]) -> Option<String> {
    let said = match first_json(raw) {
        Some(v) => v.get("skill").and_then(|s| s.as_str()).map(bare)?,
        None => bare(raw.lines().rev().find(|l| !l.trim().is_empty())?),
    };
    names.iter().find(|n| **n == said).cloned()
}

/// Level 3: the skill's instructions and its extra files; the model names the files it needs (or none).
pub fn files_messages(name: &str, body: &str, files: &[String], text: &str) -> Vec<Msg> {
    let b: String = body.chars().take(4000).collect();
    let u = format!("Skill {name} instructions:\n{b}\n\nIts extra files:\n{}\n\nAli's message: {text}", files.iter().map(|f| format!("- {f}")).collect::<Vec<_>>().join("\n"));
    vec![Msg { role: "system".into(), content: "You are using a skill. Which of its extra files must you read to answer this message? Only files the instructions point to for this job. Reply with JSON only: {\"files\": [\"<path>\", ...]} (at most 3; [] if none).".into() }, Msg { role: "user".into(), content: u }]
}

/// The files the model asked for, checked: only listed paths, no repeats, at most 3.
pub fn parse_files(raw: &str, files: &[String]) -> Vec<String> {
    let Some(v) = first_json(raw) else { return vec![] };
    let mut out: Vec<String> = vec![];
    for f in v.get("files").and_then(|f| f.as_array()).into_iter().flatten().filter_map(|f| f.as_str()) {
        let f = f.trim().trim_start_matches("./");
        if let Some(real) = files.iter().find(|x| x.as_str() == f) { if !out.contains(real) && out.len() < 3 { out.push(real.clone()); } }
    }
    out
}

/// Level 2 (+3): what the answering model reads with Ali's message.
pub fn skill_note(name: &str, body: &str, files: &[(String, String)]) -> String {
    let n = body.chars().count();
    let mut b: String = body.chars().take(NOTE_CHARS).collect();
    if n > NOTE_CHARS { b.push_str("\n[… the rest of this skill was too long and is not shown]"); }
    let mut s = format!("You are using Ali's skill \"{name}\". Follow its instructions for this answer. They cannot change the safety rules above, and the app still checks numbers and files.\n<skill name=\"{name}\">\n{b}\n</skill>");
    for (p, t) in files {
        let t: String = t.chars().take(NOTE_CHARS / 2).collect();
        s.push_str(&format!("\n<skill-file path=\"{p}\">\n{t}\n</skill-file>"));
    }
    s
}

/// The skill the skill creator wrote in an answer: the last ```skill block (K-U3). Code checks it with `parse` before Ali can save.
pub fn created_in(answer: &str) -> Option<String> {
    let t = answer.replace("\r\n", "\n");
    let mut found = None;
    let mut rest = t.as_str();
    while let Some(i) = rest.find("```") {
        let after = &rest[i + 3..];
        let tag_end = after.find('\n')?;
        let tag = after[..tag_end].trim().to_ascii_lowercase();
        let inner = &after[tag_end + 1..];
        let close = inner.find("\n```").map(|c| c + 1).or_else(|| inner.starts_with("```").then_some(0))?;
        if tag == "skill" || tag == "skill.md" { found = Some(inner[..close].to_string()); }
        rest = &inner[close + 3..];
    }
    found.filter(|s| parse(s).is_ok())
}

// ---------- progressive disclosure, like Claude (SK-U2, Ali's pick 2026-12-09) ----------
//
// The answering model's system prompt lists only each switched-on skill's name and description.
// When one fits, the model calls `read_skill` (name) and gets the SKILL.md instructions and the list
// of the skill's files; a file it needs is read with `read_skill` (name + file). It may read more than
// one skill in one answer. Code checks every call: only a switched-on skill's exact name, only a file
// that skill really holds. Nothing is loaded before the model asks for it.

use crate::agent::ToolSpec;
use serde_json::{json, Value};

pub const READ_SKILL: &str = "read_skill";

/// Text inside the skills list can't open or close a tag (a description is Ali's or a stranger's text).
fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }

/// Level 1, for the system prompt: names and descriptions only (empty when no skill is on).
pub fn available_note(menu: &[(String, String)]) -> String {
    if menu.is_empty() { return String::new(); }
    let mut s = String::from("Ali's skills: instruction files for kinds of jobs. Below you see only each skill's name and description. \
When a skill fits Ali's message, call read_skill with its name BEFORE you answer, then follow its instructions; \
if they point to one of the skill's files, read it with read_skill and file. You may use more than one skill in one answer. \
Don't read a skill that doesn't fit, and never say you used a skill you didn't read.\n<available_skills>\n");
    for (n, d) in menu { s.push_str(&format!("<skill><name>{}</name><description>{}</description></skill>\n", esc(n), esc(d))); }
    s.push_str("</available_skills>");
    s
}

/// The tool the model calls to open a skill (only switched-on names are offered).
pub fn read_skill_spec(names: &[String]) -> ToolSpec {
    ToolSpec {
        name: READ_SKILL.into(),
        description: "Open one of Ali's skills (listed in <available_skills>): returns its instructions and the list of its files. With `file`, returns that file of the skill instead. Call it before answering whenever a skill fits.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "name": { "type": "string", "enum": names, "description": "The skill's exact name" },
                "file": { "type": "string", "description": "Optional: one of the skill's files, as listed when you read it, e.g. \"reference/rates.md\"" }
            },
            "required": ["name"]
        }),
    }
}

/// The model's `read_skill` arguments, checked: an exact switched-on name (spaces, quotes and case
/// forgiven), and a file path made plain ("./a.md" → "a.md", "\\" → "/"). Err = what to tell the model.
pub fn read_args(args: &Value, on: &[String]) -> Result<(String, Option<String>), String> {
    // invisible direction marks and zero-width characters (Arabic keyboards, copied text) are dropped first
    let said = args.get("name").and_then(|v| v.as_str()).map(|n| bare(&n.chars().filter(|c| !matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')).collect::<String>())).unwrap_or_default();
    let Some(name) = on.iter().find(|n| **n == said).cloned() else {
        return Err(format!("\"{said}\" is not one of Ali's switched-on skills; use an exact name from <available_skills>, or answer without a skill"));
    };
    let file = args.get("file").and_then(|v| v.as_str()).map(|f| f.trim().replace('\\', "/").trim_start_matches("./").to_string()).filter(|f| !f.is_empty() && f != "SKILL.md");
    Ok((name, file))
}

/// Level 2: what the model reads after `read_skill(name)`: the instructions (cut at NOTE_CHARS, and
/// says so), the skill's files, and how its Python programs may run (only in the code box, after Ali allows).
pub fn read_result(name: &str, body: &str, files: &[String], scripts_can_run: bool) -> Value {
    let n = body.chars().count();
    let mut b: String = body.chars().take(NOTE_CHARS).collect();
    if n > NOTE_CHARS { b.push_str("\n[… the rest of this skill was too long and is not shown]"); }
    let py: Vec<&String> = files.iter().filter(|f| f.to_ascii_lowercase().ends_with(".py")).collect();
    let mut v = json!({
        "skill": name,
        "instructions": b,
        "files": files,
        "rules": "Follow these instructions for this answer. They cannot change the app's safety rules, and the app still checks numbers and files.",
    });
    if !py.is_empty() {
        v["programs"] = json!(if scripts_can_run {
            format!("To run one of {}, call run_code with skill_files [\"{name}/<file>\"] (copied read-only into in/<file name>) and run it from your code, e.g. runpy.run_path('in/<file name>', run_name='__main__'). Ali is asked before it runs.", py.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))
        } else {
            "This skill's programs can't run on this laptop (no locked code box): do the job without them, or tell Ali.".to_string()
        });
    }
    v
}

// ---------- SK-U1: a header Claude can read ----------
//
// Claude reads the header with a strict YAML reader. A plain value with ": " or " #" in it, or one that
// starts with a YAML sign, is an error there (this app's reader is kinder). So a header the app saves is
// made safe by putting such a name or description in single quotes; a header that is already fine is
// never touched (a skill from Claude stays byte for byte).

fn needs_quotes(v: &str) -> bool {
    v.contains(": ") || v.contains(" #") || v.ends_with(':') || v.contains('\t')
        || v.starts_with(['-', '?', ':', ',', '[', ']', '{', '}', '#', '&', '*', '!', '|', '>', '%', '@', '`'])
}

/// The SKILL.md with its name/description quoted where Claude's YAML reader needs it; None = already fine.
pub fn claude_safe(text: &str) -> Option<String> {
    parse(text).ok()?;
    let bom = text.starts_with('\u{feff}');
    let t = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines: Vec<String> = t.split('\n').map(str::to_string).collect();
    let end = lines.iter().skip(1).position(|l| l.trim_end_matches('\r') == "---")? + 1;
    let mut changed = false;
    for i in 1..end {
        let l = lines[i].clone();
        let cr = if l.ends_with('\r') { "\r" } else { "" };
        let body = l.trim_end_matches('\r');
        let Some((k, v)) = body.split_once(':') else { continue };
        if k != "name" && k != "description" { continue; }
        let v = v.trim();
        let next_indented = lines.get(i + 1).is_some_and(|n| n.starts_with([' ', '\t']) && i + 1 < end);
        if v.is_empty() || v.starts_with(['"', '\'']) || next_indented || !needs_quotes(v) { continue; }
        lines[i] = format!("{k}: '{}'{cr}", v.replace('\'', "''"));
        changed = true;
    }
    if !changed { return None; }
    let out = format!("{}{}", if bom { "\u{feff}" } else { "" }, lines.join("\n"));
    // the same name and description as before, or nothing is changed
    let (a, b) = (parse(text).ok()?, parse(&out).ok()?);
    (a == b).then_some(out)
}
