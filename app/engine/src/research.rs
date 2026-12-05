//! The research "brain" (Ali's OK S1, S3, S4, S5, 2026-12-04). The model decides fuzzy things, code
//! decides exact things:
//! - `plan_messages` / `parse_plan`: the local model reads the question WITH the chat and answers in
//!   JSON: what Ali wants ("Understood: …"), where to look (laptop / search / weather / rate), 2–3
//!   search lines (Arabic + English), names of people or companies in it, deep research or not.
//!   Code checks every field: a name the message doesn't contain is dropped (the model can't invent
//!   one), currencies must be known codes, at most 3 lines (deep: 4), and code's own "needs the web"
//!   signal can never be overruled to "laptop".
//! - `safe_queries`: every search line is checked by code for phones, amounts, emails, IDs and the
//!   names, even if the model wrote them in another form ("5,000 EGP" → "5000"). Found → taken out,
//!   and the turn asks Ali first.
//! - `more_messages` / `parse_more`: after each round the model says "enough" or gives new lines.
//! - `best_chunks`: from long pages, code keeps the paragraphs that match the question.
//! - `check_numbers`: every number in the answer is looked for in the source texts; the screen shows
//!   in how many sources each was found, and "couldn't confirm" for the rest.
//!
//! Pure: no network, no model here. The chat turn passes the model's raw text in.

use crate::jobs::clean;
use crate::stream::Msg;
use crate::web::{private_parts, without_private, PrivateKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route { Local, Search, Weather, Rate }

impl Route {
    pub fn code(self) -> &'static str {
        match self { Route::Local => "local", Route::Search => "search", Route::Weather => "weather", Route::Rate => "rate" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// One short line in Ali's language: what he wants.
    pub understood: String,
    pub route: Route,
    /// Search lines (already checked: none empty, none repeated, ≤ 200 characters each).
    pub queries: Vec<String>,
    pub place: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    /// People or companies named in the message (only ones the message really contains).
    pub names: Vec<String>,
    pub depth: Depth,
    /// Money (Ali's M6 note): how the model read a conversion ("1.500 يورو" → 1500). Code checks it
    /// before use (`superapp_tools::money::check_read`). None = not a money conversion.
    pub money: Option<MoneyRead>,
}

/// What the model read in a money question. Nothing here is trusted until code checks it.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct MoneyRead {
    /// The amount exactly as Ali wrote it ("1.500", "٥", "5,000").
    pub amount_text: String,
    /// The number the model thinks he means, plain digits with "." for decimals ("1500").
    pub amount: String,
    /// One line in Ali's language: how it read anything unclear ("1.500 = 1,500 euro").
    pub read: String,
    /// The model itself is sure (false → the app asks Ali instead).
    pub sure: bool,
}

impl Plan {
    pub fn deep(&self) -> bool { self.depth == Depth::Deep }
}

/// How hard to search (Ali's R2): the model picks one from the question, and Ali's tap on the
/// ⚡ / ⚖ / 🔬 row wins for that question. Every limit here is decided by code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth { Speed, Balanced, Deep }

impl Depth {
    pub fn code(self) -> &'static str { match self { Depth::Speed => "speed", Depth::Balanced => "balanced", Depth::Deep => "deep" } }
    pub fn from_code(c: &str) -> Option<Depth> {
        match c.trim().to_ascii_lowercase().as_str() { "speed" | "fast" | "quick" => Some(Depth::Speed), "balanced" | "normal" => Some(Depth::Balanced), "deep" => Some(Depth::Deep), _ => None }
    }
    /// Rounds of searching (S3): speed 1, balanced ≤ 3, deep ≤ 5.
    pub fn rounds(self) -> usize { match self { Depth::Speed => 1, Depth::Balanced => 3, Depth::Deep => 5 } }
    /// Pages read fully in one round.
    pub fn pages(self) -> usize { match self { Depth::Speed => 3, Depth::Balanced => 4, Depth::Deep => 8 } }
    /// Search lines in the first round.
    pub fn lines(self) -> usize { match self { Depth::Speed => 2, Depth::Balanced => 3, Depth::Deep => 4 } }
    /// Sources kept in all.
    pub fn sources(self) -> usize { match self { Depth::Speed => 8, Depth::Balanced => 12, Depth::Deep => 24 } }
    /// Characters of the best paragraphs the answering model reads (≈ 1.5k / 2.5k / 7k words).
    pub fn budget(self) -> usize { match self { Depth::Speed => 5_000, Depth::Balanced => 8_000, Depth::Deep => 24_000 } }
    /// Balanced may stop without asking the model only once this many pages, each from a different
    /// site, were read (Ali: "accurate and very thorough"). Speed stops after its one round; Deep
    /// always asks the model.
    pub const BALANCED_SITES: usize = 4;
}

/// Rounds of searching for a depth (kept for callers that think in rounds).
pub fn max_rounds(depth: Depth) -> usize { depth.rounds() }

/// Ali asked for deep research in his own words (code's sure signal; the model may also say so).
pub const DEEP: &[&str] = &[
    "deep research", "research deeply", "in depth", "in-depth", "detailed research", "full report", "research report", "deep dive", "research this",
    "ابحث بعمق", "بحث عميق", "بحث مفصل", "بحث كامل", "تقرير مفصل", "تقرير كامل", "ابحثلي كويس", "دورلي كويس", "دور كويس", "ابحث كويس", "بالتفصيل من النت",
];

pub fn asks_deep(text: &str) -> bool {
    // spaces tidied first ("ابحث   بعمق" typed with extra spaces was missed: found by a test)
    let c = clean(&text.split_whitespace().collect::<Vec<_>>().join(" "));
    DEEP.iter().any(|p| c.contains(&clean(p)))
}

const PLAN_RULES: &str = "You plan web research for Ali's private assistant. Read the chat and his new message, then answer with ONE JSON object and nothing else:\n\
{\"understood\": \"one short sentence, in the same language and dialect as Ali, saying what he wants\",\n\
 \"route\": \"local\" | \"search\" | \"weather\" | \"rate\",\n\
 \"queries\": [\"2 or 3 short web search lines: one in Arabic and one in English when useful; add the year or place if it matters\"],\n\
 \"place\": \"city for weather, else empty\",\n\
 \"from\": \"3-letter currency code for rate, else empty\", \"to\": \"3-letter currency code, else empty\",\n\
 \"amount_text\": \"for converting an amount of money: the amount exactly as Ali wrote it, else empty\", \"amount\": \"that amount as plain digits with . for decimals (\\\"1.500 euro\\\" for a part price means 1500; \\\"5 آلاف\\\" is 5000), else empty\",\n\
 \"read\": \"for money: one short line in Ali's language saying how you read anything unclear (which dinar, 1.5 or 1,500), else empty\", \"sure\": true or false (false if you really can't tell what he means),\n\
 \"names\": [\"every person or private company (his clients, suppliers, staff) named in his message, exactly as he wrote it; not makers or brands like Liebherr, Tadano, Toyota\"],\n\
 \"depth\": \"speed\" for one simple fact or number, \"balanced\" for most questions, \"deep\" if he wants deep or detailed research or the question needs many sources}\n\
Rules: route is local for sums, explanations, writing, his own files, and anything that does not change over time. \
Use search for news, prices, results, new versions, facts you are not sure of, or when he asks to search. \
Follow-up messages (\"and tomorrow?\", \"طب واليورو؟\") take their subject from the chat. \
Money: \"بكام\" with no currency means Egyptian pounds; a currency named earlier in the chat counts (\"Kuwait job\" then \"200 dinar\" = KWD). \
Never put phone numbers, money amounts, emails, ID numbers or people's names in queries.";

/// The planning request: rules, today's date, the recent chat as text, a hint from code, the message.
pub fn plan_messages(today: Option<&str>, history: &[Msg], text: &str, code_hint: Option<&str>) -> Vec<Msg> {
    let mut chat = String::new();
    for m in history.iter().rev().take(6).collect::<Vec<_>>().into_iter().rev() {
        let c: String = m.content.chars().take(600).collect();
        chat.push_str(&format!("{}: {}\n", if m.role == "user" { "Ali" } else { "Assistant" }, c));
    }
    let mut u = String::new();
    if let Some(d) = today { u.push_str(&format!("Today: {d}\n")); }
    if !chat.is_empty() { u.push_str(&format!("Recent chat:\n{chat}\n")); }
    if let Some(h) = code_hint { u.push_str(&format!("The app's own check says this needs the web ({h}).\n")); }
    u.push_str(&format!("Ali's new message: {text}"));
    vec![Msg { role: "system".into(), content: PLAN_RULES.into() }, Msg { role: "user".into(), content: u }]
}

/// The first whole `{…}` in the model's text (it may add words, ```json fences or thinking around it).
pub fn first_json(raw: &str) -> Option<serde_json::Value> {
    let b = raw.as_bytes();
    let mut start = 0;
    while let Some(p) = raw[start..].find('{') {
        let s = start + p;
        let (mut depth, mut in_str, mut esc) = (0i32, false, false);
        for (i, &c) in b.iter().enumerate().skip(s) {
            if in_str {
                if esc { esc = false } else if c == b'\\' { esc = true } else if c == b'"' { in_str = false }
                continue;
            }
            match c {
                b'"' => in_str = true,
                b'{' => depth += 1,
                b'}' => { depth -= 1; if depth == 0 { if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw[s..=i]) { if v.is_object() { return Some(v); } } break; } }
                _ => {}
            }
        }
        start = s + 1;
    }
    None
}

/// One search line: one line, spaces tidied, at most 200 characters.
pub fn tidy(q: &str) -> String {
    q.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(200).collect::<String>().trim().to_string()
}

fn str_list(v: &serde_json::Value, key: &str) -> Vec<String> {
    match v.get(key) {
        Some(serde_json::Value::Array(a)) => a.iter().filter_map(|x| x.as_str()).map(tidy).filter(|s| !s.is_empty()).collect(),
        Some(serde_json::Value::String(s)) if !s.trim().is_empty() => vec![tidy(s)],
        _ => vec![],
    }
}

fn dedupe(qs: Vec<String>, max: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for q in qs {
        if q.chars().count() < 2 { continue; }
        if out.iter().any(|o| clean(o) == clean(&q)) { continue; }
        out.push(q);
        if out.len() >= max { break; }
    }
    out
}

/// Does `text` contain `name` as whole words, in any spelling (أ/ا, ة/ه, case, marks)?
/// Makers in Arabic letters, as Egyptians write them (cleaned spelling: أ→ا, ى→ي, ة→ه).
const MAKERS_AR: &[&str] = &[
    "ليبهير", "ليبهر", "ليبهيرر", "لبهير", "تادانو", "تدانو", "مانيتووك", "مانيتوك", "ديماج", "ديماغ", "تيريكس", "تركس", "تيركس", "ساني", "زوملايون", "زوم لايون",
    "كاتو", "هيتاشي", "كوبلكو", "جروف", "قروف", "بالفينجر", "هياب", "فاسي", "بوتان", "مانيتو", "كاتربيلر", "كاتربلر", "كوماتسو", "سكانيا", "مرسيدس", "ايفيكو",
    "كمنز", "دويتز", "اوبل", "تويوتا", "هيونداي", "كيا", "نيسان", "فولكس", "بيجو", "رينو", "شيفروليه", "فورد", "اسوس", "لينوفو", "سامسونج", "انتل",
];
/// Words that only say "company" or "brand".
/// Everyday search words (cleaned spelling): never a person's or a company's name on their own.
const EVERYDAY: &[&str] = &[
    "rate", "rates", "price", "prices", "cost", "exchange", "dollar", "dollars", "usd", "euro", "eur", "egp", "pound", "today", "now", "weather",
    "temperature", "news", "latest", "used", "new", "sale", "buy", "sell", "the", "of", "in", "egypt", "cairo",
    "سعر", "اسعار", "دولار", "يورو", "جنيه", "النهارده", "النهارد", "اليوم", "جو", "طقس", "اخبار", "مستعمل", "جديد", "بيع", "شراء", "مصر", "القاهره",
];
const GENERIC: &[&str] = &["شركه", "مصنع", "ماركه", "company", "co", "brand", "group", "gmbh", "ag", "ltd", "inc", "cranes", "crane", "ونش", "ونشات", "كرين"];

/// A name the model gave that is a public maker or model ("Liebherr", "شركة ليبهير", "XCMG QY50K",
/// "LTM 1100-4.2"): every word is a maker, a company word or part of a model code, and at least one
/// is a maker or a model. Such names are never private. Neither is a "name" made only of everyday
/// search words ("rate", "سعر الدولار").
pub fn public_name(name: &str) -> bool {
    let c = clean(name);
    let words: Vec<&str> = c.split(|ch: char| !(ch.is_alphanumeric() || ch == '-')).filter(|w| !w.is_empty()).collect();
    if words.is_empty() { return false; }
    let maker = |w: &str| crate::trust::MAKERS.contains(&w) || MAKERS_AR.contains(&w) || ["وال", "بال", "لل", "ال", "و", "ب", "ل"].iter().any(|p| w.strip_prefix(p).is_some_and(|r| MAKERS_AR.contains(&r)));
    let code = |i: usize| { let w = words[i]; w.chars().any(|ch| ch.is_ascii_digit()) && w.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '.'))
        || (w.chars().all(|ch| ch.is_ascii_alphabetic()) && (2..=5).contains(&w.len()) && words.get(i + 1).is_some_and(|n| n.starts_with(|ch: char| ch.is_ascii_digit()) && n.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '.'))) };
    // Found by the real-engine test (2026-12-05): the small model listed "rate" (from "what is the dollar
    // rate today") as a private name. A "name" made only of everyday search words is no one's name.
    let everyday = |w: &str| EVERYDAY.contains(&w) || ["وال", "بال", "لل", "ال", "و", "ب", "ل"].iter().any(|p| w.strip_prefix(p).is_some_and(|r| EVERYDAY.contains(&r)));
    if words.iter().all(|w| everyday(w)) { return true; }
    let mut strong = false;
    for (i, w) in words.iter().enumerate() {
        let generic = GENERIC.contains(w) || ["ال", "و", "ب", "لل"].iter().any(|p| w.strip_prefix(p).is_some_and(|r| GENERIC.contains(&r)));
        if maker(w) || code(i) { strong = true; } else if !generic { return false; }
    }
    strong
}

pub fn contains_name(text: &str, name: &str) -> bool {
    let n = clean(name.trim());
    if n.chars().count() < 2 { return false; }
    let t = clean(text);
    let mut from = 0;
    while let Some(p) = t[from..].find(&n) {
        let s = from + p;
        let e = s + n.len();
        let before = t[..s].chars().last();
        let after = t[e..].chars().next();
        // Arabic prefixes glued in front (و، ب، ل، ال) still count: "لشركة النيل" holds "شركة النيل".
        let ok_before = before.is_none_or(|c| !c.is_alphanumeric() || matches!(c, 'و' | 'ب' | 'ل' | 'ف' | 'ك'));
        if ok_before && after.is_none_or(|c| !c.is_alphanumeric()) { return true; }
        from = s + n.chars().next().map_or(1, |c| c.len_utf8());
    }
    false
}

/// Read and check the model's plan. `code_web`: code's own "needs the web" reason, if any (it wins
/// over "local"). None = the model's text could not be read (the turn falls back to code alone).
pub fn parse_plan(raw: &str, text: &str, code_web: Option<&str>) -> Option<Plan> {
    let v = first_json(raw)?;
    let understood: String = v.get("understood").and_then(|x| x.as_str()).map(tidy).unwrap_or_default().chars().take(160).collect();
    let mut route = match v.get("route").and_then(|x| x.as_str()).map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("search") | Some("web") => Route::Search,
        Some("weather") => Route::Weather,
        Some("rate") | Some("currency") => Route::Rate,
        Some("local") | Some("laptop") | Some("none") => Route::Local,
        _ => return None,
    };
    if route == Route::Local && code_web.is_some() {
        route = match code_web { Some("weather") => Route::Weather, Some("rate") => Route::Rate, _ => Route::Search };
    }
    let said = v.get("depth").and_then(|x| x.as_str()).and_then(Depth::from_code);
    let depth = if asks_deep(text) || v.get("deep").and_then(|x| x.as_bool()).unwrap_or(false) { Depth::Deep } else { said.unwrap_or(Depth::Balanced) };
    let mut queries = dedupe(str_list(&v, "queries"), depth.lines());
    let place = v.get("place").and_then(|x| x.as_str()).map(tidy).filter(|p| !p.is_empty() && p.chars().count() <= 60);
    let code = |k: &str| v.get(k).and_then(|x| x.as_str()).map(|s| s.trim().to_ascii_uppercase()).filter(|c| crate::freesearch::CURRENCIES.contains(&c.as_str()));
    let (from, to) = (code("from"), code("to"));
    // Only names the message really holds (the model can't add a name that is not there).
    let mut names: Vec<String> = Vec::new();
    // A maker or a model ("Liebherr", "ليبهير LTM 1100") is public, not Ali's private data: kept out
    // (found by the real-engine test: the model listed the crane's maker and the search stopped to ask).
    for n in str_list(&v, "names") { if contains_name(text, &n) && !public_name(&n) && !names.iter().any(|m| clean(m) == clean(&n)) { names.push(n); } }
    if route == Route::Weather && place.is_none() { route = Route::Search; }
    if route == Route::Rate && (from.is_none() || to.is_none() || from == to) { route = Route::Search; }
    if route != Route::Local && queries.is_empty() { queries = vec![tidy(text)]; }
    if route == Route::Local { queries.clear(); }
    // money read by the model; kept only with a rate route and both currencies (code checks the rest)
    // (small models sometimes write a number or "false" as text: both read the same)
    let s = |k: &str| match v.get(k) { Some(serde_json::Value::String(x)) => tidy(x), Some(serde_json::Value::Number(n)) => n.to_string(), _ => String::new() };
    let sure = match v.get("sure") { Some(serde_json::Value::Bool(b)) => *b, Some(serde_json::Value::String(x)) => !matches!(x.trim().to_ascii_lowercase().as_str(), "false" | "no"), _ => true };
    let money = (route == Route::Rate && !s("amount_text").is_empty() && !s("amount").is_empty())
        .then(|| MoneyRead { amount_text: s("amount_text").chars().take(40).collect(), amount: s("amount").chars().take(40).collect(), read: s("read").chars().take(160).collect(), sure });
    Some(Plan { understood, route, queries, place, from, to, names, depth, money })
}

fn kind_code(k: PrivateKind) -> &'static str {
    match k { PrivateKind::Phone => "phone", PrivateKind::Money => "money", PrivateKind::Email => "email", PrivateKind::NationalId => "national_id", PrivateKind::Name => "name" }
}

fn digits(s: &str) -> String {
    clean(s).chars().filter(|c| c.is_ascii_digit()).collect()
}

/// Every search line checked by code before anything is sent (S5). Returns the safe lines and the
/// kinds of private things found (empty = nothing private). A private number from Ali's message is
/// caught even if the model rewrote it ("٥٬٠٠٠ جنيه" → "5000"); names from the model and from Ali's
/// lists are caught in any spelling.
pub fn safe_queries(queries: &[String], text: &str, names: &[String]) -> (Vec<String>, Vec<&'static str>) {
    let from_text = private_parts(text, names);
    let secret_digits: Vec<String> = from_text.iter().filter(|p| p.kind != PrivateKind::Name).map(|p| digits(&p.text)).filter(|d| d.len() >= 3).collect();
    let mut kinds: Vec<&'static str> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    for q in queries {
        let mut parts = private_parts(q, names);
        // the model rewrote a private number: find it by its digits
        let ch: Vec<char> = q.chars().collect();
        let mut i = 0;
        while i < ch.len() {
            if !clean(&ch[i].to_string()).chars().all(|c| c.is_ascii_digit()) || ch[i].is_whitespace() { i += 1; continue; }
            let s = i;
            while i < ch.len() && (clean(&ch[i].to_string()).chars().all(|c| c.is_ascii_digit()) && !ch[i].is_whitespace() || matches!(ch[i], ',' | '.' | '٬' | '٫' | '-' | ' ') && ch.get(i + 1).is_some_and(|c| clean(&c.to_string()).chars().all(|d| d.is_ascii_digit()) && !c.is_whitespace())) { i += 1; }
            let d: String = digits(&ch[s..i].iter().collect::<String>());
            // the whole private number, or a long piece of it (6+ digits). A short number that only
            // happens to sit inside a phone ("LTM 1100" vs 0101100…) is not private (found by the
            // generator: the crane's model number was being cut out of the search).
            let hit = |x: &String| *x == d || d.contains(x.as_str()) || (d.len() >= 6 && x.contains(&d));
            if d.len() >= 3 && secret_digits.iter().any(hit) && !parts.iter().any(|p| p.start <= s && p.end >= i) {
                let kind = from_text.iter().find(|p| p.kind != PrivateKind::Name && hit(&digits(&p.text))).map(|p| p.kind).unwrap_or(PrivateKind::Money);
                parts.push(crate::web::Private { kind, text: ch[s..i].iter().collect(), start: s, end: i });
            }
        }
        parts.sort_by_key(|p| (p.start, p.end));
        for p in &parts { let k = kind_code(p.kind); if !kinds.contains(&k) { kinds.push(k); } }
        let clean_q = tidy(&without_private(q, &parts));
        if clean_q.chars().count() >= 2 && !out.iter().any(|o| clean(o) == clean(&clean_q)) { out.push(clean_q); }
    }
    kinds.sort();
    (out, kinds)
}

// ---------- after each round: enough, or search more? ----------

pub fn more_messages(text: &str, understood: &str, asked: &[String], found: &[(usize, String)], round: usize, deep: bool) -> Vec<Msg> {
    let mut u = format!("Ali asked: {text}\nWhat he wants: {understood}\nSearched so far: {}\nWhat the pages say (numbered sources):\n", asked.join(" | "));
    let mut used = 0;
    for (n, t) in found {
        let t: String = t.chars().take(if deep { 400 } else { 300 }).collect();
        used += t.chars().count();
        if used > 7_000 { break; }
        u.push_str(&format!("[{n}] {t}\n"));
    }
    u.push_str(&format!("\nThis was round {round}. Is this enough to answer fully and correctly? Answer with ONE JSON object only: {{\"enough\": true}} or {{\"enough\": false, \"more\": [\"1 or 2 new search lines for what is still missing\"]}}. Never put phone numbers, amounts, emails, IDs or people's names in search lines."));
    vec![Msg { role: "system".into(), content: "You check web research for Ali's private assistant. Be strict: numbers and facts the answer needs must be in the pages.".into() }, Msg { role: "user".into(), content: u }]
}

/// The model's verdict: (enough, new lines). Unreadable → enough (never loop on a broken answer).
pub fn parse_more(raw: &str, asked: &[String]) -> (bool, Vec<String>) {
    let Some(v) = first_json(raw) else { return (true, vec![]) };
    let enough = v.get("enough").and_then(|x| x.as_bool()).unwrap_or(true);
    if enough { return (true, vec![]); }
    let new: Vec<String> = dedupe(str_list(&v, "more"), 2).into_iter().filter(|q| !asked.iter().any(|a| clean(a) == clean(q))).collect();
    (new.is_empty(), new)
}

// ---------- the parts of long pages that answer ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    /// Source number as shown ([1] = 1).
    pub src: usize,
    /// Its place in the page (for keeping page order).
    pub pos: usize,
    pub text: String,
}

const STOP: &[&str] = &["the", "a", "an", "of", "in", "on", "for", "to", "and", "is", "what", "how", "today", "now", "في", "من", "على", "عن", "ايه", "كام", "النهارده", "هو", "هي", "ده", "دي", "مع", "و"];

fn terms(s: &str) -> Vec<String> {
    let c = clean(s);
    let mut out: Vec<String> = c.split(|ch: char| !ch.is_alphanumeric()).filter(|w| w.chars().count() >= 2 && !STOP.contains(w)).map(|w| crate::jobs::strip_prefixes(w).to_string()).filter(|w| w.chars().count() >= 2).collect();
    out.sort();
    out.dedup();
    out
}

/// Split a page into paragraphs of about `size` characters (never cutting inside a word).
pub fn split(text: &str, size: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if !cur.is_empty() && cur.chars().count() + line.chars().count() > size { out.push(std::mem::take(&mut cur)); }
        if line.chars().count() > size {
            for w in line.split(' ') {
                if !cur.is_empty() && cur.chars().count() + w.chars().count() + 1 > size { out.push(std::mem::take(&mut cur)); }
                if !cur.is_empty() { cur.push(' '); }
                cur.push_str(w);
            }
        } else {
            if !cur.is_empty() { cur.push('\n'); }
            cur.push_str(line);
        }
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

/// Every paragraph of every page with its word score (shared words with the question and the search
/// lines, a little extra for numbers and for being early in the page).
pub fn scored_chunks(pages: &[(usize, String)], question_terms: &str) -> Vec<(f64, Chunk)> {
    let want = terms(question_terms);
    let mut all: Vec<(f64, Chunk)> = Vec::new();
    for (src, text) in pages {
        for (pos, p) in split(text, 700).into_iter().enumerate() {
            let pc = clean(&p);
            let mut score = 0.0;
            for w in &want { let n = pc.matches(w.as_str()).count(); if n > 0 { score += 1.0 + (n.min(4) as f64 - 1.0) * 0.25; } }
            if pc.chars().any(|c| c.is_ascii_digit()) { score += 0.3; } // numbers are usually what is asked
            score -= pos as f64 * 0.01; // earlier is a little better
            all.push((score, Chunk { src: *src, pos, text: p }));
        }
    }
    all
}

/// Keep the best paragraphs, at most `budget` characters, back in page order. Each page keeps at
/// least its best paragraph, so no source is silently dropped.
pub fn select(mut all: Vec<(f64, Chunk)>, budget: usize) -> Vec<Chunk> {
    all.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut keep: Vec<Chunk> = Vec::new();
    let mut used = 0;
    // first the best of each page, then the rest by score
    let mut firsts: Vec<usize> = Vec::new();
    for (i, (_, c)) in all.iter().enumerate() { if !keep.iter().any(|k| k.src == c.src) { firsts.push(i); keep.push(c.clone()); } }
    keep.clear();
    for &i in &firsts { let c = &all[i].1; let n = c.text.chars().count(); if used + n <= budget || keep.is_empty() { used += n; keep.push(c.clone()); } }
    for (i, (_, c)) in all.iter().enumerate() {
        if firsts.contains(&i) { continue; }
        let n = c.text.chars().count();
        if used + n > budget { continue; }
        used += n;
        keep.push(c.clone());
    }
    keep.sort_by_key(|c| (c.src, c.pos));
    keep
}

/// The best paragraphs by shared words (works with no meaning model).
pub fn best_chunks(pages: &[(usize, String)], question_terms: &str, budget: usize) -> Vec<Chunk> {
    select(scored_chunks(pages, question_terms), budget)
}

/// At most this many paragraphs are given to the meaning model per round (about 25 ms each on a
/// 4-core test machine, so about 1.6 s).
pub const MEANING_MAX: usize = 64;

/// Which paragraphs go to the meaning model: from each page its first paragraph and its best by
/// words, then more of the best by words, fair across pages, at most `MEANING_MAX` in all.
pub fn meaning_candidates(all: &[(f64, Chunk)]) -> Vec<usize> {
    let mut srcs: Vec<usize> = all.iter().map(|(_, c)| c.src).collect();
    srcs.sort();
    srcs.dedup();
    let per_page = (MEANING_MAX / srcs.len().max(1)).max(2);
    let mut keep: Vec<usize> = Vec::new();
    for s in srcs {
        let mut idx: Vec<usize> = (0..all.len()).filter(|&i| all[i].1.src == s).collect();
        idx.sort_by(|&a, &b| all[b].0.partial_cmp(&all[a].0).unwrap_or(std::cmp::Ordering::Equal).then(all[a].1.pos.cmp(&all[b].1.pos)));
        let first = (0..all.len()).find(|&i| all[i].1.src == s && all[i].1.pos == 0);
        let mut mine: Vec<usize> = first.into_iter().collect();
        for i in idx {
            if mine.len() >= per_page { break; }
            if !mine.contains(&i) { mine.push(i); }
        }
        keep.extend(mine);
    }
    if keep.len() > MEANING_MAX {
        // too many pages for the cap: keep the best by words, still at least one per page where possible
        keep.sort_by(|&a, &b| all[a].1.pos.cmp(&all[b].1.pos).then(all[b].0.partial_cmp(&all[a].0).unwrap_or(std::cmp::Ordering::Equal)));
        keep.truncate(MEANING_MAX);
    }
    keep.sort();
    keep
}

/// The best paragraphs chosen by meaning (R3), when the meaning model is ready. `ask` is what Ali
/// typed; `fingerprints` asks the model (query first, then the paragraphs). Any failure of the
/// model returns Err with the reason, and the caller uses `best_chunks` (words) instead.
pub fn best_chunks_by_meaning(
    pages: &[(usize, String)], question_terms: &str, ask: &str, budget: usize,
    fingerprints: &crate::meaning::FingerprintFn,
) -> Result<Vec<Chunk>, String> {
    let all = scored_chunks(pages, question_terms);
    if all.is_empty() { return Ok(vec![]); }
    let pick = meaning_candidates(&all);
    let mut texts = vec![crate::meaning::as_query(ask)];
    texts.extend(pick.iter().map(|&i| crate::meaning::as_passage(&all[i].1.text)));
    let fp = fingerprints(&texts)?;
    if fp.len() != texts.len() { return Err("meaning model gave the wrong number of answers".into()); }
    let words: Vec<f64> = pick.iter().map(|&i| all[i].0).collect();
    let near: Vec<f32> = fp[1..].iter().map(|p| crate::meaning::cosine(&fp[0], p)).collect();
    let score = crate::meaning::blend(&words, &near);
    let chosen: Vec<(f64, Chunk)> = pick.iter().zip(score).map(|(&i, s)| (s, all[i].1.clone())).collect();
    Ok(select(chosen, budget))
}

/// The note the answering model reads: numbered sources, the kept paragraphs, the rules.
pub fn research_note(asked: &[String], sources: &[(String, String, String)], chunks: &[Chunk], when: &str, deep: bool) -> String {
    research_note_with(asked, sources, chunks, when, deep, &[])
}

/// The note with each source's reliability (R4 B3/B4, worked out by code in `trust`): `tags[i]` is
/// shown after source i+1's address, e.g. "maker site · dated 2024-03-05 · reliability high".
pub fn research_note_with(asked: &[String], sources: &[(String, String, String)], chunks: &[Chunk], when: &str, deep: bool, tags: &[String]) -> String {
    let rules = if tags.is_empty() {
        "if the sources disagree, say so and give both".to_string()
    } else {
        "each source shows its kind, its date and a reliability level worked out by code; if sources disagree, give the value of the more reliable source as the answer and mention the other as \"another site says … (less reliable)\"; give both side by side only when both are reliability high; prefer newer pages for prices, rates and news, and say when a source is old".to_string()
    };
    let mut s = format!("Web research for Ali, fetched {when}. Searched: {}.\nRules: use ONLY these sources for facts that may have changed; cite each fact as [1], [2] right after it; copy numbers exactly as the source writes them, and keep their \"up to\", \"about\" or \"from\"; give a number only for the exact model or thing it belongs to in the source (a figure for another version is not this one's); {rules}; if they don't answer, say so plainly. Never invent a number, name or date.{}\n",
        asked.join(" | "), if deep { " Write a clear report: a 2-line summary first (\"In short\"), then short numbered sections with headings, then a \"Not sure\" section for anything with one source only, old sources or disagreement." } else { "" });
    for (i, (title, url, snippet)) in sources.iter().enumerate() {
        let n = i + 1;
        match tags.get(i).filter(|t| !t.is_empty()) {
            Some(t) => s.push_str(&format!("\n[{n}] {title} — {url} ({t})\n")),
            None => s.push_str(&format!("\n[{n}] {title} — {url}\n")),
        }
        let mine: Vec<&Chunk> = chunks.iter().filter(|c| c.src == n).collect();
        if mine.is_empty() { if !snippet.is_empty() { s.push_str(&format!("{snippet}\n")); } } else { for c in mine { s.push_str(&format!("{}\n", c.text)); } }
    }
    s
}

// ---------- numbers in the answer, checked against the sources (S4) ----------

/// A number in the answer as shown, and its plain form ("١٬٢٥٠٫٥٠" → "1250.5").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Num { pub shown: String, pub plain: String }

/// Plain form: Arabic/Persian digits → 0-9, thousands marks removed, Arabic decimal mark → ".",
/// trailing zeros after the point removed ("48.50" = "48.5").
pub fn plain(n: &str) -> String {
    let c: String = clean(n).chars().filter(|c| !matches!(c, '٬' | '\'' | ' ' | '\u{202F}' | '\u{00A0}')).map(|c| if c == '٫' { '.' } else { c }).collect();
    // commas: thousands when followed by exactly 3 digits each time, else a decimal comma
    let c = if c.contains(',') {
        let parts: Vec<&str> = c.split(',').collect();
        if parts[1..].iter().all(|p| p.chars().take_while(|c| c.is_ascii_digit()).count() == 3) { c.replace(',', "") } else { c.replacen(',', ".", 1).replace(',', "") }
    } else { c };
    let c = if c.contains('.') { c.trim_end_matches('0').trim_end_matches('.').to_string() } else { c };
    let c = c.trim_start_matches('0');
    if c.is_empty() || c.starts_with('.') { format!("0{c}") } else { c.to_string() }
}

fn is_digit(c: char) -> bool { c.is_ascii_digit() || ('٠'..='٩').contains(&c) || ('۰'..='۹').contains(&c) }

/// The numbers in a text. Citation marks ([1]) and list numbers at a line's start ("2." "3)") are
/// not facts and are skipped; so are single digits (counts like "3 options").
pub fn numbers(text: &str) -> Vec<Num> {
    let ch: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < ch.len() {
        if !is_digit(ch[i]) { i += 1; continue; }
        let s = i;
        while i < ch.len() && (is_digit(ch[i]) || matches!(ch[i], ',' | '.' | '٬' | '٫') && ch.get(i + 1).is_some_and(|c| is_digit(*c))) { i += 1; }
        let shown: String = ch[s..i].iter().collect();
        let before = if s > 0 { ch[s - 1] } else { '\n' };
        let after = ch.get(i).copied().unwrap_or(' ');
        if before == '[' && after == ']' { continue; } // [1]
        if before.is_alphabetic() || after.is_alphabetic() && after.is_ascii() { continue; } // LTM1100, 5x, 2nd
        let line_start = { let mut k = s; while k > 0 && ch[k - 1] == ' ' { k -= 1; } k == 0 || ch[k - 1] == '\n' };
        if line_start && matches!(after, '.' | ')' | '-') && shown.chars().count() <= 2 { continue; } // "2." list
        let p = plain(&shown);
        if p.chars().filter(|c| c.is_ascii_digit()).count() < 2 { continue; }
        out.push(Num { shown, plain: p });
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumCheck {
    /// As the answer wrote it.
    pub shown: String,
    /// Source numbers ([1] = 1) whose text holds it. Empty = couldn't confirm.
    pub sources: Vec<usize>,
}

/// Each number in the answer, with the sources that hold it. Numbers Ali wrote himself or today's
/// date (`own`) count as known and are not listed.
pub fn check_numbers(answer: &str, sources: &[(usize, String)], own: &[&str]) -> Vec<NumCheck> {
    let src_nums: Vec<(usize, Vec<String>)> = sources.iter().map(|(n, t)| (*n, numbers(t).into_iter().map(|x| x.plain).collect())).collect();
    let own_nums: Vec<String> = own.iter().flat_map(|t| numbers(t)).map(|x| x.plain).collect();
    // dates like 2026-12-04 also give 12 and 04 alone
    let own_parts: Vec<String> = own.iter().flat_map(|t| t.split(|c: char| !is_digit(c)).filter(|p| !p.is_empty()).map(plain).collect::<Vec<_>>()).collect();
    let mut out: Vec<NumCheck> = Vec::new();
    for n in numbers(answer) {
        if out.iter().any(|o| plain(&o.shown) == n.plain) { continue; }
        let found: Vec<usize> = src_nums.iter().filter(|(_, ns)| ns.contains(&n.plain)).map(|(k, _)| *k).collect();
        if found.is_empty() && (own_nums.contains(&n.plain) || own_parts.contains(&n.plain)) { continue; }
        out.push(NumCheck { shown: n.shown, sources: found });
    }
    out
}
