//! Idea inbox (Ali's OK IB1 + IB2, mockups/rest_combined.html): one box for ideas — typed, said (the Transcriber's
//! text), a link or a photo; the AI suggests tags (no folders, like mymind); "Make it a task" adds a reminder through
//! Automations. Kept on the laptop (ideas.json + ideas/photos); nothing leaves it.
//! The checks are here (tested): an idea has text or a photo, at most 6 tags of 1–24 letters (cleaned, no repeats),
//! a photo must really be a JPEG or PNG and at most 10 MB.

use crate::local_model::{AppModel, Model};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Idea {
    pub id: String,
    pub text: String,
    pub tags: Vec<String>,
    #[serde(default)] pub link: String,
    #[serde(default)] pub photo: String,      // file name in ideas/photos
    pub made: String,                         // UTC, RFC 3339
    #[serde(default)] pub task: Option<Value>, // {at, text} once made a task
}

pub const MAX_TEXT: usize = 2000;
pub const MAX_PHOTO: usize = 10_000_000;

/// Tags as kept: trimmed, inner spaces squeezed, "#" dropped, 1–24 letters, no repeats (ignoring case), at most 6.
pub fn clean_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for t in tags {
        let t = t.trim().trim_start_matches('#').split_whitespace().collect::<Vec<_>>().join(" ");
        let n = t.chars().count();
        if n == 0 || n > 24 || t.chars().any(|c| c.is_control()) { continue; }
        if out.iter().any(|o| o.to_lowercase() == t.to_lowercase()) { continue; }
        out.push(t);
        if out.len() == 6 { break; }
    }
    out
}

/// The picture kinds an idea's photo may be (by its first bytes, not its name).
pub fn is_picture(b: &[u8]) -> bool { b.starts_with(&[0xFF, 0xD8, 0xFF]) || b.starts_with(b"\x89PNG\r\n\x1a\n") }

/// Why an idea can't be saved ("" = it can).
pub fn idea_problem(text: &str, link: &str, photo: Option<&[u8]>) -> &'static str {
    let t = text.trim();
    if t.is_empty() && link.trim().is_empty() && photo.is_none() { return "empty"; }
    if t.chars().count() > MAX_TEXT { return "too_long"; }
    if !link.trim().is_empty() && !(link.trim().starts_with("https://") || link.trim().starts_with("http://")) { return "not_a_link"; }
    if let Some(p) = photo {
        if p.len() > MAX_PHOTO { return "photo_too_big"; }
        if !is_picture(p) { return "not_a_picture"; }
    }
    ""
}

pub struct IdeasDesk { pub dir: PathBuf, pub lock: Mutex<()> }
impl IdeasDesk {
    fn file(&self) -> PathBuf { self.dir.join("ideas.json") }
    pub fn list(&self) -> Vec<Idea> { std::fs::read(self.file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    fn keep(&self, v: &[Idea]) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        crate::phone_app::write_atomic(&self.file(), &serde_json::to_vec(v).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    }
    pub fn add(&self, text: &str, link: &str, tags: &[String], photo: Option<&[u8]>, now: &str) -> Result<Idea, String> {
        let p = idea_problem(text, link, photo);
        if !p.is_empty() { return Err(p.into()); }
        let _one = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut v = self.list();
        let id = format!("i{}", v.iter().filter_map(|i| i.id.trim_start_matches('i').parse::<u64>().ok()).max().unwrap_or(0) + 1);
        let mut photo_name = String::new();
        if let Some(b) = photo {
            let d = self.dir.join("ideas").join("photos");
            std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
            photo_name = format!("{id}.{}", if b.starts_with(&[0xFF, 0xD8]) { "jpg" } else { "png" });
            crate::phone_app::write_atomic(&d.join(&photo_name), b).map_err(|e| e.to_string())?;
        }
        let idea = Idea { id, text: text.trim().into(), tags: clean_tags(tags), link: link.trim().into(), photo: photo_name, made: now.into(), task: None };
        v.push(idea.clone());
        self.keep(&v)?;
        Ok(idea)
    }
    pub fn set_tags(&self, id: &str, tags: &[String]) -> Result<(), String> {
        let _one = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut v = self.list();
        let i = v.iter_mut().find(|i| i.id == id).ok_or("no_idea")?;
        i.tags = clean_tags(tags);
        self.keep(&v)
    }
    pub fn delete(&self, id: &str) -> Result<(), String> {
        let _one = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut v = self.list();
        let Some(k) = v.iter().position(|i| i.id == id) else { return Err("no_idea".into()) };
        let gone = v.remove(k);
        if !gone.photo.is_empty() { let _ = std::fs::remove_file(self.dir.join("ideas").join("photos").join(&gone.photo)); }
        self.keep(&v)
    }
    pub fn mark_task(&self, id: &str, at: &str, text: &str) -> Result<(), String> {
        let _one = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut v = self.list();
        let i = v.iter_mut().find(|i| i.id == id).ok_or("no_idea")?;
        i.task = Some(json!({ "at": at, "text": text }));
        self.keep(&v)
    }
    pub fn photo(&self, name: &str) -> Option<Vec<u8>> {
        if name.contains(['/', '\\']) || name.contains("..") { return None; }
        std::fs::read(self.dir.join("ideas").join("photos").join(name)).ok()
    }
}

fn now() -> String { chrono_now() }
fn chrono_now() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    // RFC 3339 in UTC from seconds (no extra library): days → civil date (Howard Hinnant's algorithm)
    let (days, rem) = ((s / 86_400) as i64, s % 86_400);
    let z = days + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

#[tauri::command]
pub fn ideas_list(desk: tauri::State<'_, IdeasDesk>) -> Vec<Idea> { desk.list() }
#[tauri::command]
pub fn ideas_add(desk: tauri::State<'_, IdeasDesk>, text: String, link: String, tags: Vec<String>, photo_b64: Option<String>) -> Result<Idea, String> {
    use base64::Engine;
    let photo = match photo_b64 {
        Some(b) if b.len() > MAX_PHOTO * 2 => return Err("photo_too_big".into()),
        Some(b) => Some(base64::engine::general_purpose::STANDARD.decode(b.trim()).map_err(|_| "not_a_picture".to_string())?),
        None => None,
    };
    desk.add(&text, &link, &tags, photo.as_deref(), &now())
}
#[tauri::command]
pub fn ideas_tags(desk: tauri::State<'_, IdeasDesk>, id: String, tags: Vec<String>) -> Result<(), String> { desk.set_tags(&id, &tags) }
#[tauri::command]
pub fn ideas_delete(desk: tauri::State<'_, IdeasDesk>, id: String) -> Result<(), String> { desk.delete(&id) }
#[tauri::command]
pub fn ideas_photo(desk: tauri::State<'_, IdeasDesk>, name: String) -> Option<String> {
    use base64::Engine;
    desk.photo(&name).map(|b| base64::engine::general_purpose::STANDARD.encode(b))
}
/// IB2: "Make it a task": a reminder at Ali's local time through Automations (shown wherever he is).
#[tauri::command]
pub fn ideas_task(app: tauri::AppHandle, desk: tauri::State<'_, IdeasDesk>, id: String, at: String, text: String) -> Result<(), String> {
    if text.trim().is_empty() || at.len() < 16 { return Err("needs_date_and_text".into()); }
    crate::auto_desk::request(&app, json!({ "cmd": "remind", "at": at, "text": text }))?;
    desk.mark_task(&id, &at, &text)
}
/// The AI suggests tags (the screen shows them; Ali can change them); the answer is cleaned by `clean_tags`.
#[tauri::command]
pub async fn ideas_suggest(app: tauri::AppHandle, text: String) -> Result<Vec<String>, String> {
    let msgs = json!([
        { "role": "system", "content": "Give 1-4 short topic tags (1-3 words each) for this idea, in the idea's language. Answer with a JSON list of strings only, e.g. [\"cranes\", \"business\"]." },
        { "role": "user", "content": text.chars().take(1500).collect::<String>() },
    ]);
    let m = crate::local_model::msgs_of(&msgs);
    let ans = tauri::async_runtime::spawn_blocking(move || AppModel(app).ask("ideas", &m, 120, &AtomicBool::new(false))).await.map_err(|e| e.to_string())??;
    let s = ans.find('[').and_then(|a| ans[a..].find(']').map(|b| &ans[a..=a + b])).unwrap_or("[]");
    Ok(clean_tags(&serde_json::from_str::<Vec<String>>(s).unwrap_or_default()))
}
