//! How much to trust what a page says (R4, Ali's picks B2–B5, 2026-12-05). Everything here is code,
//! never the model: "code decides exact things".
//!
//! - B2 `site_key`: which *site* an address belongs to, so the same site in two countries counts once
//!   (mascus.com and mascus.de → "mascus"). A number is "✓✓" only when two different sites hold it.
//! - B3 `page_date`: the date the page itself gives (publish date in its data, a <time> tag, or the
//!   date in its address). Never guessed from dates mentioned in the text. `is_old` for prices/news.
//! - B4 `kind_of` + `level`: a reliability level with reasons; `prefer` decides which value wins when
//!   sites disagree (Ali: show both "only if sure of both", otherwise the more reliable one).
//! - B5 `check_cites`: every sentence that cites [n] is checked against page n, plus Claude's own
//!   checks C2 (the exact model) and C3 ("up to / about / from" kept), see `crosscheck`.

use crate::research::{numbers, plain};

// ---------- B2: which site ----------

/// Endings made of two parts (example.com.eg → the site is "example").
const TWO_PART: &[&str] = &[
    "co.uk", "org.uk", "gov.uk", "ac.uk", "com.eg", "gov.eg", "org.eg", "edu.eg", "net.eg", "sci.eg", "com.sa", "gov.sa", "edu.sa", "org.sa",
    "com.au", "gov.au", "edu.au", "co.jp", "or.jp", "go.jp", "ac.jp", "com.tr", "gov.tr", "edu.tr", "org.tr", "co.za", "gov.za", "com.br", "gov.br",
    "co.in", "gov.in", "com.cn", "gov.cn", "co.kr", "com.mx", "co.ae", "gov.ae", "ac.ae", "com.kw", "gov.kw", "com.qa", "gov.qa", "com.jo", "gov.jo",
    "com.lb", "com.ma", "gov.ma", "com.tn", "com.dz", "com.ly", "com.sy", "com.iq", "com.om", "com.bh", "com.pk", "com.ng", "co.nz", "com.sg", "com.my",
];

/// The host of an address, lower-case, without user, port, "www." or "m.".
pub fn host(url: &str) -> String {
    let rest = url.trim().split("://").nth(1).unwrap_or(url.trim());
    let h = rest.split(['/', '?', '#']).next().unwrap_or("");
    let h = h.rsplit('@').next().unwrap_or(h);
    let h = if h.starts_with('[') { h } else { h.split(':').next().unwrap_or(h) };
    let mut h = h.trim_end_matches('.').to_lowercase();
    for p in ["www.", "www2.", "m.", "amp.", "mobile."] { if h.starts_with(p) && h.matches('.').count() >= 2 { h = h[p.len()..].to_string(); } }
    h
}

/// The site's name: the label before the ending ("de.mascus.com" → "mascus", "cbe.org.eg" → "cbe").
pub fn site_key(url: &str) -> String {
    let h = host(url);
    if h.is_empty() || h.parse::<std::net::IpAddr>().is_ok() || h.starts_with('[') { return h; }
    let labels: Vec<&str> = h.split('.').filter(|l| !l.is_empty()).collect();
    if labels.len() < 2 { return h; }
    let n = labels.len();
    let two = format!("{}.{}", labels[n - 2], labels[n - 1]);
    if TWO_PART.contains(&two.as_str()) && n >= 3 { labels[n - 3].to_string() } else { labels[n - 2].to_string() }
}

/// How many different sites are in a list of addresses.
pub fn distinct_sites(urls: &[&str]) -> usize {
    let mut k: Vec<String> = urls.iter().map(|u| site_key(u)).filter(|k| !k.is_empty()).collect();
    k.sort();
    k.dedup();
    k.len()
}

// ---------- B4: kind of site ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Government, central bank, university, international body.
    Official,
    /// The maker of the thing asked about, or the site of the thing asked about itself.
    Maker,
    /// A known marketplace or dealer list.
    Market,
    /// A known news site.
    News,
    /// An encyclopedia.
    Reference,
    /// Forums, social media, video, blogs, Q&A.
    Forum,
    Unknown,
}

impl Kind {
    pub fn code(self) -> &'static str {
        match self { Kind::Official => "official", Kind::Maker => "maker", Kind::Market => "market", Kind::News => "news", Kind::Reference => "reference", Kind::Forum => "forum", Kind::Unknown => "unknown" }
    }
    /// Base points (B4): maker/official 3, market/news/reference 2, unknown 1, forum 0.
    pub fn points(self) -> i32 {
        match self { Kind::Official | Kind::Maker => 3, Kind::Market | Kind::News | Kind::Reference => 2, Kind::Unknown => 1, Kind::Forum => 0 }
    }
}

const OFFICIAL: &[&str] = &["cbe", "nbe", "banquemisr", "capmas", "who", "worldbank", "imf", "un", "europa", "oecd", "iso", "osha", "hse", "ecb", "federalreserve", "eia", "iea", "eurostat"];
pub(crate) const MAKERS: &[&str] = &[
    "liebherr", "tadano", "manitowoc", "demag", "terex", "xcmg", "sany", "sanyglobal", "zoomlion", "kato", "kato-works", "hitachi", "kobelco", "grove",
    "palfinger", "hiab", "fassi", "potain", "linden-comansa", "comansa", "jlg", "genie", "manitou", "caterpillar", "cat", "komatsu", "volvoce", "scania",
    "mercedes-benz", "man", "iveco", "daf", "cummins", "deutz", "opel", "toyota", "hyundai", "kia", "nissan", "bmw", "volkswagen", "peugeot", "renault", "chevrolet", "ford",
    "asus", "lenovo", "dell", "hp", "microsoft", "apple", "samsung", "nvidia", "amd", "intel",
];
const MARKETS: &[&str] = &[
    "mascus", "machineryline", "truck1", "ritchiebros", "rbauction", "ironplanet", "equipmenttrader", "machinerytrader", "cranenetwork", "cranetrader",
    "mobilecranes", "cranemarket", "autoline", "agriaffaires", "olx", "dubizzle", "hatla2ee", "contactcars", "amazon", "noon", "jumia", "ebay", "alibaba",
    "autoscout24", "mobile", "cars", "carsforsale", "yallamotor", "opensooq", "btech", "2b",
];
const NEWS: &[&str] = &[
    "reuters", "apnews", "bbc", "aljazeera", "ahram", "youm7", "masrawy", "almasryalyoum", "shorouknews", "enterprise", "dailynewsegypt", "egypttoday",
    "cnbc", "bloomberg", "ft", "wsj", "nytimes", "theguardian", "khaleejtimes", "thenationalnews", "arabnews", "skynewsarabia", "alarabiya", "cnn", "forbes",
    "khl", "cranestodaymagazine", "cranesetc", "vertikal", "constructionequipment", "theconstructionindex",
];
const REFERENCE: &[&str] = &["wikipedia", "britannica", "wikidata"];
const FORUMS: &[&str] = &[
    "reddit", "quora", "facebook", "fb", "x", "twitter", "instagram", "tiktok", "youtube", "youtu", "pinterest", "linkedin", "medium", "blogspot",
    "wordpress", "tumblr", "t", "telegram", "whatsapp", "stackexchange", "answers", "fandom", "substack",
];

fn words_of(text: &str) -> Vec<String> {
    crate::jobs::clean(text).split(|c: char| !c.is_alphanumeric() && c != '-').filter(|w| w.len() >= 2).map(str::to_string).collect()
}

/// The kind of a site. `asked` is Ali's message: a site whose name is a word in it ("…on liebherr")
/// is that thing's own site.
pub fn kind_of(url: &str, asked: &str) -> Kind {
    let h = host(url);
    let key = site_key(url);
    let path = url.split("://").nth(1).unwrap_or(url).split_once('/').map(|x| x.1.to_lowercase()).unwrap_or_default();
    let labels: Vec<&str> = h.split('.').collect();
    let n = labels.len();
    let gov = |l: &str| matches!(l, "gov" | "mil" | "edu" | "ac" | "go" | "int" | "sci");
    if n >= 2 && (gov(labels[n - 1]) || gov(labels[n - 2])) { return Kind::Official; }
    if FORUMS.contains(&key.as_str()) { return Kind::Forum; }
    let sub = if n > 2 { labels[0] } else { "" };
    if matches!(sub, "forum" | "forums" | "community" | "answers" | "discuss" | "board" | "boards")
        || ["forum/", "forums/", "threads/", "showthread", "viewtopic", "community/", "topic/", "/t/"].iter().any(|p| path.starts_with(p) || path.contains(&format!("/{p}")))
    { return Kind::Forum; }
    if OFFICIAL.contains(&key.as_str()) { return Kind::Official; }
    if REFERENCE.contains(&key.as_str()) { return Kind::Reference; }
    if MAKERS.contains(&key.as_str()) { return Kind::Maker; }
    if MARKETS.contains(&key.as_str()) { return Kind::Market; }
    if NEWS.contains(&key.as_str()) { return Kind::News; }
    if key.chars().count() >= 3 && words_of(asked).contains(&key) { return Kind::Maker; }
    Kind::Unknown
}

// ---------- B3: the page's own date ----------

/// A day as (year, month, day).
pub type Day = (i32, u32, u32);

/// Days since 1970-01-01 (proleptic Gregorian).
pub fn days(d: Day) -> i64 {
    let (y, m, dd) = (d.0 as i64 - if d.1 <= 2 { 1 } else { 0 }, d.1 as i64, d.2 as i64);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + dd - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn month_len(y: i32, m: u32) -> u32 {
    match m { 1 | 3 | 5 | 7 | 8 | 10 | 12 => 31, 4 | 6 | 9 | 11 => 30, 2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29, 2 => 28, _ => 0 }
}

/// A real day between 1995 and `today` (one day ahead allowed for time zones).
pub fn valid(d: Day, today: Day) -> bool {
    d.0 >= 1995 && (1..=12).contains(&d.1) && d.2 >= 1 && d.2 <= month_len(d.0, d.1) && days(d) <= days(today) + 1
}

fn digit(c: char) -> Option<u32> {
    match c { '0'..='9' => Some(c as u32 - '0' as u32), '٠'..='٩' => Some(c as u32 - '٠' as u32), '۰'..='۹' => Some(c as u32 - '۰' as u32), _ => None }
}

/// "2024-03-05", "2024-03-05T10:00:00+02:00", "2024/03/05", "2024.03.05", "20240305" at the start of
/// a value (spaces allowed). Arabic digits read too.
pub fn parse_day(v: &str) -> Option<Day> {
    let ds: Vec<(usize, Option<u32>, char)> = v.trim().chars().enumerate().map(|(i, c)| (i, digit(c), c)).collect();
    let num = |a: usize, b: usize| -> Option<u32> { if b > ds.len() { return None; } ds[a..b].iter().try_fold(0u32, |acc, x| x.1.map(|d| acc * 10 + d)) };
    let y = num(0, 4)? as i32;
    let sep = ds.get(4).map(|x| x.2)?;
    let (m, d, end) = if matches!(sep, '-' | '/' | '.') {
        // month and day may be one or two digits
        let m_len = if ds.get(6).is_some_and(|x| x.1.is_some()) { 2 } else { 1 };
        let m = num(5, 5 + m_len)?;
        if ds.get(5 + m_len).map(|x| x.2) != Some(sep) { return None; }
        let ds_ = 6 + m_len;
        let d_len = if ds.get(ds_ + 1).is_some_and(|x| x.1.is_some()) { 2 } else { 1 };
        (m, num(ds_, ds_ + d_len)?, ds_ + d_len)
    } else if ds.len() >= 8 { (num(4, 6)?, num(6, 8)?, 8) } else { return None };
    if ds.get(end).is_some_and(|x| x.1.is_some()) { return None; }
    Some((y, m, d))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateFrom {
    /// The page's data says when it was published.
    Published,
    /// The page's data only says when it was last changed.
    Updated,
    /// A <time datetime> tag on the page.
    TimeTag,
    /// The date is in the page's address (…/2023/03/…).
    Address,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageDate { pub day: Day, pub from: DateFrom }

/// The value of `attr` in a tag's inside text ("<meta a=1 b='2'>" → a, b). Names are case-insensitive.
fn attr(tag: &str, name: &str) -> Option<String> {
    let low = tag.to_lowercase();
    let mut from = 0;
    while let Some(p) = low[from..].find(name) {
        let s = from + p;
        from = s + name.len();
        let before_ok = s == 0 || low.as_bytes()[s - 1].is_ascii_whitespace();
        let rest = low[from..].trim_start();
        if !before_ok || !rest.starts_with('=') { continue; }
        let off = tag.len() - low[from..].len() + (low[from..].len() - rest.len()) + 1;
        let v = tag[off..].trim_start();
        let q = v.chars().next()?;
        return Some(if q == '"' || q == '\'' { v[1..].split(q).next().unwrap_or("").to_string() } else { v.split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or("").to_string() });
    }
    None
}

/// The opening tags named `name` in html: their inside text.
fn tags<'a>(html: &'a str, low: &'a str, name: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let pat = format!("<{name}");
    let mut from = 0;
    while let Some(p) = low[from..].find(&pat) {
        let s = from + p + pat.len();
        let Some(e) = low[s..].find('>') else { break };
        if low[s..].starts_with(|c: char| c.is_whitespace() || c == '/' || c == '>') { out.push(&html[s..s + e]); }
        from = s + e;
    }
    out
}

const PUB_NAMES: &[&str] = &["article:published_time", "datepublished", "date", "pubdate", "publishdate", "publish-date", "publish_date", "dc.date", "dc.date.issued", "dcterms.created", "sailthru.date", "parsely-pub-date", "og:published_time", "citation_publication_date"];
const UPD_NAMES: &[&str] = &["article:modified_time", "datemodified", "og:updated_time", "last-modified", "dcterms.modified", "lastmod"];

/// The date the page gives for itself. Order: published (meta / JSON-LD), then <time datetime>, then
/// updated, then the address. Dates in the running text are never used: a page about 2019 written in
/// 2026 would look old. Invalid or future dates are skipped. None = "date unknown".
pub fn page_date(html: &str, url: &str, today: Day) -> Option<PageDate> {
    let low = html.to_lowercase();
    let mut published = None;
    let mut updated = None;
    for t in tags(html, &low, "meta") {
        let key = attr(t, "property").or_else(|| attr(t, "name")).or_else(|| attr(t, "itemprop")).or_else(|| attr(t, "http-equiv")).unwrap_or_default().to_lowercase();
        let Some(v) = attr(t, "content") else { continue };
        let Some(d) = parse_day(&v).filter(|d| valid(*d, today)) else { continue };
        if PUB_NAMES.contains(&key.trim()) && published.is_none() { published = Some(d); }
        if UPD_NAMES.contains(&key.trim()) && updated.is_none() { updated = Some(d); }
    }
    // JSON-LD and other inline data: "datePublished": "2024-03-05…"
    for (name, slot) in [("\"datepublished\"", &mut published), ("\"datemodified\"", &mut updated)] {
        if slot.is_some() { continue; }
        let mut from = 0;
        while let Some(p) = low[from..].find(name) {
            let s = from + p + name.len();
            from = s;
            let rest = html[s..].trim_start();
            let Some(rest) = rest.strip_prefix(':') else { continue };
            let rest = rest.trim_start();
            let Some(rest) = rest.strip_prefix('"') else { continue };
            if let Some(d) = parse_day(rest.split('"').next().unwrap_or("")).filter(|d| valid(*d, today)) { *slot = Some(d); break; }
        }
    }
    if let Some(d) = published { return Some(PageDate { day: d, from: DateFrom::Published }); }
    for t in tags(html, &low, "time") {
        if let Some(d) = attr(t, "datetime").and_then(|v| parse_day(&v)).filter(|d| valid(*d, today)) { return Some(PageDate { day: d, from: DateFrom::TimeTag }); }
    }
    if let Some(d) = updated { return Some(PageDate { day: d, from: DateFrom::Updated }); }
    url_date(url, today).map(|d| PageDate { day: d, from: DateFrom::Address })
}

/// A date in the address path: /2023/03/05/, /2023/03/, /2023-03-05-title. Year-only is not enough.
pub fn url_date(url: &str, today: Day) -> Option<Day> {
    let path = url.split("://").nth(1).unwrap_or(url).split_once('/').map(|x| x.1).unwrap_or("");
    let path = path.split(['?', '#']).next().unwrap_or("");
    let parts: Vec<&str> = path.split('/').collect();
    let is_n = |s: &str, l: usize| s.len() == l && s.bytes().all(|b| b.is_ascii_digit());
    for i in 0..parts.len() {
        if is_n(parts[i], 4) && i + 1 < parts.len() && (is_n(parts[i + 1], 2) || is_n(parts[i + 1], 1)) {
            let y: i32 = parts[i].parse().ok()?;
            let m: u32 = parts[i + 1].parse().ok()?;
            let d: u32 = parts.get(i + 2).filter(|p| is_n(p, 2) || is_n(p, 1)).and_then(|p| p.parse().ok()).unwrap_or(1);
            if valid((y, m, d), today) { return Some((y, m, d)); }
        }
        if let Some(d) = parse_day(parts[i]).filter(|d| valid(*d, today)) {
            let raw = parts[i];
            if raw.len() >= 10 && matches!(raw.as_bytes()[4], b'-' | b'.' | b'_') { return Some(d); }
        }
    }
    None
}

/// A page is "old" for a price, a rate or news after this many days (B3: 6 months).
pub const OLD_DAYS: i64 = 183;

/// Old for a question that depends on time.
pub fn is_old(d: Day, today: Day) -> bool { days(today) - days(d) > OLD_DAYS }

const TIME_WORDS: &[&str] = &[
    "price", "prices", "cost", "costs", "rate", "rates", "exchange", "news", "latest", "today", "now", "current", "currently", "this week", "this month",
    "this year", "new", "newest", "recent", "recently", "update", "updated", "release", "released", "stock", "available", "availability", "salary", "salaries",
    "سعر", "اسعار", "بكام", "بكم", "كام", "تكلفه", "تكلفة", "صرف", "الدولار", "اليورو", "اخبار", "خبر", "النهارده", "النهاردة", "اليوم", "دلوقتي", "حاليا",
    "الحالي", "احدث", "جديد", "الجديد", "متاح", "مرتب", "مرتبات", "رواتب",
];

/// Does the answer depend on time (prices, rates, news, "latest")? Code words, Arabic and English.
pub fn time_sensitive(text: &str) -> bool {
    let n = crate::jobs::clean(text);
    let w: Vec<&str> = n.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let joined = format!(" {} ", w.join(" "));
    TIME_WORDS.iter().any(|t| {
        let t = crate::jobs::clean(t);
        if t.contains(' ') { joined.contains(&format!(" {t} ")) }
        else { w.iter().any(|x| *x == t || (t.chars().count() >= 3 && !t.is_ascii() && (x.strip_prefix("ال").is_some_and(|y| y == t) || x.strip_prefix("و").is_some_and(|y| y == t || y.strip_prefix("ال") == Some(t.as_str()))))) }
    })
}

// ---------- B4: reliability ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level { Low, Medium, High }

impl Level {
    pub fn code(self) -> &'static str { match self { Level::Low => "low", Level::Medium => "medium", Level::High => "high" } }
    pub fn of(points: i32) -> Level { if points >= 3 { Level::High } else if points == 2 { Level::Medium } else { Level::Low } }
}

/// One source's reliability, with the reasons shown behind "Why?".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trust {
    pub kind: Kind,
    pub date: Option<PageDate>,
    /// Old for this question (time-sensitive and older than 6 months).
    pub old: bool,
    pub points: i32,
    pub level: Level,
    /// Reason codes: "kind:maker", "date:2024-03-05", "date:unknown", "old", "agree:2".
    pub why: Vec<String>,
}

/// A source's reliability before agreement is counted: kind points, minus one when the answer
/// depends on time and the page is old.
pub fn trust(url: &str, date: Option<PageDate>, asked: &str, today: Day) -> Trust {
    let kind = kind_of(url, asked);
    let ts = time_sensitive(asked);
    let old = ts && date.is_some_and(|d| is_old(d.day, today));
    let points = kind.points() - i32::from(old);
    let mut why = vec![format!("kind:{}", kind.code())];
    match date { Some(d) => why.push(format!("date:{:04}-{:02}-{:02}", d.day.0, d.day.1, d.day.2)), None => why.push("date:unknown".into()) }
    if old { why.push("old".into()); }
    Trust { kind, date, old, points, level: Level::of(points), why }
}

/// One value the sources give for the same thing, with the sources that give it: (site key, points).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim { pub value: String, pub sources: Vec<(usize, String, i32)> }

/// A claim's points: its best source, plus one when two or more different sites give it.
pub fn claim_points(c: &Claim) -> i32 {
    let best = c.sources.iter().map(|s| s.2).max().unwrap_or(0);
    let mut sites: Vec<&str> = c.sources.iter().map(|s| s.1.as_str()).collect();
    sites.sort();
    sites.dedup();
    best + i32::from(sites.len() >= 2)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    /// Only one value was found.
    Single(usize),
    /// This value is more reliable; the others are shown small, "less reliable".
    Winner { best: usize, others: Vec<usize> },
    /// Two or more values, all highly reliable: shown side by side (Ali: "only if sure of both").
    Both(Vec<usize>),
    /// Values disagree and none is clearly more reliable: they go under "Not sure".
    Unsure(Vec<usize>),
}

/// Which value to give when sources disagree (B4). Indexes into `claims`.
pub fn prefer(claims: &[Claim]) -> Pick {
    if claims.len() <= 1 { return Pick::Single(0); }
    let mut order: Vec<(usize, i32)> = claims.iter().enumerate().map(|(i, c)| (i, claim_points(c))).collect();
    order.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let high: Vec<usize> = order.iter().filter(|o| Level::of(o.1) == Level::High).map(|o| o.0).collect();
    if high.len() >= 2 { return Pick::Both(high); }
    if order[0].1 > order[1].1 { return Pick::Winner { best: order[0].0, others: order[1..].iter().map(|o| o.0).collect() }; }
    let top = order[0].1;
    Pick::Unsure(order.iter().filter(|o| o.1 == top).map(|o| o.0).collect())
}

// ---------- B2 + B5: what the answer says, checked ----------

/// How many different sites hold a number (B2): "✓✓" when 2 or more.
pub fn sites_for(found_in: &[usize], urls: &[(usize, String)]) -> usize {
    let u: Vec<&str> = found_in.iter().filter_map(|n| urls.iter().find(|x| x.0 == *n).map(|x| x.1.as_str())).collect();
    distinct_sites(&u)
}

/// The sentences of an answer. A full stop between digits (3.5) or after a single capital
/// (initials) doesn't end a sentence; line breaks always do.
pub fn sentences(text: &str) -> Vec<String> {
    let ch: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut pending = false;
    for i in 0..ch.len() {
        let c = ch[i];
        cur.push(c);
        let end = match c {
            '\n' => true,
            '!' | '?' | '؟' | '۔' => true,
            '.' => {
                let prev = if i > 0 { ch[i - 1] } else { ' ' };
                let next = ch.get(i + 1).copied().unwrap_or(' ');
                !(prev.is_ascii_digit() && next.is_ascii_digit()) && !(digit(prev).is_some() && digit(next).is_some()) && next.is_whitespace()
                    && !(prev.is_uppercase() && (i < 2 || !ch[i - 2].is_alphabetic()))
            }
            _ => false,
        };
        // citations right after the full stop belong to this sentence: "… €410,000. [1][2]"
        let next_cite = || ch[i + 1..].iter().find(|c| **c != ' ') == Some(&'[');
        if end && c != '\n' && next_cite() { pending = true; continue; }
        let end = end || (pending && c == ']' && !next_cite());
        if end {
            pending = false;
            let t = cur.trim().to_string();
            if !t.is_empty() { out.push(t); }
            cur.clear();
        }
    }
    let t = cur.trim().to_string();
    if !t.is_empty() { out.push(t); }
    out
}

/// The [n] marks in a sentence ([1], [1][2], [1, 2], [١]).
pub fn cites(s: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let ch: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < ch.len() {
        if ch[i] == '[' {
            let mut j = i + 1;
            let mut ok = true;
            let mut nums = Vec::new();
            let mut cur: Option<usize> = None;
            while j < ch.len() && ch[j] != ']' {
                if let Some(d) = digit(ch[j]) { cur = Some(cur.unwrap_or(0) * 10 + d as usize); }
                else if matches!(ch[j], ',' | '،' | ' ') { if let Some(c) = cur.take() { nums.push(c); } }
                else { ok = false; break; }
                j += 1;
            }
            if ok && j < ch.len() {
                if let Some(c) = cur { nums.push(c); }
                for n in nums { if !out.contains(&n) { out.push(n); } }
            }
            i = j.max(i + 1);
        } else { i += 1; }
    }
    out
}

const CITE_STOP: &[&str] = &[
    "this", "that", "with", "from", "have", "been", "were", "which", "their", "there", "about", "also", "more", "most", "than", "then", "they", "them",
    "will", "would", "could", "should", "into", "over", "only", "some", "such", "each", "other", "these", "those", "when", "where", "while", "what",
    "your", "very", "much", "many", "between", "around", "about", "usually", "mostly", "says", "said", "according", "source", "sources", "site", "page",
    "ده", "دي", "دا", "اللي", "الي", "كمان", "بين", "حوالي", "غالبا", "بيقول", "حسب", "المصدر", "الموقع", "الصفحه", "هذا", "هذه", "التي", "الذي", "على", "علي",
    "لكن", "بس", "كده", "عشان", "لان", "لأن", "مش", "فيه", "فيها", "عن", "من", "في", "مع", "او", "أو", "كل", "بعد", "قبل",
];

fn content_words(s: &str) -> Vec<String> {
    let mut w: Vec<String> = words_of(s).into_iter()
        .filter(|w| w.chars().count() >= 4 && !w.chars().all(|c| digit(c).is_some()) && !CITE_STOP.contains(&w.as_str()))
        .collect();
    w.sort();
    w.dedup();
    w
}

/// A word and its forms without Arabic joined small words in front (و ب ف ل ك ال وال بال فال لل).
fn forms(w: &str) -> Vec<String> {
    let mut out = vec![w.to_string()];
    for p in ["وال", "بال", "فال", "كال", "لل", "ال", "و", "ب", "ف", "ل", "ك"] {
        if let Some(r) = w.strip_prefix(p) {
            if r.chars().count() >= 3 { out.push(r.to_string()); if let Some(r2) = r.strip_prefix("ال") { if r2.chars().count() >= 3 { out.push(r2.to_string()); } } }
        }
    }
    out
}

fn latin(s: &str) -> bool { s.chars().any(|c| c.is_ascii_alphabetic()) }
fn mostly_arabic(s: &str) -> bool {
    let a = s.chars().filter(|c| ('\u{0600}'..='\u{06FF}').contains(c)).count();
    let l = s.chars().filter(|c| c.is_ascii_alphabetic()).count();
    a > l
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CiteState {
    /// The numbers and the main words are in the cited page(s).
    Ok,
    /// Cites a source number that doesn't exist.
    UnknownSource,
    /// A number in the sentence is in none of the cited pages.
    NumberMissing(String),
    /// Too few of the sentence's main words are in the cited pages.
    WordsMissing,
    /// Another language than the page and nothing exact to compare (no numbers, no names): not
    /// counted as checked, and not shown as wrong.
    Unchecked,
    /// C2: the number is in the page, but next to another model of the same family
    /// (number as written, that model: "100", "LTM1100-5.2").
    OtherThing(String, String),
    /// C3: the page says "up to / about / from" this number; the sentence dropped it.
    QualifierDropped(String, crate::crosscheck::Qual),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiteCheck { pub sentence: String, pub cited: Vec<usize>, pub state: CiteState }

/// Share of main words that must be found in the cited pages (same language).
pub const WORD_SHARE: f64 = 0.5;

/// B5: each sentence that cites [n], checked against the text of page n. `own` = what Ali wrote and
/// today's date (numbers from there are known, not facts from a page).
pub fn check_cites(answer: &str, sources: &[(usize, String)], own: &[&str]) -> Vec<CiteCheck> {
    let own_nums: Vec<String> = own.iter().flat_map(|t| numbers(t)).map(|n| n.plain).collect();
    let mut out = Vec::new();
    for s in sentences(answer) {
        let cited = cites(&s);
        if cited.is_empty() || is_label(&s) { continue; }
        if cited.iter().any(|n| !sources.iter().any(|x| x.0 == *n)) { out.push(CiteCheck { sentence: s, cited, state: CiteState::UnknownSource }); continue; }
        let texts: Vec<&str> = cited.iter().filter_map(|n| sources.iter().find(|x| x.0 == *n).map(|x| x.1.as_str())).collect();
        let src_nums: Vec<String> = texts.iter().flat_map(|t| numbers(t)).map(|n| n.plain).collect();
        let mut state = CiteState::Ok;
        let nums = numbers(&s);
        for n in &nums {
            if !src_nums.contains(&n.plain) && !own_nums.contains(&n.plain) { state = CiteState::NumberMissing(n.shown.clone()); break; }
        }
        // C2 + C3 (Claude's own checks): the right model, and "up to / about / from" kept
        if state == CiteState::Ok {
            let question = own.first().copied().unwrap_or("");
            if let Some((n, m)) = crate::crosscheck::other_thing(&s, question, &texts) { state = CiteState::OtherThing(n, m); }
            else if let Some((n, q)) = crate::crosscheck::dropped_qualifier(&s, &texts) { state = CiteState::QualifierDropped(n, q); }
        }
        if state == CiteState::Ok {
            let joined = crate::jobs::clean(&texts.join("\n"));
            let src_words: std::collections::HashSet<&str> = joined.split(|c: char| !c.is_alphanumeric() && c != '-').filter(|w| !w.is_empty()).collect();
            let src_arabic = mostly_arabic(&joined);
            let same_lang = mostly_arabic(&s) == src_arabic;
            // across languages only names in Latin letters can be compared exactly
            let words: Vec<String> = content_words(&s).into_iter().filter(|w| same_lang || (latin(w) && !src_arabic)).collect();
            if words.is_empty() {
                if nums.is_empty() && !same_lang { state = CiteState::Unchecked; }
            } else {
                let found = words.iter().filter(|w| forms(w).iter().any(|f| src_words.contains(f.as_str()) || (f.chars().count() >= 4 && joined.contains(f.as_str())))).count();
                if (found as f64) < (words.len() as f64 * WORD_SHARE).ceil() { state = CiteState::WordsMissing; }
            }
        }
        out.push(CiteCheck { sentence: s, cited, state });
    }
    out
}

/// A heading line ("## Prices [2]", "**The context [3]**", "**Sources [1]:**") is a label, not a fact, so its words
/// are not checked against the page (Ali's gold answer 2026-12-10 was warned "[3] doesn't say this" for "The context").
/// Only short lines (≤ 6 words) with no numbers count; a bold line with a number or a long one is still a claim.
pub fn is_label(sentence: &str) -> bool {
    let mut t: String = sentence.trim().trim_start_matches(|c: char| c == '\u{200F}' || c == '\u{200E}' || c == '\u{061C}').to_string();
    // drop the [n] marks
    while let Some(a) = t.find('[') { match t[a..].find(']') { Some(b) if t[a + 1..a + b].chars().all(|c| digit(c).is_some() || matches!(c, ',' | '،' | ' ')) => t.replace_range(a..a + b + 1, ""), _ => break } }
    let t = t.trim().trim_end_matches([':', '：']).trim();
    let heading = t.starts_with('#');
    let bold = (t.starts_with("**") && t.ends_with("**") && t.len() > 4) || (t.starts_with("__") && t.ends_with("__") && t.len() > 4);
    let bold_colon = t.starts_with("**") && t.ends_with(":**");
    if !(heading || bold || bold_colon) { return false; }
    let inner = t.trim_start_matches('#').trim_matches(|c: char| c == '*' || c == '_' || c == ':' || c.is_whitespace());
    // inside, no other bold run may close and reopen ("**A** is **B**" is a sentence, not a heading)
    if inner.contains("**") { return false; }
    numbers(inner).is_empty() && !inner.chars().any(|c| digit(c).is_some()) && words_of(inner).len() <= 6 && !inner.is_empty()
}

/// The plain form of a number (re-exported for callers that compare claims).
pub fn same_number(a: &str, b: &str) -> bool { plain(a) == plain(b) }
