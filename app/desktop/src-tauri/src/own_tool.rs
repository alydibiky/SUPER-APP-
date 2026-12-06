//! DOC-U5 (Ali's tick 2026-12-06): the AI works on Ali's OWN PDF and Word files — read, change, fill, merge,
//! split — through `app/sidecar/files/own_files.py`, which always writes a NEW copy and checks it against the
//! originals. This side decides WHICH files the AI may name: only files Ali gave the chat, or files directly in
//! Documents/Super App. A name is matched by its file name only; folders, "..", links and anything else are refused,
//! so the AI can never reach a file Ali didn't give it. How Ali gives a file (📎, drop, recent, naming it) is his
//! pick on the DOC-U5 options page; this part is the same for all of them.
use crate::file_tool::run_json;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;
use superapp_engine::agent::{ToolOut, ToolSpec};

const WAIT: Duration = Duration::from_secs(240);
const OPS: [&str; 6] = ["read", "merge", "split", "pages", "fill", "replace"];

pub struct OwnTool {
    pub python: PathBuf,
    pub script: PathBuf,
    /// Documents/Super App: new copies go here; files directly in it may be named too.
    pub save_dir: PathBuf,
    /// Files Ali gave this chat (full paths, checked when they were given).
    pub given: Mutex<Vec<PathBuf>>,
    pub browser: Option<PathBuf>,
    pub office: Option<PathBuf>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "own_file".into(),
        description: "Work on the user's OWN PDF or Word files: read them, change words in a Word file, fill a PDF form or a Word file's {{blanks}}, merge files, split a file, or keep/re-order/turn PDF pages. Always makes a NEW copy; the original is never changed. Call op=read first to see the pages, text, form fields and blanks. Name files exactly as the user gave them. For new sums, use the maths tool first, then write its answers.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "op": { "type": "string", "enum": OPS },
                "files": { "type": "array", "items": { "type": "string" }, "description": "file names, e.g. [\"Quote Al-Sayer.pdf\", \"Terms.pdf\"]" },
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

/// A plain file name the AI wrote → the real file, only if Ali gave it or it sits directly in save_dir.
pub fn resolve(name: &str, given: &[PathBuf], save_dir: &Path) -> Result<PathBuf, String> {
    let n = name.trim();
    if n.is_empty() || n.len() > 200 || n.contains(['/', '\\', ':', '\0']) || n == "." || n == ".." || n.starts_with('.') {
        return Err(format!("not_given: {}", n.chars().take(60).collect::<String>()));
    }
    let same = |p: &Path| p.file_name().and_then(|f| f.to_str()).is_some_and(|f| f.to_lowercase() == n.to_lowercase());
    let found = given.iter().find(|p| same(p)).cloned().or_else(|| {
        std::fs::read_dir(save_dir).ok()?.flatten().map(|e| e.path()).find(|p| same(p))
    });
    let p = found.ok_or_else(|| format!("not_given: {}", n.chars().take(60).collect::<String>()))?;
    let meta = std::fs::symlink_metadata(&p).map_err(|_| "no_file".to_string())?;
    if !meta.is_file() { return Err("no_file".into()); } // a link or a folder is never followed
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    if ext != "pdf" && ext != "docx" { return Err("not_supported".into()); }
    Ok(p)
}

impl OwnTool {
    /// Ali gave the chat a file (📎 / drop / recent / "use these"): only a real PDF or Word file, not a link.
    pub fn give(&self, path: &Path) -> Result<(), String> {
        let meta = std::fs::symlink_metadata(path).map_err(|_| "no_file".to_string())?;
        if !meta.is_file() { return Err("no_file".into()); }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if ext != "pdf" && ext != "docx" { return Err("not_supported".into()); }
        let mut g = self.given.lock().unwrap();
        if !g.iter().any(|p| p == path) { g.push(path.to_path_buf()); }
        Ok(())
    }

    /// One `own_file` call: names checked here, the work and its checks done by own_files.py.
    pub fn run(&self, args: &Value) -> ToolOut {
        let op = args["op"].as_str().unwrap_or("");
        if !OPS.contains(&op) { return ToolOut::err("op"); }
        let names: Vec<&str> = args["files"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).collect();
        if names.is_empty() || names.len() > 20 { return ToolOut::err("files"); }
        let given = self.given.lock().unwrap().clone();
        let mut files = vec![];
        for n in names {
            match resolve(n, &given, &self.save_dir) {
                Ok(p) => files.push(p.to_string_lossy().to_string()),
                Err(e) => return ToolOut::err(&e),
            }
        }
        let mut spec = json!({ "op": op, "files": files });
        for k in ["parts", "keep", "turn", "values", "pairs"] {
            if !args[k].is_null() { spec[k] = args[k].clone(); }
        }
        if std::fs::create_dir_all(&self.save_dir).is_err() { return ToolOut::err("disk"); }
        let mut cmd = Command::new(&self.python);
        cmd.arg("-I").arg(&self.script).arg(&self.save_dir);
        if let Some(b) = &self.browser { cmd.arg(format!("--browser={}", b.display())); }
        if let Some(o) = &self.office { cmd.arg(format!("--office={}", o.display())); }
        match run_json(cmd, &spec.to_string(), WAIT) {
            Ok(r) if r["ok"] == true => ToolOut::ok(for_model(&r)),
            Ok(r) => ToolOut::err(&format!("{}: {}", r["refused"].as_str().unwrap_or("failed"), r["detail"].as_str().unwrap_or("")).chars().take(400).collect::<String>()),
            Err(e) => ToolOut::err(&e),
        }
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
