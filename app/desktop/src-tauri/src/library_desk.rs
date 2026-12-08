//! Libraries (Ali's OK 2026-12-07, LIB-U1–U12): Ali's books, each library kept apart, every answer cited by
//! book and page and checked by code. The reading, finding and checking is done by `app/sidecar/library/library.py`
//! (one SQLite file per library); this side keeps the list of libraries, decides which one a question uses, and
//! runs the helper. Books are only read: a book's file is never changed, moved or deleted (LIB-U10).
//!
//! Where things live:
//! - `<app data>/libraries/libraries.json`: the libraries (id, name, watch on/off);
//! - `<app data>/libraries/<id>/`: that library's own file (its books' text) and its page pictures;
//! - `Documents/Super App/Libraries/<name>/`: the folder Ali can drop books into, used only when he switches
//!   "Watch its folder" on (LIB-U9).
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use superapp_engine::agent::ToolSpec;

/// Reading a big book can take minutes; a search or a check is fast.
const ADD_WAIT: Duration = Duration::from_secs(60 * 60);
const WAIT: Duration = Duration::from_secs(120);
/// a 1,000-page scanned book at a few seconds a page
const OCR_WAIT: Duration = Duration::from_secs(12 * 60 * 60);
/// LIB-U4: a wrong citation goes back to the AI at most this many times.
pub const CITE_TRIES: usize = 3;
/// At most this many files from one folder (the helper refuses more than 500 books per library anyway).
pub const MAX_ADD: usize = 500;
const BOOK_ENDS: [&str; 4] = ["pdf", "docx", "txt", "md"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Library {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub watch: bool,
    #[serde(default)]
    pub created_ms: u64,
}

/// One library on the screen: its books and pages counted by the helper.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct LibView {
    pub id: String,
    pub name: String,
    pub watch: bool,
    pub books: u32,
    pub pages: u32,
    /// pages with no text (scanned pictures): read later with OCR (LIB-U8)
    pub picture_pages: u32,
    /// OCR-U1: scanned pages not read yet (picture pages already read never count again)
    #[serde(default)]
    pub unread_pages: u32,
    /// Documents/Super App/Libraries/<name>
    pub folder: String,
}

/// Which library a question uses, for "📚 Using Crane manuals · Change" (LIB-U1).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct LibUse {
    pub id: String,
    pub name: String,
    /// auto (the AI picked it) | chosen (Ali's 📚 button or Change)
    pub how: String,
}

/// One 📖 chip of an answer, checked by code (LIB-U2, U4, U5).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct CiteView {
    /// exactly as written in the answer: "[Mobile Crane Operating Manual, p. 42]"
    pub cite: String,
    pub book: Option<i64>,
    pub title: String,
    pub page: String,
    /// the sentence it closes (marked in gold on the page)
    pub mark: String,
    pub ok: bool,
    /// "" | no_book | no_page | quote_not_on_page | number_not_on_page
    pub problem: String,
}

/// The citations of one answer: which library, every chip, and how many times the AI was sent back (LIB-U4).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Citations {
    pub library: String,
    pub name: String,
    pub cites: Vec<CiteView>,
    /// rewrites the check asked for (0 = right the first time)
    pub tries: u32,
    /// "Everything each book says" (LIB-U6): books in the library and books that had nothing
    #[serde(default)]
    pub books: u32,
    #[serde(default)]
    pub nothing: u32,
    /// "" = checked; else why the check couldn't run (the screen says so in coral: never shown as "all right")
    #[serde(default)]
    pub error: String,
    /// OCR-U2: books of this library whose scanned pages aren't read yet (so they weren't searched)
    #[serde(default)]
    pub unread: Vec<UnreadBook>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct UnreadBook {
    pub book: i64,
    pub title: String,
    /// scanned pages not read yet
    pub pages: u32,
}

/// OCR-U1/U2: the books with scanned pages not read yet, from library.py's book list.
pub fn unread_of(list: &Value) -> Vec<UnreadBook> {
    list["books"].as_array().into_iter().flatten()
        .filter(|b| b["unread"].as_u64().unwrap_or(0) > 0)
        .map(|b| UnreadBook { book: b["book"].as_i64().unwrap_or(-1), title: b["title"].as_str().unwrap_or("").to_string(), pages: b["unread"].as_u64().unwrap_or(0) as u32 })
        .collect()
}

/// A page to show beside the answer (LIB-U3): the picture with gold boxes, or a Word / text section's words.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct PageView {
    pub book: i64,
    pub title: String,
    pub page: String,
    pub pages: u32,
    /// data:image/png;base64,… ("" for a Word or text book)
    pub picture: String,
    pub width: u32,
    pub height: u32,
    pub marks: Vec<[f64; 4]>,
    /// a Word or text book: the section's text and the marked letters [from, to)
    pub text: String,
    pub span: Vec<usize>,
    pub exact: bool,
    pub found: bool,
    /// the page's two readings disagree: shown with no mark (never a wrong place)
    pub unsure: bool,
}

/// A library's name: what Ali typed, tidied; it is also a folder's name, so the characters Windows refuses and
/// Windows' reserved names are not allowed. Unique, whatever the letter case.
pub fn clean_name(name: &str, taken: &[Library], except: Option<&str>) -> Result<String, String> {
    let n = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let n = n.trim_matches(|c: char| c == '.' || c.is_whitespace()).to_string();
    if n.is_empty() { return Err("empty".into()); }
    if n.chars().count() > 60 { return Err("too_long".into()); }
    if n.chars().any(|c| "\\/:*?\"<>|".contains(c) || c.is_control()) { return Err("bad_char".into()); }
    let up = n.to_uppercase();
    let base = up.split('.').next().unwrap_or("");
    if ["CON", "PRN", "AUX", "NUL"].contains(&base) || ((base.starts_with("COM") || base.starts_with("LPT")) && base.len() == 4 && base[3..].chars().all(|c| c.is_ascii_digit())) {
        return Err("reserved".into());
    }
    if taken.iter().any(|l| Some(l.id.as_str()) != except && l.name.to_lowercase() == n.to_lowercase()) { return Err("taken".into()); }
    Ok(n)
}

/// The library the AI named (LIB-U1): exactly, any letter case, or the only one whose name holds it
/// ("crane" → "Crane manuals"). None when nothing or more than one fits: the AI is told the names.
pub fn find_named<'a>(name: &str, libs: &'a [Library]) -> Option<&'a Library> {
    let w = name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let w = w.trim_start_matches("my ").trim_end_matches(" library").trim();
    if w.is_empty() { return None; }
    if let Some(l) = libs.iter().find(|l| l.name.to_lowercase() == w) { return Some(l); }
    let some: Vec<&Library> = libs.iter().filter(|l| { let n = l.name.to_lowercase(); n.contains(w) || w.contains(n.as_str()) }).collect();
    if some.len() == 1 { Some(some[0]) } else { None }
}

/// Book files among what Ali gave (files, and the files inside folders), at most `MAX_ADD`.
pub fn book_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = vec![];
    for p in paths {
        let list = if p.is_dir() { crate::attach::walk(p, MAX_ADD).0 } else { vec![p.clone()] };
        for f in list {
            let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            if BOOK_ENDS.contains(&ext.as_str()) && !out.contains(&f) && out.len() < MAX_ADD { out.push(f); }
        }
    }
    out
}

/// The helper's lines: progress lines first (sent to `on_line`), the answer last.
pub fn run_lines(cmd: Command, input: &str, wait: Duration, on_line: &mut dyn FnMut(&Value)) -> Result<Value, String> {
    run_lines_until(cmd, input, wait, &std::sync::atomic::AtomicBool::new(false), on_line)
}

/// The same; `stop` set (Ali pressed Stop) ends the helper at once: Err("stopped").
pub fn run_lines_until(mut cmd: Command, input: &str, wait: Duration, stop: &std::sync::atomic::AtomicBool, on_line: &mut dyn FnMut(&Value)) -> Result<Value, String> {
    let mut c = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("start: {e}"))?;
    c.stdin.take().ok_or("no stdin")?.write_all(input.as_bytes()).map_err(|e| format!("send: {e}"))?;
    let out = c.stdout.take().ok_or("no stdout")?;
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || for l in BufReader::new(out).lines().map_while(Result::ok) { if tx.send(l).is_err() { break; } });
    let t0 = Instant::now();
    let mut last = None;
    loop {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(l) => {
                let v: Value = serde_json::from_str(l.trim()).unwrap_or(Value::Null);
                if v.get("progress").is_some() { on_line(&v["progress"]); } else if !v.is_null() { last = Some(v); }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            Err(_) if stop.load(std::sync::atomic::Ordering::SeqCst) => { let _ = c.kill(); let _ = c.wait(); return Err("stopped".into()); }
            Err(_) if t0.elapsed() > wait => { let _ = c.kill(); let _ = c.wait(); return Err("slow".into()); }
            Err(_) => {}
        }
    }
    let _ = c.wait();
    last.ok_or_else(|| "no_answer".into())
}

/// library.py next to the app (or in the source folder while developing).
pub fn find_script(exe_dir: Option<PathBuf>) -> Option<PathBuf> {
    [
        std::env::var_os("SUPERAPP_LIBRARY").map(PathBuf::from),
        exe_dir.map(|d| d.join("sidecar").join("library").join("library.py")),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("library").join("library.py")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_file())
}

pub struct LibraryDesk {
    pub python: PathBuf,
    pub script: PathBuf,
    /// <app data>/libraries
    pub root: PathBuf,
    /// Documents/Super App/Libraries
    pub docs: PathBuf,
    /// one change to the list (or one book being added) at a time
    pub lock: Mutex<()>,
}

impl LibraryDesk {
    pub fn new(python: PathBuf, script: PathBuf, root: PathBuf, docs: PathBuf) -> Self { Self { python, script, root, docs, lock: Mutex::new(()) } }

    fn file(&self) -> PathBuf { self.root.join("libraries.json") }

    pub fn list(&self) -> Vec<Library> {
        std::fs::read_to_string(self.file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    fn save(&self, libs: &[Library]) -> Result<(), String> {
        std::fs::create_dir_all(&self.root).map_err(|_| "disk".to_string())?;
        let tmp = self.root.join("libraries.json.part");
        std::fs::write(&tmp, serde_json::to_string_pretty(libs).unwrap_or_default()).map_err(|_| "disk".to_string())?;
        std::fs::rename(&tmp, self.file()).map_err(|_| "disk".to_string())  // never half-written
    }

    pub fn get(&self, id: &str) -> Option<Library> { self.list().into_iter().find(|l| l.id == id) }

    fn dir(&self, l: &Library) -> PathBuf { self.root.join(&l.id) }

    /// Documents/Super App/Libraries/<name>: where Ali can drop books when "Watch its folder" is on.
    pub fn folder(&self, l: &Library) -> PathBuf { self.docs.join(&l.name) }

    /// LIB-U7: + New library (Ali names it).
    pub fn create(&self, name: &str, now: u64) -> Result<Library, String> {
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut libs = self.list();
        let name = clean_name(name, &libs, None)?;
        let mut n = libs.len() as u64;
        let id = loop { let id = format!("lib-{now}-{n}"); if !libs.iter().any(|l| l.id == id) { break id; } n += 1; };
        let l = Library { id, name, watch: false, created_ms: now };
        libs.push(l.clone());
        self.save(&libs)?;
        Ok(l)
    }

    /// LIB-U9: "Watch its folder" on or off (off at first). On makes the folder if it isn't there.
    pub fn set_watch(&self, id: &str, on: bool) -> Result<Library, String> {
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut libs = self.list();
        let l = libs.iter_mut().find(|l| l.id == id).ok_or("no_library")?;
        l.watch = on;
        let l = l.clone();
        if on { std::fs::create_dir_all(self.folder(&l)).map_err(|_| "disk".to_string())?; }
        self.save(&libs)?;
        Ok(l)
    }

    fn cmd(&self, l: &Library) -> Command {
        let mut c = crate::code_tool::py_cmd(&self.python);
        // py_cmd: UTF-8 pipes, and Python ignores the user's own folders and settings (nothing planted there can load)
        c.arg(&self.script).arg(self.dir(l));
        c
    }

    /// One helper call; a refusal comes back as Err("<why>").
    pub fn call(&self, l: &Library, spec: &Value) -> Result<Value, String> {
        self.call_lines(l, spec, WAIT, &mut |_| {})
    }

    fn call_lines(&self, l: &Library, spec: &Value, wait: Duration, on_line: &mut dyn FnMut(&Value)) -> Result<Value, String> {
        let r = run_lines(self.cmd(l), &spec.to_string(), wait, on_line)?;
        if r["ok"] == true { Ok(r) } else { Err(r["why"].as_str().unwrap_or("failed").to_string()) }
    }

    /// Lesson 69: the passages closest in meaning to `q` (for library.py to combine with its words), after bringing
    /// the library's fingerprints up to date within `budget`. None + the progress while some passages still have no
    /// fingerprint (the search is then by words alone).
    pub fn meaning_list(&self, l: &Library, q: &str, embed: &crate::library_meaning::EmbedFn, budget: Duration)
        -> Result<crate::library_meaning::Closest, String> {
        use crate::library_meaning as m;
        let r = self.call(l, &json!({ "op": "passage_keys" }))?;
        let keys: Vec<(i64, u32)> = r["keys"].as_array().into_iter().flatten()
            .filter_map(|k| Some((k.get(0)?.as_i64()?, k.get(1)?.as_u64()? as u32))).collect();
        let mut texts = |ids: &[i64]| -> Result<std::collections::HashMap<i64, String>, String> {
            let t = self.call(l, &json!({ "op": "passage_texts", "ids": ids }))?;
            Ok(t["texts"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.parse().ok()?, v.as_str()?.to_string()))).collect())
        };
        let path = self.dir(l).join("meaning.bin");
        let p = m::sync(&path, &keys, &mut texts, embed, budget)?;
        if !p.ready || p.total == 0 { return Ok((None, p)); }
        let qv = embed(&[m::as_query(q)])?.pop().ok_or("meaning: no fingerprint")?;
        Ok((Some(m::Store::load(&path).closest(&qv, m::TOP)), p))
    }

    pub fn view(&self, l: &Library) -> LibView {
        let books = self.call(l, &json!({ "op": "list" })).ok();
        let list = books.as_ref().and_then(|b| b["books"].as_array().cloned()).unwrap_or_default();
        LibView {
            id: l.id.clone(),
            name: l.name.clone(),
            watch: l.watch,
            books: list.len() as u32,
            pages: list.iter().map(|b| b["pages"].as_u64().unwrap_or(0) as u32).sum(),
            picture_pages: list.iter().map(|b| b["empty_pages"].as_u64().unwrap_or(0) as u32).sum(),
            unread_pages: list.iter().map(|b| b["unread"].as_u64().unwrap_or(0) as u32).sum(),
            folder: self.folder(l).to_string_lossy().to_string(),
        }
    }

    pub fn views(&self) -> Vec<LibView> { self.list().iter().map(|l| self.view(l)).collect() }

    /// LIB-U8: add books (files, and the book files inside folders); `on_line` hears every step.
    pub fn add(&self, id: &str, paths: &[PathBuf], on_line: &mut dyn FnMut(&Value)) -> Result<Value, String> {
        let l = self.get(id).ok_or("no_library")?;
        let files = book_files(paths);
        if files.is_empty() { return Err("no_books".into()); }
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let spec = json!({ "op": "add", "progress": true, "files": files.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>() });
        self.call_lines(&l, &spec, ADD_WAIT, on_line)
    }

    /// OCR-U6/U7: read one book's scanned pages with the OCR pack in `ocr_dir`; `on_line` hears {page, pages};
    /// `stop` (Pause) ends it at once. Each page is saved as soon as it is read, so Resume goes on from there.
    /// The book file must be the one that was added (same fingerprint), and it is only read.
    pub fn read_scanned(&self, id: &str, book: i64, ocr_dir: &Path, stop: &std::sync::atomic::AtomicBool, on_line: &mut dyn FnMut(&Value)) -> Result<Value, String> {
        let l = self.get(id).ok_or("no_library")?;
        let spec = json!({ "op": "ocr", "progress": true, "book": book, "ocr_dir": ocr_dir.to_string_lossy() });
        let r = run_lines_until(self.cmd(&l), &spec.to_string(), OCR_WAIT, stop, on_line)?;
        if r["ok"] == true { Ok(r) } else { Err(r["why"].as_str().unwrap_or("failed").to_string()) }
    }

    /// LIB-U10: the book leaves this library only; its file is never touched.
    pub fn remove(&self, id: &str, book: i64) -> Result<Value, String> {
        let l = self.get(id).ok_or("no_library")?;
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        self.call(&l, &json!({ "op": "remove", "book": book }))
    }

    /// LIB-U9: a watched folder's new books are added by themselves; books whose file was taken out are only
    /// listed (`gone`): they leave the library after Ali says yes.
    pub fn scan(&self, id: &str, on_line: &mut dyn FnMut(&Value)) -> Result<Value, String> {
        let l = self.get(id).ok_or("no_library")?;
        if !l.watch { return Ok(json!({ "new": [], "gone": [], "added": [] })); }
        let s = self.call(&l, &json!({ "op": "scan", "folder": self.folder(&l).to_string_lossy() }))?;
        let new: Vec<PathBuf> = s["new"].as_array().into_iter().flatten().filter_map(|p| p.as_str()).map(PathBuf::from).collect();
        let added = if new.is_empty() { json!({ "added": [] }) } else { self.add(id, &new, on_line)? };
        Ok(json!({ "gone": s["gone"], "added": added["added"], "refused": added["refused"] }))
    }

    /// LIB-U3: the cited page, its picture with the sentence marked in gold.
    pub fn page(&self, id: &str, book: i64, page: &str, mark: &str) -> Result<PageView, String> {
        let l = self.get(id).ok_or("no_library")?;
        let r = self.call(&l, &json!({ "op": "picture", "book": book, "page": page, "mark": mark, "inline": true }))?;
        let list = self.call(&l, &json!({ "op": "list" })).unwrap_or_default();
        let b = list["books"].as_array().into_iter().flatten().find(|b| b["book"].as_i64() == Some(book)).cloned().unwrap_or_default();
        let data = r["data"].as_str().unwrap_or("");
        Ok(PageView {
            book,
            title: b["title"].as_str().unwrap_or("").to_string(),
            page: page.to_string(),
            pages: b["pages"].as_u64().unwrap_or(0) as u32,
            picture: if data.starts_with("data:image/png;base64,") { data.to_string() } else { String::new() },
            width: r["width"].as_u64().unwrap_or(0) as u32,
            height: r["height"].as_u64().unwrap_or(0) as u32,
            marks: r["marks"].as_array().into_iter().flatten().filter_map(|m| {
                let v: Vec<f64> = m.as_array()?.iter().filter_map(|x| x.as_f64()).collect();
                (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
            }).collect(),
            text: r["text"].as_str().unwrap_or("").to_string(),
            span: r["span"].as_array().into_iter().flatten().filter_map(|x| x.as_u64().map(|v| v as usize)).collect(),
            exact: r["exact"] == true,
            found: r["found"] == true,
            unsure: r["unsure"] == true,
        })
    }

    pub fn books(&self, id: &str) -> Result<Value, String> {
        let l = self.get(id).ok_or("no_library")?;
        self.call(&l, &json!({ "op": "list" }))
    }

    /// LIB-U4: every citation of `answer` checked against the library's pages.
    pub fn check(&self, id: &str, answer: &str) -> Result<Vec<CiteView>, String> {
        let l = self.get(id).ok_or("no_library")?;
        let r = self.call(&l, &json!({ "op": "check", "answer": answer }))?;
        Ok(serde_json::from_value(r["cites"].clone()).unwrap_or_default())
    }
}

/// The chat's library tool (LIB-U1, U6): the AI searches the library that fits; Ali's 📚 choice wins.
pub fn spec(libs: &[LibView]) -> ToolSpec {
    let names: Vec<String> = libs.iter().map(|l| format!("\"{}\" ({} books)", l.name, l.books)).collect();
    ToolSpec {
        name: "library_search".into(),
        description: format!("Search the user's own book libraries (on this laptop) and get passages with their book and page. Libraries: {}. Use it whenever a question may be answered by these books. Answer ONLY from the passages, and end every fact with its citation exactly as given in \"cite\", e.g. [Mobile Crane Operating Manual, p. 42]. Quote word-for-word when you quote. If the passages don't say it, say the books don't say it. A passage with \"scanned\": true was read from a page picture: a number in it can be missing or misread, so after such a number add \"(read from a scanned page; check the page)\". With everything=true you get what EACH book says (and how many books have nothing): write a short part per book (the book's name in bold, its facts with their citations), then \"Together:\" in one or two sentences, and say how many other books had nothing.", if names.is_empty() { "none yet".into() } else { names.join(", ") }),
        parameters: json!({
            "type": "object",
            "properties": {
                "question": { "type": "string", "description": "what to look for, in the words the books may use (any language)" },
                "library": { "type": "string", "description": "the library's name, e.g. \"Crane manuals\"" },
                "everything": { "type": "boolean", "description": "true = what each book says (for \"everything the books say\")" }
            },
            "required": ["question"]
        }),
    }
}

/// What the AI reads back: passages with their "cite", never paths.
pub fn for_model(r: &Value, everything: bool, lib: &Library) -> Value {
    let p = |x: &Value| json!({ "cite": x["cite"], "text": x["passage"] });
    if everything {
        json!({
            "library": lib.name,
            "books": r["books"].as_array().into_iter().flatten().map(|b| json!({ "book": b["title"], "passages": b["results"].as_array().into_iter().flatten().map(p).collect::<Vec<_>>() })).collect::<Vec<_>>(),
            "books_in_library": r["books_in_library"], "books_with_nothing": r["books_with_nothing"],
        })
    } else {
        json!({ "library": lib.name, "passages": r["results"].as_array().into_iter().flatten().map(p).collect::<Vec<_>>() })
    }
}

/// LIB-U4: what the AI is told when citations are wrong (it writes the whole answer again).
pub fn check_message(bad: &[CiteView]) -> String {
    let lines: Vec<String> = bad.iter().map(|c| {
        let why = match c.problem.as_str() {
            "no_book" => "there is no book with this title in the library",
            "no_page" => "the book has no such page",
            "quote_not_on_page" => "the quoted words are not on that page",
            "number_not_on_page" => "a number in this sentence is not on that page",
            _ => "it could not be found on its page",
        };
        format!("- {} after \"{}\": {why}", c.cite, c.mark.chars().take(160).collect::<String>())
    }).collect();
    format!("The app checked your citations against the books before showing your answer. These are wrong:\n{}\nSearch again if you need to, then write your WHOLE answer again with every citation exactly as given in \"cite\" and each fact on its cited page (quote word-for-word). Drop a fact the books don't support. Reply in the user's language.", lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lib(id: &str, name: &str) -> Library { Library { id: id.into(), name: name.into(), ..Default::default() } }

    #[test]
    fn names() {
        let have = vec![lib("a", "Crane manuals")];
        assert_eq!(clean_name("  Fiqh   books. ", &have, None), Ok("Fiqh books".into()));
        assert_eq!(clean_name("crane MANUALS", &have, None), Err("taken".into()));
        assert_eq!(clean_name("Crane manuals", &have, Some("a")), Ok("Crane manuals".into()));  // renaming itself
        for (n, why) in [("", "empty"), ("   ", "empty"), ("a/b", "bad_char"), ("a:b", "bad_char"), ("CON", "reserved"), ("com1", "reserved"), ("Lpt9.txt", "reserved"), (&"x".repeat(61), "too_long")] {
            assert_eq!(clean_name(n, &have, None), Err(why.into()), "{n}");
        }
        assert_eq!(clean_name("كتب الفقه", &have, None), Ok("كتب الفقه".into()));
        assert_eq!(clean_name("Company", &have, None), Ok("Company".into()));  // only COM + one digit is reserved
    }

    #[test]
    fn named() {
        let libs = vec![lib("a", "Crane manuals"), lib("b", "History"), lib("c", "Crane rules")];
        assert_eq!(find_named("crane manuals", &libs).map(|l| l.id.as_str()), Some("a"));
        assert_eq!(find_named("my History library", &libs).map(|l| l.id.as_str()), Some("b"));
        assert_eq!(find_named("manuals", &libs).map(|l| l.id.as_str()), Some("a"));
        assert_eq!(find_named("crane", &libs), None);  // two fit: the AI is told the names
        assert_eq!(find_named("", &libs), None);
        assert_eq!(find_named("Fiqh", &libs), None);
    }

    #[test]
    fn telling_the_ai() {
        let m = check_message(&[CiteView { cite: "[Site Safety Rules 2024, p. 7]".into(), mark: "Keep 3 m from power lines.".into(), problem: "number_not_on_page".into(), ..Default::default() }]);
        assert!(m.contains("[Site Safety Rules 2024, p. 7] after \"Keep 3 m from power lines.\": a number in this sentence is not on that page"));
        let s = spec(&[LibView { name: "Crane manuals".into(), books: 18, ..Default::default() }]);
        assert!(s.description.contains("\"Crane manuals\" (18 books)"));
        assert!(s.description.contains("scanned page; check the page"), "the AI is told OCR numbers can be wrong");
        let r = json!({ "results": [{ "cite": "[A, p. 1]", "passage": "text", "path": "C:/secret" }] });
        assert_eq!(for_model(&r, false, &lib("a", "Crane manuals")).to_string(), r#"{"library":"Crane manuals","passages":[{"cite":"[A, p. 1]","text":"text"}]}"#);
    }
}
