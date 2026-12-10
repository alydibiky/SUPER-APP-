//! Gmail in the app (Ali's GG2, GG-U1…U6): the guide's progress, the keys in Windows Credential Manager, the sign-in
//! through the browser, and the real mailbox behind the support board. The rules live in `google.rs` (tested) and in
//! `connections.rs` (what may happen); this file only joins them to Windows and the network.
//!
//! Keys (GG-U3): the Client ID + secret Ali pasted, and Google's long key, are kept in Windows Credential Manager under
//! "SuperApp/google/…", never in a file. Disconnect (GG-U6) removes Google's key.

use crate::connections::{Card, ConnDesk, Connections, KeyStore, State};
use crate::google::{self, Back, Http, Web};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const CLIENT: &str = "SuperApp/google/client";
const GMAIL_KEY: &str = "SuperApp/google/gmail";
/// How long the app waits for Ali to finish Google's sign-in in the browser.
const SIGN_IN_WAIT: Duration = Duration::from_secs(300);

/// A small named secret store: Windows Credential Manager on the PC, memory elsewhere (tests, Linux builds).
pub trait Secrets: Send + Sync {
    fn get(&self, name: &str) -> Option<String>;
    fn set(&self, name: &str, value: &str) -> Result<(), String>;
    fn remove(&self, name: &str);
}

#[derive(Default)]
pub struct MemSecrets(pub std::sync::Mutex<std::collections::BTreeMap<String, String>>);
impl Secrets for MemSecrets {
    fn get(&self, name: &str) -> Option<String> { self.0.lock().unwrap_or_else(|e| e.into_inner()).get(name).cloned() }
    fn set(&self, name: &str, value: &str) -> Result<(), String> { self.0.lock().unwrap_or_else(|e| e.into_inner()).insert(name.into(), value.into()); Ok(()) }
    fn remove(&self, name: &str) { self.0.lock().unwrap_or_else(|e| e.into_inner()).remove(name); }
}

#[cfg(windows)]
pub struct WinSecrets;
#[cfg(windows)]
impl WinSecrets {
    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
}
#[cfg(windows)]
impl Secrets for WinSecrets {
    fn get(&self, name: &str) -> Option<String> {
        use windows_sys::Win32::Security::Credentials::{CredFree, CredReadW, CREDENTIALW, CRED_TYPE_GENERIC};
        let n = Self::wide(name);
        let mut p: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY: `n` is NUL-terminated UTF-16 alive for the call; Windows' buffer is only read, then freed.
        unsafe {
            if CredReadW(n.as_ptr(), CRED_TYPE_GENERIC, 0, &mut p) == 0 || p.is_null() { return None; }
            let c = &*p;
            let blob = std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize).to_vec();
            CredFree(p as *const core::ffi::c_void);
            String::from_utf8(blob).ok()
        }
    }
    fn set(&self, name: &str, value: &str) -> Result<(), String> {
        use windows_sys::Win32::Security::Credentials::{CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC};
        let mut n = Self::wide(name);
        let mut user = Self::wide("Super App");
        let mut blob = value.as_bytes().to_vec();
        let c = CREDENTIALW { Type: CRED_TYPE_GENERIC, TargetName: n.as_mut_ptr(), CredentialBlobSize: blob.len() as u32, CredentialBlob: blob.as_mut_ptr(), Persist: CRED_PERSIST_LOCAL_MACHINE, UserName: user.as_mut_ptr(), ..Default::default() };
        // SAFETY: every pointer in `c` points into a buffer alive until the call returns.
        let ok = unsafe { CredWriteW(&c, 0) } != 0;
        blob.iter_mut().for_each(|b| *b = 0);
        if ok { Ok(()) } else { Err("store_failed".into()) }
    }
    fn remove(&self, name: &str) {
        use windows_sys::Win32::Security::Credentials::{CredDeleteW, CRED_TYPE_GENERIC};
        let n = Self::wide(name);
        // SAFETY: NUL-terminated UTF-16 name, alive for the call.
        unsafe { CredDeleteW(n.as_ptr(), CRED_TYPE_GENERIC, 0) };
    }
}

pub fn system_secrets() -> std::sync::Arc<dyn Secrets> {
    #[cfg(windows)]
    { std::sync::Arc::new(WinSecrets) }
    #[cfg(not(windows))]
    { std::sync::Arc::new(MemSecrets::default()) }
}

/// Connections' key store: an app is "signed in" when its Google key is in the store (only Gmail for now).
pub struct GoogleKeys(pub std::sync::Arc<dyn Secrets>);
impl KeyStore for GoogleKeys {
    fn has(&self, app: &str) -> bool { app == "gmail" && self.0.get(GMAIL_KEY).is_some() }
    fn remove(&mut self, app: &str) { if app == "gmail" { self.0.remove(GMAIL_KEY); } }
}

/// The Client ID and secret Ali pasted (step 6), checked before they are kept.
pub fn check_client(id: &str, secret: &str) -> Result<(String, String), &'static str> {
    let id = id.trim();
    let secret = secret.trim();
    let id_ok = id.ends_with(".apps.googleusercontent.com") && id.len() <= 200
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.' || c == '_');
    if !id_ok { return Err("client_id_looks_wrong"); }
    if secret.is_empty() || secret.len() > 100 || !secret.chars().all(|c| c.is_ascii_graphic()) { return Err("secret_looks_wrong"); }
    Ok((id.into(), secret.into()))
}
fn client(s: &dyn Secrets) -> Option<(String, String)> {
    let v: Value = serde_json::from_str(&s.get(CLIENT)?).ok()?;
    Some((v.get("id")?.as_str()?.into(), v.get("secret")?.as_str()?.into()))
}

/// The email as Gmail sends it (RFC 2822, UTF-8): one line per header, nothing in a header can start a new one.
pub fn raw_email(card: &Card) -> String {
    use base64::Engine as _;
    let one = |s: &str| s.chars().filter(|c| *c != '\r' && *c != '\n').collect::<String>();
    let b = |s: &str| base64::engine::general_purpose::STANDARD.encode(s.as_bytes());
    let subject = one(&card.subject);
    let subject = if subject.is_ascii() { subject } else { format!("=?UTF-8?B?{}?=", b(&subject)) };
    let to = card.to.iter().map(|t| one(t)).filter(|t| !t.trim().is_empty()).collect::<Vec<_>>().join(", ");
    let body = b(&card.text.replace("\r\n", "\n").replace('\n', "\r\n"));
    let wrapped = body.as_bytes().chunks(76).map(|c| std::str::from_utf8(c).unwrap_or("")).collect::<Vec<_>>().join("\r\n");
    format!("To: {to}\r\nSubject: {subject}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{wrapped}\r\n")
}

/// The real mailbox for the support board: reads through Google (read-only key); sends only what Connections allowed.
pub struct GmailMail { pub secrets: std::sync::Arc<dyn Secrets>, pub http: Box<dyn Http + Send> }
impl crate::support_desk::Mail for GmailMail {
    fn fetch(&mut self) -> Result<Vec<Value>, String> {
        let (id, secret) = client(&*self.secrets).ok_or("gmail_client_missing")?;
        let refresh = self.secrets.get(GMAIL_KEY).ok_or("gmail_not_connected")?;
        let mails = google::read_new(&mut *self.http, &id, &secret, &refresh, None, 50)?;
        Ok(mails.into_iter().map(|m| json!({ "id": m.id, "from": m.from, "subject": m.subject, "body": m.body, "at": m.at })).collect())
    }
    fn send(&mut self, card: &Card) -> Result<(), String> {
        use base64::Engine as _;
        let (id, secret) = client(&*self.secrets).ok_or("gmail_client_missing")?;
        let refresh = self.secrets.get(GMAIL_KEY).ok_or("gmail_not_connected")?;
        let k = self.http.post_form(google::TOKEN, &google::refresh_form(&id, &secret, &refresh))?;
        let access = k.get("access_token").and_then(Value::as_str).ok_or("no_access_key")?.to_string();
        let raw = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(raw_email(card).as_bytes());
        self.http.post_json(&format!("{}/messages/send", google::GMAIL), &access, &json!({ "raw": raw })).map(|_| ())
    }
}

/// The guide's ticks (not secret): which of the 6 steps Ali marked "I did it".
fn guide_file(dir: &std::path::Path) -> PathBuf { dir.join("settings").join("gmail_guide.json") }

pub struct GmailDesk { pub secrets: std::sync::Arc<dyn Secrets>, pub dir: PathBuf, pub busy: std::sync::Mutex<bool> }
impl GmailDesk {
    pub fn new(dir: PathBuf, secrets: std::sync::Arc<dyn Secrets>) -> Self { Self { secrets, dir, busy: std::sync::Mutex::new(false) } }
    fn steps(&self) -> Vec<bool> {
        let v: Vec<bool> = std::fs::read(guide_file(&self.dir)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        (0..6).map(|i| v.get(i).copied().unwrap_or(false)).collect()
    }
    pub fn view(&self, conn: &Connections) -> Value {
        let mut steps = self.steps();
        let saved = client(&*self.secrets).is_some();
        if saved { steps[5] = true; }
        json!({ "steps": steps, "client_saved": saved, "state": conn.state("gmail"), "pages": google::GUIDE_PAGES })
    }
    pub fn tick(&self, step: usize, done: bool) -> Result<(), String> {
        if step >= 6 { return Err("no_such_step".into()); }
        let mut s = self.steps();
        s[step] = done;
        let f = guide_file(&self.dir);
        if let Some(p) = f.parent() { let _ = std::fs::create_dir_all(p); }
        crate::phone_app::write_atomic(&f, &serde_json::to_vec(&s).unwrap_or_default()).map_err(|e| e.to_string())
    }
    pub fn save_client(&self, id: &str, secret: &str) -> Result<(), String> {
        let (id, secret) = check_client(id, secret).map_err(str::to_string)?;
        self.secrets.set(CLIENT, &json!({ "id": id, "secret": secret }).to_string())
    }
}

/// Open one of the guide's Google pages, or Google's sign-in, in Ali's browser (nothing else may be opened).
pub fn open_in_browser(url: &str) -> Result<(), String> {
    if !google::may_open(url) { return Err("not_allowed".into()); }
    // explorer hands an https address to the default browser (xdg-open on Linux); never a console window
    let mut c = std::process::Command::new(if cfg!(windows) { "explorer.exe" } else { "xdg-open" });
    crate::code_tool::quiet(&mut c);
    c.arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

const PAGE_OK: &str = "<!doctype html><meta charset=utf-8><title>Super App</title><body style=\"font:16px system-ui;padding:40px\"><h2>Gmail is connected ✓</h2><p>You can close this tab and go back to the Super App.</p>";
const PAGE_NO: &str = "<!doctype html><meta charset=utf-8><title>Super App</title><body style=\"font:16px system-ui;padding:40px\"><h2>Not connected</h2><p>Google said no or you pressed Cancel. Go back to the Super App to try again.</p>";

/// Google's sign-in, start to end: listen on 127.0.0.1, open the browser, wait for Google's answer to *our*
/// question, swap the code for keys (exact permissions only), keep the long key. `sending` asks for sending too
/// (only when Ali switched sending on).
pub fn sign_in(secrets: &dyn Secrets, http: &mut dyn Http, sending: bool, open: &dyn Fn(&str) -> Result<(), String>) -> Result<(), String> {
    let (id, secret) = client(secrets).ok_or("gmail_client_missing")?;
    let asked = Connections::scopes("gmail", if sending { State::Sending } else { State::Reading });
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let redirect = format!("http://127.0.0.1:{}", listener.local_addr().map_err(|e| e.to_string())?.port());
    let p = google::pkce(&google::random32()?);
    let state = google::pkce(&google::random32()?).verifier; // 43 random letters
    open(&google::auth_url(&id, &redirect, &asked, &p.challenge, &state))?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let end = Instant::now() + SIGN_IN_WAIT;
    let code = loop {
        if Instant::now() > end { return Err("sign_in_timed_out".into()); }
        let Ok((mut s, _)) = listener.accept() else { std::thread::sleep(Duration::from_millis(150)); continue };
        let _ = s.set_nonblocking(false);
        let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
        let mut line = String::new();
        let _ = BufReader::new(&s).take_line(&mut line);
        let (reply, got) = match google::parse_back(&line, &state) {
            Back::Code(c) => (PAGE_OK, Some(Ok(c))),
            Back::Refused(e) => (PAGE_NO, Some(Err(format!("google:{e}")))),
            Back::NotOurs => ("", None),
        };
        let head = if reply.is_empty() { "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string() }
            else { format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()) };
        let _ = s.write_all(head.as_bytes());
        if let Some(g) = got { break g?; }
    };
    let k = google::parse_keys(&http.post_form(google::TOKEN, &google::code_form(&id, &secret, &code, &p.verifier, &redirect))?, &asked)?;
    let refresh = k.refresh.ok_or("no_long_key")?; // prompt=consent asks Google for it every time
    secrets.set(GMAIL_KEY, &refresh)
}

/// One request line, at most 8 KB (a browser's first line; anything longer is not Google's answer).
trait TakeLine { fn take_line(&mut self, out: &mut String) -> std::io::Result<usize>; }
impl<R: std::io::Read> TakeLine for BufReader<R> {
    fn take_line(&mut self, out: &mut String) -> std::io::Result<usize> {
        let mut buf = Vec::new();
        let n = self.by_ref().take(8192).read_until(b'\n', &mut buf)?;
        *out = String::from_utf8_lossy(&buf).trim_end().to_string();
        Ok(n)
    }
}

// ---------- commands ----------
#[tauri::command]
pub fn gmail_view(desk: tauri::State<'_, std::sync::Arc<GmailDesk>>, conn: tauri::State<'_, ConnDesk>) -> Value {
    let c = conn.0.lock().unwrap_or_else(|e| e.into_inner());
    desk.view(&c)
}
#[tauri::command]
pub fn gmail_tick(desk: tauri::State<'_, std::sync::Arc<GmailDesk>>, step: usize, done: bool) -> Result<(), String> { desk.tick(step, done) }
#[tauri::command]
pub fn gmail_open(url: String) -> Result<(), String> { open_in_browser(&url) }
#[tauri::command]
pub fn gmail_save_client(desk: tauri::State<'_, std::sync::Arc<GmailDesk>>, id: String, secret: String) -> Result<(), String> { desk.save_client(&id, &secret) }
/// Connect (reading only), or — after "Allow sending" — connect again asking sending too.
#[tauri::command]
pub async fn gmail_connect(desk: tauri::State<'_, std::sync::Arc<GmailDesk>>, conn: tauri::State<'_, ConnDesk>, sending: bool) -> Result<String, String> {
    {
        let mut b = desk.busy.lock().unwrap_or_else(|e| e.into_inner());
        if *b { return Err("already_signing_in".into()); }
        *b = true;
    }
    let d = desk.inner().clone();
    let res = tauri::async_runtime::spawn_blocking(move || sign_in(&*d.secrets, &mut Web, sending, &open_in_browser)).await.map_err(|e| e.to_string()).and_then(|r| r);
    *desk.busy.lock().unwrap_or_else(|e| e.into_inner()) = false;
    res?;
    let mut c = conn.0.lock().unwrap_or_else(|e| e.into_inner());
    c.connected("gmail").map_err(str::to_string)?;
    if sending { c.allow_sending("gmail", true).map_err(str::to_string)?; }
    Ok(format!("{:?}", c.state("gmail")).to_lowercase())
}
