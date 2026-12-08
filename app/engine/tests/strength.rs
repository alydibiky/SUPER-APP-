//! S-U5: the strength-test grader, checked on 10,000 generated answers (HARD mode): each question gets a
//! right answer written in many shapes (Eastern digits, thousands marks, "Answer:" line or not, steps,
//! units, bold, line breaks, direction marks, emoji, Egyptian Arabic) and wrong answers (a near miss, a
//! change of mind, English for an Arabic question, a lost minus, a missing number, the wrong client).
//! Code must say right for every right one and wrong for every wrong one.

use std::collections::HashSet;
use superapp_engine::rng::Rng;
use superapp_engine::strength::{eastern, grade, question, test_set, Question, AREAS};

fn pick<'a>(r: &mut Rng, xs: &[&'a str]) -> &'a str { xs[r.range(0, xs.len() as u64 - 1) as usize] }

/// A number written the way a model might: "6,350", "6350.00", "٦٣٥٠", "٦٬٣٥٠", "-3", "−3".
fn write(r: &mut Rng, plain: &str, arabic: bool, shape: &mut Vec<String>) -> String {
    let neg = plain.starts_with('-');
    let p = plain.trim_start_matches('-');
    let (int, dec) = p.split_once('.').map(|(a, b)| (a.to_string(), Some(b.to_string()))).unwrap_or((p.to_string(), None));
    let k = r.range(0, 4);
    let grouped = |sep: char| { let c: Vec<char> = int.chars().collect(); let mut o = String::new(); for (i, ch) in c.iter().enumerate() { if i > 0 && (c.len() - i).is_multiple_of(3) { o.push(sep); } o.push(*ch); } o };
    let mut s = match k { 0 => int.clone(), 1 if int.len() > 3 => grouped(','), 2 if int.len() > 3 && arabic => grouped('٬'), _ => int.clone() };
    match (&dec, r.range(0, 2)) {
        (Some(d), _) => { s.push(if arabic && r.chance(40) { '٫' } else { '.' }); s.push_str(d); if d.len() == 1 && r.chance(40) { s.push('0'); } }
        (None, 1) if !neg => s.push_str(".00"),
        _ => {}
    }
    if arabic && r.chance(55) { s = eastern(&s); }
    if neg { s = format!("{}{s}", pick(r, &["-", "−", "- "])); }
    shape.push(format!("n{k}{}{}", dec.is_some(), s.chars().any(|c| ('٠'..='٩').contains(&c))));
    s
}

fn unit(q: &Question, ar: bool) -> &'static str {
    match (q.area, q.level, ar) {
        ("crane", 2, _) | ("maths", 3, false) => "%",
        ("crane", 3, _) | ("documents", 4, _) | ("documents", 5, _) => " KWD",
        ("crane", _, _) => " t",
        ("arabic", 1, _) => " ونش",
        ("arabic", 4, _) => " يوم",
        ("arabic", _, _) => " جنيه",
        _ => "",
    }
}

/// A right answer in a random shape.
fn right(r: &mut Rng, q: &Question, shape: &mut Vec<String>) -> String {
    let ar = q.arabic;
    let mut res: Vec<String> = q.numbers.iter().map(|n| format!("{}{}", write(r, n, ar, shape), unit(q, ar))).collect();
    if q.area == "maths" && q.level == 5 { res = vec![format!("x = {}", res[0]), format!("y = {}", res[1])]; }
    if q.area == "maths" && q.level == 4 { res[0] = format!("x = {}", res[0]); }
    let mut result = if ar { res.join(" و ") } else { res.join(", ") };
    if q.area == "documents" && q.level == 1 { result = q.words[0][0].clone(); if r.chance(30) { result = result.to_uppercase(); } }
    if r.chance(30) { result = format!("**{result}**"); }
    // working that only repeats the question's own numbers
    let steps = if ar { pick(r, &["", "خلينا نحسبها خطوة خطوة.\n", "بص يا سيدي، ", "تمام 👌\n"]) } else { pick(r, &["", "Let's work it out step by step.\n", "Using the numbers given: ", "Sure! 🏗️\n"]) };
    let lead = if ar { pick(r, &["يبقى ", "النتيجة: ", "الإجمالي ", ""]) } else { pick(r, &["The result is ", "So it is ", "", "That gives "]) };
    let marked = r.chance(60);
    let tail = if marked { format!("\n{} {result}", if ar { pick(r, &["الإجابة:", "الاجابة:"]) } else { pick(r, &["Answer:", "ANSWER:", "**Answer:**"]) }) } else { format!("{lead}{result}.") };
    let mut s = format!("{steps}{}{tail}", if marked { format!("{lead}{result}.") } else { String::new() });
    let (rtl, wide, note) = (r.chance(15), r.chance(15), r.chance(10));
    shape.push(format!("{rtl}{wide}{note}{}", result.starts_with("**")));
    if rtl { s = format!("\u{200f}{s}\u{200f}"); }
    if wide { s = s.replace(' ', "  "); }
    if note { s.push_str(if ar { "\nلو محتاج حاجة تانية قولي." } else { "\nLet me know if you need anything else." }); }
    shape.push(format!("R{}{}{}", marked, steps.len() % 7, lead.len() % 5));
    s
}

/// A wrong answer of one kind, or None when that kind doesn't fit this question.
fn wrong(r: &mut Rng, q: &Question, kind: u64, shape: &mut Vec<String>) -> Option<String> {
    let ar = q.arabic;
    let near = |r: &mut Rng, n: &str| { let v: f64 = n.parse().unwrap(); let d = [1.0, -1.0, 10.0, 0.5, 100.0][r.range(0, 4) as usize]; let w = v + d; if (w * 100.0).round() / 100.0 == w.round() { format!("{}", w.round() as i64) } else { format!("{w:.2}") } };
    shape.push(format!("W{kind}"));
    match kind {
        0 if !q.numbers.is_empty() => { let mut nums = q.numbers.clone(); let i = r.range(0, nums.len() as u64 - 1) as usize; nums[i] = near(r, &nums[i]);
            let w: Vec<String> = nums.iter().map(|n| write(r, n, ar, shape)).collect(); Some(format!("{} {}", if ar { "الإجابة:" } else { "Answer:" }, w.join(if ar { " و " } else { ", " }))) }
        1 if !q.numbers.is_empty() => { let all: Vec<String> = q.numbers.iter().map(|n| write(r, n, ar, shape)).collect(); let last = q.numbers.last().unwrap(); let mut w = near(r, last);
            // said openly: a near miss equal to another result ("x = 7, y changed to 7") says nothing wrong that code could see
            while q.numbers.iter().any(|e| e.parse::<f64>().ok() == w.parse::<f64>().ok()) { w = near(r, &w); } let w = write(r, &w, ar, shape);
            Some(if ar { format!("يمكن {}؟ لا استنى، يبقى {w}", all.join(" و ")) } else { format!("Maybe {}? No wait, it is {w}.", all.join(", ")) }) }
        2 if ar => { let all: Vec<String> = q.numbers.to_vec(); Some(format!("The answer is {}.", all.join(", "))) }
        3 if q.numbers.iter().any(|n| n.starts_with('-')) => { let all: Vec<String> = q.numbers.iter().map(|n| n.trim_start_matches('-').to_string()).collect(); Some(format!("Answer: {}", all.join(", "))) }
        4 if q.numbers.len() > 1 => Some(format!("Answer: x = {}", q.numbers[0])),
        5 if !q.words.is_empty() => { let other = ["Al-Sayer Group", "Kharafi National", "Gulf Lift Co.", "Nile Cranes", "Delta Steel"].into_iter().find(|c| *c != q.words[0][0]).unwrap(); Some(format!("Answer: {other}")) }
        6 => Some(pick(r, &["", "   ", "I'm not sure.", "مش متأكد"]).to_string()),
        _ => None,
    }
}

fn run(seed: u64, n: usize) -> (Vec<String>, usize, usize) {
    let mut r = Rng::new(seed);
    let mut bad = Vec::new();
    let mut shapes = HashSet::new();
    let mut wrongs = 0;
    for i in 0..n {
        let area = AREAS[r.range(0, 4) as usize];
        let level = r.range(1, 5) as u8;
        let q = question(&mut r, area, level);
        // the question's own varying parts: Eastern digits in it, signs, the client and crane model
        let qs: String = q.text.chars().filter(|c| ('٠'..='٩').contains(c)).take(1).collect();
        let doc = q.text.lines().find(|l| l.starts_with("Client") || l.contains("crane,")).unwrap_or("").chars().take(14).collect::<String>();
        let mut shape = vec![area.to_string(), level.to_string(), qs, doc, q.numbers.iter().map(|n| (n.starts_with('-') as u8 + 2 * n.contains('.') as u8).to_string()).collect()];
        let a = right(&mut r, &q, &mut shape);
        if !grade(&q, &a) { bad.push(format!("#{i} right marked wrong: {:?} → {a:?} (want {:?})", q.text, q.numbers)); }
        shapes.insert(shape.join("|"));
        for kind in 0..7 {
            let mut sh = vec![];
            if let Some(w) = wrong(&mut r, &q, kind, &mut sh) {
                wrongs += 1;
                if grade(&q, &w) { bad.push(format!("#{i} wrong marked right (kind {kind}): {:?} → {w:?} (want {:?})", q.text, q.numbers)); }
            }
        }
    }
    (bad, shapes.len(), wrongs)
}

#[test]
fn grader_10000_hard() {
    let (bad, shapes, wrongs) = run(20_261_206, 10_000);
    println!("strength grader 10k HARD: {} wrong of {} right + {wrongs} wrong answers; shapes {shapes} ({:.1} %)", bad.len(), 10_000, shapes as f64 / 100.0);
    for b in bad.iter().take(8) { println!("  {b}"); }
    assert!(bad.is_empty());
    assert!(shapes >= 6_000, "shapes {shapes}");
}

#[test]
fn grader_held_out() {
    for seed in [7, 99_001, 424_242] {
        let (bad, _, _) = run(seed, 2_500);
        assert!(bad.is_empty(), "seed {seed}: {:?}", &bad[..bad.len().min(5)]);
    }
}

/// The questions themselves: every area × level is there, the same seed gives the same test, and the
/// answers are written out for the Python check in `strength_answers.py` (a second, separate calculation).
#[test]
fn test_set_is_complete_and_repeatable() {
    let a = test_set(42, 4);
    assert_eq!(a.len(), 5 * 5 * 4);
    assert_eq!(a, test_set(42, 4));
    assert_ne!(a, test_set(43, 4));
    for area in AREAS { for level in 1..=5u8 { assert_eq!(a.iter().filter(|q| q.area == area && q.level == level).count(), 4); } }
    assert!(a.iter().all(|q| !q.numbers.is_empty() || !q.words.is_empty()));
    if let Ok(dir) = std::env::var("STRENGTH_DUMP") {
        let lines: Vec<String> = test_set(7, 100).iter().map(|q| serde_json::json!({"area": q.area, "level": q.level, "text": q.text, "numbers": q.numbers, "words": q.words}).to_string()).collect();
        std::fs::write(std::path::Path::new(&dir).join("strength_questions.jsonl"), lines.join("\n")).unwrap();
        // the screen's area/level guess is measured on these (app/desktop/tests/fixtures)
        let few: Vec<serde_json::Value> = test_set(11, 10).iter().map(|q| serde_json::json!({"area": q.area, "level": q.level, "text": q.text})).collect();
        std::fs::write(std::path::Path::new(&dir).join("strength_sample.json"), serde_json::to_string_pretty(&few).unwrap()).unwrap();
    }
}
