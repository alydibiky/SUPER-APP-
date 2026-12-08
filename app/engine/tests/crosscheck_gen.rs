//! C1–C3 generators (Claude's own checks): 10,000 cases + a held-out set on new seeds + a 2,500
//! sample that runs every time. HARD mode: Eastern digits, invisible direction marks, extra spaces
//! and line breaks, lower-case model names, Egyptian/formal Arabic, mixed Arabic/English, emoji.
//! The expected answer is worked out from how each case was built, never from the code under test.

use std::collections::HashSet;
use superapp_engine::crosscheck::*;
use superapp_engine::rng::Rng;

fn pick<'a, T: ?Sized>(r: &mut Rng, xs: &'a [&'a T]) -> &'a T { xs[r.range(0, xs.len() as u64 - 1) as usize] }

fn eastern(s: &str) -> String { s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('٠' as u32 + (c as u32 - '0' as u32)).unwrap() } else { c }).collect() }

/// HARD noise that must not change the answer: invisible marks, doubled spaces, emoji at the end.
fn noise(r: &mut Rng, s: &str, hard: bool, shape: &mut Vec<String>) -> String {
    if !hard { return s.to_string(); }
    let mut out = String::new();
    for c in s.chars() {
        out.push(c);
        if c == ' ' && r.chance(8) { out.push(' '); }
        if c == ' ' && r.chance(5) { out.push_str(pick(r, &["\u{200F}", "\u{200E}", "\u{061C}", "\u{2066}"])); }
    }
    if r.chance(20) { out.push_str(pick(r, &[" 🏗️", " ✅", " 👍"])); shape.push("emoji".into()); }
    if r.chance(30) { shape.push("marks".into()); }
    out
}

fn money(r: &mut Rng, v: u64) -> String {
    let t = format!("{},{:03}", v / 1000, v % 1000);
    match r.range(0, 3) { 0 => format!("€{t}"), 1 => format!("EUR {t}"), 2 => format!("{t} €"), _ => format!("${t}") }
}

// ---------- C1: copies ----------

/// Four ways of writing the same news, none sharing 8 words in a row with another.
const BANKS: [&[&str]; 4] = [
    &[
        "{brand} has delivered a new {model} mobile crane to a rental company in {city}.",
        "The crane offers a maximum lifting capacity of {cap} tonnes and a telescopic boom of {boom} metres.",
        "The company says the machine will be used for wind turbine maintenance and bridge work.",
        "It is the first crane of its type in the region and was handed over at the factory last month.",
        "The buyer already runs a fleet of {fleet} cranes and plans to add two more units next year.",
        "According to the sales manager, delivery times are currently around {weeks} weeks for this model.",
        "The rental firm will offer the crane with an operator for long term projects across the country.",
        "Fuel use was a major reason for the choice, together with the low weight on each axle.",
    ],
    &[
        "In {city}, a hire firm just took delivery of its first {model}, built by {brand}.",
        "Buyers looking at this class get {cap} t of lift and {boom} m of main boom on the road.",
        "Its owners plan to send it straight to wind farms and to several road bridges this winter.",
        "Local dealers told us that nobody nearby had bought that version before this deal closed.",
        "With {fleet} machines already in the yard, the family business keeps growing every season.",
        "Lead times for new orders sit near {weeks} weeks, a salesperson at the dealer confirmed to us.",
        "Customers can rent it bare or with a driver, mostly for jobs lasting several months at a time.",
        "Lower diesel bills and light axle loads tipped the decision, the owner explained in an interview.",
    ],
    &[
        "استلمت شركة تأجير في {city} أول ونش {model} من إنتاج {brand} هذا الشهر.",
        "الونش يرفع {cap} طن وطول البوم الرئيسي {boom} متر حسب بيانات الشركة المصنعة.",
        "الشركة هتشغله في صيانة توربينات الرياح وفي شغل الكباري خلال الشتاء الجاي.",
        "ده أول ونش من النوع ده في المنطقة كلها على حسب كلام الوكيل المحلي.",
        "الشركة عندها {fleet} ونش في الجراج وناوية تشتري اتنين كمان السنة الجاية.",
        "مدة التسليم للطلبات الجديدة حوالي {weeks} أسبوع على حسب كلام مندوب المبيعات.",
        "ممكن تأجيره بالسواق أو من غير سواق للمشاريع الطويلة في كل المحافظات.",
        "استهلاك السولار القليل والوزن الخفيف على كل محور كانوا أهم أسباب الاختيار.",
    ],
    &[
        "Model {model} | maker {brand} | first unit sold in {city} | year of delivery 2026 | condition new",
        "Lifting capacity {cap} t | main boom length {boom} m | carrier axles four | drive type all wheel",
        "Planned use: wind energy service, bridge construction and general heavy lifting for contractors",
        "Owner fleet size {fleet} units | further orders expected | financing arranged through local bank",
        "Quoted lead time {weeks} weeks | price on request | operator training included with the purchase",
        "Rental options: bare rental, operated rental, long term contract with maintenance package added",
        "Reasons given: fuel economy, axle load under limits, good resale value on the export market",
        "Source of listing: regional dealer network | contact via form | stock number changes weekly",
    ],
];

const BRANDS2: &[&str] = &["cranenews", "heavyliftnews", "khl", "verticalmag", "youm7", "masrawy", "ahram", "constructionweek", "equipmentworld", "mascus", "dealer-eg", "craneblog"];

fn article(r: &mut Rng, bank: usize, facts: &[(&str, String)], shape: &mut Vec<String>) -> Vec<String> {
    let mut lines: Vec<String> = BANKS[bank].iter().map(|t| { let mut s = t.to_string(); for (k, v) in facts { s = s.replace(&format!("{{{k}}}"), v); } s }).collect();
    // a random order of sentences is still the same article only if not shuffled; drop 0-2 for variety
    let drop = r.range(0, 2) as usize;
    for _ in 0..drop { let i = r.range(0, lines.len() as u64 - 1) as usize; lines.remove(i); }
    shape.push(format!("b{bank}d{drop}"));
    lines
}

/// A copy as another site prints it: a header and footer, sometimes a sentence cut, line breaks,
/// Eastern digits, invisible marks.
fn reprint(r: &mut Rng, lines: &[String], hard: bool, shape: &mut Vec<String>) -> String {
    let mut l: Vec<String> = lines.to_vec();
    if r.chance(40) && l.len() > 6 { let i = r.range(0, l.len() as u64 - 1) as usize; l.remove(i); shape.push("cut".into()); }
    let head = pick(r, &["Crane news:", "Breaking —", "خبر عاجل:", "", "Republished with permission.", "Industry update"]);
    let foot = pick(r, &["Read more news on our site.", "© all rights reserved", "شارك الخبر", "", "Subscribe to our newsletter for weekly updates."]);
    shape.push(format!("h{}f{}", head.len() % 7, foot.len() % 5));
    let sep = if hard && r.chance(40) { shape.push("nl".into()); "\n" } else { " " };
    let mut t = format!("{head} {} {foot}", l.join(sep));
    if hard && r.chance(30) { t = eastern(&t); shape.push("east".into()); }
    noise(r, &t, hard, shape)
}

/// K independent stories (different wording), each printed on 1–3 sites: the number of voices is K,
/// unless two stories land on the same site (then that site is one voice for both).
fn gen_copies(seed: u64, n: usize, hard: bool) -> (usize, usize) {
    let mut r = Rng::new(seed);
    let mut shapes = HashSet::new();
    let mut ok = 0;
    for case in 0..n {
        let mut shape: Vec<String> = Vec::new();
        let facts: Vec<(&str, String)> = vec![
            ("brand", pick(&mut r, &["Liebherr", "Tadano", "XCMG", "Sany", "Grove", "Zoomlion"]).to_string()),
            ("model", pick(&mut r, &["LTM 1100-4.2", "AC 100-4L", "QY50K", "GMK5250L", "XCA60", "ATF 100G-4"]).to_string()),
            ("city", pick(&mut r, &["Alexandria", "Cairo", "Suez", "Port Said", "Aswan", "Jeddah"]).to_string()),
            ("cap", r.range(25, 500).to_string()), ("boom", r.range(30, 90).to_string()), ("fleet", r.range(3, 150).to_string()), ("weeks", r.range(6, 40).to_string()),
        ];
        let k = r.range(1, 4) as usize;
        let mut banks: Vec<usize> = vec![0, 1, 2, 3];
        for i in (1..4).rev() { let j = r.range(0, i as u64) as usize; banks.swap(i, j); }
        let mut pages: Vec<(usize, String, String)> = Vec::new();
        let mut labels: Vec<(usize, String)> = Vec::new(); // (story, site)
        for &b in banks.iter().take(k) {
            let base = article(&mut r, b, &facts, &mut shape);
            let prints = r.range(1, 3);
            for _ in 0..prints {
                let site = pick(&mut r, BRANDS2).to_string();
                let tld = pick(&mut r, &["com", "net", "com.eg", "de", "co.uk"]);
                let sub = pick(&mut r, &["www.", "", "m.", "ar."]);
                let url = format!("https://{sub}{site}.{tld}/news/{}", r.range(1000, 99999));
                let text = reprint(&mut r, &base, hard, &mut shape);
                labels.push((b, site.replace("-", "")));
                pages.push((pages.len() + 1, url, text));
            }
        }
        // expected: union of "same story" and "same site"
        let mut g: Vec<usize> = (0..labels.len()).collect();
        fn top(g: &mut [usize], i: usize) -> usize { let mut i = i; while g[i] != i { i = g[i]; } i }
        for i in 0..labels.len() { for j in i + 1..labels.len() { if labels[i].0 == labels[j].0 || labels[i].1 == labels[j].1 { let (a, b) = (top(&mut g, i), top(&mut g, j)); g[a] = b; } } }
        let mut tops: Vec<usize> = (0..labels.len()).map(|i| top(&mut g, i)).collect();
        tops.sort();
        tops.dedup();
        let want = tops.len();
        let found: Vec<usize> = pages.iter().map(|p| p.0).collect();
        let got = independent_sites(&found, &pages);
        if got == want { ok += 1; } else if seed == 1 && ok + 5 > case { eprintln!("C1 case {case}: want {want} got {got}\n{:#?}", pages); }
        shape.push(format!("k{k}p{}", pages.len()));
        shapes.insert(shape.join("|"));
    }
    (ok, shapes.len())
}

// ---------- C2: the exact model ----------

const FAMILIES: &[(&str, &[&str])] = &[
    ("LTM", &["1030-2.1", "1050-3.1", "1090-4.2", "1100-4.2", "1100-5.2", "1130-5.1", "1160-5.2", "1230-5.1", "1250-5.1"]),
    ("GMK", &["3050-2", "4100L-1", "5150L", "5250L", "6300L"]),
    ("AC", &["40-2L", "100-4L", "250-1", "300-6"]),
    ("QY", &["25K", "50K", "70K", "100K"]),
    ("XCA", &["60", "100", "130", "220"]),
    ("ATF", &["60-3", "100G-4", "220G-5"]),
    ("SAC", &["2200", "3000", "6000"]),
];

fn model_text(r: &mut Rng, fam: &str, m: &str, hard: bool, shape: &mut Vec<String>) -> String {
    let attached_ok = !m.starts_with(char::is_alphabetic);
    let style = if hard { r.range(0, 3) } else { r.range(0, 1) };
    shape.push(format!("ms{style}"));
    match style {
        0 => format!("{fam} {m}"),
        1 if attached_ok => format!("{fam}{m}"),
        2 if attached_ok => format!("{}{m}", fam.to_lowercase()),
        3 => format!("{fam}-{m}"),
        _ => format!("{fam} {m}"),
    }
}

fn key_of(fam: &str, m: &str) -> String { format!("{fam}{}", m.to_uppercase()) }

struct Line { model: Option<String>, values: Vec<String>, text: String }

fn gen_models(seed: u64, n: usize, hard: bool) -> (usize, usize) {
    let mut r = Rng::new(seed);
    let mut shapes = HashSet::new();
    let mut ok = 0;
    for case in 0..n {
        let mut shape: Vec<String> = Vec::new();
        let (fam, models) = FAMILIES[r.range(0, FAMILIES.len() as u64 - 1) as usize];
        let count = r.range(2, models.len().min(4) as u64) as usize;
        let mut idx: Vec<usize> = (0..models.len()).collect();
        for i in (1..idx.len()).rev() { let j = r.range(0, i as u64) as usize; idx.swap(i, j); }
        let chosen: Vec<&str> = idx[..count].iter().map(|i| models[*i]).collect();
        let what = r.range(0, 3) as usize; // boom, capacity, weight, price
        let mut lines: Vec<Line> = Vec::new();
        for m in &chosen {
            let v = match what { 0 => r.range(30, 90), 1 => r.range(25, 500), 2 => r.range(24, 96), _ => r.range(150, 900) * 1000 };
            let shown = if what == 3 { money(&mut r, v) } else { v.to_string() };
            let name = model_text(&mut r, fam, m, hard, &mut shape);
            let tpl = pick(&mut r, &["{m}: {w} {v}{u}", "{m} — {w}: {v}{u}", "{w} of the {m} is {v}{u}", "{m} | {w} {v}{u}", "الـ {m}: {w} {v}{u}"]);
            let (w, u) = match what { 0 => ("main boom", " m"), 1 => ("max capacity", " t"), 2 => ("weight", " t"), _ => ("price", "") };
            shape.push(format!("t{}", tpl.len() % 9));
            let text = tpl.replace("{m}", &name).replace("{w}", w).replace("{v}", &shown).replace("{u}", u);
            lines.push(Line { model: Some(key_of(fam, m)), values: vec![v.to_string()], text });
        }
        // sometimes a line about no model, or an engine (another family)
        if r.chance(25) {
            let v = match what { 0 => r.range(30, 90), 1 => r.range(25, 500), 2 => r.range(24, 96), _ => r.range(150, 900) * 1000 };
            let text = format!("All versions: up to {}{}", if what == 3 { money(&mut r, v) } else { v.to_string() }, if what == 3 { "" } else { " units" });
            lines.push(Line { model: None, values: vec![v.to_string()], text });
            shape.push("plain-line".into());
        }
        if r.chance(25) {
            let v = r.range(200, 450);
            lines.push(Line { model: Some("OM471".into()), values: vec![v.to_string()], text: format!("Engine OM 471, {v} kW") });
            shape.push("engine".into());
        }
        for i in (1..lines.len()).rev() { let j = r.range(0, i as u64) as usize; lines.swap(i, j); }
        let page = lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(if hard && r.chance(30) { "\n\n" } else { "\n" });
        let page = noise(&mut r, &page, hard, &mut shape);
        // the answer: about chosen[0], with its own value or another line's value
        let asked = chosen[0];
        let take = r.range(0, lines.len() as u64 - 1) as usize;
        let value = lines[take].values[0].clone();
        let vnum: u64 = value.parse().unwrap();
        let shown = if what == 3 { money(&mut r, vnum) } else { value.clone() };
        let in_sentence = r.chance(60);
        let name = model_text(&mut r, fam, asked, hard, &mut shape);
        let (w, u) = match what { 0 => ("boom is", " m long"), 1 => ("lifts", " t"), 2 => ("weighs", " t"), _ => ("costs", "") };
        let ar = hard && r.chance(40);
        let sent = match (in_sentence, ar) {
            (true, false) => format!("The {name} {w} {shown}{u} [1]."),
            (false, false) => format!("It {w} {shown}{u} [1]."),
            (true, true) => format!("الونش {name} {} {}{} [1].", pick(&mut r, &["بيرفع", "وزنه", "سعره", "البوم بتاعه"]), eastern(&shown), pick(&mut r, &[" طن", " متر", ""])),
            (false, true) => format!("{} {}{} [1].", pick(&mut r, &["بيرفع", "وزنه", "سعره", "البوم بتاعه"]), if r.chance(50) { eastern(&shown) } else { shown.clone() }, pick(&mut r, &[" طن", " متر", ""])),
        };
        let q = if in_sentence { pick(&mut r, &["tell me about this crane", "عايز اعرف عن الونش ده", "specs please"]).to_string() } else {
            let qn = model_text(&mut r, fam, asked, hard, &mut shape);
            pick(&mut r, &["what are the specs of the {m}?", "عايز مواصفات {m} لو سمحت", "{m} price and boom?", "كام سعر الـ{m} المستعمل"]).replace("{m}", &qn)
        };
        shape.push(format!("in{}ar{}", in_sentence as u8, ar as u8));
        let sent = noise(&mut r, &sent, hard, &mut shape);
        // expected: fine when any line holding the value is the asked model's, has no model, or is another family
        let ak = key_of(fam, asked);
        let holders: Vec<&Line> = lines.iter().filter(|l| l.values.contains(&value)).collect();
        let fine = holders.iter().any(|l| match &l.model { None => true, Some(k) => *k == ak || !k.starts_with(fam) || k == "OM471" });
        let others: Vec<String> = holders.iter().filter_map(|l| l.model.clone()).filter(|k| *k != ak && k != "OM471").collect();
        let got = other_thing(&sent, &q, &[&page]);
        let right = if fine { got.is_none() } else { got.as_ref().is_some_and(|g| others.contains(&g.1)) };
        if right { ok += 1; } else if seed == 1 && ok + 5 > case { eprintln!("C2 case {case}: fine={fine} others={others:?} got={got:?}\nQ: {q}\nS: {sent}\nP:\n{page}\n"); }
        shapes.insert(shape.join("|"));
    }
    (ok, shapes.len())
}

// ---------- C3: up to / about / from ----------

const PAGE_Q: [&[&str]; 4] = [
    &["{n}{u}", "a {n}{u} rating", "rated at {n}{u}", "{n}{u} as standard", "بقدرة {n}{u}"],
    &["up to {n}{u}", "a maximum of {n}{u}", "max. {n}{u}", "{n}{u} max", "as much as {n}{u}", "حتى {n}{u}", "بحد أقصى {n}{u}", "يصل إلى {n}{u}", "{n}{u} كحد أقصى"],
    &["about {n}{u}", "around {n}{u}", "approximately {n}{u}", "roughly {n}{u}", "approx. {n}{u}", "~{n}{u}", "حوالي {n}{u}", "تقريباً {n}{u}", "في حدود {n}{u}", "{n}{u} تقريبا"],
    &["starting at {n}{u}", "starting from {n}{u}", "as low as {n}{u}", "at least {n}{u}", "{n}{u} and up", "{n}{u} or more", "ابتداءً من {n}{u}", "بداية من {n}{u}", "{n}{u} أو أكثر"],
];
const ANS_Q: [&[&str]; 4] = [
    &["{n}{u}", "a full {n}{u}", "exactly {n}{u}", "{n}{u} in total", "{n}{u} بالظبط", "{n}{u}"],
    &["up to {n}{u}", "at most {n}{u}", "a maximum of {n}{u}", "{n}{u} max", "لحد {n}{u}", "حتى {n}{u}", "{n}{u} كحد أقصى", "maximum {n}{u}"],
    &["about {n}{u}", "around {n}{u}", "roughly {n}{u}", "approximately {n}{u}", "حوالي {n}{u}", "تقريبا {n}{u}", "~{n}{u}", "{n}{u} approx."],
    &["from {m}", "starting at {n}{u}", "at least {n}{u}", "{n}{u} or more", "ابتداءً من {n}{u}", "{n}{u} أو أكتر", "بداية من {n}{u}", "as low as {n}{u}"],
];
const Q_OF: [Option<Qual>; 4] = [None, Some(Qual::UpTo), Some(Qual::About), Some(Qual::From)];

fn gen_quals(seed: u64, n: usize, hard: bool) -> (usize, usize) {
    let mut r = Rng::new(seed);
    let mut shapes = HashSet::new();
    let mut ok = 0;
    for case in 0..n {
        let mut shape: Vec<String> = Vec::new();
        let is_money = r.chance(35);
        let v = if is_money { r.range(20, 950) * 1000 } else { r.range(3, 700) };
        let unit = if is_money { "" } else { pick(&mut r, &[" t", " m", " kW", " طن", " متر", " tonnes"]) };
        let num = if is_money { money(&mut r, v) } else { v.to_string() };
        let pq = r.range(0, 3) as usize;
        let aq = if r.chance(50) { pq } else { r.range(0, 3) as usize };
        let p_t = pick(&mut r, PAGE_Q[pq]);
        let a_t = pick(&mut r, ANS_Q[aq]);
        // "from {m}" is only for money; for others use "starting at"
        let a_t = if a_t == "from {m}" && !is_money { "starting at {n}{u}" } else { a_t };
        shape.push(format!("p{pq}:{}a{aq}:{}", PAGE_Q[pq].iter().position(|x| *x == p_t).unwrap(), ANS_Q[aq].iter().position(|x| *x == a_t).unwrap_or(9)));
        let page_num = if hard && r.chance(25) { eastern(&num) } else { num.clone() };
        let ans_num = if hard && r.chance(35) { eastern(&num) } else { num.clone() };
        let lead = pick(&mut r, &["The crane lifts", "Used units are priced", "Its boom reaches", "Engine output is", "الونش ده بيرفع", "السعر", "Delivery costs"]);
        let page = format!("{} Technical data follows. {lead} {}. Other figures: {} m, {} kg.", pick(&mut r, &["Overview.", "Specs:", "مواصفات:", ""]), p_t.replace("{n}", &page_num).replace("{u}", unit), r.range(1000, 9000), r.range(10_001, 60_000));
        let page = noise(&mut r, &page, hard, &mut shape);
        let start = pick(&mut r, &["It lifts", "The price is", "بيرفع", "سعره", "The boom reaches", "Output is", "It costs"]);
        let sent = format!("{start} {} [1].", a_t.replace("{m}", &ans_num).replace("{n}", &ans_num).replace("{u}", unit));
        let sent = noise(&mut r, &sent, hard, &mut shape);
        shape.push(format!("{lead}|{start}|{unit}|{}|{}|{}", num.chars().next().unwrap_or(' '), page_num != num, ans_num != num));
        let mut pages = vec![page];
        let plain_too = r.chance(15);
        if plain_too { pages.push(format!("Data sheet: {}{unit}.", num)); shape.push("plain2".into()); }
        let refs: Vec<&str> = pages.iter().map(String::as_str).collect();
        let want = if plain_too || Q_OF[pq].is_none() || pq == aq { None } else { Q_OF[pq] };
        let got = dropped_qualifier(&sent, &refs).map(|x| x.1);
        if got == want { ok += 1; } else if seed == 1 && ok + 5 > case { eprintln!("C3 case {case}: want {want:?} got {got:?}\nS: {sent}\nP: {:?}\n", pages); }
        shapes.insert(shape.join("|"));
    }
    (ok, shapes.len())
}

fn report(name: &str, n: usize, (ok, shapes): (usize, usize)) {
    let share = shapes as f64 / n as f64 * 100.0;
    println!("{name}: {ok}/{n} ({:.2} %), shapes {shapes} ({share:.1} %)", ok as f64 / n as f64 * 100.0);
    assert_eq!(ok, n, "{name}: every case must be right");
}

#[test]
fn generator_sample_2500() {
    report("C1 copies (2.5k)", 2_500, gen_copies(1, 2_500, true));
    report("C2 models (2.5k)", 2_500, gen_models(1, 2_500, true));
    report("C3 up-to/about/from (2.5k)", 2_500, gen_quals(1, 2_500, true));
}

#[test]
#[ignore = "full run: cargo test --test crosscheck_gen -- --ignored --nocapture"]
fn generator_full_10k_and_held_out() {
    for (name, f) in [("C1 copies", gen_copies as fn(u64, usize, bool) -> (usize, usize)), ("C2 models", gen_models), ("C3 quals", gen_quals)] {
        report(&format!("{name} 10k normal"), 10_000, f(2, 10_000, false));
        report(&format!("{name} 10k HARD"), 10_000, f(2, 10_000, true));
        report(&format!("{name} held-out HARD"), 10_000, f(0xC1A0_2026, 10_000, true));
    }
}
