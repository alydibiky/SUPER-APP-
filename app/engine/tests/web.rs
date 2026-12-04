//! "Needs the internet?" and "what is private?", decided by code.
//! - 10,000 composed questions (English, Egyptian, Franco, mixed; half in HARD mode) must get the right
//!   answer: the right reason for web questions, and NO web for sums, dates, files, explanations, writing.
//! - 10,000 questions with private things put in at random places (phones in 6 forms, amounts in 8,
//!   emails, national IDs, names in other spellings) must find each one, exactly, and nothing else;
//!   the "search without them" text must hold none of them and keep every other word.
//!
//! Held-out seeds and the 2,500 sample too.

use superapp_engine::web::{needs_web, private_parts, without_private, PrivateKind, WebReason};

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str { xs[self.below(xs.len())] }
}

fn ar_digits(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('٠' as u32 + (c as u32 - '0' as u32)).unwrap() } else { c }).collect()
}

fn hard(r: &mut R, s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match r.below(30) {
            0 if ch == ' ' => out.push_str("   "),
            1 if ch == ' ' => out.push('\n'),
            2 if !ch.is_ascii_digit() => { out.push('\u{200F}'); out.push(ch) }
            _ => out.push(ch),
        }
    }
    if r.below(4) == 0 { out = format!("\u{202B}{out}") }
    if r.below(5) == 0 { out.push_str(r.pick(&[" 🙏", " ?", "؟", " please", " لو سمحت"])) }
    out
}

const PRE: &[&str] = &["", "", "", "لو سمحت ", "please ", "عايز اعرف ", "قولي ", "tell me ", "momken ", "ممكن تقولي "];

/// A web question of a given kind.
fn web_q(r: &mut R) -> (String, WebReason) {
    match r.below(8) {
        0 => {
            let cur = r.pick(&["الدولار", "اليورو", "الريال السعودي", "الدرهم", "dollar", "euro", "USD", "the riyal"]);
            let t = match r.below(6) {
                0 => format!("سعر {cur} النهارده كام"),
                1 => format!("{cur} بكام النهارده"),
                2 => format!("{cur} rate today"),
                3 => format!("how much is the {cur} in EGP today"),
                4 => format!("سعر {cur} في البنك الأهلي"),
                _ => format!("exchange rate of the {cur}"),
            };
            (t, WebReason::Rate)
        }
        1 => {
            let thing = r.pick(&["الحديد", "الاسمنت", "الدهب", "السولار", "البنزين", "cement", "steel rebar", "gold", "diesel", "a used Grove crane"]);
            let t = match r.below(5) {
                0 => format!("سعر {thing} النهارده"),
                1 => format!("اسعار {thing} دلوقتي"),
                2 => format!("{thing} price today"),
                3 => format!("what is the current price of {thing}"),
                _ => format!("how much does {thing} cost now"),
            };
            (t, WebReason::PriceNow)
        }
        2 => (r.pick(&["اخبار مصر النهارده", "آخر الأخبار", "news about the new capital", "what happened in Cairo today", "حصل ايه في الدوري امبارح", "ايه اللي حصل في البورصة", "any breaking news"]).to_string(), WebReason::News),
        3 => (r.pick(&["الجو هيبقى عامل ايه بكره في القاهرة", "طقس اسكندرية النهارده", "weather in Cairo tomorrow", "will it rain in Alexandria", "درجة الحرارة كام في العاصمة الإدارية", "forecast for the site this week"]).to_string(), WebReason::Weather),
        4 => (r.pick(&["مين كسب ماتش الأهلي", "نتيجة ماتش الزمالك كام", "who won the match last night", "Al Ahly final score", "نتيجة الماتش ايه"]).to_string(), WebReason::Results),
        5 => (r.pick(&["what is the latest version of llama.cpp", "أحدث إصدار من ويندوز", "latest update for the PX13 BIOS", "اخر اصدار من Qwen", "newest version of Tauri"]).to_string(), WebReason::Latest),
        6 => (r.pick(&["دور على النت على شركات تأجير ونش ٢٠٠ طن", "دورلي على النت عن Liebherr LTM 1200", "search the web for crane rental in Cairo", "google it: Hassan Allam projects", "ابحث على الانترنت عن قوانين الأوناش", "شوف على النت مواعيد معرض القاهرة", "dawar 3al net 3la crane mats"]).to_string(), WebReason::Asked),
        _ => {
            let l = r.pick(&["https://www.liebherr.com/en/egy/products/mobile-cranes", "www.nbe.com.eg", "liebherr.com", "https://github.com/ggml-org/llama.cpp"]);
            (format!("{} {l}", r.pick(&["لخصلي", "what does this page say:", "افتح", "summarise"])), WebReason::Link)
        }
    }
}

/// Questions that must stay on the laptop.
const LOCAL: &[&str] = &[
    "اشرحلي السلندر الهيدروليك بيشتغل ازاي", "how does an outrigger work", "explain load charts simply", "احسب 15000 * 1.14", "حوّل 3 فدان الى متر مربع",
    "كام يوم بين 1/1/2026 و 15/3/2026", "add 30 days to 2026-12-03", "دورلي في ملفاتي على فاتورة حسن علام", "find in my files the LTM1200 manual",
    "اكتبلي ايميل لعميل عن عرض سعر ونش ٥٠ طن", "write a quote for a 50 ton crane for 3 days", "احسبلي سعر الإيجار ٥ ايام ب ٢٠٠٠ في اليوم",
    "علمني كلمة اليوم بالتركي", "make me a plan for today", "what did we decide about the price last time", "translate this to Turkish: the crane arrives tomorrow",
    "fix this code: fn main() { println!(\"hi\") }", "ازاي احسب ضغط الهيدروليك", "what is 15% of 87500", "رتبلي جدول الشغل بتاع الأسبوع ده",
    "compare Grove and Liebherr for a 100 ton job", "ايه الفرق بين الونش التلسكوبي والشبكي", "summarise my notes from yesterday", "صباح الخير",
    "who is the best person to call for crane maintenance in my contacts", "how many tons can a 100-ton crane lift at 20 m radius",
];

fn check_web(seed: u64) -> Result<&'static str, String> {
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let (plain, want) = if r.below(3) == 0 { (r.pick(LOCAL).to_string(), None) } else { let (t, w) = web_q(&mut r); (t, Some(w)) };
    let mut text = format!("{}{plain}", r.pick(PRE));
    if r.below(4) == 0 { text = ar_digits(&text) }
    if r.below(2) == 0 { text = hard(&mut r, &text) }
    let got = needs_web(&text);
    if got == want { Ok(match want { None => "local", Some(_) => "web" }) } else { Err(format!("seed {seed}: {text:?} → {got:?}, wanted {want:?}")) }
}

fn run_web(from: u64, n: u64) -> (Vec<String>, usize) {
    let mut bad = Vec::new();
    let mut shapes = std::collections::HashSet::new();
    for s in from..from + n {
        let mut r = R(s.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let (t, _) = web_q(&mut r);
        shapes.insert(t);
        if let Err(e) = check_web(s) { if bad.len() < 5 { bad.push(e) } }
    }
    (bad, shapes.len())
}

#[test]
fn ten_thousand_needs_web() {
    let (bad, shapes) = run_web(1, 10_000);
    println!("different web questions: {shapes}");
    assert_eq!(bad, Vec::<String>::new());
}
#[test] fn needs_web_held_out() { assert_eq!(run_web(6_100_001, 10_000).0, Vec::<String>::new()); }
#[test] fn needs_web_sample_2500() { assert_eq!(run_web(31, 2_500).0, Vec::<String>::new()); }

// ---- private parts ----

const BASE: &[&str] = &[
    "is this a good price for a 50 ton crane for 3 days", "ده سعر كويس لونش ٥٠ طن ٣ ايام", "send the LTM1200 quote", "ابعتله عرض السعر بتاع الونش",
    "remind me to call about the 2026 contract", "هل ده كويس للمشروع في العاصمة", "can you check this offer", "اكتبله رد مؤدب",
];
const NAMES: &[&str] = &["حسن علام", "أحمد سمير", "Ahmed Samir", "Orascom", "شركة النيل للأوناش"];

/// A private thing written the way people write it: (text, kind, digits that must disappear).
fn private(r: &mut R) -> (String, PrivateKind) {
    match r.below(5) {
        0 => {
            let n = format!("01{}{}", r.pick(&["0", "1", "2", "5"]), (0..8).map(|_| char::from(b'0' + r.below(10) as u8)).collect::<String>());
            let t = match r.below(6) {
                0 => n.clone(),
                1 => format!("{} {} {}", &n[..3], &n[3..7], &n[7..]),
                2 => format!("{}-{}-{}", &n[..3], &n[3..7], &n[7..]),
                3 => format!("+20 {} {} {}", &n[1..3], &n[3..7], &n[7..]),
                4 => format!("0020{}", &n[1..]),
                _ => ar_digits(&n),
            };
            (t, PrivateKind::Phone)
        }
        1 => {
            let v = 100 + r.below(5_000_000);
            let grouped = { let s = v.to_string(); let mut o = String::new(); for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i).is_multiple_of(3) { o.push(',') } o.push(c) } o };
            let t = match r.below(8) {
                0 => format!("{grouped} جنيه"),
                1 => format!("{v} EGP"),
                2 => format!("${v}"),
                3 => format!("{v} دولار"),
                4 => format!("EGP {grouped}"),
                5 => ar_digits(&format!("{} جنيه", grouped.replace(',', "٬"))),
                6 => format!("{v}جنيه"),
                _ => format!("{v} L.E"),
            };
            (t, PrivateKind::Money)
        }
        2 => (format!("{}{}@{}", r.pick(&["ali", "hassan.allam", "sales", "m_samir"]), r.below(100), r.pick(&["gmail.com", "adrighem.com", "nile-cranes.com.eg"])), PrivateKind::Email),
        3 => {
            let id = format!("{}{}", r.pick(&["2", "3"]), (0..13).map(|_| char::from(b'0' + r.below(10) as u8)).collect::<String>());
            (if r.below(3) == 0 { ar_digits(&id) } else { id }, PrivateKind::NationalId)
        }
        _ => {
            let n = r.pick(NAMES);
            // the same name in another spelling: أ→ا, case, a diacritic
            let v: String = match r.below(3) {
                0 => n.replace('أ', "ا"),
                1 => n.to_lowercase(),
                _ => n.chars().flat_map(|c| if c == 'س' { vec![c, '\u{064E}'] } else { vec![c] }).collect(),
            };
            (v, PrivateKind::Name)
        }
    }
}

fn check_private(seed: u64) -> Result<(), String> {
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let base = r.pick(BASE);
    let words: Vec<&str> = base.split(' ').collect();
    let k = 1 + r.below(2);
    let items: Vec<(String, PrivateKind)> = (0..k).map(|_| private(&mut r)).collect();
    // put each item after a random word, with a joining word
    let mut parts: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    let mut placed = Vec::new();
    for (t, kind) in &items {
        let mut at = r.below(parts.len() + 1);
        // Generator fix, said openly: "a 50 EGP 1,000 ton crane" (an amount dropped right after a bare
        // number, with its currency first) is not how anyone writes; the code merges such a pair anyway
        // (`ambiguous_amounts_are_merged`).
        while t.starts_with("EGP") && at > 0 && parts[at - 1].chars().all(|c| c.is_ascii_digit() || ('٠'..='٩').contains(&c)) { at -= 1; }
        let join = r.pick(&["", "", "for", "to", "من", "ل", "with", "بتاع"]);
        let piece = if join.is_empty() { t.clone() } else { format!("{join} {t}") };
        parts.insert(at, piece);
        placed.push((t.clone(), *kind));
    }
    let text = parts.join(" ");
    let names: Vec<String> = NAMES.iter().map(|s| s.to_string()).collect();
    let found = private_parts(&text, &names);
    for (t, kind) in &placed {
        if !found.iter().any(|f| f.kind == *kind && f.text.trim_end_matches('.') == t.as_str()) {
            return Err(format!("seed {seed}: {text:?}: missed {kind:?} {t:?}; found {found:?}"));
        }
    }
    if found.len() != placed.len() { return Err(format!("seed {seed}: {text:?}: found extra {found:?}")); }
    let clean_q = without_private(&text, &found);
    for (t, _) in &placed {
        if clean_q.contains(t.as_str()) { return Err(format!("seed {seed}: {clean_q:?} still has {t:?}")); }
    }
    for w in &words { if !clean_q.contains(w) { return Err(format!("seed {seed}: {clean_q:?} lost the word {w:?}")); } }
    Ok(())
}

fn run_private(from: u64, n: u64) -> Vec<String> { (from..from + n).filter_map(|s| check_private(s).err()).take(5).collect() }

#[test] fn ten_thousand_private_questions() { assert_eq!(run_private(1, 10_000), Vec::<String>::new()); }
#[test] fn private_held_out() { assert_eq!(run_private(4_400_001, 10_000), Vec::<String>::new()); }
#[test] fn private_sample_2500() { assert_eq!(run_private(909, 2_500), Vec::<String>::new()); }

#[test]
fn not_private() {
    let names: Vec<String> = NAMES.iter().map(|s| s.to_string()).collect();
    for t in [
        "I need a 50 ton crane for 3 days", "LTM1200 or LTM1300?", "the 2026 contract", "15000 * 1.14", "3 فدان", "ونش ٥٠ طن", "Qwen3.8 27B", "far2 3ayez",
        "سعر الدولار النهارده كام", "50ton crane", "radius 20 m, 100 tons", "version 1.2.3", "2026-12-03", "page 12345", "room 101",
    ] {
        assert_eq!(private_parts(t, &names), vec![], "{t:?}");
    }
    // a name inside a longer word is not the name
    assert_eq!(private_parts("Orascomm and Hassanin", &names), vec![]);
}

#[test]
fn ambiguous_amounts_are_merged() {
    let p = private_parts("a 50 EGP 1,000 deal", &[]);
    assert_eq!(p.len(), 1, "{p:?}");
    assert_eq!(p[0].text, "50 EGP 1,000");
    assert_eq!(without_private("a 50 EGP 1,000 deal", &p), "a deal");
}

/// 40 fresh sentences written after the code, not in any list above: the honest rate.
/// First run: 36/40 (two of my own labels were wrong at first and are corrected: the ring road and
/// "did diesel change" do need the internet). After adding rain, yesterday, "changed" and traffic: see the run.
#[test]
fn fresh_sentences_honest_rate() {
    let cases: &[(&str, bool)] = &[
        ("الجنيه الاسترليني بكام في السوق السودا", true), ("is the euro going up this week", true), ("سعر طن الحديد عز النهارده كام", true),
        ("what's the gold price right now", true), ("اسعار الشقق في التجمع حاليا", true), ("هل في مطر في القاهرة بكره", true),
        ("what's the temperature in Aswan", true), ("مين كسب في ماتش امبارح", true), ("الأهلي عمل ايه امبارح", true),
        ("any news about the Ras El Hekma project", true), ("ايه اخبار مشروع المونوريل", true), ("latest version of Windows 11", true),
        ("dawar 3al net 3ala crane rental in Alex", true), ("ابحث في جوجل عن شركات الأوناش في السخنة", true), ("open https://www.terex.com and summarise it", true),
        ("الدولار وصل كام", true), ("how much is bitcoin now", true), ("is the ring road open today", true), ("سعر السولار اتغير؟", true), ("ايه احدث موديل ونش من XCMG", true),
        ("اشرحلي ازاي اقرا جدول الأحمال", false), ("how do I calculate outrigger pressure", false), ("احسب 2500 × 12", false), ("كام يوم شغل بين 1/1/2026 و 1/2/2026", false),
        ("رتبلي ملفاتي بتاعة المشروع", false), ("اكتبلي رسالة لحسن اني هتأخر", false), ("what is a counterweight", false), ("ترجم دي للتركي: الونش وصل", false),
        ("summarise this chat", false), ("ازاي اتعلم البرمجة", false), ("give me 5 names for a crane company", false), ("ايه رأيك في عرض السعر ده", false),
        ("نظملي يومي بكره", false), ("فكرني بالاجتماع الساعة 5", false), ("what's 18% VAT on 45,000", false), ("explain the price of a crane: what makes it expensive", false),
        ("هو الونش ده بيشيل كام طن", false), ("what did Ahmed say in the last chat", false), ("write a SQL query for invoices this month", false), ("قولي نكتة", false),
    ];
    let right = cases.iter().filter(|(t, w)| needs_web(t).is_some() == *w).count();
    for (t, w) in cases { if needs_web(t).is_some() != *w { println!("MISS: {t:?} wanted web={w}, got {:?}", needs_web(t)); } }
    println!("fresh sentences: {right}/{}", cases.len());
    assert!(right * 100 >= cases.len() * 85, "{right}/{}", cases.len());
}

/// Found by the chat's generator (desktop tests/web_turn.rs), 2026-12-04: both now have their own test.
#[test]
fn an_email_is_not_a_link_and_double_spaced_phones_are_private() {
    use superapp_engine::web::{needs_web, private_parts, without_private, PrivateKind};
    for t in ["write an email to the site manager call ali.client@example.com", "ازاي الونش بيشتغل عشان m.hassan@site.com.eg", "what is a counterweight for a@b.co"] {
        assert_eq!(needs_web(t), None, "{t}");
    }
    assert!(needs_web("open www.example.com").is_some() && needs_web("check https://a.com/x").is_some(), "real links still count");
    for (t, phone) in [("الجو بكره عشان +20  100  123  4567", "+20  100  123  4567"), ("call 010  1234  5678", "010  1234  5678"), ("كلم ٠١٠ ١٢٣٤  ٥٦٧٨", "٠١٠ ١٢٣٤  ٥٦٧٨")] {
        let p = private_parts(t, &[]);
        assert_eq!(p.iter().map(|x| (x.kind, x.text.as_str())).collect::<Vec<_>>(), vec![(PrivateKind::Phone, phone)], "{t}");
        assert!(!without_private(t, &p).chars().any(|c| c.is_ascii_digit() || ('٠'..='٩').contains(&c)), "{t}");
    }
    // a line break still separates two numbers
    assert!(private_parts("010\n1234 5678", &[]).iter().all(|x| x.kind != PrivateKind::Phone));
}
