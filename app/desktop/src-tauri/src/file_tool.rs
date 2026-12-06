//! `make_file`: Word, Excel, PowerPoint and PDF files made in the chat, like Claude (F-AI + F-U1–U4,
//! Ali's word 2026-12-05). The AI writes the content, the layout and the Excel formulas as a spec;
//! code builds the file (app/sidecar/files/maker.py) and checks it:
//! - F-U2: every formula is worked out again by code; a failed one goes back to the AI to fix (up to
//!   3 tries), then the card says which failed. The worked-out values go into the number check.
//! - F-U3: a money file (quote, invoice, prices; or any file with a currency in it) shows Ali the
//!   numbers code worked out first: "Looks right, make it" / "Edit". Nothing is saved before his tap.
//! - F-U4: saved in Documents/Super App, never replacing a file ("Quote (2).xlsx").
//! - F-U1: the chat shows a file card with Open / Folder; a company template from
//!   Documents/Super App/Templates is used when the AI names one.

use crate::code_tool::{save_unique, CodeAsk};
use crate::tool_box::ToolNote;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use superapp_engine::agent::{ToolOut, ToolSpec};
use superapp_engine::stream::ToolCall;

pub const MAX_TRIES: usize = 3;
pub const WAIT: Duration = Duration::from_secs(60);

pub struct FileTool {
    pub python: PathBuf,
    pub maker: PathBuf,
    /// Where files are built before saving (the app's own folder).
    pub work: PathBuf,
    /// Documents/Super App
    pub save_dir: PathBuf,
    /// Documents/Super App/Templates
    pub templates: PathBuf,
    /// PDF-U1: the browser engine that prints PDFs (Edge on Windows; Chromium while developing).
    pub browser: Option<PathBuf>,
    /// Page problems of earlier tries in this answer, shown as "fixed before showing you".
    pub fixed: std::sync::Mutex<Vec<[String; 3]>>,
}

/// The file card (saved with the chat).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct FileDetail {
    pub kind: String,
    pub name: String,
    /// Full path where it was saved ("" if not saved).
    pub path: String,
    pub size: u64,
    pub formulas: u64,
    pub formulas_ok: u64,
    /// [where, formula, why]
    pub failed: Vec<[String; 3]>,
    /// F-U3: [label, value, cell]
    pub money: Vec<[String; 3]>,
    pub rtl: bool,
    pub template: String,
    pub tries: usize,
    /// DOC-U2/U3: pages, small pictures of the first pages (data: URLs), what code checked,
    /// and what it found: [page ("0" = the whole file), what (missing / edge / empty), detail].
    #[serde(default)]
    pub pages: u32,
    #[serde(default)]
    pub pictures: Vec<String>,
    #[serde(default)]
    pub checked: Vec<String>,
    #[serde(default)]
    pub problems: Vec<[String; 3]>,
    /// Problems found on earlier tries that the AI fixed before Ali saw the file.
    #[serde(default)]
    pub fixed: Vec<[String; 3]>,
}

/// The templates Ali keeps (plain files only, newest names first is not needed: sorted by name).
pub fn templates(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten()
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|n| !n.starts_with('.') && !n.starts_with("~$") && [".docx", ".xlsx", ".pptx"].iter().any(|x| n.to_lowercase().ends_with(x)))
        .collect();
    v.sort();
    v.truncate(40);
    v
}

pub fn spec(templates: &[String]) -> ToolSpec {
    let cell = json!({ "description": "number, text, a formula like \"=B2*C2\", null, or {\"v\": value, \"bold\": true, \"fmt\": \"#,##0.00\"}" });
    let rows = json!({ "type": "array", "items": { "type": "array", "items": cell } });
    let t = if templates.is_empty() { "Ali has no company templates yet.".to_string() } else { format!("Ali's company templates (use one when it fits, by exact name): {}.", templates.join(", ")) };
    ToolSpec {
        name: "make_file".into(),
        description: format!("Make a Word (docx), Excel (xlsx), PowerPoint (pptx) or PDF file for Ali, the way Claude does. You write all the content and the Excel formulas; code builds the file, works every formula out again and saves it in Documents/Super App (never replacing a file). Use formulas for every total so code can check them; in Word/PDF/PowerPoint tables a formula uses the table's own cells (A1 = top-left). Set money for quotes, invoices and prices: Ali sees code's numbers first. Set rtl for Arabic. PDFs can be Arabic or English (printed right to left when Arabic). After a PDF is made, code reads every page back: a word or number missing, cut off at the edge (e.g. a table with too many columns) or an empty page comes back to you to fix. {t}"),
        parameters: json!({
            "type": "object",
            "properties": {
                "type": { "type": "string", "enum": ["docx", "xlsx", "pptx", "pdf"] },
                "name": { "type": "string", "description": "File name, e.g. \"Quote Al-Sayer\"" },
                "title": { "type": "string" },
                "rtl": { "type": "boolean", "description": "Arabic, right to left" },
                "money": { "type": "boolean", "description": "A quote, invoice or prices" },
                "template": { "type": "string", "description": "One of Ali's templates, exact name" },
                "accent": { "type": "string", "description": "pdf: heading colour as #RRGGBB (optional)" },
                "sheets": { "type": "array", "description": "xlsx", "items": { "type": "object", "properties": {
                    "name": { "type": "string" }, "rows": rows.clone(),
                    "widths": { "type": "array", "items": { "type": "number" } },
                    "formats": { "type": "object", "description": "column letter → Excel number format" } } } },
                "blocks": { "type": "array", "description": "docx/pdf: {\"h1\"}, {\"h2\"}, {\"p\"}, {\"bullets\": [..]}, {\"table\": {\"rows\": [[..]]}}", "items": { "type": "object" } },
                "slides": { "type": "array", "description": "pptx: {\"title\", \"bullets\": [..], \"table\": {\"rows\"}, \"notes\"}", "items": { "type": "object" } }
            },
            "required": ["type", "name"]
        }),
    }
}

/// Run maker.py once: spec in, report out (a new folder per call, removed after).
pub fn build(python: &Path, maker: &Path, out: &Path, templates: &Path, browser: Option<&Path>, spec: &Value) -> Result<Value, String> {
    std::fs::create_dir_all(out).map_err(|e| format!("disk: {e}"))?;
    let mut cmd = Command::new(python);
    cmd.arg("-I").arg(maker).arg(out).arg(templates);
    if let Some(b) = browser { cmd.arg(format!("--browser={}", b.display())); }
    let mut c = cmd
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|e| format!("start: {e}"))?;
    c.stdin.take().ok_or("no stdin")?.write_all(spec.to_string().as_bytes()).map_err(|e| format!("send: {e}"))?;
    let mut stdout = c.stdout.take().ok_or("no stdout")?;
    let reader = std::thread::spawn(move || { let mut s = String::new(); let _ = std::io::Read::read_to_string(&mut stdout, &mut s); s });
    let t0 = Instant::now();
    loop {
        match c.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if t0.elapsed() > WAIT => { let _ = c.kill(); let _ = c.wait(); return Err("the file maker took too long".into()); }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(e.to_string()),
        }
    }
    let s = reader.join().unwrap_or_default();
    serde_json::from_str(s.trim()).map_err(|_| "the file maker gave no answer".to_string())
}

static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

impl FileTool {
    /// One `make_file` call. `ask` shows Ali the money numbers and waits: true = "Looks right, make it".
    pub fn run(&self, c: &ToolCall, failed: &mut usize, ask: &mut dyn FnMut(CodeAsk) -> bool, note: &mut Option<ToolNote>) -> ToolOut {
        let spec: Value = serde_json::from_str(&c.arguments).unwrap_or(json!({}));
        let kind = spec["type"].as_str().unwrap_or("").to_lowercase();
        if *failed == 0 { self.fixed.lock().unwrap_or_else(|e| e.into_inner()).clear(); } // a new answer
        let mut n = ToolNote { tool: "make_file".into(), input: spec["name"].as_str().unwrap_or("").chars().take(120).collect(), ..Default::default() };
        let mut d = FileDetail { kind: kind.clone(), tries: *failed + 1, template: spec["template"].as_str().unwrap_or("").into(), ..Default::default() };
        let finish = |n: &mut ToolNote, d: FileDetail, out: &str, ok: bool, note: &mut Option<ToolNote>| { n.ok = ok; n.output = out.into(); n.file = Some(Box::new(d)); *note = Some(n.clone()); };
        if *failed >= MAX_TRIES {
            finish(&mut n, d, "stopped", false, note);
            return ToolOut::err("3 tries failed already: don't make the file again; tell Ali plainly which formulas failed and why");
        }
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_nanos()).unwrap_or(0);
        let out = self.work.join(format!("make-{}-{stamp}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        let r = build(&self.python, &self.maker, &out, &self.templates, self.browser.as_deref(), &spec);
        let clean = || { let _ = std::fs::remove_dir_all(&out); };
        let r = match r {
            Ok(r) => r,
            Err(e) => { clean(); finish(&mut n, d, "refused:maker", false, note); return ToolOut::err(&format!("not made: {e}")); }
        };
        if r["ok"] != true {
            clean();
            let why = r["refused"].as_str().unwrap_or("failed").to_string();
            finish(&mut n, d, &format!("refused:{why}"), false, note);
            let help = match why.as_str() {
                "pdf_engine" | "pdf_engine_failed" | "pdf_engine_slow" => "the PDF printer (Microsoft Edge's engine) isn't working on this laptop: offer Ali the same file as Word (docx) instead",
                "template" => "that template isn't in Ali's Templates folder: use one listed, or none",
                "type" => "type must be docx, xlsx, pptx or pdf",
                _ => "check the spec and try again",
            };
            return ToolOut { content: json!({ "ok": false, "refused": why, "detail": r["detail"], "next": help }).to_string(), ok: false };
        }
        d.name = r["name"].as_str().unwrap_or("").into();
        d.size = r["size"].as_u64().unwrap_or(0);
        d.formulas = r["formulas"].as_u64().unwrap_or(0);
        d.formulas_ok = r["formulas_ok"].as_u64().unwrap_or(0);
        d.rtl = r["rtl"] == true;
        let three = |v: &Value, keys: [&str; 3]| -> [String; 3] { keys.map(|k| v[k].as_str().unwrap_or("").to_string()) };
        d.failed = r["failed"].as_array().into_iter().flatten().map(|f| three(f, ["where", "formula", "why"])).collect();
        d.money = r["money_lines"].as_array().into_iter().flatten().filter_map(|l| l.as_array()).map(|l| [0, 1, 2].map(|i| l.get(i).and_then(|x| x.as_str()).unwrap_or("").to_string())).collect();
        d.pages = r["pages"].as_u64().unwrap_or(0) as u32;
        d.pictures = r["pictures"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).filter(|x| x.starts_with("data:image/jpeg;base64,")).map(String::from).collect();
        d.checked = r["checked"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(String::from).collect();
        d.problems = r["problems"].as_array().into_iter().flatten().map(|p| [p["page"].as_u64().unwrap_or(0).to_string(), p["what"].as_str().unwrap_or("").to_string(), p["detail"].as_str().unwrap_or("").to_string()]).collect();
        d.fixed = self.fixed.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let built = PathBuf::from(r["path"].as_str().unwrap_or(""));
        // DOC-U2: a page problem (a word missing or cut off at the edge, an empty page) goes back to the AI first
        if !d.problems.is_empty() && *failed + 1 < MAX_TRIES {
            *failed += 1;
            clean();
            let left = MAX_TRIES - *failed;
            let probs = d.problems.clone();
            self.fixed.lock().unwrap_or_else(|e| e.into_inner()).extend(probs.iter().cloned());
            finish(&mut n, d, "pages_failed", false, note);
            return ToolOut { content: json!({ "ok": false, "page_problems": probs, "next": format!("the made pages were checked and these words are missing, cut off at the page edge, or a page is empty: shorten long lines, split wide tables (fewer columns or shorter cells), then call make_file again ({left} tries left)") }).to_string(), ok: false };
        }
        // F-U2: a failed formula goes back to the AI first (its last try is saved, with the failures shown)
        if !d.failed.is_empty() && *failed + 1 < MAX_TRIES {
            *failed += 1;
            clean();
            let left = MAX_TRIES - *failed;
            let fails = d.failed.clone();
            finish(&mut n, d, "formulas_failed", false, note);
            return ToolOut { content: json!({ "ok": false, "formulas_failed": fails, "next": format!("fix these formulas and call make_file again ({left} tries left); only SUM, AVERAGE, MIN, MAX, COUNT, COUNTA, ROUND, ROUNDUP, ROUNDDOWN, ABS, INT, MOD, SQRT, POWER, PRODUCT, SUMPRODUCT, IF, IFERROR, AND, OR, NOT, CONCAT are checked") }).to_string(), ok: false };
        }
        // F-U3: money → Ali sees code's numbers before anything is saved
        if r["money"] == true {
            let q = CodeAsk { id: 0, why: "money".into(), purpose: d.name.clone(), code: String::new(), files: vec![], money: d.money.clone(), facts: vec![] };
            if !ask(q) {
                clean();
                finish(&mut n, d, "money_no", false, note);
                return ToolOut::err("Ali tapped Edit: the file was NOT made. Ask him what to change, then make it again");
            }
        }
        let saved = save_unique(&self.save_dir, &d.name, &built);
        clean();
        match saved {
            Ok(p) => {
                d.path = p.display().to_string();
                d.name = p.file_name().and_then(|x| x.to_str()).unwrap_or("").to_string();
                let failed_n = d.failed.len();
                let out = if failed_n == 0 { "saved" } else { "saved_with_failures" };
                if failed_n > 0 { *failed = MAX_TRIES; } // the last try is saved: no more files this answer
                let result = json!({ "ok": true, "saved_as": d.path, "formulas": d.formulas, "formulas_ok": d.formulas_ok, "failed": d.failed, "values": r["values"] });
                finish(&mut n, d, out, true, note);
                ToolOut::ok(result)
            }
            Err(e) => { finish(&mut n, d, "refused:disk", false, note); ToolOut::err(&format!("couldn't save: {e}")) }
        }
    }
}

/// PDF-U1: the browser engine that prints PDFs. On Windows, Microsoft Edge (part of Windows 11, the same
/// engine as the app's WebView2); while developing, SUPERAPP_BROWSER or the test Chromium.
pub fn find_browser() -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = vec![];
    if let Some(p) = std::env::var_os("SUPERAPP_BROWSER") { c.push(p.into()); }
    if cfg!(windows) {
        for v in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
            if let Some(base) = std::env::var_os(v) { c.push(PathBuf::from(base).join("Microsoft").join("Edge").join("Application").join("msedge.exe")); }
        }
    } else {
        c.extend(["/opt/pw-browsers/chromium", "/usr/bin/chromium", "/usr/bin/chromium-browser", "/usr/bin/google-chrome", "/usr/bin/microsoft-edge"].map(PathBuf::from));
    }
    c.into_iter().find(|p| p.is_file())
}

/// The maker next to the app (or the source folder while developing).
pub fn find_maker(exe_dir: Option<PathBuf>) -> Option<PathBuf> {
    [
        std::env::var_os("SUPERAPP_FILES").map(PathBuf::from),
        exe_dir.map(|d| d.join("sidecar").join("files").join("maker.py")),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("files").join("maker.py")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_file())
}

/// F-U1 "Open" / "Folder": only a file inside Documents/Super App, opened by Windows' own program for it.
pub fn open_saved(save_dir: &Path, path: &str, folder: bool) -> Result<(), String> {
    let p = std::fs::canonicalize(path).map_err(|_| "not_found".to_string())?;
    let root = std::fs::canonicalize(save_dir).map_err(|_| "not_found".to_string())?;
    if !p.starts_with(&root) || !p.is_file() { return Err("not_allowed".into()); }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("explorer.exe");
        // Explorer reads /select,"path" as one piece: written raw, so a name with spaces works
        if folder { c.raw_arg(format!("/select,\"{}\"", p.display())); } else { c.arg(&p); }
        c.spawn().map(|_| ()).map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let target = if folder { p.parent().map(Path::to_path_buf).unwrap_or(p) } else { p };
        Command::new("xdg-open").arg(target).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
}
