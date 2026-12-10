//! A heading is a label, not a fact (Ali's gold answer, 2026-12-10): "**The context [3]**" was warned
//! "[3] doesn't say this" because the word "context" isn't on page 3. Headings (short, no numbers) are not
//! checked; real claims still are, bold or not, with or without numbers.
use superapp_engine::rng::Rng;
use superapp_engine::trust::{check_cites, is_label, CiteState};

const PAGE: &str = "Gold prices in Egypt rose this week. The 21 karat gram sold for 4,120 EGP on Monday, up from 4,050 EGP.";

fn states(answer: &str) -> Vec<(String, CiteState)> {
    check_cites(answer, &[(3, PAGE.to_string())], &["gold price today?"]).into_iter().map(|c| (c.sentence, c.state)).collect()
}

#[test]
fn ali_gold_heading() {
    let a = "**The context [3]**\nThe 21 karat gram sold for 4,120 EGP on Monday [3].";
    let got = states(a);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].1, CiteState::Ok);
    // before the fix the heading was the first check, and it was WordsMissing
}

#[test]
fn examples() {
    for l in ["## Prices [3]", "**The context [3]**", "**Sources [3]:**", "**What changed** [3]", "### الأسعار [3]", "__Summary [3]__", "\u{200F}**الخلاصة [3]**"] {
        assert!(is_label(l), "should be a label: {l}");
    }
    for c in [
        "**The 21 karat gram sold for 4,120 EGP [3]**", // a number: a claim
        "**Silver prices fell sharply across every Cairo market this week [3]**", // long: a claim
        "**Gold** is cheaper in **Dubai** [3]", // bold words inside a sentence
        "Prices dropped yesterday [3]",
        "**Prices dropped yesterday** in Cairo, while Alexandria held steady [3].",
    ] {
        assert!(!is_label(c), "should be checked: {c}");
    }
    // a bold claim that the page doesn't support is still warned
    assert_eq!(states("**Silver prices fell sharply across every Cairo market this week [3]**")[0].1, CiteState::WordsMissing);
    // a bold number the page doesn't have is still caught
    assert!(matches!(states("**The 21 karat gram sold for 4,999 EGP [3]**")[0].1, CiteState::NumberMissing(_)));
}

const HEAD: &[&str] = &["The context", "Context", "Summary", "Prices", "What changed", "Why it moved", "Sources", "In short", "Background", "Key points", "الخلاصة", "السياق", "الأسعار", "ليه اتغير"];
const CLAIM_BAD: &[&str] = &["Silver prices fell sharply across every Cairo market", "Platinum demand collapsed after the new import rules", "Banks stopped selling bullion to private buyers last month"];
const CLAIM_GOOD: &[&str] = &["The 21 karat gram sold for 4,120 EGP on Monday", "Gold prices in Egypt rose this week"];

fn sp(r: &mut Rng, hard: bool) -> &'static str { if hard && r.chance(30) { "  " } else { " " } }

/// Returns Ok(shape) or the wrong case.
fn case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng::new(seed);
    let h = HEAD[r.range(0, HEAD.len() as u64 - 1) as usize];
    let style = r.range(0, 4);
    let cite = if r.chance(50) { "[3]" } else { "[3, 3]" };
    let s1 = sp(&mut r, hard);
    let rtl = if hard && r.chance(20) { "\u{200F}" } else { "" };
    let head = match style {
        0 => format!("{rtl}## {h}{s1}{cite}"),
        1 => format!("{rtl}**{h}{s1}{cite}**"),
        2 => format!("{rtl}**{h}**{s1}{cite}"),
        3 => format!("{rtl}**{h}{s1}{cite}:**"),
        _ => format!("{rtl}### {h}{s1}{cite}:"),
    };
    // the body: a good claim, a bad claim (bold or not), or a bold claim with a wrong number
    let kind = r.range(0, 3);
    let bold = r.chance(50);
    let (body, want) = match kind {
        0 => (CLAIM_GOOD[r.range(0, 1) as usize].to_string(), CiteState::Ok),
        1 => (CLAIM_BAD[r.range(0, 2) as usize].to_string(), CiteState::WordsMissing),
        2 => ("The 21 karat gram sold for 4,999 EGP on Monday".to_string(), CiteState::NumberMissing("4,999".into())),
        _ => ("The 21 karat gram sold for 4,120 EGP on Monday".to_string(), CiteState::Ok),
    };
    let body = if bold { format!("**{body} [3]**") } else { format!("{body} [3].") };
    let nl = if hard && r.chance(30) { "\r\n" } else { "\n" };
    let answer = format!("{head}{nl}{body}");
    let got = states(&answer);
    if got.len() != 1 { return Err(format!("seed {seed}: {} checks for {answer:?}: {got:?}", got.len())); }
    if got[0].1 != want { return Err(format!("seed {seed}: {:?} != {want:?} for {answer:?}", got[0].1)); }
    Ok(format!("{style}{kind}{bold}"))
}

fn run(from: u64, n: u64, hard: bool) -> (Vec<String>, usize) {
    let mut bad = Vec::new();
    let mut shapes = std::collections::HashSet::new();
    for s in from..from + n { match case(s, hard) { Ok(k) => { shapes.insert(k); } Err(e) => bad.push(e) } }
    (bad, shapes.len())
}

#[test]
fn generator_10k_and_held_out() {
    let (a, sa) = run(1, 10_000, false);
    let (b, _) = run(500_001, 10_000, true);
    let (c, _) = run(9_300_001, 10_000, true); // held-out: new seeds, run only after the fix
    let (d, _) = run(11_700_001, 10_000, true); // fresh held-out after the generator fixes (range is inclusive)
    assert!(d.is_empty(), "{:?}", d.into_iter().take(3).collect::<Vec<_>>());
    println!("main {} wrong ({sa} shapes of 40), HARD {} wrong, held-out {} wrong", a.len(), b.len(), c.len());
    assert!(a.is_empty() && b.is_empty() && c.is_empty(), "{:?}", [a, b, c].concat().into_iter().take(3).collect::<Vec<_>>());
    assert!(sa >= 24, "only {sa} shapes"); // 60 % of 40
}
