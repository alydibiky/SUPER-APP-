//! Instant answers by code, before any model: when a message is only a calculation or a unit
//! conversion ("how much is 15000 * 1.14", "احسب ١٥٠٠٠ × ١٫١٤", "حوّل 3 فدان الى متر مربع"),
//! the calculator answers exactly, in milliseconds, and says it was computed by code.
//! A normal sentence is never caught: the message must hold a number AND an operation (+ − × ÷ ^ %,
//! "of", or a conversion word), and nothing but the calculation once the polite words are taken off.

use crate::calc::{calculate, CalcResult};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quick {
    /// The exact (or clearly rounded) answer, and the calculation it came from.
    Answer { expr: String, value: String, exact: bool },
    /// The calculation can be read two ways (ton, kilo, a comma, a percent): ask instead of guessing.
    Ask { expr: String, error: &'static str, detail: String },
}

// Polite words around a calculation (lower-case; Arabic as typed, compared after removing marks).
const BEFORE: &[&str] = &[
    "what is", "what's", "whats", "how much is", "how many is", "calculate", "calc", "compute", "convert", "please", "pls", "solve", "evaluate",
    "احسب", "احسبلي", "احسب لي", "حول", "حوّل", "حولي", "حوللي", "كام", "قد ايه", "ناتج", "لو سمحت", "من فضلك", "يعني ايه", "عايز اعرف",
    "momken te7seb", "e7seb", "7awel",
];
const AFTER: &[&str] = &["?", "؟", "=", "= ?", "=?", "please", "pls", "thanks", "يساوي كام", "بكام", "كام", "لو سمحت", "من فضلك", "!", ".", "يساوي"];
const CONVERT: &[&str] = &[" to ", " in ", " into ", " الى ", " إلى ", " الي ", " لـ", " ل ", " بال"];

fn strip_marks(s: &str) -> String {
    s.chars().filter(|c| !matches!(*c, '\u{064B}'..='\u{065F}' | '\u{0640}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}' | '\u{061C}')).collect()
}

/// Take the polite words off both ends (repeatedly), keeping the calculation itself as written.
pub fn core(text: &str) -> String {
    let mut s = strip_marks(text).split_whitespace().collect::<Vec<_>>().join(" ");
    loop {
        let before = s.clone();
        let low = s.to_lowercase();
        for w in BEFORE {
            if low.starts_with(w) && low[w.len()..].starts_with([' ', ':', ',', '،']) {
                s = s[w.len()..].trim_start_matches([' ', ':', ',', '،']).to_string();
                break;
            }
        }
        let low = s.to_lowercase();
        for w in AFTER {
            if low.ends_with(w) && s.len() > w.len() {
                s = s[..s.len() - w.len()].trim_end().to_string();
                break;
            }
        }
        if s == before { return s; }
    }
}

fn looks_like_maths(c: &str) -> bool {
    let digit = c.chars().any(|ch| ch.is_ascii_digit() || ('٠'..='٩').contains(&ch) || ('۰'..='۹').contains(&ch));
    let op = c.chars().any(|ch| "+-*/^×÷%−".contains(ch)) || c.to_lowercase().contains(" of ") || CONVERT.iter().any(|w| c.contains(w));
    // A calculation is short: at most 8 words of letters (units and conversion words).
    let letter_words = c.split_whitespace().filter(|w| w.chars().any(char::is_alphabetic)).count();
    digit && op && letter_words <= 8 && !looks_like_date_or_phone(c)
}

/// "2026-12-03", "3/12/2026", "010-1234-5678": numbers joined by two or more - or / are dates or
/// phone numbers, never a subtraction (2026 − 12 − 3 would be a wrong "answer").
fn looks_like_date_or_phone(c: &str) -> bool {
    c.split_whitespace().any(|tok| {
        let seps = tok.chars().filter(|ch| *ch == '-' || *ch == '/').count();
        seps >= 2 && tok.chars().all(|ch| ch.is_ascii_digit() || ('٠'..='٩').contains(&ch) || ch == '-' || ch == '/')
    })
}

/// The instant answer for `text`, or None if it is not only a calculation (then the model answers).
pub fn quick(text: &str) -> Option<Quick> {
    let c = core(text);
    if !looks_like_maths(&c) { return None; }
    let r: CalcResult = calculate(&c);
    if r.ok { return Some(Quick::Answer { expr: c, value: r.value, exact: r.exact }); }
    match r.error {
        "ambiguous_ton" | "ambiguous_kilo" | "ambiguous_comma" | "ambiguous_percent" => Some(Quick::Ask { expr: c, error: r.error, detail: r.detail }),
        _ => None, // not a clean calculation: the model reads it
    }
}
