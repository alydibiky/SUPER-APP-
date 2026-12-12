//! Sites in the app (Ali's LC1 + LC9, DU-U3): Settings → Sites, the app's own browser window, saved passwords in
//! Windows, and the assistant's daily look at each watched site. The exact rules are in `sites_store.rs` (tested) and
//! in the gate (`action_gate::fill_saved_password`); this file joins them to windows and to Windows.
//!
//! - The browser window shows the real site. It has NO permissions in the app (its label is not in
//!   capabilities/default.json), so a page can never call the app. Its sign-ins are kept like any browser's.
//! - A password is saved only when Ali types it in Settings → Sites ("Save my password for this site"). It goes
//!   straight to Windows Credential Manager ("SuperApp/site/<host>"); the AI never sees it, the list file never has
//!   it. The app's code types it only after the gate says the page in the window is exactly that https site.
//! - The assistant's check opens the site in a hidden window at its time, reads the text, and if it finds a sign-in
//!   form and a saved password, signs in once and reads again. What changed becomes one notice (Needs you).

use crate::action_gate::{Gate, Mode, Server};
use crate::gmail_desk::Secrets;
use crate::sites_store::{self, Look, Page, Sites};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

/// The window Ali uses; the hidden one the assistant uses.
pub const WINDOW: &str = "site";
pub const CHECK_WINDOW: &str = "sitecheck";
const PREFIX: &str = "SuperApp/site/";
/// how long a page may take to load and be read
const WAIT: Duration = Duration::from_secs(45);
/// a moment for pages that fill themselves in after loading
const SETTLE: Duration = Duration::from_millis(2500);

pub struct SitesDesk {
    pub sites: Sites,
    gate: Mutex<Gate>,
    secrets: Arc<dyn Secrets>,
    /// nonce → where the page's text goes (one per open read)
    waiting: Mutex<BTreeMap<String, mpsc::Sender<Page>>>,
    /// one check at a time
    checking: Mutex<()>,
}

impl SitesDesk {
    pub fn open(file: Option<PathBuf>, secrets: Arc<dyn Secrets>) -> Self {
        let sites = Sites::open(file);
        let mut gate = Gate::new();
        gate.servers.insert("browser".into(), Server { mode: Mode::AskForChanges, database: false });
        for s in sites.list() { if s.password_ms.is_some() { let _ = gate.save_password_site(&s.url); } }
        Self { sites, gate: Mutex::new(gate), secrets, waiting: Mutex::new(BTreeMap::new()), checking: Mutex::new(()) }
    }

    pub fn view(&self) -> Value {
        json!({ "sites": self.sites.view(), "passwords_kept_by": if cfg!(windows) { "windows" } else { "memory" } })
    }

    /// "Save my password for this site": Windows keeps it (user name + password), the list only notes the date.
    pub fn save_password(&self, id: &str, user: &str, password: &str, now: u64) -> Result<Value, String> {
        let s = self.sites.get(id).ok_or("not_found")?;
        if password.is_empty() || password.chars().count() > 512 || user.chars().count() > 256 { return Err("bad_password".into()); }
        self.gate.lock().unwrap().save_password_site(&s.url).map_err(String::from)?;
        let blob = json!({ "u": user.trim(), "p": password }).to_string();
        self.secrets.set(&format!("{PREFIX}{}", s.host), &blob)?;
        self.sites.update(id, |x| x.password_ms = Some(now));
        Ok(self.view())
    }

    pub fn forget_password(&self, id: &str) -> Result<Value, String> {
        let s = self.sites.get(id).ok_or("not_found")?;
        self.secrets.remove(&format!("{PREFIX}{}", s.host));
        self.gate.lock().unwrap().forget_password_site(&s.host);
        self.sites.update(id, |x| x.password_ms = None);
        Ok(self.view())
    }

    /// Removing a site also forgets its password (nothing of it is left behind).
    pub fn remove(&self, id: &str) -> Result<Value, String> {
        self.forget_password(id)?;
        self.sites.remove(id);
        Ok(self.view())
    }

    /// The saved user name + password for the page now in a window, only if the gate says it's exactly that site.
    pub fn password_for(&self, page_url: &str) -> Result<(String, String), String> {
        let host = self.gate.lock().unwrap().fill_saved_password(page_url).map_err(String::from)?;
        let v: Value = self.secrets.get(&format!("{PREFIX}{host}")).and_then(|b| serde_json::from_str(&b).ok()).ok_or("no_saved_password_for_this_site")?;
        Ok((v["u"].as_str().unwrap_or("").to_string(), v["p"].as_str().unwrap_or("").to_string()))
    }

    fn expect(&self) -> (String, mpsc::Receiver<Page>) {
        let mut b = [0u8; 16];
        let _ = getrandom::fill(&mut b);
        let nonce: String = b.iter().map(|x| format!("{x:02x}")).collect();
        let (tx, rx) = mpsc::channel();
        self.waiting.lock().unwrap().insert(nonce.clone(), tx);
        (nonce, rx)
    }

    /// The window asked to open an address: the page's text coming back is caught here (and never opened).
    pub fn caught(&self, url: &str) -> bool {
        if !url.starts_with(&format!("https://{}/", sites_store::RETURN_HOST)) { return false; }
        let w = self.waiting.lock().unwrap();
        for (n, tx) in w.iter() { if let Some(p) = sites_store::read_return(url, n) { let _ = tx.send(p); break; } }
        true
    }
}

pub fn now_ms() -> u64 { crate::duet_desk::now_ms() }

/// The AI's `read_site` tool (LC2/LC3: reading never asks): the sites Ali added, and one page's text right now.
pub trait SiteReader: Send + Sync {
    /// (id, name, host)
    fn sites(&self) -> Vec<(String, String, String)>;
    fn read(&self, id: &str) -> Result<Page, String>;
    /// Website actions: do these steps on the site (already checked; outward ones already said Yes to).
    fn act(&self, _id: &str, _acts: &[sites_store::Act]) -> Result<Page, String> { Err("website actions aren't set up here".into()) }
}

/// Which site the AI meant: its id, its host, or Ali's name for it (any case; a part of it if only one fits).
pub fn find_site(list: &[(String, String, String)], q: &str) -> Option<String> {
    let k = crate::duet_watch::norm(q).split_whitespace().collect::<Vec<_>>().join(" ");
    let k = k.trim_start_matches("https://").trim_end_matches('/').to_string();
    if k.is_empty() { return None; }
    if let Some(x) = list.iter().find(|(id, n, h)| *id == k || *h == k || crate::duet_watch::norm(n).split_whitespace().collect::<Vec<_>>().join(" ") == k) { return Some(x.0.clone()); }
    let part: Vec<_> = list.iter().filter(|(_, n, h)| crate::duet_watch::norm(n).contains(&k) || h.contains(&k)).collect();
    if part.len() == 1 { Some(part[0].0.clone()) } else { None }
}

pub struct AppSites(pub tauri::AppHandle);
impl SiteReader for AppSites {
    fn sites(&self) -> Vec<(String, String, String)> {
        desk(&self.0).map(|d| d.sites.list().into_iter().map(|s| (s.id, s.name, s.host)).collect()).unwrap_or_default()
    }
    fn read(&self, id: &str) -> Result<Page, String> { look_at(&self.0, id) }
    fn act(&self, id: &str, acts: &[sites_store::Act]) -> Result<Page, String> { act_on(&self.0, id, acts) }
}

// ---------- windows ----------

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

fn desk(app: &AppHandle) -> Result<Arc<SitesDesk>, String> { app.try_state::<Arc<SitesDesk>>().map(|s| s.inner().clone()).ok_or_else(|| "not_ready".to_string()) }

/// The one place a site window is made (Ali's, or the assistant's hidden one). No permissions: its label is not in
/// capabilities/default.json. Every finished load is read (the text comes back through `caught`).
fn site_window(app: &AppHandle, label: &str, url: &str, visible: bool, read_nonce: Arc<Mutex<String>>) -> Result<WebviewWindow, String> {
    let u: tauri::Url = url.parse().map_err(|_| "not_a_safe_https_address".to_string())?;
    let d = desk(app)?;
    let d2 = d.clone();
    WebviewWindowBuilder::new(app, label, WebviewUrl::External(u))
        .title("Super App · Browser")
        .inner_size(1100.0, 760.0)
        .visible(visible)
        .on_navigation(move |u| !d2.caught(u.as_str()))
        .on_page_load(move |w, p| {
            if p.event() != tauri::webview::PageLoadEvent::Finished { return; }
            let n = read_nonce.lock().unwrap().clone();
            if n.is_empty() { return; }
            std::thread::spawn(move || { std::thread::sleep(SETTLE); let _ = w.eval(sites_store::read_script(&n)); });
        })
        .build()
        .map_err(|e| e.to_string())
}

/// Ali opens a site (Settings → Sites → Open): the visible browser window. When a page in it is seen signed in, the
/// site shows "signed in by you · <date>".
pub fn open_site(app: &AppHandle, id: &str) -> Result<(), String> {
    let d = desk(app)?;
    let s = d.sites.get(id).ok_or("not_found")?;
    if let Some(w) = app.get_webview_window(WINDOW) {
        let u: tauri::Url = s.url.parse().map_err(|_| "not_a_safe_https_address".to_string())?;
        w.navigate(u).map_err(|e| e.to_string())?;
        let _ = w.show();
        let _ = w.set_focus();
        return Ok(());
    }
    let (nonce, rx) = d.expect();
    let nonce2 = nonce.clone();
    let w = site_window(app, WINDOW, &s.url, true, Arc::new(Mutex::new(nonce.clone())))?;
    // while the window is open: each page read tells if it is signed in (no sign-in form on that site)
    let d2 = d.clone();
    std::thread::spawn(move || {
        while let Ok(p) = rx.recv_timeout(Duration::from_secs(3600)) {
            let Some(h) = crate::action_gate::site_host(&p.url) else { continue };
            if let Some(site) = d2.sites.list().into_iter().find(|x| x.host == h) {
                if !p.login_form { d2.sites.update(&site.id, |x| x.signed_in_ms = Some(now_ms())); }
            }
        }
        d2.waiting.lock().unwrap().remove(&nonce);
    });
    let d3 = d.clone();
    // closed: its reader stops (the sender goes away)
    w.on_window_event(move |e| { if matches!(e, tauri::WindowEvent::Destroyed) { d3.waiting.lock().unwrap().remove(&nonce2); } });
    Ok(())
}

/// Ali presses "Type my password" while the site's sign-in page is open: the app's code types it (LC9).
pub fn fill_open(app: &AppHandle) -> Result<(), String> {
    let d = desk(app)?;
    let w = app.get_webview_window(WINDOW).ok_or("open_the_site_first")?;
    let url = w.url().map_err(|e| e.to_string())?.to_string();
    let (user, pw) = d.password_for(&url)?;
    w.eval(sites_store::fill_script(&user, &pw, false)).map_err(|e| e.to_string())
}

/// The assistant's look at one site: open hidden, read; a sign-in form and a saved password → sign in once, read
/// again. The hidden window is closed after.
pub fn look_at(app: &AppHandle, id: &str) -> Result<Page, String> {
    let d = desk(app)?;
    let _one = d.checking.lock().unwrap_or_else(|e| e.into_inner());
    let s = d.sites.get(id).ok_or("not_found")?;
    if let Some(old) = app.get_webview_window(CHECK_WINDOW) { let _ = old.destroy(); }
    let (nonce, rx) = d.expect();
    let w = site_window(app, CHECK_WINDOW, &s.url, false, Arc::new(Mutex::new(nonce.clone())));
    let out = (|| {
        let w = w?;
        let mut p = rx.recv_timeout(WAIT).map_err(|_| "the page didn't load in 45 s".to_string())?;
        if p.login_form && s.password_ms.is_some() {
            let (user, pw) = d.password_for(&p.url)?;
            w.eval(sites_store::fill_script(&user, &pw, true)).map_err(|e| e.to_string())?;
            p = rx.recv_timeout(WAIT).map_err(|_| "signing in took too long".to_string())?;
        }
        let _ = w.destroy();
        Ok(p)
    })();
    d.waiting.lock().unwrap().remove(&nonce);
    if let Some(w) = app.get_webview_window(CHECK_WINDOW) { let _ = w.destroy(); }
    out
}

/// Website actions: open the site hidden (or the `go` page of the same site), sign in once if needed, do the steps
/// in the page, and read what it shows after. The steps are checked again here (the one gate: `check_acts`).
pub fn act_on(app: &AppHandle, id: &str, acts: &[sites_store::Act]) -> Result<Page, String> {
    let d = desk(app)?;
    let s = d.sites.get(id).ok_or("not_found")?;
    sites_store::check_acts(acts, &s.host).map_err(String::from)?;
    let start = match acts.first() { Some(a) if a.act == "go" => sites_store::go_url(&a.target, &s.host).ok_or("other_site")?, _ => s.url.clone() };
    let _one = d.checking.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(old) = app.get_webview_window(CHECK_WINDOW) { let _ = old.destroy(); }
    let (nonce, rx) = d.expect();
    let w = site_window(app, CHECK_WINDOW, &start, false, Arc::new(Mutex::new(nonce.clone())));
    let out = (|| {
        let w = w?;
        let mut p = rx.recv_timeout(WAIT).map_err(|_| "the page didn't load in 45 s".to_string())?;
        if p.login_form && s.password_ms.is_some() {
            let (user, pw) = d.password_for(&p.url)?;
            w.eval(sites_store::fill_script(&user, &pw, true)).map_err(|e| e.to_string())?;
            p = rx.recv_timeout(WAIT).map_err(|_| "signing in took too long".to_string())?;
            // signed in on another page: back to where the steps start
            if sites_store::go_url(&p.url, &s.host).is_some() && p.url != start && acts.first().is_some_and(|a| a.act == "go") {
                let u: tauri::Url = start.parse().map_err(|_| "not_a_safe_https_address".to_string())?;
                w.navigate(u).map_err(|e| e.to_string())?;
                p = rx.recv_timeout(WAIT).map_err(|_| "the page didn't load in 45 s".to_string())?;
            }
        }
        if p.login_form { return Err("the site shows a sign-in page: Ali needs to open it in Settings → Sites and sign in once".to_string()); }
        if crate::action_gate::site_host(&p.url).as_deref() != Some(s.host.as_str()) { return Err("the site sent the page somewhere else; nothing was done".to_string()); }
        w.eval(sites_store::act_script(acts, &nonce)).map_err(|e| e.to_string())?;
        let after = rx.recv_timeout(WAIT).map_err(|_| "the page didn't answer after the steps".to_string())?;
        let _ = w.destroy();
        Ok(after)
    })();
    d.waiting.lock().unwrap().remove(&nonce);
    if let Some(w) = app.get_webview_window(CHECK_WINDOW) { let _ = w.destroy(); }
    out
}

/// The assistant's 5-minute loop calls this: every watched site whose time has come (DU-U9 "websites at the times
/// you set"). The AI says in one line what changed; code checks its numbers against the page (sites_store::notice).
pub fn check_due(app: &AppHandle, duet: &crate::duet_desk::DuetDesk, now: u64) -> String {
    let Ok(d) = desk(app) else { return "starting".into() };
    let watched: Vec<_> = d.sites.list().into_iter().filter(|s| s.watch.is_some()).collect();
    if watched.is_empty() { return "Add a website in Settings → Sites".into(); }
    let mut said = vec![];
    for s in watched {
        let Some(late) = sites_store::due(&s, now) else { continue };
        let look = match look_at(app, &s.id) {
            Ok(p) => { let mut x = None; d.sites.update(&s.id, |site| x = Some(site.look(&p, now))); x.unwrap_or(Look::Same) }
            Err(e) => { d.sites.update(&s.id, |site| { site.last_check_ms = now; site.last_status = format!("failed: {e}"); }); said.push(format!("{}: couldn't check ({e})", s.name)); continue; }
        };
        let site = d.sites.get(&s.id).unwrap_or(s.clone());
        match look {
            Look::Changed(ch) => {
                let msgs = vec![
                    superapp_engine::stream::Msg { role: "system".into(), content: sites_store::SUMMARY.into() },
                    superapp_engine::stream::Msg { role: "user".into(), content: format!("Website: {}\nNew lines:\n{}", site.name, ch.join("\n")) },
                ];
                let stop = std::sync::atomic::AtomicBool::new(false);
                use crate::local_model::Model;
                let ai = crate::local_model::AppModel(app.clone()).ask("duet_web", &msgs, 120, &stop).ok();
                if let Some(n) = sites_store::notice(&site, &ch, ai.as_deref()) { duet.offer_one(n, now); }
                said.push(format!("{}: changed", site.name));
            }
            Look::SignedOut => {
                duet.offer_one(sites_store::signed_out_notice(&site, &crate::duet::egypt(now).0.to_string()), now);
                said.push(format!("{}: signed out", site.name));
            }
            Look::First => said.push(format!("{}: first look kept", site.name)),
            Look::Same => said.push(format!("{}: no change", site.name)),
            Look::OtherSite(h) => said.push(format!("{}: ended on {h}, not read", site.name)),
        }
        if late { if let Some(l) = said.last_mut() { l.push_str(" (ran late: the laptop was asleep)"); } }
    }
    if said.is_empty() { "waiting for the times you set".into() } else { said.join(" · ") }
}

// ---------- the screen's commands ----------

#[tauri::command]
pub fn sites_view(app: AppHandle) -> Result<Value, String> { Ok(desk(&app)?.view()) }

#[tauri::command]
pub fn sites_add(app: AppHandle, url: String, name: String, watch: Option<u32>) -> Result<Value, String> {
    let d = desk(&app)?;
    d.sites.add(&url, &name, watch, now_ms()).map_err(String::from)?;
    Ok(d.view())
}

#[tauri::command]
pub fn sites_watch(app: AppHandle, id: String, watch: Option<u32>) -> Result<Value, String> {
    let d = desk(&app)?;
    if watch.is_some_and(|w| w >= 24 * 60) { return Err("bad_time".into()); }
    d.sites.update(&id, |x| x.watch = watch).ok_or("not_found")?;
    Ok(d.view())
}

#[tauri::command]
pub fn sites_remove(app: AppHandle, id: String) -> Result<Value, String> { desk(&app)?.remove(&id) }

#[tauri::command]
pub fn sites_save_password(app: AppHandle, id: String, user: String, password: String) -> Result<Value, String> {
    desk(&app)?.save_password(&id, &user, &password, now_ms())
}

#[tauri::command]
pub fn sites_forget_password(app: AppHandle, id: String) -> Result<Value, String> { desk(&app)?.forget_password(&id) }

// async: on Windows a window made from a plain (main-thread) command would freeze the app
#[tauri::command]
pub async fn sites_open(app: AppHandle, id: String) -> Result<(), String> { open_site(&app, &id) }

#[tauri::command]
pub async fn sites_fill(app: AppHandle) -> Result<(), String> { fill_open(&app) }

/// "Check now" in Settings → Sites (the same look as the assistant's, told the same way).
#[tauri::command]
pub async fn sites_check(app: AppHandle, id: String) -> Result<Value, String> {
    let d = desk(&app)?;
    let duet = crate::duet_desk::DESK.get().cloned();
    let p = tauri::async_runtime::spawn_blocking({ let app = app.clone(); move || look_at(&app, &id).map(|p| (id, p)) }).await.map_err(|e| e.to_string())??;
    let now = now_ms();
    let mut look = Look::Same;
    d.sites.update(&p.0, |s| look = s.look(&p.1, now));
    if let (Look::Changed(ch), Some(du)) = (&look, duet) {
        if let Some(s) = d.sites.get(&p.0) { if let Some(n) = sites_store::notice(&s, ch, None) { du.offer_one(n, now); } }
    }
    Ok(d.view())
}
