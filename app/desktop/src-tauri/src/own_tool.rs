//! DOC-U5 (Ali's tick 2026-12-06): the AI works on Ali's OWN PDF and Word files — read, change, fill, merge,
//! split — through `app/sidecar/files/own_files.py`, which always writes a NEW copy and checks it against the
//! originals. This side decides WHICH files the AI may name: only files Ali gave the chat, or files directly in
//! Documents/Super App. A name is matched by its file name only; folders, "..", links and anything else are refused,
//! so the AI can never reach a file Ali didn't give it. How Ali gives a file (📎, drop, recent, naming it) is his
//! pick on the DOC-U5 options page; this part is the same for all of them.
use crate::attach::{labels, AttachView, MAX_FILES};
use crate::code_tool::CodeAsk;
use crate::file_tool::run_json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;
use superapp_engine::agent::{ToolOut, ToolSpec};

const WAIT: Duration = Duration::from_secs(240);
const OPS: [&str; 6] = ["read", "merge", "split", "pages", "fill", "replace"];  // "count" is the app's own, not the AI's

pub struct OwnTool {
    pub python: PathBuf,
    pub script: PathBuf,
    /// Documents/Super App: new copies go here; files directly in it may be named too (after Ali's "Use these").
    pub save_dir: PathBuf,
    /// The chips Ali gave this chat (files and folders, paths checked when they were given).
    pub given: Mutex<Vec<AttachView>>,
    pub browser: Option<PathBuf>,
    pub office: Option<PathBuf>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "own_file".into(),
        description: "Work on the user's OWN files. Any kind can be read (PDF, Word, Excel, CSV, PowerPoint, text; pictures and others are listed only); PDF and Word can also be changed: read them, change words in a Word file, fill a PDF form or a Word file's {{blanks}}, merge files, split a file, or keep/re-order/turn PDF pages. Always makes a NEW copy; the original is never changed. Call op=read first to see the pages, text, form fields and blanks. Name files exactly as the user gave them. For new sums, use the maths tool first, then write its answers.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "op": { "type": "string", "enum": OPS },
                "files": { "type": "array", "items": { "type": "string" }, "description": "names exactly as listed in the files the user gave, e.g. [\"Quote Al-Sayer.pdf\", \"Terms.pdf\"]; a folder's name means all its files; a file in Documents/Super App may be named too (the user is asked first)" },
                "parts": { "type": "array", "description": "split a PDF: page groups, e.g. [[[1,4]], [[5,12]]]; leave out for one file per page. Word files split at their Heading 1s." },
                "keep": { "type": "array", "description": "pages: the pages to keep, in the new order, e.g. [3, 1, [4, 6]]" },
                "turn": { "type": "object", "description": "pages: page number → 90, 180 or 270, e.g. {\"2\": 90}" },
                "values": { "type": "object", "description": "fill: field or blank name → value, e.g. {\"client\": \"مجموعة الساير\"}" },
                "pairs": { "type": "array", "description": "replace (Word only): [[old, new], …], e.g. [[\"5 days\", \"7 days\"]]" }
            },
            "required": ["op", "files"]
        }),
    }
}

/// What the result card shows (U8).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct OwnMade {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub size: u64,
    #[serde(default)]
    pub pages: u32,
    #[serde(default)]
    pub pictures: Vec<String>,
    /// a Word copy without page pictures: why (office_missing → the card offers LibreOffice)
    #[serde(default)]
    pub office: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct OwnDetail {
    pub op: String,
    pub made: Vec<OwnMade>,
    /// merge / split / pages: the originals and their pages
    #[serde(default)]
    pub from: Vec<(String, u32)>,
    /// fill: the boxes filled (with their values) and the ones left empty
    #[serde(default)]
    pub filled: Vec<(String, String)>,
    #[serde(default)]
    pub left_empty: Vec<String>,
    /// replace: [old, new, how many times]
    #[serde(default)]
    pub changes: Vec<(String, String, u32)>,
}

/// Where a name the AI wrote points.
#[derive(Debug, PartialEq)]
pub enum Found {
    /// Files Ali gave this chat (a folder's name → all its files, in order).
    Given(Vec<PathBuf>),
    /// A file directly in Documents/Super App that Ali didn't give: used only after his "Use these" (U5).
    AppFolder(PathBuf),
}

fn plain_file(p: &Path) -> bool { std::fs::symlink_metadata(p).map(|m| m.is_file()).unwrap_or(false) }

/// A name the AI wrote → files. Only labels of what Ali gave, or a plain name in Documents/Super App.
pub fn resolve(name: &str, given: &[AttachView], save_dir: &Path) -> Result<Found, String> {
    let n = name.trim().trim_matches('"');
    let short = || format!("not_given: {}", n.chars().take(60).collect::<String>());
    let parts: Vec<&str> = n.split('/').collect();
    if n.is_empty() || n.len() > 300 || n.contains(['\\', ':', '\0']) || parts.iter().any(|p| p.is_empty() || p.starts_with('.')) {
        return Err(short());
    }
    let lab = labels(given);
    if let Some((_, p, _)) = lab.iter().find(|(l, _, _)| l.to_lowercase() == n.to_lowercase()) {
        return if plain_file(p) { Ok(Found::Given(vec![p.clone()])) } else { Err("no_file".into()) };
    }
    let folder: Vec<PathBuf> = lab.iter().filter(|(_, _, f)| f.as_deref().is_some_and(|f| f.to_lowercase() == n.to_lowercase())).map(|(_, p, _)| p.clone()).collect();
    if !folder.is_empty() {
        return Ok(Found::Given(folder.into_iter().filter(|p| plain_file(p)).collect()));
    }
    if parts.len() == 1 {
        if let Some(p) = std::fs::read_dir(save_dir).ok().into_iter().flatten().flatten().map(|e| e.path())
            .find(|p| p.file_name().and_then(|f| f.to_str()).is_some_and(|f| f.to_lowercase() == n.to_lowercase())) {
            return if plain_file(&p) { Ok(Found::AppFolder(p)) } else { Err("no_file".into()) };
        }
    }
    Err(short())
}

impl OwnTool {
    /// Chips sent with a message become this chat's files.
    pub fn give(&self, chips: &[AttachView]) {
        let mut g = self.given.lock().unwrap();
        for c in chips {
            if !g.iter().any(|x| x.paths == c.paths) { g.push(c.clone()); }
        }
    }

    /// A new or another chat: only its own files.
    pub fn reset(&self, chips: Vec<AttachView>) { *self.given.lock().unwrap() = chips; }

    pub fn note(&self) -> String { crate::attach::note_for_model(&self.given.lock().unwrap()) }

    /// One `own_file` call: names checked here (asking Ali before using a file he didn't give), the work and
    /// its checks done by own_files.py. `note` gets the result card.
    pub fn run(&self, args: &Value, ask: &mut dyn FnMut(CodeAsk) -> bool, note: &mut Option<OwnDetail>) -> ToolOut {
        let op = args["op"].as_str().unwrap_or("");
        if !OPS.contains(&op) { return ToolOut::err("op"); }
        let names: Vec<&str> = args["files"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).collect();
        if names.is_empty() || names.len() > MAX_FILES { return ToolOut::err("files"); }
        let mut files: Vec<PathBuf> = vec![];
        let mut found_here: Vec<PathBuf> = vec![];
        for n in names {
            let given = self.given.lock().unwrap().clone();
            match resolve(n, &given, &self.save_dir) {
                Ok(Found::Given(ps)) => files.extend(ps),
                Ok(Found::AppFolder(p)) => { found_here.push(p.clone()); files.push(p) }
                Err(e) => return ToolOut::err(&e),
            }
        }
        if !found_here.is_empty() {
            let list: Vec<(String, u64)> = found_here.iter().map(|p| (p.file_name().and_then(|f| f.to_str()).unwrap_or("").to_string(), std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))).collect();
            if !ask(CodeAsk { id: 0, why: "use_files".into(), purpose: "Documents/Super App".into(), code: String::new(), files: list, money: vec![], facts: vec![] }) {
                return ToolOut::err("not_allowed: the user said no to these files");
            }
            let chips: Vec<AttachView> = found_here.iter().filter_map(|p| crate::attach::view_of(p).ok()).collect();
            self.give(&chips);
        }
        if files.len() > MAX_FILES { return ToolOut::err("files: more than 200"); }
        let mut spec = json!({ "op": op, "files": files.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>() });
        for k in ["parts", "keep", "turn", "values", "pairs"] {
            if !args[k].is_null() { spec[k] = args[k].clone(); }
        }
        if std::fs::create_dir_all(&self.save_dir).is_err() { return ToolOut::err("disk"); }
        let mut cmd = Command::new(&self.python);
        cmd.arg("-I").arg(&self.script).arg(&self.save_dir);
        if let Some(b) = &self.browser { cmd.arg(format!("--browser={}", b.display())); }
        if let Some(o) = &self.office { cmd.arg(format!("--office={}", o.display())); }
        match run_json(cmd, &spec.to_string(), WAIT) {
            Ok(r) if r["ok"] == true => {
                if op != "read" { *note = Some(detail(op, &r, args)); }
                ToolOut::ok(for_model(&r))
            }
            Ok(r) => ToolOut::err(&format!("{}: {}", r["refused"].as_str().unwrap_or("failed"), r["detail"].as_str().unwrap_or("")).chars().take(400).collect::<String>()),
            Err(e) => ToolOut::err(&e),
        }
    }
}

/// The card from own_files.py's answer (pictures only if they are real pictures).
pub fn detail(op: &str, r: &Value, args: &Value) -> OwnDetail {
    let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    let made = r["made"].as_array().into_iter().flatten().map(|m| OwnMade {
        name: s(&m["name"]), path: s(&m["path"]), kind: s(&m["type"]), size: m["size"].as_u64().unwrap_or(0),
        pages: m["pages"].as_u64().unwrap_or(0) as u32,
        pictures: m["pictures"].as_array().into_iter().flatten().map(&s).filter(|p| p.starts_with("data:image/jpeg;base64,") || p.starts_with("data:image/png;base64,")).take(4).collect(),
        office: s(&m["office"]),
    }).collect();
    let vals = &args["values"];
    OwnDetail {
        op: op.into(),
        made,
        from: r["from"].as_array().into_iter().flatten().map(|f| (s(&f["name"]), f["pages"].as_u64().unwrap_or(0) as u32)).collect(),
        filled: r["filled"].as_array().into_iter().flatten().map(|n| { let n = s(n); let v = vals[n.as_str()].as_str().map(|x| x.to_string()).unwrap_or_else(|| vals[n.as_str()].to_string()); (n, v) }).collect(),
        left_empty: r["left_empty"].as_array().into_iter().flatten().map(&s).collect(),
        changes: args["pairs"].as_array().into_iter().flatten().zip(r["counts"].as_array().into_iter().flatten())
            .map(|(p, c)| (s(&p[0]), s(&p[1]), c.as_u64().unwrap_or(0) as u32)).collect(),
    }
}
/// What the AI reads back: names, pages and counts, never the page pictures (those go to the file card).
pub fn for_model(r: &Value) -> Value {
    let mut v = r.clone();
    if let Some(made) = v["made"].as_array_mut() {
        for m in made {
            if let Some(o) = m.as_object_mut() { o.remove("pictures"); o.remove("path"); }
        }
    }
    v
}

/// The screen's line for a refusal: "refused:<code>" with only the short code (not_given, not_allowed, locked,
/// check_failed, pages, …): never a path or the helper's own words.
pub fn refused_code(o: &ToolOut) -> String {
    let e = serde_json::from_str::<Value>(&o.content).ok().and_then(|v| v["error"].as_str().map(|s| s.to_string())).unwrap_or_default();
    let code = e.split(':').next().unwrap_or("").trim();
    let ok = !code.is_empty() && code.len() <= 40 && code.chars().all(|c| c.is_ascii_lowercase() || c == '_');
    format!("refused:{}", if ok { code } else { "failed" })
}
