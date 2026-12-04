//! Reading the web as plain text, for the free search (`freesearch`) and the research loop.
//! (The Brave client that used to live here is archived in `archive/brave_search/`, Ali 2026-12-04.)
//!
//! Pure parts (page text, the note for the model) are tested without any network; `fetch_page`
//! only moves bytes, with size and time limits.

use std::time::Duration;

/// How many pages to read fully in one round (deep research reads more: `freesearch::DEEP_PAGES`).
pub const PAGES: usize = 4;
/// A page is read up to this size (bigger pages are cut, never loaded whole).
pub const PAGE_BYTES: u64 = 2 * 1024 * 1024;
/// Text kept from each page for the model.
pub const PAGE_CHARS: usize = 20_000; // the research loop then keeps only the parts that answer

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchError {
    /// No internet, or the site did not answer.
    Offline(String),
    /// The search site refused automatic searching for now (a "are you a robot?" page).
    Blocked,
    /// The site answered something we can't read.
    Service(String),
}

impl SearchError {
    pub fn code(&self) -> &'static str {
        match self { Self::Offline(_) => "offline", Self::Blocked => "blocked", Self::Service(_) => "service" }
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

pub fn agent(timeout_s: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(8)))
        .timeout_global(Some(Duration::from_secs(timeout_s)))
        .http_status_as_error(false)
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) SuperApp/0.1") // generic: no name, no account
        .build()
        .into()
}
