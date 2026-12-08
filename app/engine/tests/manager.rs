//! The router's manager: reading the loaded model's one-word answer. 10,000 HARD answers made from random
//! parts (spellings, wrappers, thinking parts, direction marks, emoji, Arabic, line breaks, cut-offs, two
//! names) against a separate calculation; held-out seeds; and `decide` (code wins when sure).
use std::collections::HashSet;
use superapp_engine::choose::Job;
use superapp_engine::jobs::Detected;
use superapp_engine::manager::{decide, messages, parse};
use superapp_engine::rng::Rng;

const JOBS: [Job; 5] = [Job::General, Job::EgyptianArabic, Job::Coding, Job::Search, Job::Photos];

fn spell(r: &mut Rng, j: Job) -> String {
    let base: &[&str] = match j {
        Job::General => &["General", "general", "GENERAL", "General "],
        Job::EgyptianArabic => &["EgyptianArabic", "Egyptian Arabic", "egyptian_arabic", "EGYPTIAN-ARABIC", "Egyptian\nArabic", "egyptianarabic"],
        Job::Coding => &["Coding", "coding", "CODING"],
        Job::Search => &["Search", "search", "SEARCH"],
        Job::Photos => &["Photos", "photos", "PHOTOS"],
        _ => unreachable!(),
    };
    base[r.range(0, base.len() as u64 - 1) as usize].to_string()
}

/// Words around the name that never contain a job name.
const BEFORE: [&str; 10] = ["", "", "Job: ", "**", "`", "The answer is ", "\u{200f}", "الفئة: ", "  \n", "→ "];
const AFTER: [&str; 10] = ["", "", "**", ".", "`", " 🙂", "\n", " (sure)", "\u{200e}", "!"];
const THINK: [&str; 4] = [
    "<think>It mentions code and Search maybe, or General.</think>",
    "<think>عايز = Egyptian Arabic? or Photos</think>\n",
    "<think></think>",
    "",
];

/// 0–5 random words that are never a job name (English, Arabic, Franco, emoji, digits).
// "Generally", "research", "decoding", "photoshop" hold a name inside a longer word: only whole words count.
const FILL: [&str; 20] = ["I", "think", "it's", "clearly", "هذا", "سؤال", "ده", "3ayez", "٣", "42", "🙂", "ok", "so", "answer", "->", "category", "Generally,", "research", "decoding", "photoshop"];
fn filler(r: &mut Rng) -> (String, u64) {
    let n = r.range(0, 5);
    let words: Vec<&str> = (0..n).map(|_| FILL[r.range(0, FILL.len() as u64 - 1) as usize]).collect();
    let sep = [" ", "  ", "\n", " \u{200f}"][r.range(0, 3) as usize];
    (if n == 0 { String::new() } else { format!("{}{sep}", words.join(" ")) }, n)
}
/// Random upper/lower case per letter ("cOdInG").
fn mixed_case(r: &mut Rng, s: &str) -> String {
    if r.chance(60) { return s.to_string(); }
    s.chars().map(|c| if r.chance(50) { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() }).collect()
}

fn one(r: &mut Rng) -> (String, Option<Job>, String) {
    let shape = r.range(0, 9);
    let j = JOBS[r.range(0, 4) as usize];
    let w = |r: &mut Rng, xs: &[&str]| xs[r.range(0, xs.len() as u64 - 1) as usize].to_string();
    match shape {
        // one name, with a wrapper and maybe a thinking part before it → that job
        0..=4 => {
            let (t, b, a) = (w(r, &THINK), w(r, &BEFORE), w(r, &AFTER));
            let (pre, pn) = filler(r);
            let (post, qn) = filler(r);
            let sp = spell(r, j);
            let name = mixed_case(r, &sp);
            let gap = [" ", "\n", " \u{200e}", "  "][r.range(0, 3) as usize]; // a model never glues the name to the next word
            (format!("{t}{pre}{b}{name}{a}{gap}{post}"), Some(j), format!("one:{t}:{b}:{a}:{pn}:{qn}:{name}:{gap}"))
        }
        // the same name twice → still that job
        5 => { let s = spell(r, j); (format!("{s} — {}", s.to_lowercase()), Some(j), format!("twice:{s}")) }
        // two different names → not trusted
        6 => {
            let k = JOBS[(JOBS.iter().position(|x| *x == j).unwrap() + 1 + r.range(0, 3) as usize) % 5];
            { let (a, b) = (spell(r, j), spell(r, k)); (format!("{a} or {b}"), None, format!("two:{a}:{b}")) }
        }
        // cut off while still thinking, or cut inside the name → not trusted
        7 => {
            let full = spell(r, j).trim().to_string();
            let n = full.chars().count();
            let cut: String = full.chars().take(r.range(1, n as u64 - 1) as usize).collect();
            if r.chance(50) { (format!("<think>maybe {full}"), None, format!("thinking_cut:{full}")) } else { (cut.clone(), None, format!("name_cut:{cut}")) }
        }
        // no name at all (empty, Arabic, "Arabic" alone, Second opinion)
        _ => (w(r, &["", "  ", "مصري", "Arabic", "SecondOpinion", "عربي عامي", "I don't know", "😅", "Egyptian"]), None, "none".into()),
    }
}

/// Random words before and after any answer (never a job name), so every kind gets many shapes.
fn wrap(r: &mut Rng, (ans, want, shape): (String, Option<Job>, String)) -> (String, Option<Job>, String) {
    if shape.starts_with("one:") || shape.starts_with("name_cut") { return (ans, want, shape); } // a cut name must stay at the end
    let (pre, pn) = filler(r);
    let (post, qn) = filler(r);
    (format!("{pre}{ans} {post}"), want, format!("{shape}:{pn}:{qn}:{}", pre.len() + post.len()))
}

fn run(seed: u64, n: u64) -> (Vec<String>, usize) {
    let mut bad = Vec::new();
    let mut shapes = HashSet::new();
    for s in seed..seed + n {
        let mut r = Rng::new(s);
        let o = one(&mut r);
        let (ans, want, shape) = wrap(&mut r, o);
        shapes.insert(shape);
        let got = parse(&ans);
        if got != want { bad.push(format!("seed {s}: {ans:?} → {got:?}, want {want:?}")); }
    }
    (bad, shapes.len())
}

#[test]
fn manager_answers_10k_hard() {
    let (bad, shapes) = run(1, 10_000);
    println!("manager 10k HARD: {} wrong, {} shapes ({:.1} %)", bad.len(), shapes, shapes as f64 / 100.0);
    assert!(bad.is_empty(), "{:#?}", &bad[..bad.len().min(8)]);
    assert!(shapes >= 6_000, "too few shapes: {shapes}");
}

#[test]
fn manager_answers_held_out() {
    let (bad, _) = run(5_000_001, 10_000);
    assert!(bad.is_empty(), "{:#?}", &bad[..bad.len().min(8)]);
}

#[test]
fn code_wins_when_sure_else_manager_else_guess() {
    let d = |job, sure| Detected { job, sure, why: vec![] };
    assert_eq!(decide(&d(Job::Coding, true), Some(Job::General)), (Job::Coding, "code"));
    assert_eq!(decide(&d(Job::General, false), Some(Job::EgyptianArabic)), (Job::EgyptianArabic, "manager"));
    assert_eq!(decide(&d(Job::General, false), None), (Job::General, "code_guess"));
    // the manager is given Ali's words as he typed them, cut at 1,500 characters
    let m = messages(&"ك".repeat(4000));
    assert_eq!(m[1].content.chars().count(), 1500);
    assert!(m[0].content.contains("EgyptianArabic"));
}
