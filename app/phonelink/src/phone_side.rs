//! The phone app's own side (Ali's U5, U6, U7, OK 2026-12-08): what the phone keeps, what it sends, and what the
//! screens show. No network code here, so every rule is tested on its own; `pump` (below) does one round of sending
//! through the real link.
//!
//! - Chat (U6): a question is shown at once ("waiting"), goes into the waiting list, and is answered on the laptop
//!   in the same chat as the laptop's window (one chat, like Claude). The answer replaces "waiting".
//! - Voice notes (U6): the recording is kept on the phone, sent when there is a line, written on the laptop by the
//!   Transcriber, and its lines come back (with the "not sure" marks).
//! - Saved chats and libraries (U5): a copy of every chat and of the libraries Ali chooses, so with no line the
//!   app still opens, old chats can be read and the saved libraries searched.
//! - Waiting list (U7): first in, first out; a failed send waits longer and is tried again; the same id is never
//!   done twice on the laptop.

use crate::offline::{self, Hit, Saved, SavedChat};
use crate::queue::{Kind, Queue, State};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The largest voice note the laptop takes (the same number as the laptop's `MAX_VOICE`).
pub const MAX_VOICE: usize = 22 * 1024 * 1024;
/// PF9: one photo or file up to 22 MB in the first version (the same as voice notes).
pub const MAX_FILE: usize = MAX_VOICE;
/// D5: away from home (tunnel), files and photos bigger than this wait for Wi-Fi (unless "Send all now").
pub const WIFI_OVER: u64 = 5 * 1024 * 1024;
/// D5: the smaller copy's long side, in pixels.
pub const SMALL_SIDE: u32 = 2048;
/// The most photos in one batch (one site report holds at most this many photos).
pub const MAX_PHOTOS: u32 = 60;
/// S5: what Ali chose for a batch of photos.
pub const CHOICES: [&str; 4] = ["ask", "report", "library", "save"];

/// A question as the phone shows it, before and after the laptop answers.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ask {
    pub id: String,
    /// the chat it belongs to (None: a new chat; the laptop names it in its answer)
    pub chat: Option<String>,
    pub text: String,
    pub made_ms: u64,
    pub answer: Option<String>,
    /// why it could not be answered, if it never can be
    pub error: Option<String>,
}

/// A voice note on the phone.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Voice {
    pub id: String,
    pub name: String,
    /// the file on the phone (kept until Ali removes it)
    pub file: String,
    pub bytes: u64,
    pub made_ms: u64,
    /// the laptop's recording id, once it has the file
    pub rec: Option<String>,
    /// "waiting" | "sent" | "reading" | "done" | "failed"
    pub state: String,
    pub error: String,
    /// the written lines, once done (same shape as the laptop's Transcriber lines)
    pub lines: Vec<Value>,
}

/// One library kept on the phone (its name is its id: the laptop's `sync` names libraries).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibCopy {
    pub id: String,
    pub name: String,
    /// where the next piece starts (None: complete)
    pub next: Option<u64>,
    pub total: u64,
}

/// A photo or file going to the laptop (PF1, PF6).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Out {
    pub id: String,
    /// "photo" | "file"
    pub kind: String,
    pub name: String,
    /// the original on the phone (kept until it reached the laptop in full)
    pub file: String,
    pub bytes: u64,
    /// D5: the smaller copy for mobile data (None: it could not be made smaller)
    pub small: Option<String>,
    pub small_bytes: u64,
    /// the laptop has the smaller copy; the original follows on Wi-Fi
    pub small_sent: bool,
    pub made_ms: u64,
    /// photos: the batch, its site and Ali's choice for it (S5), and this photo's place in it
    pub batch: String,
    pub site: String,
    pub choice: String,
    pub n: u32,
    pub i: u32,
    /// the picture's own data (time, place), sent with the smaller copy (which has none)
    pub exif: Option<String>,
    /// "waiting" | "sent" (smaller copy there) | "done" | "failed"
    pub state: String,
    pub error: String,
    /// what the laptop made or noted (e.g. "Site report GC-15 2026-12-08.pdf", "no_picture_model")
    pub note: String,
}

/// B4: a file the laptop made in a chat the phone asked in; kept on the phone so it opens with no signal.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Back {
    pub chat: String,
    pub ask: String,
    pub name: String,
    pub file: String,
    pub bytes: u64,
}

/// Everything the phone keeps besides the saved copy and the waiting list.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mine {
    pub asks: Vec<Ask>,
    pub voices: Vec<Voice>,
    /// every library on the laptop (from the last sync), and the ones kept here
    pub libs_there: Vec<(String, String)>,
    pub keep: Vec<LibCopy>,
    pub last_sync_ms: u64,
    /// libraries were ticked on the phone (otherwise the laptop's ticks in Settings → Phone link are used)
    #[serde(default)]
    pub chose: bool,
    /// photos and files on their way (PF1, PF6)
    #[serde(default)]
    pub outs: Vec<Out>,
    /// U4/D5: "wifi" at home, "tunnel" away (the last way the link went; unknown = treated as away)
    #[serde(default)]
    pub way: String,
    /// D5: "Send all now on 4G" was pressed (until nothing big waits any more)
    #[serde(default)]
    pub all_now: bool,
    /// S5: the last choice for each site (site, choice)
    #[serde(default)]
    pub choices: Vec<(String, String)>,
    /// B4: files made in phone chats
    #[serde(default)]
    pub backs: Vec<Back>,
    /// PQ2: Attune money cards waiting for Ali on the laptop (as the laptop last said), oldest first
    #[serde(default)]
    pub attune_asks: Vec<Value>,
    /// PQ2: Ali's answers on the phone (id, Send?) not yet taken by the laptop
    #[serde(default)]
    pub attune_answers: Vec<(String, bool)>,
    /// PQ2: the cards the phone already told Ali about (one notification per new card, never again)
    #[serde(default)]
    pub attune_told: Vec<String>,
    /// LP1: Learn as the laptop last said: {deck, new, review, total, streak, cards: [{id, front, back, example, new, after}]}
    #[serde(default)]
    pub learn: Value,
    /// LP1: Ali's answers on the phone (card id, rating, when, UTC seconds) not yet taken by the laptop
    #[serde(default)]
    pub learn_answers: Vec<(i64, String, u64)>,
    /// PA3: the steps waiting for Ali's Yes / No, as the laptop last said
    #[serde(default)]
    pub actions: Vec<Value>,
    /// PA3: Ali's answers on the phone not yet taken by the laptop (id, yes)
    #[serde(default)]
    pub action_answers: Vec<(String, bool)>,
    /// DU-U1: what needs Ali, as the laptop last said (the assistant's messages)
    #[serde(default)]
    pub duet: Vec<Value>,
    /// DU-U1: Ali's buttons on the phone not yet taken by the laptop (id, do | later | stop)
    #[serde(default)]
    pub duet_answers: Vec<(String, String)>,
}

/// PQ2 poll names (a voice note's id is digits and a dash, so these can't clash).
const ATTUNE_ASKS: &str = "attune:asks";
const ATTUNE_ANSWER: &str = "attune:answer:";
/// LP1 poll names
const LEARN_DUE: &str = "learn:due";
const ACTIONS: &str = "actions:list";
const ACTION_ANSWER: &str = "actions:answer:";
const DUET: &str = "duet:list";
const DUET_ANSWER: &str = "duet:answer:";
const LEARN_ANSWER: &str = "learn:answer:";
pub const RATINGS: [&str; 4] = ["again", "hard", "good", "easy"];

/// The phone's state, kept in one folder: `saved.json`, `queue.json`, `mine.json`, `voice/`.
pub struct PhoneCore {
    pub dir: PathBuf,
    pub saved: Saved,
    pub queue: Queue,
    pub mine: Mine,
    /// The word index of `saved.libs` (Task 19), built at the first search and dropped whenever the libraries
    /// change (`on_sync`, `drop_lib`). Change `saved.libs` only through those two.
    index: std::sync::Mutex<Option<offline::Index>>,
}

/// What one round learned about the line (U4). `Quiet`: nothing needed sending this round, so nothing was
/// learned — the screen keeps what it showed (rounds run every 5 s, the sync only every minute).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Line { Connected, NoLine, Quiet }

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

/// Read a kept file; a damaged one is put aside (`.bad`), never lost, and the phone starts that part empty.
fn read_or_default<T: Default + for<'a> Deserialize<'a>>(path: &Path) -> T {
    let Ok(t) = std::fs::read_to_string(path) else { return T::default() };
    match serde_json::from_str(&t) {
        Ok(v) => v,
        Err(_) => { let _ = std::fs::rename(path, path.with_extension("bad")); T::default() }
    }
}

/// A short id that never repeats on this phone: time + a random part.
pub fn new_id(now: u64) -> String {
    let r = crate::pairing::random32();
    format!("p{now:x}{}", crate::pairing::hex(&r[..6]))
}

/// A voice note's name made safe for the laptop's folder (the laptop cleans it again).
fn safe_name(name: &str) -> String {
    let n: String = name.chars().filter(|c| !c.is_control() && !"\\/:*?\"<>|".contains(*c)).collect();
    let n = n.trim().trim_matches('.').to_string();
    if n.is_empty() { "Voice note.m4a".into() } else { n.chars().take(120).collect() }
}

/// D5, the one rule: may this photo or file go now, and as the smaller copy (Some(true)) or in full (Some(false))?
/// `waiting`: its waiting-list state is Waiting (not Sent). `full`: at home on Wi-Fi, or "Send all now".
pub fn go_rule(o: &Out, waiting: bool, full: bool) -> Option<bool> {
    if o.state == "done" || o.state == "failed" { return None; }
    if full { return (waiting || o.small_sent).then_some(false); }
    if !waiting { return None; }
    if o.small.is_some() && !o.small_sent { return Some(true); }   // the smaller copy now; the original waits
    (o.small.is_none() && o.bytes <= WIFI_OVER).then_some(false)
}

/// A photo's or file's name made safe (the laptop cleans it again).
fn safe_file(name: &str, or: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("");
    let n: String = base.chars().filter(|c| !c.is_control() && !"\\/:*?\"<>|".contains(*c)).collect();
    let n = n.trim().trim_matches('.').to_string();
    if n.is_empty() { or.into() } else { n.chars().take(120).collect() }
}

fn ext_of(name: &str, or: &str) -> String {
    Path::new(name).extension().and_then(|e| e.to_str()).filter(|e| e.len() <= 8 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .map(|e| e.to_lowercase()).unwrap_or_else(|| or.into())
}

/// D5: the smaller copy (long side 2048 px, JPEG quality 80, turned the right way up) and the picture's own data
/// (time and place, base64), which the copy does not carry. None when it can't be read (e.g. HEIC) or the copy
/// would not be clearly smaller (at least 20 % less).
pub fn small_copy(bytes: &[u8]) -> (Option<Vec<u8>>, Option<String>) {
    use base64::Engine;
    use image::ImageDecoder;
    let Ok(reader) = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format() else { return (None, None) };
    let Ok(mut dec) = reader.into_decoder() else { return (None, None) };
    let exif = dec.exif_metadata().ok().flatten().filter(|e| !e.is_empty() && e.len() < 256 * 1024)
        .map(|e| base64::engine::general_purpose::STANDARD.encode(e));
    let turn = dec.orientation().ok();
    let Ok(mut img) = image::DynamicImage::from_decoder(dec) else { return (None, exif) };
    if let Some(o) = turn { img.apply_orientation(o); }
    if img.width().max(img.height()) > SMALL_SIDE {
        img = img.resize(SMALL_SIDE, SMALL_SIDE, image::imageops::FilterType::Triangle);
    }
    let mut out = vec![];
    let rgb = image::DynamicImage::ImageRgb8(img.to_rgb8());
    if image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80).encode_image(&rgb).is_err() { return (None, exif) }
    if out.len() * 10 > bytes.len() * 8 { return (None, exif) }
    (Some(out), exif)
}

impl PhoneCore {
    pub fn open(dir: &Path) -> PhoneCore {
        let _ = std::fs::create_dir_all(dir.join("voice"));
        let _ = std::fs::create_dir_all(dir.join("out"));
        let _ = std::fs::create_dir_all(dir.join("files"));
        PhoneCore {
            dir: dir.into(),
            saved: read_or_default(&dir.join("saved.json")),
            queue: read_or_default(&dir.join("queue.json")),
            mine: read_or_default(&dir.join("mine.json")),
            index: Default::default(),
        }
    }

    pub fn keep(&self) {
        let _ = write_atomic(&self.dir.join("saved.json"), serde_json::to_string(&self.saved).unwrap_or_default().as_bytes());
        let _ = write_atomic(&self.dir.join("queue.json"), self.queue.to_json().as_bytes());
        let _ = write_atomic(&self.dir.join("mine.json"), serde_json::to_string(&self.mine).unwrap_or_default().as_bytes());
    }

    /// Ali asks (in a chat, or a new one). Shown at once; sent when there is a line.
    pub fn ask(&mut self, text: &str, chat: Option<&str>, now: u64) -> Option<String> {
        let t = text.trim();
        if t.is_empty() { return None; }
        let id = new_id(now);
        self.queue.add(&id, Kind::Question, &t.chars().take(80).collect::<String>(), t.len() as u64, now);
        self.mine.asks.push(Ask { id: id.clone(), chat: chat.map(str::to_string), text: text.into(), made_ms: now, answer: None, error: None });
        self.keep();
        Some(id)
    }

    /// A voice note recorded or picked on the phone. Too big or empty: refused here (the laptop would refuse it).
    pub fn add_voice(&mut self, name: &str, bytes: &[u8], now: u64) -> Result<String, &'static str> {
        if bytes.is_empty() { return Err("empty"); }
        if bytes.len() > MAX_VOICE { return Err("too_big"); }
        let id = new_id(now);
        let name = safe_name(name);
        let ext = Path::new(&name).extension().and_then(|e| e.to_str()).unwrap_or("m4a").to_lowercase();
        let file = self.dir.join("voice").join(format!("{id}.{ext}"));
        write_atomic(&file, bytes).map_err(|_| "not_saved")?;
        self.queue.add(&id, Kind::Voice, &name, bytes.len() as u64, now);
        self.mine.voices.push(Voice { id: id.clone(), name, file: file.to_string_lossy().into(), bytes: bytes.len() as u64, made_ms: now, state: "waiting".into(), ..Default::default() });
        self.keep();
        Ok(id)
    }

    /// S5: a batch of photos with Ali's choice for it, and the site name he typed. Each photo is kept on the phone
    /// with a smaller copy for mobile data (D5). Refused (nothing kept): no photos, an empty or too-big photo
    /// (PF9), an unknown choice, no site name.
    pub fn add_photos(&mut self, photos: &[(String, Vec<u8>)], site: &str, choice: &str, now: u64) -> Result<Vec<String>, &'static str> {
        let site = crate::pairing::clean_text(site);
        if photos.is_empty() { return Err("empty"); }
        if photos.len() > MAX_PHOTOS as usize { return Err("too_many"); }
        if site.is_empty() { return Err("no_site"); }
        if !CHOICES.contains(&choice) { return Err("bad_choice"); }
        if photos.iter().any(|(_, b)| b.is_empty()) { return Err("empty"); }
        if photos.iter().any(|(_, b)| b.len() > MAX_FILE) { return Err("too_big"); }
        let batch = new_id(now);
        let mut ids = vec![];
        for (k, (name, bytes)) in photos.iter().enumerate() {
            let id = new_id(now);
            let name = safe_file(name, "Photo.jpg");
            let ext = ext_of(&name, "jpg");
            let file = self.dir.join("out").join(format!("{id}.{ext}"));
            write_atomic(&file, bytes).map_err(|_| "not_saved")?;
            let (small, exif) = small_copy(bytes);
            let (small, small_bytes) = match small {
                Some(b) => {
                    let f = self.dir.join("out").join(format!("{id}.small.jpg"));
                    write_atomic(&f, &b).map_err(|_| "not_saved")?;
                    (Some(f.to_string_lossy().to_string()), b.len() as u64)
                }
                None => (None, 0),
            };
            self.queue.add(&id, Kind::Photo, &name, bytes.len() as u64, now);
            self.mine.outs.push(Out {
                id: id.clone(), kind: "photo".into(), name, file: file.to_string_lossy().into(), bytes: bytes.len() as u64,
                small, small_bytes, made_ms: now, batch: batch.clone(), site: site.clone(), choice: choice.into(),
                n: photos.len() as u32, i: k as u32 + 1, exif, state: "waiting".into(), ..Default::default()
            });
            ids.push(id);
        }
        self.mine.choices.retain(|(s, _)| s != &site);
        self.mine.choices.push((site, choice.into()));
        self.keep();
        Ok(ids)
    }

    /// S5: the choice to offer first for this site (the last one used there).
    pub fn last_choice(&self, site: &str) -> Option<String> {
        let site = crate::pairing::clean_text(site);
        self.mine.choices.iter().find(|(s, _)| *s == site).map(|(_, c)| c.clone())
    }

    /// PF6: a file picked or shared on the phone.
    pub fn add_file(&mut self, name: &str, bytes: &[u8], now: u64) -> Result<String, &'static str> { self.add_file_to(name, bytes, "", now) }
    /// SH2: a file with where Ali sent it ("pdf" | "library" | "transcriber" | "ask" | "save"; "" = not asked). The
    /// laptop checks the place fits the kind of file (phone_inbox::file_dest) and saves it either way.
    pub fn add_file_to(&mut self, name: &str, bytes: &[u8], dest: &str, now: u64) -> Result<String, &'static str> {
        if !dest.is_empty() && !["pdf", "library", "transcriber", "ask", "save"].contains(&dest) { return Err("bad_choice"); }
        if bytes.is_empty() { return Err("empty"); }
        if bytes.len() > MAX_FILE { return Err("too_big"); }
        let id = new_id(now);
        let name = safe_file(name, "File");
        let ext = ext_of(&name, "bin");
        let file = self.dir.join("out").join(format!("{id}.{ext}"));
        write_atomic(&file, bytes).map_err(|_| "not_saved")?;
        self.queue.add(&id, Kind::File, &name, bytes.len() as u64, now);
        self.mine.outs.push(Out { id: id.clone(), kind: "file".into(), name, file: file.to_string_lossy().into(), bytes: bytes.len() as u64, made_ms: now, state: "waiting".into(), choice: dest.into(), ..Default::default() });
        self.keep();
        Ok(id)
    }

    /// U4/D5: which way the link goes now ("wifi" | "tunnel"); set by the app after each round.
    pub fn set_way(&mut self, way: &str) {
        if self.mine.way != way { self.mine.way = way.into(); self.keep(); }
    }

    /// D5: "Send all now on 4G".
    /// The line is back: what waits may go now, and that is saved at once (a file kept for Wi-Fi stays waiting, so
    /// no reply would save it; without this a restart brought back its old retry time).
    pub fn online(&mut self, now: u64) { if self.queue.online(now) { self.keep(); } }

    pub fn send_all_now(&mut self, now: u64) {
        self.mine.all_now = true;
        self.queue.online(now);
        self.settle_all_now();
        self.keep();
    }

    /// "Send all now" lasts only while photos or files still wait: once none do, the next ones follow D5 again.
    fn settle_all_now(&mut self) {
        if self.mine.all_now && !self.mine.outs.iter().any(|o| o.state == "waiting" || o.state == "sent") { self.mine.all_now = false; }
    }

    /// D5: what may go now. At home (Wi-Fi) or after "Send all now": everything, photos in full. Away: questions
    /// and voice notes; a photo's smaller copy (its original waits); a photo or file up to 5 MB that has no smaller
    /// copy; bigger ones wait for Wi-Fi.
    fn may_go(&self, it: &crate::queue::Item) -> Option<bool> {
        match it.kind {
            Kind::Question | Kind::Voice => Some(false),
            Kind::Photo | Kind::File => {
                let o = self.mine.outs.iter().find(|o| o.id == it.id)?;
                go_rule(o, it.state == State::Waiting, self.mine.way == "wifi" || self.mine.all_now)
            }
        }
    }

    /// Photos and files waiting for Wi-Fi now (D5), for "Waiting for Wi-Fi" on the screen.
    pub fn wifi_waiting(&self) -> usize {
        if self.mine.way == "wifi" || self.mine.all_now { return 0; }
        self.queue.items.iter().filter(|i| matches!(i.kind, Kind::Photo | Kind::File) && i.state != State::Done)
            .filter_map(|i| self.mine.outs.iter().find(|o| o.id == i.id).map(|o| (o, i.state == State::Waiting)))
            .filter(|(o, w)| o.state != "done" && o.state != "failed" && go_rule(o, *w, false).is_none())
            .count()
    }

    /// The next thing to send now (the oldest waiting item whose wait is over), with the request's body.
    pub fn next_send(&self, now: u64) -> Option<(String, Value)> {
        let it = self.queue.items.iter()
            .filter(|i| i.next_ms <= now && (i.state == State::Waiting || (i.kind == Kind::Photo && i.state == State::Sent)))
            .filter(|i| self.may_go(i).is_some())
            .min_by_key(|i| (i.made_ms, i.id.clone()))?;
        let small = self.may_go(it) == Some(true);
        let body = match it.kind {
            Kind::Question => {
                let a = self.mine.asks.iter().find(|a| a.id == it.id)?;
                let mut b = json!({ "t": "ask", "id": a.id, "text": a.text });
                if let Some(c) = &a.chat { b["chat"] = json!(c); }
                b
            }
            Kind::Voice => {
                use base64::Engine;
                let v = self.mine.voices.iter().find(|v| v.id == it.id)?;
                let data = std::fs::read(&v.file).ok()?;
                json!({ "t": "voice", "id": v.id, "name": v.name, "data": base64::engine::general_purpose::STANDARD.encode(data) })
            }
            Kind::Photo | Kind::File => {
                use base64::Engine;
                let o = self.mine.outs.iter().find(|o| o.id == it.id)?;
                let path = if small { o.small.as_deref()? } else { o.file.as_str() };
                let data = std::fs::read(path).ok()?;
                let b64 = |d: &[u8]| base64::engine::general_purpose::STANDARD.encode(d);
                if o.kind == "file" {
                    let mut b = json!({ "t": "file", "id": o.id, "name": o.name, "data": b64(&data) });
                    if !o.choice.is_empty() { b["dest"] = json!(o.choice); }
                    b
                } else {
                    let mut b = json!({ "t": "photo", "id": o.id, "name": o.name, "data": b64(&data), "small": small,
                        "batch": o.batch, "site": o.site, "choice": o.choice, "n": o.n, "i": o.i, "made_ms": o.made_ms });
                    if let Some(e) = &o.exif { b["exif"] = json!(e); }
                    b
                }
            }
        };
        Some((it.id.clone(), body))
    }

    /// The laptop's reply to `next_send`'s request (Err: no line / the line dropped).
    pub fn on_reply(&mut self, id: &str, reply: Result<Vec<Value>, String>, now: u64) {
        let Some(kind) = self.queue.items.iter().find(|i| i.id == id).map(|i| i.kind) else { return };
        let parts = match reply {
            Ok(p) => p,
            Err(_) => { self.queue.failed(id, now); return self.keep(); }
        };
        let err = parts.iter().rev().find_map(|p| p.get("error").and_then(|e| e.as_str()).map(str::to_string));
        match kind {
            Kind::Question => {
                let done = parts.iter().rev().find(|p| p.get("done").and_then(|d| d.as_bool()) == Some(true));
                let a = self.mine.asks.iter_mut().find(|a| a.id == id);
                match (done, a) {
                    (Some(d), Some(a)) => {
                        let answer = d["answer"].as_str().unwrap_or_default().to_string();
                        if let Some(c) = d["chat"].as_str() { a.chat = Some(c.into()); }
                        a.answer = Some(answer.clone());
                        self.queue.done(id, &answer);
                        // B4: the files this answer made come with it
                        if let (Some(c), Some(files)) = (a.chat.clone(), d.get("files").and_then(|f| f.as_array()).cloned()) {
                            self.keep_backs(&c, id, &files);
                        }
                        let Some(a) = self.mine.asks.iter_mut().find(|a| a.id == id) else { return };
                        // the saved copy shows it too, until the next sync brings the laptop's own copy
                        if let Some(c) = a.chat.clone() { let (q, t) = (a.text.clone(), a.made_ms); add_turns(&mut self.saved, &c, &q, &answer, t); }
                    }
                    (None, Some(a)) if err.as_deref() == Some("not_found") => {
                        // the chat was removed on the laptop: ask again as a new chat
                        a.chat = None;
                        self.queue.failed(id, now);
                    }
                    (None, Some(a)) if err.as_deref() == Some("bad") => {
                        a.error = Some("bad".into());
                        self.queue.done(id, "");
                    }
                    _ => self.queue.failed(id, now), // busy, not ready, cut short: try again later
                }
            }
            Kind::Voice => {
                // the laptop answers {"voice": its Transcriber id} (phone_app.rs)
                let rec = parts.iter().rev().find_map(|p| p.get("voice").and_then(|r| r.as_str()).map(str::to_string));
                let Some(v) = self.mine.voices.iter_mut().find(|v| v.id == id) else { return };
                match (rec, err.as_deref()) {
                    (Some(r), _) => { v.rec = Some(r); v.state = "sent".into(); self.queue.sent(id); }
                    (None, Some(e @ ("empty" | "too_big" | "bad" | "not_sound"))) => {
                        v.state = "failed".into(); v.error = e.into(); self.queue.done(id, "");
                    }
                    _ => self.queue.failed(id, now),
                }
            }
            Kind::Photo | Kind::File => {
                // the laptop answers {"got": "small" | "full", "note"?} (phone_app.rs)
                let got = parts.iter().rev().find_map(|p| p.get("got").and_then(|r| r.as_str()).map(str::to_string));
                let note = parts.iter().rev().find_map(|p| p.get("note").and_then(|r| r.as_str()).map(str::to_string));
                let Some(o) = self.mine.outs.iter_mut().find(|o| o.id == id) else { return };
                if let Some(n) = note { o.note = n; }
                match (got.as_deref(), err.as_deref()) {
                    (Some("small"), _) => {
                        o.small_sent = true; o.state = "sent".into(); self.queue.sent(id);
                        if let Some(i) = self.queue.items.iter_mut().find(|i| i.id == id) { i.next_ms = now; i.tries = 0; }
                    }
                    (Some("full"), _) => {
                        o.state = "done".into();
                        let label = o.note.clone();
                        self.queue.done(id, &label);
                    }
                    (None, Some(e @ ("empty" | "too_big" | "bad" | "not_image"))) => {
                        o.state = "failed".into(); o.error = e.into(); self.queue.done(id, "");
                    }
                    _ => {
                        self.queue.failed(id, now);
                        // a failed original after the smaller copy: still "sent" (the laptop has the smaller one)
                        if o.small_sent { if let Some(i) = self.queue.items.iter_mut().find(|i| i.id == id) { i.state = State::Sent; } }
                    }
                }
            }
        }
        self.settle_all_now();
        self.keep();
    }

    /// B4: files the laptop made in this chat, kept on the phone.
    pub fn backs(&self, chat: &str) -> Vec<Back> { self.mine.backs.iter().filter(|b| b.chat == chat).cloned().collect() }

    fn keep_backs(&mut self, chat: &str, ask: &str, files: &[Value]) {
        use base64::Engine;
        for f in files {
            let (Some(name), Some(data)) = (f["name"].as_str(), f["data"].as_str()) else { continue };
            let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data.trim()) else { continue };
            if bytes.is_empty() || bytes.len() > MAX_FILE { continue; }
            let name = safe_file(name, "File");
            if self.mine.backs.iter().any(|b| b.ask == ask && b.name == name) { continue; } // the same answer twice
            let file = self.dir.join("files").join(format!("{ask}-{name}"));
            if write_atomic(&file, &bytes).is_err() { continue; }
            self.mine.backs.push(Back { chat: chat.into(), ask: ask.into(), name, file: file.to_string_lossy().into(), bytes: bytes.len() as u64 });
        }
    }

    /// Voice notes the laptop has and is writing: ask how far each one is. PQ2: Ali's Attune answers go first,
    /// then the waiting Attune cards are asked for (every round: one small request).
    pub fn polls(&self) -> Vec<(String, Value)> {
        let mut v: Vec<(String, Value)> = self.mine.attune_answers.iter()
            .map(|(id, yes)| (format!("{ATTUNE_ANSWER}{id}"), json!({ "t": "attune_answer", "id": id, "yes": yes }))).collect();
        v.push((ATTUNE_ASKS.into(), json!({ "t": "attune_asks" })));
        // LP1: Ali's practice answers first (with the time he answered), then the cards due now
        v.extend(self.mine.learn_answers.iter().map(|(id, r, at)| (format!("{LEARN_ANSWER}{id}"), json!({ "t": "learn_answer", "id": id, "rating": r, "at": at }))));
        v.push((LEARN_DUE.into(), json!({ "t": "learn_due" })));
        // PA3: Ali's Yes / No first, then the list of what still waits
        v.extend(self.mine.action_answers.iter().map(|(id, yes)| (format!("{ACTION_ANSWER}{id}"), json!({ "t": "action_answer", "id": id, "yes": yes }))));
        v.push((ACTIONS.into(), json!({ "t": "actions" })));
        // DU-U1: Ali's buttons first, then what needs him now
        v.extend(self.mine.duet_answers.iter().map(|(id, act)| (format!("{DUET_ANSWER}{id}"), json!({ "t": "duet_answer", "id": id, "act": act }))));
        v.push((DUET.into(), json!({ "t": "duet" })));
        v.extend(self.mine.voices.iter()
            .filter(|v| matches!(v.state.as_str(), "sent" | "reading"))
            .filter_map(|v| Some((v.id.clone(), json!({ "t": "result", "voice": v.rec.clone()? })))));
        v
    }

    /// PA3: what waits for Ali's Yes / No (answered ones leave at once).
    pub fn actions(&self) -> Vec<Value> {
        self.mine.actions.iter().filter(|a| !self.mine.action_answers.iter().any(|(i, _)| a["id"].as_str() == Some(i.as_str()))).cloned().collect()
    }
    /// PA3: Ali pressed Yes or No on the phone; it goes to the laptop on the next round (which runs it once).
    pub fn action_answer(&mut self, id: &str, yes: bool) -> Result<(), &'static str> {
        if !self.mine.actions.iter().any(|a| a["id"].as_str() == Some(id)) { return Err("no_item"); }
        if self.mine.action_answers.iter().any(|(i, _)| i == id) { return Err("already_answered"); }
        self.mine.action_answers.push((id.into(), yes));
        self.keep();
        Ok(())
    }
    /// DU-U1: what needs Ali (the ones he answered on the phone leave at once).
    pub fn duet(&self) -> Vec<Value> {
        self.mine.duet.iter().filter(|a| !self.mine.duet_answers.iter().any(|(i, _)| a["id"].as_str() == Some(i.as_str()))).cloned().collect()
    }
    /// DU-U1: Ali's button on the phone (do · later · stop); it goes to the laptop on the next round, once.
    pub fn duet_answer(&mut self, id: &str, act: &str) -> Result<(), &'static str> {
        if !["do", "later", "stop"].contains(&act) { return Err("bad_act"); }
        if !self.mine.duet.iter().any(|a| a["id"].as_str() == Some(id)) { return Err("no_item"); }
        if self.mine.duet_answers.iter().any(|(i, _)| i == id) { return Err("already_answered"); }
        self.mine.duet_answers.push((id.into(), act.into()));
        self.keep();
        Ok(())
    }
    /// LP1: the morning card and the cards to practise (answers waiting for the laptop are left out).
    pub fn learn(&self) -> Value {
        let mut v = self.mine.learn.clone();
        if let Some(c) = v.get_mut("cards").and_then(|c| c.as_array_mut()) {
            c.retain(|x| !self.mine.learn_answers.iter().any(|(id, _, _)| x["id"].as_i64() == Some(*id)));
        }
        v
    }
    /// LP1: Ali answered a card on the phone; it goes to the laptop on the next round (FSRS runs there).
    pub fn learn_answer(&mut self, id: i64, rating: &str, now: u64) -> Result<(), &'static str> {
        if !RATINGS.contains(&rating) { return Err("bad_rating"); }
        let known = self.mine.learn.get("cards").and_then(|c| c.as_array()).is_some_and(|c| c.iter().any(|x| x["id"].as_i64() == Some(id)));
        if !known { return Err("no_item"); }
        if self.mine.learn_answers.iter().any(|(i, _, _)| *i == id) { return Err("already_answered"); }
        self.mine.learn_answers.push((id, rating.into(), now));
        self.keep();
        Ok(())
    }
    /// PQ2: the Attune cards to show (Ali's answers not yet taken by the laptop are already left out).
    pub fn attune_asks(&self) -> Vec<Value> {
        self.mine.attune_asks.iter().filter(|a| !self.mine.attune_answers.iter().any(|(id, _)| a["id"].as_str() == Some(id))).cloned().collect()
    }
    /// PQ2: Ali pressed Send (after the phone's unlock) or Not now; it goes to the laptop on the next round.
    pub fn attune_answer(&mut self, id: &str, yes: bool) -> Result<(), &'static str> {
        if !self.mine.attune_asks.iter().any(|a| a["id"].as_str() == Some(id)) { return Err("no_item"); }
        if self.mine.attune_answers.iter().any(|(i, _)| i == id) { return Err("already_answered"); }
        self.mine.attune_answers.push((id.into(), yes));
        self.keep();
        Ok(())
    }
    /// PQ2: how many cards to tell Ali about now (new since the last time; 0 = no notification). Tells once per card.
    pub fn attune_tell(&mut self) -> usize {
        let new: Vec<String> = self.attune_asks().iter().filter_map(|a| a["id"].as_str()).filter(|id| !self.mine.attune_told.iter().any(|t| t == id)).map(String::from).collect();
        if new.is_empty() { return 0; }
        self.mine.attune_told.extend(new);
        let waiting: Vec<String> = self.mine.attune_asks.iter().filter_map(|a| a["id"].as_str().map(String::from)).collect();
        self.mine.attune_told.retain(|t| waiting.contains(t)); // forget cards no longer waiting
        self.keep();
        self.attune_asks().len()
    }

    pub fn on_poll(&mut self, id: &str, reply: Result<Vec<Value>, String>, now: u64) {
        let Ok(parts) = reply else { return };
        let Some(last) = parts.last() else { return };
        if id == ATTUNE_ASKS {
            // {"on", "asks": [...]}: the laptop's list replaces ours (answered on the laptop = gone here too)
            if let Some(a) = last.get("asks").and_then(|a| a.as_array()) { self.mine.attune_asks = a.clone(); self.keep(); }
            return;
        }
        if id == ACTIONS {
            if let Some(a) = last.get("actions").and_then(|a| a.as_array()) { self.mine.actions = a.clone(); self.keep(); }
            return;
        }
        if id == DUET {
            if let Some(a) = last.get("duet").and_then(|a| a.as_array()) { self.mine.duet = a.clone(); self.keep(); }
            return;
        }
        if let Some(did) = id.strip_prefix(DUET_ANSWER) {
            // taken, or refused for good (gone / answered on the laptop): not sent again
            if last.get("done").is_some() || matches!(last.get("error").and_then(|e| e.as_str()), Some("no_item" | "already_answered" | "bad")) {
                self.mine.duet_answers.retain(|(i, _)| i != did);
                self.mine.duet.retain(|a| a["id"].as_str() != Some(did));
                self.keep();
            }
            return;
        }
        if let Some(aid) = id.strip_prefix(ACTION_ANSWER) {
            // taken, or refused for good (gone / answered on the laptop): not sent again
            if last.get("done").is_some() || matches!(last.get("error").and_then(|e| e.as_str()), Some("no_item" | "already_answered")) {
                self.mine.action_answers.retain(|(i, _)| i != aid);
                self.mine.actions.retain(|a| a["id"].as_str() != Some(aid));
                self.keep();
            }
            return;
        }
        if id == LEARN_DUE {
            if last.get("cards").is_some() { self.mine.learn = last.clone(); self.keep(); }
            return;
        }
        if let Some(lid) = id.strip_prefix(LEARN_ANSWER) {
            let lid: i64 = lid.parse().unwrap_or(-1);
            // taken, or refused for good (card gone, already answered): not sent again; anything else is tried next round
            if last.get("done").is_some() || matches!(last.get("error").and_then(|e| e.as_str()), Some("no_item" | "not_due" | "bad_rating")) {
                self.mine.learn_answers.retain(|(i, _, _)| *i != lid);
                if let Some(c) = self.mine.learn.get_mut("cards").and_then(|c| c.as_array_mut()) { c.retain(|x| x["id"].as_i64() != Some(lid)); }
                self.keep();
            }
            return;
        }
        if let Some(aid) = id.strip_prefix(ATTUNE_ANSWER) {
            // taken ({"done"}), or refused for good (no such card any more): either way it's not sent again
            if last.get("done").is_some() || matches!(last.get("error").and_then(|e| e.as_str()), Some("no_item")) {
                self.mine.attune_answers.retain(|(i, _)| i != aid);
                self.mine.attune_asks.retain(|a| a["id"].as_str() != Some(aid));
                self.keep();
            }
            return;
        }
        // {"result": {state, error, lines}} or {"error": …}
        let p = last.get("result").unwrap_or(last);
        let Some(v) = self.mine.voices.iter_mut().find(|v| v.id == id) else { return };
        match p.get("state").and_then(|s| s.as_str()) {
            Some("done") => {
                v.lines = p["lines"].as_array().cloned().unwrap_or_default();
                v.state = "done".into();
                let text = v.lines.iter().filter_map(|l| l["text"].as_str()).collect::<Vec<_>>().join("\n");
                self.queue.done(id, &text);
            }
            Some("failed") => {
                v.state = "failed".into();
                v.error = p["error"].as_str().unwrap_or("failed").into();
                self.queue.done(id, "");
            }
            Some(_) => v.state = "reading".into(),
            None if p.get("error").and_then(|e| e.as_str()) == Some("not_found") => {
                // removed on the laptop: send the file again (a new id, so the laptop takes it)
                let new = new_id(now);
                self.queue.items.retain(|i| i.id != id);
                self.queue.add(&new, Kind::Voice, &v.name.clone(), v.bytes, v.made_ms);
                v.id = new; v.rec = None; v.state = "waiting".into();
            }
            None => {}
        }
        self.keep();
    }

    /// What `sync` asks for: the libraries ticked on the phone, or (never ticked here) the laptop's own ticks
    /// from Settings → Phone link.
    pub fn sync_body(&self) -> Value {
        if self.mine.chose { json!({ "t": "sync", "libs": self.mine.keep.iter().map(|k| &k.name).collect::<Vec<_>>() }) } else { json!({ "t": "sync" }) }
    }

    /// The laptop's offline copy (`sync` → {"saved": {chats, libs}, "libraries": [names]}): the saved copy is
    /// replaced by the laptop's (it holds both sides' turns); questions not answered yet stay on the phone.
    /// Too big for one reply: the old copy stays.
    pub fn on_sync(&mut self, reply: Vec<Value>, now: u64) -> bool {
        let Some(p) = reply.iter().rev().find(|p| p.get("saved").is_some()) else { return false };
        let Ok(saved) = serde_json::from_value::<Saved>(p["saved"].clone()) else { return false };
        self.saved.chats = saved.chats;
        self.saved.updated_ms = now;
        // libraries that came complete replace the old copy; a kept one that didn't come (removed on the
        // laptop, or not readable now) stays as it was
        for l in saved.libs {
            self.saved.libs.retain(|x| x.name != l.name);
            if !self.mine.keep.iter().any(|k| k.name == l.name) {
                if self.mine.chose { continue; }
                self.mine.keep.push(LibCopy { id: l.name.clone(), name: l.name.clone(), next: None, total: 0 });
            }
            if let Some(k) = self.mine.keep.iter_mut().find(|k| k.name == l.name) { k.total = l.passages.len() as u64; k.next = None; }
            self.saved.libs.push(l);
        }
        *self.index.get_mut().unwrap_or_else(|e| e.into_inner()) = None;
        self.mine.libs_there = p["libraries"].as_array().into_iter().flatten().filter_map(|n| n.as_str()).map(|n| (n.to_string(), n.to_string())).collect();
        self.mine.last_sync_ms = now;
        self.keep();
        true
    }

    /// Keep a library on the phone (U5); it comes whole with the next `sync`. `id` is the library's name.
    pub fn keep_lib(&mut self, id: &str) -> bool {
        if !self.mine.libs_there.iter().any(|(i, _)| i == id) { return false; }
        if !self.mine.keep.iter().any(|k| k.id == id) {
            self.mine.keep.push(LibCopy { id: id.into(), name: id.into(), next: Some(0), total: 0 });
        }
        self.mine.chose = true;
        self.mine.last_sync_ms = 0; // ask for it at the next round
        self.keep();
        true
    }

    pub fn drop_lib(&mut self, id: &str) {
        self.saved.libs.retain(|l| l.name != id);
        *self.index.get_mut().unwrap_or_else(|e| e.into_inner()) = None;
        self.mine.keep.retain(|k| k.id != id);
        self.mine.chose = true;
        self.keep();
    }

    /// Chats for the list: the laptop's copy, plus new chats whose first question is still waiting.
    pub fn chats(&self) -> Vec<Value> {
        let mut out: Vec<Value> = self.saved.chats.iter().map(|c| json!({ "id": c.id, "title": c.title, "updated_ms": c.updated_ms })).collect();
        for a in self.mine.asks.iter().filter(|a| a.chat.is_none() && a.answer.is_none() && a.error.is_none()) {
            out.push(json!({ "id": a.id, "title": a.text.chars().take(40).collect::<String>(), "updated_ms": a.made_ms, "waiting": true }));
        }
        out.sort_by_key(|c| std::cmp::Reverse(c["updated_ms"].as_u64()));
        out
    }

    /// One chat's turns, with the questions still waiting at the end.
    pub fn chat(&self, id: &str) -> Vec<Value> {
        let mut out: Vec<Value> = self.saved.chats.iter().find(|c| c.id == id).map(|c| c.turns.iter().map(|t| json!({ "who": t.who, "text": t.text })).collect()).unwrap_or_default();
        for a in self.mine.asks.iter().filter(|a| (a.chat.as_deref() == Some(id) || a.id == id) && a.answer.is_none()) {
            out.push(json!({ "who": "you", "text": a.text, "waiting": a.error.is_none(), "error": a.error }));
        }
        out
    }

    pub fn search(&self, q: &str, lib: Option<&str>) -> Vec<Hit> {
        let mut idx = self.index.lock().unwrap_or_else(|e| e.into_inner());
        offline::search_in(&self.saved, idx.get_or_insert_with(|| offline::Index::new(&self.saved)), q, lib, 20)
    }

    /// "Waiting to send · 3" and "2 voice notes written · 1 answer ready" (U7).
    pub fn waiting(&self) -> usize { self.queue.open() }
    pub fn tell(&mut self) -> Option<String> { let t = self.queue.tell(); if t.is_some() { self.keep(); } t }
    pub fn state_of(&self, id: &str) -> Option<State> { self.queue.items.iter().find(|i| i.id == id).map(|i| i.state) }
}

/// Put an answered question into the saved copy of its chat (so it shows with no line, before the next sync).
fn add_turns(saved: &mut Saved, chat: &str, q: &str, answer: &str, now: u64) {
    let c = match saved.chats.iter_mut().find(|c| c.id == chat) {
        Some(c) => c,
        None => { saved.chats.push(SavedChat { id: chat.into(), title: q.chars().take(40).collect(), updated_ms: now, turns: vec![] }); saved.chats.last_mut().unwrap() }
    };
    c.turns.push(offline::Turn { who: "you".into(), text: q.into() });
    c.turns.push(offline::Turn { who: "app".into(), text: answer.into() });
    c.updated_ms = c.updated_ms.max(now);
}

/// One round with the laptop: sync (every `sync_every_ms`), send what waits (oldest first), ask how far voice
/// notes are, fetch the next piece of kept libraries. `send` is the real link (or a test's fake laptop).
/// Returns whether the laptop answered at all (`Quiet` when nothing was sent).
pub async fn pump<F, Fut>(core: &std::sync::Mutex<PhoneCore>, now: u64, sync_every_ms: u64, send: F) -> Line
where
    F: Fn(Value) -> Fut,
    Fut: std::future::Future<Output = Result<Vec<Value>, String>>,
{
    let due_sync = { let c = core.lock().unwrap(); now.saturating_sub(c.mine.last_sync_ms) >= sync_every_ms || c.mine.last_sync_ms == 0 };
    let mut line = Line::NoLine;
    let mut tried = due_sync;
    if due_sync {
        let body = core.lock().unwrap().sync_body();
        if let Ok(r) = send(body).await { line = Line::Connected; core.lock().unwrap().on_sync(r, now); }
    }
    // a line again: everything waiting may go now
    if line == Line::Connected { core.lock().unwrap().online(now); }
    let mut sent = 0;
    loop {
        let next = core.lock().unwrap().next_send(now);
        let Some((id, body)) = next else { break };
        tried = true;
        let r = send(body).await;
        if r.is_ok() { line = Line::Connected; }
        let failed = r.is_err();
        core.lock().unwrap().on_reply(&id, r, now);
        sent += 1;
        if failed || sent > 50 { break; } // no line: the rest waits for the next round
    }
    if line == Line::Connected || !due_sync {
        let polls = core.lock().unwrap().polls();
        for (id, body) in polls {
            tried = true;
            let r = send(body).await;
            if r.is_ok() { line = Line::Connected; }
            core.lock().unwrap().on_poll(&id, r, now);
        }
    }
    if tried { line } else { Line::Quiet }
}
