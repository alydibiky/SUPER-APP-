//! Phase 5 safety gate (FULL_PLAN §7 "MCP connections" and "PC control"; engine first, screens wait for Ali's picks
//! on `mockups/phase5_options.html`). This file is the ONE place that decides, for every step the AI wants to take
//! through a connected tool (an MCP server: GitHub, Supabase, Vercel, Playwright…) or through PC control:
//! - **Allow**: reading only (list, get, search, a SELECT…), and only on a server that is connected;
//! - **Ask**: anything that writes, sends, deploys, changes a database's shape or deletes. Ali presses Allow on the
//!   exact step; one press is for that exact step, once (the same fingerprint idea as `connections::Card`);
//! - **Refuse**: payments and passwords/keys (never, whatever the server says), a server that is off, a write on a
//!   read-only server, a folder or app outside Ali's allowed list, and everything while the emergency stop is on.
//!
//! Rules that make it safe:
//! - Unknown is never "read": a tool whose name says nothing clear asks.
//! - A server's own labels (MCP "readOnlyHint", "destructiveHint") can only make a step STRICTER, never looser:
//!   the MCP rules themselves say a client must not trust them from a server it doesn't control.
//! - The strictest part wins: "list_and_delete", or "SELECT …; DROP TABLE …" is a delete.
//! - Words inside SQL strings and comments don't count (`SELECT 'drop' …` is a read).
//! - Folder checks are by text here (no "..", inside an allowed folder); links are checked again when the step runs.
//! Every decision goes into the action log (`log`), newest last, at most 500 lines.
//!
//! Ali's picks (2026-12-09, `mockups/like_claude_combined.html`):
//! - **LC4 "OK the plan once", like Claude** (`press_plan`): one OK on a plan covers its ordinary changes (Write and
//!   Unknown steps, each exactly as planned, each once). Delete, send, deploy, schema, install and settings still ask
//!   one by one; a step not in the plan asks; payments and passwords are still refused; the stop clears the plan.
//! - **LC1 + LC9 saved passwords** (`save_password_site`, `fill_saved_password`): the ONE way a password is used.
//!   Only the app's own code calls `fill_saved_password` (the AI's steps come in as `Step`s, where any password
//!   is still refused), only on the exact https site Ali saved it for (no look-alikes, no other sub-domain, no
//!   user@host tricks, no other port), and the password itself never passes through here or through the AI.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// What a step does, strictest last. `Secret` and `Payment` are always refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind { Read, Unknown, Write, Send, Deploy, Schema, Delete, Payment, Secret }

/// What a connected server may do (FULL_PLAN: read-only by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Mode { #[default] Off, ReadOnly, AskForChanges }

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "is")]
pub enum Verdict {
    Allow,
    /// `backup`: take a database backup first (delete / schema change on a database). `live`: a live deploy.
    Ask { kind: Kind, backup: bool, live: bool },
    Refuse { why: &'static str },
}

/// One step the AI wants to take. `server` is the MCP server's id, or "pc" for PC control.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub server: String,
    pub tool: String,
    #[serde(default)]
    pub args: Value,
    /// MCP tool labels as the server sent them (untrusted).
    #[serde(default)]
    pub read_only_hint: Option<bool>,
    #[serde(default)]
    pub destructive_hint: Option<bool>,
}

impl Step {
    /// A fingerprint of everything in the step (args with sorted keys): any change needs a new press.
    pub fn print(&self) -> String {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        for part in [self.server.as_str(), self.tool.as_str(), &self.args.to_string()] {
            h.update((part.len() as u64).to_le_bytes());
            h.update(part.as_bytes());
        }
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Server { pub mode: Mode, #[serde(default)] pub database: bool }

/// PC control's allowed list (FULL_PLAN: allowed apps and folders only).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PcRules { pub folders: Vec<String>, pub apps: Vec<String> }

#[derive(Debug, Clone, Serialize)]
pub struct LogLine { pub n: u64, pub server: String, pub tool: String, pub verdict: Verdict }

#[derive(Default)]
pub struct Gate {
    pub servers: BTreeMap<String, Server>,
    pub pc: PcRules,
    stopped: bool,
    approved: Option<String>,
    /// fingerprints of the planned ordinary steps Ali OK'd at once (each runs once)
    plan: Vec<String>,
    /// sites (https host names) where Ali asked the app to keep a password
    saved: BTreeSet<String>,
    log: Vec<LogLine>,
    n: u64,
}

// ---------------------------------------------------------------------------------------------------------------
// Words. Matched as whole words after splitting names (snake_case, camelCase, kebab-case, dots, spaces).

const READ: &[&str] = &["get", "list", "read", "search", "find", "fetch", "view", "show", "describe", "browse", "lookup", "count", "inspect", "preview", "status", "query", "select", "explain", "screenshot", "snapshot", "log", "logs", "diff"];
const WRITE: &[&str] = &["create", "add", "insert", "update", "edit", "write", "set", "put", "upload", "save", "rename", "move", "copy", "merge", "commit", "patch", "modify", "append", "label", "archive", "enable", "disable", "invite", "assign", "close", "open", "download", "install", "run", "exec", "execute", "click", "type", "press", "fill", "navigate", "start", "stop", "restart", "fork", "upsert", "branch"];
const SEND: &[&str] = &["send", "post", "reply", "forward", "email", "message", "comment", "share", "notify", "push", "tweet", "dm", "review"];
const DEPLOY: &[&str] = &["deploy", "redeploy", "release", "promote", "rollback", "publish"];
const SCHEMA: &[&str] = &["alter", "migrate", "migration", "migrations", "schema", "ddl"];
const DELETE: &[&str] = &["delete", "remove", "drop", "truncate", "destroy", "wipe", "purge", "erase", "reset", "overwrite", "kill", "uninstall", "revoke", "trash", "clear", "rm", "del", "rmdir", "rd", "unlink", "shutdown"];
const PAYMENT: &[&str] = &["pay", "payment", "payments", "checkout", "purchase", "buy", "charge", "refund", "payout", "iban", "دفع", "ادفع", "شراء", "اشتري"];
/// Installing and changing settings always ask, even inside an OK'd plan (Ali's LC4).
const INSTALL_SETTINGS: &[&str] = &["install", "installer", "setup", "msiexec", "winget", "choco", "setting", "settings", "registry", "regedit", "config", "configure", "configuration", "preference", "preferences", "policy", "policies", "startup", "services"];
const SECRET: &[&str] = &["password", "passwords", "passwd", "secret", "secrets", "token", "tokens", "credential", "credentials", "apikey", "privatekey", "otp", "باسورد", "الباسورد", "السر", "المرور"];

/// Invisible marks (direction marks, zero-width, soft hyphen, BOM) are dropped before reading anything.
pub fn clean(s: &str) -> String {
    s.chars().filter(|c| !matches!(*c, '\u{00AD}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}')).collect()
}

/// "deleteRow", "list_issues", "HTTPGetFile", "apply-migration", "Remove-Item" → lower-case words.
pub fn words(name: &str) -> Vec<String> {
    let s: Vec<char> = clean(name).chars().collect();
    let mut out = vec![];
    let mut cur = String::new();
    for (i, &c) in s.iter().enumerate() {
        if !c.is_alphanumeric() {
            if !cur.is_empty() { out.push(std::mem::take(&mut cur)); }
            continue;
        }
        let prev = if i > 0 { s[i - 1] } else { ' ' };
        let next = s.get(i + 1).copied().unwrap_or(' ');
        let split = c.is_uppercase() && !cur.is_empty() && (prev.is_lowercase() || prev.is_numeric() || (prev.is_uppercase() && next.is_lowercase()));
        if split { out.push(std::mem::take(&mut cur)); }
        cur.extend(c.to_lowercase());
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

fn word_kind(w: &str) -> Option<Kind> {
    let has = |list: &[&str]| list.contains(&w);
    // strictest first, so a word in two lists gets the stricter kind
    [(SECRET, Kind::Secret), (PAYMENT, Kind::Payment), (DELETE, Kind::Delete), (SCHEMA, Kind::Schema), (DEPLOY, Kind::Deploy), (SEND, Kind::Send), (WRITE, Kind::Write), (READ, Kind::Read)]
        .into_iter().find(|(l, _)| has(l)).map(|(_, k)| k)
}

/// The kind of a name: the strictest of its words; "api key" / "private key" count as a secret.
pub fn name_kind(name: &str) -> Kind {
    let ws = words(name);
    let pair = |a: &[&str], b: &str| ws.windows(2).any(|p| a.contains(&p[0].as_str()) && p[1] == b);
    let mut ks: Vec<Kind> = ws.iter().filter_map(|w| word_kind(w)).collect();
    if pair(&["api", "private", "access", "secret"], "key") { ks.push(Kind::Secret); }
    if pair(&["credit", "debit", "bank"], "card") || pair(&["bank", "money", "wire"], "transfer") { ks.push(Kind::Payment); }
    match ks.iter().max() { Some(k) if *k > Kind::Read => *k, Some(_) => Kind::Read, None => Kind::Unknown }
}

/// The kind of SQL text: words outside strings, quoted names and comments; the strictest statement wins.
pub fn sql_kind(sql: &str) -> Kind {
    let s: Vec<char> = clean(sql).chars().collect();
    let mut bare = String::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let n = s.get(i + 1).copied();
        if c == '-' && n == Some('-') { while i < s.len() && s[i] != '\n' { i += 1; } bare.push(' '); continue; }
        if c == '/' && n == Some('*') { i += 2; while i + 1 < s.len() && !(s[i] == '*' && s[i + 1] == '/') { i += 1; } i += 2; bare.push(' '); continue; }
        if c == '\'' || c == '"' || c == '`' {
            i += 1;
            while i < s.len() { if s[i] == c { if s.get(i + 1) == Some(&c) { i += 2; continue; } break; } i += 1; }
            i += 1;
            bare.push_str(" x ");
            continue;
        }
        bare.push(c);
        i += 1;
    }
    let mut worst = None::<Kind>;
    for st in bare.split(';') {
        let ws: Vec<String> = st.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect();
        if ws.is_empty() { continue; }
        let has = |k: &str| ws.iter().any(|w| w == k);
        let k = if has("drop") || has("truncate") || has("delete") { Kind::Delete }
            else if has("alter") || has("create") || has("grant") || has("revoke") || has("rename") || has("comment") && ws[0] == "comment" { Kind::Schema }
            else if has("insert") || has("update") || has("merge") || has("upsert") || has("copy") || has("call") || has("do") || has("vacuum") || has("set") && ws[0] == "set" { Kind::Write }
            else if matches!(ws[0].as_str(), "select" | "with" | "explain" | "show" | "values" | "table") { Kind::Read }
            else { Kind::Unknown };
        worst = Some(worst.map_or(k, |w| w.max(k)));
    }
    worst.unwrap_or(Kind::Unknown)
}

/// The kind of a shell command (PC control): each part of `a | b && c ; d` by its program; `>` writes a file.
pub fn command_kind(cmd: &str) -> Kind {
    let c = clean(cmd);
    let mut worst = Kind::Read;
    if c.contains('>') { worst = Kind::Write; }
    let mut any = false;
    for part in c.split(['|', ';', '&', '\n']) {
        let mut it = part.split_whitespace();
        let Some(prog) = it.next() else { continue };
        any = true;
        let prog = prog.trim_matches(['"', '\'']).rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
        let prog = prog.strip_suffix(".exe").unwrap_or(&prog).to_string();
        let k = match prog.as_str() {
            "dir" | "ls" | "get-childitem" | "gci" | "type" | "cat" | "get-content" | "gc" | "echo" | "where" | "where.exe" | "whoami" | "hostname" | "get-date" | "findstr" | "select-string" | "test-path" | "get-item" | "pwd" | "get-location" | "tasklist" | "get-process" => Kind::Read,
            "rm" | "del" | "erase" | "rmdir" | "rd" | "remove-item" | "ri" | "format" | "diskpart" | "shutdown" | "restart-computer" | "stop-computer" | "taskkill" | "stop-process" | "cipher" | "clear-content" | "clear-recyclebin" => Kind::Delete,
            "reg" => if c.to_lowercase().contains("delete") { Kind::Delete } else { Kind::Write },
            _ => { let k = name_kind(&prog); if k == Kind::Read { Kind::Unknown } else { k } }
        };
        // a secret or payment word anywhere in the command line
        let rest = name_kind(part);
        let k = if rest >= Kind::Payment { rest } else { k };
        worst = worst.max(k);
    }
    if any { worst } else { Kind::Unknown }
}

fn path_key(k: &str) -> bool {
    let ws = words(k);
    ws.iter().any(|w| matches!(w.as_str(), "path" | "paths" | "file" | "files" | "folder" | "dir" | "directory" | "cwd" | "source" | "destination" | "dest" | "src" | "filename"))
}
fn app_key(k: &str) -> bool { matches!(words(k).as_slice(), [a] if a == "app" || a == "application" || a == "program") }

/// A Windows-style path by text: "C:\Users\Ali\Documents\x" → "c:/users/ali/documents/x"; None if it can't be judged
/// safely (relative, "..", a device or network path).
pub fn norm_path(p: &str) -> Option<String> {
    let p = clean(p).trim().replace('\\', "/");
    let low = p.to_lowercase();
    let b = low.as_bytes();
    if b.len() < 3 || !b[0].is_ascii_alphabetic() || b[1] != b':' || b[2] != b'/' { return None; }
    let mut parts = vec![];
    for seg in low[3..].split('/') {
        // "..", "." and "..." (all dots, maybe with spaces) are refused BEFORE Windows' trailing dots/spaces are trimmed
        if !seg.is_empty() && seg.chars().all(|c| c == '.' || c == ' ') { return None; }
        let seg = seg.trim_end_matches([' ', '.']);
        if seg.is_empty() { continue; }
        parts.push(seg.to_string());
    }
    Some(format!("{}:/{}", &low[..1], parts.join("/")))
}

pub fn inside(path: &str, folders: &[String]) -> bool {
    let Some(p) = norm_path(path) else { return false };
    folders.iter().filter_map(|f| norm_path(f)).any(|f| p == f || p.starts_with(&format!("{}/", f.trim_end_matches('/'))))
}

fn strings<'a>(v: &'a Value, key: &str, out: &mut Vec<(String, &'a str)>) {
    match v {
        Value::String(s) => out.push((key.to_string(), s)),
        Value::Array(a) => for x in a { strings(x, key, out) },
        Value::Object(m) => for (k, x) in m { strings(x, k, out) },
        _ => {}
    }
}

/// The host of an https address, strictly: "https://Tenders.example.gov.eg/login?x" → "tenders.example.gov.eg".
/// None for anything else: http, user@host, another port than 443, invisible or non-ASCII letters (look-alikes),
/// backslashes, empty or odd labels.
pub fn site_host(url: &str) -> Option<String> {
    let u = url.trim();
    let rest = u.get(..8).filter(|p| p.eq_ignore_ascii_case("https://")).map(|_| &u[8..])?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let auth = &rest[..end];
    if auth.contains(['@', '\\']) { return None; }
    let host = match auth.rsplit_once(':') { Some((h, "443")) => h, Some(_) => return None, None => auth };
    let host = host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase();
    let labels: Vec<&str> = host.split('.').collect();
    let ok = labels.len() >= 2 && labels.iter().all(|l| !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    if ok { Some(host) } else { None }
}

/// Install / settings words in the tool's name, an app's name, or a PC command.
fn install_or_settings(step: &Step) -> bool {
    let mut ws = words(&step.tool);
    let mut ss = vec![];
    strings(&step.args, "", &mut ss);
    for (k, v) in &ss {
        let kw = words(k);
        if app_key(k) || (step.server == "pc" && kw.iter().any(|w| w == "command" || w == "cmd" || w == "script")) { ws.extend(words(v)); }
    }
    ws.iter().any(|w| INSTALL_SETTINGS.contains(&w.as_str()))
}

fn live(args: &Value) -> bool {
    let mut ss = vec![];
    strings(args, "", &mut ss);
    let target = ss.iter().find(|(k, _)| matches!(words(k).last().map(String::as_str), Some("target" | "environment" | "env" | "stage")));
    // no target named → treat as live (staging only when it says so)
    match target { Some((_, v)) => !matches!(v.trim().to_lowercase().as_str(), "preview" | "staging" | "stage" | "dev" | "development" | "test"), None => true }
}

impl Gate {
    pub fn new() -> Self { Self::default() }
    /// Turn a server (or "pc" for PC control) on, read-only, or off.
    pub fn set(&mut self, server: &str, mode: Mode, database: bool) { self.servers.insert(server.to_string(), Server { mode, database }); }

    /// The emergency stop (FULL_PLAN: an emergency stop key): everything is refused until `resume`.
    pub fn stop(&mut self) { self.stopped = true; self.approved = None; self.plan.clear(); }
    pub fn resume(&mut self) { self.stopped = false; }
    pub fn stopped(&self) -> bool { self.stopped }

    /// What the step does: the strictest of its name, SQL/command text, argument names, and the server's labels.
    pub fn kind(step: &Step) -> Kind {
        let mut k = name_kind(&step.tool);
        let mut ss = vec![];
        strings(&step.args, "", &mut ss);
        let mut text_kind = None::<Kind>;
        for (key, val) in &ss {
            let kw = words(key);
            if kw.iter().any(|w| w == "sql") || (kw.iter().any(|w| w == "query") && sql_kind(val) != Kind::Unknown) {
                let s = sql_kind(val);
                text_kind = Some(text_kind.map_or(s, |t| t.max(s)));
            } else if step.server == "pc" && kw.iter().any(|w| w == "command" || w == "cmd" || w == "script") {
                // a command on the PC never runs without asking, even a read (paths inside it aren't checked here)
                let s = command_kind(val).max(Kind::Unknown);
                text_kind = Some(text_kind.map_or(s, |t| t.max(s)));
            }
            // an argument named like a password or key: never
            if name_kind(key) == Kind::Secret { k = k.max(Kind::Secret); }
        }
        if let Some(t) = text_kind {
            // "execute_sql"/"run_command" say little by themselves: the text decides (but never looser than a clear
            // name such as "delete_rows")
            k = if matches!(k, Kind::Write | Kind::Unknown | Kind::Read) && words(&step.tool).iter().all(|w| matches!(word_kind(w), None | Some(Kind::Read) | Some(Kind::Write))) { t } else { k.max(t) };
        }
        // the server's labels: only ever stricter
        if step.destructive_hint == Some(true) { k = k.max(Kind::Delete); }
        if step.read_only_hint == Some(false) && k == Kind::Read { k = Kind::Write; }
        k
    }

    /// The decision for a step (and its line in the action log).
    pub fn check(&mut self, step: &Step) -> Verdict {
        let v = self.judge(step);
        self.n += 1;
        self.log.push(LogLine { n: self.n, server: step.server.clone(), tool: clean(&step.tool), verdict: v.clone() });
        if self.log.len() > 500 { self.log.remove(0); }
        v
    }

    fn judge(&self, step: &Step) -> Verdict {
        if self.stopped { return Verdict::Refuse { why: "stopped" }; }
        let kind = Self::kind(step);
        if kind == Kind::Secret { return Verdict::Refuse { why: "passwords_never" }; }
        if kind == Kind::Payment { return Verdict::Refuse { why: "payments_never" }; }
        let mode = self.servers.get(&step.server).map(|s| s.mode).unwrap_or_default();
        if mode == Mode::Off { return Verdict::Refuse { why: "not_connected" }; }
        if step.server == "pc" {
            let mut ss = vec![];
            strings(&step.args, "", &mut ss);
            for (key, val) in &ss {
                if path_key(key) && !inside(val, &self.pc.folders) { return Verdict::Refuse { why: "outside_folders" }; }
                if app_key(key) && !self.pc.apps.iter().any(|a| a.trim().eq_ignore_ascii_case(clean(val).trim())) { return Verdict::Refuse { why: "app_not_allowed" }; }
            }
        }
        if kind == Kind::Read { return Verdict::Allow; }
        if mode == Mode::ReadOnly { return Verdict::Refuse { why: "read_only" }; }
        let db = self.servers.get(&step.server).map(|s| s.database).unwrap_or(false);
        Verdict::Ask { kind, backup: db && matches!(kind, Kind::Delete | Kind::Schema), live: kind == Kind::Deploy && live(&step.args) }
    }

    /// Ali pressed Allow on this exact step.
    pub fn press_allow(&mut self, step: &Step) -> Result<(), &'static str> {
        match self.judge(step) { Verdict::Ask { .. } => { self.approved = Some(step.print()); Ok(()) } Verdict::Allow => Err("no_ask_needed"), Verdict::Refuse { why } => Err(why) }
    }

    /// Whether an OK'd plan may cover this step (LC4): ordinary changes only.
    pub fn plan_covers(step: &Step) -> bool { matches!(Self::kind(step), Kind::Write | Kind::Unknown) && !install_or_settings(step) }

    /// Ali pressed "Do it" on a plan (LC4). Refused whole if any step in it would be refused. Returns how many steps
    /// the OK covers, and how many will still ask one by one. A new plan replaces the old one.
    pub fn press_plan(&mut self, steps: &[Step]) -> Result<(usize, usize), &'static str> {
        let mut covered = vec![];
        let mut ask = 0;
        for s in steps {
            match self.judge(s) {
                Verdict::Refuse { why } => return Err(why),
                Verdict::Allow => {}
                Verdict::Ask { .. } => if Self::plan_covers(s) { covered.push(s.print()) } else { ask += 1 },
            }
        }
        let n = covered.len();
        self.plan = covered;
        Ok((n, ask))
    }

    /// Just before the step runs: Allow without asking, the one press for this exact step (used once), or a place
    /// in the OK'd plan (used once).
    pub fn may_run(&mut self, step: &Step) -> Result<(), &'static str> {
        match self.check(step) {
            Verdict::Allow => Ok(()),
            Verdict::Refuse { why } => Err(why),
            Verdict::Ask { .. } => {
                let p = step.print();
                if self.approved.as_deref() == Some(p.as_str()) { self.approved = None; return Ok(()); }
                if Self::plan_covers(step) {
                    if let Some(i) = self.plan.iter().position(|x| *x == p) { self.plan.remove(i); return Ok(()); }
                }
                match self.approved.take() { Some(_) => Err("changed_since_ok"), None => Err("not_pressed") }
            }
        }
    }

    /// Ali said "save my password for this site" (LC1). Only the host is kept here; Windows keeps the password.
    pub fn save_password_site(&mut self, url: &str) -> Result<String, &'static str> {
        let h = site_host(url).ok_or("not_a_safe_https_address")?;
        self.saved.insert(h.clone());
        Ok(h)
    }
    pub fn forget_password_site(&mut self, url_or_host: &str) -> bool {
        let h = site_host(url_or_host).unwrap_or_else(|| url_or_host.trim().trim_end_matches('.').to_ascii_lowercase());
        self.saved.remove(&h)
    }
    pub fn saved_sites(&self) -> Vec<String> { self.saved.iter().cloned().collect() }

    /// The app's code (never the AI) is about to type the saved password into the page at `page_url` (LC9).
    /// Ok(host) only if: not stopped, the browser is connected, the page is https on exactly a saved host.
    pub fn fill_saved_password(&mut self, page_url: &str) -> Result<String, &'static str> {
        let r = if self.stopped { Err("stopped") }
            else if self.servers.get("browser").map(|s| s.mode).unwrap_or_default() == Mode::Off { Err("not_connected") }
            else {
                match site_host(page_url) {
                    None => Err("not_a_safe_https_address"),
                    Some(h) if self.saved.contains(&h) => Ok(h),
                    Some(_) => Err("no_saved_password_for_this_site"),
                }
            };
        let verdict = match &r { Ok(_) => Verdict::Allow, Err(w) => Verdict::Refuse { why: w } };
        self.n += 1;
        self.log.push(LogLine { n: self.n, server: "browser".into(), tool: "fill_saved_password".into(), verdict });
        if self.log.len() > 500 { self.log.remove(0); }
        r
    }

    pub fn log(&self) -> &[LogLine] { &self.log }
}
