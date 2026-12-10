//! The PDF screen (Ali's picks R5 W5 N5 E4 C3 C4): the screen asks, Rust checks, `sidecar/pdf/pdf_app.py` does the work.
//! The screen never gives a path: Ali picks files with Windows' own picker, each one gets a short id here, and every
//! request names that id. Where things are kept (notes store, Documents/Super App/PDF, the browser that prints, LibreOffice)
//! is set by Rust only; a request can only choose its op and that op's own few settings.
use crate::file_tool;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::Manager;

pub struct PdfDesk {
    pub python: PathBuf,
    pub script: PathBuf,
    /// Ali's notes and marks, by the file's SHA-256 (the app's data)
    pub store: PathBuf,
    /// Documents/Super App/PDF: every new copy goes here, never over a file
    pub out_dir: PathBuf,
    pub browser: Option<PathBuf>,
    /// <data>/tools, where LibreOffice is unpacked after Ali's OK (Word and Excel checks)
    pub tools: Option<PathBuf>,
    files: Mutex<HashMap<String, PathBuf>>,
}

/// Each op the screen may ask for, and the settings it may give (everything else is dropped).
pub const OPS: &[(&str, &[&str])] = &[
    ("open", &[]),
    ("info", &[]),
    ("render", &["page", "scale"]),
    ("thumbs", &["max"]),
    ("search", &["q"]),
    ("layout", &[]),
    ("load", &["sha"]),
    ("keep", &["sha", "data"]),
    ("save", &["fills", "record_page"]),
    ("compress", &[]),
    ("numbers", &["pattern"]),
    ("password", &["password"]),
    ("split", &["parts"]),
    ("pages", &["keep", "turn"]),
    ("to_word", &[]),
    ("to_excel", &[]),
    ("merge", &[]),
    ("images", &[]),
    ("notes_out", &[]),
    ("layout_pages", &["pages"]),
    // Sign documents (SD2 find the line, SD5 check PDFs, SD3 the signing record)
    ("sign_spot", &[]),
    ("sign_check", &[]),
    ("sign_record", &[]),
];

/// Ops that take several files (by id) instead of one.
const MANY: &[&str] = &["merge", "images", "sign_check"];
/// own_files.py reads its files from "files", not "path".
const AS_FILES: &[&str] = &["split", "pages", "merge", "images", "sign_check"];

pub fn find_script(exe_dir: Option<PathBuf>) -> Option<PathBuf> {
    [
        std::env::var_os("SUPERAPP_PDF").map(PathBuf::from),
        exe_dir.map(|d| d.join("sidecar").join("pdf").join("pdf_app.py")),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("pdf").join("pdf_app.py")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_file())
}

/// How long one op may take (Word: LibreOffice checks every page; save: pictures of every marked page).
pub fn wait_for(op: &str) -> Duration {
    match op {
        "to_word" | "to_excel" => Duration::from_secs(900),
        "sign_check" => Duration::from_secs(300),
        "save" | "compress" | "numbers" | "merge" | "split" | "pages" | "images" | "password" => Duration::from_secs(300),
        _ => Duration::from_secs(90),
    }
}

/// A SHA-256 written as 64 small hex letters (it names a notes file).
fn sha_ok(v: &Value) -> bool { v.as_str().is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))) }

/// The request for pdf_app.py: op, the files Rust holds, and only the settings this op allows.
pub fn build_spec(op: &str, files: &[PathBuf], args: &Value, desk: &PdfDesk) -> Result<Value, String> {
    let allowed = OPS.iter().find(|(o, _)| *o == op).map(|(_, a)| *a).ok_or("op")?;
    if files.is_empty() || (files.len() > 1 && !MANY.contains(&op)) || files.len() > 200 { return Err("files".into()); }
    let mut s = Map::new();
    if let Some(a) = args.as_object() {
        for k in allowed {
            if let Some(v) = a.get(*k) { s.insert((*k).to_string(), v.clone()); }
        }
    }
    if let Some(v) = s.get("sha") { if !sha_ok(v) { return Err("sha".into()); } }
    if let Some(v) = s.get("password") { if v.as_str().is_none_or(|p| p.is_empty() || p.chars().count() > 128) { return Err("password".into()); } }
    if let Some(v) = s.get("pages") { if v.as_array().is_none_or(|a| a.is_empty() || a.len() > 200 || !a.iter().all(|x| x.as_u64().is_some_and(|n| n < 100_000))) { return Err("pages".into()); } }
    if let Some(v) = s.get("record_page") { if !v.is_boolean() { return Err("record_page".into()); } }
    if let Some(v) = s.get("q") { if v.as_str().is_none_or(|q| q.chars().count() > 300) { return Err("q".into()); } }
    let p = |x: &Path| Value::String(x.to_string_lossy().to_string());
    s.insert("op".into(), json!(op));
    if AS_FILES.contains(&op) { s.insert("files".into(), Value::Array(files.iter().map(|f| p(f)).collect())); } else { s.insert("path".into(), p(&files[0])); }
    s.insert("store".into(), p(&desk.store));
    s.insert("out_dir".into(), p(&desk.out_dir));
    s.insert("browser".into(), desk.browser.as_deref().map(p).unwrap_or(json!("")));
    let office = desk.tools.as_deref().and_then(|t| crate::office::find(t).map(|(o, _)| o));
    s.insert("office".into(), office.as_deref().map(p).unwrap_or(Value::Null));
    if op == "to_word" && office.is_none() { return Err("office_missing".into()); }
    Ok(Value::Object(s))
}

impl PdfDesk {
    pub fn new(python: PathBuf, script: PathBuf, store: PathBuf, out_dir: PathBuf, browser: Option<PathBuf>, tools: Option<PathBuf>) -> Self {
        PdfDesk { python, script, store, out_dir, browser, tools, files: Mutex::new(HashMap::new()) }
    }

    /// A file Ali picked (or one the app made) gets a short id; the same file keeps its id.
    pub fn register(&self, p: &Path) -> String {
        let mut f = self.files.lock().unwrap();
        if let Some((id, _)) = f.iter().find(|(_, q)| q.as_path() == p) { return id.clone(); }
        let id = format!("f{}", f.len() + 1);
        f.insert(id.clone(), p.to_path_buf());
        id
    }

    pub fn path_of(&self, id: &str) -> Option<PathBuf> { self.files.lock().unwrap().get(id).cloned() }

    /// `{id, name, size}` for the screen (never the folder).
    pub fn view(&self, p: &Path) -> Value {
        json!({ "id": self.register(p), "name": p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                "size": std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) })
    }

    /// Every new file in the answer (a "path" inside Documents/Super App/PDF) gets an id next to it.
    pub fn tag_made(&self, v: &mut Value) {
        match v {
            Value::Object(m) => {
                // the real place (".." and links resolved) must be inside Documents/Super App/PDF
                let root = std::fs::canonicalize(&self.out_dir).ok();
                let made = m.get("path").and_then(Value::as_str).and_then(|p| std::fs::canonicalize(p).ok())
                    .filter(|p| root.as_ref().is_some_and(|r| p.starts_with(r)) && p.is_file());
                if let Some(p) = made { m.insert("id".into(), json!(self.register(&p))); }
                for (_, x) in m.iter_mut() { self.tag_made(x); }
            }
            Value::Array(a) => a.iter_mut().for_each(|x| self.tag_made(x)),
            _ => {}
        }
    }

    pub fn call(&self, op: &str, ids: &[String], args: &Value) -> Result<Value, String> {
        let files: Vec<PathBuf> = ids.iter().map(|i| self.path_of(i).ok_or_else(|| "unknown".to_string())).collect::<Result<_, _>>()?;
        if files.iter().any(|f| !f.is_file()) { return Err("not_found".into()); }
        let spec = build_spec(op, &files, args, self)?;
        let mut cmd = crate::code_tool::py_cmd(&self.python);
        cmd.arg(&self.script);
        let mut r = file_tool::run_json(cmd, &spec.to_string(), wait_for(op))?;
        self.tag_made(&mut r);
        Ok(r)
    }
}

fn desk(app: &tauri::AppHandle) -> Result<&PdfDesk, String> {
    app.try_state::<PdfDesk>().map(|d| d.inner()).ok_or_else(|| "no_helper".to_string())
}

/// Open… / Add files…: Windows' own picker (PDFs, or pictures for "Pictures → PDF").
#[tauri::command]
pub async fn pdf_pick(app: tauri::AppHandle, many: bool, pictures: bool) -> Result<Vec<Value>, String> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let d = desk(&app)?;
        let pick = app.dialog().file();
        let pick = if pictures { pick.add_filter("Pictures", &["png", "jpg", "jpeg"]) } else { pick.add_filter("PDF", &["pdf"]) };
        let got = if many { pick.blocking_pick_files().unwrap_or_default() } else { pick.blocking_pick_file().into_iter().collect() };
        Ok(got.into_iter().filter_map(|p| p.into_path().ok()).filter(|p| p.is_file()).map(|p| d.view(&p)).collect())
    }).await.map_err(|e| e.to_string())?
}

/// One request: `ids` are files picked before (one, or several for merge / pictures).
#[tauri::command]
pub async fn pdf_call(app: tauri::AppHandle, op: String, ids: Vec<String>, args: Value) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || desk(&app)?.call(&op, &ids, &args)).await.map_err(|e| e.to_string())?
}

/// "Open" / "Show in folder" for a file the app made (only inside Documents/Super App/PDF).
#[tauri::command]
pub async fn pdf_open_made(app: tauri::AppHandle, id: String, folder: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let d = desk(&app)?;
        let p = d.path_of(&id).ok_or("unknown")?;
        file_tool::open_saved(&d.out_dir, &p.to_string_lossy(), folder)
    }).await.map_err(|e| e.to_string())?
}

/// What goes to the library for "Also add my notes to a library…": only the op, the PDF's name, its SHA-256 and each
/// note's page, sentence and words (the library refuses anything else); at most 5,000 notes.
pub fn library_spec(out: &Value) -> Result<Value, String> {
    if out.get("ok") == Some(&json!(false)) { return Err(out["refused"].as_str().unwrap_or("failed").to_string()); }
    let source = out.get("source").filter(|v| sha_ok(v)).ok_or("source")?;
    let notes = out.get("notes").and_then(Value::as_array).ok_or("notes")?;
    if notes.is_empty() { return Err("no_notes".into()); }
    if notes.len() > 5000 { return Err("notes".into()); }
    let keep: Vec<Value> = notes.iter().map(|n| json!({ "page": n.get("page"), "sentence": n.get("sentence"), "text": n.get("text") })).collect();
    Ok(json!({ "op": "add_notes", "name": out.get("name").and_then(Value::as_str).unwrap_or("PDF"), "source": source, "notes": keep }))
}

/// Save → "Also add my notes to a library…" (asked first on the screen): the open PDF's kept notes go into library
/// `lib`, each with its sentence and page, so the chat can cite them. Adding again replaces that PDF's notes there.
#[tauri::command]
pub async fn pdf_notes_to_library(app: tauri::AppHandle, id: String, lib: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let out = desk(&app)?.call("notes_out", &[id], &json!({}))?;
        let libs = app.state::<crate::chat::ChatDesk>().library.clone().ok_or("no_helper")?;
        let l = libs.get(&lib).ok_or("no_library")?;
        libs.call(&l, &library_spec(&out)?)
    }).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d() -> PdfDesk {
        PdfDesk::new("python3".into(), "pdf_app.py".into(), "/data/pdf_notes".into(), "/docs/Super App/PDF".into(), None, None)
    }

    #[test]
    fn notes_to_library_pass_only_what_the_library_needs() {
        let sha = "a".repeat(64);
        let out = json!({ "name": "Operating manual", "source": sha, "notes": [{ "page": 187, "sentence": "Max load 18.6 t.", "text": "plan 14 t", "path": "C:/x" }] });
        let s = library_spec(&out).unwrap();
        assert_eq!(s["op"], "add_notes");
        assert_eq!(s["notes"][0], json!({ "page": 187, "sentence": "Max load 18.6 t.", "text": "plan 14 t" })); // no other field
        assert_eq!(library_spec(&json!({ "source": "../x", "notes": [] })), Err("source".into()));
        assert_eq!(library_spec(&json!({ "source": sha, "notes": [] })), Err("no_notes".into()));
        assert_eq!(library_spec(&json!({ "ok": false, "refused": "not_found" })), Err("not_found".into()));
        let many: Vec<Value> = (0..5001).map(|_| json!({ "page": 1, "sentence": "", "text": "x" })).collect();
        assert_eq!(library_spec(&json!({ "source": "a".repeat(64), "notes": many })), Err("notes".into()));
    }

    #[test]
    fn spec_keeps_only_allowed_settings() {
        let s = build_spec("render", &["/a/x.pdf".into()], &json!({"page": 2, "scale": 1.5, "path": "/etc/passwd", "out_dir": "/", "store": "/tmp"}), &d()).unwrap();
        assert_eq!(s["path"], "/a/x.pdf");
        assert_eq!(s["out_dir"], "/docs/Super App/PDF");
        assert_eq!(s["store"], "/data/pdf_notes");
        assert_eq!(s["page"], 2);
        assert_eq!(s.as_object().unwrap().len(), 8, "{s}");
    }

    #[test]
    fn unknown_op_and_wrong_file_counts_refused() {
        assert_eq!(build_spec("delete", &["/a.pdf".into()], &json!({}), &d()).unwrap_err(), "op");
        assert_eq!(build_spec("info", &[], &json!({}), &d()).unwrap_err(), "files");
        assert_eq!(build_spec("info", &["/a.pdf".into(), "/b.pdf".into()], &json!({}), &d()).unwrap_err(), "files");
        let m = build_spec("merge", &["/a.pdf".into(), "/b.pdf".into()], &json!({}), &d()).unwrap();
        assert_eq!(m["files"], json!(["/a.pdf", "/b.pdf"]));
        assert!(m.get("path").is_none());
    }

    #[test]
    fn sign_ops_allowed_and_checked() {
        let f = vec![PathBuf::from("/a/c.pdf")];
        for op in ["sign_spot", "sign_record"] {
            let s = build_spec(op, &f, &json!({"path": "/etc/passwd", "q": "x"}), &d()).unwrap();
            assert_eq!(s["path"], "/a/c.pdf");
            assert!(s.get("q").is_none());
            assert_eq!(build_spec(op, &["/a.pdf".into(), "/b.pdf".into()], &json!({}), &d()).unwrap_err(), "files");
        }
        let many: Vec<PathBuf> = (0..5).map(|i| PathBuf::from(format!("/a/{i}.pdf"))).collect();
        let s = build_spec("sign_check", &many, &json!({}), &d()).unwrap();
        assert_eq!(s["files"].as_array().unwrap().len(), 5);
        assert!(s.get("path").is_none());
        let s = build_spec("save", &f, &json!({"record_page": true, "fills": {}}), &d()).unwrap();
        assert_eq!(s["record_page"], true);
        assert_eq!(build_spec("save", &f, &json!({"record_page": "yes"}), &d()).unwrap_err(), "record_page");
        assert!(wait_for("sign_check") >= Duration::from_secs(300));
    }

    #[test]
    fn layout_pages_checked() {
        let f = vec![PathBuf::from("a.pdf")];
        let ok = build_spec("layout_pages", &f, &json!({ "pages": [4, 5, 6] }), &d()).unwrap();
        assert_eq!(ok["pages"], json!([4, 5, 6]));
        for bad in [json!([]), json!(["1"]), json!([-1]), json!("1-3"), json!((0..201).collect::<Vec<_>>())] {
            assert_eq!(build_spec("layout_pages", &f, &json!({ "pages": bad }), &d()), Err("pages".into()));
        }
    }

    #[test]
    fn sha_password_and_query_checked() {
        let f = ["/a.pdf".into()];
        assert_eq!(build_spec("load", &f, &json!({"sha": "../../x"}), &d()).unwrap_err(), "sha");
        assert!(build_spec("load", &f, &json!({"sha": "a".repeat(64)}), &d()).is_ok());
        assert_eq!(build_spec("password", &f, &json!({"password": ""}), &d()).unwrap_err(), "password");
        assert_eq!(build_spec("search", &f, &json!({"q": "x".repeat(301)}), &d()).unwrap_err(), "q");
        assert_eq!(build_spec("to_word", &f, &json!({}), &d()).unwrap_err(), "office_missing");
    }

    #[test]
    fn ids_stay_the_same_and_only_made_files_get_one() {
        let dir = std::env::temp_dir().join(format!("pdfdesk-{}", std::process::id()));
        let out = dir.join("PDF");
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(out.join("x (edited).pdf"), b"%PDF").unwrap();
        std::fs::write(dir.join("outside.pdf"), b"%PDF").unwrap();
        let k = PdfDesk::new("python3".into(), "s".into(), dir.join("n"), out.clone(), None, None);
        let a = k.register(&dir.join("outside.pdf"));
        assert_eq!(k.register(&dir.join("outside.pdf")), a);
        let mut r = json!({"path": out.join("x (edited).pdf"), "made": [{"path": dir.join("outside.pdf")}, {"path": out.join("gone.pdf")}, {"path": out.join("..").join("outside.pdf")}]});
        k.tag_made(&mut r);
        assert!(r["id"].is_string());
        assert!(r["made"][0].get("id").is_none(), "a file outside Documents/Super App/PDF is not offered");
        assert!(r["made"][1].get("id").is_none());
        assert!(r["made"][2].get("id").is_none(), "PDF/../outside.pdf is outside too");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Setup: the PDF screen: notes and marks in the app's data, new copies in Documents/Super App/PDF.
pub fn manage(app: &tauri::App, exe_dir: Option<PathBuf>, data: Option<&Path>, docs_dir: &Path) {
    if let Some(script) = find_script(exe_dir) {
        app.manage(PdfDesk::new(
            crate::code_tool::python(),
            script,
            data.map(|d| d.join("pdf_notes")).unwrap_or_else(|| PathBuf::from("pdf_notes")),
            docs_dir.join("PDF"),
            file_tool::find_browser(),
            data.map(|d| d.join("tools")),
        ));
    }
}

/// The type box's view of a given file: names and counts only, never paths.
pub(crate) fn screen_view(v: &crate::attach::AttachView) -> crate::attach::AttachView {
    crate::attach::AttachView { paths: vec![], root: String::new(), ..v.clone() }
}

/// PDF ✦ Ask: the PDF open on the PDF screen goes to the chat's given files (like 📎); the type box shows it at once.
#[tauri::command]
pub fn pdf_to_chat(app: tauri::AppHandle, id: String) -> Result<(), String> {
    use tauri::Emitter;
    let p = app.try_state::<PdfDesk>().ok_or("no_helper")?.path_of(&id).ok_or("unknown")?;
    let desk = app.state::<crate::attach::AttachDesk>();
    let (added, skipped) = desk.add(&[p]);
    let view = |v: Vec<crate::attach::AttachView>| v.iter().map(screen_view).collect::<Vec<_>>();
    let _ = app.emit("attach", json!({ "added": view(added), "skipped": skipped, "pending": view(desk.pending()) }));
    Ok(())
}
