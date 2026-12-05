//! Three more checks, the ones Claude itself uses when it judges a source (Ali, 2026-12-05: "I want
//! also the criteria you use"). All code, never the model:
//!
//! - **C1 copies count once** `same_origin` / `independent_sites`: two sites that carry the same
//!   article (one copied the other, or both took a press release) are one voice, not two. A number
//!   is "✓✓" only when two *independent* pages hold it.
//! - **C2 the exact thing** `other_thing`: a number in the answer about "LTM 1100-4.2" must be next
//!   to "LTM 1100-4.2" in the page, not next to "LTM 1100-5.2" (same family, another model).
//! - **C3 "up to", "about", "from" kept** `dropped_qualifier`: "up to 100 t" in the page must not
//!   become a plain "100 t" in the answer; "from €395,000" must not become "€395,000".

use crate::research::plain;
use std::collections::HashSet;

/// A text cleaned for comparing: invisible marks dropped, Arabic letters unified, Eastern digits →
/// 0-9, lower case; each char keeps whether it was a capital letter.
fn fold(text: &str) -> Vec<(char, bool)> {
    let mut out = Vec::with_capacity(text.len());
    let mut buf = [0u8; 4];
    for c in text.chars() {
        let up = c.is_uppercase();
        let c = if matches!(c, '\u{00A0}' | '\u{202F}' | '\u{2009}' | '\t') { ' ' } else { c };
        for l in crate::jobs::clean(c.encode_utf8(&mut buf)).chars() { out.push((l, up)); }
    }
    out
}

fn chars(f: &[(char, bool)]) -> Vec<char> { f.iter().map(|x| x.0).collect() }

// ---------- C1: copies count once ----------

/// Words of a page for comparing pages: letters and digits only.
fn page_words(text: &str) -> Vec<String> {
    crate::jobs::clean(text).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// Runs of 8 words in a row.
pub const SHINGLE: usize = 8;
/// Share of the shorter page's 8-word runs that must be in the other page to call it a copy.
pub const COPY_SHARE: f64 = 0.5;
/// Pages with fewer runs than this are too short to call copies (a table row, a title).
pub const MIN_RUNS: usize = 12;

fn shingles(text: &str) -> HashSet<u64> {
    use std::hash::{Hash, Hasher};
    let w = page_words(text);
    let mut out = HashSet::new();
    if w.len() < SHINGLE { return out; }
    for win in w.windows(SHINGLE) {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        win.hash(&mut h);
        out.insert(h.finish());
    }
    out
}

/// Is one page (mostly) a copy of the other? Half of the shorter page's 8-word runs appear in the
/// longer one. Different wording of the same fact is *not* a copy: that is real agreement.
pub fn same_origin(a: &str, b: &str) -> bool {
    let (sa, sb) = (shingles(a), shingles(b));
    let (small, big) = if sa.len() <= sb.len() { (&sa, &sb) } else { (&sb, &sa) };
    if small.len() < MIN_RUNS { return false; }
    let shared = small.iter().filter(|h| big.contains(h)).count();
    shared as f64 >= small.len() as f64 * COPY_SHARE
}

/// How many independent voices hold a number: pages of the same site are one (B2), and pages
/// that are copies of each other are one (C1). `pages` = (source number, address, text).
pub fn independent_sites(found_in: &[usize], pages: &[(usize, String, String)]) -> usize {
    let got: Vec<&(usize, String, String)> = found_in.iter().filter_map(|n| pages.iter().find(|p| p.0 == *n)).collect();
    // union-find over the pages that hold it
    let mut group: Vec<usize> = (0..got.len()).collect();
    fn top(g: &mut [usize], i: usize) -> usize { let mut i = i; while g[i] != i { g[i] = g[g[i]]; i = g[i]; } i }
    for i in 0..got.len() {
        for j in i + 1..got.len() {
            let same = crate::trust::site_key(&got[i].1) == crate::trust::site_key(&got[j].1) || same_origin(&got[i].2, &got[j].2);
            if same { let (a, b) = (top(&mut group, i), top(&mut group, j)); group[a] = b; }
        }
    }
    let mut tops: Vec<usize> = (0..got.len()).map(|i| top(&mut group, i)).collect();
    tops.sort();
    tops.dedup();
    tops.len()
}

/// U9 on screen: each page that copies an earlier one, as (copy, original), e.g. (3, 2) =
/// "[3] is a copy of [2]". Pages are compared in their own order; a page is named a copy once,
/// of the first page it copies. Empty pages are never copies.
pub fn copies(pages: &[(usize, String, String)]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (j, b) in pages.iter().enumerate() {
        if b.2.trim().is_empty() { continue; }
        if let Some(a) = pages[..j].iter().find(|a| !a.2.trim().is_empty() && same_origin(&a.2, &b.2)) { out.push((b.0, a.0)); }
    }
    out
}

// ---------- C2: the exact thing ----------

/// Letters before a number that are words or money, never a model's name.
const NOT_CODE: &[&str] = &[
    "up", "to", "at", "from", "about", "max", "min", "ca", "approx", "usd", "eur", "egp", "sar", "aed", "gbp", "try", "kwd", "qar", "kg", "km",
    "hp", "kw", "mm", "cm", "and", "or", "the", "in", "on", "for", "new", "used", "year", "ton", "tons", "is", "of", "by", "only", "over", "under",
    "page", "no", "nr", "id", "ref", "tel", "fax", "box", "ad", "bc", "am", "pm", "vs", "per", "net", "vat", "tax", "q", "h", "rs", "le", "with", "than",
];

/// A model's name in a text, e.g. "LTM 1100-4.2", "GMK5250L", "QY25K", "AC 100-4L".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    /// "LTM1100-4.2": capitals, no space or hyphen between the letters and the first digits.
    pub key: String,
    /// "LTM": the family.
    pub family: String,
    /// Where it is in the folded text (char positions).
    pub start: usize,
    pub end: usize,
}

fn codes_in(f: &[(char, bool)]) -> Vec<Code> {
    let c = chars(f);
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let starts = c[i].is_ascii_alphabetic() && (i == 0 || !c[i - 1].is_ascii_alphanumeric());
        if !starts { i += 1; continue; }
        let s = i;
        let mut j = i;
        while j < c.len() && c[j].is_ascii_alphabetic() { j += 1; }
        let letters: String = c[s..j].iter().collect();
        let n = j - s;
        let all_caps = f[s..j].iter().all(|x| x.1);
        let attached = j < c.len() && c[j].is_ascii_digit();
        let mut k = j;
        // "LTM 1100", "LTM-1100", "LTM  1100" (extra spaces), "LTM - 1100"
        if !attached { let g = k; while k < c.len() && (c[k] == ' ' || c[k] == '-') && k - g < 3 { k += 1; } }
        let digits_from = k;
        while k < c.len() && c[k].is_ascii_digit() { k += 1; }
        let nd = k - digits_from;
        let ok = (2..=5).contains(&n) && (1..=5).contains(&nd) && (all_caps || attached) && !NOT_CODE.contains(&letters.as_str())
            // a year after a word is not a model ("May 2024")
            && !(nd == 4 && !attached && c[digits_from..k].iter().collect::<String>().starts_with(['1', '2']) && !all_caps);
        if !ok { i = j.max(i + 1); continue; }
        let mut key = format!("{}{}", letters.to_uppercase(), c[digits_from..k].iter().collect::<String>());
        // tails, in any order: "-4.2", "/2", ".1", letters stuck on ("L", "G-4", "L-1", "KA")
        loop {
            if k < c.len() && c[k].is_ascii_alphabetic() {
                let t0 = k;
                while k < c.len() && c[k].is_ascii_alphabetic() && k - t0 < 3 { k += 1; }
                if k < c.len() && c[k].is_ascii_alphabetic() { k = t0; break; } // a longer word stuck on: not a model
                key.push_str(&c[t0..k].iter().collect::<String>().to_uppercase());
            } else if k + 1 < c.len() && matches!(c[k], '-' | '.' | '/') && c[k + 1].is_ascii_alphanumeric() {
                let t0 = k;
                let mut t = k + 1;
                while t < c.len() && c[t].is_ascii_alphanumeric() && t - (k + 1) < 4 { t += 1; }
                if t < c.len() && c[t].is_ascii_alphanumeric() { break; } // "-2024x…": too long for a model tail
                key.push_str(&c[t0..t].iter().collect::<String>().to_uppercase());
                k = t;
            } else { break; }
            if key.len() > 16 { break; }
        }
        if k < c.len() && c[k].is_alphanumeric() && c[k].is_ascii() { i = j.max(i + 1); continue; }
        out.push(Code { key, family: letters.to_uppercase(), start: s, end: k });
        i = k;
    }
    out
}

/// The models named in a text.
pub fn codes(text: &str) -> Vec<Code> { codes_in(&fold(text)) }

/// A number with where it stands, outside any model's name.
#[derive(Clone, Debug)]
struct At { plain: String, start: usize, end: usize }

fn numbers_at(f: &[(char, bool)], skip: &[Code]) -> Vec<At> {
    let c = chars(f);
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if !c[i].is_ascii_digit() || (i > 0 && (c[i - 1].is_alphanumeric())) { i += 1; continue; }
        let s = i;
        while i < c.len() && (c[i].is_ascii_digit() || matches!(c[i], ',' | '.' | '٬' | '٫') && c.get(i + 1).is_some_and(|d| d.is_ascii_digit())) { i += 1; }
        if (s > 0 && c[s - 1] == '[' && c.get(i) == Some(&']')) || skip.iter().any(|k| s >= k.start && s < k.end) { continue; }
        let shown: String = c[s..i].iter().collect();
        out.push(At { plain: plain(&shown), start: s, end: i });
    }
    out
}

/// How far before a number its model may be named (chars), and after it.
pub const BEFORE: usize = 160;
pub const AFTER: usize = 60;

/// The model a number in a page is about: the nearest name before it (within `BEFORE`), else the
/// nearest after it (within `AFTER`), on the same line.
fn model_of(c: &[char], codes: &[Code], at: &At) -> Option<usize> {
    let line_start = c[..at.start].iter().rposition(|x| *x == '\n').map_or(0, |p| p + 1);
    let line_end = c[at.end..].iter().position(|x| *x == '\n').map_or(c.len(), |p| at.end + p);
    let before = codes.iter().enumerate().filter(|(_, k)| k.end <= at.start && at.start - k.end <= BEFORE && k.start >= line_start).max_by_key(|(_, k)| k.end);
    if let Some((i, _)) = before { return Some(i); }
    codes.iter().enumerate().filter(|(_, k)| k.start >= at.end && k.start - at.end <= AFTER && k.end <= line_end).min_by_key(|(_, k)| k.start).map(|(i, _)| i)
}

/// C2: is a number the answer gives for model X found in the cited pages only next to another
/// model of the same family? Returns that other model ("LTM1100-5.2"). `asked` = the models the
/// sentence names, or if none, the ones Ali's question names.
pub fn other_thing(sentence: &str, question: &str, pages: &[&str]) -> Option<(String, String)> {
    let fs = fold(sentence);
    let s_codes = codes_in(&fs);
    let asked: Vec<Code> = if s_codes.is_empty() { codes(question) } else { s_codes.clone() };
    if asked.is_empty() { return None; }
    let paged: Vec<(Vec<char>, Vec<Code>, Vec<At>)> = pages.iter().map(|p| { let f = fold(p); let k = codes_in(&f); let n = numbers_at(&f, &k); (chars(&f), k, n) }).collect();
    for n in numbers_at(&fs, &s_codes) {
        let mut fine = false;
        let mut other: Option<String> = None;
        for (c, k, nums) in &paged {
            for at in nums.iter().filter(|a| a.plain == n.plain) {
                match model_of(c, k, at) {
                    Some(m) if asked.iter().any(|a| a.family == k[m].family) => {
                        if asked.iter().any(|a| a.key == k[m].key) { fine = true; } else if other.is_none() { other = Some(k[m].key.clone()); }
                    }
                    // no model next to it, or one of another family (an engine, a part): can't tell
                    _ => fine = true,
                }
            }
        }
        if !fine { if let Some(o) = other { return Some((shown_of(&fs, &n), o)); } }
    }
    None
}

fn shown_of(f: &[(char, bool)], a: &At) -> String { f[a.start..a.end].iter().map(|x| x.0).collect() }

// ---------- C3: "up to", "about", "from" kept ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qual {
    /// up to, max, at most, حتى، لحد، أقصى
    UpTo,
    /// about, around, approximately, حوالي، تقريبا
    About,
    /// from, starting at, ابتداءً من، بداية من
    From,
}

impl Qual {
    pub fn code(self) -> &'static str { match self { Qual::UpTo => "up_to", Qual::About => "about", Qual::From => "from" } }
}

// cleaned spelling (أ→ا, ى→ي, ة→ه), lower case; phrases are matched word by word
const UPTO: &[&str] = &[
    "up to", "upto", "max", "max.", "maximum", "at most", "a maximum of", "not more than", "no more than", "as much as", "as high as",
    "حتي", "لحد", "لغايه", "يصل الي", "يصل لي", "تصل الي", "تصل لي", "يصل ل", "بحد اقصي", "كحد اقصي", "حد اقصي", "اقصي", "الاقصي", "اقصاه", "لا يزيد عن", "ما يزيدش عن", "مايزيدش عن",
];
const ABOUT: &[&str] = &[
    "about", "around", "approximately", "approx", "approx.", "roughly", "circa", "ca.", "~", "nearly", "some", "almost", "estimated", "an estimated",
    "حوالي", "حوالى", "تقريبا", "بالتقريب", "نحو", "قرابه", "في حدود", "فى حدود", "حدود", "يقارب", "تقارب", "ما يقارب",
];
const FROM: &[&str] = &[
    "starting at", "starting from", "starts at", "starts from", "from only", "prices from", "price from", "from just", "as low as", "at least", "min.", "minimum",
    "ابتداء من", "ابتداءا من", "بداية من", "بدايه من", "بدءا من", "يبدا من", "تبدا من", "يبدأ من", "تبدأ من", "اقل سعر", "ادني", "علي الاقل", "ع الاقل",
];

fn lists() -> [(Qual, &'static [&'static str]); 3] { [(Qual::UpTo, UPTO), (Qual::About, ABOUT), (Qual::From, FROM)] }

/// A page folded for C3: its chars, its words with positions, its numbers.
type Paged = (Vec<char>, Vec<(String, usize, usize)>, Vec<At>);

/// Words of a folded text with their char positions (letters, digits and "~" "." kept in a word).
fn words_at(c: &[char]) -> Vec<(String, usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '~' { out.push(("~".into(), i, i + 1)); i += 1; continue; }
        if !c[i].is_alphanumeric() { i += 1; continue; }
        let s = i;
        while i < c.len() && (c[i].is_alphanumeric() || (c[i] == '.' && i > s && c[s..i].iter().all(|x| x.is_alphabetic()) && c.get(i + 1).is_none_or(|n| !n.is_alphanumeric()))) { i += 1; }
        let mut w: String = c[s..i].iter().collect();
        // the full stop stays only on short forms ("max.", "ca."); "more." at a sentence end is "more"
        if w.ends_with('.') && !matches!(w.as_str(), "max." | "min." | "ca." | "approx.") { w.pop(); }
        out.push((w, s, i));
    }
    out
}

/// The kind of "up to / about / from" right before a number (within 4 words, nothing but money or
/// unit signs between), if any.
fn qual_before(c: &[char], words: &[(String, usize, usize)], at: &At) -> Option<Qual> {
    let idx = words.iter().position(|w| w.1 >= at.start)?;
    // words before the number; currency signs or codes (€, $, EUR, جنيه) may stand between
    let mut prev: Vec<&str> = Vec::new();
    let mut k = idx;
    while k > 0 && prev.len() < 4 {
        k -= 1;
        let w = words[k].0.as_str();
        // stop at a sentence end between them
        if c[words[k].2..words[k + 1].1.min(at.start).max(words[k].2)].iter().any(|x| matches!(x, '.' | '!' | '?' | '\n' | ';' | ':' | '|')) && words[k].0 != "max." && words[k].0 != "ca." && words[k].0 != "min." && words[k].0 != "approx." { break; }
        prev.insert(0, w);
    }
    // drop money/unit words right before the number
    // money before the number ("€395,000", "EUR 395,000") or right after it ("395,000 €", "395,000 جنيه")
    let sign = |x: &char| matches!(x, '€' | '$' | '£');
    let after_word = words.iter().find(|w| w.1 >= at.end).map(|w| w.0.as_str());
    let mut money = c[..at.start].iter().rev().take_while(|x| !x.is_alphanumeric()).any(sign)
        || c[at.end..].iter().take_while(|x| !x.is_alphanumeric()).any(sign)
        || after_word.is_some_and(|w| MONEY.contains(&w) && c[at.end..].iter().take_while(|x| !x.is_alphanumeric()).all(|x| *x == ' '));
    while let Some(l) = prev.last() { if MONEY.contains(l) { prev.pop(); money = true; } else { break; } }
    // a bare "from" counts only before money ("from €395,000"), never in "from 2019 to 2024"
    if money && prev.last() == Some(&"from") { return Some(Qual::From); }
    // a "~" stuck to the number
    if at.start > 0 && (c[at.start - 1] == '~' || (at.start > 1 && c[at.start - 1] == ' ' && c[at.start - 2] == '~')) { return Some(Qual::About); }
    let tail = prev.join(" ");
    for (q, list) in lists() {
        if list.iter().any(|p| tail == *p || tail.ends_with(&format!(" {p}"))) { return Some(q); }
    }
    None
}

/// The kind of qualifier after a number ("100 t max", "100 طن تقريبا", "€395,000 and up").
fn qual_after(words: &[(String, usize, usize)], at: &At) -> Option<Qual> {
    let idx = words.iter().position(|w| w.1 >= at.end)?;
    let next: Vec<&str> = words[idx..].iter().take(4).map(|w| w.0.as_str()).collect();
    for n in 0..next.len() {
        let w = next[n];
        let two = next.get(n + 1).map(|x| format!("{w} {x}"));
        if matches!(w, "max" | "max." | "maximum" | "اقصي" | "بالاكتر" | "بالاكثر" | "maximal") || two.as_deref() == Some("at most") || two.as_deref() == Some("كحد اقصي") || two.as_deref() == Some("حد اقصي") { return Some(Qual::UpTo); }
        if matches!(w, "approx" | "approx." | "approximately" | "roughly" | "تقريبا" | "بالتقريب" | "ish") { return Some(Qual::About); }
        if two.as_deref() == Some("and up") || two.as_deref() == Some("or more") || two.as_deref() == Some("and above") || two.as_deref() == Some("او اكتر") || two.as_deref() == Some("او اكثر") || two.as_deref() == Some("وانت طالع") || matches!(w, "فاكتر" | "فاكثر" | "فما" | "+") { return Some(Qual::From); }
        // only a unit may come before it ("100 t max")
        if !UNIT.contains(&w) && !MONEY.contains(&w) { break; }
    }
    None
}

const MONEY: &[&str] = &["€", "$", "£", "eur", "euro", "euros", "usd", "egp", "le", "l.e", "sar", "aed", "جنيه", "جنيها", "ج", "دولار", "يورو", "ريال", "درهم", "us"];
const UNIT: &[&str] = &["t", "ton", "tons", "tonnes", "tonne", "طن", "m", "meter", "meters", "metres", "متر", "kg", "كجم", "كيلو", "km", "hp", "kw", "حصان", "€", "$", "eur", "usd", "egp", "جنيه", "يورو", "دولار", "l", "liters", "لتر", "mph", "km/h", "%"];

/// Every qualifier kind written at a number (before or after it).
fn qual_at(c: &[char], w: &[(String, usize, usize)], at: &At) -> Option<Qual> { qual_before(c, w, at).or_else(|| qual_after(w, at)) }

/// C3: a number that every cited page gives only with "up to / about / from", while the answer's
/// sentence gives it plain (or with another kind). Returns (the number as the answer wrote it, the
/// page's kind). A number that some page gives plain is fine.
pub fn dropped_qualifier(sentence: &str, pages: &[&str]) -> Option<(String, Qual)> {
    let fs = fold(sentence);
    let cs = chars(&fs);
    let sw = words_at(&cs);
    let s_codes = codes_in(&fs);
    let paged: Vec<Paged> = pages.iter().map(|p| {
        let f = fold(p);
        let k = codes_in(&f);
        let c = chars(&f);
        let w = words_at(&c);
        (c, w, numbers_at(&f, &k))
    }).collect();
    for n in numbers_at(&fs, &s_codes) {
        let mut kinds: Vec<Option<Qual>> = Vec::new();
        for (c, w, nums) in &paged {
            for at in nums.iter().filter(|a| a.plain == n.plain) { kinds.push(qual_at(c, w, at)); }
        }
        if kinds.is_empty() || kinds.iter().any(|k| k.is_none()) { continue; }
        let page_kind = kinds[0].unwrap();
        if kinds.iter().any(|k| *k != Some(page_kind)) { continue; } // pages disagree on the kind: can't tell
        if qual_at(&cs, &sw, &n) != Some(page_kind) { return Some((shown_of(&fs, &n), page_kind)); }
    }
    None
}
