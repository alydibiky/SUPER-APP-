//! The assistant that writes first, on the laptop (Ali's DU-U1…U9): the background checker, the screen's commands and
//! the phone's. The exact rules live in duet.rs; what is noticed by code in duet_watch.rs.
//!
//! Sources (DU-U2, DU-U9): the Excel folder and papers when files change (checked every 5 minutes, only changed files
//! are read), Attune support every 5 minutes (the board already sorts it), Gmail every 15 minutes when Gmail reading
//! is connected and the laptop's AI is free (the AI says which mails need Ali; code checks that every number it wrote
//! is in the mail), websites at the times Ali set in Settings → Sites (LC1: the app's own browser window with his own
//! sign-in; see sites_desk.rs).
//! Do it (DU-U4): a prepared step goes to "waiting for your Yes"; otherwise the chat opens with the notice, like
//! asking Claude, and the chat's own tools ask before anything is sent.

use crate::duet::{Answered, Duet, New, Offer};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

pub const EVERY_MS: u64 = 5 * 60 * 1000;
pub const GMAIL_EVERY_MS: u64 = 15 * 60 * 1000;
pub const FILES_EVERY_MS: u64 = 30 * 60 * 1000;
const MAX_FILES: usize = 20_000;
const MAX_SHEETS: usize = 40;

pub static DESK: OnceLock<Arc<DuetDesk>> = OnceLock::new();

pub fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }

pub struct DuetDesk {
    pub duet: Arc<Duet>,
    /// folders where papers are looked for (the Excel/OneDrive folder, Documents, Desktop)
    pub folders: Vec<PathBuf>,
    /// spreadsheet → changed time already read
    read: Mutex<BTreeMap<String, u64>>,
    /// source → (last check, what happened) for Settings
    status: Mutex<BTreeMap<String, (u64, String)>>,
    last_files: Mutex<u64>,
    last_gmail: Mutex<u64>,
    /// DW1: messages already in a Windows notification (the ones there at start count as told)
    toasted: Mutex<std::collections::BTreeSet<String>>,
}

impl DuetDesk {
    pub fn new(duet: Arc<Duet>, folders: Vec<PathBuf>) -> Self {
        let toasted = duet.needs_you().into_iter().map(|n| n.id).collect();
        Self { duet, folders, read: Mutex::new(BTreeMap::new()), status: Mutex::new(BTreeMap::new()), last_files: Mutex::new(0), last_gmail: Mutex::new(0), toasted: Mutex::new(toasted) }
    }
    /// DW1: the messages now in Needs you that no notification told yet (each once). None when notifications are
    /// off or the assistant is off; they are still marked, so switching on later doesn't bring a pile at once.
    pub fn to_toast(&self) -> Option<(String, String)> {
        let st = self.duet.state();
        let mut t = self.toasted.lock().unwrap();
        let fresh: Vec<crate::duet::Notice> = self.duet.needs_you().into_iter().filter(|n| !t.contains(&n.id)).collect();
        for n in &fresh { t.insert(n.id.clone()); }
        if !st.on || !st.toast { return None; }
        crate::duet::toast_text(&fresh)
    }
    fn note(&self, source: &str, now: u64, what: String) { self.status.lock().unwrap().insert(source.into(), (now, what)); }
    /// One notice from another desk (websites): told or held → true.
    pub fn offer_one(&self, n: New, now: u64) -> bool { matches!(self.duet.offer(n, now), Offer::Told(_) | Offer::Held(_)) }
    fn offer_all(&self, v: Vec<New>, now: u64) -> usize {
        v.into_iter().filter(|n| matches!(self.duet.offer(n.clone(), now), Offer::Told(_) | Offer::Held(_))).count()
    }

    /// Late invoices: the changed spreadsheets in the Excel folder.
    pub fn scan_excel(&self, folder: Option<&Path>, now: u64) -> usize {
        if !self.duet.watching("excel") { return 0; }
        let Some(folder) = folder else { self.note("excel", now, "Choose the Excel folder in Settings → Excel folder".into()); return 0 };
        let today = crate::duet::egypt(now).0;
        let mut found = 0;
        let mut sheets = 0;
        for e in crate::excel_folder::list(folder) {
            if self.read.lock().unwrap().get(&e.file) == Some(&e.changed_ms) { continue; }
            let Ok(path) = crate::excel_folder::resolve(folder, &e.file) else { continue };
            for name in superapp_tools::sheets::sheet_names(&path).unwrap_or_default() {
                if sheets >= MAX_SHEETS { break; }
                sheets += 1;
                if let Ok(s) = crate::excel_folder::read(folder, &e.file, Some(&name)) { found += self.offer_all(crate::duet_watch::late_invoices(&s, today), now); }
            }
            self.read.lock().unwrap().insert(e.file.clone(), e.changed_ms);
        }
        self.note("excel", now, format!("checked {sheets} sheets"));
        found
    }

    /// Papers ending: file names in the watched folders (every 30 minutes).
    pub fn scan_files(&self, now: u64) -> usize {
        if !self.duet.watching("files") { return 0; }
        { let mut l = self.last_files.lock().unwrap(); if now.saturating_sub(*l) < FILES_EVERY_MS && *l != 0 { return 0; } *l = now; }
        let today = crate::duet::egypt(now).0;
        let mut seen = 0;
        let mut found = vec![];
        for root in &self.folders {
            let mut todo = vec![(root.clone(), 0usize)];
            while let Some((dir, depth)) = todo.pop() {
                let Ok(rd) = std::fs::read_dir(&dir) else { continue };
                for e in rd.flatten() {
                    seen += 1;
                    if seen > MAX_FILES { break; }
                    let Ok(m) = std::fs::symlink_metadata(e.path()) else { continue };
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.starts_with('.') || m.file_type().is_symlink() { continue; }
                    if m.is_dir() { if depth < 5 && !["node_modules", "AppData", "$RECYCLE.BIN"].contains(&name.as_str()) { todo.push((e.path(), depth + 1)); } }
                    else if let Some(n) = crate::duet_watch::paper(&e.path().to_string_lossy(), today) { found.push(n); }
                }
            }
        }
        let n = self.offer_all(found, now);
        self.note("files", now, format!("checked {} files", seen.min(MAX_FILES)));
        n
    }

    /// Attune: the support board's "Needs you" cards and drafts ready to check.
    pub fn scan_support(&self, board: &Value, now: u64) -> usize {
        if !self.duet.watching("attune") { return 0; }
        let mut v = vec![];
        for c in board["cards"].as_array().into_iter().flatten() {
            let id = c["id"].as_str().unwrap_or("");
            if id.is_empty() || c["sent_by"].as_str().is_some_and(|s| !s.is_empty()) { continue; }
            let col = c["column"].as_str().unwrap_or("");
            let ready = col == "drafts" && c["draft"].as_str().is_some_and(|d| !d.trim().is_empty());
            if col != "needs_you" && !ready { continue; }
            let who = c["from"].as_str().unwrap_or("").to_string();
            let subject = c["subject"].as_str().unwrap_or("").to_string();
            v.push(New { source: "attune".into(), key: format!("attune:{id}:{col}"), kind: "support".into(), who: who.clone(),
                title: if ready { format!("A reply to {who} is ready to check") } else { format!("{who} needs your answer") },
                detail: subject, open: format!("support:{id}"), days: None, urgent: false, prepared: None });
        }
        let n = self.offer_all(v, now);
        self.note("attune", now, "checked the support board".into());
        n
    }

    /// Gmail: the AI reads each new mail and says if it needs Ali; code checks it (see `check_judged`).
    pub fn judge_mails(&self, mails: &[crate::google::Mail], model: &dyn crate::local_model::Model, now: u64) -> usize {
        if !self.duet.watching("gmail") { return 0; }
        let mut n = 0;
        for m in mails.iter().take(20) {
            let msgs = vec![
                superapp_engine::stream::Msg { role: "system".into(), content: JUDGE.into() },
                superapp_engine::stream::Msg { role: "user".into(), content: format!("From: {}\nSubject: {}\n\n{}", m.from, m.subject, m.body.chars().take(4000).collect::<String>()) },
            ];
            let stop = std::sync::atomic::AtomicBool::new(false);
            let Ok(out) = model.ask("duet_mail", &msgs, 300, &stop) else { break };
            let Some(mut x) = check_judged(&out, m) else { continue };
            // DA1: a mail that needs an answer gets its reply drafted now; sending still waits for Ali's Yes
            if REPLY_KINDS.contains(&x.kind.as_str()) && !self.duet.state().told.contains_key(&x.key) { x.prepared = draft_reply(m, &x, model); }
            if matches!(self.duet.offer(x, now), Offer::Told(_) | Offer::Held(_)) { n += 1; }
        }
        self.note("gmail", now, format!("read {} new mails", mails.len().min(20)));
        n
    }

    pub fn gmail_due(&self, now: u64) -> bool {
        let mut l = self.last_gmail.lock().unwrap();
        if *l != 0 && now.saturating_sub(*l) < GMAIL_EVERY_MS { return false; }
        *l = now;
        true
    }

    pub fn view(&self) -> Value {
        let st = self.duet.state();
        let status: BTreeMap<String, Value> = self.status.lock().unwrap().iter().map(|(k, (t, w))| (k.clone(), json!({ "at": t, "what": w }))).collect();
        json!({ "on": st.on, "toast": st.toast, "sources": st.sources, "quiet": st.quiet, "needs": self.duet.needs_you(), "rules": st.rules,
            "waiting": st.notices.iter().filter(|n| n.state == "held" || n.state == "later").count(), "status": status })
    }

    /// Ali's answer. Do it with a prepared step: it waits for his Yes; Do it without one: the chat opens with the notice.
    pub fn answer(&self, id: &str, act: &str, pending: Option<&crate::pending_actions::PendingActions>, now: u64) -> Result<Value, String> {
        let notice = self.duet.state().notices.into_iter().find(|n| n.id == id).ok_or("not_found")?;
        match self.duet.answer(id, act, now)? {
            // a draft with a part for Ali to fill (a price): it opens in the chat with him, never straight to sending
            Answered::Prepared(p) if p.detail.contains(FILL_IN) => Ok(json!({ "chat": format!("{}: {}.\nHere is the reply I drafted. Help me fill in the parts marked {FILL_IN} (ask me for them), check every number, then show me the final email before anything is sent.\n\n{}", notice.new.title, notice.new.detail, p.detail) })),
            Answered::Prepared(p) => {
                let pa = pending.ok_or("not_ready")?;
                let wid = pa.add(&p.kind, &p.title, &p.detail, p.payload, now).map_err(String::from)?;
                Ok(json!({ "waiting": wid }))
            }
            Answered::Done => Ok(json!({ "chat": chat_line(&notice.new) })),
            Answered::Later(at) => Ok(json!({ "later": at })),
            Answered::Stopped(r) => Ok(json!({ "rule": r })),
            Answered::Opened(o) => Ok(json!({ "open": o })),
        }
    }
}

/// What the chat is asked when Ali presses Do it on a notice with nothing prepared (like asking Claude).
pub fn chat_line(n: &New) -> String {
    let ask = match n.kind.as_str() {
        "late_invoice" => "Write a polite reminder email for this, with the same numbers. Don't send it; show it to me first.",
        "paper_ending" => "What do I need to do to renew this, and by when? Make me a short checklist.",
        "rfq" => "Draft the quote from my price list (check every sum) and the reply email. Don't send it; show it to me first.",
        "support" => "Open this support message and help me answer it.",
        _ => "Help me with this. Don't send anything; show it to me first.",
    };
    format!("{}: {}. ({}: {})\n{ask}", n.title, n.detail, crate::duet::source_words(&n.source), n.open)
}

/// The mark the AI leaves where only Ali knows the answer (a price): never sent as it is.
pub const FILL_IN: &str = "[Ali: fill in]";

/// The mails whose reply the AI drafts before Ali presses (DA1).
pub const REPLY_KINDS: [&str; 3] = ["rfq", "payment", "question"];

pub const DRAFT: &str = "You write the reply email for a crane-rental business owner in Egypt (Ali). Write only the email's \
text: a greeting, the answer, a polite close with Ali's name. Same language as the mail (Arabic or English). Use only facts \
in the mail: never invent a price, date, number, name or address; if something is needed that the mail doesn't give (a \
price, an availability), write [Ali: fill in] there instead. Short: under 150 words. Don't promise anything.";

/// The code check on the AI's draft (AI1: the model writes, code checks the exact things): not empty, not too long,
/// every number and every email address in it is in the mail. Err = the problem, told to the model once.
pub fn check_draft(text: &str, m: &crate::google::Mail) -> Result<String, String> {
    let t = crate::action_gate::clean(text).trim().trim_matches('`').trim().to_string();
    if t.is_empty() { return Err("the draft is empty".into()); }
    if t.chars().count() > 2000 { return Err("the draft is too long; keep it under 150 words".into()); }
    let mail = crate::duet_watch::norm(&format!("{} {} {}", m.from, m.subject, m.body));
    // whole numbers, as written (thousands commas dropped): an invented "10" is not hidden inside the mail's "100"
    let toks = |x: &str| -> Vec<String> { x.replace(',', "").replace('٬', "").split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(|x| x.trim_start_matches('0').to_string()).collect() };
    let have: std::collections::BTreeSet<String> = toks(&mail).into_iter().collect();
    let nums = toks(&crate::duet_watch::norm(&t));
    let bad: Vec<&String> = nums.iter().filter(|n| !have.contains(*n)).collect();
    if !bad.is_empty() { return Err(format!("these numbers are not in the mail: {}; use [Ali: fill in] instead", bad.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))); }
    let addrs: Vec<&str> = t.split(|c: char| c.is_whitespace() || "<>(),;\"'".contains(c)).filter(|w| w.contains('@') && w.contains('.')).collect();
    if let Some(a) = addrs.iter().find(|a| !mail.contains(&crate::duet_watch::norm(a.trim_end_matches('.')))) { return Err(format!("the address {a} is not in the mail")); }
    Ok(t)
}

/// The sender's address: "Name <a@b.c>" → a@b.c; a bare address as it is.
pub fn sender_address(from: &str) -> Option<String> {
    let f = from.trim();
    let a = match (f.rfind('<'), f.rfind('>')) { (Some(i), Some(j)) if j > i => &f[i + 1..j], _ => f };
    let a = a.trim();
    (a.contains('@') && !a.chars().any(|c| c.is_whitespace() || c.is_control()) && a.split('@').nth(1).is_some_and(|d| d.contains('.'))).then(|| a.to_string())
}

/// The reply as the send card shows it (AF1): to the sender, "Re: " + the subject (not twice).
pub fn reply_card(m: &crate::google::Mail, text: &str) -> Option<crate::connections::Card> {
    let to = sender_address(&m.from)?;
    let subj = m.subject.trim();
    let subject = if subj.to_lowercase().starts_with("re:") { subj.to_string() } else { format!("Re: {subj}") };
    Some(crate::connections::Card { app: "gmail".into(), from: String::new(), to: vec![to], subject, text: text.to_string(), files: vec![] })
}

/// The AI drafts the reply; code checks it; one rewrite with the exact problem told; still wrong → no draft (Do it
/// then opens the chat as before). Never sends: the draft goes to "waiting for your Yes" only when Ali presses.
pub fn draft_reply(m: &crate::google::Mail, x: &New, model: &dyn crate::local_model::Model) -> Option<crate::duet::Prepared> {
    use superapp_engine::stream::Msg;
    let mut msgs = vec![
        Msg { role: "system".into(), content: DRAFT.into() },
        Msg { role: "user".into(), content: format!("From: {}\nSubject: {}\n\n{}", m.from, m.subject, m.body.chars().take(4000).collect::<String>()) },
    ];
    let stop = std::sync::atomic::AtomicBool::new(false);
    for _ in 0..2 {
        let out = model.ask("duet_draft", &msgs, 400, &stop).ok()?;
        match check_draft(&out, m) {
            Ok(text) => {
                let card = reply_card(m, &text)?;
                let detail = format!("To: {}\nSubject: {}\n\n{}", card.to.join(", "), card.subject, card.text);
                let who = if x.who.trim().is_empty() { card.to[0].clone() } else { x.who.clone() };
                return Some(crate::duet::Prepared { kind: "mail_send".into(), title: format!("Gmail · send the reply to {who}"), detail, payload: serde_json::to_value(&card).ok()? });
            }
            Err(problem) => {
                msgs.push(Msg { role: "assistant".into(), content: out });
                msgs.push(Msg { role: "user".into(), content: format!("Fix this and write the whole email again: {problem}.") });
            }
        }
    }
    None
}

pub const JUDGE: &str = "You read one email for a crane-rental business owner in Egypt. Answer only with JSON: \
{\"needs_you\": true|false, \"kind\": \"rfq\"|\"payment\"|\"question\"|\"other\", \"who\": \"<company or person>\", \
\"title\": \"<short, under 60 letters>\", \"detail\": \"<one line with the facts from the email>\", \"urgent\": true|false}. \
needs_you is false for newsletters, adverts, notifications and anything that needs no answer. Use only facts in the email; \
never invent a number, date or name.";

/// The code check on the AI's answer: valid JSON, a kind it knows, and every number it wrote is in the mail.
pub fn check_judged(out: &str, m: &crate::google::Mail) -> Option<New> {
    let a = out.find('{')?;
    let b = out.rfind('}')?;
    let v: Value = serde_json::from_str(&out[a..=b]).ok()?;
    if !v["needs_you"].as_bool().unwrap_or(false) { return None; }
    let kind = v["kind"].as_str().unwrap_or("other");
    let kind = if ["rfq", "payment", "question"].contains(&kind) { kind } else { "mail" };
    let s = |k: &str| crate::action_gate::clean(v[k].as_str().unwrap_or("")).trim().chars().take(160).collect::<String>();
    let (who, title, detail) = (s("who"), s("title"), s("detail"));
    if title.is_empty() { return None; }
    let mail = crate::duet_watch::norm(&format!("{} {} {}", m.from, m.subject, m.body)).replace(',', "");
    let nums = |t: &str| crate::duet_watch::norm(t).replace(',', "").split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(String::from).collect::<Vec<_>>();
    if nums(&title).iter().chain(nums(&detail).iter()).any(|n| !mail.contains(n.as_str())) { return None; }
    Some(New { source: "gmail".into(), key: format!("gmail:{}", m.id), kind: kind.into(), who, title, detail, open: format!("gmail:{}", m.id),
        days: None, urgent: v["urgent"].as_bool().unwrap_or(false), prepared: None })
}

// ---------- the screen's commands ----------

fn desk() -> Result<&'static Arc<DuetDesk>, String> { DESK.get().ok_or_else(|| "not_ready".to_string()) }

#[tauri::command]
pub fn duet_view() -> Result<Value, String> { Ok(desk()?.view()) }

#[tauri::command]
pub fn duet_answer(id: String, act: String, chat: tauri::State<'_, crate::chat::ChatDesk>) -> Result<Value, String> {
    desk()?.answer(&id, &act, chat.tools.pending.as_deref(), now_ms())
}

#[tauri::command]
pub fn duet_set(on: Option<bool>, source: Option<String>, watch: Option<bool>, quiet: Option<crate::duet::Quiet>) -> Result<Value, String> {
    let d = desk()?;
    d.duet.set(on, source.as_deref().zip(watch), quiet).map_err(String::from)?;
    Ok(d.view())
}

#[tauri::command]
pub fn duet_rule(id: String, keep: bool) -> Result<Value, String> {
    let d = desk()?;
    d.duet.rule(&id, keep).map_err(String::from)?;
    Ok(d.view())
}

#[tauri::command]
pub fn duet_add_rule(source: String, kind: String, who: String, effect: String, days: i64, words: String) -> Result<Value, String> {
    let d = desk()?;
    d.duet.add_rule(&source, &kind, &who, &effect, days, &words, now_ms()).map_err(String::from)?;
    Ok(d.view())
}

/// The background checker: every 5 minutes (the first a minute after the app starts).
pub fn start(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        use tauri::{Emitter, Manager};
        std::thread::sleep(std::time::Duration::from_secs(60));
        loop {
            if let Some(d) = DESK.get() {
                let now = now_ms();
                let before = d.duet.needs_you().len();
                let folder = app.try_state::<Arc<crate::excel_folder::ExcelFolder>>().and_then(|x| x.folder());
                d.scan_excel(folder.as_deref(), now);
                d.scan_files(now);
                // Attune: the support board as it is kept (no Python call needed)
                let board = app.try_state::<crate::support_desk::SupportDesk>().map(|s| {
                    let st = s.0.mem.lock().unwrap_or_else(|e| e.into_inner()).clone();
                    let cards: Vec<Value> = st["order"].as_array().into_iter().flatten().filter_map(|i| i.as_str()).filter_map(|i| st["emails"].get(i).cloned()).collect();
                    json!({ "cards": cards })
                });
                if let Some(b) = &board { d.scan_support(b, now); }
                // Gmail: only with reading connected, every 15 minutes; mails already on the support board are left to it
                if d.duet.watching("gmail") && d.gmail_due(now) {
                    let may = app.try_state::<crate::connections::ConnDesk>().map(|c| c.0.lock().unwrap_or_else(|e| e.into_inner()).may("gmail", crate::connections::Action::Read));
                    match (may, app.try_state::<Arc<crate::gmail_desk::GmailDesk>>()) {
                        (Some(crate::connections::May::Yes), Some(gm)) => {
                            use crate::support_desk::Mail as _;
                            let got = crate::gmail_desk::GmailMail { secrets: gm.secrets.clone(), http: Box::new(crate::google::Web) }.fetch();
                            match got {
                                Ok(v) => {
                                    let on_board: Vec<String> = board.as_ref().and_then(|b| b["cards"].as_array().cloned()).unwrap_or_default().iter().filter_map(|c| c["id"].as_str().map(String::from)).collect();
                                    let mails: Vec<crate::google::Mail> = v.iter().filter(|m| !on_board.iter().any(|i| Some(i.as_str()) == m["id"].as_str()))
                                        .map(|m| crate::google::Mail { id: s(m, "id"), from: s(m, "from"), subject: s(m, "subject"), body: s(m, "body"), at: s(m, "at") }).collect();
                                    d.judge_mails(&mails, &crate::local_model::AppModel(app.clone()), now);
                                }
                                Err(e) => d.note("gmail", now, format!("couldn't read Gmail: {e}")),
                            }
                        }
                        _ => d.note("gmail", now, "Connect Gmail (reading) in Settings → Connections".into()),
                    }
                }
                // websites (LC1, DU-U3): each watched site at its own time, in a hidden window with Ali's sign-in
                if d.duet.watching("web") { let said = crate::sites_desk::check_due(&app, d, now); d.note("web", now, said); }
                let shown = d.duet.tick(now);
                toast(&app, d);
                let after = d.duet.needs_you().len();
                if !shown.is_empty() || after != before { let _ = app.emit("duet_changed", json!({ "needs": after, "new": shown.len() + after.saturating_sub(before) })); }
            }
            std::thread::sleep(std::time::Duration::from_millis(EVERY_MS));
        }
    });
}

/// DW1: show the Windows notification for new messages (Ali's own laptop; titles only).
pub fn toast(app: &tauri::AppHandle, d: &DuetDesk) {
    if let Some((title, body)) = d.to_toast() {
        use tauri_plugin_notification::NotificationExt;
        let _ = app.notification().builder().title(title).body(body).show();
    }
}

#[tauri::command]
pub fn duet_toast(on: bool) -> Result<Value, String> {
    let d = desk()?;
    d.duet.set_toast(on);
    Ok(d.view())
}

fn s(v: &Value, k: &str) -> String { v[k].as_str().unwrap_or("").to_string() }
