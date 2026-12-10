//! `run_code`: the AI writes Python and runs it in the locked code box, like Claude (C-AI, C-U1–U4;
//! Ali's picks 2026-12-05). The AI writes the code, reads the error, fixes it and explains; code only
//! keeps the box locked and asks Ali:
//! - C-U1: reading and maths code runs by itself (no internet, read-only copies of files Ali named,
//!   10 s and memory limits; app/codebox).
//! - C-U2: internet, or saving a file into Ali's folder, asks every time (Allow once / No). A saved
//!   file never replaces an old one ("(2)" instead).
//! - C-U3: the answer shows one line "Ran code in the locked box" with the code and output behind
//!   "Show code + output".
//! - C-U4: a failed run goes back to the AI with the error, up to 3 tries; then it must stop and say why.
//! - Files: only a path that appears in one of Ali's own messages can be copied in (the AI can't
//!   reach into his laptop by itself).

use crate::tool_box::ToolNote;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use superapp_codebox::{CodeBox, Limits};
use superapp_engine::agent::{ToolOut, ToolSpec};
use superapp_engine::stream::ToolCall;

pub const MAX_TRIES: usize = 3;

#[derive(Clone)]
pub struct CodeTool {
    pub cb: CodeBox,
    /// Documents/Super App/Code results: where allowed files are saved.
    pub save_dir: PathBuf,
}

/// The question to Ali (the turn waits for his tap).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CodeAsk {
    pub id: u64,
    /// internet | save | money | price | forget | skill (SK-U4: a skill's program, `files` = its files)
    pub why: String,
    pub purpose: String,
    pub code: String,
    /// save: the files the code made (name, size in bytes).
    pub files: Vec<(String, u64)>,
    /// money (F-U3, make_file): the numbers code worked out, [label, value, cell], for "Looks right, make it".
    #[serde(default)]
    pub money: Vec<[String; 3]>,
    /// price (M-U2) / forget (M-U4): the facts on the card, [group, text, id].
    #[serde(default)]
    pub facts: Vec<[String; 3]>,
}

/// What the "Show code + output" part holds (saved with the chat).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct CodeDetail {
    pub code: String,
    pub stdout: String,
    pub stderr: String,
    pub exit: Option<i32>,
    pub timed_out: bool,
    pub ms: u64,
    /// Which try this was (1–3).
    pub tries: usize,
    pub internet: bool,
    /// Full paths of files saved into Ali's folder (after his "Allow once").
    pub saved: Vec<String>,
    /// Files the code made that were not saved (he said No, or nobody asked to save).
    pub not_saved: Vec<String>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "run_code".into(),
        description: "Run Python 3 in a locked box on Ali's laptop, the way Claude runs code: for data, tables, reading his CSV/Excel/text files, statistics, dates, checking a calculation. No internet unless you set internet (Ali is asked). Files Ali named in his message are read-only copies in in/<name>; write any file you make into out/ and set save to ask Ali to keep it. 10 seconds and 1 GB at most. Print the results you need. If it fails you get the error: fix the code and call again (at most 3 tries).".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "code": { "type": "string", "description": "The whole Python program" },
                "purpose": { "type": "string", "description": "One short line for Ali: what the code does" },
                "files": { "type": "array", "items": { "type": "string" }, "description": "Full paths of files Ali named in his message (copied read-only into in/)" },
                "internet": { "type": "boolean", "description": "true only if the code must use the internet (Ali is asked first)" },
                "save": { "type": "boolean", "description": "true to ask Ali to save the files the code writes into out/" },
                "skill_files": { "type": "array", "items": { "type": "string" }, "description": "Files of the skill you are using (its scripts or data, as listed in the skill), copied read-only into in/<file name>" }
            },
            "required": ["code", "purpose"]
        }),
    }
}

/// A file path the AI may copy in: it must appear in one of Ali's own messages (quotes trimmed,
/// any letter case, / or \ either way).
pub fn named_by_ali(path: &str, ali_texts: &[&str]) -> bool {
    let norm = |s: &str| s.trim().trim_matches(|c| c == '"' || c == '\'' || c == '`').replace('\\', "/").to_lowercase();
    let p = norm(path);
    !p.is_empty() && ali_texts.iter().any(|t| norm(t).contains(&p))
}

/// Save `from` into `dir` under `name`, never replacing a file: "report.xlsx" → "report (2).xlsx".
pub fn save_unique(dir: &Path, name: &str, from: &Path) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let base = Path::new(name).file_name().and_then(|n| n.to_str()).filter(|n| !n.starts_with('.')).unwrap_or("result").to_string();
    let (stem, ext) = match base.rfind('.') { Some(i) if i > 0 => (&base[..i], &base[i..]), _ => (base.as_str(), "") };
    for n in 1..1000 {
        let candidate = if n == 1 { base.clone() } else { format!("{stem} ({n}){ext}") };
        let to = dir.join(&candidate);
        // create_new: fails if it exists, so two saves can never overwrite each other
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&to) {
            Ok(mut f) => { let mut src = std::fs::File::open(from)?; std::io::copy(&mut src, &mut f)?; return Ok(to); }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::other("too many files with this name"))
}

/// The Python the app uses: the one place that decides (maths, files, code box all ask here).
/// First SUPERAPP_PYTHON (development, tests); then the Python shipped with the app (`<app>/python/python.exe`
/// on Windows, `<app>/python/bin/python3` elsewhere); last python on Windows / python3 elsewhere.
/// (Ali, 2026-12-07: everything inside the app, so the installer ships its own Python.)
pub fn python_for(env: Option<std::ffi::OsString>, exe_dir: Option<&Path>) -> PathBuf {
    if let Some(p) = env.filter(|p| !p.to_string_lossy().trim().is_empty()) { return PathBuf::from(p); }
    let shipped = |d: &Path| if cfg!(windows) { d.join("python").join("python.exe") } else { d.join("python").join("bin").join("python3") };
    if let Some(p) = exe_dir.map(shipped).filter(|p| p.is_file()) { return p; }
    if cfg!(windows) { "python".into() } else { "python3".into() }
}

pub fn python() -> PathBuf {
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    python_for(std::env::var_os("SUPERAPP_PYTHON"), exe_dir.as_deref())
}

/// For the tests: the Python packed into the app when it is there (the Windows build packs it into
/// src-tauri/python before the app tests, with every library the helpers need), else this machine's own.
/// `SUPERAPP_PYTHON` still wins. Tests used to name "python3", which Windows doesn't have (run 48166550899).
pub fn python_for_tests() -> PathBuf {
    python_for(std::env::var_os("SUPERAPP_PYTHON"), Some(Path::new(env!("CARGO_MANIFEST_DIR"))))
}

/// The one way the app starts a Python helper (library, Transcriber, PDF, files, maths…).
/// `-X utf8`: the helpers send Arabic back through a pipe, and on Windows Python would otherwise read and write
/// pipes as cp1252 ("charmap can't encode"), so every Arabic answer failed or came back garbled. Found by the
/// Windows build (run 48160129825). `-I`: Python ignores the user's own folders and settings (nothing planted there
/// can load); it also ignores PYTHON* settings, which is why the UTF-8 switch is an argument, not a setting.
pub fn py_cmd(python: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    let mut c = std::process::Command::new(python);
    c.args(["-X", "utf8", "-I"]);
    quiet(&mut c);
    c
}

/// Windows: start a program with no black window. Ali's PX13 (2026-12-10): every chat answer opened an empty
/// "C:\Users\…\Super App\python…" console window, because the Python helpers were started without this flag
/// (the engine and Jais already had it). Every program the app starts goes through here (test: no_black_windows).
pub fn quiet(c: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let _ = c;
}

/// runner.py next to the app (or in the source folder while developing).
pub fn find_runner(exe_dir: Option<PathBuf>) -> Option<PathBuf> {
    [
        std::env::var_os("SUPERAPP_CODEBOX").map(PathBuf::from),
        exe_dir.map(|d| d.join("sidecar").join("codebox").join("runner.py")),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("codebox").join("runner.py")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_file())
}

impl CodeTool {
    /// One `run_code` call. `ask(question)` shows Ali the question and waits: true = Allow once.
    /// `skill_file(rel)`: a file of the skill in use this turn (K-U5), or None.
    #[allow(clippy::too_many_arguments)]
    pub fn run(&self, c: &ToolCall, ali_texts: &[&str], skill_file: &dyn Fn(&str) -> Option<PathBuf>, failed: &mut usize, ask: &mut dyn FnMut(CodeAsk) -> bool, note: &mut Option<ToolNote>) -> ToolOut {
        let a: Value = serde_json::from_str(&c.arguments).unwrap_or(json!({}));
        let code = a["code"].as_str().unwrap_or("").to_string();
        let purpose = a["purpose"].as_str().unwrap_or("").trim().chars().take(200).collect::<String>();
        let internet = a["internet"].as_bool().unwrap_or(false);
        let save = a["save"].as_bool().unwrap_or(false);
        let mut d = CodeDetail { code: code.clone(), tries: *failed + 1, internet, ..Default::default() };
        let mut n = ToolNote { tool: "run_code".into(), input: purpose.clone(), ..Default::default() };
        let finish = |n: &mut ToolNote, d: CodeDetail, out: &str, ok: bool, note: &mut Option<ToolNote>| { n.ok = ok; n.output = out.into(); n.code = Some(Box::new(d)); *note = Some(n.clone()); };
        if *failed >= MAX_TRIES {
            finish(&mut n, d, "stopped", false, note);
            return ToolOut::err("3 tries failed already: don't run code again; tell Ali plainly what went wrong");
        }
        if code.trim().is_empty() { finish(&mut n, d, "refused:empty", false, note); return ToolOut::err("the code is empty"); }
        let mut files = vec![];
        for f in a["files"].as_array().into_iter().flatten().filter_map(|x| x.as_str()) {
            if !named_by_ali(f, ali_texts) {
                finish(&mut n, d, "refused:file", false, note);
                return ToolOut::err(&format!("\"{f}\" isn't a file Ali named in his message; only files he names can be read"));
            }
            files.push(PathBuf::from(f.trim().trim_matches(|c| c == '"' || c == '\'' || c == '`')));
        }
        for f in a["skill_files"].as_array().into_iter().flatten().filter_map(|x| x.as_str()) {
            match skill_file(f) {
                Some(p) => files.push(p),
                None => { finish(&mut n, d, "refused:file", false, note); return ToolOut::err(&format!("\"{f}\" isn't a file of the skill in use")); }
            }
        }
        // SK-U4 (like Claude): a skill's own programs run only here, in the locked box, and only after Ali allows it
        let from_skill: Vec<(String, u64)> = files[files.len() - a["skill_files"].as_array().map_or(0, |v| v.iter().filter(|x| x.is_string()).count())..]
            .iter().map(|p| (p.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default(), std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))).collect();
        if !from_skill.is_empty() && !ask(CodeAsk { id: 0, why: "skill".into(), purpose: purpose.clone(), code: code.clone(), files: from_skill, money: vec![], facts: vec![] }) {
            finish(&mut n, d, "refused:skill", false, note);
            return ToolOut::err("Ali said No to running the skill's program: do the job without it, or tell Ali what it would do");
        }
        if internet && !ask(CodeAsk { id: 0, why: "internet".into(), purpose: purpose.clone(), code: code.clone(), files: vec![], money: vec![], facts: vec![] }) {
            finish(&mut n, d, "refused:internet", false, note);
            return ToolOut::err("Ali said No to internet for this code: do it without the internet, or explain what you would need");
        }
        let o = match self.cb.run(&code, &files, &Limits { network: internet, ..Limits::default() }) {
            Ok(o) => o,
            Err(e) => {
                let why = match e { superapp_codebox::BoxError::NoLock(_) | superapp_codebox::BoxError::NoPython(_) => "refused:nobox", superapp_codebox::BoxError::Input(_) => "refused:file", _ => "refused:code" };
                // the reason the box gave (e.g. Windows' own error) is kept in the note, so a failure is explained,
                // not guessed at (Windows runs 48345588260 and 48359180803 showed "refused:nobox" with an empty note)
                d.stderr = e.to_string();
                finish(&mut n, d, why, false, note);
                return ToolOut::err(&format!("not run: {e}"));
            }
        };
        d.stdout = o.stdout.clone();
        d.stderr = o.stderr.clone();
        d.exit = o.exit;
        d.timed_out = o.timed_out;
        d.ms = o.ms;
        let made: Vec<(String, u64)> = o.out_files.iter().map(|f| (f.name.clone(), f.size)).collect();
        if o.ok() && !made.is_empty() {
            if save && ask(CodeAsk { id: 0, why: "save".into(), purpose: purpose.clone(), code: code.clone(), files: made.clone(), money: vec![], facts: vec![] }) {
                for (name, _) in &made {
                    match save_unique(&self.save_dir, name, &o.dir.join("out").join(name)) {
                        Ok(p) => d.saved.push(p.display().to_string()),
                        Err(_) => d.not_saved.push(name.clone()),
                    }
                }
            } else {
                d.not_saved = made.iter().map(|(n, _)| n.clone()).collect();
            }
        }
        self.cb.clean(&o);
        let tail = |s: &str| { let c: Vec<char> = s.chars().collect(); c[c.len().saturating_sub(3000)..].iter().collect::<String>() };
        let result = json!({
            "ok": o.ok(), "exit": o.exit, "timed_out": o.timed_out, "output_cut": o.cut,
            "stdout": tail(&o.stdout), "stderr": tail(&o.stderr),
            "files_saved_for_ali": d.saved, "files_not_saved": d.not_saved,
        });
        if o.ok() {
            let out = if d.saved.is_empty() { "ok".to_string() } else { format!("saved:{}", d.saved.len()) };
            finish(&mut n, d, &out, true, note);
            ToolOut::ok(result)
        } else {
            *failed += 1;
            let left = MAX_TRIES - *failed;
            let out = if o.timed_out { "timed_out" } else { "failed" };
            finish(&mut n, d, out, false, note);
            let mut r = result;
            r["next"] = if left > 0 { json!(format!("it failed: read the error, fix the code and call run_code again ({left} tries left)")) } else { json!("3 tries failed: stop and tell Ali plainly what went wrong") };
            ToolOut { content: r.to_string(), ok: false }
        }
    }
}
