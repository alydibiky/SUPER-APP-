//! The tools the AI can call in the chat (Ali's AI1, X-AI, M-AI; 2026-12-05). The model decides when
//! to use them, like Claude; this file runs them and checks what goes in and out:
//! - `maths`: the Python solver helper (app/sidecar/maths/solver.py). It computes exactly and puts
//!   every answer back into the question to check it ("checked": true).
//! - `remember`: the model decides what is worth remembering, the group and the wording; code stores
//!   it safely (memory_store.rs: same fact kept once, passwords / keys / card numbers refused).
//! - `recall`: finds what was remembered (any Arabic spelling), newest first.
//! - M-U2: a fact with money in it (`is_price`: a number + a currency) is shown to Ali first; only his
//!   "Remember" saves it, because prices go into quotes.
//! - M-U4 `forget`: code finds the facts, Ali sees the list and is asked; only "Forget them" moves
//!   them to the trash (Undo on the line or the Memory screen). An empty query is refused.
//!
//! Nothing here sends anything off the laptop.

use crate::memory_store::{is_price, Added, MemError, MemoryStore, GROUPS};
use crate::code_tool::CodeAsk;

/// At most this many facts are listed (and forgotten) by one `forget` call.
pub const FORGET_MAX: usize = 50;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Stdio};
use std::sync::Mutex;
use std::time::Duration;
use superapp_engine::agent::{ToolOut, ToolSpec};
use superapp_engine::stream::ToolCall;

pub const MATHS_OPS: &[&str] = &["solve", "diff", "integrate", "limit", "det", "inverse", "simplify", "factor", "expand", "evaluate"];
/// Longest a maths request may take, start-up included (the helper itself stops a sum after 10 s).
pub const MATHS_WAIT: Duration = Duration::from_secs(40);

/// The Python maths helper, started once and kept running (one JSON line in, one out).
pub struct MathsHelper {
    python: String,
    script: PathBuf,
    proc: Mutex<Option<(Child, ChildStdin, BufReader<ChildStdout>)>>,
}

impl MathsHelper {
    pub fn new(python: String, script: PathBuf) -> Self { Self { python, script, proc: Mutex::new(None) } }

    /// Where the helper is: SUPERAPP_MATHS (a solver.py), next to the app, or the source folder (development).
    pub fn find(exe_dir: Option<PathBuf>) -> Option<Self> {
        let python = crate::code_tool::python().to_string_lossy().into_owned();
        let candidates = [
            std::env::var("SUPERAPP_MATHS").ok().map(PathBuf::from),
            exe_dir.map(|d| d.join("sidecar").join("maths").join("solver.py")),
            Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("maths").join("solver.py")),
        ];
        candidates.into_iter().flatten().find(|p| p.is_file()).map(|s| Self::new(python, s))
    }

    /// Task 28 calc helper (units, Egypt working days, EGP money): SUPERAPP_CALC, next to the app, or the source folder.
    /// The same one-line-in, one-line-out runner as the maths helper.
    pub fn find_calc(exe_dir: Option<PathBuf>) -> Option<Self> {
        let python = crate::code_tool::python().to_string_lossy().into_owned();
        let candidates = [
            std::env::var("SUPERAPP_CALC").ok().map(PathBuf::from),
            exe_dir.map(|d| d.join("sidecar").join("calc").join("calc.py")),
            Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("calc").join("calc.py")),
        ];
        candidates.into_iter().flatten().find(|p| p.is_file()).map(|s| Self::new(python, s))
    }

    /// One request → one result (JSON). A helper that fails or is too slow is stopped and started again next time.
    pub fn ask(&self, req: &Value) -> Result<Value, String> {
        let mut g = self.proc.lock().unwrap();
        if g.is_none() {
            // -I: Python ignores the user's own folders and settings (nothing planted there can load)
            let mut c = crate::code_tool::py_cmd(&self.python)
                .arg(&self.script)
                .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
                .spawn().map_err(|e| format!("start: {e}"))?;
            let (i, o) = (c.stdin.take().ok_or("no stdin")?, c.stdout.take().ok_or("no stdout")?);
            *g = Some((c, i, BufReader::new(o)));
        }
        let (child, stdin, _) = g.as_mut().unwrap();
        if writeln!(stdin, "{req}").and_then(|_| stdin.flush()).is_err() {
            let _ = child.kill();
            *g = None;
            return Err("the maths helper stopped".into());
        }
        // read the answer on a helper thread, so a stuck helper can't hold the chat
        let (mut c, i, mut o) = g.take().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let h = std::thread::spawn(move || { let mut line = String::new(); let r = o.read_line(&mut line); let _ = tx.send((r.map(|_| line), o)); });
        match rx.recv_timeout(MATHS_WAIT) {
            Ok((Ok(line), o)) if !line.trim().is_empty() => {
                let _ = h.join();
                *g = Some((c, i, o));
                serde_json::from_str(&line).map_err(|_| "unreadable answer".to_string())
            }
            Ok(_) => { let _ = c.kill(); Err("the maths helper stopped".into()) }
            Err(_) => { let _ = c.kill(); Err("the maths helper took too long".into()) }
        }
    }
}

impl Drop for MathsHelper {
    fn drop(&mut self) { if let Some((mut c, _, _)) = self.proc.lock().unwrap().take() { let _ = c.kill(); } }
}

/// What one tool did, for the screen (and the chat file).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, Default)]
pub struct ToolNote {
    pub tool: String,
    pub ok: bool,
    /// What went in (maths: the expression; remember: the fact; recall: the words looked for).
    pub input: String,
    /// What came out, short (maths: the answers; remember: saved | already | refused:<kind>; recall: how many).
    pub output: String,
    /// maths: "exact" | "approximate"; checked = the helper put the answer back and it fitted.
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub checked: bool,
    /// remember: the fact's id, so "Undo" can move it to the trash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_id: Option<u64>,
    /// forget (M-U4): the facts moved to the trash after Ali's "Forget them" (Undo puts them back).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forgot: Vec<u64>,
    #[serde(default)]
    pub group: String,
    /// run_code: the code, its output and what was saved ("Show code + output").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<Box<crate::code_tool::CodeDetail>>,
    /// maths (X-U1–U4): what was understood, the steps with their own checks, the request (Edit / panel).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maths: Option<Box<MathsDetail>>,
    /// make_file (F-U1–U4): the file card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<Box<crate::file_tool::FileDetail>>,
    /// own_file (DOC-U5, U8): the new copies made from Ali's own files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<Box<crate::own_tool::OwnDetail>>,
    /// excel_folder (X2): where every value came from (file, sheet, cell), each with Open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub excel: Option<Box<crate::excel_folder::ExcelDetail>>,
}

/// One teacher-style step (X-U2): `say` is a word the screen turns into a sentence, `ok` = code checked it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, Default)]
pub struct MathsStep {
    pub say: String,
    pub math: String,
    pub ok: bool,
}

/// The maths card's content (X-U1 "I understood" + Edit, X-U2 steps, X-U3 panel, X-U4 approximate).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, Default)]
pub struct MathsDetail {
    /// The request as sent to the helper (op, expr / exprs / matrix, var, from, to, at, order).
    pub req: Value,
    pub understood: Vec<String>,
    pub answer: Vec<String>,
    #[serde(default)]
    pub steps: Vec<MathsStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub real_count: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complex_count: Option<u64>,
    /// An exact formula exists but is too long: the answers are decimals marked ≈ (X-U4).
    #[serde(default)]
    pub long_exact: bool,
}

/// The one place a helper result becomes the card's content (chat and maths panel both use it).
pub fn maths_detail(req: &Value, r: &Value) -> MathsDetail {
    let strs = |k: &str| r[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let mut req = req.clone();
    if let Some(o) = req.as_object_mut() { o.retain(|k, _| ["op", "expr", "exprs", "var", "from", "to", "at", "dir", "order", "matrix"].contains(&k.as_str())); }
    MathsDetail {
        req,
        understood: strs("understood"),
        answer: strs("answer"),
        steps: serde_json::from_value(r["steps"].clone()).unwrap_or_default(),
        real_count: r["real_count"].as_u64(),
        complex_count: r["complex_count"].as_u64(),
        long_exact: r["long_exact"] == true,
    }
}

#[derive(Default)]
pub struct ToolBox {
    pub maths: Option<MathsHelper>,
    /// Task 28: exact units, Egypt working days and EGP money/VAT (calc.py; no float anywhere).
    pub calc: Option<MathsHelper>,
    pub memory: Option<MemoryStore>,
    /// C-AI: the locked code box (missing on a computer where it can't be locked: then not offered).
    pub code: Option<crate::code_tool::CodeTool>,
    /// F-AI: Word / Excel / PowerPoint / PDF files (missing if the maker isn't next to the app).
    pub files: Option<crate::file_tool::FileTool>,
    /// DS2: Ali's assistants and brand kit.
    pub assistants: Option<crate::assistants_store::AssistantStore>,
    /// DOC-U5: Ali's own files (read, change, fill, merge, split; always a new copy).
    pub own: Option<crate::own_tool::OwnTool>,
    /// DS2b: Ali's own changes on the Save card ("Change"), used instead of the AI's draft when he taps Save.
    pub assistant_edit: std::sync::Mutex<Option<crate::assistants_store::Assistant>>,
    /// X1–X5: Excel files in the OneDrive folder on the laptop (read only; offered only when the folder exists).
    pub excel: Option<std::sync::Arc<crate::excel_folder::ExcelFolder>>,
    /// MC1: outside tools through MCP (only the ones Ali OK'd are offered; every step goes through the action gate).
    pub mcp: Option<std::sync::Arc<crate::mcp_desk::McpDesk>>,
    /// PA3: steps waiting for Ali's Yes (phone or laptop); shared by every chat desk.
    pub pending: Option<std::sync::Arc<crate::pending_actions::PendingActions>>,
    /// PA3: this desk answers a phone message: a step that needs Ali's OK waits in `pending` instead of asking now.
    pub defer: std::sync::atomic::AtomicBool,
    /// LC1/LC2: read a site Ali added in Settings → Sites, with his own sign-in (reading never asks).
    pub sites: Option<std::sync::Arc<dyn crate::sites_desk::SiteReader>>,
    /// DA1: sends one exact email after Ali's Yes (Gmail, only while Settings → Connections allows sending).
    pub send_mail: Option<std::sync::Arc<dyn Fn(&crate::connections::Card) -> Result<(), String> + Send + Sync>>,
}

impl ToolBox {
    /// The tools this laptop has right now (a missing helper is simply not offered).
    pub fn specs(&self) -> Vec<ToolSpec> {
        let mut v = vec![];
        if self.code.is_some() { v.push(crate::code_tool::spec()); }
        if let Some(sr) = &self.sites {
            let list = sr.sites();
            if !list.is_empty() {
                let names: Vec<String> = list.iter().map(|(_, n, h)| format!("\"{n}\" ({h})")).collect();
                v.push(ToolSpec { name: "read_site".into(), description: format!("Read a website Ali added in Settings → Sites, signed in as him, and get its text as it is now. Only these sites: {}. Reading needs no OK. To click or fill something use site_act.", names.join(", ")), parameters: json!({
                    "type": "object",
                    "properties": { "site": { "type": "string", "description": "the site's name or address, exactly as listed" } },
                    "required": ["site"]
                }) });
                v.push(ToolSpec { name: "site_act".into(), description: format!("Do steps on one of Ali's sites like a person, signed in as him: click a button or link by its words, type into a box found by its label, choose an option, press Enter. Only these sites: {}. Up to {} steps; read_site first so you use the page's real words. Clicking and typing need no OK; a step that sends, submits, signs up, orders, confirms or deletes waits for Ali's Yes. It never pays and never types passwords: tell Ali to do those himself.", names.join(", "), crate::sites_store::MAX_ACTS), parameters: json!({
                    "type": "object",
                    "properties": {
                        "site": { "type": "string", "description": "the site's name or address, exactly as listed" },
                        "steps": { "type": "array", "items": { "type": "object", "properties": {
                            "do": { "type": "string", "enum": ["go", "click", "type", "select", "enter"], "description": "go (first step only: a page of the same site, e.g. /tenders), click, type, select an option, enter (submit the box's form)" },
                            "target": { "type": "string", "description": "the button's or link's words, or the box's label/placeholder, as the page shows them" },
                            "text": { "type": "string", "description": "type: what to type; select: the option's words" }
                        }, "required": ["do", "target"] } }
                    },
                    "required": ["site", "steps"]
                }) });
            }
        }
        if let Some(m) = &self.mcp { if let Some(sp) = mcp_spec(&m.offered()) { v.push(sp); } }
        if let Some(f) = &self.files { v.push(crate::file_tool::spec(&crate::file_tool::templates(&f.templates))); }
        if self.own.is_some() { v.push(crate::own_tool::spec()); }
        if let Some(f) = self.excel.as_ref().and_then(|e| e.folder()) { v.push(crate::excel_folder::spec(&f.display().to_string())); }
        if self.maths.is_some() {
            v.push(ToolSpec { name: "maths".into(), description: "Exact maths by a computer algebra helper that checks its own answers. Use it for equations, derivatives, integrals, limits, matrices, simplifying and any calculation that is not trivial; never work these out in your head. Write maths with ^ for powers, * optional, sqrt(), pi, e, I. Then explain the steps simply.".into(), parameters: json!({
                "type": "object",
                "properties": {
                    "op": { "type": "string", "enum": MATHS_OPS },
                    "expr": { "type": "string", "description": "The expression or equation, e.g. \"x^2 - 5x + 6 = 0\"" },
                    "exprs": { "type": "array", "items": { "type": "string" }, "description": "solve: several equations at once" },
                    "var": { "type": "string", "description": "The variable(s), e.g. \"x\" or \"x,y\"" },
                    "from": { "type": "string" }, "to": { "type": "string" },
                    "at": { "type": "string", "description": "limit: the point (oo = infinity)" },
                    "order": { "type": "integer" },
                    "matrix": { "type": "array", "items": { "type": "array", "items": { "type": "string" } } }
                },
                "required": ["op"]
            }) });
        }
        if self.calc.is_some() {
            v.push(ToolSpec { name: "calc".into(), description: "Exact everyday numbers, checked by code: unit conversions (t, kg, kN, m, ft, bar, psi, kW, hp, L, gal), Egypt working days and dates (weekend Friday + Saturday, official holidays), how old a crane is from its model year, and EGP money (VAT 14 %, net from gross, sums like 3 × 1,250.50 + 400). Pass Ali's question as one short sentence; never work these out in your head. If it says unknown, ask Ali to say it another way.".into(), parameters: json!({
                "type": "object",
                "properties": { "question": { "type": "string", "description": "e.g. \"50 t to kN\", \"10 working days after 2026-12-09\", \"VAT on 12,500 EGP\"" } },
                "required": ["question"]
            }) });
        }
        if self.assistants.is_some() {
            v.push(ToolSpec { name: "save_assistant".into(), description: "Make an assistant for one kind of Ali's work when he tells you how to work for it (\"when I'm doing X, use Y theme and answer Z way\", \"لما أعمل X استخدم Y ورد بطريقة Z\"). Code shows Ali a Save card; it is saved only if he taps Save, and the app then uses it by itself whenever his message has one of the used_when words. Write the fields in his language. Not for one-off requests.".into(), parameters: json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Short, e.g. \"Crane quotes · Gulf clients\" (at most 60 characters)" },
                    "theme": { "type": "string", "enum": crate::assistants_store::THEMES, "description": "nile = Nile gold (calm, premium), steel = Site steel (safety yellow), blueprint = technical, desert = warm sand, plain = white, brand = Ali's brand kit colours" },
                    "answers": { "type": "string", "description": "How to answer, in his words: language, tone, units, what to always ask" },
                    "used_when": { "type": "array", "items": { "type": "string" }, "description": "1 to 20 short words or phrases from his message that mean this kind of work, in Arabic and English" }
                },
                "required": ["name", "theme", "answers", "used_when"]
            }) });
        }
        if self.memory.is_some() {
            v.push(ToolSpec { name: "remember".into(), description: "Save one lasting fact Ali told you, in his words or shorter: prices and rates, clients, companies, people, his preferences. One fact per call. A fact with a price in it is shown to Ali first and saved only if he says Remember. Never passwords, codes, keys or card numbers (they are refused). Not for small talk or things true only today.".into(), parameters: json!({
                "type": "object",
                "properties": { "group": { "type": "string", "enum": GROUPS }, "text": { "type": "string" } },
                "required": ["group", "text"]
            }) });
            v.push(ToolSpec { name: "forget".into(), description: "Forget what Ali asks you to forget (\"forget everything about Al-Sayer\", \"انسى سعر الـ LTM\"). Code finds the matching facts, shows Ali the list and asks him; only his yes deletes them (to the Memory trash, with Undo). Give a few words that name what to forget.".into(), parameters: json!({
                "type": "object",
                "properties": { "query": { "type": "string", "description": "A few words, Arabic or English, e.g. \"Al-Sayer\"" } },
                "required": ["query"]
            }) });
            v.push(ToolSpec { name: "recall".into(), description: "Look up what Ali told you before (prices, clients, companies, people, preferences). Use it before saying you don't know something about his work.".into(), parameters: json!({
                "type": "object",
                "properties": { "query": { "type": "string", "description": "A few words, Arabic or English; empty = the newest facts" } },
                "required": ["query"]
            }) });
        }
        v
    }

    /// The chat's way in: like `exec`, but a price to remember (M-U2) and anything to forget (M-U4)
    /// ask Ali first through `ask` (the turn waits for his tap; true = Remember / Forget them).
    pub fn exec_asking(&self, c: &ToolCall, now_ms: u64, ask: &mut dyn FnMut(CodeAsk) -> bool, note: &mut Option<ToolNote>) -> ToolOut {
        let args: Value = serde_json::from_str(&c.arguments).unwrap_or(json!({}));
        let s = |k: &str| args.get(k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let q = |why: &str, purpose: String, facts: Vec<[String; 3]>| CodeAsk { id: 0, why: why.into(), purpose, code: String::new(), files: vec![], money: vec![], facts };
        match c.name.as_str() {
            "outside_tool" if self.mcp.is_some() => {
                let m = self.mcp.as_ref().unwrap();
                let (server, tool) = (s("tool_id"), s("action"));
                let a = args.get("args").cloned().filter(|a| a.is_object()).unwrap_or(json!({}));
                let name = m.list().into_iter().find(|x| x.id == server).map(|x| x.spec.name).unwrap_or_else(|| server.clone());
                let mut n = ToolNote { tool: "outside_tool".into(), input: format!("{name} · {tool}"), ..Default::default() };
                let defer = self.defer.load(std::sync::atomic::Ordering::SeqCst);
                let mut waiting: Option<Result<String, &'static str>> = None;
                let r = m.run(&server, &tool, &a, &mut |step, kind| if defer {
                    // PA3: from the phone: this exact step waits for Ali's Yes (phone or laptop), once
                    waiting = Some(self.pending.as_ref().map_or(Err("no_waiting_list"), |p| p.add("mcp", &format!("{name} · {}", step.tool), &serde_json::to_string_pretty(&step.args).unwrap_or_default(),
                        json!({ "server": step.server, "tool": step.tool, "args": step.args, "kind": format!("{kind:?}").to_lowercase() }), now_ms)));
                    false
                } else { ask(CodeAsk { id: 0, why: "mcp".into(), purpose: format!("{name} · {}", step.tool),
                    code: serde_json::to_string_pretty(&step.args).unwrap_or_default(), files: vec![], money: vec![], facts: vec![[format!("{kind:?}").to_lowercase(), name.clone(), step.tool.clone()]] }) });
                if let Some(w) = waiting {
                    n.output = if w.is_ok() { "waiting".into() } else { "refused:too_many_waiting".into() };
                    *note = Some(n);
                    return match w {
                        Ok(_) => ToolOut::err(&format!("NOT done yet: this step changes something, so it waits for Ali's Yes on his phone or laptop ({name} · {tool}). Tell him exactly what it will do and that it runs only when he taps Yes.")),
                        Err(e) => ToolOut::err(&format!("not done ({e}): too many steps are already waiting for Ali's answer; tell him.")),
                    };
                }
                let out = match r {
                    crate::mcp_desk::Ran::Done { text, failed } => { n.ok = !failed; n.output = if failed { "tool_failed".into() } else { "done".into() }; ToolOut::ok(json!({ "tool": name, "action": tool, "failed": failed, "result": text })) }
                    crate::mcp_desk::Ran::Refused(why) => { n.output = format!("refused:{why}"); ToolOut::err(&format!("not run ({why}). {}", match why {
                        "ali_said_no" => "Ali tapped No: don't try it again; tell him it wasn't done.",
                        "read_only" => "This tool is connected for reading only; Ali can allow changes in Settings → Outside tools.",
                        "not_connected" => "This tool is off; Ali can turn it on in Settings → Outside tools.",
                        "unknown_action" => "Use only the tool_id and action names listed in this tool's description.",
                        "payments_never" | "passwords_never" => "The app never does this through an outside tool.",
                        _ => "Tell Ali." })) }
                    crate::mcp_desk::Ran::Failed(e) => { n.output = "failed".into(); ToolOut::err(&format!("the tool didn't answer: {e}. Tell Ali; it may need Settings → Outside tools → Check again.")) }
                };
                *note = Some(n);
                out
            }
            "site_act" if self.sites.is_some() => {
                let sr = self.sites.as_ref().unwrap();
                let list = sr.sites();
                let site_q = s("site");
                let acts: Vec<crate::sites_store::Act> = args.get("steps").cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
                let mut n = ToolNote { tool: "site_act".into(), input: format!("{site_q} · {} steps", acts.len()), ..Default::default() };
                let Some(id) = crate::sites_desk::find_site(&list, &site_q) else {
                    *note = Some(n);
                    return ToolOut::err(&format!("no such site; use one of: {}", list.iter().map(|x| x.1.clone()).collect::<Vec<_>>().join(", ")));
                };
                let (name, host) = list.iter().find(|x| x.0 == id).map(|x| (x.1.clone(), x.2.clone())).unwrap_or_default();
                let words = crate::sites_store::acts_words(&acts);
                let outward = match crate::sites_store::check_acts(&acts, &host) {
                    Err(why) => { n.output = format!("refused:{why}"); *note = Some(n); return ToolOut::err(&site_refusal(why)); }
                    Ok(o) => o,
                };
                if let Some((_, why)) = outward {
                    if self.defer.load(std::sync::atomic::Ordering::SeqCst) {
                        // PA3: from the phone (or a daily task): the steps wait for Ali's Yes, exactly as written
                        let w = self.pending.as_ref().map_or(Err("no_waiting_list"), |p| p.add("site", &format!("{name} · {}", site_why_words(why)), &words, json!({ "site_id": id, "steps": acts }), now_ms));
                        n.output = if w.is_ok() { "waiting".into() } else { "refused:too_many_waiting".into() };
                        *note = Some(n);
                        return match w {
                            Ok(_) => ToolOut::err(&format!("NOT done yet: this {} on {name} waits for Ali's Yes on his phone or laptop. Tell him exactly what it will do and that it runs only when he taps Yes.", site_why_words(why))),
                            Err(e) => ToolOut::err(&format!("not done ({e}): too many steps are already waiting for Ali's answer; tell him.")),
                        };
                    }
                    if !ask(CodeAsk { id: 0, why: "site".into(), purpose: format!("{name} · {}", site_why_words(why)), code: words.clone(), files: vec![], money: vec![], facts: vec![[why.to_string(), name.clone(), host.clone()]] }) {
                        n.output = "refused:ali_said_no".into();
                        *note = Some(n);
                        return ToolOut::err("Ali tapped No: nothing was done on the site. Don't try it again; tell him.");
                    }
                }
                let out = match sr.act(&id, &acts) {
                    Ok(p) => site_act_out(&mut n, &name, &acts, p),
                    Err(e) => { n.output = "failed".into(); ToolOut::err(&format!("couldn't do it on {name}: {e}")) }
                };
                *note = Some(n);
                out
            }
            "remember" if self.memory.is_some() => {
                let (group, text) = (s("group"), s("text"));
                // only a fact that would really be saved new is asked about (secrets, repeats: no question)
                let m = self.memory.as_ref().unwrap();
                let fresh = !text.is_empty() && text.chars().count() <= crate::memory_store::MAX_TEXT && GROUPS.contains(&group.as_str()) && crate::memory_store::secret_kind(&text).is_none() && m.search("").map(|f| !f.iter().any(|x| crate::memory_store::same_fact(&x.text, &text))).unwrap_or(true);
                if fresh && is_price(&text) && self.defer.load(std::sync::atomic::Ordering::SeqCst) {
                    // PA3: from the phone: the price waits for Ali's Yes (phone or laptop)
                    let w = self.pending.as_ref().map_or(Err("no_waiting_list"), |p| p.add("remember", "Remember a price", &text, json!({ "group": group, "text": text }), now_ms));
                    *note = Some(ToolNote { tool: "remember".into(), input: text, group, output: if w.is_ok() { "price_waiting".into() } else { "refused:too_many_waiting".into() }, ..Default::default() });
                    return ToolOut::err("NOT remembered yet: a price waits for Ali's Yes on his phone or laptop. Tell him it is waiting.");
                }
                if fresh && is_price(&text) && !ask(q("price", text.clone(), vec![[group.clone(), text.clone(), String::new()]])) {
                    *note = Some(ToolNote { tool: "remember".into(), input: text, group, output: "price_no".into(), ..Default::default() });
                    return ToolOut::err("Ali tapped No: this price was NOT remembered. Don't save it again; just carry on.");
                }
                self.exec(c, now_ms, note)
            }
            "forget" if self.memory.is_some() => {
                let m = self.memory.as_ref().unwrap();
                let what = s("query");
                let mut n = ToolNote { tool: "forget".into(), input: what.clone(), ..Default::default() };
                if what.is_empty() {
                    n.output = "refused:empty".into();
                    *note = Some(n);
                    return ToolOut::err("say what to forget in a few words (forgetting everything at once is done on the Memory screen)");
                }
                let found = match m.search(&what) { Ok(f) => f, Err(e) => { n.output = "refused:disk".into(); *note = Some(n); return ToolOut::err(&format!("memory unreadable: {e:?}")); } };
                if found.is_empty() {
                    n.ok = true;
                    n.output = "none".into();
                    *note = Some(n);
                    return ToolOut::ok(json!({ "found": 0, "note": "nothing remembered matches; tell Ali so" }));
                }
                let listed: Vec<_> = found.iter().take(FORGET_MAX).collect();
                let facts = listed.iter().map(|f| [f.group.clone(), f.text.clone(), f.id.to_string()]).collect();
                if !ask(q("forget", what.clone(), facts)) {
                    n.ok = true;
                    n.output = "kept".into();
                    *note = Some(n);
                    return ToolOut::ok(json!({ "forgotten": 0, "note": "Ali tapped Keep: nothing was forgotten" }));
                }
                let ids: Vec<u64> = listed.iter().map(|f| f.id).collect();
                match m.delete(&ids) {
                    Ok(k) => {
                        n.ok = true;
                        n.output = "forgot".into();
                        n.forgot = ids;
                        *note = Some(n);
                        ToolOut::ok(json!({ "forgotten": k, "more_left": found.len() - listed.len(), "note": "moved to the Memory trash; Ali can Undo" }))
                    }
                    Err(e) => { n.output = format!("refused:{}", e.code()); *note = Some(n); ToolOut::err(&format!("not forgotten: {e:?}")) }
                }
            }
            "save_assistant" if self.assistants.is_some() => {
                let store = self.assistants.as_ref().unwrap();
                let draft = crate::assistants_store::Assistant {
                    name: s("name"), theme: s("theme"), answers: s("answers"),
                    used_when: args.get("used_when").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default(),
                    ..Default::default()
                };
                let mut n = ToolNote { tool: "save_assistant".into(), input: draft.name.clone(), ..Default::default() };
                let draft = match crate::assistants_store::check(draft) {
                    Ok(d) => d,
                    Err(e) => { n.output = format!("refused:{}", e.code()); *note = Some(n); return ToolOut::err(&format!("not shown to Ali: {} — fix that field and call again", e.code())); }
                };
                *self.assistant_edit.lock().unwrap_or_else(|e| e.into_inner()) = None;
                let facts = vec![
                    ["name".to_string(), draft.name.clone(), String::new()],
                    ["theme".to_string(), draft.theme.clone(), String::new()],
                    ["answers".to_string(), draft.answers.clone(), String::new()],
                    ["used_when".to_string(), draft.used_when.join(" · "), String::new()],
                ];
                if !ask(q("assistant", draft.name.clone(), facts)) {
                    n.ok = true;
                    n.output = "not_now".into();
                    *note = Some(n);
                    return ToolOut::ok(json!({ "saved": false, "note": "Ali tapped Not now: nothing was saved. Don't ask again in this chat." }));
                }
                // his own changes on the card win; they are checked again like the draft
                let chosen = self.assistant_edit.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or(draft);
                match store.add(chosen.clone(), now_ms) {
                    Ok(id) => {
                        n.ok = true;
                        n.output = "saved".into();
                        n.input = chosen.name.clone();
                        n.group = id.clone();
                        *note = Some(n);
                        ToolOut::ok(json!({ "saved": true, "name": chosen.name, "used_when": chosen.used_when, "note": "saved; the app uses it by itself from now on. Tell Ali in one short line." }))
                    }
                    Err(e) => { n.output = format!("refused:{}", e.code()); *note = Some(n); ToolOut::err(&format!("not saved: {}", e.code())) }
                }
            }
            _ => self.exec(c, now_ms, note),
        }
    }

    /// Run one call. `note` gets what the screen shows.
    pub fn exec(&self, c: &ToolCall, now_ms: u64, note: &mut Option<ToolNote>) -> ToolOut {
        let args: Value = serde_json::from_str(&c.arguments).unwrap_or(json!({}));
        let s = |k: &str| args.get(k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        match c.name.as_str() {
            "read_site" => {
                let Some(sr) = &self.sites else { return ToolOut::err("no sites on this laptop") };
                let list = sr.sites();
                let q = s("site");
                let mut n = ToolNote { tool: "read_site".into(), input: q.clone(), ..Default::default() };
                let Some(id) = crate::sites_desk::find_site(&list, &q) else {
                    *note = Some(n);
                    return ToolOut::err(&format!("no such site; use one of: {}", list.iter().map(|x| x.1.clone()).collect::<Vec<_>>().join(", ")));
                };
                let name = list.iter().find(|x| x.0 == id).map(|x| x.1.clone()).unwrap_or_default();
                let out = match sr.read(&id) {
                    Ok(p) if p.login_form => { n.output = "signed_out".into(); ToolOut::err(&format!("{name} shows a sign-in page: Ali needs to open it in Settings → Sites and sign in once.")) }
                    Ok(p) => { n.ok = true; n.output = format!("{} letters", p.text.chars().count()); ToolOut::ok(json!({ "site": name, "page": p.url, "text": p.text.chars().take(8000).collect::<String>() })) }
                    Err(e) => { n.output = "failed".into(); ToolOut::err(&format!("couldn't read {name}: {e}")) }
                };
                *note = Some(n);
                out
            }
            "maths" => {
                let Some(m) = &self.maths else { return ToolOut::err("the maths helper isn't on this laptop") };
                let op = s("op");
                if !MATHS_OPS.contains(&op.as_str()) { return ToolOut::err(&format!("op must be one of: {}", MATHS_OPS.join(", "))); }
                let input = if op == "det" || op == "inverse" { args.get("matrix").map(|m| m.to_string()).unwrap_or_default() } else if let Some(e) = args.get("exprs").and_then(|e| e.as_array()) { e.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" ; ") } else { s("expr") };
                match m.ask(&args) {
                    Ok(r) if r["ok"] == true => {
                        let ans: Vec<String> = r["answer"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
                        *note = Some(ToolNote { tool: "maths".into(), ok: true, input: format!("{op}: {input}"), output: ans.join(" ; "), kind: r["kind"].as_str().unwrap_or("").into(), checked: r["checked"] == true, maths: Some(Box::new(maths_detail(&args, &r))), ..Default::default() });
                        ToolOut::ok(r)
                    }
                    Ok(r) => {
                        *note = Some(ToolNote { tool: "maths".into(), ok: false, input: format!("{op}: {input}"), output: r["refused"].as_str().unwrap_or("failed").into(), maths: Some(Box::new(maths_detail(&args, &r))), ..Default::default() });
                        ToolOut { content: r.to_string(), ok: false }
                    }
                    Err(e) => {
                        *note = Some(ToolNote { tool: "maths".into(), ok: false, input: format!("{op}: {input}"), output: "helper".into(), ..Default::default() });
                        ToolOut::err(&e)
                    }
                }
            }
            "calc" => {
                let Some(h) = &self.calc else { return ToolOut::err("the calc helper isn't on this laptop") };
                let q = s("question");
                if q.is_empty() { return ToolOut::err("question is empty"); }
                match h.ask(&json!({ "text": q })) {
                    Ok(r) if r["ok"] == true => {
                        *note = Some(ToolNote { tool: "calc".into(), ok: true, input: q, output: r["answer"].as_str().unwrap_or("").into(), kind: r["kind"].as_str().unwrap_or("").into(), checked: true, ..Default::default() });
                        ToolOut::ok(r)
                    }
                    Ok(r) => {
                        *note = Some(ToolNote { tool: "calc".into(), ok: false, input: q, output: r["refused"].as_str().unwrap_or("failed").into(), ..Default::default() });
                        ToolOut { content: r.to_string(), ok: false }
                    }
                    Err(e) => {
                        *note = Some(ToolNote { tool: "calc".into(), ok: false, input: q, output: "helper".into(), ..Default::default() });
                        ToolOut::err(&e)
                    }
                }
            }
            "remember" => {
                let Some(m) = &self.memory else { return ToolOut::err("memory isn't available") };
                let (group, text) = (s("group"), s("text"));
                let mut n = ToolNote { tool: "remember".into(), input: text.clone(), group: group.clone(), ..Default::default() };
                let out = match m.add(&group, &text, "chat", now_ms) {
                    Ok(Added::New(id)) => { n.ok = true; n.output = "saved".into(); n.memory_id = Some(id); ToolOut::ok(json!({ "saved": true, "id": id })) }
                    Ok(Added::Already(id)) => { n.ok = true; n.output = "already".into(); ToolOut::ok(json!({ "already_remembered": true, "id": id })) }
                    Err(MemError::Secret(k)) => { n.output = format!("refused:{k}"); ToolOut::err(&format!("refused: this looks like a {k}; it was NOT saved. Tell Ali it isn't kept, for his safety.")) }
                    Err(MemError::BadGroup(g)) => { n.output = "refused:group".into(); ToolOut::err(&format!("unknown group \"{g}\"; use one of: {}", GROUPS.join(", "))) }
                    Err(MemError::Empty) => { n.output = "refused:empty".into(); ToolOut::err("the text is empty") }
                    Err(MemError::TooLong(k)) => { n.output = "refused:long".into(); ToolOut::err(&format!("too long ({k} characters, at most 1000): save one shorter fact")) }
                    Err(MemError::Full) => { n.output = "refused:full".into(); ToolOut::err(&format!("memory is full ({} facts): NOT saved. Tell Ali to remove old facts first.", crate::memory_store::MAX_FACTS)) }
                    Err(e) => { n.output = "refused:disk".into(); ToolOut::err(&format!("not saved: {e:?}")) }
                };
                *note = Some(n);
                out
            }
            "excel_folder" => {
                let folder = self.excel.as_ref().and_then(|e| e.folder());
                let (out, d) = crate::excel_folder::call(folder.as_deref(), &args);
                *note = Some(ToolNote { tool: "excel_folder".into(), ok: out.ok, input: call_input(c), output: if out.ok { d.sources.len().to_string() } else { "refused".into() }, excel: Some(Box::new(d)), ..Default::default() });
                out
            }
            "recall" => {
                let Some(m) = &self.memory else { return ToolOut::err("memory isn't available") };
                let q = s("query");
                match m.search(&q) {
                    Ok(f) => {
                        let top: Vec<Value> = f.iter().take(10).map(|f| json!({ "group": f.group, "text": f.text })).collect();
                        *note = Some(ToolNote { tool: "recall".into(), ok: true, input: q, output: f.len().min(10).to_string(), ..Default::default() });
                        ToolOut::ok(json!({ "facts": top, "more": f.len().saturating_sub(10) }))
                    }
                    Err(e) => ToolOut::err(&format!("memory unreadable: {e:?}")),
                }
            }
            other => ToolOut::err(&format!("unknown tool {other}")),
        }
    }
}

/// After an answer that used tools: code looked for each of its numbers in the tools' results and
/// Ali's message (AI1: code checks). `verdict`: ok | fixed (the model was told and corrected itself,
/// `fix` holds its correction) | model_says_ok (told; it says they're right) | unchecked (no reply).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, Default)]
pub struct ToolCheck {
    pub numbers: usize,
    pub unknown: Vec<String>,
    pub verdict: String,
    #[serde(default)]
    pub fix: String,
}

/// What a call is about, short, before it runs (the screen's "working" line).
pub fn call_input(c: &ToolCall) -> String {
    let a: Value = serde_json::from_str(&c.arguments).unwrap_or(json!({}));
    let s = |k: &str| a.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    match c.name.as_str() {
        "maths" => { let op = s("op"); let e = if let Some(m) = a.get("matrix") { m.to_string() } else if let Some(e) = a.get("exprs").and_then(|e| e.as_array()) { e.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" ; ") } else { s("expr") }; format!("{op}: {e}") }
        "calc" => s("question"),
        "remember" => s("text"),
        "read_site" => s("site"),
        "site_act" => format!("{} · {} steps", s("site"), a.get("steps").and_then(|x| x.as_array()).map_or(0, |x| x.len())),
        "recall" | "forget" => s("query"),
        // own_file: the job and the names the AI used (names only, never paths)
        // excel_folder: the job and what was looked for (inside the folder only)
        "excel_folder" => { let op = s("op"); let what = if op == "find" { s("query") } else { s("file") }; if what.is_empty() { op } else { format!("{op}: {what}") } }
        "own_file" => format!("{}: {}", s("op"), a.get("files").and_then(|f| f.as_array()).map(|f| f.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default()),
        _ => String::new(),
    }
    .chars().take(300).collect()
}

/// The check itself (pure, tested): numbers in `answer` not found in the tool results or `own` texts.
pub fn unknown_numbers(answer: &str, results: &[String], own: &[&str]) -> (usize, Vec<String>) {
    let src: Vec<(usize, String)> = results.iter().enumerate().map(|(i, r)| (i + 1, r.clone())).collect();
    let all = superapp_engine::research::check_numbers(answer, &src, own);
    let n = superapp_engine::research::numbers(answer).len();
    let unknown: Vec<String> = all.into_iter().filter(|c| c.sources.is_empty()).map(|c| c.shown).collect();
    let ok = worked_out(answer, &unknown);
    (n, unknown.into_iter().filter(|u| !ok.contains(u)).collect())
}

/// AI1: code checks the AI's own arithmetic. In "288 ÷ 18 = 16", when 288 and 18 are known (from Ali, a tool or a
/// sum already checked), code works out 288 ÷ 18 itself, and 16 counts as known only if it is exactly that (to the
/// decimals written). Ali's PX13 (2026-12-10): "Easiest way: 288 ÷ 18 = 16, then 1,280 × 16 = 20,480" was flagged
/// "16 isn't in the tools' results" although it is right. A wrong sum stays flagged. Returns the numbers it confirmed.
pub fn worked_out(answer: &str, unknown: &[String]) -> Vec<String> {
    use superapp_engine::research::plain;
    #[derive(Clone, PartialEq)]
    enum T { N(String), Op(char), Eq, Br }
    let text = answer.replace("**", "").replace('−', "-").replace('×', "*").replace('÷', "/").replace(" x ", " * ");
    let ch: Vec<char> = text.chars().collect();
    let mut toks: Vec<T> = Vec::new();
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        if c.is_ascii_digit() {
            let s = i;
            while i < ch.len() && (ch[i].is_ascii_digit() || matches!(ch[i], ',' | '.') && ch.get(i + 1).is_some_and(|d| d.is_ascii_digit())) { i += 1; }
            // a number glued to a letter (5x, LTM1100) is not a plain number
            let glued = (s > 0 && ch[s - 1].is_alphabetic()) || ch.get(i).is_some_and(|d| d.is_alphabetic());
            toks.push(if glued { T::Br } else { T::N(ch[s..i].iter().collect()) });
            continue;
        }
        // "- " or "* " at a line's start is a bullet, not a sign
        let line_start = ch[..i].iter().rev().take_while(|d| **d != '\n').all(|d| *d == ' ');
        match c {
            '-' | '*' if line_start && ch.get(i + 1) == Some(&' ') => toks.push(T::Br),
            '+' | '-' | '*' | '/' => toks.push(T::Op(c)),
            '=' => toks.push(T::Eq),
            ' ' | '\u{00A0}' | '\u{202F}' => {}
            _ => toks.push(T::Br),
        }
        i += 1;
    }
    let val = |n: &str| plain(n).parse::<f64>().ok();
    // the decimals as WRITTEN ("55.00" = 2): plain() drops trailing zeros, which allowed ±0.5 (found by the held-out run)
    let decimals = |n: &str| n.rsplit_once('.').map_or(0, |(_, d)| d.chars().take_while(|c| c.is_ascii_digit()).count()) as i32;
    let mut unk: Vec<String> = unknown.iter().map(|u| plain(u)).collect();
    let mut confirmed: Vec<String> = Vec::new();
    loop {
        let mut changed = false;
        for k in 0..toks.len().saturating_sub(4) {
            let w = &toks[k..k + 5];
            let (T::N(a), T::Op(op), T::N(b), T::Eq, T::N(c)) = (&w[0], &w[1], &w[2], &w[3], &w[4]) else { continue };
            // only a sum standing alone: "1 + 2 × 3 = 6" or "−288 ÷ 18 = 16" or "= 16 + 2" are not checked this way
            // (they stay flagged, the safe side)
            if k > 0 && !matches!(toks[k - 1], T::Br | T::Eq) { continue; }
            if matches!(toks.get(k + 5), Some(T::Op(_) | T::N(_))) { continue; }
            if !unk.contains(&plain(c)) || unk.contains(&plain(a)) || unk.contains(&plain(b)) { continue; }
            let (Some(x), Some(y), Some(z)) = (val(a), val(b), val(c)) else { continue };
            let r = match op { '+' => x + y, '-' => x - y, '*' => x * y, '/' if y != 0.0 => x / y, _ => continue };
            if (r - z).abs() <= 0.5 * 10f64.powi(-decimals(c)) + 1e-9 * r.abs().max(1.0) {
                let p = plain(c);
                unk.retain(|u| u != &p);
                confirmed.extend(unknown.iter().filter(|u| plain(u) == p).cloned());
                changed = true;
            }
        }
        if !changed { break; }
    }
    confirmed
}

pub const TOOLS_NOTE: &str = "You have tools. Use `maths` for any calculation that isn't trivial (equations, calculus, matrices, percentages of big numbers) instead of working it out yourself, then explain the steps simply. Use `recall` before saying you don't know something about Ali's work. When Ali tells you a lasting fact (a price, a client, a company, a person, a preference), save it with `remember`, one fact per call, and say in one short line that you remembered it. When Ali asks you to forget something, call `forget` (he is shown the list and asked). Every number in your answer must come from Ali's message or a tool's result: the app checks.";

pub fn check_message(unknown: &[String]) -> String {
    format!("The app checked your answer before showing it: these numbers are not in the tools' results or in Ali's message: {}. If any of them is wrong, write your WHOLE answer again with the numbers corrected, in Ali's language (it replaces the first one). If they are all right (you worked them out from the results), reply with exactly: OK", unknown.join(", "))
}

/// The model's reply to the check: None = it says OK.
pub fn fix_of(reply: &str) -> Option<String> {
    let t = reply.trim().trim_matches(|c: char| c == '.' || c == '!' || c == '`' || c == '"').trim();
    if t.is_empty() || t.eq_ignore_ascii_case("ok") || t == "تمام" { None } else { Some(reply.trim().to_string()) }
}

/// MC1: one chat tool for every outside action Ali OK'd; its description lists them (tool_id · action: what it does).
pub fn mcp_spec(offered: &[(String, String, crate::mcp_desk::ToolInfo)]) -> Option<ToolSpec> {
    if offered.is_empty() { return None; }
    let mut list = String::new();
    for (id, name, t) in offered.iter().take(80) {
        let d: String = t.description.chars().take(160).collect();
        let props: Vec<String> = t.schema.get("properties").and_then(|p| p.as_object()).map(|o| o.keys().take(8).cloned().collect()).unwrap_or_default();
        list.push_str(&format!("\n- tool_id \"{id}\" ({name}), action \"{}\"{}: {d}", t.name, if props.is_empty() { String::new() } else { format!(" (args: {})", props.join(", ")) }));
    }
    Some(ToolSpec { name: "outside_tool".into(), description: format!("Use one of Ali's connected outside tools (MCP). Reading runs at once; anything that changes something shows Ali a card and runs only if he taps Allow. Never payments or passwords. Say which tool the answer came from. Available:{list}"), parameters: json!({
        "type": "object",
        "properties": { "tool_id": { "type": "string" }, "action": { "type": "string" }, "args": { "type": "object", "description": "The action's arguments" } },
        "required": ["tool_id", "action"]
    }) })
}

impl ToolBox {
    /// PA3: Ali said Yes to a waiting action: do exactly that step now (the action gate checks it again).
    pub fn run_pending(&self, a: &crate::pending_actions::Action, now_ms: u64) -> Result<String, String> {
        match a.kind.as_str() {
            "mcp" => {
                let m = self.mcp.as_ref().ok_or("outside tools are not set up")?;
                let (server, tool) = (a.payload["server"].as_str().unwrap_or(""), a.payload["tool"].as_str().unwrap_or(""));
                match m.run(server, tool, &a.payload["args"], &mut |_, _| true) {
                    crate::mcp_desk::Ran::Done { text, failed: false } => Ok(text.chars().take(400).collect()),
                    crate::mcp_desk::Ran::Done { text, failed: true } => Err(format!("the tool said it failed: {}", text.chars().take(200).collect::<String>())),
                    crate::mcp_desk::Ran::Refused(why) => Err(format!("not run ({why})")),
                    crate::mcp_desk::Ran::Failed(e) => Err(e),
                }
            }
            "remember" => {
                let m = self.memory.as_ref().ok_or("memory is not set up")?;
                let (group, text) = (a.payload["group"].as_str().unwrap_or("other"), a.payload["text"].as_str().unwrap_or(""));
                m.add(group, text, "phone (your Yes)", now_ms).map(|_| "remembered".to_string()).map_err(|e| format!("{e:?}"))
            }
            "mail_send" => {
                // the exact email Ali saw on the card; the Connections gate checks sending is allowed and the bytes match
                let send = self.send_mail.as_ref().ok_or("email sending is not set up")?;
                let card: crate::connections::Card = serde_json::from_value(a.payload.clone()).map_err(|_| "the email couldn't be read".to_string())?;
                if card.to.iter().all(|t| crate::duet_desk::sender_address(t).is_none()) { return Err("no one to send to".into()); }
                if card.text.contains(crate::duet_desk::FILL_IN) || card.subject.contains(crate::duet_desk::FILL_IN) { return Err("not sent: the email still has a part marked [Ali: fill in]".into()); }
                send(&card).map(|_| format!("sent to {}", card.to.join(", ")))
            }
            "site" => {
                let sr = self.sites.as_ref().ok_or("sites are not set up")?;
                let id = a.payload["site_id"].as_str().unwrap_or("");
                let acts: Vec<crate::sites_store::Act> = serde_json::from_value(a.payload["steps"].clone()).map_err(|_| "the steps couldn't be read".to_string())?;
                let host = sr.sites().into_iter().find(|x| x.0 == id).map(|x| x.2).ok_or("that site was removed")?;
                crate::sites_store::check_acts(&acts, &host).map_err(site_refusal)?;
                let p = sr.act(id, &acts)?;
                let mut n = ToolNote::default();
                let out = site_act_out(&mut n, "", &acts, p);
                if out.ok { Ok(n.output) } else { Err(n.output) }
            }
            _ => Err("unknown action".into()),
        }
    }
}

/// What the AI is told when the site steps are refused (the gate's words → plain words).
pub fn site_refusal(why: &str) -> String {
    match why {
        "payments_never" => "not done: the app never pays or enters card details on a website. Tell Ali to do the payment himself.".into(),
        "passwords_never" => "not done: the app never types passwords or codes for you. Ali can save the site's password in Settings → Sites (it is typed by the app's code, not the AI), or type it himself.".into(),
        "other_site" => "not done: steps stay on the same site Ali added. Use a page of that site (e.g. /tenders).".into(),
        "go_first_only" => "not done: 'go' can only be the first step.".into(),
        "too_many_steps" => format!("not done: at most {} steps at a time.", crate::sites_store::MAX_ACTS),
        "no_steps" => "not done: give at least one step.".into(),
        "no_target" => "not done: every click/type step needs the words of what to click or the box's label.".into(),
        "too_long" => "not done: text to type is at most 2000 letters.".into(),
        w => format!("not done ({w}): use only go, click, type, select and enter."),
    }
}

pub fn site_why_words(why: &str) -> &'static str {
    match why { "send" => "send", "submit" => "submit a form", "sign_up" => "sign up", "order" => "order or book", "buy" => "buy", "confirm" => "confirm", "delete" => "delete", _ => "change something" }
}

/// The page after the steps, told honestly: how many steps ran, which target wasn't found.
fn site_act_out(n: &mut ToolNote, name: &str, acts: &[crate::sites_store::Act], p: crate::sites_store::Page) -> ToolOut {
    let real = acts.iter().filter(|a| a.act != "go").count() as u32;
    let done = p.done.map(|d| d.min(real));
    let all = p.missed.is_empty() && done.is_none_or(|d| d == real);
    n.ok = all;
    n.output = match (done, p.missed.first()) {
        (_, Some(m)) => format!("stopped: couldn't find “{m}” (done {} of {real})", done.unwrap_or(0)),
        (Some(d), None) if d < real => format!("done {d} of {real}"),
        (None, None) => "done; the page changed after a click".into(),
        _ => format!("done {real} of {real}"),
    };
    let body = json!({ "site": name, "result": n.output, "page": p.url, "missed": p.missed, "signed_out": p.login_form, "text": p.text.chars().take(6000).collect::<String>() });
    if all { ToolOut::ok(body) } else { ToolOut { content: body.to_string(), ok: false } }
}
