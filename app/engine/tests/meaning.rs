//! R3 "find paragraphs by meaning": unit checks (always run) and an honest comparison of
//! word ranking vs meaning ranking vs the two combined, against the real meaning model.
//!
//! The comparison needs SUPERAPP_REAL_LLAMA (llama-server) and SUPERAPP_E5_MODEL (the
//! multilingual-e5-small GGUF file). Without them it prints SKIPPED.
//!
//! The paragraphs below are TEST FIXTURES written for this test: their numbers are made up and are
//! not facts. Each topic has: the paragraph that answers (in English and Arabic), "near misses"
//! that share many words but do not answer, and questions in English, formal Arabic, Egyptian
//! Arabic and mixed.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use superapp_engine::meaning::{as_passage, as_query, blend, cosine, embed, fuse, parse_embeddings};
use superapp_engine::research::scored_chunks;
use superapp_engine::rng::Rng;

// ---------- unit checks (always run) ----------

#[test]
fn engine_answers_are_read_by_index() {
    let body = r#"{"data":[{"index":1,"embedding":[0,1]},{"index":0,"embedding":[1,0]}]}"#;
    assert_eq!(parse_embeddings(body, 2).unwrap(), vec![vec![1.0, 0.0], vec![0.0, 1.0]]);
    assert!(parse_embeddings(body, 3).is_err(), "a missing fingerprint is an error");
    assert!(parse_embeddings(r#"{"data":[{"index":0,"embedding":[1]},{"index":1,"embedding":[1,2]}]}"#, 2).is_err(), "uneven sizes");
    assert!(parse_embeddings(r#"{"data":[{"index":5,"embedding":[1]}]}"#, 1).is_err(), "index out of range");
    assert!(parse_embeddings("not json", 1).is_err());
}

#[test]
fn blend_lets_meaning_decide_and_words_break_ties() {
    let b = blend(&[5.0, 0.0, 2.5], &[0.80, 0.85, 0.80]);
    assert!(b[1] > b[0], "meaning decides: {b:?}");
    assert!(b[0] > b[2], "words break the tie: {b:?}");
    let n = blend(&[0.0, -1.0], &[0.5, 0.4]);
    assert!((n[0] - 0.5).abs() < 1e-6 && (n[1] - 0.4).abs() < 1e-6, "no words → meaning alone: {n:?}");
}

#[test]
fn cosine_and_fuse_basics() {
    assert!((cosine(&[1.0, 0.0], &[2.0, 0.0]) - 1.0).abs() < 1e-6);
    assert!(cosine(&[1.0, 0.0], &[0.0, 3.0]).abs() < 1e-6);
    assert_eq!(cosine(&[0.0, 0.0], &[1.0, 1.0]), 0.0);
    assert_eq!(cosine(&[1.0], &[1.0, 1.0]), 0.0);
    // first in both beats everything; a swap of places gives the same total
    let f = fuse(&[3.0, 2.0, 1.0], &[0.9, 0.1, 0.5]);
    assert!(f[0] > f[1] && f[0] > f[2], "{f:?}");
    let s = fuse(&[2.0, 1.0], &[0.1, 0.9]);
    assert!((s[0] - s[1]).abs() < 1e-12, "{s:?}");
    // equal everywhere → word order (first) wins ties
    let g = fuse(&[1.0, 1.0], &[0.5, 0.5]);
    assert!(g[0] >= g[1]);
    assert_eq!(as_query("  سعر   ونش \n"), "query: سعر ونش");
}

// ---------- the comparison ----------

struct Topic {
    gold: [&'static str; 2],          // EN, AR
    near: &'static [&'static str],    // share words, do not answer
    asks: &'static [&'static str],    // EN, formal AR, Egyptian AR, mixed
    lines: [&'static str; 2],         // search lines EN, AR
}

const TOPICS: &[Topic] = &[
    Topic {
        gold: ["A used Liebherr LTM 1100 mobile crane from 2005 sells for about EUR 180,000, depending on its operating hours and condition.",
               "سعر ونش ليبهير LTM 1100 موديل 2005 المستعمل حوالي 180 ألف يورو، ويختلف حسب ساعات التشغيل وحالة الونش."],
        near: &["Liebherr LTM 1100 technical data: maximum load 100 t, telescopic boom 52 m, 5 axles.",
                "أسعار ثلاجات ليبهير في مصر تبدأ من 60 ألف جنيه في معارض الأجهزة المنزلية.",
                "المواصفات الفنية لونش ليبهير LTM 1100: حمولة قصوى 100 طن وذراع 52 متر."],
        asks: &["how much is a used Liebherr LTM 1100 crane", "كم سعر رافعة ليبهير LTM 1100 المستعملة", "الونش الليبهير 1100 المستعمل بكام", "سعر used Liebherr 1100"],
        lines: ["used Liebherr LTM 1100 price", "سعر ليبهير LTM 1100 مستعمل"],
    },
    Topic {
        gold: ["Change the crane's hydraulic oil every 2,000 operating hours or once a year, whichever comes first.",
               "يتم تغيير زيت الهيدروليك في الونش كل 2000 ساعة تشغيل أو مرة كل سنة، أيهما أقرب."],
        near: &["Hydraulic oil prices rose by 10 percent this year because of higher base oil costs.",
                "Change the carrier engine oil every 500 hours; the engine oil filter is under the cab.",
                "أسعار زيت الهيدروليك زادت 10 في المية السنة دي."],
        asks: &["how often should I change the hydraulic oil in a crane", "متى يجب تغيير زيت الهيدروليك في الرافعة", "زيت الهيدروليك بتاع الونش بيتغير كل قد ايه", "امتى اغير hydraulic oil للونش"],
        lines: ["crane hydraulic oil change interval hours", "مدة تغيير زيت الهيدروليك للونش"],
    },
    Topic {
        gold: ["The Opel Grandland Hybrid with 224 hp can drive about 57 km on electricity alone in the WLTP test.",
               "أوبل جراندلاند هايبرد بقوة 224 حصان تقطع حوالي 57 كم بالكهرباء فقط حسب اختبار WLTP."],
        near: &["The Opel Grandland Hybrid has a 1.6 turbo petrol engine and an 8-speed automatic gearbox.",
                "Opel Grandland prices in Egypt start from 1.9 million pounds for the petrol version.",
                "أوبل جراندلاند هايبرد فيها شاشة 12 بوصة وكاميرا خلفية."],
        asks: &["how far can the Grandland Hybrid 224 hp drive on electric only", "ما مدى القيادة الكهربائية لأوبل جراندلاند هايبرد", "الجراندلاند الهايبرد بتمشي كام كيلو على الكهربا بس", "Grandland hybrid بتمشي كام km كهربا"],
        lines: ["Opel Grandland Hybrid 224 hp electric range", "مدى جراندلاند هايبرد الكهربائي"],
    },
    Topic {
        gold: ["Today one US dollar equals 47.6 Egyptian pounds at the Central Bank of Egypt.",
               "سعر الدولار الأمريكي اليوم 47.6 جنيه مصري في البنك المركزي المصري."],
        near: &["The history of the dollar in Egypt: the pound was floated in 2016 and again in 2024.",
                "سعر اليورو اليوم 51.2 جنيه في البنوك المصرية.",
                "The Central Bank of Egypt kept interest rates unchanged at its last meeting."],
        asks: &["what is the dollar to Egyptian pound rate today", "كم سعر صرف الدولار مقابل الجنيه اليوم", "الدولار النهاردة بكام", "سعر dollar النهاردة"],
        lines: ["USD to EGP exchange rate today", "سعر الدولار اليوم في مصر"],
    },
    Topic {
        gold: ["Cairo tomorrow: sunny, high of 24°C and low of 13°C, light north wind.",
               "طقس القاهرة غدا: مشمس، العظمى 24 درجة والصغرى 13 درجة، ورياح شمالية خفيفة."],
        near: &["Cairo's climate in summer: average highs around 35°C from June to August.",
                "طقس الإسكندرية غدا: أمطار خفيفة والعظمى 20 درجة.",
                "Cairo International Airport: flights delayed tomorrow morning."],
        asks: &["what is the weather in Cairo tomorrow", "ما حالة الطقس في القاهرة غدا", "الجو في القاهرة بكرة عامل ايه", "weather القاهرة بكرة"],
        lines: ["Cairo weather tomorrow forecast", "طقس القاهرة غدا"],
    },
    Topic {
        gold: ["The Turkish past tense adds -dı, -di, -du or -dü to the verb stem: gel + di + m = geldim, I came.",
               "زمن الماضي في التركي بيضيف -dı أو -di أو -du أو -dü لجذر الفعل: geldim يعني أنا جيت."],
        near: &["The Turkish future tense adds -ecek or -acak: geleceğim, I will come.",
                "Turkish Airlines flights from Cairo to Istanbul take about two hours.",
                "المستقبل في اللغة التركية بيضيف -ecek أو -acak للفعل."],
        asks: &["how do I make the past tense in Turkish", "كيف أصوغ زمن الماضي في اللغة التركية", "ازاي اعمل الماضي في التركي", "past tense في التركي ازاي"],
        lines: ["Turkish past tense suffix di", "الماضي في اللغة التركية"],
    },
    Topic {
        gold: ["The standard VAT rate in Egypt is 14 percent on most goods and services.",
               "سعر ضريبة القيمة المضافة في مصر 14 في المئة على معظم السلع والخدمات."],
        near: &["Egypt's income tax brackets go up to 27.5 percent for the highest incomes.",
                "VAT in Saudi Arabia is 15 percent since 2020.",
                "ضريبة الدخل في مصر شرائح تصل إلى 27.5 في المئة."],
        asks: &["what is the VAT rate in Egypt", "ما نسبة ضريبة القيمة المضافة في مصر", "الضريبة المضافة في مصر كام في المية", "VAT في مصر كام"],
        lines: ["Egypt VAT rate", "نسبة ضريبة القيمة المضافة مصر"],
    },
    Topic {
        gold: ["In Power Automate, the approver's comments are in the 'Responses Comments' output of the 'Start and wait for an approval' action.",
               "في Power Automate تلاقي تعليق المعتمد في مخرج Responses Comments من خطوة Start and wait for an approval."],
        near: &["Power Automate per-user plan costs 15 dollars a month.",
                "In Power Apps, a gallery shows a list of SharePoint items on a canvas screen.",
                "سعر اشتراك Power Automate للمستخدم 15 دولار في الشهر."],
        asks: &["how do I get the approval comments in Power Automate", "كيف أحصل على تعليقات الموافقة في باور أوتوميت", "ازاي اجيب الكومنت بتاع الموافقة في Power Automate", "approval comments فين في Power Automate"],
        lines: ["Power Automate approval comments output", "تعليقات الموافقة باور أوتوميت"],
    },
    Topic {
        gold: ["To read a crane load chart, find the boom length column and the radius row; the cell where they meet is the maximum load in tonnes with outriggers fully extended.",
               "لقراءة جدول الأحمال للونش: دور على عمود طول الذراع وصف نصف القطر، والخانة اللي بيتقابلوا فيها هي أقصى حمولة بالطن والرجول مفتوحة على الآخر."],
        near: &["Outrigger pads for mobile cranes come in sizes from 600 to 1,200 mm.",
                "A crane boom length can be extended with a lattice jib of up to 30 m.",
                "مقاسات قواعد رجول الونش من 600 إلى 1200 مم."],
        asks: &["how do I read a crane load chart", "كيف أقرأ جدول الأحمال للرافعة", "ازاي اقرا جدول الحمولة بتاع الونش", "load chart بتاع الونش بيتقري ازاي"],
        lines: ["how to read crane load chart radius boom length", "قراءة جدول أحمال الونش"],
    },
    Topic {
        gold: ["A cup of black tea has about 47 mg of caffeine, while green tea has about 28 mg.",
               "كوباية الشاي الأسود فيها حوالي 47 مجم كافيين، والشاي الأخضر حوالي 28 مجم."],
        near: &["A cup of coffee has about 95 mg of caffeine.",
                "Black tea is grown mostly in India, Kenya and Sri Lanka.",
                "طريقة عمل الشاي بالنعناع: سيب النعناع 3 دقايق في المية السخنة."],
        asks: &["how much caffeine is in black tea compared to green tea", "كم كمية الكافيين في الشاي الأسود مقارنة بالأخضر", "الشاي الاسود فيه كافيين قد ايه عن الاخضر", "caffeine في الشاي الاسود والاخضر"],
        lines: ["caffeine black tea vs green tea mg", "كمية الكافيين في الشاي"],
    },
    Topic {
        gold: ["The Grove GMK5250L lifts up to 250 tonnes and has a 70 m main boom.",
               "ونش جروف GMK5250L يرفع حتى 250 طن وطول ذراعه الرئيسي 70 متر."],
        near: &["Used Grove GMK5250L cranes are listed from EUR 600,000 on dealer sites.",
                "Grove was founded in 1947 in Pennsylvania and is now part of Manitowoc.",
                "أسعار ونش جروف المستعمل تبدأ من 600 ألف يورو."],
        asks: &["what is the maximum capacity of the Grove GMK5250L", "ما الحمولة القصوى لرافعة جروف GMK5250L", "الجروف 5250 بيشيل كام طن", "Grove 5250 بيشيل كام ton"],
        lines: ["Grove GMK5250L max capacity tonnes", "حمولة جروف GMK5250L"],
    },
    Topic {
        gold: ["If the crane's slewing stops at one point, check the slip ring brushes for wear and dirt; worn brushes lose contact as the superstructure turns.",
               "لو الونش وقف عن اللف عند نقطة معينة، افحص فرش الحلقة الدوارة (slip ring) من التآكل والتراب؛ الفرش الدايبة بتفقد التلامس وهي بتلف."],
        near: &["Slip ring prices start at 200 dollars for small industrial models.",
                "The slewing ring bearing should be greased every 50 hours.",
                "تشحيم رولمان اللف للونش كل 50 ساعة تشغيل."],
        asks: &["why does my crane stop slewing at one point", "لماذا تتوقف الرافعة عن الدوران عند نقطة معينة", "الونش بيقف عن اللف عند حتة معينة ليه", "الونش بيعمل stop في ال slewing ليه"],
        lines: ["crane slewing stops at one position slip ring", "الونش يتوقف عن اللف"],
    },
];

const OFF: &[&str] = &[
    "Al Ahly won the league after a 2-0 win in the last match of the season.",
    "النيل أطول نهر في العالم ويمر بإحدى عشرة دولة.",
    "Recipe: koshari is rice, lentils, pasta and a spicy tomato sauce.",
    "مواعيد مترو القاهرة من 5 الصبح لحد 1 بالليل.",
    "The new iPhone has a larger battery and a faster chip.",
    "أفضل أماكن السياحة في الغردقة للغطس.",
];

fn arabic_digits(s: &str) -> String { s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('٠' as u32 + (c as u32 - '0' as u32)).unwrap() } else { c }).collect() }
fn has_arabic(s: &str) -> bool { s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) }

/// HARD variant of a question, as Ali might type it on the phone.
fn hard(q: &str, r: &mut Rng) -> String {
    let mut s = q.to_string();
    match r.range(0, 6) {
        0 => s = s.split(' ').collect::<Vec<_>>().join("   "),
        1 => s = format!("\u{200F}{s}\u{200F}"),
        2 => s = arabic_digits(&s),
        3 => s = format!("{s} 🙏"),
        4 => { let w: Vec<&str> = s.split(' ').collect(); if w.len() > 3 { s = w[..w.len() - 1].join(" "); } } // cut off
        _ => s = s.replace('ا', "ـا").replace(' ', "\n"),
    }
    s
}

struct Case { ask: String, terms: String, cands: Vec<String>, gold: usize, cross: bool, near: bool, hard: bool }

/// One composed case: a question form, a search-line mode, the answering paragraph in some language,
/// near misses, other topics' paragraphs and off-topic text, shuffled.
fn compose(seed: u64) -> Case {
    let mut r = Rng::new(seed);
    let t = &TOPICS[r.range(0, TOPICS.len() as u64 - 1) as usize];
    let hard_mode = r.chance(30);
    let mut ask = t.asks[r.range(0, t.asks.len() as u64 - 1) as usize].to_string();
    if hard_mode { ask = hard(&ask, &mut r); }
    let ask_ar = has_arabic(&ask);
    let terms = match r.range(0, 2) {
        0 => format!("{ask} {} {}", t.lines[0], t.lines[1]),
        1 => format!("{ask} {}", t.lines[if ask_ar { 1 } else { 0 }]),
        _ => ask.clone(),
    };
    let gl = r.range(0, 1) as usize;
    let mut cands: Vec<String> = vec![t.gold[gl].to_string()];
    let with_near = r.chance(80);
    if with_near { for n in t.near { if r.chance(70) { cands.push(n.to_string()); } } }
    for _ in 0..r.range(2, 6) {
        let o = &TOPICS[r.range(0, TOPICS.len() as u64 - 1) as usize];
        if std::ptr::eq(o, t) { continue; }
        let pick = if r.chance(50) { o.gold[r.range(0, 1) as usize] } else { o.near[r.range(0, o.near.len() as u64 - 1) as usize] };
        if !cands.iter().any(|c| c == pick) { cands.push(pick.to_string()); }
    }
    for _ in 0..r.range(0, 3) { let o = OFF[r.range(0, OFF.len() as u64 - 1) as usize]; if !cands.iter().any(|c| c == o) { cands.push(o.to_string()); } }
    // shuffle, remembering where the answer went
    let mut idx: Vec<usize> = (0..cands.len()).collect();
    for i in (1..idx.len()).rev() { let j = r.range(0, i as u64) as usize; idx.swap(i, j); }
    let shuffled: Vec<String> = idx.iter().map(|&i| cands[i].clone()).collect();
    let gold = idx.iter().position(|&i| i == 0).unwrap();
    Case { cross: ask_ar != (gl == 1), near: with_near, hard: hard_mode, ask, terms, cands: shuffled, gold }
}

fn place(scores: &[f64], gold: usize) -> usize {
    // 0 = first; ties count against the answer (honest)
    scores.iter().enumerate().filter(|(i, s)| *i != gold && **s >= scores[gold]).count()
}

#[derive(Default, Clone, Copy)]
struct Tally { n: usize, top1: usize, top3: usize, rr: f64 }
impl Tally {
    fn add(&mut self, p: usize) {
        self.n += 1;
        if p == 0 { self.top1 += 1; }
        if p < 3 { self.top3 += 1; }
        self.rr += 1.0 / (p as f64 + 1.0);
    }
    fn show(&self) -> String { if self.n == 0 { return "-".into(); } format!("top1 {:5.1}%  top3 {:5.1}%  MRR {:.3}  (n={})", 100.0 * self.top1 as f64 / self.n as f64, 100.0 * self.top3 as f64 / self.n as f64, self.rr / self.n as f64, self.n) }
    fn top3(&self) -> f64 { self.top3 as f64 / self.n.max(1) as f64 }
}

struct Server(std::process::Child);
impl Drop for Server { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

fn real() -> Option<(PathBuf, PathBuf)> {
    Some((PathBuf::from(std::env::var("SUPERAPP_REAL_LLAMA").ok()?), PathBuf::from(std::env::var("SUPERAPP_E5_MODEL").ok()?)))
}

/// Start the engine the way the app does: router mode, the model in `<models>/meaning/`, and the
/// preset file the app writes (in a folder whose name has a space, like many Windows paths).
fn start(server: &PathBuf, model: &PathBuf) -> (Server, u16) {
    let root = std::env::temp_dir().join(format!("sa meaning {}", std::process::id()));
    let models = root.join("models");
    std::fs::create_dir_all(models.join("meaning")).unwrap();
    let file = models.join("meaning/multilingual-e5-small-q8_0.gguf");
    if !file.exists() { std::fs::copy(model, &file).unwrap(); } // a plain copy works on Windows and Linux
    let preset = root.join("router_preset.ini");
    std::fs::write(&preset, superapp_engine::meaning::router_preset(&file)).unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let child = std::process::Command::new(server)
        .args(["--models-dir", &models.to_string_lossy(), "--models-preset", &preset.to_string_lossy(), "--models-max", "0", "--no-models-autoload", "--host", "127.0.0.1", "--port", &port.to_string()])
        .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
    let s = Server(child);
    for _ in 0..300 {
        if let Ok(r) = superapp_engine::http::request(port, "GET", "/models", None, Duration::from_secs(2)) { if r.status == 200 { break; } }
        std::thread::sleep(Duration::from_millis(200));
    }
    let r = superapp_engine::http::request(port, "POST", "/models/load", Some(r#"{"model":"meaning"}"#), Duration::from_secs(60)).unwrap();
    assert_eq!(r.status, 200, "{}", r.body);
    for _ in 0..300 {
        if embed(port, Some("meaning"), &["query: x".to_string()], Duration::from_secs(5)).is_ok() { return (s, port); }
        std::thread::sleep(Duration::from_millis(200));
    }
    panic!("meaning model did not start");
}

/// Fingerprints for every text the cases use, asked once each (in batches of 16).
fn fingerprints(port: u16, texts: Vec<String>) -> HashMap<String, Vec<f32>> {
    let mut out = HashMap::new();
    let mut todo: Vec<String> = texts.into_iter().filter(|t| !out.contains_key(t)).collect();
    todo.sort(); todo.dedup();
    for part in todo.chunks(16) {
        let got = embed(port, Some("meaning"), part, Duration::from_secs(60)).expect("embeddings");
        for (t, e) in part.iter().zip(got) { out.insert(t.clone(), e); }
    }
    out
}

const WAYS: [&str; 5] = ["words      ", "meaning    ", "rrf 1:1    ", "rrf 1:2    ", "blend (app)"];

fn evaluate(seeds: std::ops::RangeInclusive<u64>, port: u16) -> [[Tally; 5]; 5] {
    let cases: Vec<Case> = seeds.map(compose).collect();
    let mut texts: Vec<String> = Vec::new();
    for c in &cases { texts.push(as_query(&c.ask)); for p in &c.cands { texts.push(as_passage(p)); } }
    let fp = fingerprints(port, texts);
    // [words, meaning, hybrid] × [all, same language, cross language, with near misses, hard]
    let mut t = [[Tally::default(); 5]; 5];
    for c in &cases {
        let pages: Vec<(usize, String)> = c.cands.iter().cloned().enumerate().collect();
        let mut w = vec![0.0; c.cands.len()];
        for (s, ch) in scored_chunks(&pages, &c.terms) { w[ch.src] = s; }
        let q = &fp[&as_query(&c.ask)];
        let m: Vec<f32> = c.cands.iter().map(|p| cosine(q, &fp[&as_passage(p)])).collect();
        let h = fuse(&w, &m);
        let mf: Vec<f64> = m.iter().map(|x| *x as f64).collect();
        let h2: Vec<f64> = (0..w.len()).map(|i| h[i] + rrf1(&m, i)).collect(); // meaning counts double
        let mw = blend(&w, &m);
        for (k, sc) in [&w, &mf, &h, &h2, &mw].into_iter().enumerate() {
            let p = place(sc, c.gold);
            t[k][0].add(p);
            t[k][if c.cross { 2 } else { 1 }].add(p);
            if c.near { t[k][3].add(p); }
            if c.hard { t[k][4].add(p); }
        }
    }
    t
}

/// One more meaning-only reciprocal-rank share for paragraph i (makes meaning count double).
fn rrf1(m: &[f32], i: usize) -> f64 { let better = m.iter().filter(|x| **x > m[i]).count(); 1.0 / (61.0 + better as f64) }

fn report(name: &str, t: &[[Tally; 5]; 5]) {
    println!("== {name}");
    for (k, label) in WAYS.iter().enumerate() {
        for (j, part) in ["all", "same-lang", "cross-lang", "near-miss", "hard"].iter().enumerate() {
            println!("{label} {part:10} {}", t[k][j].show());
        }
    }
}

#[test]
fn words_vs_meaning_vs_both_on_real_model() {
    let Some((server, model)) = real() else {
        println!("SKIPPED: set SUPERAPP_REAL_LLAMA and SUPERAPP_E5_MODEL to compare word and meaning ranking");
        return;
    };
    let (_s, port) = start(&server, &model);
    let shapes: std::collections::HashSet<String> = (1..=10_000u64).map(|s| { let c = compose(s); format!("{}|{}|{}", c.ask, c.terms, c.cands.join("|")) }).collect();
    println!("different shapes: {:.1}%", 100.0 * shapes.len() as f64 / 10_000.0);
    let started = std::time::Instant::now();
    let main = evaluate(1..=10_000, port);
    report("main 10k", &main);
    let held = evaluate(9_300_001..=9_302_500, port);
    report("held-out 2.5k", &held);
    println!("time: {:?}", started.elapsed());
    // the decision rule (written before the numbers): meaning is used only if the app's way (blend)
    // beats words on all cases and on cross-language, and loses no more than 1 point on same-language,
    // on the main set and on the held-out set.
    let wins = |t: &[[Tally; 5]; 5]| t[4][0].top3() > t[0][0].top3() && t[4][2].top3() > t[0][2].top3() && t[4][1].top3() >= t[0][1].top3() - 0.01;
    println!("blend wins main: {}  held-out: {}", wins(&main), wins(&held));
    assert_eq!(superapp_engine::meaning::USE_MEANING, wins(&main) && wins(&held), "USE_MEANING must follow the measured result");
    // keep the measured level: never fall back below these (main set)
    assert!(main[4][0].top3() >= 0.96 && main[4][2].top3() >= 0.93, "meaning ranking got worse");
}

// ---------- choosing paragraphs with a fake meaning model (always run) ----------

use superapp_engine::research::{best_chunks, best_chunks_by_meaning, meaning_candidates, MEANING_MAX};
use std::cell::RefCell;

const WORDS: &[&str] = &["ونش", "crane", "سعر", "price", "ليبهير", "Liebherr", "زيت", "oil", "طقس", "weather", "الدولار", "dollar", "2005", "١٠٠", "hours", "ساعة", "the", "في"];

fn page(r: &mut Rng, paras: u64) -> String {
    (0..paras).map(|_| (0..r.range(20, 140)).map(|_| WORDS[r.range(0, WORDS.len() as u64 - 1) as usize]).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n\n")
}

/// One case: random pages; the fake model gives the question and one chosen "answer" paragraph the
/// same fingerprint, everything else a different one. Checks what must always hold.
fn choose_case(seed: u64) -> Result<String, String> {
    let mut r = Rng::new(seed);
    let n = r.range(1, 30) as usize;
    let pages: Vec<(usize, String)> = (0..n).map(|i| (i * 2 + r.range(0, 1) as usize, { let k = r.range(1, 8); page(&mut r, k) })).collect();
    let budget = [500usize, 5_000, 8_000, 24_000][r.range(0, 3) as usize];
    let ask = if r.chance(50) { "سعر الونش" } else { "crane price" };
    let answer_at = r.range(0, 10_000);
    let fail = r.chance(5);
    let sent = RefCell::new(Vec::<String>::new());
    let fake = |texts: &[String]| -> Result<Vec<Vec<f32>>, String> {
        *sent.borrow_mut() = texts.to_vec();
        if fail { return Err("model stopped".into()); }
        let target = 1 + (answer_at as usize % (texts.len() - 1).max(1));
        Ok(texts.iter().enumerate().map(|(i, _)| if i == 0 || i == target { vec![1.0, 0.0] } else { vec![0.0, 1.0] }).collect())
    };
    let got = best_chunks_by_meaning(&pages, "crane price", ask, budget, &fake);
    let sent = sent.into_inner();
    if fail { return if got.is_err() { Ok("fallback".into()) } else { Err("a failed model must give Err (words are used then)".into()) }; }
    let got = got?;
    if sent.len() > MEANING_MAX + 1 { return Err(format!("sent {} paragraphs, cap {MEANING_MAX}", sent.len() - 1)); }
    if sent[0] != superapp_engine::meaning::as_query(ask) { return Err("question must go first".into()); }
    let target = 1 + (answer_at as usize % (sent.len() - 1).max(1));
    let answer = sent[target].trim_start_matches("passage: ").to_string();
    let norm = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    if !got.iter().any(|c| norm(&c.text) == norm(&answer)) { return Err("the paragraph the model found must be kept".into()); }
    let used: usize = got.iter().map(|c| c.text.chars().count()).sum();
    if used > budget && got.len() > 1 { return Err(format!("{used} > budget {budget}")); }
    if got.windows(2).any(|w| (w[0].src, w[0].pos) >= (w[1].src, w[1].pos)) { return Err("must be in page order, no repeats".into()); }
    // every page that had a paragraph sent keeps at least one, if the budget allows a paragraph each
    let srcs: std::collections::BTreeSet<usize> = pages.iter().map(|p| p.0).collect();
    if srcs.len() * 700 <= budget && srcs.iter().any(|s| !got.iter().any(|c| c.src == *s)) { return Err("a page was dropped".into()); }
    Ok(format!("{}|{}|{}|{}|{}", n, budget, sent.len(), target, got.len()))
}

fn run_choose(seeds: std::ops::RangeInclusive<u64>) -> (Vec<String>, f64) {
    let mut bad = Vec::new();
    let mut shapes = std::collections::HashSet::new();
    let total = seeds.clone().count();
    for s in seeds { match choose_case(s) { Ok(k) => { shapes.insert(k); } Err(e) => bad.push(format!("seed {s}: {e}")) } }
    (bad, shapes.len() as f64 / total as f64)
}

#[test]
fn choosing_by_meaning_10k() { let (bad, v) = run_choose(1..=10_000); assert!(bad.is_empty(), "{:?}", &bad[..bad.len().min(5)]); assert!(v >= 0.6, "variety {v}"); }
#[test]
fn choosing_by_meaning_held_out() { let (bad, _) = run_choose(9_400_001..=9_402_000); assert!(bad.is_empty(), "{:?}", &bad[..bad.len().min(5)]); }
#[test]
fn choosing_by_meaning_sample_2500() { let (bad, _) = run_choose(20_001..=22_500); assert!(bad.is_empty(), "{:?}", &bad[..bad.len().min(5)]); }

#[test]
fn candidates_are_fair_and_capped() {
    let pages: Vec<(usize, String)> = (0..40).map(|i| (i, (0..10).map(|k| format!("crane price paragraph {k} ").repeat(40)).collect::<Vec<_>>().join("\n\n"))).collect();
    let all = superapp_engine::research::scored_chunks(&pages, "crane price");
    let c = meaning_candidates(&all);
    assert!(c.len() <= MEANING_MAX, "{}", c.len());
    let pages_in: std::collections::BTreeSet<usize> = c.iter().map(|&i| all[i].1.src).collect();
    assert_eq!(pages_in.len(), 40, "every page has a paragraph in");
    assert!(c.iter().filter(|&&i| all[i].1.pos == 0).count() == 40, "each page's first paragraph is in");
}

#[test]
fn cross_language_answer_beats_word_ranking() {
    // Arabic question, English answer: words cannot see it; meaning can.
    let pages = vec![
        (0, "أسعار ثلاجات ليبهير في مصر تبدأ من 60 ألف جنيه".to_string()),
        (1, "A used Liebherr LTM 1100 from 2005 sells for about EUR 180,000.".to_string()),
    ];
    let fake = |t: &[String]| -> Result<Vec<Vec<f32>>, String> { Ok(t.iter().map(|x| if x.starts_with("query") || x.contains("LTM") { vec![1.0, 0.1] } else { vec![0.2, 1.0] }).collect()) };
    let by_words = best_chunks(&pages, "سعر ونش ليبهير", 60);
    let by_meaning = best_chunks_by_meaning(&pages, "سعر ونش ليبهير", "سعر ونش ليبهير مستعمل", 70, &fake).unwrap();
    assert_eq!(by_words[0].src, 0, "words alone pick the fridge");
    assert_eq!(by_meaning[0].src, 1, "meaning picks the crane: {by_meaning:?}");
    let wrong = |_: &[String]| -> Result<Vec<Vec<f32>>, String> { Ok(vec![vec![1.0]]) };
    assert!(best_chunks_by_meaning(&pages, "x", "x", 100, &wrong).is_err(), "wrong count → fall back");
}

#[test]
fn meaning_model_list_and_preset() {
    let m = superapp_engine::meaning::model();
    assert_eq!(m.id, superapp_engine::meaning::ID);
    assert!(m.jobs.is_empty() && m.helper_of.is_none(), "never chosen for chatting");
    assert_eq!(m.licence, "MIT");
    assert_eq!(m.files[0].size, 132_439_008);
    assert_eq!(m.size_mb(), 127);
    assert!(m.url(&m.files[0]).contains("/resolve/b6cac9615d4ecce28d7f22539b7322d695fc2886/"));
    let p = superapp_engine::meaning::router_preset(std::path::Path::new(r"C:\Users\Ali\Super App\models\meaning\multilingual-e5-small-q8_0.gguf"));
    assert!(p.starts_with("[meaning]\n"));
    assert!(p.contains("model = C:/Users/Ali/Super App/models/meaning/multilingual-e5-small-q8_0.gguf\n"), "{p}");
    assert!(p.contains("embeddings = true\n") && p.contains("pooling = mean\n"));
    // installed only with the exact size
    let dir = std::env::temp_dir().join(format!("sa_meaning_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("meaning")).unwrap();
    assert!(superapp_engine::meaning::installed_file(&dir).is_none());
    std::fs::write(dir.join("meaning/multilingual-e5-small-q8_0.gguf"), b"half").unwrap();
    assert!(superapp_engine::meaning::installed_file(&dir).is_none(), "a half file is not installed");
    std::fs::remove_dir_all(&dir).unwrap();
}
