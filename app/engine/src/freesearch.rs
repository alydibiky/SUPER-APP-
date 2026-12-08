//! Free web search with no key (Ali's OK S2, 2026-12-04).
//!
//! Order: known sources first (they give exact numbers fast), then a general search:
//! - weather → Open-Meteo (free, no key; data CC-BY 4.0, "Weather data by Open-Meteo.com");
//! - currency rates → open.er-api.com (ExchangeRate-API's free open access, no key, daily; credit shown);
//! - facts → Wikipedia's search (Arabic or English);
//! - anything → DuckDuckGo's plain results page AND Yahoo's (which shows Bing's results) at the same
//!   time, merged (Ali's R1, idea from ddgs, MIT, © 2022 deedy5: our own Rust code). If one of them
//!   blocks or fails, Mojeek takes its place; if all find nothing, Wikipedia. One request per site per
//!   search line Ali's question needs; never repeated in a loop. A "are you a robot?" page is said
//!   plainly ("blocked"), never retried.
//!   Why Yahoo and not Bing's own page: ddgs turned its Bing reader off in Nov 2025 ("irrelevant
//!   results"); its Yahoo reader still works.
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

// ---------- Yahoo (Bing's results; plain HTML, no key) ----------

/// Yahoo's results page. Only the words go; no region or account.
pub fn yahoo_url(query: &str) -> String {
    let q: String = query.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(400).collect();
    format!("https://search.yahoo.com/search?p={}&ei=UTF-8", encode(&q))
}

/// Yahoo wraps result links: `https://r.search.yahoo.com/_ylt=…/RU=https%3a%2f%2fsite%2f/RK=2/RS=…`.
/// The real address is between `/RU=` and `/RK=` (or `/RS=`). Ad clicks are dropped.
pub fn yahoo_link(href: &str) -> Option<String> {
    let h = href.trim();
    let lower = h.to_ascii_lowercase();
    if lower.contains("/cbclk") || lower.contains("bing.com/aclick") || lower.contains("/aclick?") { return None; }
    let real = match h.split_once("/RU=") {
        Some((_, rest)) => percent_decode(rest.split("/RK=").next().unwrap_or(rest).split("/RS=").next().unwrap_or(rest)),
        None => h.to_string(),
    };
    let rl = real.to_ascii_lowercase();
    if !(rl.starts_with("https://") || rl.starts_with("http://")) { return None; }
    let host = rl.split("://").nth(1).unwrap_or("").split(['/', '?', '#']).next().unwrap_or("");
    // Yahoo's own pages (more searches, images…) are not results
    if host.ends_with("yahoo.com") || host.ends_with("bing.com") { return None; }
    Some(real)
}

fn class_contains(a: &[(String, String)], part: &str) -> bool {
    a.iter().any(|(n, v)| n == "class" && v.split_whitespace().any(|c| c.contains(part)))
}

/// Text of an element from `pos` to its closing tag, with the breadcrumb (`<span class="… p-abs …">`
/// that Yahoo puts inside the title link: "www.site.com › path") taken out.
fn title_text(html: &str, pos: usize, name: &str) -> String {
    let close = format!("</{name}");
    let end = html[pos..].to_ascii_lowercase().find(&close).map_or(html.len(), |c| pos + c);
    let mut inner = html[pos..end].to_string();
    while let Some(sp) = inner.find("<span") {
        let Some(gt) = inner[sp..].find('>').map(|g| sp + g) else { break };
        let a = attrs(&inner[sp + 1..gt]);
        if !(class_contains(&a, "p-abs") || class_contains(&a, "breadcrumb")) {
            // keep this span's text: drop only the tag
            inner.replace_range(sp..=gt, " ");
            continue;
        }
        let stop = inner[gt..].find("</span>").map_or(inner.len(), |c| gt + c + "</span>".len());
        inner.replace_range(sp..stop, " ");
    }
    one_line(&text_of(&inner))
}

/// Results from Yahoo's page: each result box has class `algo` / `relsrch`; its title is the link in
/// `<h3 class="title">` (its `aria-label` when there is one); the summary is the first `compText` box.
/// Boxes in an ads area (`…Ads…`, `ads`) are skipped; the same page is kept once.
pub fn parse_yahoo(html: &str) -> Result<Vec<Hit>, SearchError> {
    let mut hits: Vec<Hit> = Vec::new();
    let mut in_ad = false;
    let mut in_title = false; // inside a result's <h3 class="title">
    let mut last_ok = false;
    let mut pos = 0;
    while let Some(p) = html[pos..].find('<') {
        let s = pos + p;
        let Some(e) = html[s..].find('>').map(|e| s + e) else { break };
        let inner = &html[s + 1..e];
        pos = e + 1;
        if inner.starts_with("/h3") { in_title = false; continue; }
        if inner.starts_with('/') || inner.starts_with('!') { continue; }
        let name: String = inner.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
        if name.is_empty() { continue; }
        if matches!(name.as_str(), "script" | "style" | "noscript" | "template" | "textarea") {
            let close = format!("</{name}");
            pos = html[pos..].to_ascii_lowercase().find(&close).map_or(html.len(), |c| pos + c);
            continue;
        }
        let a = attrs(inner);
        if class_contains(&a, "Ads") || class_has(&a, &["ads", "ad", "searchCenterTopAds", "searchCenterBottomAds", "searchRightTopAds"]) {
            in_ad = true;
            last_ok = false;
        } else if class_has(&a, &["algo", "relsrch", "algo-sr"]) {
            in_ad = false;
            last_ok = false;
        }
        if name == "h3" && class_has(&a, &["title"]) { in_title = true; continue; }
        if name == "a" && in_title {
            in_title = false;
            last_ok = false;
            if in_ad { continue; }
            let Some(url) = attr(&a, "href").and_then(yahoo_link) else { continue };
            let label = attr(&a, "aria-label").map(|l| one_line(&text_of(l))).filter(|l| !l.is_empty());
            let text = label.unwrap_or_else(|| title_text(html, pos, "a"));
            if hits.iter().any(|h| h.url == url) || hits.len() >= RESULTS { continue; }
            hits.push(Hit { title: if text.is_empty() { url.clone() } else { text }, url, snippet: String::new() });
            last_ok = true;
            continue;
        }
        if last_ok && class_contains(&a, "compText") {
            let close = format!("</{name}");
            let end = html[pos..].to_ascii_lowercase().find(&close).map_or(html.len(), |c| pos + c);
            if let Some(h) = hits.last_mut() { if h.snippet.is_empty() { h.snippet = one_line(&text_of(&html[pos..end])); } }
            last_ok = false;
        }
    }
    Ok(hits)
}

// ---------- Mojeek (its own index; plain HTML, no key) — the backup when a site refuses ----------

pub fn mojeek_url(query: &str, arabic: bool) -> String {
    let q: String = query.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(400).collect();
    format!("https://www.mojeek.com/search?q={}{}", encode(&q), if arabic { "&lb=ar" } else { "" })
}

pub fn mojeek_blocked(html: &str) -> bool {
    let l = html.to_ascii_lowercase();
    l.contains("sending automated queries") || l.contains("unusual traffic")
}

/// Results from Mojeek's page: title link `<a class="title">` (inside `<h2>`), summary `<p class="s">`.
pub fn parse_mojeek(html: &str) -> Result<Vec<Hit>, SearchError> {
    if mojeek_blocked(html) { return Err(SearchError::Blocked); }
    let mut hits: Vec<Hit> = Vec::new();
    let mut last_ok = false;
    let mut pos = 0;
    while let Some(p) = html[pos..].find('<') {
        let s = pos + p;
        let Some(e) = html[s..].find('>').map(|e| s + e) else { break };
        let inner = &html[s + 1..e];
        pos = e + 1;
        if inner.starts_with('/') || inner.starts_with('!') { continue; }
        let name: String = inner.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
        if name.is_empty() { continue; }
        if matches!(name.as_str(), "script" | "style" | "noscript" | "template" | "textarea") {
            let close = format!("</{name}");
            pos = html[pos..].to_ascii_lowercase().find(&close).map_or(html.len(), |c| pos + c);
            continue;
        }
        let a = attrs(inner);
        let title_link = name == "a" && class_has(&a, &["title"]);
        let snippet = name == "p" && class_has(&a, &["s"]);
        if !title_link && !snippet { continue; }
        let close = format!("</{name}");
        let end = html[pos..].to_ascii_lowercase().find(&close).map_or(html.len(), |c| pos + c);
        let text = one_line(&text_of(&html[pos..end]));
        if title_link {
            last_ok = false;
            let Some(url) = attr(&a, "href").map(str::trim).filter(|h| { let l = h.to_ascii_lowercase(); l.starts_with("https://") || l.starts_with("http://") }).map(String::from) else { continue };
            if hits.iter().any(|h| h.url == url) || hits.len() >= RESULTS { continue; }
            hits.push(Hit { title: if text.is_empty() { url.clone() } else { text }, url, snippet: String::new() });
            last_ok = true;
        } else if last_ok {
            if let Some(h) = hits.last_mut() { if h.snippet.is_empty() { h.snippet = text; } }
            last_ok = false;
        }
    }
    Ok(hits)
}

// ---------- merging several sites' results (R1) ----------

/// The same page written differently is one page: `HTTPS://WWW.Site.com/a/?utm_source=x#top` and
/// `https://site.com/a` are equal. Case is kept in the path (paths can be case-sensitive).
pub fn same_page_key(url: &str) -> String {
    let u = url.trim();
    let (scheme_less, _) = match u.split_once("://") { Some((_, r)) => (r, ()), None => (u, ()) };
    let no_frag = scheme_less.split('#').next().unwrap_or("");
    let (host_path, query) = match no_frag.split_once('?') { Some((a, b)) => (a, Some(b)), None => (no_frag, None) };
    let (host, path) = match host_path.find('/') { Some(i) => (&host_path[..i], &host_path[i..]), None => (host_path, "") };
    let host = host.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).trim_end_matches('.').to_string();
    let host = host.strip_suffix(":443").or(host.strip_suffix(":80")).unwrap_or(&host).to_string();
    let path = path.trim_end_matches('/');
    let mut kept: Vec<&str> = query.unwrap_or("").split('&').filter(|kv| {
        let k = kv.split('=').next().unwrap_or("").to_ascii_lowercase();
        !kv.is_empty() && !k.starts_with("utm_") && !matches!(k.as_str(), "fbclid" | "gclid" | "msclkid" | "yclid" | "ref" | "ref_src")
    }).collect();
    kept.sort_unstable();
    if kept.is_empty() { format!("{host}{path}") } else { format!("{host}{path}?{}", kept.join("&")) }
}

/// Merge lists from several sites by "reciprocal rank fusion": a page scores 1/(60 + its place) on
/// every site that found it, so a page two sites agree on goes first, then the best single ones.
/// Ties keep the order the sites were asked in. Returns the merged list and how many pages
/// two or more sites found.
pub fn merge(lists: &[(&str, Vec<Hit>)], cap: usize) -> (Vec<Hit>, usize) {
    struct Row { hit: Hit, score: f64, sites: usize, first: usize, best_rank: usize }
    let mut rows: Vec<(String, Row)> = Vec::new();
    let mut order = 0;
    for (_, list) in lists {
        let mut seen_here: Vec<String> = Vec::new();
        for (rank, h) in list.iter().enumerate() {
            let key = same_page_key(&h.url);
            if seen_here.contains(&key) {
                // a site that lists a page twice counts once, but its longer summary is still kept
                if let Some((_, r)) = rows.iter_mut().find(|(k, _)| *k == key) {
                    if h.snippet.chars().count() > r.hit.snippet.chars().count() { r.hit.snippet = h.snippet.clone(); }
                }
                continue;
            }
            seen_here.push(key.clone());
            let s = 1.0 / (60.0 + rank as f64 + 1.0);
            if let Some((_, r)) = rows.iter_mut().find(|(k, _)| *k == key) {
                r.score += s;
                r.sites += 1;
                if rank < r.best_rank { r.best_rank = rank; if !h.title.is_empty() { r.hit.title = h.title.clone(); } }
                if h.snippet.chars().count() > r.hit.snippet.chars().count() { r.hit.snippet = h.snippet.clone(); }
            } else {
                rows.push((key, Row { hit: h.clone(), score: s, sites: 1, first: order, best_rank: rank }));
                order += 1;
            }
        }
    }
    rows.sort_by(|a, b| b.1.score.partial_cmp(&a.1.score).unwrap_or(std::cmp::Ordering::Equal).then(a.1.first.cmp(&b.1.first)));
    let both = rows.iter().filter(|(_, r)| r.sites >= 2).count();
    (rows.into_iter().take(cap).map(|(_, r)| r.hit).collect(), both)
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

/// What one search site gave: the number of results, or why it gave none.
pub type Outcome = Result<usize, SearchError>;

/// One search line's merged results, and what each site did (for "How it searched").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Merged {
    pub hits: Vec<Hit>,
    /// e.g. [("duckduckgo", Ok(8)), ("yahoo", Err(Blocked)), ("mojeek", Ok(7))]
    pub engines: Vec<(&'static str, Outcome)>,
    /// Pages that two or more sites found (they go first).
    pub both: usize,
}

/// Results kept from one merged search.
pub const MERGED: usize = 12;

fn one_engine(web: &dyn Web, url: &str, parse: fn(&str) -> Result<Vec<Hit>, SearchError>, blocked: fn(&str) -> bool) -> Result<Vec<Hit>, SearchError> {
    match web.get(url) {
        Err(e) => Err(SearchError::Offline(e)),
        Ok(g) if blocked(&g.body) => Err(SearchError::Blocked),
        Ok(g) if g.status == 200 => parse(&g.body),
        Ok(g) if matches!(g.status, 202 | 403 | 429 | 999) => Err(SearchError::Blocked),
        Ok(g) => Err(SearchError::Service(g.status.to_string())),
    }
}

/// Search one line (R1): DuckDuckGo and Yahoo side by side, merged. A site that blocks or fails is
/// replaced by Mojeek. When the sites find nothing, Wikipedia (same language, then English).
/// Errors: `Offline` only when every site was unreachable; `Blocked` when sites refused and nothing
/// else found anything; nothing found anywhere (with no refusal) is `Ok` with no results.
pub fn search(web: &dyn Web, query: &str, arabic: bool) -> Result<Merged, SearchError> {
    let (d, y) = std::thread::scope(|sc| {
        let d = sc.spawn(|| one_engine(web, &ddg_url(query, arabic), parse_ddg, is_blocked));
        let y = sc.spawn(|| one_engine(web, &yahoo_url(query), parse_yahoo, |_| false));
        (d.join().unwrap_or(Err(SearchError::Service("thread".into()))), y.join().unwrap_or(Err(SearchError::Service("thread".into()))))
    });
    let mut runs: Vec<(&'static str, Result<Vec<Hit>, SearchError>)> = vec![("duckduckgo", d), ("yahoo", y)];
    let failed = |r: &Result<Vec<Hit>, SearchError>| matches!(r, Err(SearchError::Blocked) | Err(SearchError::Service(_)));
    let all_offline = |runs: &[(&str, Result<Vec<Hit>, SearchError>)]| runs.iter().all(|(_, r)| matches!(r, Err(SearchError::Offline(_))));
    if all_offline(&runs) {
        return Err(runs.remove(0).1.unwrap_err());
    }
    // a site that refused or broke: Mojeek takes its place (once)
    if runs.iter().any(|(_, r)| failed(r)) {
        runs.push(("mojeek", one_engine(web, &mojeek_url(query, arabic), parse_mojeek, mojeek_blocked)));
    }
    let lists: Vec<(&'static str, Vec<Hit>)> = runs.iter().map(|(n, r)| (*n, r.clone().unwrap_or_default())).collect();
    let (mut hits, both) = merge(&lists, MERGED);
    let mut engines: Vec<(&'static str, Outcome)> = runs.iter().map(|(n, r)| (*n, r.as_ref().map(|h| h.len()).map_err(|e| e.clone()))).collect();
    if hits.is_empty() {
        for lang in if arabic { ["ar", "en"].as_slice() } else { ["en"].as_slice() } {
            let r = match web.get(&wiki_url(query, lang)) {
                Err(e) => Err(SearchError::Offline(e)),
                Ok(g) if g.status == 200 => parse_wiki(&g.body, lang),
                Ok(g) => Err(SearchError::Service(g.status.to_string())),
            };
            let found = r.as_ref().map(|h| !h.is_empty()).unwrap_or(false);
            engines.push((if *lang == "ar" { "wikipedia-ar" } else { "wikipedia" }, r.as_ref().map(|h| h.len()).map_err(|e| e.clone())));
            if found { hits = r.unwrap(); break; }
        }
    }
    if hits.is_empty() {
        if engines.iter().any(|(_, o)| *o == Err(SearchError::Blocked)) { return Err(SearchError::Blocked); }
        if engines.iter().all(|(_, o)| o.is_err()) {
            // nobody answered properly: a broken answer says more than "offline"
            let e = engines.iter().find(|(_, o)| matches!(o, Err(SearchError::Service(_)))).or(engines.first()).and_then(|(_, o)| o.clone().err());
            return Err(e.unwrap_or(SearchError::Service("nothing found".into())));
        }
    }
    Ok(Merged { hits, engines, both })
}

/// One page as plain text (web pages and plain text only; PDFs and downloads are not read here).
pub fn page(web: &dyn Web, url: &str) -> Option<String> {
    page_dated(web, url, None).map(|p| p.0)
}

/// A page's text and the date the page gives for itself (R4 B3; None when `today` is unknown,
/// since a date can only be checked against today).
pub fn page_dated(web: &dyn Web, url: &str, today: Option<crate::trust::Day>) -> Option<(String, Option<crate::trust::PageDate>)> {
    let g = web.get(url).ok()?;
    if g.status != 200 { return None; }
    if !(g.content_type.is_empty() || g.content_type.contains("html") || g.content_type.contains("text/plain")) { return None; }
    let t = page_text(&g.body, PAGE_CHARS);
    let d = today.and_then(|td| crate::trust::page_date(&g.body, url, td));
    (!t.is_empty()).then_some((t, d))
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
