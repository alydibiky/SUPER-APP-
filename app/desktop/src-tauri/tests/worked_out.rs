//! AI1: code checks the AI's own arithmetic (Ali's PX13, 2026-12-10: "288 ÷ 18 = 16" was flagged although right).
//! Ali's exact answer, then a generator: right sums are confirmed, wrong ones, sums with an unknown part, and sums
//! inside a longer expression stay flagged. 10,000 + held-out 10,000; 2,500 on every run.

use superapp_desktop_lib::tool_box::{unknown_numbers, worked_out};
use superapp_engine::rng::Rng;

#[test]
fn ali_px13_example() {
    let answer = "**20,480**\n\nEasiest way: 288 ÷ 18 = 16, then 1,280 × 16 = **20,480** ✓";
    let results = vec![r#"{"op":"evaluate","exprs":["1280*288/18"]} {"ok": true, "answer": ["20480"]}"#.to_string()];
    let (n, unknown) = unknown_numbers(answer, &results, &["what is 1280 times 288 divided by 18", "2026-12-10"]);
    assert!(n >= 4);
    assert_eq!(unknown, Vec::<String>::new());
    // the same with a wrong step stays flagged
    let (_, unknown) = unknown_numbers(&answer.replace("= 16", "= 17").replace("× 16", "× 17"), &results, &["what is 1280 times 288 divided by 18"]);
    assert_eq!(unknown, vec!["17".to_string()]);
}

#[test]
fn examples() {
    let u = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(worked_out("1 + 2 × 3 = 6", &u(&["6"])), Vec::<String>::new()); // the whole sum is 7
    assert_eq!(worked_out("−288 ÷ 18 = 16", &u(&["16"])), Vec::<String>::new()); // the sum is −16
    assert_eq!(worked_out("288 ÷ 18 = 16 + 2", &u(&["16"])), Vec::<String>::new());
    assert_eq!(worked_out("- 288 ÷ 18 = 16", &u(&["16"])), u(&["16"])); // a bullet line
    assert_eq!(worked_out("12,500 × 14 / 100", &u(&["1,750"])), Vec::<String>::new()); // no "="
    assert_eq!(worked_out("VAT: 12,500 × 0.14 = 1,750.00 EGP", &u(&["1,750.00"])), u(&["1,750.00"]));
    assert_eq!(worked_out("10 / 3 = 3.33", &u(&["3.33"])), u(&["3.33"])); // rounded as written
    assert_eq!(worked_out("10 / 3 = 3.4", &u(&["3.4"])), Vec::<String>::new());
    assert_eq!(worked_out("43,820 ÷ 804 = 55.00", &u(&["55.00"])), Vec::<String>::new()); // held-out seed 884981: it is 54.50
    assert_eq!(worked_out("5 / 0 = 0", &u(&[])), Vec::<String>::new());
    assert_eq!(worked_out("LTM1100 × 2 = 2200", &u(&["2200"])), Vec::<String>::new()); // a model name, not a number
    // a chain: the second step uses the first one's checked result
    assert_eq!(worked_out("288 / 18 = 16, then 16 × 1,280 = 20,480", &u(&["16", "20,480"])), u(&["16", "20,480"]));
    // an operand that is itself unknown: nothing confirmed
    assert_eq!(worked_out("777 × 2 = 1,554", &u(&["777", "1,554"])), Vec::<String>::new());
}

fn fmt(v: f64, dec: usize, commas: bool) -> String {
    let s = format!("{v:.dec$}");
    if !commas { return s; }
    let (int, frac) = s.split_once('.').map_or((s.as_str(), None), |(a, b)| (a, Some(b)));
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 { out.push(','); }
        out.push(c);
    }
    frac.map_or(out.clone(), |f| format!("{out}.{f}"))
}

/// One case: (text, unknown list, which unknowns code must confirm). The oracle is written apart from the code.
fn case(seed: u64) -> (String, Vec<String>, Vec<String>, &'static str) {
    let mut r = Rng::new(seed);
    let a = r.range(10, 99_999) as f64;
    let b = r.range(2, 999) as f64;
    let ops = ['+', '-', '*', '/'];
    let op = ops[r.range(0, 3) as usize];
    let shown_op = match op { '*' => *["×", "*", "x"].get(r.range(0, 2) as usize).unwrap(), '/' => *["÷", "/"].get(r.range(0, 1) as usize).unwrap(), '-' => *["-", "−"].get(r.range(0, 1) as usize).unwrap(), _ => "+" };
    let truth = match op { '+' => a + b, '-' => a - b, '*' => a * b, _ => a / b };
    let dec = if truth.fract() == 0.0 { r.range(0, 1) as usize * 2 } else { 2 };
    let commas = r.chance(50);
    let right = r.chance(60);
    // a wrong answer must stay wrong once written: +0.5 shown with 0 decimals rounds back to the truth (generator
    // fix, 2026-12-10: the first run "failed" on "82753 − 595 = 82158", which is right)
    let off = if dec == 0 { [1.0, -1.0, 10.0, 3.0] } else { [1.0, -1.0, 10.0, 0.5] };
    let c_val = if right { truth } else { truth + off[r.range(0, 3) as usize] };
    let c = fmt(c_val, dec, commas);
    if c.starts_with('-') { return case(seed + 1_000_000_007); } // keep results positive (a leading minus is a sign)
    let a_s = fmt(a, 0, commas);
    let b_s = fmt(b, 0, commas);
    let a_known = r.chance(80);
    let shape = r.range(0, 4);
    let bold = if r.chance(30) { "**" } else { "" };
    let (pre, post, alone) = match shape {
        0 => ("Easiest way: ", ", done.", true),
        1 => ("- ", "", true),                // bullet
        2 => ("1 + ", "", false),            // part of a longer sum
        3 => ("", " + 2 more", false),        // the result goes on
        _ => ("So ", " ✓", true),
    };
    let text = format!("{pre}{a_s} {shown_op} {b_s} = {bold}{c}{bold}{post}");
    let mut unknown = vec![c.clone()];
    if !a_known { unknown.push(a_s.clone()); }
    let want = if right && a_known && alone { vec![c.clone()] } else { vec![] };
    let kind = match (right, a_known, alone) { (true, true, true) => "confirmed", (false, _, _) => "wrong-sum", (_, false, _) => "unknown-part", _ => "not-alone" };
    (text, unknown, want, kind)
}

fn run(seeds: std::ops::RangeInclusive<u64>) -> (usize, std::collections::BTreeMap<&'static str, usize>) {
    let mut bad = 0;
    let mut kinds = std::collections::BTreeMap::new();
    for s in seeds {
        let (text, unknown, want, kind) = case(s);
        *kinds.entry(kind).or_insert(0) += 1;
        let got = worked_out(&text, &unknown);
        if got != want {
            bad += 1;
            if bad <= 5 { eprintln!("seed {s}: {text:?} unknown {unknown:?}: got {got:?}, want {want:?}"); }
        }
    }
    (bad, kinds)
}

#[test]
#[ignore = "full run: cargo test --test worked_out -- --ignored"]
fn worked_out_10k_and_held_out() {
    for (name, seeds) in [("main", 1..=10_000u64), ("held-out", 880_001..=890_000), ("held-out 2 (fresh, after the 55.00 fix)", 990_001..=1_000_000)] {
        let (bad, kinds) = run(seeds);
        eprintln!("{name}: {bad} wrong of 10,000; kinds {kinds:?}");
        assert_eq!(bad, 0);
    }
}

#[test]
fn worked_out_sample_2500_every_run() {
    let (bad, kinds) = run(1..=2_500);
    assert_eq!(bad, 0, "{kinds:?}");
    assert_eq!(kinds.len(), 4, "{kinds:?}");
}
