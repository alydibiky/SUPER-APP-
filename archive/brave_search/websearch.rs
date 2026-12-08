//! Web search through Brave's search service (Ali's pick P1, 2026-12-04: "they can see what I
//! searched for; they must not see or have access to my data; fast and accurate").
//!
//! What is sent: ONLY the search words (private parts already taken out by `web::without_private`),
//! with Ali's own key in a header. No chat, no files, no cookies, no login. Pages opened for the answer
//! are read as plain text, with size and time limits, and every answer lists them as sources.
//!
//! The parts that decide things (request, parsing, page text, the note for the model) are pure and
//! tested without any network; `search` and `fetch_page` only move bytes.

use std::io::Read;
use std::time::Duration;

pub const BRAVE_URL: &str = "https://api.search.brave.com/res/v1/web/search";
/// How many results to ask for, and how many pages to read fully.
pub const RESULTS: usize = 8;
pub const PAGES: usize = 3;
/// A page is read up to this size (bigger pages are cut, never loaded whole).
pub const PAGE_BYTES: u64 = 2 * 1024 * 1024;
/// Text kept from each page for the model.
pub const PAGE_CHARS: usize = 4_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchError {
    /// No key saved yet (Ali adds it in Settings → Internet).
    NoKey,
    /// The key was refused.
    BadKey,
    /// Too many searches too fast, or the month's credit is used up.
    Limit,
    /// No internet, or the service did not answer.
    Offline(String),
    /// The service answered something we can't read.
    Service(String),
}

impl SearchError {
    pub fn code(&self) -> &'static str {
        match self { Self::NoKey => "no_key", Self::BadKey => "bad_key", Self::Limit => "limit", Self::Offline(_) => "offline", Self::Service(_) => "service" }
    }
}

/// Percent-encode for a URL query (UTF-8; letters, digits and - _ . ~ kept).
pub fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The request address. `arabic`: ask for Arabic results first.
pub fn request_url(query: &str, arabic: bool) -> String {
    let q: String = query.split_whitespace().collect::<Vec<_>>().join(" ");
    let q: String = q.chars().take(400).collect(); // the service's limit is about 400 characters
    format!("{BRAVE_URL}?q={}&count={RESULTS}&search_lang={}&safesearch=moderate&extra_snippets=true", encode(&q), if arabic { "ar" } else { "en" })
}

/// Turn an HTTP status and body from the service into results or a clear error.
pub fn read_response(status: u16, body: &str) -> Result<Vec<Hit>, SearchError> {
    let code = serde_json::from_str::<serde_json::Value>(body).ok()
        .and_then(|v| v.pointer("/error/code").and_then(|c| c.as_str()).map(str::to_string))
        .unwrap_or_default();
    match (status, code.as_str()) {
        (_, "SUBSCRIPTION_TOKEN_INVALID") | (401 | 403, _) => return Err(SearchError::BadKey),
        (_, "RATE_LIMITED" | "QUOTA_LIMITED") | (429, _) => return Err(SearchError::Limit),
        (200, _) => {}
        (s, _) => return Err(SearchError::Service(format!("{s}"))),
    }
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| SearchError::Service(e.to_string()))?;
    let list = v.pointer("/web/results").and_then(|r| r.as_array()).cloned().unwrap_or_default();
    let mut hits = Vec::new();
    for r in list {
        let url = r.get("url").and_then(|u| u.as_str()).unwrap_or("").trim().to_string();
        if !(url.starts_with("https://") || url.starts_with("http://")) { continue; } // only real web pages
        let title = text_of(r.get("title").and_then(|t| t.as_str()).unwrap_or(""));
        let mut snippet = text_of(r.get("description").and_then(|t| t.as_str()).unwrap_or(""));
        if snippet.is_empty() {
            snippet = r.get("extra_snippets").and_then(|e| e.as_array()).and_then(|a| a.first()).and_then(|s| s.as_str()).map(text_of).unwrap_or_default();
        }
        if hits.iter().any(|h: &Hit| h.url == url) { continue; }
        hits.push(Hit { title: if title.is_empty() { url.clone() } else { title }, url, snippet });
    }
    Ok(hits)
}

fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" | "#39" => Some('\''), "nbsp" => Some(' '),
        n if n.starts_with("#x") || n.starts_with("#X") => u32::from_str_radix(&n[2..], 16).ok().and_then(char::from_u32),
        n if n.starts_with('#') => n[1..].parse::<u32>().ok().and_then(char::from_u32),
        _ => None,
    }
}

/// Plain text from a bit of HTML: tags dropped, entities decoded, spaces tidied.
pub fn text_of(html: &str) -> String {
    page_text(html, usize::MAX)
}

/// The visible text of a page: script, style, noscript, svg, template and head are skipped whole;
/// block tags become line breaks; entities are decoded; at most `limit` characters.
pub fn page_text(html: &str, limit: usize) -> String {
    const SKIP: &[&str] = &["script", "style", "noscript", "svg", "template", "head", "iframe"];
    const BLOCK: &[&str] = &["p", "div", "br", "li", "tr", "h1", "h2", "h3", "h4", "h5", "h6", "section", "article", "td", "th", "table", "ul", "ol", "header", "footer", "nav"];
    let mut out = String::new();
    let chars: Vec<char> = html.chars().collect();
    let mut i = 0;
    let mut skip_until: Option<String> = None;
    let push = |out: &mut String, c: char| {
        if c.is_whitespace() {
            if c == '\n' { while out.ends_with(' ') { out.pop(); } if !out.ends_with('\n') && !out.is_empty() { out.push('\n'); } }
            else if !out.ends_with(' ') && !out.ends_with('\n') && !out.is_empty() { out.push(' '); }
        } else { out.push(c); }
    };
    while i < chars.len() {
        if out.chars().count() >= limit { break; }
        // Inside script/style/…: jump straight to its own closing tag. Code there may hold `<` (a<b),
        // which must never be read as a tag.
        if let Some(w) = skip_until.take() {
            let close: Vec<char> = format!("</{w}").chars().collect();
            let found = (i..chars.len().saturating_sub(close.len() - 1))
                .find(|&k| chars[k..k + close.len()].iter().zip(&close).all(|(a, b)| a.to_ascii_lowercase() == *b));
            match found {
                Some(k) => { i = chars[k..].iter().position(|&c| c == '>').map_or(chars.len(), |p| k + p + 1); continue; }
                None => break, // never closed: the rest is hidden
            }
        }
        let c = chars[i];
        if c == '<' {
            // a comment
            if chars[i..].starts_with(&['<', '!', '-', '-']) {
                let mut j = i + 4;
                while j + 2 < chars.len() && !(chars[j] == '-' && chars[j + 1] == '-' && chars[j + 2] == '>') { j += 1; }
                i = (j + 3).min(chars.len());
                continue;
            }
            let end = chars[i..].iter().position(|&c| c == '>').map(|p| i + p);
            let Some(end) = end else { break }; // a cut-off tag at the end: stop
            let inner: String = chars[i + 1..end].iter().collect();
            let closing = inner.starts_with('/');
            let name: String = inner.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
            if let Some(w) = &skip_until {
                if closing && &name == w { skip_until = None; }
                i = end + 1;
                continue;
            }
            if !closing && SKIP.contains(&name.as_str()) && !inner.trim_end().ends_with('/') { skip_until = Some(name); i = end + 1; continue; }
            if BLOCK.contains(&name.as_str()) { push(&mut out, '\n'); } else { push(&mut out, ' '); }
            i = end + 1;
            continue;
        }
        if skip_until.is_some() { i += 1; continue; }
        if c == '&' {
            let semi = chars[i..].iter().take(12).position(|&c| c == ';').map(|p| i + p);
            if let Some(s) = semi {
                let name: String = chars[i + 1..s].iter().collect();
                if let Some(e) = entity(&name) { push(&mut out, e); i = s + 1; continue; }
            }
        }
        push(&mut out, c);
        i += 1;
    }
    let t: String = out.trim().chars().take(limit).collect();
    t.trim_end().to_string()
}

/// The note the model reads before answering: numbered sources, then the rule to cite them.
pub fn sources_note(query: &str, hits: &[Hit], pages: &[(usize, String)], when: &str) -> String {
    let mut s = format!("Web search results for \"{query}\", fetched {when}. Use them for facts that may have changed; cite sources as [1], [2]. If they don't answer the question, say so. Never invent a number that is not in them.\n");
    for (i, h) in hits.iter().enumerate() {
        s.push_str(&format!("\n[{}] {} — {}\n{}\n", i + 1, h.title, h.url, h.snippet));
        if let Some((_, text)) = pages.iter().find(|(k, _)| *k == i) {
            s.push_str(&format!("Page text: {text}\n"));
        }
    }
    s
}

fn agent(timeout_s: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(8)))
        .timeout_global(Some(Duration::from_secs(timeout_s)))
        .http_status_as_error(false)
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) SuperApp/0.1") // generic: no name, no account
        .build()
        .into()
}

/// Ask Brave. Sends only the words and the key; nothing else.
pub fn search(key: &str, query: &str, arabic: bool) -> Result<Vec<Hit>, SearchError> {
    if key.trim().is_empty() { return Err(SearchError::NoKey); }
    let resp = agent(15).get(&request_url(query, arabic))
        .header("Accept", "application/json")
        .header("X-Subscription-Token", key.trim())
        .call()
        .map_err(|e| SearchError::Offline(e.to_string()))?;
    let status = resp.status().as_u16();
    let mut body = String::new();
    resp.into_body().into_reader().take(4 * 1024 * 1024).read_to_string(&mut body).map_err(|e| SearchError::Offline(e.to_string()))?;
    read_response(status, &body)
}

/// Read one page as plain text (HTML only, at most 2 MB, 8 s). None if it can't be read.
pub fn fetch_page(url: &str) -> Option<String> {
    let resp = agent(8).get(url).header("Accept", "text/html").call().ok()?;
    if resp.status().as_u16() != 200 { return None; }
    let html_ok = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).is_none_or(|t| t.contains("html") || t.contains("text/plain"));
    if !html_ok { return None; } // PDFs, images, downloads are not read here
    let mut bytes = Vec::new();
    resp.into_body().into_reader().take(PAGE_BYTES).read_to_end(&mut bytes).ok()?;
    let text = page_text(&String::from_utf8_lossy(&bytes), PAGE_CHARS);
    (!text.is_empty()).then_some(text)
}
