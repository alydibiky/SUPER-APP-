//! Sites the agent may use (Ali's LC1, OK 2026-12-09; the websites source of the assistant, DU-U3).
//!
//! Ali signs in himself, once, in the app's own browser window; the agent then uses that sign-in (the browser keeps it
//! like any browser). A password is kept ONLY when he says "save my password for this site": Windows keeps it,
//! encrypted (Credential Manager), and the app's code (never the AI) types it, on that exact https site only
//! (the gate's `fill_saved_password`, LC9). This file is the exact part, without windows or Windows:
//! - the list of sites (an https address only; "parts.example.com" is read as https; http and look-alikes refused),
//! - when a site is checked (a time a day, Egypt time; if the laptop slept through it, once when it wakes, "ran late"),
//! - what changed on the page since the last look (new lines only; clocks and counters that tick don't count),
//! - the assistant's notice about it (the AI's one line is kept only if every number in it is on the page),
//! - the two small scripts the browser window runs: read the page's text, and type a saved password.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Mutex;

pub const MAX_SITES: usize = 50;
/// page text kept between looks (lines)
pub const MAX_LINES: usize = 3000;
/// changed lines shown to the AI and in the notice
pub const MAX_CHANGED: usize = 40;
/// characters read from a page
pub const MAX_TEXT: usize = 60_000;
/// a check that starts more than this after its time says "ran late"
pub const LATE_AFTER_MS: u64 = 30 * 60 * 1000;
/// where the page's text comes back (never a real address: `.invalid` can't exist, RFC 2606)
pub const RETURN_HOST: &str = "superapp-return.invalid";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Site {
    pub id: String,
    pub host: String,
    /// the page to open and check ("https://parts.example.com/orders")
    pub url: String,
    /// Ali's own name for it ("Supplier portal"); the host when he gave none
    pub name: String,
    pub added_ms: u64,
    /// the last time the page was seen signed in after Ali opened it himself
    #[serde(default)]
    pub signed_in_ms: Option<u64>,
    /// when Ali asked to save its password (the password itself is in Windows, never here)
    #[serde(default)]
    pub password_ms: Option<u64>,
    /// check every day at this minute, Egypt time (None: not watched)
    #[serde(default)]
    pub watch: Option<u32>,
    #[serde(default)]
    pub last_check_ms: u64,
    /// ok | changed | first | signed_out | failed: …
    #[serde(default)]
    pub last_status: String,
    #[serde(default)]
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct State { pub sites: Vec<Site>, #[serde(default)] pub n: u64 }

/// What a look at a page found (from the page-reading script).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Page { pub url: String, pub text: String, pub login_form: bool }

#[derive(Debug, Clone, PartialEq)]
pub enum Look {
    /// the first look: remembered, nothing told
    First,
    Same,
    Changed(Vec<String>),
    /// a sign-in form and no saved password: Ali needs to open it and sign in
    SignedOut,
    /// the page ended on another site (a redirect): nothing read, nothing told
    OtherSite(String),
}

// ---------- addresses ----------

/// What Ali typed → the https page to open. "parts.example.com/orders" → "https://parts.example.com/orders".
/// http, other ports, "user@host" and non-ASCII look-alike letters are refused (the gate's own `site_host`).
pub fn page_url(input: &str) -> Result<(String, String), &'static str> {
    let t: String = crate::action_gate::clean(input).trim().chars().filter(|c| !c.is_control()).collect();
    let t = t.trim();
    if t.is_empty() { return Err("empty"); }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("http://") { return Err("not_encrypted"); }
    let full = if lower.starts_with("https://") { t.to_string() } else if t.contains("://") { return Err("not_a_safe_https_address") } else { format!("https://{t}") };
    let host = crate::action_gate::site_host(&full).ok_or("not_a_safe_https_address")?;
    let rest = &full[8..];
    let path_at = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let path = &rest[path_at..];
    let path = path.split('#').next().unwrap_or("");
    if path.chars().any(|c| c.is_whitespace()) { return Err("not_a_safe_https_address"); }
    Ok((host.clone(), format!("https://{host}{}", if path.is_empty() { "/" } else { path })))
}

// ---------- when ----------

/// Today's check time (ms) for a watch minute, Egypt time.
pub fn slot_today(watch: u32, now: u64) -> u64 {
    let (d, _, _) = crate::duet::egypt(now);
    egypt_ms(d, watch.min(24 * 60 - 1)).unwrap_or(now)
}

fn egypt_ms(d: jiff::civil::Date, minute: u32) -> Option<u64> {
    let tz = jiff::tz::TimeZone::get("Africa/Cairo").unwrap_or_else(|_| jiff::tz::TimeZone::system());
    tz.to_timestamp(d.at((minute / 60) as i8, (minute % 60) as i8, 0, 0)).ok().map(|t| t.as_millisecond().max(0) as u64)
}

/// Is the site due now? Its time today has come and it wasn't checked since. If the laptop slept through it, the
/// next call (when it wakes) says yes once; `Some(true)` means "ran late". A site added after today's time waits for
/// tomorrow unless it was never checked (then its first look is taken now, quietly).
pub fn due(s: &Site, now: u64) -> Option<bool> {
    let w = s.watch?;
    if s.last_check_ms == 0 { return Some(false); }
    let slot = slot_today(w, now);
    if now < slot || s.last_check_ms >= slot { return None; }
    Some(now - slot > LATE_AFTER_MS)
}

// ---------- what changed ----------

/// One line as compared: invisible marks gone, Eastern digits read, spaces collapsed, lower case.
pub fn norm_line(s: &str) -> String { crate::duet_watch::norm(s).split_whitespace().collect::<Vec<_>>().join(" ") }

/// A line that only says what time it is, or how long ago ("Last updated 09:14:22", "5 minutes ago", "12/12/2026
/// 09:15") changes on every visit; it never counts as a change.
pub fn ticking(line: &str) -> bool {
    let l = norm_line(line);
    let words: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    if words.is_empty() { return true; }
    const TIME: &[&str] = &["last", "updated", "update", "refreshed", "as", "of", "at", "on", "now", "today", "time", "server",
        "ago", "seconds", "second", "minutes", "minute", "mins", "min", "hours", "hour", "hrs", "sec", "secs", "am", "pm", "just", "a", "an",
        "آخر", "تحديث", "منذ", "دقيقة", "دقائق", "ثانية", "ساعة", "الآن", "اليوم", "ص", "م"];
    // a clock (9:14), a date (12/12/2026, 2026-12-12) or a time word: a lone number ("48,450", a balance) is NOT ticking
    let b = l.as_bytes();
    let clock = (1..b.len().saturating_sub(1)).any(|i| b[i] == b':' && b[i - 1].is_ascii_digit() && b[i + 1].is_ascii_digit());
    let date = (1..b.len().saturating_sub(1)).filter(|&i| matches!(b[i], b'/' | b'-' | b'.') && b[i - 1].is_ascii_digit() && b[i + 1].is_ascii_digit()).count() >= 2;
    const SIGNAL: &[&str] = &["ago", "now", "updated", "update", "refreshed", "seconds", "second", "minutes", "minute", "mins", "min", "hours", "hour", "hrs", "sec", "secs",
        "منذ", "الآن", "تحديث", "دقيقة", "دقائق", "ثانية", "ساعة"];
    words.iter().all(|w| w.chars().all(|c| c.is_ascii_digit()) || TIME.contains(w)) && (clock || date || words.iter().any(|w| SIGNAL.contains(w)))
}

/// The page's text as lines to keep (cleaned, no empties, no ticking clocks, capped).
pub fn lines_of(text: &str) -> Vec<String> {
    text.chars().take(MAX_TEXT).collect::<String>().lines()
        .map(|l| crate::action_gate::clean(l).split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| l.chars().count() >= 2 && !ticking(l))
        .map(|l| l.chars().take(400).collect())
        .take(MAX_LINES).collect()
}

/// New lines (as Ali sees them), in page order: lines whose compared form wasn't there before, counted (a second
/// "Shipped" when there was one is new). Lines that moved or vanished are not news.
pub fn changed(old: &[String], new: &[String]) -> Vec<String> {
    let mut have: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for l in old { *have.entry(norm_line(l)).or_default() += 1; }
    let mut out = vec![];
    for l in new {
        let k = norm_line(l);
        match have.get_mut(&k) { Some(n) if *n > 0 => *n -= 1, _ => out.push(l.clone()) }
    }
    out
}

impl Site {
    /// Compare a fresh look with the last one and remember it. `saved_password`: a sign-in form isn't "signed out"
    /// when the app's code can sign in again (the desk tries that before looking).
    pub fn look(&mut self, p: &Page, now: u64) -> Look {
        self.last_check_ms = now;
        match crate::action_gate::site_host(&p.url) {
            Some(h) if h == self.host => {}
            other => { let h = other.unwrap_or_else(|| "not https".into()); self.last_status = format!("failed: ended on {h}"); return Look::OtherSite(h); }
        }
        if p.login_form { self.last_status = "signed_out".into(); return Look::SignedOut; }
        let new = lines_of(&p.text);
        if self.lines.is_empty() {
            self.lines = new;
            self.last_status = "first".into();
            return Look::First;
        }
        let ch = changed(&self.lines, &new);
        self.lines = new;
        if ch.is_empty() { self.last_status = "ok".into(); Look::Same } else { self.last_status = "changed".into(); Look::Changed(ch.into_iter().take(MAX_CHANGED).collect()) }
    }
}

// ---------- the notice ----------

pub const SUMMARY: &str = "These lines are new on a website the business owner follows. Say in ONE short line (under 120 \
letters) what changed that matters to him, using only words and numbers from the lines. If nothing matters (adverts, \
menus, cookie banners), answer exactly: nothing. Answer with the line only.";

/// The assistant's notice. The AI's line is used only if every number in it is in the changed lines (code check,
/// like Gmail's); else the first changed lines as they are.
pub fn notice(s: &Site, ch: &[String], ai: Option<&str>) -> Option<crate::duet::New> {
    if ch.is_empty() { return None; }
    let src = ch.join("\n");
    let ai = ai.map(|a| crate::action_gate::clean(a).trim().trim_matches(['"', '“', '”']).lines().next().unwrap_or("").trim().to_string());
    if ai.as_deref().map(|a| a.eq_ignore_ascii_case("nothing") || a.eq_ignore_ascii_case("nothing.")).unwrap_or(false) { return None; }
    let page = crate::duet_watch::norm(&src).replace(',', "");
    let nums = |t: &str| crate::duet_watch::norm(t).replace(',', "").split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(String::from).collect::<Vec<_>>();
    let line = match ai {
        Some(a) if !a.is_empty() && a.chars().count() <= 200 && nums(&a).iter().all(|n| page.contains(n.as_str())) => a,
        _ => ch.iter().take(3).cloned().collect::<Vec<_>>().join(" · "),
    };
    let line: String = line.chars().take(160).collect();
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for l in ch { h.update(norm_line(l).as_bytes()); h.update(b"\n"); }
    let fp: String = h.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect();
    Some(crate::duet::New { source: "web".into(), key: format!("web:{}:{fp}", s.host), kind: "web_change".into(), who: s.name.clone(),
        title: format!("{} changed", s.name), detail: line, open: s.url.clone(), days: None, urgent: false, prepared: None })
}

pub fn signed_out_notice(s: &Site, today: &str) -> crate::duet::New {
    crate::duet::New { source: "web".into(), key: format!("web:{}:signed_out:{today}", s.host), kind: "web_change".into(), who: s.name.clone(),
        title: format!("Signed out of {}", s.name), detail: "Open it and sign in once; I'll check it at its time again.".into(),
        open: s.url.clone(), days: None, urgent: false, prepared: None }
}

// ---------- the two scripts the browser window runs ----------

/// Reads the page and sends its text back by asking to open `https://superapp-return.invalid/<nonce>#<json>`; the
/// app stops that navigation and reads the address (the window itself has no way to call the app: no permissions).
pub fn read_script(nonce: &str) -> String {
    let n = serde_json::to_string(nonce).unwrap_or_else(|_| "\"\"".into());
    format!(r#"(function(){{try{{var vis=function(e){{var r=e.getBoundingClientRect();return r.width>0&&r.height>0&&getComputedStyle(e).visibility!=='hidden';}};
var pw=Array.prototype.some.call(document.querySelectorAll('input[type=password]'),vis);
var t=(document.body&&document.body.innerText||'').slice(0,{MAX_TEXT});t=t.toWellFormed?t.toWellFormed():t.replace(/[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(^|[^\uD800-\uDBFF])[\uDC00-\uDFFF]/g,'$1\uFFFD');
location.href='https://{RETURN_HOST}/'+{n}+'#'+encodeURIComponent(JSON.stringify({{u:location.href,t:t,p:pw}}));}}catch(e){{}}}})();"#)
}

/// The address the page asked to open → what it read, only for this check's nonce.
pub fn read_return(url: &str, nonce: &str) -> Option<Page> {
    let rest = url.strip_prefix("https://")?.strip_prefix(RETURN_HOST)?.strip_prefix('/')?;
    let (n, frag) = rest.split_once('#')?;
    if n != nonce || nonce.len() < 16 { return None; }
    let v: Value = serde_json::from_str(&pct_decode(frag)?).ok()?;
    Some(Page { url: v["u"].as_str()?.to_string(), text: v["t"].as_str().unwrap_or("").chars().take(MAX_TEXT).collect(), login_form: v["p"].as_bool().unwrap_or(false) })
}

fn pct_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let h = std::str::from_utf8(b.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(h, 16).ok()?);
            i += 3;
        } else { out.push(b[i]); i += 1; }
    }
    String::from_utf8(out).ok()
}

/// Types the saved user name and password into the visible sign-in form, like a person would (so the page's own
/// checks see it), and presses its sign-in button only when `press` (the scheduled check; when Ali is looking, he
/// presses it). Both values go in as JSON strings, so no quote or `</script>` in a password can break out.
pub fn fill_script(user: &str, password: &str, press: bool) -> String {
    let u = serde_json::to_string(user).unwrap_or_else(|_| "\"\"".into());
    let p = serde_json::to_string(password).unwrap_or_else(|_| "\"\"".into());
    format!(r#"(function(){{var U={u},P={p};var vis=function(e){{var r=e.getBoundingClientRect();return r.width>0&&r.height>0;}};
var pw=Array.prototype.filter.call(document.querySelectorAll('input[type=password]'),vis)[0];if(!pw)return;
var set=function(e,v){{var d=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value');d.set.call(e,v);e.dispatchEvent(new Event('input',{{bubbles:true}}));e.dispatchEvent(new Event('change',{{bubbles:true}}));}};
var all=Array.prototype.filter.call(document.querySelectorAll('input'),vis);var i=all.indexOf(pw),us=null;
for(var k=i-1;k>=0;k--){{var t=(all[k].type||'text').toLowerCase();if(t==='text'||t==='email'||t==='tel'){{us=all[k];break;}}}}
if(us&&U)set(us,U);set(pw,P);P=null;
if({press}){{var f=pw.form;var b=f&&f.querySelector('button[type=submit],input[type=submit],button:not([type])');if(b)b.click();else if(f&&f.requestSubmit)f.requestSubmit();}}}})();"#)
}

// ---------- the kept list ----------

pub struct Sites { file: Option<PathBuf>, st: Mutex<State> }

impl Sites {
    pub fn open(file: Option<PathBuf>) -> Self {
        let st = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { file, st: Mutex::new(st) }
    }
    fn keep(&self, s: &State) {
        let Some(f) = &self.file else { return };
        if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
        if let Ok(b) = serde_json::to_vec_pretty(s) { let _ = crate::phone_app::write_atomic(f, &b); }
    }
    pub fn list(&self) -> Vec<Site> { self.st.lock().unwrap().sites.clone() }
    pub fn get(&self, id_or_host: &str) -> Option<Site> {
        self.st.lock().unwrap().sites.iter().find(|s| s.id == id_or_host || s.host == id_or_host).cloned()
    }

    /// Add a site (or return the one already there for that host; a new page or name updates it).
    pub fn add(&self, input: &str, name: &str, watch: Option<u32>, now: u64) -> Result<Site, &'static str> {
        let (host, url) = page_url(input)?;
        if watch.is_some_and(|w| w >= 24 * 60) { return Err("bad_time"); }
        let name: String = crate::action_gate::clean(name).split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect();
        let mut s = self.st.lock().unwrap();
        if let Some(x) = s.sites.iter_mut().find(|x| x.host == host) {
            if !name.is_empty() { x.name = name; }
            if x.url != url { x.url = url; x.lines.clear(); x.last_check_ms = 0; }
            if watch.is_some() { x.watch = watch; }
            let out = x.clone();
            self.keep(&s);
            return Ok(out);
        }
        if s.sites.len() >= MAX_SITES { return Err("too_many"); }
        s.n += 1;
        let site = Site { id: format!("s{now}-{}", s.n), host: host.clone(), url, name: if name.is_empty() { host } else { name }, added_ms: now,
            signed_in_ms: None, password_ms: None, watch, last_check_ms: 0, last_status: String::new(), lines: vec![] };
        s.sites.push(site.clone());
        self.keep(&s);
        Ok(site)
    }
    pub fn remove(&self, id: &str) -> Option<Site> {
        let mut s = self.st.lock().unwrap();
        let i = s.sites.iter().position(|x| x.id == id)?;
        let out = s.sites.remove(i);
        self.keep(&s);
        Some(out)
    }
    pub fn update(&self, id: &str, f: impl FnOnce(&mut Site)) -> Option<Site> {
        let mut s = self.st.lock().unwrap();
        let x = s.sites.iter_mut().find(|x| x.id == id)?;
        f(x);
        let out = x.clone();
        self.keep(&s);
        Some(out)
    }
    /// The list for the screen: no page text.
    pub fn view(&self) -> Vec<Value> {
        self.list().into_iter().map(|s| serde_json::json!({ "id": s.id, "host": s.host, "url": s.url, "name": s.name, "added_ms": s.added_ms,
            "signed_in_ms": s.signed_in_ms, "password_ms": s.password_ms, "watch": s.watch, "last_check_ms": s.last_check_ms, "last_status": s.last_status })).collect()
    }
}
