//! Excel from the OneDrive folder on the laptop (Ali's OK2, 2026-12-09: X1–X5; page
//! `mockups/start_windows_combined.html` v2, OD1). No registration, no sign-in, no internet: the OneDrive app already
//! keeps the files on the laptop, so the AI reads them there like any file. This file is the one place that decides:
//! - where the folder is (X1): Ali's own choice if he made one, else Windows' OneDrive settings (the `OneDrive`,
//!   `OneDriveConsumer`, `OneDriveCommercial` variables), else a `OneDrive…` folder in his user folder;
//! - which files the AI may see: spreadsheets inside that folder only. A name that leaves the folder ("..", a full
//!   path, a link pointing outside, a hidden or Office temporary "~$" file) is refused;
//! - what the AI gets back (X2): every value with its file, sheet and cell, so every answer can say where it came
//!   from and the screen can open it. Read only: nothing in the folder is ever changed (X3).
//!
//! Reading uses `superapp_tools::sheets` (calamine, MIT): stored values only, macros never run.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Component, Path, PathBuf};
use superapp_engine::agent::{ToolOut, ToolSpec};
use superapp_tools::sheets::{self, col_name};

pub const KINDS: [&str; 7] = ["xlsx", "xlsm", "xls", "xlsb", "ods", "csv", "tsv"];
/// At most this many files are listed, and this deep (a huge OneDrive can't freeze the laptop).
pub const MAX_FILES: usize = 2_000;
pub const MAX_DEPTH: usize = 8;
/// What one read or find gives back to the AI.
pub const MAX_ROWS: usize = 300;
pub const MAX_COLS: usize = 30;
pub const MAX_HITS: usize = 20;
/// "find" opens at most this many files (newest first).
pub const FIND_FILES: usize = 200;

/// Where to look, in order (X1). `env` reads a Windows setting; tests give their own.
pub fn find_onedrive(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    for k in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Some(p) = env(k).map(PathBuf::from).filter(|p| p.is_dir()) { return Some(p); }
    }
    let home = env("USERPROFILE").or_else(|| env("HOME")).map(PathBuf::from)?;
    let mut found: Vec<PathBuf> = std::fs::read_dir(&home).ok()?.flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()) && e.file_name().to_string_lossy().starts_with("OneDrive"))
        .map(|e| e.path()).collect();
    found.sort();
    found.into_iter().next()
}

fn is_sheet(name: &str) -> bool {
    let low = name.to_lowercase();
    !name.starts_with('.') && !name.starts_with("~$") && low.rsplit_once('.').is_some_and(|(_, e)| KINDS.contains(&e))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry { pub file: String, pub size: u64, pub changed_ms: u64 }

/// The spreadsheets in the folder, newest first; `file` is the path inside the folder with "/" ("Prices/2026.xlsx").
/// Links (symlinks, junctions) are never followed, so the list can't leave the folder.
pub fn list(folder: &Path) -> Vec<Entry> {
    let mut out = vec![];
    let mut todo = vec![(folder.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = todo.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut items: Vec<_> = rd.flatten().collect();
        items.sort_by_key(|e| e.file_name());
        for e in items {
            let name = e.file_name().to_string_lossy().into_owned();
            let Ok(meta) = std::fs::symlink_metadata(e.path()) else { continue };
            if meta.file_type().is_symlink() || name.starts_with('.') { continue; }
            if meta.is_dir() {
                if depth + 1 < MAX_DEPTH { todo.push((e.path(), depth + 1)); }
            } else if meta.is_file() && is_sheet(&name) {
                let rel = e.path().strip_prefix(folder).map(|p| p.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")).unwrap_or(name);
                let changed_ms = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64);
                out.push(Entry { file: rel, size: meta.len(), changed_ms });
                if out.len() >= MAX_FILES { break; }
            }
        }
        if out.len() >= MAX_FILES { break; }
    }
    out.sort_by(|a, b| b.changed_ms.cmp(&a.changed_ms).then_with(|| a.file.cmp(&b.file)));
    out
}

/// A name the AI gave → the real file, only if it is a spreadsheet inside the folder. Errors are codes.
pub fn resolve(folder: &Path, name: &str) -> Result<PathBuf, &'static str> {
    let name = name.trim().replace('\\', "/");
    if name.is_empty() { return Err("no_file"); }
    let rel = Path::new(&name);
    if rel.is_absolute() || name.starts_with('/') || name.contains(':') { return Err("outside_folder"); }
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) { return Err("outside_folder"); }
    let file_name = rel.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    if !is_sheet(&file_name) { return Err("not_a_spreadsheet"); }
    if rel.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.')) { return Err("outside_folder"); }
    let path = folder.join(rel);
    // every step must be a real folder or file, never a link (a link could point anywhere)
    let mut cur = folder.to_path_buf();
    for c in rel.components() {
        cur.push(c);
        match std::fs::symlink_metadata(&cur) {
            Ok(m) if m.file_type().is_symlink() => return Err("outside_folder"),
            Ok(_) => {}
            Err(_) => return Err("not_found"),
        }
    }
    let real = std::fs::canonicalize(&path).map_err(|_| "not_found")?;
    let root = std::fs::canonicalize(folder).map_err(|_| "no_folder")?;
    if !real.starts_with(&root) || !real.is_file() { return Err("outside_folder"); }
    Ok(real)
}

fn text(v: &sheets::Value) -> String {
    match v {
        sheets::Value::Empty => String::new(),
        sheets::Value::Number(s) | sheets::Value::Text(s) | sheets::Value::Date(s) | sheets::Value::Error(s) => s.clone(),
        sheets::Value::Bool(b) => if *b { "TRUE".into() } else { "FALSE".into() },
    }
}

/// Where a value came from (X2): file (inside the folder), sheet, cell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Source { pub file: String, pub sheet: String, pub cell: String }

/// One sheet for the AI: its rows with each row's first cell reference, plus the other sheet names.
pub fn read(folder: &Path, file: &str, sheet: Option<&str>) -> Result<Value, String> {
    let path = resolve(folder, file).map_err(String::from)?;
    let names = sheets::sheet_names(&path).map_err(|e| format!("{e:?}"))?;
    let s = sheets::read_sheet(&path, sheet.filter(|s| !s.trim().is_empty())).map_err(|e| match e {
        sheets::SheetError::NoSuchSheet { asked, available } => format!("no sheet \"{asked}\"; the sheets are: {}", available.join(", ")),
        e => format!("{e:?}"),
    })?;
    let mut rows = vec![];
    for (r, row) in s.rows.iter().enumerate() {
        if row.iter().all(|v| matches!(v, sheets::Value::Empty)) { continue; }
        let cells: Vec<Value> = row.iter().take(MAX_COLS).enumerate().filter(|(_, v)| !matches!(v, sheets::Value::Empty))
            .map(|(c, v)| json!([format!("{}{}", col_name(c), r + 1), text(v)])).collect();
        rows.push(json!(cells));
        if rows.len() >= MAX_ROWS { break; }
    }
    Ok(json!({ "file": file.trim().replace('\\', "/"), "sheet": s.name, "sheets": names, "rows": rows, "cut": s.rows.len() > MAX_ROWS,
        "note": "each cell is [reference, value]; say the file, sheet and cell for every number you use" }))
}

/// Rows that hold the words or numbers asked, best first (most words found), across the newest files.
pub fn find(folder: &Path, query: &str) -> Value {
    use superapp_phonelink::offline::words;
    let mut want = words(query);
    want.sort(); want.dedup();
    if want.is_empty() { return json!({ "hits": [], "note": "nothing to look for" }); }
    let mut hits: Vec<(usize, Value)> = vec![];
    let files = list(folder);
    for e in files.iter().take(FIND_FILES) {
        let Ok(path) = resolve(folder, &e.file) else { continue };
        let Ok(names) = sheets::sheet_names(&path) else { continue };
        for name in names {
            let Ok(s) = sheets::read_sheet(&path, Some(&name)) else { continue };
            // the first filled row is the column titles: given with every hit (so the AI knows what each column is),
            // never a hit itself
            let head_row = s.rows.iter().position(|row| row.iter().any(|v| !matches!(v, sheets::Value::Empty)));
            let header: Vec<Value> = head_row.map(|h| s.rows[h].iter().take(MAX_COLS).enumerate().filter(|(_, v)| !matches!(v, sheets::Value::Empty))
                .map(|(c, v)| json!([format!("{}{}", col_name(c), h + 1), text(v)])).collect()).unwrap_or_default();
            for (r, row) in s.rows.iter().enumerate() {
                if Some(r) == head_row && s.rows.len() > 1 { continue; }
                let mut found = std::collections::BTreeSet::new();
                let mut cells = vec![];
                for (c, v) in row.iter().enumerate() {
                    let t = text(v);
                    if t.is_empty() { continue; }
                    let ws = words(&t);
                    let here: Vec<&String> = want.iter().filter(|w| ws.contains(w)).collect();
                    if !here.is_empty() { found.extend(here.into_iter().cloned()); cells.push(format!("{}{}", col_name(c), r + 1)); }
                }
                if found.is_empty() { continue; }
                let whole: Vec<Value> = row.iter().take(MAX_COLS).enumerate().filter(|(_, v)| !matches!(v, sheets::Value::Empty))
                    .map(|(c, v)| json!([format!("{}{}", col_name(c), r + 1), text(v)])).collect();
                hits.push((found.len(), json!({ "file": e.file, "sheet": s.name, "found_in": cells, "header": header, "row": whole })));
            }
        }
    }
    // most words found first; equal ones keep the newest file first (stable sort)
    hits.sort_by(|a, b| b.0.cmp(&a.0));
    let more = hits.len().saturating_sub(MAX_HITS);
    json!({ "hits": hits.into_iter().take(MAX_HITS).map(|h| h.1).collect::<Vec<_>>(), "more": more, "files_searched": files.len().min(FIND_FILES) })
}

pub fn spec(folder: &str) -> ToolSpec {
    ToolSpec {
        name: "excel_folder".into(),
        description: format!("Read Ali's Excel and CSV files in his OneDrive folder on this laptop ({folder}), read only. op=find looks for words or numbers in every sheet and gives the rows that hold them; op=list gives the files, newest first; op=read gives one sheet's cells. Every value comes as [cell, value]: in your answer say the file, sheet and cell of every number you use (e.g. \"Price list 2026.xlsx › Cranes › C7\"). Never guess a number that isn't there."),
        parameters: json!({
            "type": "object",
            "properties": {
                "op": { "type": "string", "enum": ["find", "list", "read"] },
                "query": { "type": "string", "description": "find: the words or numbers, e.g. \"LTM 1100 day rate\"" },
                "file": { "type": "string", "description": "read: the file as op=list or op=find wrote it, e.g. \"Prices/Price list 2026.xlsx\"" },
                "sheet": { "type": "string", "description": "read: the sheet (leave out for the first one)" }
            },
            "required": ["op"]
        }),
    }
}

/// The saved choice (X1: "Choose another folder…") and the folder in use.
pub struct ExcelFolder { file: Option<PathBuf>, chosen: std::sync::Mutex<Option<PathBuf>> }

#[derive(Serialize, Deserialize, Default)]
struct Saved { folder: Option<PathBuf> }

impl ExcelFolder {
    pub fn open(file: Option<PathBuf>) -> Self {
        let chosen = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice::<Saved>(&b).ok()).and_then(|s| s.folder);
        Self { file, chosen: std::sync::Mutex::new(chosen) }
    }
    /// The folder in use right now: Ali's choice if it still exists, else OneDrive's own folder.
    pub fn folder(&self) -> Option<PathBuf> {
        let chosen = self.chosen.lock().unwrap_or_else(|e| e.into_inner()).clone();
        chosen.filter(|p| p.is_dir()).or_else(|| find_onedrive(&|k| std::env::var(k).ok()))
    }
    pub fn choose(&self, p: Option<PathBuf>) -> Result<(), &'static str> {
        if let Some(d) = &p { if !d.is_dir() { return Err("not_a_folder"); } }
        *self.chosen.lock().unwrap_or_else(|e| e.into_inner()) = p.clone();
        if let Some(f) = &self.file {
            let _ = crate::phone_app::write_atomic(f, &serde_json::to_vec_pretty(&Saved { folder: p }).unwrap_or_default());
        }
        Ok(())
    }
}

/// What the chat's note shows (X2): what was asked, and every place a value came from, each with Open.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ExcelDetail { pub folder: String, pub op: String, pub sources: Vec<Source> }

/// Run one call. Returns what the AI gets and the note for the screen.
pub fn call(folder: Option<&Path>, args: &Value) -> (ToolOut, ExcelDetail) {
    let s = |k: &str| args.get(k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let op = s("op");
    let Some(folder) = folder else {
        return (ToolOut::err("no OneDrive folder was found on this laptop; tell Ali he can choose one in Settings → Connections → Excel and files on OneDrive"), ExcelDetail { op, ..Default::default() });
    };
    let mut d = ExcelDetail { folder: folder.display().to_string(), op: op.clone(), sources: vec![] };
    let out = match op.as_str() {
        "list" => {
            let l = list(folder);
            ToolOut::ok(json!({ "files": l.iter().take(200).map(|e| json!({ "file": e.file, "size": e.size })).collect::<Vec<_>>(), "more": l.len().saturating_sub(200) }))
        }
        "read" => match read(folder, &s("file"), Some(&s("sheet"))) {
            Ok(v) => {
                d.sources.push(Source { file: v["file"].as_str().unwrap_or("").into(), sheet: v["sheet"].as_str().unwrap_or("").into(), cell: String::new() });
                ToolOut::ok(v)
            }
            Err(e) => ToolOut::err(&e),
        },
        "find" => {
            let v = find(folder, &s("query"));
            for h in v["hits"].as_array().into_iter().flatten() {
                let first = h["found_in"].get(0).and_then(|c| c.as_str()).unwrap_or("");
                let src = Source { file: h["file"].as_str().unwrap_or("").into(), sheet: h["sheet"].as_str().unwrap_or("").into(), cell: first.into() };
                if !d.sources.contains(&src) { d.sources.push(src); }
            }
            ToolOut::ok(v)
        }
        _ => ToolOut::err("op must be find, list or read"),
    };
    (out, d)
}

/// The Excel card in Settings → Connections (X5): the folder in use, whether Ali chose it, and the newest files.
#[derive(Clone, Debug, Serialize)]
pub struct ExcelView { pub folder: Option<String>, pub chosen: bool, pub files: usize, pub newest: Vec<Entry> }

impl ExcelFolder {
    pub fn view(&self) -> ExcelView {
        let chosen = self.chosen.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|p| p.is_dir());
        match self.folder() {
            Some(f) => { let l = list(&f); ExcelView { folder: Some(f.display().to_string()), chosen, files: l.len(), newest: l.into_iter().take(3).collect() } }
            None => ExcelView { folder: None, chosen: false, files: 0, newest: vec![] },
        }
    }
}

#[tauri::command]
pub fn excel_view(x: tauri::State<'_, std::sync::Arc<ExcelFolder>>) -> ExcelView { x.view() }

/// "Choose another folder…" (Windows' folder picker) or `reset` = back to OneDrive's own folder.
#[tauri::command]
pub async fn excel_choose(app: tauri::AppHandle, reset: bool) -> Result<ExcelView, String> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;
    let x = app.state::<std::sync::Arc<ExcelFolder>>().inner().clone();
    if reset { x.choose(None).map_err(String::from)?; return Ok(x.view()); }
    let a = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || a.dialog().file().blocking_pick_folder()).await.map_err(|e| e.to_string())?;
    if let Some(p) = picked.and_then(|p| p.into_path().ok()) { x.choose(Some(p)).map_err(String::from)?; }
    Ok(x.view())
}

/// "Open" on a source line (X2): only a spreadsheet inside the folder.
#[tauri::command]
pub fn excel_open(x: tauri::State<'_, std::sync::Arc<ExcelFolder>>, file: String) -> Result<(), String> {
    let folder = x.folder().ok_or("no_folder")?;
    let p = resolve(&folder, &file).map_err(String::from)?;
    crate::file_tool::open_saved(&folder, &p.display().to_string(), false)
}
