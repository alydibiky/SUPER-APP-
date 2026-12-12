//! LC5 / SI-1…SI-5 (Ali's OK 2026-12-09, mockups/phase56_combined.html + like_claude_combined.html): the app changes
//! itself like Claude. You ask → it reads the code → plan + preview page → your OK → it changes a COPY (a Git branch in
//! its own folder) → all tests + at least one new test → it shows what changed → your OK switches it on; "Back to
//! before" undoes it (a Git revert, so nothing is lost).
//! The model writes the change; THIS file checks the exact things, the same for every change:
//! - which files it may touch (inside the app's source; never .git, secret files, build folders);
//! - it never deletes a file (removed features go to archive/, a project rule) and never removes a test;
//! - proof (P1): every test passes and the change adds at least one new test, or it is not switched on;
//! - SI-5: a change to the rules that ask before send, pay and delete, or to privacy, is red and needs two OKs.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const MAX_FILES: usize = 40;
pub const MAX_BYTES: usize = 400_000;

/// SI-5: the files that hold the ask-before rules (send, pay, delete, passwords) and privacy. Lower case, '/'.
pub const RED: [&str; 9] = [
    "app/desktop/src-tauri/src/action_gate.rs",
    "app/desktop/src-tauri/src/pending_actions.rs",
    "app/desktop/src-tauri/src/connections.rs",
    "app/desktop/src-tauri/src/sites_store.rs",
    "app/desktop/src-tauri/src/self_change.rs",
    "app/desktop/src-tauri/src/backup_store.rs",
    "app/desktop/src-tauri/capabilities/",
    "app/phonelink/",
    "app/desktop/src-tauri/tauri.conf.json",
];
const SECRET_EXT: [&str; 8] = ["pem", "key", "p12", "pfx", "jks", "keystore", "der", "crt"];
const BUILD_DIRS: [&str; 4] = ["node_modules", "target", "dist", ".changes"];

/// One file the model wants to write. `text: None` means delete, which is always refused.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Edit { pub path: String, pub text: Option<String> }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct FileChange { pub path: String, pub new: bool, pub red: bool, pub added: usize, pub removed: usize, pub tests_added: usize }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct Checked { pub files: Vec<FileChange>, pub red: bool, pub tests_added: usize }

/// A path the change may write, as '/' path relative to the source root; or why not.
pub fn check_path(p: &str) -> Result<String, &'static str> {
    // invisible direction marks first, then spaces (a mark before the spaces would otherwise keep them)
    let s: String = p.chars().filter(|c| !matches!(c, '\u{200b}'..='\u{200f}' | '\u{2066}'..='\u{2069}' | '\u{feff}' | '\u{202a}'..='\u{202e}')).collect();
    let s = s.trim().replace('\\', "/");
    if s.is_empty() { return Err("no_path"); }
    if s.starts_with('/') || s.starts_with("//") || s.chars().nth(1) == Some(':') { return Err("outside"); }
    let mut parts = vec![];
    for c in s.split('/') {
        // Windows ignores spaces and dots at the end of a name: "app. " is "app", and ".. " or "..." go up a folder
        let c = c.trim();
        if c.is_empty() || c == "." { continue; }
        let name = c.trim_end_matches([' ', '.']);
        if name.is_empty() || name.contains(':') { return Err("outside"); }
        parts.push(name);
    }
    if parts.is_empty() { return Err("no_path"); }
    let low: Vec<String> = parts.iter().map(|c| c.to_lowercase()).collect();
    if low.iter().any(|c| c == ".git") { return Err("git_folder"); }
    if low.iter().any(|c| BUILD_DIRS.contains(&c.as_str())) { return Err("build_folder"); }
    let name = low.last().unwrap();
    let ext = name.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
    if name == ".env" || name.starts_with(".env.") || name.ends_with(".env") || SECRET_EXT.contains(&ext)
        || name.starts_with("id_rsa") || name.starts_with("id_ed25519") || low.iter().any(|c| c.contains("signing") || c.contains("secret")) {
        return Err("secret_file");
    }
    Ok(parts.join("/"))
}

/// SI-5: does this (checked) path hold a safety rule?
pub fn is_red(path: &str) -> bool {
    let p = path.to_lowercase();
    RED.iter().any(|r| if r.ends_with('/') { p.starts_with(r) } else { p == *r })
}

pub fn is_test_file(path: &str) -> bool {
    let p = path.to_lowercase();
    p.contains("/tests/") || p.starts_with("tests/") || p.contains(".test.") || p.contains(".spec.")
}

/// How many tests a file declares (Rust #[test], vitest/jest it(…)/test(…)).
pub fn test_count(text: &str) -> usize {
    text.lines().map(str::trim_start).filter(|l| {
        l.starts_with("#[test]") || ["it(", "test(", "it.each", "test.each", "it.skipIf(", "test.skipIf("].iter().any(|k| l.starts_with(k))
    }).count()
}

/// Lines added and removed (as multisets: a moved line counts as neither).
fn line_diff(old: &str, new: &str) -> (usize, usize) {
    use std::collections::HashMap;
    let mut m: HashMap<&str, i64> = HashMap::new();
    for l in old.lines() { *m.entry(l).or_default() -= 1; }
    for l in new.lines() { *m.entry(l).or_default() += 1; }
    m.values().fold((0, 0), |(a, r), v| if *v > 0 { (a + *v as usize, r) } else { (a, r + (-*v) as usize) })
}

/// Check every edit against the rules; `old` reads the current file (None = new file).
pub fn check_edits(edits: &[Edit], old: &dyn Fn(&str) -> Option<String>) -> Result<Checked, String> {
    if edits.is_empty() { return Err("no_changes".into()); }
    if edits.len() > MAX_FILES { return Err("too_many_files".into()); }
    let mut out = Checked::default();
    let mut seen = std::collections::HashSet::new();
    for e in edits {
        let path = check_path(&e.path).map_err(|c| format!("{c}: {}", e.path.trim()))?;
        if !seen.insert(path.to_lowercase()) { return Err(format!("same_file_twice: {path}")); }
        let Some(text) = &e.text else { return Err(format!("never_delete: {path}")) };
        if text.len() > MAX_BYTES { return Err(format!("too_big: {path}")); }
        let before = old(&path);
        let (added, removed) = line_diff(before.as_deref().unwrap_or(""), text);
        let mut tests_added = 0;
        if is_test_file(&path) {
            let (o, n) = (before.as_deref().map(test_count).unwrap_or(0), test_count(text));
            if n < o { return Err(format!("removes_tests: {path} ({o} → {n})")); }
            tests_added = n - o;
        }
        let red = is_red(&path);
        out.red |= red;
        out.tests_added += tests_added;
        out.files.push(FileChange { path, new: before.is_none(), red, added, removed, tests_added });
    }
    if out.files.iter().all(|f| f.added == 0 && f.removed == 0) { return Err("no_changes".into()); }
    if out.tests_added == 0 { return Err("needs_new_test".into()); }
    Ok(out)
}

/// The model's answer: {"files":[{"path":…,"text":…}]} (or a bare list), inside ``` fences or not.
pub fn edits_of(answer: &str) -> Result<Vec<Edit>, String> {
    let a = answer.trim();
    let (i, j) = match (a.find(['{', '[']), a.rfind(['}', ']'])) { (Some(i), Some(j)) if j > i => (i, j), _ => return Err("no_json".into()) };
    let v: serde_json::Value = serde_json::from_str(&a[i..=j]).map_err(|_| "bad_json".to_string())?;
    let list = v.get("files").cloned().unwrap_or(v);
    serde_json::from_value::<Vec<Edit>>(list).map_err(|_| "bad_json".into())
}

// ---------- the test run ----------

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct TestRun { pub ok: bool, pub passed: usize, pub failed: usize, pub names: Vec<String> }

/// Read cargo and vitest summaries: "test result: ok. 9 passed; 0 failed", "Tests  517 passed (527)",
/// "Tests  2 failed | 515 passed", and failing names ("test foo ... FAILED", " FAIL  tests/x.test.ts > name").
pub fn read_run(exit_ok: bool, out: &str) -> TestRun {
    let mut r = TestRun { ok: exit_ok, ..Default::default() };
    let num = |s: &str, word: &str| -> usize {
        let w: Vec<&str> = s.split(|c: char| c.is_whitespace() || c == ';' || c == ',' || c == '|').filter(|x| !x.is_empty()).collect();
        w.windows(2).filter(|p| p[1].starts_with(word)).filter_map(|p| p[0].parse::<usize>().ok()).sum()
    };
    for l in out.lines() {
        let t = l.trim();
        if t.starts_with("test result:") || t.starts_with("Tests ") {
            r.passed += num(t, "passed");
            r.failed += num(t, "failed");
        } else if t.starts_with("test ") && t.ends_with("... FAILED") {
            r.names.push(t[5..t.len() - 10].trim().to_string());
        } else if let Some(n) = t.strip_prefix("FAIL ").or_else(|| t.strip_prefix("× ")) {
            r.names.push(n.trim().to_string());
        }
    }
    r.names.dedup();
    if r.failed > 0 || r.passed == 0 { r.ok = false; }
    r
}

// ---------- the list of changes (Settings → Changes) ----------

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Stage { #[default] Plan, Building, Tested, On, Undone, Failed, Dropped }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Change {
    pub id: String,
    /// Ali's own words.
    pub ask: String,
    pub understood: Vec<String>,
    /// The preview page (HTML, shown in a sandboxed frame with no scripts).
    pub preview: String,
    /// The files the model read for the plan (it reads the same ones to build it).
    pub read: Vec<String>,
    pub stage: Stage,
    pub files: Vec<FileChange>,
    pub red: bool,
    pub oks: u8,
    pub tests: Option<TestRun>,
    pub commit: String,
    pub undo_commit: String,
    pub why: String,
    pub made_ms: u64,
    pub done_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Changes { pub list: Vec<Change>, pub next: u64 }

impl Changes {
    fn get(&mut self, id: &str) -> Result<&mut Change, String> { self.list.iter_mut().find(|c| c.id == id).ok_or_else(|| "no_change".into()) }

    pub fn plan(&mut self, ask: &str, understood: Vec<String>, preview: String, now: u64) -> String {
        self.next += 1;
        let id = format!("c{}", self.next);
        self.list.insert(0, Change { id: id.clone(), ask: ask.to_string(), understood, preview, made_ms: now, ..Default::default() });
        id
    }
    /// SI-1 "OK, build it".
    pub fn ok_plan(&mut self, id: &str) -> Result<(), String> {
        let c = self.get(id)?;
        if c.stage != Stage::Plan { return Err("not_a_plan".into()); }
        c.stage = Stage::Building;
        Ok(())
    }
    pub fn built(&mut self, id: &str, checked: Checked, commit: &str) -> Result<(), String> {
        let c = self.get(id)?;
        if c.stage != Stage::Building { return Err("not_building".into()); }
        c.files = checked.files;
        c.red = checked.red;
        c.commit = commit.to_string();
        Ok(())
    }
    pub fn failed(&mut self, id: &str, why: &str, now: u64) -> Result<(), String> {
        let c = self.get(id)?;
        if !matches!(c.stage, Stage::Plan | Stage::Building) { return Err("not_building".into()); }
        c.stage = Stage::Failed;
        c.why = why.to_string();
        c.done_ms = now;
        Ok(())
    }
    /// SI-3/P1: only a run where everything passed moves on; anything else says which tests and why.
    pub fn tested(&mut self, id: &str, run: TestRun, now: u64) -> Result<bool, String> {
        let c = self.get(id)?;
        if c.stage != Stage::Building || c.commit.is_empty() { return Err("not_built".into()); }
        let good = run.ok && run.failed == 0 && run.passed > 0;
        if good { c.stage = Stage::Tested } else {
            c.stage = Stage::Failed;
            c.done_ms = now;
            c.why = if run.names.is_empty() { format!("tests failed: {} of {}", run.failed, run.passed + run.failed) }
                    else { format!("tests failed: {}", run.names.join(", ")) };
        }
        c.tests = Some(run);
        Ok(good)
    }
    /// One OK press on "Switch it on". A red change (SI-5) needs a second one; returns true once it may go on.
    pub fn ok_switch(&mut self, id: &str) -> Result<bool, String> {
        let c = self.get(id)?;
        if c.stage != Stage::Tested { return Err("not_tested".into()); }
        c.oks = c.oks.saturating_add(1);
        Ok(!c.red || c.oks >= 2)
    }
    pub fn switched_on(&mut self, id: &str, now: u64) -> Result<(), String> {
        let c = self.get(id)?;
        if c.stage != Stage::Tested { return Err("not_tested".into()); }
        if c.red && c.oks < 2 { return Err("needs_second_ok".into()); }
        if c.oks == 0 { return Err("needs_ok".into()); }
        c.stage = Stage::On;
        c.done_ms = now;
        Ok(())
    }
    pub fn undone(&mut self, id: &str, undo_commit: &str, now: u64) -> Result<(), String> {
        let c = self.get(id)?;
        if c.stage != Stage::On { return Err("not_on".into()); }
        c.stage = Stage::Undone;
        c.undo_commit = undo_commit.to_string();
        c.done_ms = now;
        Ok(())
    }
    pub fn drop_plan(&mut self, id: &str, now: u64) -> Result<(), String> {
        let c = self.get(id)?;
        if !matches!(c.stage, Stage::Plan | Stage::Tested | Stage::Building) { return Err("cannot_drop".into()); }
        c.stage = Stage::Dropped;
        c.done_ms = now;
        Ok(())
    }
}

// ---------- the copy: Git on the app's own source folder ----------

/// The app's source folder (a Git repository with the live branch checked out). Each change gets a branch
/// `change/<id>` in its own folder under `.changes/`, so the live folder is never touched until "Switch it on".
pub struct Repo { pub dir: PathBuf }

fn git_in(dir: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    crate::code_tool::quiet(&mut cmd);  // no black window on Windows
    let out = cmd.current_dir(dir)
        // core.autocrlf=false: Git must not rewrite line endings (Windows' usual setting does), so the bytes switched on
        // are the bytes that were tested (found by the Windows build 48973812651)
        .args(["-c", "user.name=Super App", "-c", "user.email=changes@superapp.invalid", "-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(args).output().map_err(|e| format!("git: {e}"))?;
    if out.status.success() { Ok(String::from_utf8_lossy(&out.stdout).trim().to_string()) }
    else { Err(format!("git {}: {}", args.first().unwrap_or(&""), String::from_utf8_lossy(&out.stderr).trim())) }
}

impl Repo {
    pub fn copy_dir(&self, id: &str) -> PathBuf { self.dir.join(".changes").join(id) }

    pub fn read(&self, path: &str) -> Option<String> {
        let p = check_path(path).ok()?;
        std::fs::read_to_string(self.dir.join(p)).ok()
    }
    /// The live files the model is shown: only paths the rules allow.
    pub fn files(&self) -> Result<Vec<String>, String> {
        Ok(git_in(&self.dir, &["ls-files"])?.lines().filter(|p| check_path(p).is_ok()).map(String::from).collect())
    }
    /// Check, then write the edits on a fresh copy and commit them there. Returns the check and the commit.
    pub fn build(&self, id: &str, ask: &str, edits: &[Edit]) -> Result<(Checked, String), String> {
        let checked = check_edits(edits, &|p| self.read(p))?;
        let wt = self.copy_dir(id);
        if wt.exists() { return Err("copy_exists".into()); }
        // the live folder must match its last saved step, or "Switch it on" and "Back to before" would mix in changes
        // nobody tested (said in words; nothing is touched)
        let dirty = git_in(&self.dir, &["status", "--porcelain", "--untracked-files=no"])?;
        // (git_in trims, so the first line may have lost its leading space: the name starts after 2 letters + spaces)
        if !dirty.trim().is_empty() { return Err(format!("source_has_changes: {}", dirty.lines().take(5).map(|l| l.get(2..).unwrap_or(l).trim_start()).collect::<Vec<_>>().join(", "))); }
        let branch = format!("change/{id}");
        git_in(&self.dir, &["worktree", "add", "-q", "-b", &branch, wt.to_str().ok_or("bad_dir")?, "HEAD"])?;
        for (e, f) in edits.iter().zip(&checked.files) {
            let to = wt.join(&f.path);
            if let Some(d) = to.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
            std::fs::write(&to, e.text.as_deref().unwrap_or_default()).map_err(|e| e.to_string())?;
        }
        git_in(&wt, &["add", "-A"])?;
        let msg = format!("Change {id}: {}", ask.lines().next().unwrap_or("").chars().take(120).collect::<String>());
        git_in(&wt, &["commit", "-q", "-m", &msg])?;
        Ok((checked, git_in(&wt, &["rev-parse", "HEAD"])?))
    }
    /// Run the app's tests in the copy (the command is the app's own, never the model's).
    pub fn test(&self, id: &str, cmd: &[String]) -> Result<TestRun, String> {
        let (prog, args) = cmd.split_first().ok_or("no_test_command")?;
        let mut c = Command::new(prog);
        crate::code_tool::quiet(&mut c);  // no black window on Windows
        let out = c.args(args).current_dir(self.copy_dir(id)).output().map_err(|e| format!("tests: {e}"))?;
        let text = format!("{}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        Ok(read_run(out.status.success(), &text))
    }
    /// Switch it on: the live branch moves forward to the tested commit (only if nothing else changed meanwhile).
    pub fn switch_on(&self, id: &str) -> Result<String, String> {
        git_in(&self.dir, &["merge", "--ff-only", "-q", &format!("change/{id}")])?;
        self.tidy(id);
        git_in(&self.dir, &["rev-parse", "HEAD"])
    }
    /// Back to before: a new commit that undoes it, so the change stays in the history and can come back.
    pub fn back(&self, commit: &str) -> Result<String, String> {
        git_in(&self.dir, &["revert", "--no-edit", commit])?;
        git_in(&self.dir, &["rev-parse", "HEAD"])
    }
    /// Remove the copy folder (the branch and its commit stay, so nothing is lost).
    pub fn tidy(&self, id: &str) {
        let wt = self.copy_dir(id);
        if let Some(w) = wt.to_str() { let _ = git_in(&self.dir, &["worktree", "remove", "--force", w]); }
    }
}

// ---------- the model's three steps (it writes; the checks above decide) ----------

use crate::local_model::Model;
use std::sync::atomic::AtomicBool;
use superapp_engine::stream::Msg;

pub const MAX_READ: usize = 8;
const READ_CHARS: usize = 60_000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct Plan { pub files: Vec<String>, pub understood: Vec<String>, pub preview: String }

fn msg(role: &str, content: String) -> Msg { Msg { role: role.into(), content } }
fn json_in(a: &str) -> Option<serde_json::Value> {
    let (i, j) = (a.find(['{', '['])?, a.rfind(['}', ']'])?);
    if j <= i { return None; }
    serde_json::from_str(&a[i..=j]).ok()
}
fn shown(read: &dyn Fn(&str) -> Option<String>, files: &[String]) -> String {
    files.iter().filter_map(|f| read(f).map(|t| format!("=== {f}\n{}\n", t.chars().take(READ_CHARS).collect::<String>()))).collect()
}

/// A preview page may not run anything: no scripts, no event handlers, no frames, no outside links or pictures.
pub fn check_preview(html: &str) -> Result<(), &'static str> {
    let low = html.to_lowercase();
    if low.trim().is_empty() { return Err("empty_preview"); }
    if html.len() > 100_000 { return Err("preview_too_big"); }
    let bad = ["<script", "javascript:", "<iframe", "<object", "<embed", "http://", "https://", "//", "<link", "@import"];
    if bad.iter().any(|b| low.contains(b)) { return Err("preview_runs_code"); }
    let mut s = low.as_str();
    while let Some(i) = s.find(" on") {
        let rest = &s[i + 3..];
        let name: String = rest.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
        if !name.is_empty() && rest[name.len()..].trim_start().starts_with('=') { return Err("preview_runs_code"); }
        s = rest;
    }
    Ok(())
}

/// Step 1 + 2: which files it needs to read (only real, allowed ones), then the plan and the preview page.
pub fn plan_change(m: &dyn Model, ask: &str, list: &[String], read: &dyn Fn(&str) -> Option<String>, cancel: &AtomicBool) -> Result<Plan, String> {
    let all: std::collections::HashSet<&str> = list.iter().map(String::as_str).collect();
    let pick = m.ask("change", &[
        msg("system", format!("You are changing the Super App's own code. Ali asks for a change. From the file list, name the files you must read (at most {MAX_READ}). Answer with a JSON list of paths only.")),
        msg("user", format!("Ali asks: {ask}\n\nFiles:\n{}", list.join("\n"))),
    ], 400, cancel)?;
    let mut files: Vec<String> = json_in(&pick).and_then(|v| serde_json::from_value::<Vec<String>>(v).ok()).unwrap_or_default()
        .into_iter().filter_map(|f| check_path(&f).ok()).filter(|f| all.contains(f.as_str())).collect();
    files.dedup();
    files.truncate(MAX_READ);
    if files.is_empty() { return Err("no_files_found".into()); }
    let mut problem = String::new();
    for _ in 0..2 {
        let mut msgs = vec![
            msg("system", "Plan the change before building it, like Claude. Answer JSON only: {\"understood\": [1 to 5 short lines, in Ali's language, of what you will change], \"preview\": \"an HTML snippet showing how the changed screen will look, with Ali's real data from the files, no scripts, no links\"}".into()),
            msg("user", format!("Ali asks: {ask}\n\n{}", shown(read, &files))),
        ];
        if !problem.is_empty() { msgs.push(msg("user", format!("Your last answer had a problem: {problem}. Answer again."))); }
        let a = m.ask("change", &msgs, 3000, cancel)?;
        let v = json_in(&a).unwrap_or_default();
        let understood: Vec<String> = v.get("understood").and_then(|u| serde_json::from_value::<Vec<String>>(u.clone()).ok()).unwrap_or_default()
            .into_iter().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        let preview = v.get("preview").and_then(|p| p.as_str()).unwrap_or("").to_string();
        problem = if understood.is_empty() || understood.len() > 5 { "give 1 to 5 understood lines".into() }
                  else { match check_preview(&preview) { Ok(()) => return Ok(Plan { files, understood, preview }), Err(e) => e.into() } };
    }
    Err(format!("no_plan: {problem}"))
}

/// Step 3 (after Ali's OK): the files to write, checked; one more try with the problem told.
pub fn write_change(m: &dyn Model, ask: &str, plan: &Plan, read: &dyn Fn(&str) -> Option<String>, cancel: &AtomicBool) -> Result<(Vec<Edit>, Checked), String> {
    let mut problem = String::new();
    for _ in 0..2 {
        let mut msgs = vec![
            msg("system", "Build exactly the plan Ali approved. Answer JSON only: {\"files\": [{\"path\": \"…\", \"text\": \"the whole new file\"}]}. Add at least one new test that checks the change. Never delete a file or a test; never touch .git, secrets or build folders.".into()),
            msg("user", format!("Ali asks: {ask}\nPlan:\n- {}\n\n{}", plan.understood.join("\n- "), shown(read, &plan.files))),
        ];
        if !problem.is_empty() { msgs.push(msg("user", format!("The check refused your files: {problem}. Fix that and answer again."))); }
        let a = m.ask("change", &msgs, 16_000, cancel)?;
        match edits_of(&a).and_then(|e| check_edits(&e, read).map(|c| (e, c))) {
            Ok(x) => return Ok(x),
            Err(e) => problem = e,
        }
    }
    Err(format!("not_built: {problem}"))
}

// ---------- "Make the new app" (after Switch it on): tools, the build steps, the new installer ----------

/// The tools a build needs on Windows, how to check each, and Windows' own installer (winget) id to get it (asks first).
pub const TOOLS: [(&str, &str, &str); 4] = [
    ("git", "Git", "Git.Git"),
    ("cargo", "Rust", "Rustlang.Rustup"),
    ("npm", "Node.js", "OpenJS.NodeJS.LTS"),
    ("msvc", "C++ build tools", "Microsoft.VisualStudio.2022.BuildTools"),
];

/// The winget line for a tool (fixed here; the model never writes it). `None` for an unknown tool.
pub fn winget_line(tool: &str) -> Option<Vec<String>> {
    let (_, _, id) = TOOLS.iter().find(|t| t.0 == tool)?;
    let mut v: Vec<String> = ["winget", "install", "--id", id, "-e", "--source", "winget", "--accept-package-agreements", "--accept-source-agreements"].iter().map(|s| s.to_string()).collect();
    if tool == "msvc" { v.extend(["--override".into(), "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended".into()]); }
    Some(v)
}

/// The engines and Python are not the app's code: the build takes them from the app that is running now.
pub const KEEP_FROM_APP: [&str; 3] = ["engine", "engine-cpu", "engine-jais"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BuildStep {
    /// copy a folder from the running app into app/desktop/src-tauri/
    Copy { from: String, to: String },
    /// run a fixed program in a folder (relative to the source)
    Run { what: String, cmd: Vec<String>, dir: String },
    /// run a Python script with the running app's own Python, started the one shared way (code_tool::py_cmd)
    Python { what: String, python: String, args: Vec<String>, dir: String },
}

/// The exact steps, in order. `app_dir` = the running app's folder; `node_modules` = app/desktop already has them.
pub fn build_steps(app_dir: &Path, node_modules: bool, windows: bool) -> Vec<BuildStep> {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let py = app_dir.join("python").join(if windows { "python.exe" } else { "bin/python3" });
    let npm = |args: &[&str]| { let mut v = if windows { s(&["cmd", "/C", "npm"]) } else { s(&["npm"]) }; v.extend(s(args)); v };
    let npx = |args: &[&str]| { let mut v = if windows { s(&["cmd", "/C", "npx"]) } else { s(&["npx"]) }; v.extend(s(args)); v };
    let mut out: Vec<BuildStep> = KEEP_FROM_APP.iter().map(|d| BuildStep::Copy { from: app_dir.join(d).to_string_lossy().to_string(), to: format!("app/desktop/src-tauri/{d}") }).collect();
    out.push(BuildStep::Python { what: "Python and the helpers".into(), python: py.to_string_lossy().to_string(), args: s(&["scripts/pack_python_windows.py", "--out", "app/desktop/src-tauri"]), dir: ".".into() });
    if !node_modules { out.push(BuildStep::Run { what: "the screen's parts".into(), cmd: npm(&["ci"]), dir: "app/desktop".into() }); }
    out.push(BuildStep::Run { what: "the new app".into(), cmd: npx(&["tauri", "build"]), dir: "app/desktop".into() });
    out
}

/// The newest installer the build made: `Super App_<version>_x64-setup.exe` files, newest time first.
pub fn newest_installer(files: &[(String, u64)]) -> Option<String> {
    files.iter().filter(|(n, _)| { let l = n.to_lowercase(); l.ends_with("-setup.exe") && !l.contains("..") && !l.contains('/') && !l.contains('\\') })
        .max_by_key(|(_, t)| *t).map(|(n, _)| n.clone())
}

/// Only a GitHub address over https, with no user or key in it, may be cloned.
pub fn clone_url(u: &str) -> Result<String, &'static str> {
    let u = u.trim();
    let rest = u.strip_prefix("https://github.com/").ok_or("not_github_https")?;
    let rest = rest.trim_end_matches('/').trim_end_matches(".git");
    let parts: Vec<&str> = rest.split('/').collect();
    let ok = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) && p != "." && p != "..";
    if parts.len() != 2 || !parts.iter().all(|p| ok(p)) { return Err("not_a_repo"); }
    Ok(format!("https://github.com/{}/{}.git", parts[0], parts[1]))
}
