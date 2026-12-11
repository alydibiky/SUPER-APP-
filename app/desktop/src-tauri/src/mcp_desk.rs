//! MC1 (Ali's OK 2026-12-11, `mockups/rest_combined.html`): outside tools through MCP (the Model Context Protocol,
//! the standard way AI apps reach tools like Notion or GitHub). This file is the one place that:
//! - talks MCP to a tool: a program started on the laptop (stdio) or a web address (HTTP), JSON-RPC 2.0;
//! - keeps the list of tools Ali added (`mcp.json`); a tool's key (token) is kept in Windows Credential Manager,
//!   never in the file, never in the chat, never shown to the AI;
//! - asks Ali's OK once per tool, showing what it may do: every action is sorted by the action gate
//!   (`action_gate.rs`) into "reads (free)" and "asks first"; Ali connects it "reading only" or "reading + changes";
//! - runs what the chat AI asks for, through the gate: reading runs at once, anything that writes asks Ali on that
//!   exact step (one tap is for that step, once), payments and passwords are never, and a tool that is off can't run.
//! A server's own labels can only make a step stricter (the gate's rule), and an action the tool didn't list at
//! connect time is refused until Ali looks again ("Check again"), so a tool can't add new actions behind his back.

use crate::action_gate::{Gate, Kind, Mode, Step, Verdict};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const PROTOCOL: &str = "2025-06-18";
/// What the AI gets back from one call (longer answers are cut, and say so).
pub const MAX_OUT: usize = 20_000;
pub const MAX_TOOLS: usize = 200;
pub const MAX_SERVERS: usize = 30;
pub const CONNECT_WAIT: Duration = Duration::from_secs(60);
pub const CALL_WAIT: Duration = Duration::from_secs(120);

// ---------------------------------------------------------------------------------------------------------------
// What Ali adds

/// How the app reaches a tool. `key_env` (stdio) / the Authorization header (http) carry the key from the safe store.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Spec {
    pub name: String,
    /// "stdio" or "http"
    pub how: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub url: String,
    /// stdio: the name of the setting the program reads its key from (e.g. NOTION_TOKEN)
    #[serde(default)]
    pub key_env: String,
}

/// Ready-made tools (exact versions). Node.js runs the npm ones; the app says so when it isn't on the laptop.
pub fn presets() -> Value {
    json!([
        { "id": "notion", "name": "Notion", "how": "stdio", "command": "npx", "args": ["-y", "@notionhq/notion-mcp-server@2.6.1"], "key_env": "NOTION_TOKEN",
          "key_help": "Notion → Settings → Connections → Develop or manage integrations → New integration → copy the Internal Integration Secret. Then share the pages it may see with that integration.", "needs": "node", "licence": "MIT" },
        { "id": "github", "name": "GitHub", "how": "http", "url": "https://api.githubcopilot.com/mcp/",
          "key_help": "GitHub → Settings → Developer settings → Personal access tokens → Fine-grained → only the repositories you want, read access.", "needs": "", "licence": "MIT" },
        { "id": "custom", "name": "Other tool", "how": "stdio", "command": "", "args": [], "key_env": "", "key_help": "", "needs": "", "licence": "" }
    ])
}

/// Why a spec can't be used (None = fine). Keys never go in the command or the address.
pub fn spec_problem(s: &Spec) -> Option<&'static str> {
    let name = s.name.trim();
    if name.is_empty() || name.chars().count() > 60 { return Some("name"); }
    match s.how.as_str() {
        "stdio" => {
            if s.command.trim().is_empty() || s.command.contains(['\n', '\r', '\0']) { return Some("command"); }
            if s.args.len() > 40 || s.args.iter().any(|a| a.len() > 1000 || a.contains('\0')) { return Some("args"); }
            if !s.key_env.is_empty() && !s.key_env.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { return Some("key_env"); }
            if s.args.iter().any(|a| looks_like_key(a)) { return Some("key_in_args"); }
        }
        "http" => {
            let u = s.url.trim();
            let local = ["http://127.0.0.1", "http://localhost"].iter().any(|p| u.starts_with(p) && u[p.len()..].chars().next().map_or(true, |c| matches!(c, ':' | '/')));
            if !(u.starts_with("https://") || local) || u.contains(char::is_whitespace) || u.contains('@') { return Some("url"); }
            if looks_like_key(u) { return Some("key_in_args"); }
        }
        _ => return Some("how"),
    }
    None
}

/// A token pasted where it would be saved in plain text (ghp_…, secret_…, ntn_…, sk-…, a long random string).
pub fn looks_like_key(s: &str) -> bool {
    let low = s.to_ascii_lowercase();
    if ["ghp_", "github_pat_", "secret_", "ntn_", "sk-", "xoxb-", "token="].iter().any(|p| low.contains(p)) { return true; }
    s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).any(|w| w.len() >= 32 && w.chars().any(|c| c.is_ascii_digit()) && w.chars().any(|c| c.is_ascii_alphabetic()) && !w.contains('-') )
}

pub fn slug(name: &str) -> String {
    let s: String = name.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() { "tool".into() } else { s.chars().take(30).collect() }
}

// ---------------------------------------------------------------------------------------------------------------
// The wire

pub trait Wire: Send {
    /// Send one message; for a request (has "id") wait for its answer.
    fn send(&mut self, msg: &Value, wait: Duration) -> Result<Option<Value>, String>;
}

/// A program on the laptop: one JSON message per line on its stdin/stdout.
pub struct StdioWire { child: std::process::Child, input: std::process::ChildStdin, lines: Receiver<String> }

impl StdioWire {
    pub fn start(command: &str, args: &[String], env: &[(String, String)]) -> Result<Self, String> {
        let mut c = std::process::Command::new(resolve(command));
        c.args(args).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
        for (k, v) in env { c.env(k, v); }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut child = c.spawn().map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { "not_found".to_string() } else { format!("start: {e}") })?;
        let input = child.stdin.take().ok_or("no stdin")?;
        let out = child.stdout.take().ok_or("no stdout")?;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines() { let Ok(l) = line else { break }; if tx.send(l).is_err() { break; } }
        });
        Ok(Self { child, input, lines: rx })
    }
}

/// On Windows `npx` is `npx.cmd`.
fn resolve(cmd: &str) -> String {
    if cfg!(windows) && matches!(cmd, "npx" | "npm" | "uvx") { format!("{cmd}.cmd") } else { cmd.to_string() }
}

impl Drop for StdioWire { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }

impl Wire for StdioWire {
    fn send(&mut self, msg: &Value, wait: Duration) -> Result<Option<Value>, String> {
        let line = serde_json::to_string(msg).map_err(|e| e.to_string())?;
        writeln!(self.input, "{line}").and_then(|_| self.input.flush()).map_err(|_| "tool_closed".to_string())?;
        let Some(id) = msg.get("id").cloned() else { return Ok(None) };
        let end = Instant::now() + wait;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let l = match self.lines.recv_timeout(left) { Ok(l) => l, Err(RecvTimeoutError::Timeout) => return Err("timeout".into()), Err(_) => return Err("tool_closed".into()) };
            let Ok(v) = serde_json::from_str::<Value>(l.trim()) else { continue }; // a log line on stdout: skipped
            if v.get("id") == Some(&id) && v.get("method").is_none() { return Ok(Some(v)); }
            // the tool asks us something (ping, roots…): answer so it isn't left waiting
            if let (Some(rid), Some(m)) = (v.get("id"), v.get("method").and_then(|m| m.as_str())) {
                let reply = if m == "ping" { json!({ "jsonrpc": "2.0", "id": rid, "result": {} }) } else { json!({ "jsonrpc": "2.0", "id": rid, "error": { "code": -32601, "message": "not supported" } }) };
                let _ = writeln!(self.input, "{reply}");
            }
        }
    }
}

/// A web address (MCP "Streamable HTTP"): POST each message; the answer is JSON or a short event stream.
pub struct HttpWire { url: String, key: Option<String>, session: Option<String> }
impl HttpWire { pub fn new(url: &str, key: Option<String>) -> Self { Self { url: url.trim().to_string(), key, session: None } } }

/// The answer with this id inside an event stream ("data: {…}" lines).
pub fn from_events(body: &str, id: &Value) -> Option<Value> {
    let mut data = String::new();
    let mut found = None;
    for line in body.lines().chain(std::iter::once("")) {
        if let Some(d) = line.strip_prefix("data:") { data.push_str(d.trim_start()); continue; }
        if line.trim().is_empty() && !data.is_empty() {
            if let Ok(v) = serde_json::from_str::<Value>(&data) { if v.get("id") == Some(id) && v.get("method").is_none() { found = Some(v); } }
            data.clear();
        }
    }
    found
}

impl Wire for HttpWire {
    fn send(&mut self, msg: &Value, wait: Duration) -> Result<Option<Value>, String> {
        let agent: ureq::Agent = ureq::Agent::config_builder().max_redirects(0).http_status_as_error(false).timeout_global(Some(wait)).build().into();
        let mut req = agent.post(&self.url).header("Content-Type", "application/json").header("Accept", "application/json, text/event-stream").header("MCP-Protocol-Version", PROTOCOL);
        if let Some(k) = &self.key { req = req.header("Authorization", &format!("Bearer {k}")); }
        if let Some(s) = &self.session { req = req.header("Mcp-Session-Id", s); }
        let mut r = req.send(msg.to_string().as_bytes()).map_err(|e| format!("net: {e}"))?;
        if let Some(s) = r.headers().get("mcp-session-id").and_then(|v| v.to_str().ok()) { self.session = Some(s.to_string()); }
        let status = r.status().as_u16();
        if status == 401 || status == 403 { return Err("key_refused".into()); }
        let Some(id) = msg.get("id") else { return if status < 300 { Ok(None) } else { Err(format!("http {status}")) } };
        if status >= 300 { return Err(format!("http {status}")); }
        let events = r.headers().get("content-type").and_then(|v| v.to_str().ok()).is_some_and(|c| c.contains("event-stream"));
        let body = r.body_mut().with_config().limit(8 * 1024 * 1024).read_to_string().map_err(|e| format!("read: {e}"))?;
        if events { return from_events(&body, id).map(Some).ok_or_else(|| "no_answer".to_string()); }
        serde_json::from_str::<Value>(&body).map(Some).map_err(|_| "bad_answer".into())
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The client

/// One action a tool offers, as listed at connect time, with what the gate makes of its name and labels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolInfo {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub schema: Value,
    pub kind: Kind,
    #[serde(default)]
    pub read_only_hint: Option<bool>,
    #[serde(default)]
    pub destructive_hint: Option<bool>,
}

pub struct Client { wire: Box<dyn Wire>, next: u64 }

impl Client {
    pub fn new(wire: Box<dyn Wire>) -> Self { Self { wire, next: 0 } }
    fn request(&mut self, method: &str, params: Value, wait: Duration) -> Result<Value, String> {
        self.next += 1;
        let r = self.wire.send(&json!({ "jsonrpc": "2.0", "id": self.next, "method": method, "params": params }), wait)?.ok_or("no_answer")?;
        if let Some(e) = r.get("error") { return Err(format!("tool error: {}", e.get("message").and_then(|m| m.as_str()).unwrap_or("?"))); }
        r.get("result").cloned().ok_or_else(|| "no_result".into())
    }
    /// The MCP hello, then the list of actions (all pages, at most MAX_TOOLS).
    pub fn open(&mut self) -> Result<Vec<ToolInfo>, String> {
        let r = self.request("initialize", json!({ "protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": { "name": "Super App", "version": env!("CARGO_PKG_VERSION") } }), CONNECT_WAIT)?;
        if r.get("capabilities").and_then(|c| c.get("tools")).is_none() { return Err("no_tools".into()); }
        self.wire.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }), CONNECT_WAIT)?;
        let mut out = vec![];
        let mut cursor: Option<String> = None;
        for _ in 0..20 {
            let r = self.request("tools/list", cursor.as_ref().map_or(json!({}), |c| json!({ "cursor": c })), CONNECT_WAIT)?;
            for t in r.get("tools").and_then(|t| t.as_array()).cloned().unwrap_or_default() {
                let Some(name) = t.get("name").and_then(|n| n.as_str()) else { continue };
                if name.is_empty() || name.len() > 128 || out.iter().any(|x: &ToolInfo| x.name == name) { continue; }
                let ann = t.get("annotations").cloned().unwrap_or(json!({}));
                let (ro, de) = (ann.get("readOnlyHint").and_then(|v| v.as_bool()), ann.get("destructiveHint").and_then(|v| v.as_bool()));
                let step = Step { server: String::new(), tool: name.into(), args: json!({}), read_only_hint: ro, destructive_hint: de };
                let description: String = t.get("description").and_then(|d| d.as_str()).unwrap_or("").chars().take(400).collect();
                out.push(ToolInfo { name: name.into(), description, schema: t.get("inputSchema").cloned().unwrap_or(json!({ "type": "object" })), kind: Gate::kind(&step), read_only_hint: ro, destructive_hint: de });
                if out.len() >= MAX_TOOLS { return Ok(out); }
            }
            cursor = r.get("nextCursor").and_then(|c| c.as_str()).map(String::from);
            if cursor.is_none() { break; }
        }
        Ok(out)
    }
    /// Run one action: (the text it gave back, whether the tool said it failed).
    pub fn call(&mut self, tool: &str, args: &Value) -> Result<(String, bool), String> {
        let r = self.request("tools/call", json!({ "name": tool, "arguments": args }), CALL_WAIT)?;
        Ok((result_text(&r), r.get("isError").and_then(|v| v.as_bool()).unwrap_or(false)))
    }
}

/// The text parts of an MCP result (other parts are named, not passed on), cut to MAX_OUT.
pub fn result_text(r: &Value) -> String {
    let mut s = String::new();
    for c in r.get("content").and_then(|c| c.as_array()).cloned().unwrap_or_default() {
        match c.get("type").and_then(|t| t.as_str()) {
            Some("text") => { s.push_str(c.get("text").and_then(|t| t.as_str()).unwrap_or("")); s.push('\n'); }
            Some(other) => s.push_str(&format!("[{other} not shown]\n")),
            None => {}
        }
    }
    if s.is_empty() { if let Some(sc) = r.get("structuredContent") { s = sc.to_string(); } }
    if s.chars().count() > MAX_OUT { s = s.chars().take(MAX_OUT).collect::<String>() + "\n[cut: the answer was longer]"; }
    s.trim_end().to_string()
}

// ---------------------------------------------------------------------------------------------------------------
// Keys

pub trait Keys: Send + Sync {
    fn get(&self, id: &str) -> Option<String>;
    fn set(&self, id: &str, key: &str) -> Result<(), String>;
    fn remove(&self, id: &str);
}

/// Windows Credential Manager, one entry per tool ("SuperApp/mcp/<id>").
pub struct WinKeys;
#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
#[cfg(windows)]
impl Keys for WinKeys {
    fn get(&self, id: &str) -> Option<String> {
        use windows_sys::Win32::Security::Credentials::{CredFree, CredReadW, CREDENTIALW, CRED_TYPE_GENERIC};
        let name = wide(&format!("SuperApp/mcp/{id}"));
        let mut p: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY: NUL-terminated name alive for the call; the buffer Windows gives is read, then freed with CredFree.
        unsafe {
            if CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut p) == 0 || p.is_null() { return None; }
            let c = &*p;
            let blob = std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize).to_vec();
            CredFree(p as *const core::ffi::c_void);
            String::from_utf8(blob).ok()
        }
    }
    fn set(&self, id: &str, key: &str) -> Result<(), String> {
        use windows_sys::Win32::Security::Credentials::{CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC};
        let mut name = wide(&format!("SuperApp/mcp/{id}"));
        let mut user = wide("mcp");
        let mut blob = key.as_bytes().to_vec();
        let c = CREDENTIALW { Type: CRED_TYPE_GENERIC, TargetName: name.as_mut_ptr(), CredentialBlobSize: blob.len() as u32, CredentialBlob: blob.as_mut_ptr(), Persist: CRED_PERSIST_LOCAL_MACHINE, UserName: user.as_mut_ptr(), ..Default::default() };
        // SAFETY: every pointer in `c` points into a buffer alive until the call returns.
        let ok = unsafe { CredWriteW(&c, 0) } != 0;
        blob.iter_mut().for_each(|b| *b = 0);
        if ok { Ok(()) } else { Err("store_failed".into()) }
    }
    fn remove(&self, id: &str) {
        use windows_sys::Win32::Security::Credentials::{CredDeleteW, CRED_TYPE_GENERIC};
        let name = wide(&format!("SuperApp/mcp/{id}"));
        // SAFETY: NUL-terminated name alive for the call.
        unsafe { CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) };
    }
}
/// Elsewhere there is no safe store: a key is never kept (a tool that needs one can't be added).
#[cfg(not(windows))]
impl Keys for WinKeys {
    fn get(&self, _: &str) -> Option<String> { None }
    fn set(&self, _: &str, _: &str) -> Result<(), String> { Err("no_safe_store".into()) }
    fn remove(&self, _: &str) {}
}
/// Keys in memory (tests).
#[derive(Default)]
pub struct MemKeys(pub Mutex<BTreeMap<String, String>>);
impl Keys for MemKeys {
    fn get(&self, id: &str) -> Option<String> { self.0.lock().unwrap().get(id).cloned() }
    fn set(&self, id: &str, key: &str) -> Result<(), String> { self.0.lock().unwrap().insert(id.into(), key.into()); Ok(()) }
    fn remove(&self, id: &str) { self.0.lock().unwrap().remove(id); }
}

// ---------------------------------------------------------------------------------------------------------------
// The desk

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Saved {
    pub id: String,
    pub spec: Spec,
    /// off until Ali's OK; then reading only, or reading + changes (each change asks)
    pub mode: Mode,
    pub tools: Vec<ToolInfo>,
    /// when Ali OK'd it (ms); None = added, not yet OK'd
    #[serde(default)]
    pub ok_at: Option<u64>,
    #[serde(default)]
    pub has_key: bool,
}

/// Makes the wire for a saved tool (the real one starts programs / calls addresses; tests use a fake).
pub type Opener = Box<dyn Fn(&Spec, Option<String>) -> Result<Box<dyn Wire>, String> + Send + Sync>;

pub fn real_opener() -> Opener {
    Box::new(|s: &Spec, key: Option<String>| -> Result<Box<dyn Wire>, String> {
        match s.how.as_str() {
            "http" => Ok(Box::new(HttpWire::new(&s.url, key))),
            _ => {
                let env: Vec<(String, String)> = match (s.key_env.is_empty(), key) { (false, Some(k)) => vec![(s.key_env.clone(), k)], _ => vec![] };
                Ok(Box::new(StdioWire::start(&s.command, &s.args, &env)?))
            }
        }
    })
}

pub struct McpDesk {
    file: Option<PathBuf>,
    keys: Box<dyn Keys>,
    open: Opener,
    pub(crate) state: Mutex<(Vec<Saved>, Gate)>,
    live: Mutex<BTreeMap<String, Client>>,
}

/// What the chat gets back from one step.
#[derive(Debug, Clone, PartialEq)]
pub enum Ran { Done { text: String, failed: bool }, Refused(&'static str), Failed(String) }

impl McpDesk {
    pub fn open(file: Option<PathBuf>, keys: Box<dyn Keys>, open: Opener) -> Self {
        let list: Vec<Saved> = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let mut gate = Gate::new();
        for s in &list { gate.set(&s.id, if s.ok_at.is_some() { s.mode } else { Mode::Off }, false); }
        // the emergency stop survives a restart (a marker file next to the list)
        if file.as_ref().is_some_and(|f| f.with_extension("stopped").exists()) { gate.stop(); }
        Self { file, keys, open, state: Mutex::new((list, gate)), live: Mutex::new(BTreeMap::new()) }
    }
    fn keep(&self, list: &[Saved]) -> Result<(), String> {
        let Some(f) = &self.file else { return Ok(()) };
        if let Some(d) = f.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        let tmp = f.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(list).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, f).map_err(|e| e.to_string())
    }
    pub fn list(&self) -> Vec<Saved> { self.state.lock().unwrap().0.clone() }

    fn connect(&self, id: &str, spec: &Spec) -> Result<Vec<ToolInfo>, String> {
        let wire = (self.open)(spec, self.keys.get(id))?;
        let mut c = Client::new(wire);
        let tools = c.open()?;
        self.live.lock().unwrap().insert(id.to_string(), c);
        Ok(tools)
    }

    /// Add a tool: start it, list what it can do, keep it OFF until Ali's OK. A key goes to the safe store only.
    pub fn add(&self, spec: Spec, key: Option<String>) -> Result<Saved, String> {
        if let Some(p) = spec_problem(&spec) { return Err(format!("bad_{p}")); }
        let id = {
            let st = self.state.lock().unwrap();
            if st.0.len() >= MAX_SERVERS { return Err("too_many".into()); }
            let base = slug(&spec.name);
            let mut id = base.clone();
            let mut n = 2;
            while st.0.iter().any(|s| s.id == id) || id == "pc" { id = format!("{base}-{n}"); n += 1; }
            id
        };
        let key = key.map(|k| k.trim().to_string()).filter(|k| !k.is_empty());
        if let Some(k) = &key { self.keys.set(&id, k)?; }
        let tools = match self.connect(&id, &spec) { Ok(t) => t, Err(e) => { if key.is_some() { self.keys.remove(&id); } return Err(e); } };
        let saved = Saved { id: id.clone(), spec, mode: Mode::Off, tools, ok_at: None, has_key: key.is_some() };
        let mut st = self.state.lock().unwrap();
        st.0.push(saved.clone());
        st.1.set(&id, Mode::Off, false);
        self.keep(&st.0)?;
        Ok(saved)
    }

    /// Ali's OK (once): reading only, or reading + changes (each change still asks). `None` turns it off.
    pub fn set_mode(&self, id: &str, mode: Option<Mode>, now_ms: u64) -> Result<(), String> {
        let mut st = self.state.lock().unwrap();
        let (list, gate) = &mut *st;
        let s = list.iter_mut().find(|s| s.id == id).ok_or("no_tool")?;
        match mode {
            Some(Mode::Off) | None => { s.mode = Mode::Off; }
            Some(m) => { s.mode = m; if s.ok_at.is_none() { s.ok_at = Some(now_ms); } }
        }
        gate.set(id, s.mode, false);
        let list = list.clone();
        drop(st);
        if mode.is_none() || mode == Some(Mode::Off) { self.live.lock().unwrap().remove(id); }
        self.keep(&list)
    }

    /// "Check again": list its actions anew. New actions mean a new OK (the tool goes off until Ali says).
    pub fn refresh(&self, id: &str) -> Result<Saved, String> {
        let spec = self.list().into_iter().find(|s| s.id == id).ok_or("no_tool")?.spec;
        self.live.lock().unwrap().remove(id);
        let tools = self.connect(id, &spec)?;
        let mut st = self.state.lock().unwrap();
        let (list, gate) = &mut *st;
        let s = list.iter_mut().find(|s| s.id == id).ok_or("no_tool")?;
        let new_ones = tools.iter().any(|t| !s.tools.iter().any(|o| o.name == t.name && o.kind >= t.kind));
        if new_ones { s.mode = Mode::Off; s.ok_at = None; gate.set(id, Mode::Off, false); }
        s.tools = tools;
        let out = s.clone();
        let list = list.clone();
        drop(st);
        self.keep(&list)?;
        Ok(out)
    }

    /// Remove a tool and its key (the screen asks Ali first).
    pub fn remove(&self, id: &str) -> Result<(), String> {
        let mut st = self.state.lock().unwrap();
        let before = st.0.len();
        st.0.retain(|s| s.id != id);
        if st.0.len() == before { return Err("no_tool".into()); }
        st.1.set(id, Mode::Off, false);
        let list = st.0.clone();
        drop(st);
        self.live.lock().unwrap().remove(id);
        self.keys.remove(id);
        self.keep(&list)
    }

    /// The step the AI wants, with the labels the tool gave at connect time (None: not a listed action of an OK'd tool).
    pub fn step(&self, server: &str, tool: &str, args: &Value) -> Option<Step> {
        let st = self.state.lock().unwrap();
        let s = st.0.iter().find(|s| s.id == server)?;
        let t = s.tools.iter().find(|t| t.name == tool)?;
        Some(Step { server: server.into(), tool: tool.into(), args: args.clone(), read_only_hint: t.read_only_hint, destructive_hint: t.destructive_hint })
    }

    /// What the gate says (logged).
    pub fn check(&self, step: &Step) -> Verdict { self.state.lock().unwrap().1.check(step) }

    /// Run a step the AI asked for. `ask` is Ali's tap on this exact step (only called when the gate says Ask).
    pub fn run(&self, server: &str, tool: &str, args: &Value, ask: &mut dyn FnMut(&Step, Kind) -> bool) -> Ran {
        let Some(step) = self.step(server, tool, args) else { return Ran::Refused("unknown_action") };
        match self.check(&step) {
            Verdict::Refuse { why } => return Ran::Refused(why),
            Verdict::Allow => {}
            Verdict::Ask { kind, .. } => {
                if !ask(&step, kind) { return Ran::Refused("ali_said_no"); }
                if let Err(why) = self.state.lock().unwrap().1.press_allow(&step) { return Ran::Refused(why); }
            }
        }
        // the last check, right before it runs (the press is used here, once)
        if let Err(why) = self.state.lock().unwrap().1.may_run(&step) { return Ran::Refused(why); }
        let spec = match self.list().into_iter().find(|s| s.id == server) { Some(s) => s.spec, None => return Ran::Refused("unknown_action") };
        let mut live = self.live.lock().unwrap();
        if !live.contains_key(server) {
            match (self.open)(&spec, self.keys.get(server)).and_then(|w| { let mut c = Client::new(w); c.open().map(|_| c) }) {
                Ok(c) => { live.insert(server.into(), c); }
                Err(e) => return Ran::Failed(e),
            }
        }
        let r = live.get_mut(server).unwrap().call(tool, args);
        match r {
            Ok((text, failed)) => Ran::Done { text, failed },
            Err(e) => { live.remove(server); Ran::Failed(e) }
        }
    }

    /// What the AI is told it can use: the actions of tools Ali OK'd (reading only: the reading ones).
    pub fn offered(&self) -> Vec<(String, String, ToolInfo)> {
        let st = self.state.lock().unwrap();
        let mut v = vec![];
        for s in st.0.iter().filter(|s| s.ok_at.is_some() && s.mode != Mode::Off) {
            for t in &s.tools {
                if matches!(t.kind, Kind::Payment | Kind::Secret) { continue; }
                if s.mode == Mode::ReadOnly && t.kind != Kind::Read { continue; }
                v.push((s.id.clone(), s.spec.name.clone(), t.clone()));
            }
        }
        v
    }

    /// The emergency stop (Settings): nothing outside runs until it's lifted.
    pub fn stop(&self, on: bool) {
        let mut st = self.state.lock().unwrap();
        if on { st.1.stop() } else { st.1.resume() }
        if let Some(f) = &self.file {
            let m = f.with_extension("stopped");
            if on { if let Some(d) = m.parent() { let _ = std::fs::create_dir_all(d); } let _ = std::fs::write(&m, b"stopped"); } else { let _ = std::fs::remove_file(&m); }
        }
    }

    /// For the screen: the tools, each action with "reads (free)" or "asks first", whether a key is kept.
    pub fn view(&self) -> Value {
        let st = self.state.lock().unwrap();
        let list: Vec<Value> = st.0.iter().map(|s| json!({
            "id": s.id, "name": s.spec.name, "how": s.spec.how, "where": if s.spec.how == "http" { s.spec.url.clone() } else { std::iter::once(s.spec.command.clone()).chain(s.spec.args.iter().cloned()).collect::<Vec<_>>().join(" ") },
            "mode": s.mode, "ok": s.ok_at.is_some(), "has_key": s.has_key,
            "tools": s.tools.iter().map(|t| json!({ "name": t.name, "description": t.description, "kind": t.kind,
                "may": match t.kind { Kind::Read => "free", Kind::Payment | Kind::Secret => "never", _ => "asks" } })).collect::<Vec<_>>(),
        })).collect();
        json!({ "tools": list, "presets": presets(), "stopped": st.1.stopped(), "log": st.1.log().iter().rev().take(30).collect::<Vec<_>>() })
    }
}

/// Whether Node.js (for npx tools) is on this laptop.
pub fn has_node() -> bool {
    let mut c = std::process::Command::new(resolve("npx"));
    c.arg("--version").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c.status().map(|s| s.success()).unwrap_or(false)
}

// ---------------------------------------------------------------------------------------------------------------
// The screen's commands (Settings → Outside tools). Slow steps (starting a tool) run off the main thread.

type St<'a> = tauri::State<'a, std::sync::Arc<McpDesk>>;
fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }

#[tauri::command]
pub async fn mcp_view(desk: St<'_>) -> Result<Value, String> {
    let d = desk.inner().clone();
    tauri::async_runtime::spawn_blocking(move || { let mut v = d.view(); v["node"] = json!(has_node()); v }).await.map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn mcp_add(desk: St<'_>, spec: Spec, key: Option<String>) -> Result<Saved, String> {
    let d = desk.inner().clone();
    tauri::async_runtime::spawn_blocking(move || d.add(spec, key)).await.map_err(|e| e.to_string())?
}
/// mode: "read_only" | "ask_for_changes" | "off"
#[tauri::command]
pub fn mcp_mode(desk: St<'_>, id: String, mode: Mode) -> Result<(), String> { desk.set_mode(&id, Some(mode), now_ms()) }
#[tauri::command]
pub async fn mcp_refresh(desk: St<'_>, id: String) -> Result<Saved, String> {
    let d = desk.inner().clone();
    tauri::async_runtime::spawn_blocking(move || d.refresh(&id)).await.map_err(|e| e.to_string())?
}
#[tauri::command]
pub fn mcp_remove(desk: St<'_>, id: String) -> Result<(), String> { desk.remove(&id) }
#[tauri::command]
pub fn mcp_stop(desk: St<'_>, on: bool) { desk.stop(on) }
