//! Job finder: 10,000 messages composed from Ali-style parts (English, Egyptian, formal Arabic, Franco,
//! mixed), half of them in HARD mode (extra spaces, line breaks, invisible marks, tatweel, diacritics,
//! Eastern digits, emoji, cut-off endings). Each case knows its true job. Honest pass rates are printed;
//! the 2,500 sample must stay above its mark on every run.

use superapp_engine::choose::Job;
use superapp_engine::jobs::{clean, detect};
use superapp_engine::rng::Rng;
use std::collections::{HashMap, HashSet};

fn below(r: &mut Rng, n: usize) -> usize { (r.next_u64() % n.max(1) as u64) as usize }
fn pick<'a>(r: &mut Rng, xs: &[&'a str]) -> &'a str { xs[below(r, xs.len())] }

const GENERAL_EN: &[&str] = &[
    "What is the capital of France", "Write an email to a client about the crane rental price", "Explain how hydraulic cylinders work",
    "How many tons can a 100-ton crane lift at 20 m radius", "Give me a plan for my week", "Translate this to English: shokran",
    "What should I eat before the gym", "Summarize the main idea of change management", "Make a quote for a 50 ton crane for 3 days",
    "How do I calculate VAT on 15000 EGP", "Tell me a joke", "What's the difference between a tower crane and a mobile crane",
];
const GENERAL_FORMAL: &[&str] = &[
    "ما هو الفرق بين الرافعة البرجية والرافعة المتحركة", "أريد شرحاً لنظام الهيدروليك في الرافعات", "كيف يمكنني حساب الضريبة على المبيعات",
    "اكتب لي خطاباً رسمياً إلى العميل بخصوص التأخير", "هل هذا العقد صحيح من الناحية القانونية", "لماذا يرتفع ضغط الزيت في المحرك",
    "ما هي شروط السلامة عند رفع الأحمال", "أود معرفة سعر الصرف اليوم",
];
const EGY: &[&str] = &[
    "عايز اعرف ازاي الونش ده بيشتغل", "ايه الفرق بين الونش ده والتاني", "ممكن تكتبلي رسالة للعميل عشان الفلوس اتأخرت", "الواد اللي في الموقع بيقول الونش مش راضي يشتغل",
    "عاوز خطة للأسبوع ده عشان ورايا شغل كتير", "هو انا ليه تعبان كده النهارده", "فين أحسن مكان أصلّح فيه العربية", "قولي ازيك وبعدين اشرحلي الضريبة دي",
    "اكتبلي بوست للشركة بتاعتنا", "احنا محتاجين ونش ٥٠ طن بكره الصبح", "لسه مفيش رد من العميل اعمل ايه", "الحسبة دي صح ولا غلط",
];
const FRANCO: &[&str] = &[
    "3ayez a3raf ezay el winch byesht8al", "eh el far2 ben el 2 cranes dol", "momken tekteb risala lel 3ameel 3shan el felous", "ana ta3ban awi ennaharda leh",
    "delwa2ty 3ayez plan lel osbo3", "ya3ni a3mel eh m3 el 3ameel da", "el winch msh rady yesht8al ya basha",
];
const CODE: &[&str] = &[
    "```python\nprint(area(10, 20))\n```\nwhy does this fail", "Fix this bug in my React component", "Write a SQL query that lists late invoices",
    "TypeError: undefined is not a function in my app", "function total(a, b) {\n  return a + b;\n}\nwhat does this do", "how do I write a python script to rename files",
    "عايز كود بايثون يحسب مساحة الأرض", "اكتبلي كود جافا سكريبت للزرار ده", "Traceback (most recent call last):\n  File \"x.py\", line 3\nNameError: name 'y' is not defined",
    "make a VBA macro for Excel that sums column B", "مش فاهم الباج ده في الكود", "error[E0499]: cannot borrow as mutable more than once", "3ayez code python ye7seb el mesa7a",
];
const SEARCH: &[&str] = &[
    "What did the Liebherr manual say about outrigger pressure in my files", "دور في ملفاتي على عقد شركة النصر", "In the PDF, where is the load chart",
    "ابحث في الكتاب عن باب الجهاد", "find in my documents the invoice from March", "which file has the Grove maintenance schedule", "دورلي على فاتورة شهر ٣",
    "where did I save the Sany warranty", "في الكتاب، الشيخ قال ايه عن الشرط ده", "search my notes for the meeting with Hany", "fe el pdf fen el load chart",
];
const SECOND: &[&str] = &[
    "Can you give me a second opinion on this answer", "عايز رأي تاني في الحسبة دي", "double check this calculation: 15000 * 0.14 = 2100",
    "Get another opinion on whether this contract is fair", "رأي ثاني لو سمحت في الخطة دي", "check your answer again please", "ra2y tany f el kalam da",
];
const PHOTO_TEXT: &[&str] = &["What's wrong here", "ايه المشكلة هنا", "Read the plate on this crane", "اقرالي الكلام اللي في الصورة", "Is this safe", "ده نوع ونش ايه", "Describe this"];
const PHOTO_NO_IMG: &[&str] = &["look at this photo and tell me the crane model", "في الصورة دي الونش مايل ولا لا", "what's in the screenshot"];

const PRE: &[&str] = &["", "", "", "hi ", "please ", "لو سمحت ", "يا عم ", "ya basha ", "Claude, ", "سؤال: "];
const POST: &[&str] = &["", "", "?", "؟", " please", " بسرعة", " 🙏", " thanks", "!!", " 😅"];

struct Case { text: String, image: bool, job: Job, shape: String, hard: bool }

fn hard(r: &mut Rng, s: &str) -> (String, String) {
    let mut out = String::new();
    let mut tags = Vec::new();
    for ch in s.chars() {
        match below(r, 60) {
            0 if ch == ' ' => { out.push_str("   "); tags.push("spaces"); continue; }
            1 if ch == ' ' => { out.push('\n'); tags.push("newline"); continue; }
            2 => { out.push('\u{200F}'); tags.push("rlm"); }
            3 if ('\u{0621}'..='\u{064A}').contains(&ch) => { out.push(ch); out.push_str("ـــ"); tags.push("tatweel"); continue; }
            4 if ('\u{0621}'..='\u{064A}').contains(&ch) => { out.push(ch); out.push('\u{064E}'); tags.push("diacritic"); continue; }
            _ => {}
        }
        if ch.is_ascii_digit() && r.chance(50) { out.push(char::from_u32('٠' as u32 + ch as u32 - '0' as u32).unwrap()); tags.push("eastern"); continue; }
        out.push(ch);
    }
    if r.chance(20) { out.insert(0, '\u{202B}'); tags.push("embed"); }
    if r.chance(15) { out.push_str(" 🏗️"); tags.push("emoji"); }
    tags.sort(); tags.dedup();
    (out, tags.join("+"))
}

fn compose(seed: u64) -> Case {
    let mut r = Rng::new(seed);
    let kind = below(&mut r, 8);
    let (list, job, image): (&[&str], Job, bool) = match kind {
        0 => (if r.chance(60) { GENERAL_EN } else { GENERAL_FORMAL }, Job::General, false),
        1 => (EGY, Job::EgyptianArabic, false),
        2 => (FRANCO, Job::EgyptianArabic, false),
        3 => (CODE, Job::Coding, false),
        4 => (SEARCH, Job::Search, false),
        5 => (SECOND, Job::SecondOpinion, false),
        6 => (PHOTO_TEXT, Job::Photos, true),
        _ => (PHOTO_NO_IMG, Job::Photos, false),
    };
    let core = pick(&mut r, list);
    let pre = pick(&mut r, PRE);
    let post = pick(&mut r, POST);
    // A formal/English request with an Egyptian greeting stays what it is; only friendly prefixes are mixed in.
    let pre = if job == Job::General && (pre == "يا عم " || pre == "ya basha ") { "" } else { pre };
    let text = format!("{pre}{core}{post}");
    let is_hard = r.chance(50);
    let (text, tags) = if is_hard { hard(&mut r, &text) } else { (text, String::new()) };
    Case { shape: format!("{kind}|{core}|{pre}|{post}|{tags}"), text, image, job, hard: is_hard }
}

fn run(from: u64, n: u64, print: bool) -> (f64, Vec<String>) {
    let mut ok = 0u64;
    let mut per: HashMap<String, (u64, u64)> = HashMap::new();
    let mut shapes = HashSet::new();
    let mut fails = Vec::new();
    let mut sure_wrong = 0;
    for s in from..from + n {
        let c = compose(s);
        shapes.insert(c.shape.clone());
        let d = detect(&c.text, c.image);
        let e = per.entry(format!("{:?}{}", c.job, if c.hard { " HARD" } else { "" })).or_default();
        e.1 += 1;
        if d.job == c.job { ok += 1; e.0 += 1; } else {
            if d.sure { sure_wrong += 1; }
            if fails.len() < 8 { fails.push(format!("seed {s}: {:?} wanted {:?} ({:?}) :: {:?}", d.job, c.job, d.why, c.text)); }
        }
    }
    let rate = ok as f64 / n as f64;
    if print {
        let mut keys: Vec<_> = per.keys().cloned().collect();
        keys.sort();
        for k in keys { let (a, b) = per[&k]; println!("  {k:<22} {a}/{b} = {:.1} %", 100.0 * a as f64 / b as f64); }
        println!("  all: {ok}/{n} = {:.2} %, wrong while 'sure': {sure_wrong}, different shapes: {:.0} %", 100.0 * rate, 100.0 * shapes.len() as f64 / n as f64);
    }
    (rate, fails)
}

#[test]
fn ten_thousand_messages() {
    let (rate, fails) = run(1, 10_000, true);
    assert!(rate >= 0.995, "{rate}: {fails:#?}");
}

#[test]
fn held_out_messages() {
    let (rate, fails) = run(4_000_001, 10_000, true);
    assert!(rate >= 0.995, "{rate}: {fails:#?}");
}

#[test]
fn sample_2500_stays_above_mark() {
    let (rate, fails) = run(31_337, 2_500, false);
    assert!(rate >= 0.995, "{rate}: {fails:#?}");
}

#[test]
fn known_cases() {
    // English that merely contains Franco-looking words stays General.
    for t in ["eh, what time is it", "Ana is my friend", "when is the meeting", "the fen near Cambridge"] {
        assert_eq!(detect(t, false).job, Job::General, "{t}");
    }
    assert_eq!(detect("عايـــز", false).job, Job::EgyptianArabic);
    assert_eq!(clean("عَايِز ٣٥"), "عايز 35");
    assert_eq!(detect("", false).job, Job::General);
    assert_eq!(detect("   \n ", true).job, Job::Photos);
    // A second opinion wins even with a photo or code in it.
    assert_eq!(detect("second opinion on this ```code```", true).job, Job::SecondOpinion);
    // Only one weak code word: Coding, but not sure.
    let d = detect("what is an api", false);
    assert_eq!((d.job, d.sure), (Job::Coding, false));
}

/// Fresh sentences written AFTER the rules. First run (before any fix): 37/40 = 92 %, 1 wrong while sure.
/// The 3 misses were then fixed (مين/اللي, camelCase), so this list is no longer unseen; new fresh lists come later. The honest number is printed;
/// the mark is lower on purpose: the manager model will look again at anything not "sure".
#[test]
fn fresh_sentences_honest_rate() {
    let cases: &[(&str, bool, Job)] = &[
        ("How much diesel does a 200 ton crane burn per hour", false, Job::General),
        ("Draft a WhatsApp message to Ahmed about Sunday's job", false, Job::General),
        ("ما هي أفضل طريقة لصيانة الحبال الفولاذية", false, Job::General),
        ("اشرح لي قانون العمل المصري بخصوص الإجازات", false, Job::General),
        ("What's 15% of 87,500", false, Job::General),
        ("Plan a trip to Istanbul for 4 days", false, Job::General),
        ("الونش التيريكس بيطلع صوت غريب من الموتور", false, Job::EgyptianArabic),
        ("ابعتلي ملخص للاجتماع بتاع امبارح", false, Job::EgyptianArabic),
        ("هو الزيت ده ينفع للهيدروليك ولا لأ", false, Job::EgyptianArabic),
        ("مين اللي المفروض يدفع تأمين الونش", false, Job::EgyptianArabic),
        ("انا محتاج اعرف السواق هيوصل امتى", false, Job::EgyptianArabic),
        ("enta fahem el mawdoo3 walla la2", false, Job::EgyptianArabic),
        ("3ayzin nesta2gar winch 100 ton", false, Job::EgyptianArabic),
        ("ezay a7seb el load chart", false, Job::EgyptianArabic),
        ("Why does my useEffect run twice", false, Job::Coding),
        ("refactor this:\nconst x = 1;\nlet y = x + 2;", false, Job::Coding),
        ("write a powershell script to back up my documents", false, Job::Coding),
        ("ازاي اعمل function في اكسل تجمع العمود", false, Job::Coding),
        ("git says merge conflict, what now", false, Job::Coding),
        ("In my files, what's the rental price we gave Orascom", false, Job::Search),
        ("دور في الملفات بتاعتي على رخصة الونش", false, Job::Search),
        ("which document mentions the Zoomlion inspection", false, Job::Search),
        ("في الكتاب بتاع الفقه، باب البيوع بيقول ايه", false, Job::Search),
        ("search my notes for the gym plan", false, Job::Search),
        ("Can you double-check my VAT math", false, Job::SecondOpinion),
        ("عايز رأي تاني على العرض ده", false, Job::SecondOpinion),
        ("get a second opinion from the other model", false, Job::SecondOpinion),
        ("what does this sign say", true, Job::Photos),
        ("ده كسر ولا خدش؟", true, Job::Photos),
        ("", true, Job::Photos),
        ("check the photo I sent, is the outrigger level", false, Job::Photos),
        ("هو الونش اللي في الصورة ده سعته كام", false, Job::Photos),
        ("Remind me what a counterweight does", false, Job::General),
        ("لو سمحت عايز جدول مذاكرة", false, Job::EgyptianArabic),
        ("Thanks!", false, Job::General),
        ("ok", false, Job::General),
        ("شكرا", false, Job::General),
        ("tamam ya basha", false, Job::EgyptianArabic),
        ("Make an invoice for Hassan Allam, 3 days, 50 ton", false, Job::General),
        ("مساء الخير", false, Job::General),
    ];
    let mut ok = 0;
    let mut wrong_sure = Vec::new();
    for (t, img, want) in cases {
        let d = detect(t, *img);
        if d.job == *want { ok += 1 } else {
            println!("  fresh miss: {t:?} → {:?} (sure: {}) wanted {want:?} {:?}", d.job, d.sure, d.why);
            if d.sure { wrong_sure.push(*t); }
        }
    }
    println!("  fresh sentences: {ok}/{} = {:.0} %, wrong while sure: {}", cases.len(), 100.0 * ok as f64 / cases.len() as f64, wrong_sure.len());
    assert!(ok * 100 >= cases.len() * 85, "fresh rate fell below 85 %");
}
