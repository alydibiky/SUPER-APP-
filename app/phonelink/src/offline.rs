//! What the phone keeps for use with no connection (Ali's F5 / U5, OK 2026-12-08): the chats, and the libraries
//! Ali chooses, so with no internet or the laptop off the app still opens, old chats can be read and the saved
//! libraries searched. Answering a NEW question needs the laptop's models, so it waits in the queue.
//!
//! The laptop builds the copy: every passage arrives with its search words already worked out by the library's own
//! rules (`library.py` `words`). The phone only cleans what Ali types, with the same rules written again here; a
//! test runs both on thousands of messy strings and they must give the same words.

use serde::{Deserialize, Serialize};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passage {
    pub book: String,
    /// the page as the book shows it ("187", "iv")
    pub page: String,
    pub text: String,
    /// the folded, stemmed words (from the laptop)
    pub words: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedLib { pub name: String, pub passages: Vec<Passage> }

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn { pub who: String, pub text: String }

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedChat { pub id: String, pub title: String, pub updated_ms: u64, pub turns: Vec<Turn> }

/// Everything kept on the phone, with when it was last brought up to date ("updated 17:20").
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved { pub updated_ms: u64, pub chats: Vec<SavedChat>, pub libs: Vec<SavedLib> }

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Hit { pub lib: String, pub book: String, pub page: String, pub text: String, pub score: usize }

fn is_tashkeel(c: char) -> bool {
    // exactly library.py _TASHKEEL: U+0610–061A, U+064B–065F, U+0670, U+06D6–06ED, tatweel U+0640
    matches!(c, '\u{610}'..='\u{61A}' | '\u{64B}'..='\u{65F}' | '\u{670}' | '\u{6D6}'..='\u{6ED}' | '\u{640}')
}

fn is_hidden(c: char) -> bool {
    // library.py _MARKS: direction marks, zero-width, soft hyphen, control letters
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}' | '\u{AD}'
        | '\u{0}'..='\u{8}' | '\u{B}' | '\u{C}' | '\u{E}'..='\u{1F}')
}

fn fold_letter(c: char) -> char {
    match c {
        'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
        'ى' | 'ئ' | 'ی' => 'ي',
        'ة' | 'ھ' => 'ه',
        'ؤ' => 'و',
        'ک' => 'ك',
        '٠'..='٩' => char::from_u32(c as u32 - 0x660 + '0' as u32).unwrap(),
        '۰'..='۹' => char::from_u32(c as u32 - 0x6F0 + '0' as u32).unwrap(),
        _ => c,
    }
}

/// library.py `fold`: NFKC, no hidden marks, spaces folded, no tashkeel, one shape per letter, Western digits, lower case.
pub fn fold(s: &str) -> String {
    let n: String = s.nfkc().filter(|c| !is_hidden(*c)).collect();
    let spaced = n.split_whitespace().collect::<Vec<_>>().join(" ");
    let f: String = spaced.chars().filter(|c| !is_tashkeel(*c)).map(fold_letter).collect();
    // Python's casefold; lower case is the same for Arabic and English letters
    f.chars().flat_map(|c| if c == 'ß' { vec!['s', 's'] } else { c.to_lowercase().collect::<Vec<_>>() }).collect()
}

fn is_arabic(w: &str) -> bool { w.chars().any(|c| ('\u{600}'..='\u{6FF}').contains(&c)) }

const PREFIXES: [&str; 8] = ["وبال", "وكال", "وال", "بال", "كال", "فال", "لل", "ال"];

/// library.py `stem`.
pub fn stem(w: &str) -> String {
    let len = w.chars().count();
    if is_arabic(w) {
        for p in PREFIXES {
            let pl = p.chars().count();
            if w.starts_with(p) && len - pl >= 3 { return w.chars().skip(pl).collect(); }
        }
        return w.to_string();
    }
    if w.chars().all(|c| c.is_ascii_digit()) { return w.to_string(); }
    let mut w = w.to_string();
    let n = w.chars().count();
    if n >= 5 && w.ends_with("ies") { return format!("{}y", &w[..w.len() - 3]); }
    if n >= 5 && ["xes", "zes", "ches", "shes", "sses"].iter().any(|e| w.ends_with(e)) {
        w.truncate(w.len() - 2);
    } else if n >= 4 && w.ends_with('s') && !w.ends_with("ss") && !w.ends_with("us") && !w.ends_with("is") {
        w.pop();
    }
    if w.chars().count() >= 6 && w.ends_with("ing") { w.truncate(w.len() - 3); }
    w
}

fn is_word_letter(c: char) -> bool { c.is_alphabetic() && !is_combining_mark(c) && !c.is_numeric() }

/// library.py `words`: numbers like 1,250.50 (commas dropped) and runs of letters, each stemmed.
pub fn words(s: &str) -> Vec<String> {
    let f: Vec<char> = fold(s).chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < f.len() {
        if f[i].is_ascii_digit() {
            let mut j = i;
            while j < f.len() && f[j].is_ascii_digit() { j += 1; }
            // (?:[.,][0-9]+)*
            while j + 1 < f.len() && (f[j] == '.' || f[j] == ',') && f[j + 1].is_ascii_digit() {
                j += 1;
                while j < f.len() && f[j].is_ascii_digit() { j += 1; }
            }
            out.push(stem(&f[i..j].iter().filter(|c| **c != ',').collect::<String>()));
            i = j;
        } else if is_word_letter(f[i]) {
            let mut j = i;
            while j < f.len() && is_word_letter(f[j]) { j += 1; }
            out.push(stem(&f[i..j].iter().collect::<String>()));
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// The word index (Task 19): word → the passages that hold it, built once when the saved copy is loaded, so a
/// search reads only the lists of the words asked instead of every word of every passage (50,000 passages:
/// 176 ms → about 1 ms per search, measured in tests/offline_search_big.rs). Each passage is listed once per word.
#[derive(Clone, Debug, Default)]
pub struct Index { post: std::collections::HashMap<String, Vec<(u32, u32)>> }

impl Index {
    pub fn new(saved: &Saved) -> Self {
        let mut post: std::collections::HashMap<String, Vec<(u32, u32)>> = Default::default();
        for (li, l) in saved.libs.iter().enumerate() {
            for (pi, p) in l.passages.iter().enumerate() {
                for w in &p.words {
                    let v = post.entry(w.clone()).or_default();
                    if v.last() != Some(&(li as u32, pi as u32)) { v.push((li as u32, pi as u32)); }
                }
            }
        }
        Self { post }
    }
}

/// Search the saved libraries (all, or one by name), weighing words the way the laptop's library does
/// (library.py `op_search`): a word counts log(passages / passages that have it), so a word the library never holds
/// ("where", "صفحة") counts for nothing and a rare one counts most. A passage's score is the share of the question's
/// weight it holds (shown as a percentage); best first, then the order of the books. At most `max` hits.
/// `index` must be `Index::new(saved)` of this same copy (build it again whenever the copy changes).
pub fn search_in(saved: &Saved, index: &Index, question: &str, lib: Option<&str>, max: usize) -> Vec<Hit> {
    let mut q = words(question);
    q.sort(); q.dedup();
    let chosen: Vec<bool> = saved.libs.iter().map(|l| lib.is_none_or(|n| n == l.name)).collect();
    let total: usize = saved.libs.iter().zip(&chosen).filter(|(_, c)| **c).map(|(l, _)| l.passages.len()).sum();
    if q.is_empty() || total == 0 { return vec![]; }
    let empty = vec![];
    let lists: Vec<Vec<(u32, u32)>> = q.iter().map(|w| index.post.get(w).unwrap_or(&empty).iter().copied().filter(|(li, _)| chosen[*li as usize]).collect()).collect();
    let weight: Vec<f64> = lists.iter().map(|v| if v.is_empty() { 0.0 } else { ((total as f64 + 1.0) / (v.len() as f64 + 0.5)).ln() }).collect();
    let full: f64 = weight.iter().sum();
    if full <= 0.0 { return vec![]; }
    // add each word's weight in the question's order, exactly as the full scan did, so the sums are the same.
    // One slot per passage (all libraries in order), so the slots are already in library-then-page order.
    let start: Vec<usize> = saved.libs.iter().scan(0, |n, l| { let s = *n; *n += l.passages.len(); Some(s) }).collect();
    let mut got = vec![0.0f64; saved.libs.iter().map(|l| l.passages.len()).sum()];
    for (v, wt) in lists.iter().zip(&weight) {
        for (li, pi) in v { got[start[*li as usize] + *pi as usize] += wt; }
    }
    let mut best: Vec<(usize, usize)> = got.iter().enumerate().filter(|(_, g)| **g > 0.0).map(|(k, g)| (k, (g / full * 100.0).round() as usize)).collect();
    // stable: equal scores keep the book order. Only the kept ones get their text copied.
    best.sort_by_key(|x| std::cmp::Reverse(x.1));
    best.truncate(max);
    best.into_iter().map(|(k, score)| {
        let li = start.partition_point(|s| *s <= k) - 1;
        let (l, p) = (&saved.libs[li], &saved.libs[li].passages[k - start[li]]);
        Hit { lib: l.name.clone(), book: p.book.clone(), page: p.page.clone(), text: p.text.clone(), score }
    }).collect()
}

/// One search with no index kept (builds it for this one question). For many searches keep an `Index`.
pub fn search(saved: &Saved, question: &str, lib: Option<&str>, max: usize) -> Vec<Hit> {
    search_in(saved, &Index::new(saved), question, lib, max)
}

/// Megabytes the copy takes on the phone (the settings line: "On the phone: 96.9 MB").
pub fn size_mb(saved: &Saved) -> f64 {
    (serde_json::to_vec(saved).map(|v| v.len()).unwrap_or(0) as f64 / 100_000.0).round() / 10.0
}
