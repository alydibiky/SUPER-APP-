//! Gmail sign-in and reading (GG2): the exact parts, checked by examples and by generators.
//! - PKCE matches the RFC 7636 example; the sign-in address asks exactly the permissions given, nothing else.
//! - What comes back to 127.0.0.1: 10,000 random answers (+ a held-out seed and a 2,500 sample every run), HARD mode
//!   with encoded letters, "+", Arabic, shuffled order, extra names, repeated names, other pages, wrong or missing
//!   state, POST, cut-off lines. A separate small oracle written here must agree on every one.
//! - Google's keys: the permissions must be exactly those asked (more or fewer → refused).
//! - Emails: 10,000 random Gmail messages (nested parts, HTML only, attachments that look like text, Arabic, CRLF,
//!   emoji) → exactly the from / subject / body / id the generator put in.
//! - Broken versions of the oracle rules are caught (the generator is not blind).

use base64::Engine as _;
use serde_json::{json, Value};
use std::collections::HashSet;
use superapp_desktop_lib::google::*;

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn n(&mut self, k: usize) -> usize { (self.next() % k as u64) as usize }
    fn chance(&mut self, pct: u64) -> bool { self.next() % 100 < pct }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T { &xs[self.n(xs.len())] }
}
fn b64(s: &[u8]) -> String { base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(s) }
fn enc_all(s: &str) -> String { s.bytes().map(|c| format!("%{c:02X}")).collect() }

#[test]
fn pkce_is_rfc_7636() {
    // RFC 7636 appendix B: this verifier gives this challenge
    let v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    let bytes: [u8; 32] = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(v).unwrap().try_into().unwrap();
    let p = pkce(&bytes);
    assert_eq!(p.verifier, v);
    assert_eq!(p.challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    let a = random32().unwrap();
    let b = random32().unwrap();
    assert_ne!(a, b, "fresh random every time");
}

#[test]
fn the_sign_in_asks_only_what_connections_allows() {
    let u = auth_url("123-abc.apps.googleusercontent.com", "http://127.0.0.1:53682", &["gmail.readonly"], "CH", "ST8");
    assert!(u.starts_with(AUTH));
    assert!(u.contains("scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fgmail.readonly&"), "{u}");
    assert!(!u.contains("gmail.send"));
    assert!(u.contains("code_challenge_method=S256") && u.contains("state=ST8") && u.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A53682"));
    let both = auth_url("c", "http://127.0.0.1:1", &["gmail.readonly", "gmail.send"], "CH", "S");
    assert!(both.contains("gmail.readonly%20https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fgmail.send"));
    assert!(may_open(&u) && GUIDE_PAGES.iter().all(|p| may_open(p)));
    for bad in ["https://evil.example/", "https://accounts.google.com/o/oauth2/v2/authx?a", "file:///C:/Windows", "https://console.cloud.google.com/billing"] {
        assert!(!may_open(bad), "{bad}");
    }
}

// ---------- what comes back to 127.0.0.1 ----------
#[derive(Debug, PartialEq)]
enum Want { Code(String), Refused(String), NotOurs }

/// The oracle: written from the rules, not from google.rs.
fn oracle(method: &str, path: &str, pairs: &[(String, String)], state: &str, broken: u8) -> Want {
    if method != "GET" || path != "/" { return Want::NotOurs; }
    let mut names = HashSet::new();
    if broken != 1 && pairs.iter().any(|(k, _)| !names.insert(k.clone())) { return Want::NotOurs; }
    let get = |k: &str| pairs.iter().find(|(a, _)| a == k).map(|(_, b)| b.clone());
    if broken != 2 && (state.is_empty() || get("state").as_deref() != Some(state)) { return Want::NotOurs; }
    if let Some(e) = get("error") { return Want::Refused(e.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(60).collect()); }
    match get("code") { Some(c) if !c.is_empty() && c.len() < 2048 => Want::Code(c), _ => Want::NotOurs }
}

fn back_case(seed: u64, hard: bool, broken: u8) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let state = if r.chance(3) { String::new() } else { b64(&r.next().to_le_bytes()) };
    let code = format!("4/0A{}", b64(&[r.next().to_le_bytes(), r.next().to_le_bytes()].concat()));
    let mut pairs: Vec<(String, String)> = vec![];
    match r.n(10) {
        0 => {}
        1 => pairs.push(("state".into(), state.clone())),
        2 => { pairs.push(("state".into(), b64(&r.next().to_le_bytes()))); pairs.push(("code".into(), code.clone())); }
        3 => { pairs.push(("state".into(), state.clone())); pairs.push(("error".into(), r.pick(&["access_denied", "invalid_scope", "access_denied<script>"]).to_string())); }
        4 => { pairs.push(("code".into(), code.clone())); }
        _ => { pairs.push(("state".into(), state.clone())); pairs.push(("code".into(), code.clone())); }
    }
    // what Google really adds to its answer (any of these, in any order), and sometimes more
    let extra: [(&str, &[&str]); 6] = [("scope", &["https://www.googleapis.com/auth/gmail.readonly", "email https://www.googleapis.com/auth/gmail.readonly"]),
        ("authuser", &["0", "1", "2"]), ("prompt", &["consent", "none"]), ("hd", &["example.com", "shayal.eg"]), ("iss", &["https://accounts.google.com"]), ("session_state", &["a1b2", "x y"])];
    for (k, vs) in extra.iter() { if r.chance(45) { pairs.push((k.to_string(), r.pick(vs).to_string())); } }
    for i in (1..pairs.len()).rev() { let j = r.n(i + 1); pairs.swap(i, j); }
    if hard {
        if r.chance(10) { pairs.push(("note".into(), "مرحبا ✓ a+b".into())); }
        if r.chance(8) { let k = pairs.get(r.n(pairs.len().max(1))).cloned().unwrap_or(("code".into(), "x".into())); pairs.push(k); }
        if r.chance(5) { pairs.push(("code".into(), String::new())); }
        for i in (1..pairs.len()).rev() { let j = r.n(i + 1); pairs.swap(i, j); }
    }
    let (method, path) = if hard && r.chance(8) { (*r.pick(&["POST", "HEAD", "get"]), "/") } else if hard && r.chance(8) { ("GET", *r.pick(&["/favicon.ico", "/x", "//"])) } else { ("GET", "/") };
    let mut how = String::new();
    let q = pairs.iter().map(|(k, v)| {
        // how a browser writes a value: safe letters as they are, a space as "+" (or %20), every other byte as %XX;
        // HARD: sometimes every byte as %XX
        let all = hard && r.chance(30);
        let plus = !(hard && r.chance(50));
        how.push(if all { 'A' } else if plus { 'p' } else { 'q' });
        let ev: String = if all { enc_all(v) } else {
            v.bytes().map(|c| match c {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => (c as char).to_string(),
                b' ' if plus => "+".to_string(),
                _ => format!("%{c:02X}"),
            }).collect()
        };
        format!("{k}={ev}")
    }).collect::<Vec<_>>().join("&");
    let target = if path == "/" && !pairs.is_empty() { format!("/?{q}") } else { path.to_string() };
    let mut line = format!("{method} {target} HTTP/1.1");
    if hard && r.chance(4) { line.truncate(r.n(line.len().max(1))); }
    // what the oracle sees is what the line really says after any cut
    let seen = {
        let mut it = line.split_whitespace();
        match (it.next(), it.next()) {
            (Some(m), Some(t)) => match t.strip_prefix("/?") {
                Some(qs) => {
                    let mut ps = vec![];
                    let mut ok = true;
                    for kv in qs.split('&') {
                        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
                        let d = |s: &str| -> Option<String> {
                            let b = s.as_bytes(); let mut o = vec![]; let mut i = 0;
                            while i < b.len() { match b[i] { b'%' => { o.push(u8::from_str_radix(std::str::from_utf8(b.get(i + 1..i + 3)?).ok()?, 16).ok()?); i += 3; } b'+' => { o.push(b' '); i += 1; } c => { o.push(c); i += 1; } } }
                            String::from_utf8(o).ok()
                        };
                        match (d(k), d(v)) { (Some(a), Some(b)) => ps.push((a, b)), _ => ok = false }
                    }
                    if ok { oracle(m, "/", &ps, &state, broken) } else { Want::NotOurs }
                }
                None => Want::NotOurs,
            },
            _ => Want::NotOurs,
        }
    };
    let got = match parse_back(&line, &state) { Back::Code(c) => Want::Code(c), Back::Refused(e) => Want::Refused(e), Back::NotOurs => Want::NotOurs };
    let cut = line.len() < format!("{method} {target} HTTP/1.1").len();
    let shape = format!("{method}|{path}|{}|{how}|{cut}|{}|{}", pairs.iter().map(|p| format!("{}{}", &p.0[..2.min(p.0.len())], p.1.len().min(3))).collect::<Vec<_>>().join(","), state.is_empty(), matches!(got, Want::Code(_)) as u8 * 2 + matches!(got, Want::Refused(_)) as u8);
    if got == seen { Ok(shape) } else { Err(format!("seed {seed}: {line:?} → {got:?}, want {seen:?}")) }
}

fn run(f: impl Fn(u64, bool) -> Result<String, String>, seeds: std::ops::Range<u64>) -> (usize, usize, f64, Option<String>) {
    let (mut pass, mut total, mut shapes, mut first) = (0, 0, HashSet::new(), None);
    for s in seeds { total += 1; match f(s, s % 2 == 0) { Ok(sig) => { pass += 1; shapes.insert(sig); } Err(e) => { first.get_or_insert(e); } } }
    (pass, total, shapes.len() as f64 * 100.0 / total as f64, first)
}

#[test]
fn back_10000_and_held_out() {
    for (name, seeds) in [("back", 1..10_001u64), ("back held-out", 7_000_001..7_010_001)] {
        let (p, t, sh, first) = run(|s, h| back_case(s, h, 0), seeds);
        println!("{name}: {p}/{t}, shapes {sh:.1}%");
        assert_eq!(p, t, "{first:?}");
        assert!(sh >= 60.0, "{name}: shapes {sh:.1}%");
    }
}
#[test]
fn back_sample_2500_every_run() {
    let s0 = 50_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500;
    let (p, t, _, first) = run(|s, h| back_case(s, h, 0), s0..s0 + 2_500);
    assert_eq!(p, t, "{first:?}");
}
#[test]
fn back_broken_rules_are_caught() {
    for b in [1u8, 2] {
        let (p, t, _, _) = run(|s, h| back_case(s, h, b), 1..2_501);
        assert!(p < t, "broken rule {b} not caught");
    }
}

#[test]
fn keys_must_be_exactly_the_permissions_asked() {
    let ok = json!({"access_token": "ya29.x", "refresh_token": "1//r", "expires_in": 3599, "scope": "https://www.googleapis.com/auth/gmail.readonly", "token_type": "Bearer"});
    let k = parse_keys(&ok, &["gmail.readonly"]).unwrap();
    assert_eq!((k.access.as_str(), k.refresh.as_deref(), k.seconds), ("ya29.x", Some("1//r"), 3599));
    let more = json!({"access_token": "a", "scope": "https://www.googleapis.com/auth/gmail.readonly https://www.googleapis.com/auth/gmail.send"});
    assert!(parse_keys(&more, &["gmail.readonly"]).unwrap_err().starts_with("scopes_differ"), "more than asked → refused");
    let fewer = json!({"access_token": "a", "scope": ""});
    assert!(parse_keys(&fewer, &["gmail.readonly"]).is_err(), "Ali unticked reading → refused");
    assert_eq!(parse_keys(&json!({"error": "invalid_grant"}), &["gmail.readonly"]).unwrap_err(), "google:invalid_grant");
    assert!(parse_keys(&json!({"scope": "https://www.googleapis.com/auth/gmail.readonly"}), &["gmail.readonly"]).is_err());
    let f = code_form("cid", "sec", "4/0Ax", "ver", "http://127.0.0.1:9");
    assert!(f.contains(&("code_verifier", "ver".into())) && f.contains(&("grant_type", "authorization_code".into())));
}

// ---------- emails ----------
const NAMES: [&str; 6] = ["Mona K. <mona@example.com>", "يوسف أحمد <youssef@example.com>", "sara@example.com", "\"Hany, R.\" <hany@example.org>", "Omar 🙂 <o@example.net>", ""];
const SUBJECTS: [&str; 6] = ["I was charged twice", "عايز امسح حسابي", "Re: budget screen empty", "", "ازاي اغير لون التطبيق؟ 🎨", "Fwd: RE: invoice #1250"];
const BODIES: [&str; 6] = ["Hello,\nI was charged twice this month.\nThanks", "السلام عليكم\nعايز امسح حسابي وكل البيانات", "The budget screen is empty after the update 😡", "a\n\nb", "Price 1,250 EGP ‏(مش متأكد)‏", "x"];

fn part(mime: &str, text: &str, file: &str) -> Value { json!({"mimeType": mime, "filename": file, "body": {"data": b64(text.as_bytes()), "size": text.len()}}) }

fn mail_case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
    // composed from random parts: a sender, a subject with or without Re:/Fwd:, 1–5 lines from a pool (Arabic, English, mixed)
    let from = *r.pick(&NAMES);
    let pre = *r.pick(&["", "Re: ", "Fwd: ", "RE: ", "رد: "]);
    let subject_s = format!("{pre}{}", r.pick(&SUBJECTS));
    let subject = subject_s.as_str();
    let n = 1 + r.n(5);
    let body_s = (0..n).map(|_| r.pick(&BODIES).to_string()).collect::<Vec<_>>().join("\n");
    let body = body_s.as_str();
    let body_sent = if hard && r.chance(40) { body.replace('\n', "\r\n") } else { body.to_string() };
    let id = format!("18c{:x}", r.next() >> 8);
    let shape = r.n(6);
    let html = format!("<html><head><style>p{{color:red}}</style></head><body>{}</body></html>", body.split('\n').map(|l| format!("<p>{}</p>", l.replace('&', "&amp;").replace('<', "&lt;"))).collect::<String>());
    let (payload, want_body) = match shape {
        0 => (json!({"mimeType": "text/plain", "body": {"data": b64(body_sent.as_bytes())}}), body.to_string()),
        1 => (json!({"mimeType": "multipart/alternative", "parts": [part("text/plain", &body_sent, ""), part("text/html", &html, "")]}), body.to_string()),
        2 => (json!({"mimeType": "multipart/mixed", "parts": [{"mimeType": "multipart/alternative", "parts": [part("text/html", &html, ""), part("text/plain", &body_sent, "")]}, part("application/pdf", "%PDF", "quote.pdf")]}), body.to_string()),
        3 => (json!({"mimeType": "text/html", "body": {"data": b64(html.as_bytes())}}), body.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")),
        4 => (json!({"mimeType": "multipart/mixed", "parts": [part("text/plain", "NOT THE BODY", "notes.txt"), part("text/plain", &body_sent, "")]}), body.to_string()),
        _ => (json!({"mimeType": "multipart/mixed", "parts": [part("image/png", "png", "a.png")]}), "snippet text".to_string()),
    };
    let mut headers = vec![json!({"name": "Subject", "value": subject}), json!({"name": "From", "value": from}), json!({"name": "Date", "value": "Thu, 10 Dec 2026 09:41:00 +0200"})];
    if hard && r.chance(30) { headers.insert(0, json!({"name": "X-Spam", "value": "no"})); }
    // generator fixed openly (2026-12-10): it first replaced headers[1], which was sometimes From, not Subject
    if hard && r.chance(20) { if let Some(i) = headers.iter().position(|h| h["name"] == "Subject") { headers[i] = json!({"name": "subject", "value": subject}); } }
    for i in (1..headers.len()).rev() { let j = r.n(i + 1); headers.swap(i, j); }
    let mut p = payload;
    p["headers"] = json!(headers);
    let ms = 1_765_352_460_000i64 + r.n(100_000_000) as i64;
    let v = json!({"id": id, "snippet": "snippet text", "internalDate": ms.to_string(), "payload": p});
    let m = parse_mail(&v).map_err(|e| format!("seed {seed}: {e}"))?;
    let want_at = jiff::Timestamp::from_millisecond(ms).unwrap().to_string();
    let want = Mail { id: id.clone(), from: from.trim().into(), subject: subject.trim().into(), body: want_body, at: want_at };
    if m == want { Ok(format!("{shape}|{from}|{pre}|{n}|{}|{}", subject_s.len() % 11, body.len() % 13)) } else { Err(format!("seed {seed}: {m:?} != {want:?}")) }
}

#[test]
fn mail_10000_and_held_out() {
    for (name, seeds) in [("mail", 1..10_001u64), ("mail held-out", 9_100_001..9_110_001)] {
        let (p, t, sh, first) = run(mail_case, seeds);
        println!("{name}: {p}/{t}, shapes {sh:.1}%");
        assert_eq!(p, t, "{first:?}");
    }
}
#[test]
fn mail_sample_2500_every_run() {
    let s0 = 60_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500;
    let (p, t, _, first) = run(mail_case, s0..s0 + 2_500);
    assert_eq!(p, t, "{first:?}");
}

#[test]
fn html_and_lists() {
    assert_eq!(html_text("<div>Hi&nbsp;Ali</div><br><script>x()</script><p>1 &lt; 2 &amp; 3</p>"), "Hi Ali\n1 < 2 & 3");
    assert_eq!(parse_list(&json!({"messages": [{"id": "a1"}, {"id": "b2"}], "resultSizeEstimate": 2})), vec!["a1", "b2"]);
    assert!(parse_list(&json!({"resultSizeEstimate": 0})).is_empty());
    assert!(list_url(None, 500).contains("maxResults=100&q=in%3Ainbox%20-from%3Ame%20newer_than%3A1d"));
    assert!(list_url(Some(1765352460), 20).ends_with("after%3A1765352460"));
}

/// The network, played: the order of calls, read-only, and an odd id never goes into an address.
struct Fake { calls: Vec<String> }
impl Http for Fake {
    fn post_form(&mut self, url: &str, form: &[(&'static str, String)]) -> Result<Value, String> {
        self.calls.push(format!("POST {url} {}", form.iter().find(|f| f.0 == "grant_type").unwrap().1));
        Ok(json!({"access_token": "short"}))
    }
    fn get(&mut self, url: &str, bearer: &str) -> Result<Value, String> {
        assert_eq!(bearer, "short");
        self.calls.push(format!("GET {url}"));
        if url.contains("/messages?") { return Ok(json!({"messages": [{"id": "abc123"}, {"id": "../../drafts"}]})); }
        Ok(json!({"id": "abc123", "payload": {"mimeType": "text/plain", "headers": [{"name": "From", "value": "Mona"}], "body": {"data": b64(b"hi")}}}))
    }
    fn post_json(&mut self, url: &str, _bearer: &str, _body: &Value) -> Result<Value, String> { self.calls.push(format!("POSTJSON {url}")); Ok(json!({})) }
}
#[test]
fn reading_is_refresh_then_list_then_each_read_only() {
    let mut f = Fake { calls: vec![] };
    let got = read_new(&mut f, "cid", "sec", "1//r", None, 10).unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!((got[0].from.as_str(), got[0].body.as_str()), ("Mona", "hi"));
    assert_eq!(f.calls.len(), 3, "{:#?}", f.calls);
    assert!(f.calls[0].starts_with("POST https://oauth2.googleapis.com/token refresh_token"));
    assert!(f.calls.iter().all(|c| !c.contains("drafts") && !c.contains("/send")), "{:#?}", f.calls);
}
