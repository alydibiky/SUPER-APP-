//! Free web search with no key (Ali's OK S2, 2026-12-04).
//!
//! Order: known sources first (they give exact numbers fast), then a general search:
//! - weather → Open-Meteo (free, no key; data CC-BY 4.0, "Weather data by Open-Meteo.com");
//! - currency rates → open.er-api.com (ExchangeRate-API's free open access, no key, daily; credit shown);
//! - facts → Wikipedia's search (Arabic or English);
//! - anything → DuckDuckGo's plain results page (html.duckduckgo.com, one request per question Ali
//!   asked for; never repeated in a loop). If it shows its "are you a robot?" page, we stop and say
//!   "blocked" instead of retrying, and Wikipedia is tried instead.
//!
//! Every parser here is pure (text in → results out) and tested with 10,000 generated pages. Only
//! `RealWeb::get` touches the network, and it sends nothing but the address (no cookies, no login).

use crate::websearch::{encode, page_text, text_of, Hit, SearchError, PAGE_BYTES, PAGE_CHARS};
use std::io::Read;

/// Results kept from one search; pages read fully in one round of deep research.
pub const RESULTS: usize = 8;
pub const DEEP_PAGES: usize = 8;

/// One answer from a web address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Got {
    pub status: u16,
    pub content_type: String,
    pub body: String,
}

/// The only part that goes online. Tests use a fake that answers from a list, so no test goes online.
pub trait Web: Send + Sync {
    fn get(&self, url: &str) -> Result<Got, String>;
}

/// The real one: 12 s per address, at most 2 MB read, no cookies kept between requests.
pub struct RealWeb;
impl Web for RealWeb {
    fn get(&self, url: &str) -> Result<Got, String> {
        let resp = crate::websearch::agent(12).get(url).header("Accept", "text/html,application/json;q=0.9,*/*;q=0.5").call().map_err(|e| e.to_string())?;
        let status = resp.status().as_u16();
        let content_type = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_ascii_lowercase();
        let mut bytes = Vec::new();
        resp.into_body().into_reader().take(PAGE_BYTES).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        Ok(Got { status, content_type, body: String::from_utf8_lossy(&bytes).into_owned() })
    }
}

// ---------- small helpers ----------

/// "%D8%B3+x" → "س x" (UTF-8). `+` is a space in a query.
pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() && b[i + 1].is_ascii_hexdigit() && b[i + 2].is_ascii_hexdigit() => {
                out.push(u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap(), 16).unwrap());
                i += 3;
            }
            b'+' => { out.push(b' '); i += 1; }
            c => { out.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The attributes of one tag's inside (`a class="x" href='y' data-z=1`), names lower-cased,
/// values with entities decoded.
pub fn attrs(inner: &str) -> Vec<(String, String)> {
    let ch: Vec<char> = inner.chars().collect();
    let mut i = ch.iter().position(|c| c.is_whitespace()).unwrap_or(ch.len()); // skip the tag name
    let mut out = Vec::new();
    while i < ch.len() {
        while i < ch.len() && (ch[i].is_whitespace() || ch[i] == '/') { i += 1; }
        let s = i;
        while i < ch.len() && !ch[i].is_whitespace() && ch[i] != '=' && ch[i] != '/' { i += 1; }
        let name: String = ch[s..i].iter().collect::<String>().to_ascii_lowercase();
        while i < ch.len() && ch[i].is_whitespace() { i += 1; }
        let mut value = String::new();
        if i < ch.len() && ch[i] == '=' {
            i += 1;
            while i < ch.len() && ch[i].is_whitespace() { i += 1; }
            if i < ch.len() && (ch[i] == '"' || ch[i] == '\'') {
                let q = ch[i];
                i += 1;
                let s = i;
                while i < ch.len() && ch[i] != q { i += 1; }
                value = ch[s..i].iter().collect();
                i += 1;
            } else {
                let s = i;
                while i < ch.len() && !ch[i].is_whitespace() { i += 1; }
                value = ch[s..i].iter().collect();
            }
        }
        if !name.is_empty() { out.push((name, decode_entities(&value))); }
    }
    out
}

/// Entities in an attribute value (`&amp;` → `&`), nothing else changed.
fn decode_entities(v: &str) -> String {
    if !v.contains('&') { return v.to_string(); }
    let mut out = String::new();
    let mut rest = v;
    while let Some(p) = rest.find('&') {
        out.push_str(&rest[..p]);
        let after = &rest[p..];
        match after.find(';').filter(|&s| s <= 10) {
            Some(s) => {
                let t = text_of(&after[..=s]);
                if t.chars().count() == 1 { out.push_str(&t); } else { out.push_str(&after[..=s]); }
                rest = &after[s + 1..];
            }
            None => { out.push('&'); rest = &after[1..]; }
        }
    }
    out.push_str(rest);
    out
}

/// Titles and summaries are one line on screen: line breaks inside them become spaces
/// (found by the generator: a title written over two lines showed a broken line).
pub fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn class_has(a: &[(String, String)], want: &[&str]) -> bool {
    a.iter().any(|(n, v)| n == "class" && v.split_whitespace().any(|c| want.contains(&c)))
}

fn attr<'a>(a: &'a [(String, String)], name: &str) -> Option<&'a str> {
    a.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
}

/// A real web address from a result link: DuckDuckGo's own redirect (`//duckduckgo.com/l/?uddg=…`)
/// is opened up to the page it points to; ads (`/y.js`) and anything not http(s) are dropped.
pub fn result_url(href: &str) -> Option<String> {
    let h = href.trim();
    let h = if h.starts_with("//") { format!("https:{h}") } else if h.starts_with("/l/?") { format!("https://duckduckgo.com{h}") } else { h.to_string() };
    let lower = h.to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) { return None; }
    let host = lower.split("://").nth(1).unwrap_or("").split(['/', '?', '#']).next().unwrap_or("");
    if host == "duckduckgo.com" || host.ends_with(".duckduckgo.com") {
        if lower.contains("/y.js") { return None; } // an ad
        let q = h.split_once('?').map(|(_, q)| q).unwrap_or("");
        let target = q.split('&').find_map(|kv| kv.strip_prefix("uddg="))?;
        let t = percent_decode(target);
        let tl = t.to_ascii_lowercase();
        return (tl.starts_with("https://") || tl.starts_with("http://")).then_some(t);
    }
    Some(h)
}

// ---------- DuckDuckGo (plain HTML results, no key) ----------

/// The results page address. `arabic`: Arabic-region results first.
pub fn ddg_url(query: &str, arabic: bool) -> String {
    let q: String = query.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(400).collect();
    format!("https://html.duckduckgo.com/html/?q={}&kl={}", encode(&q), if arabic { "xa-ar" } else { "wt-wt" })
}

/// "Are you a robot?" pages. Never retried in a loop: we say "blocked" and move on.
pub fn is_blocked(html: &str) -> bool {
    let l = html.to_ascii_lowercase();
    ["anomaly-modal", "anomaly.js", "challenge-form", "bots use duckduckgo too", "please complete the following challenge", "unusual traffic"].iter().any(|m| l.contains(m))
}

/// The results from DuckDuckGo's HTML page (also its "lite" page): title link `result__a` /
/// `result-link`, summary `result__snippet` / `result-snippet`. Ads (`result--ad`, `/y.js`) are
/// skipped; DuckDuckGo's redirect links are opened up; the same page is kept once.
pub fn parse_ddg(html: &str) -> Result<Vec<Hit>, SearchError> {
    if is_blocked(html) { return Err(SearchError::Blocked); }
    let mut hits: Vec<Hit> = Vec::new();
    let mut in_ad = false;
    let mut last_ok = false; // the last title link was kept (so its snippet belongs to it)
    let mut pos = 0;
    while let Some(p) = html[pos..].find('<') {
        let s = pos + p;
        let Some(e) = html[s..].find('>').map(|e| s + e) else { break };
        let inner = &html[s + 1..e];
        pos = e + 1;
        if inner.starts_with('/') || inner.starts_with('!') { continue; }
        let name: String = inner.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
        if name.is_empty() { continue; }
        // Code and styles are skipped whole: a result-looking link inside a script is not a result
        // (found by the generator: a fake link in a script string was shown as a search result).
        if matches!(name.as_str(), "script" | "style" | "noscript" | "template" | "textarea") {
            let close = format!("</{name}");
            pos = html[pos..].to_ascii_lowercase().find(&close).map_or(html.len(), |c| pos + c);
            continue;
        }
        let a = attrs(inner);
        // A result's outer box says whether it is an ad.
        if a.iter().any(|(n, v)| n == "class" && v.split_whitespace().any(|c| c == "result" || c.starts_with("result--") || c == "web-result")) && !class_has(&a, &["result__a", "result__snippet"]) {
            in_ad = class_has(&a, &["result--ad", "result--ad--small"]);
        }
        let title_link = name == "a" && class_has(&a, &["result__a", "result-link"]);
        let snippet = class_has(&a, &["result__snippet", "result-snippet"]);
        if !title_link && !snippet { continue; }
        // the element's own text, up to its closing tag
        let close = format!("</{name}");
        let end = html[pos..].to_ascii_lowercase().find(&close).map(|c| pos + c).unwrap_or(html.len());
        let text = one_line(&text_of(&html[pos..end]));
        if title_link {
            last_ok = false;
            if in_ad || attr(&a, "data-ad").is_some() { continue; }
            let Some(url) = attr(&a, "href").and_then(result_url) else { continue };
            if hits.iter().any(|h| h.url == url) || hits.len() >= RESULTS { continue; }
            hits.push(Hit { title: if text.is_empty() { url.clone() } else { text }, url, snippet: String::new() });
            last_ok = true;
        } else if last_ok {
            if let Some(h) = hits.last_mut() { if h.snippet.is_empty() { h.snippet = text; } }
        }
    }
    Ok(hits)
}

// ---------- Wikipedia (search API, no key) ----------

pub fn wiki_url(query: &str, lang: &str) -> String {
    let q: String = query.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect();
    format!("https://{lang}.wikipedia.org/w/api.php?action=query&list=search&srsearch={}&srlimit=5&format=json&utf8=1", encode(&q))
}

/// The article address for a title ("Liebherr LTM 1100" → …/wiki/Liebherr_LTM_1100).
pub fn wiki_page(title: &str, lang: &str) -> String {
    format!("https://{lang}.wikipedia.org/wiki/{}", encode(&title.trim().replace(' ', "_")).replace("%28", "(").replace("%29", ")").replace("%2C", ","))
}

pub fn parse_wiki(body: &str, lang: &str) -> Result<Vec<Hit>, SearchError> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| SearchError::Service(e.to_string()))?;
    let list = v.pointer("/query/search").and_then(|s| s.as_array()).ok_or_else(|| SearchError::Service("no results list".into()))?;
    let mut hits: Vec<Hit> = Vec::new();
    for r in list {
        let title = r.get("title").and_then(|t| t.as_str()).unwrap_or("").trim();
        if title.is_empty() { continue; }
        let url = wiki_page(title, lang);
        if hits.iter().any(|h| h.url == url) { continue; }
        hits.push(Hit { title: format!("{title} — Wikipedia"), url, snippet: one_line(&text_of(r.get("snippet").and_then(|t| t.as_str()).unwrap_or(""))) });
    }
    Ok(hits)
}

// ---------- weather: Open-Meteo (no key) ----------

#[derive(Clone, Debug, PartialEq)]
pub struct Place { pub name: String, pub country: String, pub lat: f64, pub lon: f64 }

pub fn geo_url(place: &str, arabic: bool) -> String {
    let p: String = place.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(100).collect();
    format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language={}&format=json", encode(&p), if arabic { "ar" } else { "en" })
}

pub fn parse_geo(body: &str) -> Option<Place> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let r = v.pointer("/results/0")?;
    let lat = r.get("latitude")?.as_f64()?;
    let lon = r.get("longitude")?.as_f64()?;
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) { return None; }
    Some(Place { name: r.get("name")?.as_str()?.to_string(), country: r.get("country").and_then(|c| c.as_str()).unwrap_or("").to_string(), lat, lon })
}

pub fn forecast_url(lat: f64, lon: f64) -> String {
    format!("https://api.open-meteo.com/v1/forecast?latitude={lat:.4}&longitude={lon:.4}&current=temperature_2m,relative_humidity_2m,wind_speed_10m,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max&timezone=auto&forecast_days=3")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Day { pub date: String, pub max: String, pub min: String, pub rain: String, pub sky: String }

#[derive(Clone, Debug, PartialEq)]
pub struct Weather { pub time: String, pub temp: String, pub humidity: String, pub wind: String, pub sky: String, pub days: Vec<Day> }

/// WMO weather codes in words (Open-Meteo's own table).
pub fn sky(code: i64) -> &'static str {
    match code {
        0 => "clear sky", 1 => "mainly clear", 2 => "partly cloudy", 3 => "overcast", 45 | 48 => "fog",
        51 | 53 | 55 => "drizzle", 56 | 57 => "freezing drizzle", 61 => "light rain", 63 => "rain", 65 => "heavy rain",
        66 | 67 => "freezing rain", 71 | 73 | 75 | 77 => "snow", 80 | 81 => "rain showers", 82 => "violent rain showers",
        85 | 86 => "snow showers", 95 => "thunderstorm", 96 | 99 => "thunderstorm with hail", _ => "unknown",
    }
}

/// A number exactly as the service wrote it (no rounding by us).
fn num(v: Option<&serde_json::Value>) -> Option<String> {
    v.filter(|x| x.is_number()).map(|x| x.to_string())
}

pub fn parse_forecast(body: &str) -> Option<Weather> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let c = v.get("current")?;
    let d = v.get("daily")?;
    let col = |k: &str| d.get(k).and_then(|x| x.as_array()).cloned().unwrap_or_default();
    let (dates, maxs, mins, rains, codes) = (col("time"), col("temperature_2m_max"), col("temperature_2m_min"), col("precipitation_probability_max"), col("weather_code"));
    let days = dates.iter().enumerate().filter_map(|(i, t)| Some(Day {
        date: t.as_str()?.to_string(),
        max: num(maxs.get(i))?, min: num(mins.get(i))?,
        rain: num(rains.get(i)).unwrap_or_else(|| "?".into()),
        sky: sky(codes.get(i).and_then(|x| x.as_i64()).unwrap_or(-1)).into(),
    })).collect();
    Some(Weather {
        time: c.get("time")?.as_str()?.to_string(),
        temp: num(c.get("temperature_2m"))?,
        humidity: num(c.get("relative_humidity_2m")).unwrap_or_else(|| "?".into()),
        wind: num(c.get("wind_speed_10m")).unwrap_or_else(|| "?".into()),
        sky: sky(c.get("weather_code").and_then(|x| x.as_i64()).unwrap_or(-1)).into(),
        days,
    })
}

/// The weather as source text the model reads (and the number check compares against).
pub fn weather_text(p: &Place, w: &Weather) -> String {
    let mut s = format!("Weather for {}{} (Open-Meteo, local time {}): now {} °C, {}, humidity {} %, wind {} km/h.",
        p.name, if p.country.is_empty() { String::new() } else { format!(", {}", p.country) }, w.time, w.temp, w.sky, w.humidity, w.wind);
    for d in &w.days { s.push_str(&format!("\n{}: {}, max {} °C, min {} °C, chance of rain {} %.", d.date, d.sky, d.max, d.min, d.rain)); }
    s
}

// ---------- currency rates: open.er-api.com (no key, updated daily) ----------

/// Three-letter codes the app knows; anything else is refused (the model can't send odd words here).
pub const CURRENCIES: &[&str] = &["USD", "EUR", "EGP", "SAR", "AED", "GBP", "KWD", "QAR", "OMR", "BHD", "JOD", "CNY", "TRY", "JPY", "CHF", "CAD", "AUD", "INR", "RUB"];

pub fn rate_url(from: &str) -> Option<String> {
    let f = from.trim().to_ascii_uppercase();
    CURRENCIES.contains(&f.as_str()).then(|| format!("https://open.er-api.com/v6/latest/{f}"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rate { pub from: String, pub to: String, pub value: String, pub updated: String }

pub fn parse_rate(body: &str, from: &str, to: &str) -> Option<Rate> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    if v.get("result")?.as_str()? != "success" { return None; }
    let (f, t) = (from.trim().to_ascii_uppercase(), to.trim().to_ascii_uppercase());
    if v.get("base_code")?.as_str()? != f { return None; }
    let value = num(v.pointer(&format!("/rates/{t}")))?;
    Some(Rate { from: f, to: t, value, updated: v.get("time_last_update_utc").and_then(|x| x.as_str()).unwrap_or("").to_string() })
}

pub fn rate_text(r: &Rate) -> String {
    format!("Exchange rate (open.er-api.com, mid-market average, updated {}): 1 {} = {} {}. Banks in Egypt buy and sell a little below and above this.", r.updated, r.from, r.value, r.to)
}

// ---------- the moves (each one web request, through `Web`) ----------

/// Search: DuckDuckGo first; if it is blocked, broken or finds nothing, Wikipedia in the same language,
/// then English Wikipedia. Returns the results and which service gave them: "duckduckgo",
/// "wikipedia", or "wikipedia:blocked" (DuckDuckGo refused, so the screen can say so).
pub fn search(web: &dyn Web, query: &str, arabic: bool) -> Result<(Vec<Hit>, &'static str), SearchError> {
    let first = match web.get(&ddg_url(query, arabic)) {
        Err(e) => Err(SearchError::Offline(e)),
        Ok(g) if g.status == 200 || is_blocked(&g.body) => parse_ddg(&g.body),
        Ok(g) if g.status == 403 || g.status == 429 || g.status == 202 => Err(SearchError::Blocked),
        Ok(g) => Err(SearchError::Service(g.status.to_string())),
    };
    match first {
        Ok(h) if !h.is_empty() => return Ok((h, "duckduckgo")),
        Err(SearchError::Offline(e)) => return Err(SearchError::Offline(e)), // no internet: Wikipedia won't answer either
        _ => {}
    }
    let from = if first == Err(SearchError::Blocked) { "wikipedia:blocked" } else { "wikipedia" };
    for lang in if arabic { ["ar", "en"].as_slice() } else { ["en"].as_slice() } {
        if let Ok(g) = web.get(&wiki_url(query, lang)) {
            if g.status == 200 { if let Ok(h) = parse_wiki(&g.body, lang) { if !h.is_empty() { return Ok((h, from)); } } }
        }
    }
    match first { Ok(_) => Ok((vec![], "duckduckgo")), Err(e) => Err(e) }
}

/// One page as plain text (web pages and plain text only; PDFs and downloads are not read here).
pub fn page(web: &dyn Web, url: &str) -> Option<String> {
    let g = web.get(url).ok()?;
    if g.status != 200 { return None; }
    if !(g.content_type.is_empty() || g.content_type.contains("html") || g.content_type.contains("text/plain")) { return None; }
    let t = page_text(&g.body, PAGE_CHARS);
    (!t.is_empty()).then_some(t)
}

/// Weather for a place name: (source title, address, text).
pub fn weather(web: &dyn Web, place: &str, arabic: bool) -> Option<(String, String, String)> {
    let g = web.get(&geo_url(place, arabic)).ok().filter(|g| g.status == 200)?;
    let p = parse_geo(&g.body)?;
    let url = forecast_url(p.lat, p.lon);
    let f = web.get(&url).ok().filter(|g| g.status == 200)?;
    let w = parse_forecast(&f.body)?;
    Some((format!("Open-Meteo — {} (weather data by Open-Meteo.com, CC-BY 4.0)", p.name), url, weather_text(&p, &w)))
}

/// A currency rate: (source title, address, text).
pub fn rate(web: &dyn Web, from: &str, to: &str) -> Option<(String, String, String)> {
    let url = rate_url(from)?;
    if !CURRENCIES.contains(&to.trim().to_ascii_uppercase().as_str()) { return None; }
    let g = web.get(&url).ok().filter(|g| g.status == 200)?;
    let r = parse_rate(&g.body, from, to)?;
    Some(("Rates by Exchange Rate API (open.er-api.com)".into(), url, rate_text(&r)))
}
