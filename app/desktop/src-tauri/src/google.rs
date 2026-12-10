//! Gmail sign-in and reading (Ali's GG2, Connections U9; page `mockups/phone_gmail_combined.html`, GG-U1…U6).
//!
//! Google's own way for a desktop app (OAuth 2.0 for installed apps, with PKCE and a loopback address):
//! 1. Ali makes a "Super App" registration in his Google Cloud (the in-app guide, 6 steps) and pastes its Client ID
//!    and secret; both are kept in Windows Credential Manager (GG-U3), never in a file.
//! 2. Connect: the app listens on 127.0.0.1 (this computer only) and opens Google's sign-in in the browser, asking
//!    only the permissions Connections allows right now (reading: `gmail.readonly`; sending is its own switch, CN4).
//! 3. Google sends the browser back to 127.0.0.1 with a one-time code; the app checks it is the answer to *its*
//!    question (`state`), swaps the code for a key (PKCE proves it is the same app that asked), and checks Google
//!    gave exactly the permissions asked — never more. The long key goes to Credential Manager.
//! 4. Reading: a short key from the long one, then the Gmail API, read-only.
//!
//! Everything that must be exact is a plain function here with its tests; the network is behind `Http`.

use base64::Engine as _;
use serde_json::Value;

pub const AUTH: &str = "https://accounts.google.com/o/oauth2/v2/auth";
pub const TOKEN: &str = "https://oauth2.googleapis.com/token";
pub const GMAIL: &str = "https://gmail.googleapis.com/gmail/v1/users/me";
const SCOPE_BASE: &str = "https://www.googleapis.com/auth/";

/// The only web pages the app opens for the guide and the sign-in (GG-U2, GG-U4).
pub const GUIDE_PAGES: [&str; 6] = [
    "https://console.cloud.google.com/projectcreate",
    "https://console.cloud.google.com/apis/library/gmail.googleapis.com",
    "https://console.cloud.google.com/auth/branding",
    "https://console.cloud.google.com/auth/audience",
    "https://console.cloud.google.com/auth/clients/create",
    "https://console.cloud.google.com/auth/clients",
];
pub fn may_open(url: &str) -> bool {
    GUIDE_PAGES.contains(&url) || (url.starts_with(AUTH) && url[AUTH.len()..].starts_with('?'))
}

fn b64url(b: &[u8]) -> String { base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b) }

/// PKCE: a secret word kept here, and its fingerprint sent to Google first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pkce { pub verifier: String, pub challenge: String }
pub fn pkce(random: &[u8; 32]) -> Pkce {
    use sha2::{Digest, Sha256};
    let verifier = b64url(random); // 43 letters from A–Z a–z 0–9 - _ (RFC 7636 asks 43–128)
    let challenge = b64url(&Sha256::digest(verifier.as_bytes()));
    Pkce { verifier, challenge }
}

/// Fresh random bytes from the operating system (never a clock or a counter).
pub fn random32() -> Result<[u8; 32], String> {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}

fn enc(s: &str) -> String {
    s.bytes().map(|c| match c {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (c as char).to_string(),
        _ => format!("%{c:02X}"),
    }).collect()
}
fn dec(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' => { let h = std::str::from_utf8(b.get(i + 1..i + 3)?).ok()?; out.push(u8::from_str_radix(h, 16).ok()?); i += 3; }
            b'+' => { out.push(b' '); i += 1; }
            c => { out.push(c); i += 1; }
        }
    }
    String::from_utf8(out).ok()
}

/// The Google permission names for the short ones Connections uses ("gmail.readonly").
pub fn scope_urls(scopes: &[&str]) -> Vec<String> { scopes.iter().map(|s| format!("{SCOPE_BASE}{s}")).collect() }

/// Google's sign-in address for exactly these permissions.
pub fn auth_url(client_id: &str, redirect: &str, scopes: &[&str], challenge: &str, state: &str) -> String {
    let scope = scope_urls(scopes).join(" ");
    let q = [("client_id", client_id), ("redirect_uri", redirect), ("response_type", "code"), ("scope", scope.as_str()),
        ("code_challenge", challenge), ("code_challenge_method", "S256"), ("state", state), ("access_type", "offline"), ("prompt", "consent")];
    format!("{AUTH}?{}", q.iter().map(|(k, v)| format!("{k}={}", enc(v))).collect::<Vec<_>>().join("&"))
}

/// What came back to 127.0.0.1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Back {
    /// the one-time code, for our own question
    Code(String),
    /// Ali pressed Cancel or Google refused (Google's own word, e.g. "access_denied")
    Refused(String),
    /// not an answer to our question (another page, a wrong or missing state): ignored, never used
    NotOurs,
}
/// Read the first line of the browser's request ("GET /?state=…&code=… HTTP/1.1").
pub fn parse_back(request_line: &str, state: &str) -> Back {
    let mut it = request_line.split_whitespace();
    let (Some("GET"), Some(target)) = (it.next(), it.next()) else { return Back::NotOurs };
    let Some(query) = target.strip_prefix("/?") else { return Back::NotOurs };
    let mut got: std::collections::BTreeMap<String, String> = Default::default();
    for kv in query.split('&') {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        let (Some(k), Some(v)) = (dec(k), dec(v)) else { return Back::NotOurs };
        if got.insert(k, v).is_some() { return Back::NotOurs; } // a name twice: someone is playing games
    }
    if state.is_empty() || got.get("state").map(String::as_str) != Some(state) { return Back::NotOurs; }
    if let Some(e) = got.get("error") { return Back::Refused(e.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(60).collect()); }
    match got.get("code") { Some(c) if !c.is_empty() && c.len() < 2048 => Back::Code(c.clone()), _ => Back::NotOurs }
}

/// The form that swaps the code for keys.
pub fn code_form(client_id: &str, secret: &str, code: &str, verifier: &str, redirect: &str) -> Vec<(&'static str, String)> {
    vec![("client_id", client_id.into()), ("client_secret", secret.into()), ("code", code.into()), ("code_verifier", verifier.into()),
        ("redirect_uri", redirect.into()), ("grant_type", "authorization_code".into())]
}
/// The form that gets a short key from the long one.
pub fn refresh_form(client_id: &str, secret: &str, refresh: &str) -> Vec<(&'static str, String)> {
    vec![("client_id", client_id.into()), ("client_secret", secret.into()), ("refresh_token", refresh.into()), ("grant_type", "refresh_token".into())]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keys { pub access: String, pub refresh: Option<String>, pub seconds: u64, pub scopes: Vec<String> }
/// Google's answer with the keys; the permissions it gave must be exactly the ones asked (never more, none missing).
pub fn parse_keys(v: &Value, asked: &[&str]) -> Result<Keys, String> {
    if let Some(e) = v.get("error").and_then(Value::as_str) { return Err(format!("google:{e}")); }
    let access = v.get("access_token").and_then(Value::as_str).filter(|s| !s.is_empty()).ok_or("no_access_key")?.to_string();
    let refresh = v.get("refresh_token").and_then(Value::as_str).map(str::to_string);
    let seconds = v.get("expires_in").and_then(Value::as_u64).unwrap_or(0);
    let mut scopes: Vec<String> = v.get("scope").and_then(Value::as_str).unwrap_or("").split_whitespace().map(str::to_string).collect();
    scopes.sort();
    scopes.dedup();
    let mut want = scope_urls(asked);
    want.sort();
    if scopes != want { return Err(format!("scopes_differ:{}", scopes.join(" "))); }
    Ok(Keys { access, refresh, seconds, scopes })
}

/// One email, as the support board takes it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Mail { pub id: String, pub from: String, pub subject: String, pub body: String, pub at: String }

fn header(h: &[Value], name: &str) -> String {
    h.iter().find(|x| x.get("name").and_then(Value::as_str).is_some_and(|n| n.eq_ignore_ascii_case(name)))
        .and_then(|x| x.get("value")).and_then(Value::as_str).unwrap_or("").trim().to_string()
}
fn data_of(p: &Value) -> Option<String> {
    let d = p.get("body")?.get("data")?.as_str()?;
    let raw = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(d.trim_end_matches('=')).ok()?;
    Some(String::from_utf8_lossy(&raw).into_owned())
}
/// The first part of this mime type, depth first (Gmail nests multipart/alternative inside multipart/mixed).
fn find_part(p: &Value, mime: &str) -> Option<String> {
    let m = p.get("mimeType").and_then(Value::as_str).unwrap_or("");
    let is_file = p.get("filename").and_then(Value::as_str).is_some_and(|f| !f.is_empty());
    if m.eq_ignore_ascii_case(mime) && !is_file { if let Some(t) = data_of(p) { return Some(t); } }
    p.get("parts").and_then(Value::as_array).into_iter().flatten().find_map(|c| find_part(c, mime))
}
/// HTML to plain words: tags out, the common character names back, spaces tidied (only when no plain text exists).
pub fn html_text(h: &str) -> String {
    let mut out = String::with_capacity(h.len());
    let mut in_tag = false;
    let mut skip = false; // inside <style> or <script>
    let low = h.to_ascii_lowercase();
    let b = h.char_indices().collect::<Vec<_>>();
    let mut i = 0;
    while i < b.len() {
        let (at, c) = b[i];
        if c == '<' {
            let rest = &low[at..];
            if rest.starts_with("<style") || rest.starts_with("<script") { skip = true; }
            if rest.starts_with("</style") || rest.starts_with("</script") { skip = false; }
            if rest.starts_with("<br") || rest.starts_with("<p") || rest.starts_with("</p") || rest.starts_with("<div") || rest.starts_with("</div") || rest.starts_with("<li") { out.push('\n'); }
            in_tag = true;
        } else if c == '>' && in_tag { in_tag = false; }
        else if !in_tag && !skip { out.push(c); }
        i += 1;
    }
    let out = out.replace("&nbsp;", " ").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&");
    out.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}
/// One Gmail message (format=full) → the board's email. Plain text first, else the HTML's words, else Gmail's snippet.
pub fn parse_mail(v: &Value) -> Result<Mail, String> {
    let id = v.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()).ok_or("no_id")?.to_string();
    let p = v.get("payload").ok_or("no_payload")?;
    let h = p.get("headers").and_then(Value::as_array).cloned().unwrap_or_default();
    let body = find_part(p, "text/plain").or_else(|| find_part(p, "text/html").map(|t| html_text(&t)))
        .unwrap_or_else(|| v.get("snippet").and_then(Value::as_str).unwrap_or("").to_string());
    let at = v.get("internalDate").and_then(Value::as_str).and_then(|s| s.parse::<i64>().ok())
        .and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok()).map(|t| t.to_string()).unwrap_or_default();
    Ok(Mail { id, from: header(&h, "From"), subject: header(&h, "Subject"), body: body.replace("\r\n", "\n"), at })
}
/// The ids in a messages.list answer.
pub fn parse_list(v: &Value) -> Vec<String> {
    v.get("messages").and_then(Value::as_array).into_iter().flatten().filter_map(|m| m.get("id")?.as_str()).map(str::to_string).collect()
}
/// The search for new support emails: the inbox, newer than the last read (a day at first), never Ali's own sent mail.
pub fn list_url(after_unix: Option<i64>, max: u32) -> String {
    let q = match after_unix { Some(t) => format!("in:inbox -from:me after:{t}"), None => "in:inbox -from:me newer_than:1d".into() };
    format!("{GMAIL}/messages?maxResults={}&q={}", max.clamp(1, 100), enc(&q))
}

/// The network, so the rules above are tested without Google.
pub trait Http {
    fn post_form(&mut self, url: &str, form: &[(&'static str, String)]) -> Result<Value, String>;
    fn get(&mut self, url: &str, bearer: &str) -> Result<Value, String>;
    /// Only for sending one email Ali approved (Connections' one approval, then this call).
    fn post_json(&mut self, url: &str, bearer: &str, body: &Value) -> Result<Value, String>;
}
pub struct Web;
impl Http for Web {
    fn post_form(&mut self, url: &str, form: &[(&'static str, String)]) -> Result<Value, String> {
        let pairs: Vec<(&str, &str)> = form.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let r = ureq::post(url).config().http_status_as_error(false).build().send_form(pairs).map_err(|e| e.to_string())?;
        let t = r.into_body().read_to_string().map_err(|e| e.to_string())?;
        serde_json::from_str(&t).map_err(|e| e.to_string())
    }
    fn get(&mut self, url: &str, bearer: &str) -> Result<Value, String> {
        let r = ureq::get(url).header("Authorization", &format!("Bearer {bearer}")).config().http_status_as_error(false).build().call().map_err(|e| e.to_string())?;
        let st = r.status().as_u16();
        let t = r.into_body().read_to_string().map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_str(&t).map_err(|e| e.to_string())?;
        if st >= 400 { return Err(format!("gmail_{st}")); }
        Ok(v)
    }
    fn post_json(&mut self, url: &str, bearer: &str, body: &Value) -> Result<Value, String> {
        let r = ureq::post(url).header("Authorization", &format!("Bearer {bearer}")).header("Content-Type", "application/json")
            .config().http_status_as_error(false).build().send(body.to_string()).map_err(|e| e.to_string())?;
        let st = r.status().as_u16();
        let t = r.into_body().read_to_string().map_err(|e| e.to_string())?;
        if st >= 400 { return Err(format!("gmail_{st}")); }
        Ok(serde_json::from_str(&t).unwrap_or(Value::Null))
    }
}

/// Read new support emails: a short key from the long one, the list, then each email (read-only).
pub fn read_new(http: &mut dyn Http, client_id: &str, secret: &str, refresh: &str, after_unix: Option<i64>, max: u32) -> Result<Vec<Mail>, String> {
    let k = http.post_form(TOKEN, &refresh_form(client_id, secret, refresh))?;
    if let Some(e) = k.get("error").and_then(Value::as_str) { return Err(format!("google:{e}")); }
    let access = k.get("access_token").and_then(Value::as_str).ok_or("no_access_key")?.to_string();
    let ids = parse_list(&http.get(&list_url(after_unix, max), &access)?);
    let mut out = Vec::new();
    for id in ids.iter().take(max as usize) {
        if !id.chars().all(|c| c.is_ascii_alphanumeric()) { continue; } // only Gmail's own ids go into an address
        out.push(parse_mail(&http.get(&format!("{GMAIL}/messages/{id}?format=full"), &access)?)?);
    }
    Ok(out)
}
