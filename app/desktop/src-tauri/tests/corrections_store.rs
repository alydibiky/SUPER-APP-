//! L (Ali's OK L-U1–L-U5): Ali's corrections. The store (save, dedupe, refuse secrets, edit, on/off, delete →
//! Undo), which corrections fit a new question (code), what code reads in an answer (used / contradicts),
//! the one rewrite in the chat, and L-U4's re-check. Plus a 10,000-case generator (and a held-out set) with a
//! HARD mode: Arabic and English, Egyptian and formal, Eastern digits, extra spaces, direction marks, emoji.

use std::collections::HashSet;
use std::path::PathBuf;
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::corrections_store::{models, note, relevant, verdict, Correction, CorrectionStore, Verdict};

fn path(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_corr_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.join("corrections.json")
}
fn c(id: u64, q: &str, wrong: &str, right: &str) -> Correction {
    Correction { id, question: q.into(), wrong: wrong.into(), right: right.into(), on: true, created_ms: id, updated_ms: id, ..Default::default() }
}
const Q: &str = "What's the Grove GMK 900 day rate in Kuwait?";
const WRONG: &str = "The Grove GMK 900 day rate is 1,200 KWD.";
const RIGHT: &str = "850.5 KWD per day, from the Al-Sayer quote of 2 Dec";

#[test]
fn alis_example_from_the_mockup() {
    let all = vec![c(1, Q, WRONG, RIGHT), c(2, "How many days for a KOC permit?", "3 days", "10 working days")];
    // the follow-up names no crane: the question before it does
    let got = relevant(&all, "And the Grove for 3 days?", Some(Q));
    assert_eq!(got.iter().map(|c| c.id).collect::<Vec<_>>(), vec![1]);
    let n = note(&got).unwrap();
    assert!(n.contains("850.5 KWD per day") && n.contains("1,200 KWD"));
    // the mock-up's answer uses it; the old mistake contradicts it; an answer about something else is unclear
    assert_eq!(verdict(&all[0], "3 days × 850.5 KWD = 2,551.50 KWD.", &[]), Verdict::Used);
    assert_eq!(verdict(&all[0], "3 days × 1,200 KWD = 3,600 KWD.", &[]), Verdict::Contradicts);
    assert_eq!(verdict(&all[0], "About 2,551.50 KWD.", &["maths 3*850.5 2551.5".into()]), Verdict::Used, "the maths tool's input counts");
    assert_eq!(verdict(&all[0], "Call Al-Sayer to ask.", &[]), Verdict::Unclear);
    // a correction with no numbers: Ali's own words decide
    let w = c(3, "Who signs the KOC permit?", "The driver signs it.", "The site safety officer signs, never the driver");
    assert_eq!(verdict(&w, "The site safety officer signs it.", &[]), Verdict::Used);
    assert_eq!(verdict(&w, "The driver signs it.", &[]), Verdict::Unclear);
}

#[test]
fn another_model_of_the_same_series_is_not_given() {
    let all = vec![c(1, "Liebherr LTM 1100 day rate for Al-Sayer?", "1,000 KWD", "1,150 KWD a day (quote 2 Dec)")];
    assert!(relevant(&all, "Liebherr LTM 1300 day rate for Al-Sayer?", None).is_empty());
    assert_eq!(relevant(&all, "LTM 1100 rate al-sayer", None).len(), 1);
    assert_eq!(relevant(&all, "كام سعر اليوم للـ LTM ١١٠٠ عند الساير؟", None).len(), 1, "Eastern digits fold");
    assert_eq!(models("Grove GMK 5250 and LTM 1100"), vec![("gmk".to_string(), "5250".to_string()), ("ltm".to_string(), "1100".to_string())]);
}

#[test]
fn store_save_dedupe_refuse_edit_toggle_delete_undo() {
    let p = path("store");
    let s = CorrectionStore::new(p.clone());
    let id = s.add(Q, WRONG, RIGHT, 10).unwrap();
    assert_eq!(s.add(&format!("  {Q} "), WRONG, RIGHT, 11).unwrap(), id, "the same correction is kept once");
    assert_eq!(s.list().len(), 1);
    assert_eq!(s.add(" ", WRONG, RIGHT, 12).unwrap_err().code(), "empty");
    assert_eq!(s.add(Q, WRONG, &"x".repeat(2001), 12).unwrap_err().code(), "long");
    assert!(s.add(Q, WRONG, "my card 4111 1111 1111 1111", 12).unwrap_err().code().starts_with("secret:"));
    assert_eq!(s.list().len(), 1, "nothing refused was stored");
    // edit clears the old re-check
    let mut n = 0;
    s.recheck("v1", 20, &mut |_, _| { n += 1; Some(("1,200 KWD".into(), vec![])) }).unwrap();
    assert_eq!((n, s.list()[0].check.as_str()), (1, "fail"));
    s.edit(id, Q, "851 KWD per day", 30).unwrap();
    assert_eq!((s.list()[0].right.as_str(), s.list()[0].check.as_str()), ("851 KWD per day", ""));
    // off: not given, not re-checked
    s.set_on(id, false).unwrap();
    assert!(relevant(&s.list(), Q, None).is_empty());
    let r = s.recheck("v2", 40, &mut |_, _| panic!("an off correction is not asked")).unwrap();
    assert_eq!(r, (0, 0, 0));
    assert_eq!(s.checked_with(), "v2");
    // delete → trash, Undo → back
    s.delete(id).unwrap();
    assert!(s.list().is_empty());
    s.restore(id).unwrap();
    assert_eq!(s.list().len(), 1);
    assert_eq!(s.delete(99).unwrap_err().code(), "not_found");
    assert!(p.with_extension("json.bak").exists(), "the copy before the last save is kept");
    // a broken file is never overwritten
    std::fs::write(&p, "{ not json").unwrap();
    assert_eq!(s.add(Q, WRONG, RIGHT, 50).unwrap_err().code(), "disk");
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "{ not json");
}

#[test]
fn recheck_pass_fail_and_no_answer() {
    let s = CorrectionStore::new(path("recheck"));
    let a = s.add(Q, WRONG, RIGHT, 1).unwrap();
    let b = s.add("Who signs the KOC permit?", "The driver.", "The site safety officer, never the driver", 2).unwrap();
    let k = s.add("KOC permit days?", "3 days", "10 working days", 3).unwrap();
    let mut given = vec![];
    let r = s.recheck("0.1.0 · brain, jais", 9, &mut |c, note| {
        given.push(note.is_some());
        match c.id { x if x == a => Some(("850.5 KWD a day.".into(), vec![])), x if x == b => Some(("The driver signs.".into(), vec![])), _ => None }
    }).unwrap();
    assert_eq!(r, (1, 1, 1));
    assert!(given.iter().all(|g| *g), "each question is asked with its correction given, as in a chat");
    let l = s.list();
    let get = |id| l.iter().find(|c| c.id == id).unwrap();
    assert_eq!((get(a).check.as_str(), get(b).check.as_str(), get(k).check.as_str()), ("pass", "fail", "no_answer"));
    assert_eq!(get(b).check_answer, "The driver signs.");
    assert_eq!(s.checked_with(), "0.1.0 · brain, jais");
}

#[test]
fn the_chat_rewrites_once_and_counts_what_was_used() {
    let p = path("chat");
    let s = CorrectionStore::new(p.clone());
    s.add(Q, WRONG, RIGHT, 1).unwrap();
    let d = ChatDesk::default().with_corrections(CorrectionStore::new(p.clone()));
    let fixes = d.corrections_for("Grove GMK 900 rate for 3 days?");
    assert_eq!(fixes.len(), 1);
    // the answer repeats the mistake → one rewrite, which uses the correction
    let mut answer = "3 days × 1,200 KWD = 3,600 KWD.".to_string();
    let mut asked = vec![];
    let ev = d.check_corrections(&fixes, &mut answer, &[], &mut |m| { asked.push(m); Some("3 days × 850.5 KWD = 2,551.50 KWD.".into()) });
    assert_eq!(asked.len(), 1);
    assert!(asked[0].contains("850.5 KWD per day"));
    assert_eq!(answer, "3 days × 850.5 KWD = 2,551.50 KWD.");
    match ev { Some(ChatEvent::Corrections { used, fixed }) => { assert!(fixed); assert_eq!(used[0].0, 1); } e => panic!("{e:?}") }
    assert_eq!(s.list()[0].used, 1);
    // a good answer: no rewrite, counted once more
    let mut good = "850.5 KWD a day.".to_string();
    let ev = d.check_corrections(&fixes, &mut good, &[], &mut |_| panic!("no rewrite for a good answer"));
    assert!(matches!(ev, Some(ChatEvent::Corrections { fixed: false, .. })));
    assert_eq!(s.list()[0].used, 2);
    // the rewrite failed (engine stopped): the first answer stays, nothing claimed
    let mut bad = "1,200 KWD.".to_string();
    assert!(d.check_corrections(&fixes, &mut bad, &[], &mut |_| None).is_none());
    assert_eq!(bad, "1,200 KWD.");
    // the saved turn keeps the chip
    let mut t = superapp_desktop_lib::chats::SavedTurn::default();
    superapp_desktop_lib::chat::record(&mut t, &ChatEvent::Corrections { used: vec![(1, Q.into())], fixed: true });
    assert_eq!((t.corrections.len(), t.corrections_fixed), (1, true));
}

// ---- 10,000 corrections: the right one is given, a sibling model is not, and code reads the answer right ----
fn rng(seed: u64) -> impl FnMut() -> f64 { let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) | 1; move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 } }
const SERIES: &[(&str, &str)] = &[("Grove", "GMK"), ("Liebherr", "LTM"), ("Tadano", "ATF"), ("Demag", "AC"), ("XCMG", "QY"), ("Sany", "STC"), ("Terex", "AC"), ("Zoomlion", "QY")];
const CLIENTS: &[&str] = &["Al-Sayer", "KOC", "Orascom", "الساير", "حسن علام", "Hassan Allam", "Kharafi"];
/// (English question, Egyptian, formal Arabic, the unit). {m} = the crane, {c} = the client.
const TOPICS: &[(&str, &str, &str, &str)] = &[
    ("What's the {m} day rate for {c}?", "بكام اليوم الـ {m} عند {c}؟", "ما سعر اليوم للرافعة {m} لدى {c}؟", "KWD"),
    ("Transport cost of the {m} to {c} site?", "النقل للـ {m} لموقع {c} بكام؟", "كم تكلفة نقل {m} إلى موقع {c}؟", "EGP"),
    ("Max load of the {m} at 20 m radius?", "الـ {m} تشيل كام على نص قطر 20 متر؟", "ما أقصى حمولة للرافعة {m} عند نصف قطر 20 م؟", "t"),
    ("Monthly rental of the {m} for {c}?", "الإيجار الشهري للـ {m} عند {c} كام؟", "ما الإيجار الشهري للرافعة {m} لدى {c}؟", "USD"),
    ("Counterweight of the {m}?", "الـ {m} الكونترويت بتاعها كام؟", "كم وزن الثقل الموازن للرافعة {m}؟", "t"),
];
const EASTERN: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];

struct Case { all: Vec<Correction>, msg: String, before: Option<String>, sibling: String, answer: String, want: Verdict, shape: String }

fn num(r: &mut impl FnMut() -> f64) -> (String, String) {
    // (as written, plain) — decimals, thousands, or round
    let whole = 100 + (r() * 9000.0) as u64;
    match (r() * 3.0) as u32 {
        0 => (format!("{}.{}", whole, 1 + (r() * 9.0) as u64), String::new()),
        1 => { let w = whole * 10 + 1000; (format!("{},{:03}", w / 1000, w % 1000), String::new()) }
        _ => (whole.to_string(), String::new()),
    }
}
fn eastern(s: &str) -> String { s.chars().map(|c| if c.is_ascii_digit() { EASTERN[c as usize - '0' as usize] } else if c == '.' { '٫' } else if c == ',' { '٬' } else { c }).collect() }

fn case(seed: u64, hard: bool) -> Case {
    let mut r = rng(seed);
    let pick = |r: &mut dyn FnMut() -> f64, n: usize| (r() * n as f64) as usize % n;
    let si = pick(&mut r, SERIES.len());
    let (brand, series) = SERIES[si];
    let n1 = 100 + pick(&mut r, 8900);
    let mut n2 = 100 + pick(&mut r, 8900);
    if n2 == n1 { n2 += 7; }
    let ti = pick(&mut r, TOPICS.len());
    let ci = pick(&mut r, CLIENTS.len());
    let model = format!("{} {} {}", if r() < 0.5 { brand } else { "" }, series, n1).trim().to_string();
    let lang_q = pick(&mut r, 3);
    let fill = |t: &str, m: &str| t.replace("{m}", m).replace("{c}", CLIENTS[ci]);
    let form = |i: usize| match i { 0 => TOPICS[ti].0, 1 => TOPICS[ti].1, _ => TOPICS[ti].2 };
    let q = fill(form(lang_q), &format!("{brand} {series} {n1}"));
    let (wrong_n, _) = num(&mut r);
    let (mut right_n, _) = num(&mut r);
    while right_n == wrong_n { right_n = num(&mut r).0; }
    let unit = TOPICS[ti].3;
    let right = match pick(&mut r, 3) { 0 => format!("{right_n} {unit}, from the {} quote", CLIENTS[ci]), 1 => format!("صح: {right_n} {unit}"), _ => format!("It is {right_n} {unit} (checked with {})", CLIENTS[ci]) };
    let target = c(1, &q, &format!("{wrong_n} {unit}"), &right);
    // distractors: other series, other topics; and maybe the sibling model (same series, other number)
    let mut all = vec![target];
    let n_d = pick(&mut r, 6);
    for k in 0..n_d {
        let (b2, s2) = SERIES[(si + 1 + k) % SERIES.len()];
        if s2 == series { continue; }
        let t2 = TOPICS[(ti + 1 + k) % TOPICS.len()];
        all.push(c(10 + k as u64, &t2.0.replace("{m}", &format!("{b2} {s2} {}", 100 + pick(&mut r, 8900))).replace("{c}", "Bechtel"), "9 t", "11 t"));
    }
    let with_sibling = r() < 0.5;
    if with_sibling { all.push(c(50, &fill(TOPICS[ti].0, &format!("{brand} {series} {n2}")), "1", "2")); }
    // the new message: another phrasing (and language), or a follow-up whose question came before
    let lang_m = pick(&mut r, 3);
    let follow = r() < 0.3;
    let (mut msg, before) = if follow {
        (match lang_m { 0 => format!("And for {} days?", 2 + pick(&mut r, 9)), 1 => "طب ولمدة اسبوع؟".to_string(), _ => "وماذا عن شهر كامل؟".to_string() }, Some(fill(form(pick(&mut r, 3)), &model)))
    } else { (fill(form(lang_m), &model), None) };
    let mut noise = vec![];
    if hard {
        if r() < 0.4 { msg = msg.replace(' ', "  "); noise.push("sp"); }
        if r() < 0.3 { msg = msg.replacen(' ', "\n", 1); noise.push("nl"); }
        if r() < 0.3 { msg = msg.replace(' ', " \u{200F}"); noise.push("rlm"); }
        if r() < 0.3 { msg = eastern(&msg); noise.push("east"); }
        if r() < 0.3 { msg = msg.to_uppercase(); noise.push("up"); }
        if r() < 0.3 { msg.push_str(" 🏗️🙏"); noise.push("emoji"); }
        if r() < 0.2 { msg = msg.replace("rate", "rates"); noise.push("plural"); }
    }
    // the answer code reads
    let kind = pick(&mut r, 4);
    let shown = |s: &str, r: &mut dyn FnMut() -> f64| if r() < 0.3 { eastern(s) } else { s.to_string() };
    let (answer, want) = match kind {
        0 => (format!("It's {} {unit}.", shown(&right_n, &mut r)), Verdict::Used),
        1 => (format!("حسب تصحيحك: {} {unit} 👍", shown(&right_n, &mut r)), Verdict::Used),
        2 => (format!("The rate is {} {unit}.", shown(&wrong_n, &mut r)), Verdict::Contradicts),
        _ => ("I don't have that; ask the office.".to_string(), Verdict::Unclear),
    };
    let sibling = format!("{} {} {n2} {}", brand, series, TOPICS[ti].0.split(' ').take(3).collect::<Vec<_>>().join(" "));
    let shape = format!("{lang_q}{lang_m}{follow}{ti}{si}{n_d}{with_sibling}{kind}{}{}", right_n.contains('.') as u8 + 2 * right_n.contains(',') as u8, noise.join("+"));
    Case { all, msg, before, sibling, answer, want, shape }
}

fn run(start: u64, n: u64, hard: bool) -> (Vec<String>, usize) {
    let mut bad = vec![];
    let mut shapes = HashSet::new();
    for seed in start..start + n {
        let k = case(seed, hard);
        shapes.insert(k.shape.clone());
        let got = relevant(&k.all, &k.msg, k.before.as_deref());
        if !got.iter().any(|c| c.id == 1) { bad.push(format!("seed {seed}: not given for {:?} (before {:?})", k.msg, k.before)); continue; }
        if got.iter().any(|c| c.id == 50) { bad.push(format!("seed {seed}: the sibling model was given for {:?}", k.msg)); continue; }
        if relevant(&k.all, &k.sibling, None).iter().any(|c| c.id == 1) { bad.push(format!("seed {seed}: given for the sibling {:?}", k.sibling)); continue; }
        let v = verdict(&k.all[0], &k.answer, &[]);
        if v != k.want { bad.push(format!("seed {seed}: {v:?} not {:?} for {:?} vs {:?}", k.want, k.answer, k.all[0])); }
    }
    (bad, shapes.len())
}

#[test]
fn ten_thousand_corrections() {
    let (bad, shapes) = run(1, 10_000, true);
    println!("corrections 10k: {} wrong, shapes {shapes} ({:.1} %)", bad.len(), shapes as f64 / 100.0);
    assert_eq!(bad.iter().take(5).collect::<Vec<_>>(), Vec::<&String>::new());
    assert!(shapes as f64 / 10_000.0 >= 0.6, "shapes {shapes}");
}

#[test]
fn held_out_2500_new_seeds() {
    let (bad, _) = run(9_100_001, 2_500, true);
    assert_eq!(bad.iter().take(5).collect::<Vec<_>>(), Vec::<&String>::new());
    let (bad, _) = run(9_200_001, 2_500, false);
    assert_eq!(bad.iter().take(5).collect::<Vec<_>>(), Vec::<&String>::new());
}
