//! The search client, with no network:
//! - 10,000 random pages (nested tags, scripts and styles with decoy words, comments, entities,
//!   Arabic, emoji): the text keeps every visible word in order and never a hidden one.
//! - 10,000 random Brave answers (missing fields, HTML in descriptions, non-web links, duplicates):
//!   the results are exactly the web pages, cleaned, in order.
//! - 10,000 random search words (Arabic, emoji, & ? # + %): encoded so the words come back exactly.
//!
//! Held-out seeds and the 2,500 sample too; error codes; size limits.

use superapp_engine::websearch::{encode, page_text, read_response, request_url, sources_note, Hit, SearchError, PAGE_CHARS};

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str { xs[self.below(xs.len())] }
}
fn seed(s: u64) -> R { R(s.wrapping_mul(0x9E3779B97F4A7C15) | 1) }

const WORDS: &[&str] = &["سعر", "الدولار", "البنك", "الأهلي", "شراء", "بيع", "48.50", "crane", "Liebherr", "rate", "today", "😀", "ونش", "١٢٫٥", "EGP", "news", "Cairo"];
const HIDDEN: &[&str] = &["TRACKERCODE", "SECRETSTYLE", "HIDDENNOSCRIPT", "COMMENTWORD", "HEADTITLEWORD"];

/// A page and the visible words it must show, in order.
fn page(r: &mut R) -> (String, Vec<String>) {
    let mut html = String::from("<!DOCTYPE html><html><head><title>HEADTITLEWORD</title><style>.a{color:red} SECRETSTYLE</style></head><body>");
    let mut want = Vec::new();
    for _ in 0..1 + r.below(25) {
        match r.below(9) {
            0 => html.push_str(&format!("<script>var x = \"TRACKERCODE {}\"; if (a<b) {{}}</script>", r.pick(WORDS))),
            1 => html.push_str("<!-- COMMENTWORD <p>no</p> -->"),
            2 => html.push_str("<noscript>HIDDENNOSCRIPT</noscript>"),
            3 => { html.push_str("&amp; "); want.push("&".into()) }
            4 => { html.push_str("&#1587;&#1593;&#1585; "); want.push("سعر".into()) } // numeric entities
            _ => {
                let w = r.pick(WORDS).to_string();
                let tag = r.pick(&["p", "span", "div", "b", "a href=\"/x?a=1&b=2\"", "td", "li", "h2 class=\"t\""]);
                let close = tag.split(' ').next().unwrap();
                html.push_str(&format!("<{tag}>{w}</{close}>{}", r.pick(&[" ", "\n", "", "\t"])));
                want.push(w);
            }
        }
    }
    html.push_str("</body></html>");
    (html, want)
}

fn check_page(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let (html, want) = page(&mut r);
    let text = page_text(&html, usize::MAX);
    for h in HIDDEN { if text.contains(h) { return Err(format!("seed {s}: hidden {h} shown: {text:?}")); } }
    // every visible word, in order
    let mut from = 0;
    for w in &want {
        match text[from..].find(w.as_str()) { Some(p) => from += p + w.len(), None => return Err(format!("seed {s}: {w:?} missing/out of order in {text:?}")) }
    }
    if text.contains("  ") || text.starts_with(' ') || text.ends_with(' ') { return Err(format!("seed {s}: untidy spaces {text:?}")); }
    Ok(())
}

/// A Brave-shaped answer and the hits it must give.
fn answer(r: &mut R) -> (String, Vec<Hit>) {
    let mut results = Vec::new();
    let mut want: Vec<Hit> = Vec::new();
    for i in 0..r.below(10) {
        let kind = r.below(8);
        let url = match kind { 0 => "ftp://x/y".to_string(), 1 => "javascript:alert(1)".to_string(), 2 => String::new(), _ => format!("https://site{}.com/p{i}", r.below(4)) };
        let w1 = r.pick(WORDS);
        let w2 = r.pick(WORDS);
        let mut o = serde_json::json!({ "url": url });
        let title = if r.below(5) == 0 { String::new() } else { format!("<strong>{w1}</strong> &amp; {w2}") };
        if !title.is_empty() { o["title"] = title.clone().into(); }
        let snippet_src = r.below(3);
        let desc = format!("{w2} <b>{w1}</b>");
        match snippet_src { 0 => { o["description"] = desc.clone().into(); } 1 => { o["extra_snippets"] = serde_json::json!([desc.clone()]); } _ => {} }
        results.push(o);
        if url.starts_with("https://") && !want.iter().any(|h| h.url == url) {
            want.push(Hit {
                title: if title.is_empty() { url.clone() } else { format!("{w1} & {w2}") },
                url,
                snippet: if snippet_src < 2 { format!("{w2} {w1}") } else { String::new() },
            });
        }
    }
    let body = serde_json::json!({ "type": "search", "query": { "original": "x" }, "web": { "results": results } }).to_string();
    (body, want)
}

fn check_answer(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let (body, want) = answer(&mut r);
    match read_response(200, &body) { Ok(h) if h == want => Ok(()), other => Err(format!("seed {s}: {other:?} != {want:?}")) }
}

fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' { out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap()); i += 3; } else { out.push(b[i]); i += 1; }
    }
    String::from_utf8(out).unwrap()
}

fn check_encode(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let q: String = (0..1 + r.below(8)).map(|_| r.pick(&["سعر الدولار", "&", "?", "#", "+", "%", "=", "/", " ", "😀", "C++", "a b", "١٢٣", "\"x\"", "ä"])).collect();
    let e = encode(&q);
    if !e.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.~%".contains(&b)) { return Err(format!("seed {s}: unsafe char in {e}")); }
    if decode(&e) != q { return Err(format!("seed {s}: {q:?} → {e} → {:?}", decode(&e))); }
    Ok(())
}

fn run(f: fn(u64) -> Result<(), String>, from: u64, n: u64) -> Vec<String> { (from..from + n).filter_map(|s| f(s).err()).take(5).collect() }

#[test] fn pages_10k() { assert_eq!(run(check_page, 1, 10_000), Vec::<String>::new()); }
#[test] fn pages_held_out() { assert_eq!(run(check_page, 3_300_001, 10_000), Vec::<String>::new()); }
#[test] fn pages_2500() { assert_eq!(run(check_page, 71, 2_500), Vec::<String>::new()); }
#[test] fn answers_10k() { assert_eq!(run(check_answer, 1, 10_000), Vec::<String>::new()); }
#[test] fn answers_held_out() { assert_eq!(run(check_answer, 3_300_001, 10_000), Vec::<String>::new()); }
#[test] fn answers_2500() { assert_eq!(run(check_answer, 71, 2_500), Vec::<String>::new()); }
#[test] fn encode_10k() { assert_eq!(run(check_encode, 1, 10_000), Vec::<String>::new()); }
#[test] fn encode_held_out() { assert_eq!(run(check_encode, 3_300_001, 10_000), Vec::<String>::new()); }
#[test] fn encode_2500() { assert_eq!(run(check_encode, 71, 2_500), Vec::<String>::new()); }

#[test]
fn errors_are_clear() {
    assert_eq!(read_response(401, ""), Err(SearchError::BadKey));
    assert_eq!(read_response(422, r#"{"error":{"code":"SUBSCRIPTION_TOKEN_INVALID"}}"#), Err(SearchError::BadKey));
    assert_eq!(read_response(429, ""), Err(SearchError::Limit));
    assert_eq!(read_response(402, r#"{"error":{"code":"QUOTA_LIMITED"}}"#), Err(SearchError::Limit));
    assert!(matches!(read_response(500, "oops"), Err(SearchError::Service(_))));
    assert!(matches!(read_response(200, "not json"), Err(SearchError::Service(_))));
    assert_eq!(read_response(200, r#"{"type":"search"}"#), Ok(vec![]), "no web results is not an error");
    assert_eq!(superapp_engine::websearch::search("  ", "x", false), Err(SearchError::NoKey), "no key: nothing is sent");
}

#[test]
fn request_holds_only_the_words() {
    let u = request_url("  سعر   الدولار\nالنهارده ", true);
    assert!(u.starts_with("https://api.search.brave.com/res/v1/web/search?q="));
    assert!(u.contains(&format!("q={}&", encode("سعر الدولار النهارده"))), "{u}");
    assert!(u.contains("search_lang=ar"));
    let long = "ا".repeat(1000);
    assert!(decode(request_url(&long, true).split("q=").nth(1).unwrap().split('&').next().unwrap()).chars().count() <= 400);
}

#[test]
fn page_limits() {
    let big = format!("<p>{}</p>", "word ".repeat(10_000));
    assert!(page_text(&big, PAGE_CHARS).chars().count() <= PAGE_CHARS);
    assert_eq!(page_text("<p>cut <b", 100), "cut", "a cut-off tag at the end is dropped");
    assert_eq!(page_text("<script>never</script>", 100), "");
    assert_eq!(page_text("a&notanentity;b &#xZZ; c", 100), "a&notanentity;b &#xZZ; c", "unknown entities are kept as written");
}

#[test]
fn note_numbers_the_sources() {
    let hits = vec![Hit { title: "NBE".into(), url: "https://nbe.com.eg".into(), snippet: "rates".into() }, Hit { title: "CBE".into(), url: "https://cbe.org.eg".into(), snippet: "".into() }];
    let n = sources_note("usd", &hits, &[(1, "page two".into())], "2026-12-04 10:42");
    assert!(n.contains("[1] NBE — https://nbe.com.eg") && n.contains("[2] CBE — https://cbe.org.eg\n\nPage text: page two"));
    assert!(n.contains("Never invent a number"));
}
