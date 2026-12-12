//! Settings → Phone link (Ali's U1, U3, U4, OK 2026-12-08): the laptop side.
//! - `phone_view`: what the section shows (on/off, the QR + code while pairing, a phone asking, paired phones);
//! - `phone_on`: the one button "Turn on phone link" (and Turn off);
//! - `phone_pair` / `phone_cancel`: a new QR + code, or stop showing it;
//! - `phone_answer`: Allow or Refuse for the phone that asks;
//! - `phone_remove`: forget a paired phone (the screen asks first).
//!
//! Nothing connects without Allow. The laptop's key, the on switch and the paired phones are kept in the app's
//! data folder (`phone/`); nothing is sent anywhere until Ali turns the link on.
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use superapp_phonelink::link::{self, Host, Laptop, State};
use superapp_phonelink::pairing::{self, Devices, Device, EMOJIS};
use tauri::Manager;
use tokio::sync::{mpsc, oneshot};

/// A phone waiting for Allow.
struct Asking {
    name: String,
    id: String,
    emojis: [usize; 4],
    answer: Option<oneshot::Sender<bool>>,
}

pub struct PhoneDesk {
    dir: PathBuf,
    state: Arc<State>,
    laptop: tokio::sync::Mutex<Option<Laptop>>,
    asking: Arc<Mutex<Option<Asking>>>,
    /// set while the link starts, and the last start error (shown in one line)
    starting: Mutex<bool>,
    error: Mutex<Option<String>>,
    app: Option<tauri::AppHandle>,
}

struct AppHost {
    dir: PathBuf,
    asking: Arc<Mutex<Option<Asking>>>,
    /// the app (None in tests): the phone's questions are answered by its chat desk
    app: Option<tauri::AppHandle>,
}

/// How one question is answered: the real app runs the model; tests give a stand-in.
pub type Answer<'a> = &'a dyn Fn(&crate::chat::ChatDesk, &str, &mut dyn FnMut(crate::chat::ChatEvent));

/// One chat on the laptop and the phone, like Claude (Ali, 2026-12-08). The phone's questions are answered on
/// the laptop by a chat desk of their own, made from the same recipe as the window's: the same saved chats,
/// memory, libraries and settings. A chat started on one side is continued on the other.
/// Requests (JSON, "t"):
/// - `chats`: the chat list, newest first;
/// - `chat` {id}: one saved chat with its turns;
/// - `ask` {id, chat?, text, today?, clock?}: a question, continuing `chat` (or a new chat). Every step of the
///   answer goes back as {"ev": …}; the last part is {"done": true, "chat": id, "answer": …}. The same `id` sent
///   again (the phone lost the line) is never answered twice: the kept result goes back.
/// - `voice` {id, name, data}: a voice note (base64) → the laptop's Transcriber, like a dropped file; the answer is
///   {"voice": its Transcriber id}. Sent twice (lost line) → added once.
/// - `result` {voice}: how a voice note the phone sent is going; once written, its lines (times, coloured words).
///   Only voice notes the phone sent itself can be read this way.
/// - `sync` {libs?}: the offline copy (Ali's F5 / U5): every chat, and the libraries named in `libs`, each passage
///   with its search words; plus the names of all libraries, so the phone can offer them.

pub struct PhoneChat {
    recipe: Arc<dyn Fn() -> crate::chat::ChatDesk + Send + Sync>,
    /// one phone question at a time
    one: Mutex<()>,
    seen: Mutex<superapp_phonelink::queue::Seen>,
    /// where the taken ids are kept, so a restart never answers one twice (None in tests)
    seen_file: Option<PathBuf>,
    /// the Transcriber and the libraries (None: `voice`, `result` and `sync`'s libraries answer "not_yet")
    extras: Option<Arc<dyn PhoneExtras>>,
    /// where the phone's voice notes are kept (the Transcriber only reads them)
    inbox: Option<PathBuf>,
    /// the libraries Ali chose to keep on the phone (Settings → Phone link, U5): phone/offline.json
    keep_file: Option<PathBuf>,
    /// one photo or file at a time (the batch records are read and written whole)
    photos_one: Mutex<()>,
}

/// Settings → Phone link → "Kept on the phone" (U5): the chats, and each library with its tick and size.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct KeepView { pub chats: usize, pub chats_mb: f64, pub libs: Vec<KeepLib>, pub total_mb: f64 }
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct KeepLib { pub name: String, pub on: bool, pub books: usize, pub mb: Option<f64>, pub failed: bool }

/// Settings → Phone link → "Arrived from the phone" (U7, PF6): what the phone sent, newest first.
/// kind: "voice" | "photos" (one row per batch) | "file". `path`: the file or folder to open ("" for a voice note);
/// photos: `count` of `n` here, `note` what was done (report:…, library:Sites, saved:…, no_picture_model).
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct Arrived {
    pub id: String, pub name: String, pub state: String, pub added_ms: u64, pub seconds: f64,
    pub kind: String, pub path: String, pub count: u32, pub n: u32, pub note: String, pub bytes: u64,
}

/// What the phone link uses from the rest of the app besides chats. The app gives the real Transcriber and
/// libraries (`AppExtras`); tests give their own.
pub trait PhoneExtras: Send + Sync {
    /// a voice note file → the Transcriber's queue (from "phone"); its id
    fn add_voice(&self, path: &std::path::Path) -> Result<String, String>;
    fn voice(&self, id: &str) -> Option<crate::transcriber_desk::Item>;
    /// every recording in the Transcriber (the phone's are picked out by `from`)
    fn voices(&self) -> Vec<crate::transcriber_desk::Item>;
    fn library_names(&self) -> Vec<String>;
    /// one library's passages with their words; None = no library by that name
    fn library(&self, name: &str) -> Option<Result<Vec<superapp_phonelink::offline::Passage>, String>>;
    /// Documents/Super App (photos and files from the phone go to its Phone folder); None: `photo` and `file`
    /// answer "not_yet"
    fn docs(&self) -> Option<PathBuf> { None }
    /// photo_report.py (PF3)
    fn photo_report(&self, _spec: &serde_json::Value) -> Result<serde_json::Value, String> { Err("not_yet".into()) }
    /// the PDF → a library (PF4), made if missing; the old copy taken out first
    fn to_library(&self, _lib: &str, _pdf: &std::path::Path, _old: Option<i64>) -> Result<i64, String> { Err("not_yet".into()) }
    /// PF2: a picture model is installed
    fn picture_model(&self) -> bool { false }
    /// PQ2: the Attune cards for the phone (`attune_asks`) and Ali's answer (`attune_answer`); none in tests by default
    fn attune(&self, _body: &serde_json::Value) -> serde_json::Value { serde_json::json!({ "error": "not_yet" }) }
    /// LP1: Learn for the phone (`learn_due`) and Ali's practice answers (`learn_answer`); none in tests by default
    fn learn(&self, _body: &serde_json::Value) -> serde_json::Value { serde_json::json!({ "error": "not_yet" }) }
}

/// The photo arm's makers, from the extras.
struct ExtrasMakers<'a>(&'a dyn PhoneExtras);
impl crate::phone_inbox::Makers for ExtrasMakers<'_> {
    fn photo_report(&self, spec: &serde_json::Value) -> Result<serde_json::Value, String> { self.0.photo_report(spec) }
    fn to_library(&self, lib: &str, pdf: &std::path::Path, old: Option<i64>) -> Result<i64, String> { self.0.to_library(lib, pdf, old) }
    fn picture_model(&self) -> bool { self.0.picture_model() }
    fn to_transcriber(&self, path: &std::path::Path) -> Result<(), String> { self.0.add_voice(path).map(|_| ()) }
}

/// The biggest offline copy sent in one go: 1 MB under the link's frame limit (the rest is the message around it).
pub const SYNC_MAX: usize = superapp_phonelink::link::MAX_FRAME - 1024 * 1024;

/// A voice note's file name, made safe for the laptop's disk; None when it is not a recording the app can read.
pub fn voice_name(name: &str) -> Option<String> {
    let safe = crate::transcriber_desk::safe_file_name(name.rsplit(['/', '\\']).next().unwrap_or(""));
    let p = std::path::Path::new(&safe);
    let ext = p.extension()?.to_str()?.to_lowercase();
    let stem = p.file_stem()?.to_str()?.trim();
    if stem.is_empty() || !crate::transcriber_desk::SOUND_ENDS.contains(&ext.as_str()) { return None; }
    // Windows keeps some names for devices (CON, NUL, COM1…): such a file can't be written
    let device = crate::winname::is_device_name(stem);
    Some(if device { format!("_{safe}") } else { safe })
}

/// PF6: "Open" on something the phone sent. Nothing runs by itself: a file that could run a program (or be
/// opened as one) is only shown in its folder.
pub fn may_open(name: &str) -> bool {
    const RUNS: [&str; 34] = ["exe", "com", "bat", "cmd", "msi", "msp", "msix", "appx", "appxbundle", "ps1", "psm1", "vbs", "vbe", "js", "jse",
        "wsf", "wsh", "scr", "pif", "lnk", "url", "reg", "hta", "cpl", "jar", "msc", "inf", "dll", "sys", "application", "gadget", "scf", "settingcontent-ms", "iso"];
    let n = name.trim().trim_end_matches(['.', ' ']).to_lowercase();
    match n.rsplit_once('.') { Some((_, ext)) => !RUNS.contains(&ext.trim()), None => false }
}

/// What a library can take (PF6 "Add to library"): PDF, Word, text, Markdown.
pub fn is_book(name: &str) -> bool {
    matches!(name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).as_deref(), Some("pdf" | "docx" | "txt" | "md"))
}

/// The real Transcriber and libraries.
pub struct AppExtras { pub app: tauri::AppHandle }

impl PhoneExtras for AppExtras {
    /// PQ2 (Ali's OK 2026-12-10): the Attune money cards on Ali's own Super App phone app (this paired link). The
    /// phone shows them and answers Send / Not now; the rules stay on the laptop (attune_link.rs `answer` checks the
    /// sums again). Only the card's words and numbers go: never the receipt photo's place on the laptop.
    fn attune(&self, body: &serde_json::Value) -> serde_json::Value {
        use serde_json::json;
        let Some(desk) = self.app.try_state::<crate::attune_link::AttuneDesk>() else { return json!({ "error": "not_yet" }) };
        match body.get("t").and_then(|v| v.as_str()) {
            Some("attune_asks") => desk.with(|l| json!({ "on": l.rules.on, "asks": l.asks().into_iter()
                .map(|o| json!({ "id": o.msg.id, "kind": o.msg.kind, "made": o.msg.made, "body": o.msg.body })).collect::<Vec<_>>() })),
            _ => {
                let (Some(id), Some(yes)) = (body.get("id").and_then(|v| v.as_str()), body.get("yes").and_then(|v| v.as_bool())) else { return json!({ "error": "bad" }) };
                match desk.with(|l| l.answer(id, yes, false)) {
                    Ok(()) | Err("already_answered") => json!({ "done": id }),
                    Err(e) => json!({ "error": e }),
                }
            }
        }
    }
    /// LP1 (Ali's OK 2026-12-11): the morning card and Practice on the phone. The cards' words and the button times
    /// go; the answer comes back with the time Ali gave it and FSRS runs here (learn_app.py), the one place for dates.
    fn learn(&self, body: &serde_json::Value) -> serde_json::Value {
        use serde_json::json;
        let Some(desk) = self.app.try_state::<crate::learn_desk::LearnDesk>() else { return json!({ "error": "not_yet" }) };
        match body.get("t").and_then(|v| v.as_str()) {
            Some("learn_due") => desk.call(json!({ "cmd": "due_list" })).unwrap_or_else(|e| json!({ "error": e })),
            _ => {
                let (Some(id), Some(r), Some(at)) = (body.get("id").and_then(|v| v.as_i64()), body.get("rating").and_then(|v| v.as_str()), body.get("at").and_then(|v| v.as_u64())) else { return json!({ "error": "bad" }) };
                if !["again", "hard", "good", "easy"].contains(&r) { return json!({ "error": "bad_rating" }); }
                let when = chrono_like(at);
                desk.call(json!({ "cmd": "answer_phone", "id": id, "rating": r, "now": when })).unwrap_or_else(|e| json!({ "error": e }))
            }
        }
    }
    fn add_voice(&self, path: &std::path::Path) -> Result<String, String> {
        crate::transcriber_app::add_paths(&self.app, &[path.to_path_buf()], "phone").into_iter().next().map(|v| v.id).ok_or_else(|| "not_added".into())
    }
    fn voice(&self, id: &str) -> Option<crate::transcriber_desk::Item> { crate::transcriber_app::desk(&self.app).ok()?.get(id) }
    fn voices(&self) -> Vec<crate::transcriber_desk::Item> { crate::transcriber_app::desk(&self.app).map(|d| d.items()).unwrap_or_default() }
    fn library_names(&self) -> Vec<String> {
        crate::lib_desk_of(&self.app).map(|d| d.list().into_iter().map(|l| l.name).collect()).unwrap_or_default()
    }
    fn library(&self, name: &str) -> Option<Result<Vec<superapp_phonelink::offline::Passage>, String>> {
        let d = crate::lib_desk_of(&self.app).ok()?;
        offline_passages(&d, name)
    }
    fn docs(&self) -> Option<PathBuf> { self.app.path().document_dir().ok().map(|d| d.join("Super App")) }
    fn photo_report(&self, spec: &serde_json::Value) -> Result<serde_json::Value, String> {
        let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(std::path::Path::to_path_buf));
        let script = crate::file_tool::find_maker(exe_dir).map(|m| m.with_file_name("photo_report.py")).filter(|p| p.is_file()).ok_or("no_helper")?;
        let browser = crate::file_tool::find_browser().ok_or("pdf_engine")?;
        let mut cmd = crate::code_tool::py_cmd(crate::code_tool::python());
        cmd.arg(script).arg(format!("--browser={}", browser.to_string_lossy()));
        crate::file_tool::run_json(cmd, &spec.to_string(), std::time::Duration::from_secs(300))
    }
    fn to_library(&self, lib: &str, pdf: &std::path::Path, old: Option<i64>) -> Result<i64, String> {
        let d = crate::lib_desk_of(&self.app)?;
        let l = match d.list().into_iter().find(|l| l.name == lib) { Some(l) => l, None => d.create(lib, now_ms())? };
        // the report made again (the originals came): the old copy leaves the library (its file was replaced)
        if let Some(b) = old { let _ = d.remove(&l.id, b); }
        let r = d.add(&l.id, &[pdf.to_path_buf()], &mut |_| {})?;
        let book = ["added", "already"].iter().find_map(|k| r[*k].as_array().and_then(|a| a.first()).and_then(|b| b["book"].as_i64()))
            .ok_or_else(|| r["refused"][0]["why"].as_str().unwrap_or("not_added").to_string())?;
        // PF4: the photos' words are read by the scanned-pages reader when it is installed (busy: read later from Libraries)
        let _ = crate::ocr_app::ocr_read(self.app.clone(), l.id.clone(), vec![book]);
        Ok(book)
    }
}

/// One library's passages for the phone, by its name (library.py `offline`); None = no library by that name.
pub fn offline_passages(d: &crate::library_desk::LibraryDesk, name: &str) -> Option<Result<Vec<superapp_phonelink::offline::Passage>, String>> {
    let l = d.list().into_iter().find(|l| l.name == name)?;
    Some(d.call(&l, &serde_json::json!({ "op": "offline" }))
        .and_then(|v| serde_json::from_value(v["passages"].clone()).map_err(|e| e.to_string())))
}

impl PhoneChat {
    pub fn new(recipe: Arc<dyn Fn() -> crate::chat::ChatDesk + Send + Sync>, seen_file: Option<PathBuf>) -> Self {
        let seen = seen_file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        PhoneChat { recipe, one: Mutex::new(()), seen: Mutex::new(seen), seen_file, extras: None, inbox: None, keep_file: None, photos_one: Mutex::new(()) }
    }

    /// The Transcriber and libraries, and the folder the phone's voice notes are written to.
    pub fn with_extras(mut self, extras: Arc<dyn PhoneExtras>, inbox: PathBuf) -> Self {
        self.keep_file = inbox.parent().map(|p| p.join("offline.json"));
        self.extras = Some(extras);
        self.inbox = Some(inbox);
        self
    }

    /// The libraries Ali chose to keep on the phone (only ones that still exist).
    pub fn kept(&self) -> Vec<String> {
        let names = self.extras.as_ref().map(|x| x.library_names()).unwrap_or_default();
        let chosen: Vec<String> = self.keep_file.as_ref().and_then(|f| std::fs::read(f).ok())
            .and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        names.into_iter().filter(|n| chosen.contains(n)).collect()
    }

    /// Ali ticks or unticks a library (names that don't exist are left out).
    pub fn set_kept(&self, chosen: &[String]) -> Result<KeepView, String> {
        let names = self.extras.as_ref().map(|x| x.library_names()).unwrap_or_default();
        let keep: Vec<&String> = names.iter().filter(|n| chosen.contains(n)).collect();
        let f = self.keep_file.as_ref().ok_or("not_yet")?;
        if let Some(d) = f.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        write_atomic(f, serde_json::to_string(&keep).map_err(|e| e.to_string())?.as_bytes()).map_err(|e| e.to_string())?;
        Ok(self.keep_view())
    }

    fn saved_chats(&self) -> Vec<superapp_phonelink::offline::SavedChat> {
        use superapp_phonelink::offline::{SavedChat, Turn};
        let desk = (self.recipe)();
        let mut chats = vec![];
        if let Some(st) = desk.store() {
            for row in st.list() {
                let Ok(c) = st.load(&row.id) else { continue };
                let turns = c.turns.iter().flat_map(|t| [Turn { who: "user".into(), text: t.user.clone() }, Turn { who: "app".into(), text: t.answer.clone() }]).collect();
                chats.push(SavedChat { id: c.id, title: c.title, updated_ms: c.updated_ms, turns });
            }
        }
        chats
    }

    /// What the phone keeps, with sizes worked out from the real copy (the same bytes `sync` sends).
    pub fn keep_view(&self) -> KeepView {
        use superapp_phonelink::offline::{size_mb, Saved, SavedLib};
        let chats = self.saved_chats();
        let chats_mb = size_mb(&Saved { chats: chats.clone(), ..Default::default() });
        let kept = self.kept();
        let mut total = chats_mb;
        let libs = self.extras.as_ref().map(|x| x.library_names()).unwrap_or_default().into_iter().map(|name| {
            let on = kept.contains(&name);
            let got = if on { self.extras.as_ref().and_then(|x| x.library(&name)) } else { None };
            let (books, mb, failed) = match got {
                Some(Ok(passages)) => {
                    let mut b: Vec<&String> = passages.iter().map(|p| &p.book).collect();
                    b.sort(); b.dedup();
                    let mb = size_mb(&Saved { libs: vec![SavedLib { name: name.clone(), passages: passages.clone() }], ..Default::default() });
                    (b.len(), Some(mb), false)
                }
                Some(Err(_)) => (0, None, true),
                None => (0, None, false),
            };
            total += mb.unwrap_or(0.0);
            KeepLib { name, on, books, mb, failed }
        }).collect();
        KeepView { chats: chats.len(), chats_mb, libs, total_mb: (total * 10.0).round() / 10.0 }
    }

    /// The voice notes the phone sent, newest first (at most `max`).
    pub fn arrived(&self, max: usize) -> Vec<Arrived> {
        let mut v: Vec<Arrived> = self.extras.as_ref().map(|x| x.voices()).unwrap_or_default().into_iter().filter(|it| it.from == "phone")
            .map(|it| Arrived { id: it.id, name: it.name, state: it.state, added_ms: it.added_ms, seconds: it.seconds, kind: "voice".into(), ..Default::default() }).collect();
        if let Some(ib) = self.inbox_store() {
            v.extend(ib.batches().into_iter().map(|b| {
                let count = b.photos.len() as u32;
                let state = if count < b.n { "arriving" } else if b.photos.iter().all(|p| p.full) { "done" } else { "copies" };
                Arrived { id: b.batch, name: b.site, state: state.into(), added_ms: b.added_ms, kind: "photos".into(),
                    path: if b.pdf.is_empty() { b.photos.first().map(|p| p.path.clone()).unwrap_or(b.folder) } else { b.pdf }, count, n: b.n, note: b.note,
                    bytes: b.photos.iter().map(|p| p.bytes).sum(), ..Default::default() }
            }));
            v.extend(ib.files().into_iter().map(|f| Arrived { id: f.id, name: f.name, state: "done".into(), added_ms: f.added_ms,
                kind: "file".into(), path: f.path, count: 1, n: 1, bytes: f.bytes, ..Default::default() }));
        }
        v.sort_by(|a, b| b.added_ms.cmp(&a.added_ms).then(b.id.cmp(&a.id)));
        v.truncate(max);
        v
    }

    /// Take an id once (false: it was taken before; its kept answer, or "working", has been sent).
    fn take_once(&self, key: &str, out: &mut dyn FnMut(serde_json::Value)) -> bool {
        let mut seen = self.seen.lock().unwrap();
        if seen.take(key) { return true; }
        match seen.result(key).and_then(|r| serde_json::from_str::<serde_json::Value>(r).ok()) {
            Some(r) => out(r),
            None => out(serde_json::json!({ "error": "working" })),
        }
        false
    }
    fn release(&self, key: &str) { self.seen.lock().unwrap().ids.retain(|(x, _)| x != key); }
    fn finish(&self, key: &str, r: &serde_json::Value) {
        let mut seen = self.seen.lock().unwrap();
        seen.finish(key, &r.to_string());
        self.keep_seen(&seen);
    }

    fn voice(&self, body: &serde_json::Value, out: &mut dyn FnMut(serde_json::Value)) {
        use base64::Engine;
        use serde_json::json;
        let s = |k: &str| body.get(k).and_then(|v| v.as_str());
        let (Some(extras), Some(inbox)) = (&self.extras, &self.inbox) else { return out(json!({ "error": "not_yet" })) };
        let (Some(qid), Some(name), Some(data)) = (s("id"), s("name"), s("data")) else { return out(json!({ "error": "bad" })) };
        let key = format!("voice:{qid}");
        if !self.take_once(&key, out) { return; }
        let Some(name) = voice_name(name) else { self.release(&key); return out(json!({ "error": "not_sound" })) };
        let bytes = match base64::engine::general_purpose::STANDARD.decode(data.trim()) {
            Ok(b) if !b.is_empty() => b,
            _ => { self.release(&key); return out(json!({ "error": "bad" })) }
        };
        // a new file each time: never replaces one already there
        let mut path = inbox.join(&name);
        let mut k = 1;
        while path.exists() {
            let p = std::path::Path::new(&name);
            let stem = p.file_stem().and_then(|x| x.to_str()).unwrap_or("voice");
            let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("");
            path = inbox.join(format!("{stem} ({k}).{ext}"));
            k += 1;
        }
        let added = std::fs::create_dir_all(inbox).map_err(|e| e.to_string())
            .and_then(|_| write_atomic(&path, &bytes).map_err(|e| e.to_string()))
            .and_then(|_| extras.add_voice(&path));
        match added {
            Ok(tid) => {
                let r = json!({ "voice": tid, "state": "waiting" });
                self.finish(&key, &r);
                out(r);
            }
            Err(e) => { self.release(&key); out(json!({ "error": "not_added", "detail": e })) }
        }
    }

    /// The phone folder (batches.json, files.json) and Documents/Super App.
    fn inbox_store(&self) -> Option<crate::phone_inbox::Inbox> {
        let state = self.inbox.as_ref()?.parent()?.to_path_buf();
        Some(crate::phone_inbox::Inbox { state, docs: self.extras.as_ref()?.docs()? })
    }

    /// `photo` and `file` (PF1–PF9): see phone_inbox.rs.
    fn photo_or_file(&self, body: &serde_json::Value, out: &mut dyn FnMut(serde_json::Value)) {
        use base64::Engine;
        use serde_json::json;
        let s = |k: &str| body.get(k).and_then(|v| v.as_str());
        let (Some(extras), Some(ib)) = (&self.extras, self.inbox_store()) else { return out(json!({ "error": "not_yet" })) };
        let (Some(t), Some(qid), Some(data)) = (s("t"), s("id"), s("data")) else { return out(json!({ "error": "bad" })) };
        let small = t == "photo" && body.get("small").and_then(|v| v.as_bool()).unwrap_or(false);
        let key = format!("{t}:{qid}:{small}");
        if !self.take_once(&key, out) { return; }
        // a too-big file is refused before it is decoded
        if data.len() > crate::phone_inbox::MAX_FILE.div_ceil(3) * 4 + 4 { self.release(&key); return out(json!({ "error": "too_big" })) }
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data.trim()) else { self.release(&key); return out(json!({ "error": "bad" })) };
        let _one = self.photos_one.lock().unwrap_or_else(|e| e.into_inner());
        let r = if t == "photo" {
            ib.photo(body, &bytes, &ExtrasMakers(extras.as_ref()), now_ms())
        } else {
            ib.file(qid, s("name").unwrap_or(""), &bytes, s("dest").unwrap_or("save"), &ExtrasMakers(extras.as_ref()), now_ms())
        };
        match r {
            Ok(r) => { self.finish(&key, &r); out(r) }
            Err(e) => {
                self.release(&key);
                // refused for good (the phone stops trying) or not saved this time (it tries again)
                out(json!({ "error": e }))
            }
        }
    }

    fn result(&self, body: &serde_json::Value, out: &mut dyn FnMut(serde_json::Value)) {
        use serde_json::json;
        let Some(extras) = &self.extras else { return out(json!({ "error": "not_yet" })) };
        let Some(id) = body.get("voice").and_then(|v| v.as_str()) else { return out(json!({ "error": "bad" })) };
        match extras.voice(id).filter(|it| it.from == "phone") {
            Some(it) => {
                let done = it.state == "done";
                out(json!({ "result": {
                    "voice": it.id, "name": it.name, "state": it.state, "error": it.error, "seconds": it.seconds,
                    "done_s": it.done_s, "cut_short": it.cut_short, "names": it.names,
                    "lines": if done { json!(it.lines) } else { json!([]) },
                }}))
            }
            None => out(json!({ "error": "not_found" })),
        }
    }

    fn sync(&self, body: &serde_json::Value, out: &mut dyn FnMut(serde_json::Value)) {
        use serde_json::json;
        use superapp_phonelink::offline::{SavedLib, Saved};
        let chats = self.saved_chats();
        let names = self.extras.as_ref().map(|x| x.library_names()).unwrap_or_default();
        // the phone may name libraries; otherwise the ones Ali ticked in Settings → Phone link (U5)
        let want: Vec<String> = match body.get("libs").and_then(|v| v.as_array()) {
            Some(a) => a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
            None => self.kept(),
        };
        let (mut libs, mut missing, mut failed) = (vec![], vec![], vec![]);
        for n in want.iter().fold(Vec::<&String>::new(), |mut a, n| { if !a.contains(&n) { a.push(n) } a }) {
            match self.extras.as_ref().and_then(|x| x.library(n)) {
                Some(Ok(passages)) => libs.push(SavedLib { name: n.clone(), passages }),
                Some(Err(_)) => failed.push(n.clone()),
                None => missing.push(n.clone()),
            }
        }
        let saved = Saved { updated_ms: now_ms(), chats, libs };
        let r = json!({ "saved": saved, "libraries": names, "missing": missing, "failed": failed, "mb": superapp_phonelink::offline::size_mb(&saved) });
        if serde_json::to_vec(&r).map(|v| v.len()).unwrap_or(usize::MAX) > SYNC_MAX {
            return out(json!({ "error": "too_big", "mb": superapp_phonelink::offline::size_mb(&saved), "max_mb": SYNC_MAX / 1_000_000 }));
        }
        out(r)
    }

    fn keep_seen(&self, seen: &superapp_phonelink::queue::Seen) {
        if let (Some(f), Ok(t)) = (&self.seen_file, serde_json::to_string(seen)) { let _ = write_atomic(f, t.as_bytes()); }
    }

    /// Answer one request. Returns the chat a question changed (the laptop's screen is told).
    pub fn request(&self, body: &serde_json::Value, answer: Answer, out: &mut dyn FnMut(serde_json::Value)) -> Option<String> {
        use serde_json::json;
        let s = |k: &str| body.get(k).and_then(|v| v.as_str()).map(str::to_string);
        match s("t").as_deref() {
            Some("chats") => {
                let desk = (self.recipe)();
                out(json!({ "chats": desk.store().map(|st| st.list()).unwrap_or_default() }));
                None
            }
            Some("chat") => {
                let desk = (self.recipe)();
                match (s("id"), desk.store()) {
                    (Some(id), Some(st)) => match st.load(&id) {
                        Ok(c) => out(json!({ "chat": c })),
                        Err(_) => out(json!({ "error": "not_found" })),
                    },
                    _ => out(json!({ "error": "not_found" })),
                }
                None
            }
            Some("ask") => {
                let (Some(qid), Some(text)) = (s("id"), s("text")) else { out(json!({ "error": "bad" })); return None };
                {
                    let mut seen = self.seen.lock().unwrap();
                    if !seen.take(&qid) {
                        match seen.result(&qid).and_then(|r| serde_json::from_str::<serde_json::Value>(r).ok()) {
                            Some(mut r) => { crate::phone_inbox::with_files(&mut r, SYNC_MAX); out(r) }
                            None => out(json!({ "error": "working" })),
                        }
                        return None;
                    }
                }
                let _one = self.one.lock().unwrap_or_else(|e| e.into_inner());
                let desk = (self.recipe)();
                // PA3: a step that needs Ali's OK waits (Yes / No on the phone or the laptop) instead of blocking here
                desk.tools.defer.store(true, std::sync::atomic::Ordering::SeqCst);
                if let Some(c) = s("chat") {
                    if desk.open(&c).is_err() {
                        self.seen.lock().unwrap().ids.retain(|(x, _)| x != &qid);
                        out(json!({ "error": "not_found" }));
                        return None;
                    }
                }
                desk.set_today(s("today"));
                desk.set_clock(s("clock"));
                let mut done = false;
                answer(&desk, &text, &mut |e| {
                    done |= matches!(e, crate::chat::ChatEvent::Done { .. });
                    out(json!({ "ev": e }));
                });
                let chat = desk.current_id();
                let kept = chat.as_ref().and_then(|c| desk.store()?.load(c).ok()).and_then(|c| c.turns.last().cloned());
                if !done || chat.is_none() {
                    // not answered (the engine was busy or not ready): the same id may be asked again
                    self.seen.lock().unwrap().ids.retain(|(x, _)| x != &qid);
                    return None;
                }
                // B4: the files this answer made go back with it (kept here as paths; read when sent, also again)
                let paths = kept.as_ref().map(crate::phone_inbox::made_paths).unwrap_or_default();
                let mut r = json!({ "done": true, "chat": chat, "answer": kept.map(|t| t.answer).unwrap_or_default() });
                if !paths.is_empty() { r["file_paths"] = json!(paths); }
                let mut seen = self.seen.lock().unwrap();
                seen.finish(&qid, &r.to_string());
                self.keep_seen(&seen);
                drop(seen);
                crate::phone_inbox::with_files(&mut r, SYNC_MAX);
                out(r);
                chat
            }
            Some("voice") => { self.voice(body, out); None }
            Some("result") => { self.result(body, out); None }
            Some("sync") => { self.sync(body, out); None }
            Some("photo") | Some("file") => { self.photo_or_file(body, out); None }
            // PA3: the steps waiting for Ali's Yes, and his answer from the phone (one press = that one step, once)
            Some("actions") => {
                let desk = (self.recipe)();
                out(json!({ "actions": desk.tools.pending.as_ref().map(|p| p.waiting()).unwrap_or_default() }));
                None
            }
            // DU-U1 on the phone: what needs Ali, and his button (do · later · stop) — the same as on the laptop
            Some("duet") => {
                out(match crate::duet_desk::DESK.get() {
                    Some(d) if d.duet.state().on => json!({ "duet": d.duet.needs_you() }),
                    Some(_) => json!({ "duet": [], "off": true }),
                    None => json!({ "error": "not_yet" }),
                });
                None
            }
            Some("duet_answer") => {
                let (Some(id), Some(act)) = (s("id"), s("act")) else { out(json!({ "error": "bad" })); return None };
                if !["do", "later", "stop"].contains(&act.as_str()) { out(json!({ "error": "bad" })); return None; }
                let desk = (self.recipe)();
                out(match crate::duet_desk::DESK.get() {
                    None => json!({ "error": "not_yet" }),
                    Some(d) => match d.answer(&id, &act, desk.tools.pending.as_deref(), crate::duet_desk::now_ms()) {
                        Ok(r) => json!({ "done": id, "result": r }),
                        Err(e) if e == "not_found" => json!({ "error": "no_item" }),
                        Err(e) => json!({ "error": e }),
                    },
                });
                None
            }
            Some("action_answer") => {
                let (Some(id), Some(yes)) = (s("id"), body.get("yes").and_then(|v| v.as_bool())) else { out(json!({ "error": "bad" })); return None };
                let desk = (self.recipe)();
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
                out(match desk.tools.pending.as_ref() {
                    None => json!({ "error": "not_yet" }),
                    Some(p) => match p.answer(&id, yes, "phone", &mut |a| desk.tools.run_pending(a, now)) {
                        Ok(a) => json!({ "done": id, "state": a.state, "result": a.result }),
                        Err(e) => json!({ "error": e }),
                    },
                });
                None
            }
            Some("learn_due") | Some("learn_answer") => { out(self.extras.as_ref().map(|x| x.learn(body)).unwrap_or_else(|| json!({ "error": "not_yet" }))); None }
            Some("attune_asks") | Some("attune_answer") => { out(self.extras.as_ref().map(|x| x.attune(body)).unwrap_or_else(|| json!({ "error": "not_yet" }))); None }
            _ => { out(json!({ "error": "not_yet" })); None }
        }
    }
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

impl Host for AppHost {
    fn ask_allow(&self, phone_name: &str, phone_id: &str, emojis: [usize; 4], answer: oneshot::Sender<bool>) {
        // a newer phone asking replaces an older question (the older one is refused)
        let mut g = self.asking.lock().unwrap();
        if let Some(mut old) = g.take() { if let Some(a) = old.answer.take() { let _ = a.send(false); } }
        *g = Some(Asking { name: phone_name.into(), id: phone_id.into(), emojis, answer: Some(answer) });
    }
    fn save_devices(&self, devices: &Devices) {
        let _ = write_atomic(&self.dir.join("devices.json"), devices.to_json().as_bytes());
    }
    fn handle(&self, _phone_id: &str, body: serde_json::Value, parts: mpsc::UnboundedSender<serde_json::Value>) {
        if body.get("t").and_then(|t| t.as_str()) == Some("ping") {
            let _ = parts.send(serde_json::json!({ "pong": laptop_name() }));
            return;
        }
        let Some(app) = &self.app else { let _ = parts.send(serde_json::json!({ "error": "not_yet" })); return };
        let Some(phone) = app.try_state::<PhoneChat>() else { let _ = parts.send(serde_json::json!({ "error": "not_yet" })); return };
        let answer = |desk: &crate::chat::ChatDesk, text: &str, emit: &mut dyn FnMut(crate::chat::ChatEvent)| {
            // the strength test has the engine: say so, like the window does
            if app.try_state::<crate::StrengthDesk>().is_some_and(|s| s.store.progress.lock().unwrap().is_some()) {
                return emit(crate::chat::ChatEvent::Error { code: "busy_test".into(), detail: String::new() });
            }
            let (host, models) = (app.state::<crate::EngineHost>(), app.state::<crate::ModelsDesk>());
            desk.send_with(&host, &models, text, false, None, None, emit);
        };
        let changed = phone.request(&body, &answer, &mut |v| { let _ = parts.send(v); });
        if let Some(id) = changed {
            // the laptop's screen shows the phone's turn too (its chat list, and the chat if it is open)
            use tauri::Emitter;
            let _ = app.emit("chats_changed", serde_json::json!({ "id": id, "from": "phone" }));
        }
    }
    fn now_ms(&self) -> u64 { now_ms() }
    /// AT-U2: Attune's own channel on this paired phone → the Attune link's rules (attune_link.rs)
    fn handle_attune(&self, _phone_id: &str, body: serde_json::Value) -> serde_json::Value {
        match self.app.as_ref().and_then(|a| a.try_state::<crate::attune_link::AttuneDesk>()) {
            Some(d) => {
                let out = d.with(|l| l.handle_at(&body, now_ms()));
                // a new question for the laptop's model: wake the answerer (it answers when the engine is idle)
                if out.get("answer").is_some() && out["again"] == false {
                    if let Some(b) = self.app.as_ref().and_then(|a| a.try_state::<crate::attune_link::AnswerBell>()) { b.0.ring(); }
                }
                out
            }
            None => serde_json::json!({ "refused": "attune_off" }),
        }
    }
}

fn laptop_name() -> String {
    std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_else(|_| "Laptop".into())
}

/// Write to a side file, then rename over the real one: a crash never leaves half a file.
pub(crate) fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = path.parent() { std::fs::create_dir_all(d)?; }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct EmojiView { pub e: String, pub name: String }

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct PairView {
    pub qr_svg: String,
    /// "482 913"
    pub code: String,
    /// seconds before the code changes
    pub code_left: u64,
    /// seconds before the QR stops working
    pub left: u64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct AskView { pub name: String, pub id: String, pub emojis: Vec<EmojiView> }

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct PhoneView {
    pub on: bool,
    pub starting: bool,
    pub ready: bool,
    pub error: Option<String>,
    pub pair: Option<PairView>,
    pub asking: Option<AskView>,
    pub devices: Vec<Device>,
}

impl PhoneDesk {
    pub fn new(dir: PathBuf) -> PhoneDesk {
        let devices = std::fs::read_to_string(dir.join("devices.json")).map(|s| Devices::from_json(&s)).unwrap_or_default();
        PhoneDesk {
            state: Arc::new(State { invite: Mutex::new(None), devices: Mutex::new(devices), laptop_name: laptop_name() }),
            dir,
            laptop: tokio::sync::Mutex::new(None),
            asking: Arc::new(Mutex::new(None)),
            starting: Mutex::new(false),
            error: Mutex::new(None),
            app: None,
        }
    }
    fn on_file(&self) -> PathBuf { self.dir.join("on.txt") }
    pub fn wants_on(&self) -> bool { std::fs::read_to_string(self.on_file()).map(|s| s.trim() == "on").unwrap_or(false) }

    /// The laptop's own secret key: made once, kept in the app's data folder (never in the repository).
    fn key(&self) -> Result<[u8; 32], String> {
        let p = self.dir.join("laptop.key");
        if let Ok(b) = std::fs::read(&p) {
            if let Ok(k) = <[u8; 32]>::try_from(b.as_slice()) { return Ok(k); }
        }
        let k = pairing::random32();
        write_atomic(&p, &k).map_err(|e| e.to_string())?;
        Ok(k)
    }

    pub async fn start(&self) -> Result<(), String> {
        let mut g = self.laptop.lock().await;
        if g.is_some() { return Ok(()); }
        *self.starting.lock().unwrap() = true;
        let r = async {
            let ep = link::laptop_endpoint(self.key()?).await?;
            let host = Arc::new(AppHost { dir: self.dir.clone(), asking: self.asking.clone(), app: self.app.clone() });
            Ok::<Laptop, String>(Laptop::start(ep, self.state.clone(), host))
        }.await;
        *self.starting.lock().unwrap() = false;
        match r {
            Ok(l) => { *g = Some(l); *self.error.lock().unwrap() = None; Ok(()) }
            Err(e) => { *self.error.lock().unwrap() = Some(e.clone()); Err(e) }
        }
    }

    pub async fn stop(&self) {
        if let Some(l) = self.laptop.lock().await.take() { l.stop().await; }
        *self.state.invite.lock().unwrap() = None;
        if let Some(mut a) = self.asking.lock().unwrap().take() { if let Some(t) = a.answer.take() { let _ = t.send(false); } }
    }

    pub async fn view(&self) -> PhoneView {
        let now = now_ms();
        let ready = self.laptop.lock().await.is_some();
        let pair = {
            let g = self.state.invite.lock().unwrap();
            g.as_ref().filter(|i| i.left_ms(now) > 0).map(|i| PairView {
                qr_svg: qr_svg(&i.qr_text()),
                code: i.code_shown(now),
                code_left: i.code_left_s(now),
                left: i.left_ms(now).div_ceil(1000),
            })
        };
        let asking = self.asking.lock().unwrap().as_ref().map(|a| AskView {
            name: a.name.clone(),
            id: a.id.clone(),
            emojis: a.emojis.iter().map(|&i| EmojiView { e: EMOJIS[i].0.into(), name: EMOJIS[i].1.into() }).collect(),
        });
        PhoneView {
            on: self.wants_on(),
            starting: *self.starting.lock().unwrap(),
            ready,
            error: self.error.lock().unwrap().clone(),
            pair,
            asking,
            devices: self.state.devices.lock().unwrap().list.clone(),
        }
    }
}

/// The QR code as an SVG picture (dark squares on white, a quiet edge around it).
pub fn qr_svg(text: &str) -> String {
    match qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::M) {
        Ok(c) => c.render::<qrcode::render::svg::Color>().min_dimensions(200, 200).quiet_zone(true).build(),
        Err(_) => String::new(),
    }
}

pub fn manage(app: &tauri::App, data: Option<&std::path::Path>) {
    let dir = data.map(|d| d.join("phone")).unwrap_or_else(|| PathBuf::from("phone"));
    let mut d = PhoneDesk::new(dir);
    d.app = Some(app.handle().clone());
    let desk = Arc::new(d);
    if desk.wants_on() {
        let d = desk.clone();
        tauri::async_runtime::spawn(async move { let _ = d.start().await; });
    }
    app.manage(desk);
}

fn desk(app: &tauri::AppHandle) -> Arc<PhoneDesk> { app.state::<Arc<PhoneDesk>>().inner().clone() }

#[tauri::command]
pub async fn phone_view(app: tauri::AppHandle) -> Result<PhoneView, String> { Ok(desk(&app).view().await) }

/// The one button (U3). On: remember it and start; Off: stop and forget any QR on screen.
#[tauri::command]
pub async fn phone_on(app: tauri::AppHandle, on: bool) -> Result<PhoneView, String> {
    let d = desk(&app);
    write_atomic(&d.on_file(), if on { b"on" } else { b"off" }).map_err(|e| e.to_string())?;
    if on { let _ = d.start().await; } else { d.stop().await; }
    Ok(d.view().await)
}

#[tauri::command]
pub async fn phone_pair(app: tauri::AppHandle) -> Result<PhoneView, String> {
    let d = desk(&app);
    {
        let g = d.laptop.lock().await;
        let l = g.as_ref().ok_or("off")?;
        l.new_invite(now_ms());
    }
    Ok(d.view().await)
}

#[tauri::command]
pub async fn phone_cancel(app: tauri::AppHandle) -> Result<PhoneView, String> {
    let d = desk(&app);
    *d.state.invite.lock().unwrap() = None;
    Ok(d.view().await)
}

/// Allow or Refuse. `id` must be the phone on screen, so a press never answers a newer question by mistake.
#[tauri::command]
pub async fn phone_answer(app: tauri::AppHandle, id: String, allow: bool) -> Result<PhoneView, String> {
    let d = desk(&app);
    {
        let mut g = d.asking.lock().unwrap();
        if g.as_ref().map(|a| a.id != id).unwrap_or(true) { return Err("gone".into()); }
        if let Some(mut a) = g.take() { if let Some(t) = a.answer.take() { let _ = t.send(allow); } }
    }
    // the pairing finishes on the link's side; give it a moment so the list shows the new phone
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    Ok(d.view().await)
}

#[tauri::command]
pub async fn phone_remove(app: tauri::AppHandle, id: String) -> Result<PhoneView, String> {
    let d = desk(&app);
    {
        let mut devs = d.state.devices.lock().unwrap();
        if !devs.remove(&id) { return Err("gone".into()); }
        write_atomic(&d.dir.join("devices.json"), devs.to_json().as_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(d.view().await)
}

fn phone_chat(app: &tauri::AppHandle) -> Result<&PhoneChat, String> { app.try_state::<PhoneChat>().map(|s| s.inner()).ok_or_else(|| "not_yet".into()) }

/// U5: what the phone keeps (sizes from the real copy; the library helper runs, so off the window's thread).
#[tauri::command]
pub async fn phone_keep_view(app: tauri::AppHandle) -> Result<KeepView, String> {
    tauri::async_runtime::spawn_blocking(move || Ok(phone_chat(&app)?.keep_view())).await.map_err(|e| e.to_string())?
}

/// U5: Ali ticks the libraries to keep on the phone.
#[tauri::command]
pub async fn phone_keep_set(app: tauri::AppHandle, libs: Vec<String>) -> Result<KeepView, String> {
    tauri::async_runtime::spawn_blocking(move || phone_chat(&app)?.set_kept(&libs)).await.map_err(|e| e.to_string())?
}

/// U7: the voice notes that came from the phone, newest first.
#[tauri::command]
pub async fn phone_arrived(app: tauri::AppHandle) -> Result<Vec<Arrived>, String> {
    tauri::async_runtime::spawn_blocking(move || Ok(phone_chat(&app)?.arrived(10))).await.map_err(|e| e.to_string())?
}

/// "Arrived from the phone": one row, found by its id (the screen never sends a path).
fn arrived_path(app: &tauri::AppHandle, id: &str) -> Result<(PathBuf, String), String> {
    let pc = phone_chat(app)?;
    let row = pc.arrived(10_000).into_iter().find(|a| a.id == id && a.kind != "voice").ok_or("not_found")?;
    let phone = AppExtras { app: app.clone() }.docs().ok_or("not_found")?.join("Phone");
    Ok((PathBuf::from(row.path), phone.to_string_lossy().into()))
}

/// PF6 Open (or its folder). Only inside Documents/Super App/Phone; a file that could run something: folder only.
#[tauri::command]
pub async fn phone_arrived_open(app: tauri::AppHandle, id: String, folder: bool) -> Result<(), String> {
    let (path, phone) = arrived_path(&app, &id)?;
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("");
    if !folder && !may_open(name) { return Err("show_only".into()); }
    crate::file_tool::open_saved(std::path::Path::new(&phone), &path.to_string_lossy(), folder)
}

/// SH2 "Open in PDF": a PDF sent from the phone opens on the PDF screen (only a .pdf inside the Phone folder).
#[tauri::command]
pub async fn phone_arrived_pdf(app: tauri::AppHandle, id: String) -> Result<serde_json::Value, String> {
    let (path, _) = arrived_path(&app, &id)?;
    if !path.to_string_lossy().to_lowercase().ends_with(".pdf") { return Err("not_a_pdf".into()); }
    let desk = app.try_state::<crate::pdf_app::PdfDesk>().ok_or("no_helper")?;
    Ok(desk.view(&path))
}
/// SH2 "Ask about it": the file goes to the chat's given files (like 📎); the type box shows it at once.
#[tauri::command]
pub async fn phone_arrived_ask(app: tauri::AppHandle, id: String) -> Result<(), String> {
    use tauri::Emitter;
    let (path, _) = arrived_path(&app, &id)?;
    let desk = app.state::<crate::attach::AttachDesk>();
    let (added, skipped) = desk.add(&[path]);
    let view = |v: Vec<crate::attach::AttachView>| v.iter().map(crate::pdf_app::screen_view).collect::<Vec<_>>(); // names only, never paths
    let _ = app.emit("attach", serde_json::json!({ "added": view(added), "skipped": skipped, "pending": view(desk.pending()) }));
    Ok(())
}

/// PF6 Add to library: the file (or the site report) into the library Ali picks.
#[tauri::command]
pub async fn phone_arrived_library(app: tauri::AppHandle, id: String, lib: String) -> Result<serde_json::Value, String> {
    let (path, _) = arrived_path(&app, &id)?;
    if !is_book(&path.to_string_lossy()) { return Err("not_a_book".into()); }
    tauri::async_runtime::spawn_blocking(move || crate::lib_add(&app, &lib, &[path])).await.map_err(|e| e.to_string())?
}

/// PF6 Save: a copy where Ali chooses (Windows' own Save box); the one in Phone/ stays.
#[tauri::command]
pub async fn phone_arrived_save(app: tauri::AppHandle, id: String) -> Result<bool, String> {
    use tauri_plugin_dialog::DialogExt;
    let (path, _) = arrived_path(&app, &id)?;
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("file").to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(to) = app.dialog().file().set_file_name(&name).blocking_save_file().and_then(|p| p.into_path().ok()) else { return Ok(false) };
        if std::fs::canonicalize(&to).ok() == std::fs::canonicalize(&path).ok() { return Ok(true); }
        std::fs::copy(&path, &to).map(|_| true).map_err(|e| e.to_string())
    }).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LP1: the time Ali answered on the phone, written for learn_app (FSRS). Known days (leap days, 2100 not leap),
    /// then 10,000 random times + a held-out seed read back with a separate count of days (the oracle).
    #[test]
    fn phone_answer_time_is_written_right() {
        for (s, w) in [(0, "1970-01-01T00:00:00+00:00"), (951_782_400, "2000-02-29T00:00:00+00:00"), (4_107_542_399, "2100-02-28T23:59:59+00:00"),
            (1_765_000_000, "2025-12-06T05:46:40+00:00"), (1_709_164_800, "2024-02-29T00:00:00+00:00")] { assert_eq!(chrono_like(s), w); }
        let leap = |y: u64| y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        let back = |t: &str| -> u64 {
            let n = |a: usize, b: usize| t[a..b].parse::<u64>().unwrap();
            let (y, m, d) = (n(0, 4), n(5, 7), n(8, 10));
            assert!((1..=12).contains(&m) && d >= 1 && d <= [31, if leap(y) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m as usize - 1], "{t}");
            let days = (1970..y).map(|k| if leap(k) { 366 } else { 365 }).sum::<u64>()
                + (1..m).map(|k| [31, if leap(y) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][k as usize - 1]).sum::<u64>() + d - 1;
            days * 86_400 + n(11, 13) * 3600 + n(14, 16) * 60 + n(17, 19)
        };
        for seed in [7u64, 99_001] {
            let mut x = seed;
            for _ in 0..10_000 {
                x ^= x << 13; x ^= x >> 7; x ^= x << 17;
                let s = x % 4_102_444_800; // 1970 … 2100
                let t = chrono_like(s);
                assert!(t.ends_with("+00:00") && t.len() == 25, "{t}");
                assert_eq!(back(&t), s, "{t}");
            }
        }
    }

    #[test]
    fn qr_is_an_svg_that_holds_the_text() {
        let s = qr_svg("SUPERAPP1-00-11");
        assert!(s.starts_with("<?xml") && s.contains("<svg") && s.contains("</svg>"));
        // the same text always gives the same picture
        assert_eq!(s, qr_svg("SUPERAPP1-00-11"));
        assert_ne!(s, qr_svg("SUPERAPP1-00-12"));
    }

    #[test]
    fn saved_list_and_switch_survive_a_restart() {
        let dir = std::env::temp_dir().join(format!("phone-desk-{}", pairing::hex(&pairing::random32()[..6])));
        let d = PhoneDesk::new(dir.clone());
        assert!(!d.wants_on());
        write_atomic(&d.on_file(), b"on").unwrap();
        let host = AppHost { dir: dir.clone(), asking: Arc::new(Mutex::new(None)), app: None };
        let mut devs = Devices::default();
        devs.allow(&[3; 32], "Ali's Honor", 5).unwrap();
        host.save_devices(&devs);
        // the key is made once and then kept
        let k = d.key().unwrap();
        let d2 = PhoneDesk::new(dir.clone());
        assert!(d2.wants_on());
        assert_eq!(d2.key().unwrap(), k);
        assert_eq!(d2.state.devices.lock().unwrap().list, devs.list);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn only_safe_files_open() {
        for n in ["Quote 12.pdf", "photo.JPG", "notes.txt", "Rates 2026.xlsx", "عرض سعر.docx", "a.b.pdf"] { assert!(may_open(n), "{n}"); }
        for n in ["setup.exe", "run.BAT", "x.pdf.exe", "invoice.pdf.lnk", "a.js", "macro.vbs", "noext", "trick.exe.", "trick.exe ", "s.scr", "p.ps1", "l.url", "x.reg", "x.iso"] {
            assert!(!may_open(n), "{n}");
        }
        assert!(is_book("Site report.PDF") && is_book("a.docx") && !is_book("photo.jpg") && !is_book("x.xlsx"));
    }

    #[test]
    fn a_newer_phone_refuses_the_older_question() {
        let host = AppHost { dir: std::env::temp_dir(), asking: Arc::new(Mutex::new(None)), app: None };
        let (t1, mut r1) = oneshot::channel();
        host.ask_allow("first", "aa", [0, 1, 2, 3], t1);
        let (t2, _r2) = oneshot::channel();
        host.ask_allow("second", "bb", [4, 5, 6, 7], t2);
        assert_eq!(r1.try_recv(), Ok(false));
        assert_eq!(host.asking.lock().unwrap().as_ref().unwrap().name, "second");
    }
}

/// UTC seconds → RFC 3339 (for the time Ali answered on the phone).
fn chrono_like(secs: u64) -> String {
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    let z = days + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}+00:00", rem / 3600, rem % 3600 / 60, rem % 60)
}
