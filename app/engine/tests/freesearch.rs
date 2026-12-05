//! The free searchers, with no network (a fake `Web` answers from a list):
//! - 10,000 DuckDuckGo-shaped result pages (HTML and "lite" layouts, ads, redirect links with Arabic
//!   and & ? = inside, entities, attribute order, ' or " quotes, line breaks, duplicates, missing
//!   snippets, bad links): the results are exactly the real pages, in order, ads never.
//! - 10,000 Wikipedia answers, 10,000 Open-Meteo forecasts, 10,000 rate lists: every number comes
//!   through exactly as the service wrote it (code never rounds or guesses).
//! - Held-out seeds and a 2,500 sample for each; "are you a robot?" pages; the fallback order.

use std::collections::HashMap;
use superapp_engine::freesearch::*;
use superapp_engine::websearch::{encode, Hit, SearchError};

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str { xs[self.below(xs.len())] }
    fn chance(&mut self, pct: usize) -> bool { self.below(100) < pct }
}
fn seed(s: u64) -> R { R(s.wrapping_mul(0x9E3779B97F4A7C15) | 1) }
fn run(f: fn(u64) -> Result<(), String>, from: u64, n: u64) -> Vec<String> { (from..from + n).filter_map(|s| f(s).err()).take(5).collect() }

const WORDS: &[&str] = &["Liebherr", "LTM", "1100", "سعر", "الدولار", "البنك", "الأهلي", "ونش", "crane", "rate", "48.50", "١٢٫٥", "Cairo", "القاهرة", "news", "😀", "Grove", "XCMG"];
const PATHS: &[&str] = &["/en/", "/rates?a=1&b=2", "/ar/أسعار", "/p/LTM-1100#specs", "/search?q=a+b%20c", "/", "/x;y=1", "/ع/؟"];

/// How a title or snippet is written in HTML, and the plain text it must give.
fn rich(r: &mut R) -> (String, String) {
    let mut html = String::new();
    let mut text: Vec<String> = Vec::new();
    for _ in 0..1 + r.below(5) {
        let w = r.pick(WORDS);
        match r.below(6) {
            0 => html.push_str(&format!("<b>{w}</b> ")),
            1 => { html.push_str("&amp; "); text.push("&".into()); continue; }
            2 => { html.push_str(&format!("{w}&#x27;s ")); text.push(format!("{w}'s")); continue; }
            3 => html.push_str(&format!("{w}\n  ")),
            _ => html.push_str(&format!("{w} ")),
        }
        text.push(w.into());
    }
    (html, text.join(" "))
}

fn q(r: &mut R) -> char { if r.chance(50) { '"' } else { '\'' } }

/// One DuckDuckGo-shaped page and the results it must give.
fn ddg_page(r: &mut R) -> (String, Vec<Hit>) {
    let lite = r.chance(25);
    let mut html = String::from("<!DOCTYPE html><html><head><title>x at DuckDuckGo</title><script>var a = '<a class=\"result__a\" href=\"https://fake.example\">FAKE</a>';</script></head><body>");
    if lite { html.push_str("<table>"); }
    let mut want: Vec<Hit> = Vec::new();
    for i in 0..r.below(14) {
        let host = format!("site{}.{}", r.below(5), r.pick(&["com", "com.eg", "org", "مصر"]));
        let target = format!("https://{host}{}", r.pick(PATHS));
        let ad = r.chance(12);
        let kind = r.below(10);
        let href = if ad { format!("https://duckduckgo.com/y.js?ad_domain={host}&amp;ad_provider=bing&amp;u3={}", encode(&target)) }
            else { match kind {
                0 => format!("https://{host}/direct{i}"),
                1 => "javascript:void(0)".into(),
                2 => format!("//duckduckgo.com/l/?uddg={}", encode("ftp://files.example/x")),
                _ => format!("//duckduckgo.com/l/?uddg={}&amp;rut={:x}", encode(&target), r.next()),
            } };
        let real_url = match kind { 0 => Some(format!("https://{host}/direct{i}")), 1 | 2 => None, _ => Some(target.clone()) };
        let (th, tt) = rich(r);
        let (sh, st) = rich(r);
        let has_snip = r.chance(85);
        let (q1, q2) = (q(r), q(r));
        let link_attrs = if r.chance(50) { format!("rel=\"nofollow\" class={q1}result__a{q1} href={q2}{href}{q2}") } else { format!("href={q2}{href}{q2} class={q1}result__a extra{q1}") };
        if lite {
            let la = link_attrs.replace("result__a", "result-link");
            html.push_str(&format!("<tr><td>{}.&nbsp;</td><td><a {la}>{th}</a></td></tr>\n", i + 1));
            if ad { html.push_str("<tr class=\"result-sponsored\"><td></td><td>Sponsored</td></tr>"); }
            if has_snip { html.push_str(&format!("<tr><td>&nbsp;</td><td class='result-snippet'>{sh}</td></tr>")); }
            html.push_str(&format!("<tr><td>&nbsp;</td><td><span class='link-text'>{host}</span></td></tr>"));
        } else {
            let box_class = if ad { "result results_links results_links_deep result--ad " } else { "result results_links results_links_deep web-result " };
            html.push_str(&format!("<div class=\"{box_class}\">\n  <div class=\"links_main links_deep result__body\">\n    <h2 class=\"result__title\">\n      <a {link_attrs}>{th}</a>\n    </h2>\n"));
            html.push_str(&format!("    <div class=\"result__extras\"><div class=\"result__extras__url\"><a class=\"result__url\" href=\"{href}\">{host}</a></div></div>\n"));
            if has_snip { html.push_str(&format!("    <a class=\"result__snippet\" href=\"{href}\">{sh}</a>\n")); }
            html.push_str("  </div>\n</div>\n");
        }
        // lite pages can't mark an ad's own link, only the y.js address: still never kept
        if ad { continue; }
        let Some(u) = real_url else { continue };
        if want.iter().any(|h| h.url == u) || want.len() >= RESULTS { continue; }
        want.push(Hit { title: tt, url: u, snippet: if has_snip { st } else { String::new() } });
    }
    if lite { html.push_str("</table>"); }
    html.push_str("<form action=\"/html/\" method=\"post\"><input type=\"submit\" class=\"btn btn--alt\" value=\"Next\"></form></body></html>");
    (html, want)
}

fn check_ddg(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let (html, want) = ddg_page(&mut r);
    match parse_ddg(&html) { Ok(h) if h == want => Ok(()), other => Err(format!("seed {s}:\n got {other:?}\nwant {want:?}")) }
}

#[test] fn ddg_10k() { assert_eq!(run(check_ddg, 1, 10_000), Vec::<String>::new()); }
#[test] fn ddg_held_out() { assert_eq!(run(check_ddg, 5_500_001, 10_000), Vec::<String>::new()); }
#[test] fn ddg_2500() { assert_eq!(run(check_ddg, 909, 2_500), Vec::<String>::new()); }

#[test]
fn robot_pages_say_blocked_never_results() {
    for page in [
        "<html><body><div class=\"anomaly-modal__title\">Unfortunately, bots use DuckDuckGo too.</div><form id=\"challenge-form\"></form></body></html>",
        "<script src=\"/dist/anomaly.js\"></script><a class=\"result__a\" href=\"https://x.com\">x</a>",
    ] { assert_eq!(parse_ddg(page), Err(SearchError::Blocked)); }
    assert_eq!(parse_ddg("<html><div class=\"no-results\">No results.</div></html>"), Ok(vec![]));
}

#[test]
fn redirect_links_open_up_exactly() {
    assert_eq!(result_url("//duckduckgo.com/l/?uddg=https%3A%2F%2Fwww.nbe.com.eg%2Far%2F%D8%A3%D8%B3%D8%B9%D8%A7%D8%B1%3Fa%3D1%26b%3D2&rut=x").as_deref(), Some("https://www.nbe.com.eg/ar/أسعار?a=1&b=2"));
    assert_eq!(result_url("/l/?uddg=https%3A%2F%2Fa.com%2F").as_deref(), Some("https://a.com/"));
    assert_eq!(result_url("https://duckduckgo.com/y.js?ad_domain=x.com"), None, "an ad");
    assert_eq!(result_url("javascript:alert(1)"), None);
    assert_eq!(result_url("https://ex.com/a?b=c").as_deref(), Some("https://ex.com/a?b=c"));
    assert_eq!(percent_decode("a%2"), "a%2", "a cut-off code is kept as written");
    assert_eq!(percent_decode("%zz+%41"), "%zz A");
}

#[test]
fn addresses_carry_only_the_words() {
    let u = ddg_url("  سعر   الدولار\nالنهارده ", true);
    assert_eq!(u, format!("https://html.duckduckgo.com/html/?q={}&kl=xa-ar", encode("سعر الدولار النهارده")));
    assert!(ddg_url("x", false).ends_with("&kl=wt-wt"));
    assert_eq!(wiki_page("Liebherr LTM 1100 (crane)", "en"), "https://en.wikipedia.org/wiki/Liebherr_LTM_1100_(crane)");
    assert_eq!(rate_url("usd").as_deref(), Some("https://open.er-api.com/v6/latest/USD"));
    assert_eq!(rate_url("../etc"), None, "only known currency codes go into an address");
}

// ---------- Wikipedia ----------

fn check_wiki(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let lang = r.pick(&["ar", "en"]);
    let mut list = Vec::new();
    let mut want: Vec<Hit> = Vec::new();
    for _ in 0..r.below(7) {
        let title = r.pick(&["Liebherr", "رافعة", "Cairo", "Egyptian pound", "الجنيه المصري", "", "  ", "LTM 1100 (crane)"]).to_string();
        let (sh, st) = rich(&mut r);
        let sh = sh.replace("<b>", "<span class=\"searchmatch\">").replace("</b>", "</span>");
        list.push(serde_json::json!({ "ns": 0, "title": title, "snippet": sh, "pageid": r.below(9999) }));
        if title.trim().is_empty() { continue; }
        let url = wiki_page(&title, lang);
        if want.iter().any(|h| h.url == url) { continue; }
        want.push(Hit { title: format!("{} — Wikipedia", title.trim()), url, snippet: st });
    }
    let body = serde_json::json!({ "batchcomplete": "", "query": { "searchinfo": { "totalhits": 5 }, "search": list } }).to_string();
    match parse_wiki(&body, lang) { Ok(h) if h == want => Ok(()), other => Err(format!("seed {s}: {other:?} != {want:?}")) }
}
#[test] fn wiki_10k() { assert_eq!(run(check_wiki, 1, 10_000), Vec::<String>::new()); }
#[test] fn wiki_held_out() { assert_eq!(run(check_wiki, 5_500_001, 10_000), Vec::<String>::new()); }
#[test] fn wiki_2500() { assert_eq!(run(check_wiki, 909, 2_500), Vec::<String>::new()); }

// ---------- Open-Meteo ----------

fn n(r: &mut R, lo: i64, hi: i64, dec: bool) -> serde_json::Value {
    let v = lo + r.below((hi - lo + 1) as usize) as i64;
    if dec && r.chance(70) { serde_json::json!(v as f64 + r.below(10) as f64 / 10.0) } else { serde_json::json!(v) }
}

fn check_weather(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let codes = [0, 1, 2, 3, 45, 61, 63, 65, 80, 95, 99, 7];
    let cur = serde_json::json!({ "time": "2026-12-04T10:45", "interval": 900, "temperature_2m": n(&mut r, -5, 48, true), "relative_humidity_2m": n(&mut r, 0, 100, false), "wind_speed_10m": n(&mut r, 0, 90, true), "weather_code": codes[r.below(codes.len())] });
    let days = 1 + r.below(3);
    let dates: Vec<String> = (0..days).map(|i| format!("2026-12-0{}", 4 + i)).collect();
    let maxs: Vec<_> = (0..days).map(|_| n(&mut r, 10, 45, true)).collect();
    let mins: Vec<_> = (0..days).map(|_| n(&mut r, -5, 25, true)).collect();
    let rain: Vec<_> = (0..days).map(|_| n(&mut r, 0, 100, false)).collect();
    let dcodes: Vec<_> = (0..days).map(|_| codes[r.below(codes.len())]).collect();
    let body = serde_json::json!({ "latitude": 30.06, "longitude": 31.25, "timezone": "Africa/Cairo", "current": cur, "daily": { "time": dates, "weather_code": dcodes, "temperature_2m_max": maxs, "temperature_2m_min": mins, "precipitation_probability_max": rain } }).to_string();
    let w = parse_forecast(&body).ok_or(format!("seed {s}: not read"))?;
    let p = Place { name: r.pick(&["Cairo", "القاهرة", "Alexandria"]).into(), country: "Egypt".into(), lat: 30.0, lon: 31.0 };
    let t = weather_text(&p, &w);
    // every number exactly as the service wrote it
    let must: Vec<String> = [&cur["temperature_2m"], &cur["relative_humidity_2m"], &cur["wind_speed_10m"]].iter().map(|v| v.to_string())
        .chain(maxs.iter().chain(&mins).chain(&rain).map(|v| v.to_string())).collect();
    for m in &must { if !t.contains(&format!(" {m} ")) { return Err(format!("seed {s}: {m} missing in {t}")); } }
    if w.days.len() != days { return Err(format!("seed {s}: days")); }
    if t.contains("unknown") != (cur["weather_code"] == 7 || dcodes.contains(&7)) { return Err(format!("seed {s}: sky words: {t}")); }
    Ok(())
}
#[test] fn weather_10k() { assert_eq!(run(check_weather, 1, 10_000), Vec::<String>::new()); }
#[test] fn weather_held_out() { assert_eq!(run(check_weather, 5_500_001, 10_000), Vec::<String>::new()); }
#[test] fn weather_2500() { assert_eq!(run(check_weather, 909, 2_500), Vec::<String>::new()); }

#[test]
fn places_are_checked() {
    assert_eq!(parse_geo(r#"{"results":[{"name":"Cairo","latitude":30.06263,"longitude":31.24967,"country":"Egypt"}]}"#), Some(Place { name: "Cairo".into(), country: "Egypt".into(), lat: 30.06263, lon: 31.24967 }));
    assert_eq!(parse_geo(r#"{"generationtime_ms":0.5}"#), None, "no place found: no weather, never a guessed city");
    assert_eq!(parse_geo(r#"{"results":[{"name":"X","latitude":300,"longitude":1}]}"#), None);
    assert!(forecast_url(30.06263, 31.24967).starts_with("https://api.open-meteo.com/v1/forecast?latitude=30.0626&longitude=31.2497&"));
}

// ---------- rates ----------

fn check_rate(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let from = r.pick(CURRENCIES);
    let to = r.pick(CURRENCIES);
    let val = n(&mut r, 0, 5000, true);
    let mut rates = serde_json::Map::new();
    rates.insert(from.into(), serde_json::json!(1));
    // (generator fix, said openly: the base currency is always 1 in the real list, so a same-currency
    // case must not overwrite it with a random number)
    if r.chance(90) && to != from { rates.insert(to.into(), val.clone()); }
    let ok = r.chance(95);
    let base = if r.chance(95) { from } else { "XXX" };
    let body = serde_json::json!({ "result": if ok { "success" } else { "error" }, "base_code": base, "time_last_update_utc": "Fri, 04 Dec 2026 00:02:31 +0000", "rates": rates }).to_string();
    let got = parse_rate(&body, &from.to_lowercase(), to);
    let expect = ok && base == from && rates.contains_key(to);
    match got {
        Some(x) if expect => {
            let want = if to == from { "1".to_string() } else { val.to_string() };
            if x.value != want { return Err(format!("seed {s}: {} != {want}", x.value)); }
            if !rate_text(&x).contains(&format!("1 {from} = {want} {to}")) { return Err(format!("seed {s}: text")); }
            Ok(())
        }
        None if !expect => Ok(()),
        other => Err(format!("seed {s}: {other:?}, expected {expect}")),
    }
}
#[test] fn rate_10k() { assert_eq!(run(check_rate, 1, 10_000), Vec::<String>::new()); }
#[test] fn rate_held_out() { assert_eq!(run(check_rate, 5_500_001, 10_000), Vec::<String>::new()); }
#[test] fn rate_2500() { assert_eq!(run(check_rate, 909, 2_500), Vec::<String>::new()); }

// ---------- the order: DuckDuckGo + Yahoo → Mojeek → Wikipedia (same language) → English ----------

#[derive(Default)]
struct Fake { pages: HashMap<String, Result<Got, String>>, seen: std::sync::Mutex<Vec<String>> }
impl Fake {
    fn on(mut self, url: String, status: u16, body: &str) -> Self { self.pages.insert(url, Ok(Got { status, content_type: "text/html; charset=utf-8".into(), body: body.into() })); self }
    fn down(mut self, url: String) -> Self { self.pages.insert(url, Err("connection refused".into())); self }
}
impl Web for Fake {
    fn get(&self, url: &str) -> Result<Got, String> {
        self.seen.lock().unwrap().push(url.into());
        self.pages.get(url).cloned().unwrap_or(Ok(Got { status: 404, content_type: String::new(), body: String::new() }))
    }
}

const DDG_OK: &str = "<div class=\"result results_links web-result \"><a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg=https%3A%2F%2Fa.com%2F\">A</a><a class=\"result__snippet\">s</a></div>";
const ROBOT: &str = "<div class=\"anomaly-modal__title\">bots use DuckDuckGo too</div>";
const WIKI_AR: &str = r#"{"query":{"search":[{"title":"رافعة","snippet":"x"}]}}"#;
const WIKI_NONE: &str = r#"{"query":{"search":[]}}"#;
const WIKI_EN: &str = r#"{"query":{"search":[{"title":"Crane","snippet":"y"}]}}"#;

const YAHOO_OK: &str = "<div class=\"dd algo algo-sr relsrch Sr\"><div class=\"compTitle\"><h3 class=\"title\"><a href=\"https://r.search.yahoo.com/_ylt=x/RV=2/RU=https%3a%2f%2fa.com%2f/RK=2/RS=y-\">A</a></h3></div><div class=\"compText\"><p>long summary</p></div></div><div class=\"dd algo relsrch\"><h3 class=\"title\"><a href=\"https://b.com/\">B</a></h3></div>";
const MOJEEK_OK: &str = "<ul class=\"results-standard\"><li><h2><a class=\"title\" href=\"https://c.com/\">C</a></h2><p class=\"s\">c</p></li></ul>";

#[test]
fn search_merges_two_sites_and_fails_honestly() {
    // both answer: one request each, merged, the page both found goes first
    let w = Fake::default().on(ddg_url("q", false), 200, DDG_OK).on(yahoo_url("q"), 200, YAHOO_OK);
    let m = search(&w, "q", false).unwrap();
    assert_eq!(m.hits.iter().map(|h| h.url.as_str()).collect::<Vec<_>>(), ["https://a.com/", "https://b.com/"]);
    assert_eq!(m.hits[0].snippet, "long summary", "the longer summary of the same page is kept");
    assert_eq!((m.both, m.engines.clone()), (1, vec![("duckduckgo", Ok(1)), ("yahoo", Ok(2))]));
    assert_eq!(w.seen.lock().unwrap().len(), 2, "no Mojeek when both answered");

    // DuckDuckGo shows its robot page: Mojeek takes its place; the refusal is reported
    let w = Fake::default().on(ddg_url("q", false), 200, ROBOT).on(yahoo_url("q"), 200, YAHOO_OK).on(mojeek_url("q", false), 200, MOJEEK_OK);
    let m = search(&w, "q", false).unwrap();
    assert_eq!(m.engines, vec![("duckduckgo", Err(SearchError::Blocked)), ("yahoo", Ok(2)), ("mojeek", Ok(1))]);
    assert_eq!(m.hits.len(), 3);

    // Yahoo answers 999 (its "too many"), DuckDuckGo fine
    let w = Fake::default().on(ddg_url("q", false), 200, DDG_OK).on(yahoo_url("q"), 999, "").on(mojeek_url("q", false), 403, "Sorry your network appears to be sending automated queries");
    let m = search(&w, "q", false).unwrap();
    assert_eq!(m.engines, vec![("duckduckgo", Ok(1)), ("yahoo", Err(SearchError::Blocked)), ("mojeek", Err(SearchError::Blocked))]);
    assert_eq!(m.hits.len(), 1);

    // everyone refuses → Wikipedia in Arabic, then English
    let w = Fake::default().on(ddg_url("ونش", true), 200, ROBOT).on(yahoo_url("ونش"), 429, "").on(mojeek_url("ونش", true), 429, "")
        .on(wiki_url("ونش", "ar"), 200, WIKI_NONE).on(wiki_url("ونش", "en"), 200, WIKI_EN);
    let m = search(&w, "ونش", true).unwrap();
    assert_eq!(m.hits[0].title, "Crane — Wikipedia");
    assert_eq!(m.engines.iter().map(|e| e.0).collect::<Vec<_>>(), ["duckduckgo", "yahoo", "mojeek", "wikipedia-ar", "wikipedia"]);
    let w = Fake::default().on(ddg_url("ونش", true), 200, ROBOT).on(yahoo_url("ونش"), 200, "<html></html>").on(wiki_url("ونش", "ar"), 200, WIKI_AR);
    assert_eq!(search(&w, "ونش", true).unwrap().hits[0].url, "https://ar.wikipedia.org/wiki/%D8%B1%D8%A7%D9%81%D8%B9%D8%A9");

    // blocked everywhere and Wikipedia has nothing: said plainly
    let w = Fake::default().on(ddg_url("q", false), 200, ROBOT).on(yahoo_url("q"), 429, "").on(mojeek_url("q", false), 429, "").on(wiki_url("q", "en"), 200, WIKI_NONE);
    assert_eq!(search(&w, "q", false), Err(SearchError::Blocked));

    // no internet: both down → offline at once, nothing else tried
    let w = Fake::default().down(ddg_url("q", false)).down(yahoo_url("q"));
    assert!(matches!(search(&w, "q", false), Err(SearchError::Offline(_))));
    assert_eq!(w.seen.lock().unwrap().len(), 2, "offline: no pointless extra tries");

    // one site down, the other answers: results, no error
    let w = Fake::default().down(ddg_url("q", false)).on(yahoo_url("q"), 200, YAHOO_OK);
    assert_eq!(search(&w, "q", false).unwrap().hits.len(), 2);

    // nothing found anywhere is not an error
    let w = Fake::default().on(ddg_url("q", false), 200, "<html>No results.</html>").on(yahoo_url("q"), 200, "<html></html>").on(wiki_url("q", "en"), 200, WIKI_NONE);
    let m = search(&w, "q", false).unwrap();
    assert!(m.hits.is_empty());

    // a broken answer from everyone says "service", not "offline"
    let w = Fake::default().on(ddg_url("q", false), 500, "").on(yahoo_url("q"), 500, "").on(mojeek_url("q", false), 500, "").on(wiki_url("q", "en"), 500, "");
    assert!(matches!(search(&w, "q", false), Err(SearchError::Service(_))));
}

#[test]
fn pages_weather_and_rates_through_the_fake() {
    let mut w = Fake::default().on("https://a.com/".into(), 200, "<p>Rate 48.50</p><script>x</script>");
    w.pages.insert("https://a.com/f.pdf".into(), Ok(Got { status: 200, content_type: "application/pdf".into(), body: "%PDF".into() }));
    assert_eq!(page(&w, "https://a.com/").as_deref(), Some("Rate 48.50"));
    assert_eq!(page(&w, "https://a.com/f.pdf"), None, "PDFs are not read as pages");
    assert_eq!(page(&w, "https://none.com/"), None);

    let geo = r#"{"results":[{"name":"القاهرة","latitude":30.06263,"longitude":31.24967,"country":"مصر"}]}"#;
    let fc = r#"{"current":{"time":"2026-12-04T10:45","temperature_2m":21.4,"relative_humidity_2m":55,"wind_speed_10m":12.2,"weather_code":1},"daily":{"time":["2026-12-04"],"weather_code":[61],"temperature_2m_max":[23.1],"temperature_2m_min":[13.0],"precipitation_probability_max":[40]}}"#;
    let w = Fake::default().on(geo_url("القاهرة", true), 200, geo).on(forecast_url(30.06263, 31.24967), 200, fc);
    let (title, _, text) = weather(&w, "القاهرة", true).unwrap();
    assert!(title.contains("Open-Meteo") && text.contains("now 21.4 °C") && text.contains("chance of rain 40 %") && text.contains("min 13.0 °C"), "{text}");

    let w = Fake::default().on("https://open.er-api.com/v6/latest/USD".into(), 200, r#"{"result":"success","base_code":"USD","time_last_update_utc":"Fri, 04 Dec 2026 00:02:31 +0000","rates":{"USD":1,"EGP":48.5021}}"#);
    assert!(rate(&w, "USD", "EGP").unwrap().2.contains("1 USD = 48.5021 EGP"));
    assert_eq!(rate(&w, "USD", "ZZZ"), None);
}

// ---------- Yahoo (Bing's results) ----------

/// Yahoo writes the escape codes in small letters (%3a%2f), never the address's own letters.
fn low_hex(enc: &str) -> String {
    let mut out = String::new();
    let mut k = 0;
    for c in enc.chars() { if c == '%' { k = 2; out.push(c); } else if k > 0 { k -= 1; out.push(c.to_ascii_lowercase()); } else { out.push(c); } }
    out
}

fn yahoo_page(r: &mut R) -> (String, Vec<Hit>, String) {
    let mut html = String::from("<!DOCTYPE html><html><head><script>var t='<h3 class=\"title\"><a href=\"https://fake.example\">FAKE</a></h3>';</script></head><body><div id=\"web\">");
    let mut want: Vec<Hit> = Vec::new();
    let mut shape = String::new();
    let ads_top = r.chance(30);
    let ad_html = |r: &mut R| {
        let (th, _) = rich(r);
        let href = match r.below(3) {
            0 => format!("https://r.search.yahoo.com/cbclk2/dWU9{:x}/RV=2/RU=https%3a%2f%2fad{}.com%2f/RK=0", r.next(), r.below(9)),
            1 => format!("https://www.bing.com/aclick?ld={:x}", r.next()),
            // an ad whose link looks like a normal result: only the ads area tells (HARD)
            _ => format!("https://r.search.yahoo.com/_ylt={:x}/RV=2/RU=https%3a%2f%2fad{}.com%2foffer/RK=2/RS=z-", r.next(), r.below(9)),
        };
        format!("<li class=\"ad\"><div class=\"compTitle\"><h3 class=\"title\"><a href=\"{href}\">{th}</a></h3></div><div class=\"compText\"><p>ad text</p></div></li>")
    };
    if ads_top { html.push_str("<ol class=\"searchCenterTopAds\">"); for _ in 0..1 + r.below(3) { let a = ad_html(r); html.push_str(&a); } html.push_str("</ol>"); shape.push('A'); }
    html.push_str("<ol class=\"reg searchCenterMiddle\">");
    for i in 0..r.below(13) {
        let host = format!("site{}.{}", r.below(5), r.pick(&["com", "com.eg", "org", "مصر"]));
        let target = format!("https://{host}{}", r.pick(PATHS));
        let kind = r.below(10);
        let href = match kind {
            0 => format!("https://{host}/direct{i}"),
            1 => format!("https://search.yahoo.com/search?p=more+{i}"),
            2 => format!("https://r.search.yahoo.com/_ylt={:x}/RV=2/RU={}/RK=2/RS={:x}-", r.next(), low_hex(&encode("ftp://x.example/a")), r.next()),
            3 => format!("https://r.search.yahoo.com/_ylt={:x}/RV=2/RE={}/RO=10/RU={}/RS={:x}-", r.next(), r.below(99999), low_hex(&encode(&target)), r.next()),
            _ => format!("https://r.search.yahoo.com/_ylt={:x};_ylu={:x}/RV=2/RU={}/RK=2/RS={:x}-", r.next(), r.next(), if r.chance(50) { encode(&target) } else { low_hex(&encode(&target)) }, r.next()),
        };
        let real = match kind { 0 => Some(format!("https://{host}/direct{i}")), 1 | 2 => None, _ => Some(target.clone()) };
        let (th, tt) = rich(r);
        let (sh, st) = rich(r);
        let has_snip = r.chance(85);
        let style = r.below(4);
        let (q1, q2) = (q(r), q(r));
        let label_text = tt.replace('&', "&amp;").replace('\'', "&#x27;").replace('"', "&quot;");
        let link = match style {
            0 => format!("<a class={q1}d-ib fz-20 lh-26{q1} href={q2}{href}{q2} target=\"_blank\">{th}</a>"),
            1 => format!("<a href={q2}{href}{q2} aria-label=\"{label_text}\" class=\"d-ib\"><span class=\" d-ib p-abs t-0 l-0 fz-14 lh-20 fc-obsidian wr-bw ls-n pb-4\">{host} › x</span>half title…</a>"),
            2 => format!("<a href={q2}{href}{q2}><span class=\" d-ib p-abs t-0 l-0 fz-14\">{host} › <b>x</b></span>{th}</a>"),
            _ => format!("<a href={q2}{href}{q2}><span class=\"tc\">{th}</span></a>"),
        };
        shape.push_str(&format!("{kind}{style}{}", has_snip as u8));
        html.push_str(&format!("<li class=\"first\"><div class=\"dd algo algo-sr relsrch fst Sr\" data-x=\"1\">\n<div class=\"compTitle options-toggle\"><h3 class=\"title tc d-bl\">\n{link}\n</h3><div><span class=\"fz-ms\">{host}</span></div></div>\n"));
        if has_snip { html.push_str(&format!("<div class=\"compText aAbs\"><p class=\"fz-14 lh-22\"><span class=\" fc-falcon\">{sh}</span></p></div>\n")); }
        html.push_str("</div></li>\n");
        if r.chance(10) { html.push_str("<li><div class=\"dd AlsoTry\"><h3 class=\"title\">Also try</h3><a href=\"https://search.yahoo.com/search?p=also\">also</a></div></li>"); }
        let Some(u) = real else { continue };
        if want.iter().any(|h| h.url == u) || want.len() >= RESULTS { continue; }
        want.push(Hit { title: tt, url: u, snippet: if has_snip { st } else { String::new() } });
    }
    html.push_str("</ol>");
    if r.chance(30) { html.push_str("<ol class=\"searchCenterBottomAds\">"); let a = ad_html(r); html.push_str(&a); html.push_str("</ol>"); shape.push('B'); }
    html.push_str("</div></body></html>");
    (html, want, shape)
}

fn check_yahoo(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let (html, want, _) = yahoo_page(&mut r);
    match parse_yahoo(&html) { Ok(h) if h == want => Ok(()), other => Err(format!("seed {s}:\n got {other:?}\nwant {want:?}\n{html}")) }
}
#[test] fn yahoo_10k() { assert_eq!(run(check_yahoo, 1, 10_000), Vec::<String>::new()); }
#[test] fn yahoo_held_out() { assert_eq!(run(check_yahoo, 7_700_001, 10_000), Vec::<String>::new()); }
#[test] fn yahoo_2500() { assert_eq!(run(check_yahoo, 909, 2_500), Vec::<String>::new()); }

#[test]
fn yahoo_pages_are_varied() {
    let shapes: std::collections::HashSet<String> = (1..=2_000u64).map(|s| yahoo_page(&mut seed(s)).2).collect();
    let share = shapes.len() as f64 / 2_000.0;
    println!("yahoo shapes: {} of 2000 ({:.0} %)", shapes.len(), share * 100.0);
    assert!(share >= 0.6, "{share}");
}

#[test]
fn yahoo_links_open_up_exactly() {
    assert_eq!(yahoo_link("https://r.search.yahoo.com/_ylt=Awr/RV=2/RE=1/RO=10/RU=https%3a%2f%2fwww.nbe.com.eg%2far%2f%d8%a3%d8%b3%d8%b9%d8%a7%d8%b1%3fa%3d1%26b%3d2/RK=2/RS=abc-").as_deref(), Some("https://www.nbe.com.eg/ar/أسعار?a=1&b=2"));
    assert_eq!(yahoo_link("https://r.search.yahoo.com/cbclk2/x/RV=2/RU=https%3a%2f%2fad.com%2f/RK=0"), None, "an ad");
    assert_eq!(yahoo_link("https://www.bing.com/aclick?ld=1"), None, "an ad");
    assert_eq!(yahoo_link("https://search.yahoo.com/search?p=x"), None, "Yahoo's own page");
    assert_eq!(yahoo_link("javascript:void(0)"), None);
    assert_eq!(yahoo_link("https://ex.com/a").as_deref(), Some("https://ex.com/a"));
    assert_eq!(yahoo_url("  سعر \n الدولار "), format!("https://search.yahoo.com/search?p={}&ei=UTF-8", encode("سعر الدولار")));
}

// ---------- Mojeek ----------

fn mojeek_page(r: &mut R) -> (String, Vec<Hit>) {
    let mut html = String::from("<html><body><script>x='<a class=\"title\" href=\"https://fake.example\">F</a>'</script><ul class=\"results-standard\">");
    let mut want: Vec<Hit> = Vec::new();
    for i in 0..r.below(13) {
        let host = format!("site{}.{}", r.below(5), r.pick(&["com", "eg", "org"]));
        let url = match r.below(8) { 0 => "/relative/link".to_string(), 1 => "javascript:x()".to_string(), _ => format!("https://{host}{}", r.pick(PATHS)) };
        let (th, tt) = rich(r);
        let (sh, st) = rich(r);
        let has_snip = r.chance(85);
        let (q1, q2) = (q(r), q(r));
        html.push_str(&format!("<li class=\"r{i}\"><a class=\"ob\" href=\"{url}\">{host}</a><h2><a class={q1}title{q1} href={q2}{url}{q2}>{th}</a></h2>"));
        if has_snip { html.push_str(&format!("<p class=\"s\">{sh}</p>")); }
        html.push_str("<p class=\"i\">date</p></li>\n");
        if !url.starts_with("https://") { continue; }
        if want.iter().any(|h| h.url == url) || want.len() >= RESULTS { continue; }
        want.push(Hit { title: tt, url, snippet: if has_snip { st } else { String::new() } });
    }
    html.push_str("</ul></body></html>");
    (html, want)
}
fn check_mojeek(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let (html, want) = mojeek_page(&mut r);
    match parse_mojeek(&html) { Ok(h) if h == want => Ok(()), other => Err(format!("seed {s}:\n got {other:?}\nwant {want:?}")) }
}
#[test] fn mojeek_10k() { assert_eq!(run(check_mojeek, 1, 10_000), Vec::<String>::new()); }
#[test] fn mojeek_held_out() { assert_eq!(run(check_mojeek, 7_700_001, 10_000), Vec::<String>::new()); }
#[test] fn mojeek_2500() { assert_eq!(run(check_mojeek, 909, 2_500), Vec::<String>::new()); }

// ---------- merging (R1) ----------

#[test]
fn same_page_written_differently_is_one_page() {
    let k = same_page_key("https://site.com/a/b");
    for v in ["HTTPS://WWW.Site.com/a/b/", "http://site.com/a/b#top", "https://site.com/a/b?utm_source=x&utm_medium=y", "https://site.com:443/a/b?fbclid=1", "https://www.site.com./a/b"] {
        assert_eq!(same_page_key(v), k, "{v}");
    }
    assert_ne!(same_page_key("https://site.com/A/b"), k, "paths can be case-sensitive");
    assert_ne!(same_page_key("https://site.com/a/b?id=2"), k, "a real query is a different page");
    assert_eq!(same_page_key("https://s.com/x?b=2&a=1"), same_page_key("https://s.com/x?a=1&b=2"), "query order doesn't matter");
}

/// The merge, written the slow obvious way, to compare with.
fn slow_merge(lists: &[(&str, Vec<Hit>)], cap: usize) -> (Vec<String>, usize) {
    let mut keys: Vec<String> = Vec::new();
    for (_, l) in lists { for h in l { let k = same_page_key(&h.url); if !keys.contains(&k) { keys.push(k); } } }
    let score = |k: &String| -> (f64, usize) {
        let mut s = 0.0; let mut n = 0;
        for (_, l) in lists { if let Some(p) = l.iter().position(|h| same_page_key(&h.url) == *k) { s += 1.0 / (61.0 + p as f64); n += 1; } }
        (s, n)
    };
    let mut ranked: Vec<(usize, &String)> = keys.iter().enumerate().collect();
    ranked.sort_by(|a, b| score(b.1).0.partial_cmp(&score(a.1).0).unwrap().then(a.0.cmp(&b.0)));
    let both = keys.iter().filter(|k| score(k).1 >= 2).count();
    (ranked.into_iter().take(cap).map(|(_, k)| k.clone()).collect(), both)
}

fn check_merge(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let pool: Vec<String> = (0..1 + r.below(14)).map(|i| format!("site{}.com/p{i}", r.below(4))).collect();
    let mut lists: Vec<(&str, Vec<Hit>)> = Vec::new();
    for name in ["duckduckgo", "yahoo", "mojeek"].iter().take(1 + r.below(3)) {
        let mut l: Vec<Hit> = Vec::new();
        for _ in 0..r.below(9) {
            let base = &pool[r.below(pool.len())];
            // the same page written in other ways (HARD mode)
            let url = match r.below(6) { 0 => format!("https://www.{base}/"), 1 => format!("http://{base}#x"), 2 => format!("https://{}?utm_source=a", base.replacen("site", "SITE", 1)), _ => format!("https://{base}") };
            let (_, tt) = rich(&mut r);
            l.push(Hit { title: tt, url, snippet: "x".repeat(r.below(20)) });
        }
        lists.push((name, l));
    }
    let cap = 1 + r.below(14);
    let (got, both) = merge(&lists, cap);
    let (want_keys, want_both) = slow_merge(&lists, cap);
    let got_keys: Vec<String> = got.iter().map(|h| same_page_key(&h.url)).collect();
    if got_keys != want_keys || both != want_both { return Err(format!("seed {s}: got {got_keys:?}/{both} want {want_keys:?}/{want_both}")); }
    // pages two sites agree on always come before pages only one site found
    let sites = |k: &String| lists.iter().filter(|(_, l)| l.iter().any(|h| same_page_key(&h.url) == *k)).count();
    if got_keys.windows(2).any(|w| sites(&w[0]) < 2 && sites(&w[1]) >= 2) { return Err(format!("seed {s}: a single-site page before an agreed one")); }
    // each kept page has the longest summary any site gave it
    for h in &got {
        let k = same_page_key(&h.url);
        let longest = lists.iter().flat_map(|(_, l)| l.iter()).filter(|x| same_page_key(&x.url) == k).map(|x| x.snippet.len()).max().unwrap_or(0);
        if h.snippet.len() != longest { return Err(format!("seed {s}: summary not the longest")); }
    }
    Ok(())
}
#[test] fn merge_10k() { assert_eq!(run(check_merge, 1, 10_000), Vec::<String>::new()); }
#[test] fn merge_held_out() { assert_eq!(run(check_merge, 7_700_001, 10_000), Vec::<String>::new()); }
#[test] fn merge_2500() { assert_eq!(run(check_merge, 909, 2_500), Vec::<String>::new()); }
