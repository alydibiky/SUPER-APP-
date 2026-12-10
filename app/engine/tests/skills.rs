//! Skills: reading SKILL.md (exact) and the first pick by words (fuzzy, measured).
//! - Reading: a generator of valid files in many shapes (BOM, CRLF, quotes, folded `>` text, comments,
//!   extra keys, `---` inside the instructions) and broken ones (each must give its exact error).
//!   Main 10,000 + held-out 10,000 + 2,500 every run.
//! - Picking: 10 skills from Ali's work; requests in English and Egyptian Arabic built from each
//!   skill's own topic words (paraphrased), plus noise and off-topic requests. Rule: **never sure and
//!   wrong**. The honest share of "sure and right" is printed.

use superapp_engine::skills::{has_scripts, parse, pick, valid_name, Pick, Skill, SkillError};

#[test]
fn claude_format_example() {
    let s = parse("---\nname: crane-quotation\ndescription: Write a crane rental quotation in KWD or EGP.\nlicense: Proprietary\n---\n# Crane quotation\n1. Ask for the client.\n").unwrap();
    assert_eq!(s.name, "crane-quotation");
    assert_eq!(s.description, "Write a crane rental quotation in KWD or EGP.");
    assert_eq!(s.body, "# Crane quotation\n1. Ask for the client.\n");
    assert_eq!(s.extra, vec![("license".to_string(), "Proprietary".to_string())]);
}

#[test]
fn refusals() {
    assert_eq!(parse("name: x\n"), Err(SkillError::NoHeader));
    assert_eq!(parse("---\nname: x\ndescription: y\n"), Err(SkillError::NoHeader));
    assert_eq!(parse("---\ndescription: y\n---\n"), Err(SkillError::NoName));
    assert_eq!(parse("---\nname: Crane_Quote\ndescription: y\n---\n"), Err(SkillError::BadName("Crane_Quote".into())));
    assert_eq!(parse("---\nname: ok\n---\n"), Err(SkillError::NoDescription));
    assert_eq!(parse("---\nname: ok\nname: ok2\ndescription: y\n---\n"), Err(SkillError::Repeated("name".into())));
    assert!(!valid_name("-a") && !valid_name("a-") && !valid_name("a--b") && !valid_name("") && !valid_name(&"a".repeat(65)) && valid_name(&"a".repeat(64)));
}

#[test]
fn scripts_are_noticed() {
    let d = std::env::temp_dir().join(format!("sa_skill_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("refs")).unwrap();
    std::fs::write(d.join("SKILL.md"), "---\nname: a\ndescription: b\n---\n").unwrap();
    std::fs::write(d.join("refs/notes.md"), "x").unwrap();
    assert!(!has_scripts(&d));
    std::fs::create_dir_all(d.join("scripts")).unwrap();
    std::fs::write(d.join("scripts/fill.PY"), "print(1)").unwrap();
    assert!(has_scripts(&d));
    std::fs::remove_dir_all(&d).unwrap();
}

// ---------- reading generator ----------

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str { xs[self.below(xs.len())] }
    fn chance(&mut self, p: usize) -> bool { self.below(100) < p }
}
fn seed(s: u64) -> R { R(s.wrapping_mul(0x9E3779B97F4A7C15) | 1) }

const NAME_PARTS: &[&str] = &["crane", "quote", "rfq", "invoice", "letter", "arabic", "book", "extract", "fleet", "report", "attune", "support", "turkish", "v2", "2027"];
const DESC_WORDS: &[&str] = &["Write", "a", "crane", "rental", "quotation", "in", "KWD", "or", "EGP", "عرض", "سعر", "ونش", "بالدينار", "with", "the", "company", "template", "كل", "كلمة", "بالترتيب", "use", "when", "Ali", "asks", "for", "#1", "50%", "(Liebherr)"];

#[derive(Debug)]
enum Want { Ok(String, String, String), Err(SkillError) }

fn case(r: &mut R, hard: bool) -> (String, Want) {
    let name: String = (0..1 + r.below(3)).map(|_| r.pick(NAME_PARTS)).collect::<Vec<_>>().join("-");
    let mut desc: String = (0..3 + r.below(14)).map(|_| r.pick(DESC_WORDS)).collect::<Vec<_>>().join(" ");
    let body = match r.below(4) { 0 => String::new(), 1 => "# Steps\n1. Ask first.\n".into(), 2 => "Text\n---\nA line of dashes above is part of the body.\n".into(), _ => "سطر عربي\nname: not-a-header\n".into() };
    let kind = if hard { r.below(18) } else { r.below(9) };
    let mut head = vec![];
    let mut want_desc = desc.clone();
    let mut want = None;
    match kind {
        0 => { head.push(format!("name: {name}")); head.push(format!("description: \"{}\"", desc.replace('"', "\\\""))); }
        1 => { head.push(format!("description: '{}'", desc.replace('\'', "''"))); head.push(format!("name: '{name}'")); }
        2 => { // folded over lines
            let ws: Vec<&str> = desc.split(' ').collect();
            let mid = ws.len() / 2;
            head.push(format!("name: {name}"));
            head.push("description: >".into());
            head.push(format!("  {}", ws[..mid.max(1)].join(" ")));
            head.push(format!("  {}", ws[mid.max(1)..].join(" ")));
            want_desc = ws.iter().filter(|w| !w.is_empty()).copied().collect::<Vec<_>>().join(" ").trim().to_string();
            if mid.max(1) >= ws.len() { want_desc = ws.join(" ").trim().to_string(); }
        }
        3 => { head.push("# a comment".into()); head.push(format!("name: {name}")); head.push(String::new()); head.push(format!("description: {desc}")); head.push("license: MIT".into()); }
        4 => { // always really bad: a leading hyphen, a capital or an underscore (fixed openly: "" + a name with no hyphen was valid)
            let bad = format!("{}{}", r.pick(&["-", "_", "X"]), name); head.push(format!("name: {bad}")); head.push(format!("description: {desc}")); want = Some(Want::Err(SkillError::BadName(bad.trim().into()))); }
        5 => { head.push(format!("name: {name}")); want = Some(Want::Err(SkillError::NoDescription)); }
        6 => { desc = "ب".repeat(1025); want_desc = desc.clone(); head.push(format!("name: {name}")); head.push(format!("description: {desc}")); want = Some(Want::Err(SkillError::DescriptionTooLong(1025))); }
        7 => { head.push(format!("description: {desc}")); want = Some(Want::Err(SkillError::NoName)); }
        8 => { head.push(format!("name: {name}")); head.push(format!("description: {desc}")); head.push(format!("name: {name}")); want = Some(Want::Err(SkillError::Repeated("name".into()))); }
        9 => { head.push(format!("name: {name}")); head.push(format!("description: {desc}")); head.push("allowed-tools:".into()); head.push("  - Read".into()); }
        10 => { head.push(format!("name:    {name}   ")); head.push(format!("description:\t{desc}  ")); }
        11 => { head.push(format!("name: {name}")); head.push(format!("description: {desc}")); want = Some(Want::Err(SkillError::NoHeader)); }
        // SK-U1 HARD (2026-12-09): an Arabic or capital name is refused, exactly 1,024 characters is fine,
        // odd YAML (a nested metadata map) is kept, a colon or # inside the description stays, and
        // invisible direction marks inside the description are kept exactly
        12 => { let bad = format!("{}-{name}", r.pick(&["مهارة", "ونش", "Crane", "QUOTE"])); head.push(format!("name: {bad}")); head.push(format!("description: {desc}")); want = Some(Want::Err(SkillError::BadName(bad))); }
        13 => { let base: Vec<char> = format!("{desc} ").chars().collect(); desc = (0..1024).map(|k| base[k % base.len()]).collect::<String>(); if desc.ends_with(' ') { desc.pop(); desc.push('.'); } want_desc = desc.clone(); head.push(format!("name: {name}")); head.push(format!("description: {desc}")); }
        14 => { head.push(format!("name: {name}")); head.push(format!("description: {desc}")); head.push("metadata:".into()); head.push("  author: Ali".into()); head.push(format!("  version: \"{}.{}\"", r.below(9), r.below(9))); head.push("license: Apache-2.0".into()); }
        15 => { desc = format!("Use when: {desc} #{}", r.below(99)); want_desc = desc.clone(); head.push(format!("name: {name}")); head.push(format!("description: {desc}")); }
        16 => { desc = format!("{}\u{200f}{}\u{2068}KWD\u{2069}", r.pick(&["عرض سعر", "Quote"]), desc); want_desc = desc.clone(); head.push(format!("name: {name}")); head.push(format!("description: {desc}")); }
        // fixed openly (2026-12-09): a name of digits only ("2027") has no letter to make capital, so it was valid
        _ => { let bad = if name.chars().any(|c| c.is_ascii_alphabetic()) { name.to_uppercase() } else { format!("V{name}") }; head.push(format!("name: {bad}")); head.push(format!("description: {desc}")); want = Some(Want::Err(SkillError::BadName(bad))); }
    }
    let mut text = if kind == 11 { format!("---\n{}\n{body}", head.join("\n")) } else { format!("---\n{}\n---\n{body}", head.join("\n")) };
    if hard && r.chance(30) { text = text.replace('\n', "\r\n"); }
    if hard && r.chance(20) { text = format!("\u{feff}{text}"); }
    let want = want.unwrap_or_else(|| {
        // a name with a "-v2-2027" style is fine; a description made only of spaces can't happen (≥3 words)
        Want::Ok(name.clone(), want_desc.trim().to_string(), body.clone())
    });
    (text, want)
}

fn run(from: u64, n: u64, hard: bool) -> (u64, Vec<String>) {
    let (mut pass, mut bad) = (0, vec![]);
    let mut shapes = std::collections::HashSet::new();
    for s in from..from + n {
        let mut r = seed(s);
        let (text, want) = case(&mut r, hard);
        shapes.insert(text.clone());
        let got = parse(&text);
        let ok = match (&got, &want) {
            (Ok(sk), Want::Ok(nm, d, b)) => &sk.name == nm && &sk.description == d && sk.body.replace("\r\n", "\n") == *b,
            (Err(e), Want::Err(w)) => e == w,
            _ => false,
        };
        if ok { pass += 1 } else if bad.len() < 4 { bad.push(format!("seed {s}: {text:?}\n got {got:?}\n want {want:?}")); }
    }
    println!("  {} different files of {n} ({:.0} %)", shapes.len(), 100.0 * shapes.len() as f64 / n as f64);
    (pass, bad)
}

#[test]
fn reading_sample() {
    for hard in [false, true] { let (p, bad) = run(1, 2_500, hard); println!("skills read hard={hard}: {p}/2500"); assert!(bad.is_empty(), "{}", bad.join("\n")); }
}

#[test]
#[ignore]
fn reading_main_and_held_out() {
    for (from, label) in [(10_000, "main"), (700_000, "held-out")] {
        for hard in [false, true] { let (p, bad) = run(from, 10_000, hard); println!("skills read {label} hard={hard}: {p}/10000"); assert!(bad.is_empty(), "{}", bad.join("\n")); }
    }
}

// ---------- picking ----------

fn sk(name: &str, d: &str) -> Skill { Skill { name: name.into(), description: d.into(), body: String::new(), extra: vec![] } }

fn ali_skills() -> Vec<Skill> {
    vec![
        sk("crane-quotation", "Write a crane rental quotation (price offer) for a client in KWD or EGP with the company template. عرض سعر ايجار ونش للعميل"),
        sk("rfq-analysis", "Analyse a client's RFQ (request for quotation): list requirements, missing information and risks. تحليل طلب عرض السعر"),
        sk("arabic-book-extraction", "Extract an Arabic book or PDF word for word in exact order, no summaries. استخراج كتاب عربي كلمة بكلمة"),
        sk("attune-support-reply", "Reply to an Attune customer support email politely and clearly. رد على ايميل دعم عملاء اتيون"),
        sk("invoice", "Make an invoice with VAT, totals and payment terms for the client. فاتورة بالضريبة والاجمالي"),
        sk("formal-letter", "Write a formal business letter on the company letterhead. جواب رسمي على ورق الشركة"),
        sk("fleet-maintenance-report", "Monthly maintenance report for the crane fleet: hours, repairs, spare parts cost. تقرير صيانة الاسطول قطع غيار"),
        sk("turkish-practice", "Practise Turkish conversation and correct tense mistakes. تدريب على اللغة التركية وتصحيح الازمنة"),
        sk("crane-inspection-checklist", "Daily or periodic crane inspection checklist: wire rope, hooks, hydraulics, load test. فحص الونش اليومي الواير والهيدروليك"),
        sk("power-automate-flow", "Design a Power Automate flow with all variables initialised first and approval emails. فلو باور اوتوميت"),
    ]
}

/// For each skill: words a person would really use (EN and Egyptian Arabic), some not in the description.
const ASKS: &[(&[&str], &[&str])] = &[
    (&["quotation", "crane", "rental", "client", "price", "KWD", "offer"], &["عرض", "سعر", "ونش", "ايجار", "للعميل"]),
    (&["RFQ", "requirements", "missing", "risks", "request", "analyse"], &["تحليل", "طلب", "عرض", "السعر", "الناقص"]),
    (&["extract", "Arabic", "book", "word", "order", "PDF", "summaries"], &["استخراج", "كتاب", "عربي", "كلمة", "بكلمة"]),
    (&["Attune", "support", "email", "customer", "reply"], &["رد", "ايميل", "دعم", "عملاء", "اتيون"]),
    (&["invoice", "VAT", "totals", "payment", "terms"], &["فاتورة", "بالضريبة", "الاجمالي"]),
    (&["formal", "letter", "letterhead", "business"], &["جواب", "رسمي", "ورق", "الشركة"]),
    (&["maintenance", "fleet", "report", "repairs", "spare", "parts", "monthly"], &["تقرير", "صيانة", "الاسطول", "قطع", "غيار"]),
    (&["Turkish", "practise", "conversation", "tense", "mistakes"], &["تدريب", "التركية", "تصحيح", "الازمنة"]),
    (&["inspection", "checklist", "rope", "hooks", "hydraulics", "daily"], &["فحص", "الونش", "اليومي", "الواير", "الهيدروليك"]),
    (&["Power", "Automate", "flow", "variables", "approval"], &["فلو", "باور", "اوتوميت"]),
];
const FILLER_EN: &[&str] = &["please", "can you", "I need", "for tomorrow", "quickly", "thanks", "for Al-Sayer", "today"];
const FILLER_AR: &[&str] = &["لو سمحت", "عايز", "ممكن", "بكرة", "بسرعة", "شكرا", "للساير", "النهارده"];
const OFF: &[&str] = &["what's the weather in Cairo", "how are you", "tell me a joke", "الجو عامل ايه", "ازيك", "كام الساعة دلوقتي", "convert 5 km to miles", "who won the match"];

#[test]
fn picking_measured() {
    let skills = ali_skills();
    let (mut sure_right, mut sure_wrong, mut unsure_has, mut unsure_without, mut none, mut total) = (0, 0, 0, 0, 0, 0);
    let (mut off_sure, mut off_total) = (0, 0);
    let mut wrong = vec![];
    let from: u64 = std::env::var("SKILLS_FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    for s in from..from + 12_500 {
        let mut r = seed(s);
        if r.chance(12) {
            off_total += 1;
            let fill = if r.chance(50) { FILLER_EN } else { FILLER_AR };
            let q = format!("{} {}", r.pick(OFF), r.pick(fill));
            if matches!(pick(&skills, &q), Pick::Sure(_)) { off_sure += 1; if wrong.len() < 5 { wrong.push(format!("off-topic sure: {q}")); } }
            continue;
        }
        total += 1;
        let k = r.below(ASKS.len());
        let ar = r.chance(50);
        let pool = if ar { ASKS[k].1 } else { ASKS[k].0 };
        let n = 1 + r.below(3.min(pool.len()));
        let mut q: Vec<String> = (0..n).map(|_| r.pick(pool).to_string()).collect();
        let fill = if ar { FILLER_AR } else { FILLER_EN };
        q.push(r.pick(fill).to_string());
        if r.chance(25) { let j = r.below(ASKS.len()); let other = if ar { ASKS[j].1 } else { ASKS[j].0 }; q.push(r.pick(other).to_string()); } // a stray word from another job
        let q = q.join(" ");
        match pick(&skills, &q) {
            Pick::Sure(i) if i == k => sure_right += 1,
            Pick::Sure(i) => { sure_wrong += 1; if wrong.len() < 5 { wrong.push(format!("{q} → {} (want {})", skills[i].name, skills[k].name)); } }
            Pick::Unsure(v) if v.contains(&k) => unsure_has += 1,
            Pick::Unsure(_) => unsure_without += 1,
            Pick::None => none += 1,
        }
    }
    let pc = |a: u64, b: u64| 100.0 * a as f64 / b.max(1) as f64;
    println!("skill pick, {total} on-topic: sure+right {:.1} %, sure+WRONG {sure_wrong} ({:.2} %), unsure (right one listed) {:.1} %, unsure (not listed) {:.1} %, none {:.1} %",
        pc(sure_right, total), pc(sure_wrong, total), pc(unsure_has, total), pc(unsure_without, total), pc(none, total));
    println!("skill pick, {off_total} off-topic: sure {off_sure}");
    println!("examples: {wrong:#?}");
    // the rule: a wrong skill used while "sure" is worse than asking. Allow at most 0.5 % here
    // (a request with a stray word from another job can honestly look like that job); off-topic never.
    assert!(pc(sure_wrong, total) <= 0.5, "too many sure-and-wrong picks");
    assert_eq!(off_sure, 0);
    assert!(pc(sure_right, total) >= 50.0, "the word pick should settle at least half on its own");
}

#[test]
fn header_made_safe_for_claude_only_when_needed() {
    use superapp_engine::skills::claude_safe;
    // already fine (as Claude writes them): untouched
    for ok in ["---\nname: a\ndescription: Write a quote in KWD.\n---\nx", "---\nname: a\ndescription: \"Use when: x\"\n---\n", "---\nname: a\ndescription: >\n  Use when: x\n---\n"] {
        assert_eq!(claude_safe(ok), None, "{ok}");
    }
    assert_eq!(claude_safe("---\nname: rfq-reply\ndescription: Answer an RFQ email: pull out the crane, don't guess #1\n---\n1. x\n").unwrap(),
        "---\nname: rfq-reply\ndescription: 'Answer an RFQ email: pull out the crane, don''t guess #1'\n---\n1. x\n");
    // CRLF, BOM, Arabic and the body all kept; only the one line changes
    let t = "\u{feff}---\r\nname: a-b\r\ndescription: - عرض سعر: ونش\r\nlicense: MIT\r\n---\r\nbody: stays\r\n";
    assert_eq!(claude_safe(t).unwrap(), "\u{feff}---\r\nname: a-b\r\ndescription: '- عرض سعر: ونش'\r\nlicense: MIT\r\n---\r\nbody: stays\r\n");
    assert_eq!(claude_safe("not a skill"), None);
    // the generator: every valid file keeps its exact name, description and body after the fix
    for hard in [false, true] {
        for s in 1..2_500u64 {
            let mut r = seed(s);
            let (text, _) = case(&mut r, hard);
            if let (Ok(a), Some(f)) = (parse(&text), claude_safe(&text)) {
                assert_eq!(parse(&f).unwrap(), a, "seed {s}");
                assert_eq!(claude_safe(&f), None, "seed {s}: fixed once is enough");
            }
        }
    }
}
