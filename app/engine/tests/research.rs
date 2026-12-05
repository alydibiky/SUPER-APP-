//! The research brain, with no model and no network:
//! - 10,000 random model plans (JSON with words around it, ```json fences, thinking first, braces
//!   inside strings, wrong routes, invented names, bad currency codes, too many / repeated / empty
//!   search lines): what comes out always obeys code's rules.
//! - 10,000 HARD private cases (phones, amounts, emails, IDs, names in Arabic/Eastern digits, extra
//!   spaces, direction marks, Egyptian/formal/Franco, and the model REWRITING them in another form):
//!   nothing private ever reaches a search line, and the turn always knows to ask.
//! - 10,000 answers checked against sources (numbers written differently: ١٢٫٥ / 12.50 / 1,250):
//!   found in exactly the right sources; invented numbers never pass; citations and list numbers ignored.
//! - Held-out seeds + 2,500 samples; shape variety reported (aim ≥ 60 %).

use std::collections::HashSet;
use superapp_engine::jobs::clean;
use superapp_engine::research::*;

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str { xs[self.below(xs.len())] }
    fn chance(&mut self, pct: usize) -> bool { self.below(100) < pct }
}
fn seed(s: u64) -> R { R(s.wrapping_mul(0x9E3779B97F4A7C15) | 1) }
type Check = fn(u64) -> Result<String, String>;
/// Runs the checks; returns failures (max 5) and the share of different shapes.
fn run(f: Check, from: u64, n: u64) -> (Vec<String>, f64) {
    let mut bad = Vec::new();
    let mut shapes = HashSet::new();
    for s in from..from + n { match f(s) { Ok(sh) => { shapes.insert(sh); } Err(e) => if bad.len() < 5 { bad.push(e) } } }
    (bad, shapes.len() as f64 / n as f64)
}

fn arabic_digits(s: &str) -> String { s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('٠' as u32 + (c as u32 - '0' as u32)).unwrap() } else { c }).collect() }

// ---------- plans ----------

const TEXTS: &[&str] = &["سعر الدولار النهارده كام في البنك الأهلي؟", "what's the weather in Alexandria tomorrow", "عايز اعرف اخبار شركة النيل للمقاولات", "latest Liebherr LTM 1100 price", "طب واليورو؟", "اكتبلي ايميل لأحمد سمير عن العرض", "deep research on crane rental prices in Egypt 2026", "ابحث بعمق عن اسعار الونش في مصر"];
const MODEL_NAMES: &[&str] = &["البنك الأهلي", "شركة النيل للمقاولات", "Liebherr", "أحمد سمير", "Mohamed Tarek", "Orascom", "احمد سمير"];

fn check_plan(s: u64) -> Result<String, String> {
    let mut r = seed(s);
    let text = r.pick(TEXTS);
    let route = r.pick(&["search", "local", "weather", "rate", "WEB", "nonsense", "currency", " Search "]);
    let long_q = "ا".repeat(300);
    let mut qs: Vec<String> = (0..r.below(7)).map(|_| r.pick(&["سعر الدولار اليوم", "dollar rate egypt today", "  dollar   rate egypt today ", "", "x", "{weird} \"quoted\"", &long_q, "Liebherr LTM 1100 price 2026"]).to_string()).collect();
    if r.chance(10) { qs.clear(); }
    let names: Vec<&str> = (0..r.below(4)).map(|_| r.pick(MODEL_NAMES)).collect();
    let long_place = "x".repeat(80);
    let place = r.pick(&["", "Alexandria", "الإسكندرية", &long_place]);
    let (from, to) = (r.pick(&["USD", "usd", "EGP", "ZZZ", "", "../"]), r.pick(&["EGP", "EUR", "USD", "", "egp"]));
    let deep = r.chance(20);
    let depth_said = r.pick(&["speed", "balanced", "deep", " Quick ", "nonsense", "", "DEEP"]);
    let long_u = "ف".repeat(400);
    let mut obj = serde_json::json!({ "understood": r.pick(&["عايز سعر الدولار", "He wants the weather", "", &long_u]), "route": route, "queries": qs, "place": place, "from": from, "to": to, "names": names });
    if r.chance(60) { obj["depth"] = serde_json::json!(depth_said); }
    if r.chance(50) { obj["deep"] = serde_json::json!(deep); } else if deep { obj["depth"] = serde_json::json!("deep"); }
    // money read (Ali's M6): sometimes given, in the shapes small models really write
    let money_kind = r.below(5);
    let sure_v = match r.below(4) { 0 => serde_json::json!(false), 1 => serde_json::json!("false"), 2 => serde_json::json!(true), _ => serde_json::Value::Null };
    let long_read = "ق".repeat(300);
    match money_kind {
        0 => { obj["amount_text"] = serde_json::json!("1.500"); obj["amount"] = serde_json::json!("1500"); obj["read"] = serde_json::json!(r.pick(&["1.500 = ألف وخمسمية يورو", "", &long_read]) /* no comma: style 4 breaks lines after every comma, which a real model never does inside text */); }
        1 => { obj["amount_text"] = serde_json::json!("٥ آلاف"); obj["amount"] = serde_json::json!(5000); }
        2 => { obj["amount_text"] = serde_json::json!(""); obj["amount"] = serde_json::json!("200"); }
        3 => { obj["amount_text"] = serde_json::json!("200"); }
        _ => {}
    }
    if !sure_v.is_null() && money_kind < 2 { obj["sure"] = sure_v.clone(); }
    let json = obj.to_string();
    // what code must decide: Ali's own words or the model's "deep" win; else the model's depth; else balanced
    let said = obj.get("depth").and_then(|d| d.as_str()).and_then(Depth::from_code);
    let want_depth = if asks_deep(text) || obj.get("deep").and_then(|d| d.as_bool()).unwrap_or(false) { Depth::Deep } else { said.unwrap_or(Depth::Balanced) };
    let raw = match r.below(6) {
        0 => json.clone(),
        1 => format!("```json\n{json}\n```"),
        2 => format!("<think>The user {{maybe}} wants... I'll plan.</think>\nHere is the plan: {json} hope it helps"),
        3 => format!("{{not json}} {json}"),
        4 => format!("Sure! {}", json.replace(',', ",\n  ")),
        _ => "I think we should search for the dollar rate.".to_string(),
    };
    let code_web = if r.chance(40) { Some(r.pick(&["rate", "weather", "asked", "news"])) } else { None };
    let got = parse_plan(&raw, text, code_web);
    let readable = !raw.starts_with("I think");
    let route_ok = ["search", "local", "weather", "rate", "web", "currency"].contains(&route.trim().to_lowercase().as_str());
    let shape = format!("{}|{}|{}|{:?}|{}|{}|{}|{}", raw.len() % 7, route, qs.len(), code_web, names.len(), from, deep, want_depth.code());
    let Some(p) = got else {
        if readable && route_ok { return Err(format!("seed {s}: a good plan was not read: {raw}")); }
        return Ok(shape);
    };
    if !readable || !route_ok { return Err(format!("seed {s}: unreadable text gave a plan {p:?}")); }
    if code_web.is_some() && p.route == Route::Local { return Err(format!("seed {s}: code said web, plan stayed local")); }
    if p.route == Route::Local && !p.queries.is_empty() { return Err(format!("seed {s}: local with queries")); }
    if p.route != Route::Local && p.queries.is_empty() { return Err(format!("seed {s}: web with no queries")); }
    if p.route == Route::Weather && p.place.is_none() { return Err(format!("seed {s}: weather with no place")); }
    if p.route == Route::Rate && (p.from.is_none() || p.to.is_none() || p.from == p.to) { return Err(format!("seed {s}: bad rate {p:?}")); }
    if p.depth != want_depth { return Err(format!("seed {s}: depth {:?}, want {want_depth:?} ({json})", p.depth)); }
    if p.queries.len() > p.depth.lines() { return Err(format!("seed {s}: too many lines for {:?}", p.depth)); }
    let set: HashSet<String> = p.queries.iter().map(|q| clean(q)).collect();
    if set.len() != p.queries.len() { return Err(format!("seed {s}: repeated lines {:?}", p.queries)); }
    for q in &p.queries { if q.chars().count() > 200 || q.contains('\n') || q.trim() != q { return Err(format!("seed {s}: line not tidy {q:?}")); } }
    for n in &p.names { if !contains_name(text, n) { return Err(format!("seed {s}: invented name {n} for {text}")); } }
    if p.understood.chars().count() > 160 { return Err(format!("seed {s}: understood too long")); }
    if asks_deep(text) && !p.deep() { return Err(format!("seed {s}: Ali asked for deep research")); }
    // money: kept only for a real rate turn with both the text and the number; "false" in any shape = not sure
    let want_money = p.route == Route::Rate && money_kind < 2;
    match (&p.money, want_money) {
        (Some(m), true) => {
            let (t, a) = if money_kind == 0 { ("1.500", "1500") } else { ("٥ آلاف", "5000") };
            if m.amount_text != t || m.amount != a { return Err(format!("seed {s}: money read wrong {m:?}")); }
            let want_sure = !(sure_v == serde_json::json!(false) || sure_v == serde_json::json!("false"));
            if m.sure != want_sure { return Err(format!("seed {s}: sure {} want {want_sure}", m.sure)); }
            if m.read.chars().count() > 160 { return Err(format!("seed {s}: read too long")); }
        }
        (None, false) => {}
        (got, _) => return Err(format!("seed {s}: money {got:?}, wanted {want_money}")),
    }
    Ok(format!("{shape}|m{money_kind}"))
}

#[test] fn plans_10k() { let (b, v) = run(check_plan, 1, 10_000); assert_eq!(b, Vec::<String>::new()); assert!(v >= 0.6, "shape variety {v:.2}"); }
#[test] fn plans_held_out() { assert_eq!(run(check_plan, 7_700_001, 10_000).0, Vec::<String>::new()); }
#[test] fn plans_2500() { assert_eq!(run(check_plan, 313, 2_500).0, Vec::<String>::new()); }

#[test]
fn plan_exact_cases() {
    let p = parse_plan(r#"{"understood":"عايز سعر الدولار في البنك الأهلي","route":"rate","queries":["سعر الدولار البنك الأهلي اليوم","USD EGP rate National Bank of Egypt today"],"from":"usd","to":"EGP","names":["البنك الأهلي","Orascom"],"deep":false}"#, "سعر الدولار النهارده في البنك الاهلي؟", None).unwrap();
    assert_eq!(p.route, Route::Rate);
    assert_eq!((p.from.as_deref(), p.to.as_deref()), (Some("USD"), Some("EGP")));
    assert_eq!(p.names, vec!["البنك الأهلي".to_string()], "Orascom is not in the message: dropped");
    assert_eq!(p.queries.len(), 2);
    let p = parse_plan(r#"{"route":"local","understood":"x"}"#, "dollar rate today", Some("rate")).unwrap();
    assert_eq!(p.route, Route::Search, "rate with no currencies → a normal search, never local");
    assert_eq!(p.queries, vec!["dollar rate today".to_string()], "no lines from the model → Ali's own words");
    let p = parse_plan(r#"{"understood":"عايز تمن القطعة بالجنيه","route":"rate","from":"EUR","to":"EGP","amount_text":"1.500","amount":"1500","read":"1.500 = ألف وخمسمية يورو","sure":true}"#, "قطعة الغيار بـ 1.500 يورو، يعني كام جنيه؟", None).unwrap();
    assert_eq!(p.money, Some(MoneyRead { amount_text: "1.500".into(), amount: "1500".into(), read: "1.500 = ألف وخمسمية يورو".into(), sure: true }));
    let p = parse_plan(r#"{"route":"search","amount_text":"1.500","amount":"1500"}"#, "x", None).unwrap();
    assert_eq!(p.money, None, "no money read outside a conversion");
    assert!(contains_name("قول لشركة النيل للمقاولات", "شركة النيل للمقاولات"), "a glued Arabic prefix still counts");
    assert!(!contains_name("النيلي", "النيل"), "part of another word does not");
    assert!(asks_deep("  ابحث   بعمق عن الونش ") && asks_deep("DEEP RESEARCH crane prices") && !asks_deep("سعر الدولار"));
}

#[test]
fn more_rounds() {
    let asked = vec!["dollar rate".to_string()];
    assert_eq!(parse_more(r#"{"enough": true}"#, &asked), (true, vec![]));
    assert_eq!(parse_more(r#"ok {"enough": false, "more": ["CBE official rate", "dollar  rate", "x"]}"#, &asked), (false, vec!["CBE official rate".to_string()]));
    assert_eq!(parse_more("garbage", &asked), (true, vec![]), "unreadable → stop, never loop");
    assert_eq!(parse_more(r#"{"enough": false, "more": ["Dollar Rate"]}"#, &asked), (true, vec![]), "only repeats → stop");
    assert_eq!((max_rounds(Depth::Speed), max_rounds(Depth::Balanced), max_rounds(Depth::Deep)), (1, 3, 5));
    assert_eq!((Depth::Speed.pages(), Depth::Balanced.pages(), Depth::Deep.pages()), (3, 4, 8));
    assert_eq!((Depth::Speed.lines(), Depth::Balanced.lines(), Depth::Deep.lines()), (2, 3, 4));
    assert_eq!(Depth::from_code("  QUICK "), Some(Depth::Speed));
    assert_eq!(Depth::from_code("very deep"), None);
    for d in [Depth::Speed, Depth::Balanced, Depth::Deep] { assert_eq!(Depth::from_code(d.code()), Some(d)); }
}

// ---------- private things never reach a search line ----------

fn secret(r: &mut R) -> (String, &'static str, Vec<String>, Option<String>) {
    // (as Ali wrote it, kind, forms the model might rewrite it into, name)
    match r.below(5) {
        0 => {
            let d = format!("01{}{:08}", r.pick(&["0", "1", "2", "5"]), r.below(100_000_000));
            let shown = match r.below(4) { 0 => d.clone(), 1 => arabic_digits(&d), 2 => format!("{} {} {}", &d[..3], &d[3..7], &d[7..]), _ => format!("+2{d}") };
            (shown, "phone", vec![d.clone(), format!("{}-{}-{}", &d[..3], &d[3..7], &d[7..]), arabic_digits(&d)], None)
        }
        1 => {
            let n = 1000 + r.below(9_000_000);
            let digits = n.to_string();
            let comma = digits.as_bytes().rchunks(3).rev().map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join(",");
            let shown = format!("{} {}", r.pick(&[digits.as_str(), comma.as_str()]), r.pick(&["جنيه", "EGP", "دولار", "pounds"]));
            let shown = if r.chance(30) { arabic_digits(&shown) } else { shown };
            (shown, "money", vec![digits.clone(), comma.clone(), format!("{digits} EGP"), arabic_digits(&digits)], None)
        }
        2 => {
            let e = format!("{}@{}", r.pick(&["ahmed.samir", "info", "m.tarek99"]), r.pick(&["gmail.com", "nile-co.com.eg"]));
            (e.clone(), "email", vec![e], None)
        }
        3 => {
            let id = format!("{}{:013}", r.pick(&["2", "3"]), r.below(1_000_000_000) as u64 * 7919);
            (id.clone(), "national_id", vec![id.clone(), arabic_digits(&id)], None)
        }
        _ => {
            let n = r.pick(&["أحمد سمير", "شركة النيل للمقاولات", "Mohamed Tarek", "مؤسسة الفجر"]).to_string();
            let alt = n.replace('أ', "ا").replace('ة', "ه");
            (n.clone(), "name", vec![n.clone(), alt], Some(n))
        }
    }
}

fn check_private(s: u64) -> Result<String, String> {
    let mut r = seed(s);
    let (shown, kind, forms, name) = secret(&mut r);
    let mark = r.pick(&["", "\u{200F}", "\u{200E}", "  "]);
    let text = match r.below(4) {
        0 => format!("عايز اعرف{mark} سعر الونش لـ {shown} النهارده"),
        1 => format!("search the web: crane rental price for {shown}{mark} today"),
        2 => format!("دورلي على النت  {shown}\n ابعتله العرض"),
        _ => format!("3ayez as3ar el wenash {mark}{shown} delwa2ty 😀"),
    };
    // The model writes 1–3 lines; some carry the private thing in another form.
    let mut queries = Vec::new();
    let mut leaked = false;
    for _ in 0..1 + r.below(3) {
        if r.chance(60) {
            let f = forms[r.below(forms.len())].clone();
            queries.push(format!("{} {f} {}", r.pick(&["سعر الونش", "crane rental price", "اسعار ايجار"]), r.pick(&["2026", "مصر", "Egypt", ""])));
            leaked = true;
        } else {
            queries.push(r.pick(&["crane rental price Egypt 2026", "سعر ايجار الونش في مصر", "Liebherr LTM 1100 rent"]).to_string());
        }
    }
    let known: Vec<String> = name.iter().cloned().collect(); // the model found the name in Ali's words
    let (safe, kinds) = safe_queries(&queries, &text, &known);
    for q in &safe {
        let qd: String = clean(q).chars().filter(|c| c.is_ascii_digit()).collect();
        for f in &forms {
            let fd: String = clean(f).chars().filter(|c| c.is_ascii_digit()).collect();
            if fd.len() >= 3 && qd.contains(&fd) { return Err(format!("seed {s}: {kind} leaked in {q:?} (text {text:?})")); }
            if kind == "email" && q.contains('@') { return Err(format!("seed {s}: email leaked {q:?}")); }
            if kind == "name" && contains_name(q, f) { return Err(format!("seed {s}: name leaked {q:?}")); }
        }
    }
    if leaked && !kinds.contains(&kind) { return Err(format!("seed {s}: {kind} was in a line but the turn won't ask: {kinds:?} {queries:?}")); }
    if !leaked && !kinds.is_empty() { return Err(format!("seed {s}: clean lines flagged {kinds:?} {queries:?}")); }
    if safe.is_empty() { return Err(format!("seed {s}: nothing left to search from {queries:?}")); }
    // shape = the whole case with each digit replaced by its kind (Western/Eastern): the structure, not the luck of the digits
    let shape: String = format!("{text}|{}", queries.join("|")).chars().map(|c| if c.is_ascii_digit() { '#' } else if ('٠'..='٩').contains(&c) { '٭' } else { c }).collect();
    Ok(shape)
}

#[test]
fn model_numbers_stay_private_numbers_go() {
    // regression: "LTM 1100" was cut out because 1100 sits inside the phone 01011001234
    let (q, k) = safe_queries(&["Liebherr LTM 1100 rent".into()], "ابعت سعر LTM 1100 على 01011001234", &[]);
    assert_eq!((q, k), (vec!["Liebherr LTM 1100 rent".to_string()], vec![]));
    let (q, k) = safe_queries(&["crane rent 010-1100-1234".into(), "rent 5000 EGP crane".into(), "price 1011001".into()], "ابعت سعر LTM 1100 على 01011001234 ب ٥٠٠٠ جنيه", &[]);
    assert_eq!(q, vec!["crane rent".to_string(), "rent crane".to_string(), "price".to_string()]);
    assert_eq!(k, vec!["money", "phone"]);
}

#[test] fn private_10k() { let (b, v) = run(check_private, 1, 10_000); assert_eq!(b, Vec::<String>::new()); println!("private shapes {v:.2}"); assert!(v >= 0.6, "shape variety {v:.2}"); }
#[test] fn private_held_out() { assert_eq!(run(check_private, 7_700_001, 10_000).0, Vec::<String>::new()); }
#[test] fn private_2500() { assert_eq!(run(check_private, 313, 2_500).0, Vec::<String>::new()); }

// ---------- numbers checked against the sources ----------

fn forms_of(r: &mut R, whole: u64, frac: Option<u32>) -> (String, String) {
    // (as a source writes it, as the answer writes it) — same number, different looks
    let w = whole.to_string();
    let comma = w.as_bytes().rchunks(3).rev().map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join(",");
    let f = frac.map(|f| format!("{f:02}"));
    let make = |r: &mut R| {
        let base = if whole >= 1000 && r.chance(50) { comma.clone() } else { w.clone() };
        let s = match &f { // (generator fix, said openly: "00" trimmed to nothing wrote "123." — no answer looks like that)
        Some(f) => { let t = f.trim_end_matches('0'); if r.chance(30) && f.ends_with('0') { if t.is_empty() { base } else { format!("{base}.{t}") } } else { format!("{base}.{f}") } } None => base };
        if r.chance(30) { arabic_digits(&s).replace('.', "٫").replace(',', "٬") } else { s }
    };
    (make(r), make(r))
}

fn check_nums(s: u64) -> Result<String, String> {
    let mut r = seed(s);
    let mut sources: Vec<(usize, String)> = (1..=1 + r.below(4)).map(|i| (i, format!("Source {} text. ", r.pick(&["NBE", "CBE", "البنك الأهلي"])) + if i == 1 { "Updated [3] items." } else { "" })).collect();
    let mut answer = String::from("1. ");
    let mut want: Vec<(String, Vec<usize>)> = Vec::new();
    let mut used = HashSet::new();
    for _ in 0..1 + r.below(5) {
        let whole = 10 + r.below(2_000_000) as u64;
        let frac = if r.chance(50) { Some(r.below(100) as u32) } else { None };
        let key = (whole, frac.map(|f| if f % 10 == 0 { f / 10 } else { f }));
        if !used.insert(key) { continue; }
        let invented = r.chance(25);
        let (in_src, in_ans) = forms_of(&mut r, whole, frac);
        let mut at = Vec::new();
        if !invented {
            for (i, t) in sources.iter_mut() { if at.is_empty() || r.chance(40) { t.push_str(&format!(" rate {in_src} today.\n")); at.push(*i); } }
        }
        answer.push_str(&format!("{} {in_ans} {}[{}] ", r.pick(&["السعر", "The price is", "about"]), r.pick(&["جنيه", "EGP", ""]), 1 + r.below(3)));
        want.push((in_ans, at));
    }
    answer.push_str("\n2. Check again on 2026-12-04.");
    let got = check_numbers(&answer, &sources, &["2026-12-04", "سعر الدولار"]);
    let want_c: Vec<NumCheck> = want.iter().map(|(sh, at)| NumCheck { shown: sh.clone(), sources: at.clone() }).collect();
    if got != want_c { return Err(format!("seed {s}:\n got {got:?}\nwant {want_c:?}\nanswer {answer}\nsources {sources:?}")); }
    Ok(format!("{}|{}|{}", want.len(), sources.len(), want.iter().filter(|w| w.1.is_empty()).count()))
}

#[test] fn numbers_10k() { assert_eq!(run(check_nums, 1, 10_000).0, Vec::<String>::new()); }
#[test] fn numbers_held_out() { assert_eq!(run(check_nums, 7_700_001, 10_000).0, Vec::<String>::new()); }
#[test] fn numbers_2500() { assert_eq!(run(check_nums, 313, 2_500).0, Vec::<String>::new()); }

#[test]
fn number_forms() {
    assert_eq!(plain("١٬٢٥٠٫٥٠"), "1250.5");
    assert_eq!(plain("48.50"), "48.5");
    assert_eq!(plain("1,250,000"), "1250000");
    assert_eq!(plain("12,5"), "12.5", "a decimal comma");
    assert_eq!(plain("007"), "7");
    let n: Vec<String> = numbers("See [1] and [12]. LTM1100 costs 1,250 EGP\n3. step\n10) item 2nd").into_iter().map(|x| x.plain).collect();
    assert_eq!(n, vec!["1250".to_string()], "citations, model names, list numbers and single digits are not facts");
    let c = check_numbers("The rate is 48.50 [1], or 12.27 [2].", &[(1, "USD 48.5".into()), (2, "nothing".into())], &[]);
    assert_eq!(c, vec![NumCheck { shown: "48.50".into(), sources: vec![1] }, NumCheck { shown: "12.27".into(), sources: vec![] }]);
}

// ---------- the best parts of long pages ----------

#[test]
fn chunks_keep_what_answers_within_budget() {
    let filler = "Lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor.\n".repeat(40);
    let p1 = format!("{filler}The dollar rate at the National Bank is 48.50 EGP today.\n{filler}");
    let p2 = format!("سعر الدولار في البنك الأهلي ٤٨٫٥٠ جنيه\n{filler}");
    let p3 = filler.clone();
    let pages = vec![(1, p1), (2, p2), (3, p3)];
    let k = best_chunks(&pages, "dollar rate سعر الدولار", 2_500);
    assert!(k.iter().map(|c| c.text.chars().count()).sum::<usize>() <= 2_500);
    assert!(k.iter().any(|c| c.text.contains("48.50")), "the English answer is kept");
    assert!(k.iter().any(|c| c.text.contains("٤٨٫٥٠")), "the Arabic answer is kept");
    for src in 1..=3 { assert!(k.iter().any(|c| c.src == src), "every page keeps its best part ({src})"); }
    assert!(k.windows(2).all(|w| (w[0].src, w[0].pos) < (w[1].src, w[1].pos)), "back in page order");
    for piece in split(&"word ".repeat(1000), 700) { assert!(piece.chars().count() <= 700); }
    let only_first: Vec<Chunk> = k.iter().filter(|c| c.src == 1).cloned().collect(); // source 2 has no page text: its summary is used
    let note = research_note(&["dollar rate".into()], &[("NBE".into(), "https://nbe.com.eg".into(), "snip".into()), ("CBE".into(), "https://cbe.org.eg".into(), "only snippet".into())], &only_first, "2026-12-04 10:42", true);
    assert!(note.contains("[1] NBE — https://nbe.com.eg") && note.contains("only snippet") && note.contains("headings") && note.contains("fetched 2026-12-04 10:42"));
}

#[test]
fn json_is_found_in_any_wrapping() {
    assert_eq!(first_json("```json\n{\"a\":\"}{\"}\n```").unwrap()["a"], "}{");
    assert_eq!(first_json("<think>{x}</think> {\"route\":\"local\"}").unwrap()["route"], "local");
    assert!(first_json("no braces").is_none());
    assert!(first_json("{\"cut\": \"off").is_none());
    let m = plan_messages(Some("2026-12-04"), &[superapp_engine::stream::Msg { role: "user".into(), content: "سعر الدولار؟".into() }, superapp_engine::stream::Msg { role: "assistant".into(), content: "٤٨٫٥٠ [1]".into() }], "طب واليورو؟", Some("rate"));
    assert_eq!(m.len(), 2);
    assert!(m[1].content.contains("Ali: سعر الدولار؟") && m[1].content.contains("Ali's new message: طب واليورو؟") && m[1].content.contains("Today: 2026-12-04") && m[1].content.contains("(rate)"));
}
