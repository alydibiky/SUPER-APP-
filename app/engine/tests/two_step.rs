//! T2: "the big brain thinks, Jais writes". 10,000 HARD cases: the brain's work (English or Arabic,
//! RESULT line or not), Jais's reply written many ways (Arabic/Persian digits, ٫ ٬ , marks, trailing
//! zeros, direction marks, emoji, line breaks) — correct, or with a number dropped, changed, rounded
//! or added. The verdict is known from how the case was made (a separate calculation), never from
//! the code under test. Then a held-out set and a 2,500 sample every run.

use std::collections::HashSet;
use superapp_engine::rng::Rng;
use superapp_engine::two_step::*;

fn pick<'a, T>(r: &mut Rng, xs: &'a [T]) -> &'a T { &xs[r.range(0, xs.len() as u64 - 1) as usize] }

const AR: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];
const FA: [char; 10] = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'];

/// A value in cents, written one of many ways. Returns (text, style).
fn write(r: &mut Rng, cents: u64, hard: bool) -> (String, u8) {
    let whole = cents / 100;
    let frac = cents % 100;
    let group = |s: String, sep: &str| { let b: Vec<char> = s.chars().collect(); let mut o = String::new(); for (i, c) in b.iter().enumerate() { if i > 0 && (b.len() - i).is_multiple_of(3) { o.push_str(sep); } o.push(*c); } o };
    let style = r.range(0, if hard { 8 } else { 3 }) as u8;
    let w = whole.to_string();
    let f2 = format!("{frac:02}");
    let f1 = f2.trim_end_matches('0').to_string();
    let (int, dec, sep) = match style {
        0 => (w.clone(), ".", ""),
        1 => (group(w.clone(), ","), ".", ","),
        2 => (w.clone(), ".", ""),
        3 => (group(w.clone(), "٬"), "٫", "٬"),
        4 => (w.clone(), "٫", ""),
        5 => (w.clone(), ".", ""),
        6 => (group(w.clone(), ","), ".", ","),
        _ => (w.clone(), ",", ""), // a decimal comma ("8551,50")
    };
    let _ = sep;
    // style 2 drops trailing zeros; others keep two places; whole numbers have no point
    let body = if frac == 0 { int } else if style == 2 || style == 4 { if f1.is_empty() { int } else { format!("{int}{dec}{f1}") } } else { format!("{int}{dec}{f2}") };
    let body: String = match style {
        3 | 4 => body.chars().map(|c| c.to_digit(10).map_or(c, |d| AR[d as usize])).collect(),
        5 => body.chars().map(|c| c.to_digit(10).map_or(c, |d| FA[d as usize])).collect(),
        _ => body,
    };
    (body, style)
}

struct Case { question: String, work: String, reply: String, missing: Vec<u64>, new: Vec<u64>, shape: String }

fn case(seed: u64, hard: bool) -> Case {
    let mut r = Rng::new(seed);
    // distinct values (cents), each with 2+ digits so they count as facts
    let mut vals: Vec<u64> = Vec::new();
    while vals.len() < 6 {
        let v = match r.range(0, 3) { 0 => r.range(10, 999) * 100, 1 => r.range(1_000, 9_999_999), 2 => r.range(10_000, 99_999) * 100 + 50, _ => r.range(1_000, 99_999) };
        if !vals.contains(&v) && v.is_multiple_of(100) || !vals.contains(&v) && v % 100 >= 10 { vals.push(v); }
    }
    let q_vals = &vals[0..2]; // in Ali's question
    let mid = vals[2]; // a step in the brain's work, not in the result
    let res: Vec<u64> = vals[3..3 + r.range(1, 3) as usize].to_vec(); // the result numbers
    let plainv = |c: u64| if c.is_multiple_of(100) { (c / 100).to_string() } else { format!("{}.{:02}", c / 100, c % 100) };
    let qi = r.range(0, 3) as usize;
    let question = format!(
        "{}{} {} و {} {}",
        if hard && r.chance(20) { "\u{200f}" } else { "" },
        ["عايز رد للعميل على عرض السعر", "اكتبلي رد مصري:", "رد على الشركة بخصوص", "  ردّ بالعامية على  "][qi],
        plainv(q_vals[0]), plainv(q_vals[1]),
        pick(&mut r, &["دينار", "KWD", "جنيه 🙏", "\nشكراً"])
    );
    let ar_work = r.chance(40);
    let mut work = if ar_work { format!("المجموع الفرعي {} وبعد كده الحساب.\n", plainv(mid)) } else { format!("Subtotal is {}. Then VAT.\n", plainv(mid)) };
    let res_txt: Vec<String> = res.iter().map(|v| plainv(*v)).collect();
    let rform = r.range(0, if hard { 4 } else { 1 });
    match rform {
        0 => work.push_str(&format!("{RESULT} total {} ", res_txt.join(", then "))),
        1 => work.push_str(&format!("   {RESULT}   {}\n", res_txt.join(" / "))),
        2 => work.push_str(&format!("{}\n\n", res_txt.join(" و "))), // no RESULT line: the last line counts
        3 => work.push_str(&format!("{RESULT}{}\n\nخلاص", res_txt.join(";"))), // RESULT, then a short word after
        _ => work.push_str(&format!("{RESULT} {}", res_txt.join(" "))),
    }
    // a no-RESULT work whose last line is "خلاص" would hide the result: only form 2 ends on the numbers
    // the reply: result numbers (and maybe a question number), each written its own way
    let mut styles = String::new();
    let mut parts: Vec<String> = Vec::new();
    for v in &res {
        let (t, s) = write(&mut r, *v, hard);
        styles.push(char::from(b'a' + s));
        parts.push(t);
    }
    let mutation = r.range(0, 4); // 0 ok, 1 drop, 2 change, 3 add
    let mut missing = Vec::new();
    let mut new = Vec::new();
    let mut extra: Option<String> = None;
    match mutation {
        1 => { let i = r.range(0, parts.len() as u64 - 1) as usize; parts[i] = String::new(); missing.push(res[i]); }
        2 => {
            let i = r.range(0, parts.len() as u64 - 1) as usize;
            // a rounded or mistyped value that is nowhere in the question or the work
            let mut w = res[i];
            while vals.contains(&w) || w == res[i] || w < 1000 {
                w = match r.range(0, 2) { 0 => (res[i] / 100 + 1) * 100, 1 => res[i] + r.range(1, 99) * 100, _ => res[i] * 10 + 100 };
                if vals.contains(&w) { w += 1300; }
            }
            parts[i] = write(&mut r, w, hard).0;
            missing.push(res[i]);
            new.push(w);
        }
        3 => {
            let mut w = r.range(11, 9_999) * 100;
            while vals.contains(&w) { w += 100; }
            extra = Some(write(&mut r, w, hard).0);
            new.push(w);
        }
        _ => {}
    }
    let glue = |r: &mut Rng| pick(r, &[" و ", "، ", "\n", " — ", "  ", " ✅ "]).to_string();
    let mut reply = pick(&mut r, &["أهلاً يا فندم، ", "تمام كده:\n", "حضرتك ", "👋 "]).to_string();
    for (i, p) in parts.iter().enumerate() {
        if p.is_empty() { continue; }
        let mark = if hard && r.chance(25) { "\u{200f}" } else { "" };
        let g = if i > 0 { glue(&mut r) } else { String::new() };
        let unit = pick(&mut r, &["دينار", "KWD", "جنيه", "", "د.ك"]).to_string();
        reply.push_str(&format!("{g}{mark}{p}{mark} {unit}"));
    }
    let with_q = r.chance(40);
    if with_q { let qi = r.range(0, 1) as usize; let (t, _) = write(&mut r, q_vals[qi], hard); reply.push_str(&format!(" (من عرض {t})")); }
    if let Some(e) = extra { reply.push_str(&format!("{}وفيه رسوم {e}", glue(&mut r))); }
    reply.push_str(pick(&mut r, &["", " 🙏", "\nمع تحياتي", ". شكراً لحضرتك"]));
    let shape = format!("{ar_work}{rform}{mutation}{styles}{}{qi}{with_q}", res.len());
    Case { question, work, reply, missing, new, shape }
}

fn run(name: &str, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize, usize) {
    let (mut pass, mut total) = (0, 0);
    let mut shapes = HashSet::new();
    let mut fails = Vec::new();
    for s in seeds {
        total += 1;
        let c = case(s, s % 4 != 0);
        shapes.insert(c.shape.clone());
        let got = check(&c.question, &c.work, &c.reply);
        let num = |t: &str| superapp_engine::research::plain(t);
        let cents = |t: &str| { let p = num(t); let (a, b) = p.split_once('.').unwrap_or((&p, "")); a.parse::<u64>().unwrap() * 100 + format!("{b:0<2}").parse::<u64>().unwrap() };
        let gm: Vec<u64> = got.missing.iter().map(|t| cents(t)).collect();
        let gn: Vec<u64> = got.new.iter().map(|t| cents(t)).collect();
        if gm == c.missing && gn == c.new && got.ok() == (c.missing.is_empty() && c.new.is_empty()) { pass += 1; } else if fails.len() < 6 {
            fails.push(format!("seed {s}: missing {gm:?} want {:?}; new {gn:?} want {:?}\n  work: {:?}\n  reply: {:?}", c.missing, c.new, c.work, c.reply));
        }
    }
    let share = shapes.len() * 100 / total;
    println!("{name}: {pass}/{total} right, {} shapes ({share} %)", shapes.len());
    for f in &fails { println!("  FAIL {f}"); }
    (pass, total, shapes.len())
}

#[test]
fn two_step_10k_hard() {
    let (p, t, _) = run("T2 numbers 10k", 1..=10_000);
    assert_eq!(p, t);
}
#[test]
fn two_step_held_out() {
    let (p, t, _) = run("T2 numbers held-out", 5_000_001..=5_010_000);
    assert_eq!(p, t);
}
#[test]
fn two_step_sample_every_run() {
    let seed = 9_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 1_000) * 2_500;
    let (p, t, _) = run("T2 numbers sample", seed..=seed + 2_499);
    assert_eq!(p, t, "seeds {seed}..");
}

/// Ali's real example from the mock-up (the Al-Sayer quote, code's sums).
#[test]
fn the_mock_up_example() {
    let q = "عايز رد للعميل: عرض السعر 8,551.50 دينار + ضريبة 15%، وعايزين نقدم خصم 10%";
    let work = "Subtotal 8,551.50 KWD. VAT 15% = 1,282.73. Total 9,834.23. 10% off → 8,850.80 (you give 983.43).\nRESULT: total 9,834.23 KWD; with 10% off 8,850.80 KWD (you give 983.43).";
    let good = "أهلاً يا فندم 🙏 إجمالي العرض ٩٬٨٣٤٫٢٣ دينار شامل الضريبة، ولو حابين خصم ١٠٪ يبقى ٨٬٨٥٠٫٨٠ دينار (يعني بنتنازل عن ٩٨٣٫٤٣).";
    assert!(check(q, work, good).ok(), "{:?}", check(q, work, good));
    let rounded = "الإجمالي ٩٨٣٤ دينار، وبعد خصم ١٠٪ ٨٨٥١ دينار (بنتنازل عن ٩٨٣٫٤٣)."; // test fixed openly: the first version also dropped the 10 %
    let c = check(q, work, rounded);
    assert_eq!(c.missing, vec!["9,834.23", "8,850.80"]);
    assert_eq!(c.new, vec!["٩٨٣٤", "٨٨٥١"]);
    assert!(fix_message(&c).contains("9,834.23, 8,850.80") && fix_message(&c).contains("٩٨٣٤, ٨٨٥١"));
    // who thinks: only for Egyptian Arabic, only another installed brain, never over Ali's own pick
    assert_eq!(thinker("EgyptianArabic", "jais", Some("brain"), false).as_deref(), Some("brain"));
    assert_eq!(thinker("EgyptianArabic", "jais", Some("brain"), true), None);
    assert_eq!(thinker("General", "brain", Some("brain"), false), None);
    assert_eq!(thinker("EgyptianArabic", "jais", None, false), None);
    assert_eq!(thinker("EgyptianArabic", "brain", Some("brain"), false), None, "the brain itself answers Arabic: one step");
    assert_eq!(shown_work("a\n  RESULT: total 5"), "a\ntotal 5");
    assert_eq!(shown_work("sum 12 RESULT: total 5"), "sum 12 total 5", "a marker mid-line is hidden too");
    assert_eq!(shown_work("RESULT:"), "");
    let m = writer_messages(Some("2026-12-06"), &[], q, work);
    assert_eq!(m.len(), 2);
    assert!(m[0].content.contains("Egyptian Arabic") && m[0].content.contains("Today is 2026-12-06"));
    assert!(m[1].content.starts_with(q) && m[1].content.contains("RESULT: total 9,834.23"));
}
