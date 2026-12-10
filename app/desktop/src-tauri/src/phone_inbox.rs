//! Photos and files from the phone (Ali's PF1–PF9, OK 2026-12-08): the laptop side.
//!
//! - `photo` {id, name, data, small, batch, site, choice, n, i, made_ms, exif?}: one photo of a batch. It is kept in
//!   Documents/Super App/Phone/<date> <site>/ as "NN name". Away from home the smaller copy comes first and the
//!   original later replaces it (D5). When every photo of the batch is there, the batch's choice is done once:
//!   `report` → one PDF (cover + a page per photo), `library` → the same PDF added to the library "Sites" (its words
//!   read by the scanned-pages reader when that add-on is installed), `save` → kept as they are, `ask` → kept, and
//!   the note says the picture model is missing (PF2). The PDF is made again once, when all the originals are in.
//!   Answer: {"got": "small" | "full", "note"}.
//! - `file` {id, name, data}: one file → Documents/Super App/Phone/Files (never replaces one already there). It is
//!   only saved: nothing opens or runs by itself. Answer: {"got": "full", "note": "saved:<name>"}.
//!
//! What the phone sent is listed under "Arrived from the phone" (phone/batches.json, phone/files.json).
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The biggest photo or file (PF9).
pub const MAX_FILE: usize = superapp_phonelink::phone_side::MAX_FILE;
/// The most photos in one batch (one report has at most this many pages of photos).
pub const MAX_PHOTOS: u32 = superapp_phonelink::phone_side::MAX_PHOTOS;
/// The library the "Library" choice adds to (PF4).
pub const SITES: &str = "Sites";

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Pic {
    /// 1 … n, the photo's place in the batch
    pub i: u32,
    pub name: String,
    pub path: String,
    /// the original (false: the smaller copy, the original is still to come)
    pub full: bool,
    /// the original's EXIF (base64) sent with the smaller copy, which has none of its own
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exif: Option<String>,
    pub bytes: u64,
}

/// One batch of photos and what was done with it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Batch {
    pub batch: String,
    pub site: String,
    pub choice: String,
    pub n: u32,
    /// when the phone took them in (the report says "sent …" for photos with no time of their own)
    pub made_ms: u64,
    pub added_ms: u64,
    pub folder: String,
    pub photos: Vec<Pic>,
    /// the note the phone is told once every photo is there ("" until then)
    #[serde(default)]
    pub note: String,
    /// the report / library PDF was made from the originals only (no smaller copy left in it)
    #[serde(default)]
    pub made_full: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pdf: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book: Option<i64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct InFile { pub id: String, pub name: String, pub path: String, pub bytes: u64, pub added_ms: u64,
    /// SH2: where Ali sent it from the phone ("save" for older phones and older lists)
    #[serde(default)] pub dest: String }

/// What the photo and file arms need from the app (the report printer and the library); tests give stand-ins.
pub trait Makers {
    /// photo_report.py: {title, site, date, out, photos} → {ok, path, pages} | {ok: false, refused}
    fn photo_report(&self, spec: &Value) -> Result<Value, String>;
    /// add `pdf` to the library named `lib` (made if missing), after taking `old` out of it; the new book's id
    fn to_library(&self, lib: &str, pdf: &Path, old: Option<i64>) -> Result<i64, String>;
    /// a picture model is installed (PF2: "Ask about it")
    fn picture_model(&self) -> bool;
    /// SH2: a voice or audio file sent "to the Transcriber"
    fn to_transcriber(&self, _path: &Path) -> Result<(), String> { Err("not_yet".into()) }
}

/// SH2 library for files sent from the phone (photos have "Sites").
pub const PHONE_FILES: &str = "From the phone";

/// SH2 (Ali's OK 2026-12-10): what kind of file it is, by its name's ending (the same rule as mobile.ts `fileKind`).
pub fn file_kind(name: &str) -> &'static str {
    let e = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    match e.as_str() {
        "pdf" => "pdf",
        "opus" | "ogg" | "m4a" | "mp3" | "wav" | "aac" | "amr" | "flac" | "3gp" => "audio",
        "doc" | "docx" | "txt" | "md" | "rtf" | "odt" | "xls" | "xlsx" | "csv" | "ppt" | "pptx" => "doc",
        _ => "other",
    }
}
/// The places a file of this kind may go, the first is offered first (the same list as mobile.ts `fileDests`).
pub fn file_dests(name: &str) -> &'static [&'static str] {
    match file_kind(name) {
        "pdf" => &["pdf", "library", "ask", "save"],
        "audio" => &["transcriber", "ask", "save"],
        "doc" => &["library", "ask", "save"],
        _ => &["ask", "save"],
    }
}
/// The place asked, when this kind of file may go there; else "save" (an older phone sends none: never refused).
pub fn file_dest(name: &str, asked: &str) -> &'static str {
    file_dests(name).iter().find(|d| **d == asked).copied().unwrap_or("save")
}

/// What the bytes are: an image the report can show (JPEG, PNG, WebP, GIF), else None.
pub fn image_kind(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) { return Some("jpg"); }
    if b.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) { return Some("png"); }
    if b.len() >= 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" { return Some("webp"); }
    if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") { return Some("gif"); }
    None
}

/// The last part of a path the phone sent ("../../a.jpg" → "a.jpg").
pub fn base_name(name: &str) -> &str { name.rsplit(['/', '\\']).next().unwrap_or("") }

/// A name that is safe on Windows: reserved characters (/ \\ : * ? " < > |) become spaces, no hidden direction
/// marks, no trailing dots or spaces, no device names. "Giza/plant" → "Giza plant" (nothing typed is lost).
pub fn safe_name(name: &str, or: &str) -> String {
    let n: String = name.chars().filter(|c| !c.is_control() || c.is_whitespace())
        .filter(|c| !matches!(*c, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}'))
        .map(|c| if "\\/:*?\"<>|".contains(c) { ' ' } else { c }).collect();
    let n: String = n.split_whitespace().collect::<Vec<_>>().join(" ");
    let n = n.trim_matches(|c: char| c == '.' || c == ' ').to_string();
    let n: String = n.chars().take(100).collect::<String>().trim_end_matches(['.', ' ']).to_string();
    if n.is_empty() { return or.into(); }
    let up = n.split('.').next().unwrap_or("").trim().to_uppercase();
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&up.as_str())
        || ((up.starts_with("COM") || up.starts_with("LPT")) && up.len() == 4 && up.as_bytes()[3].is_ascii_digit());
    if device { format!("_{n}") } else { n }
}

/// `dir/name`, or `dir/stem (2).ext` … when that is taken: never replaces a file already there.
pub fn unique(dir: &Path, name: &str, taken: &dyn Fn(&Path) -> bool) -> PathBuf {
    let p = Path::new(name);
    let stem = p.file_stem().and_then(|x| x.to_str()).unwrap_or("file");
    let ext = p.extension().and_then(|x| x.to_str()).map(|e| format!(".{e}")).unwrap_or_default();
    let mut path = dir.join(name);
    let mut k = 2;
    while taken(&path) { path = dir.join(format!("{stem} ({k}){ext}")); k += 1; }
    path
}

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = path.parent() { std::fs::create_dir_all(d)?; }
    let tmp = path.with_extension(format!("{}.part", path.extension().and_then(|e| e.to_str()).unwrap_or("")));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

/// The phone folder's records (phone/batches.json, phone/files.json) and Documents/Super App/Phone.
pub struct Inbox { pub state: PathBuf, pub docs: PathBuf }

impl Inbox {
    pub fn batches(&self) -> Vec<Batch> { read_json(&self.state.join("batches.json")) }
    pub fn files(&self) -> Vec<InFile> { read_json(&self.state.join("files.json")) }
    fn keep_batches(&self, b: &[Batch]) -> Result<(), String> { write_json(&self.state.join("batches.json"), b) }
    fn keep_files(&self, f: &[InFile]) -> Result<(), String> { write_json(&self.state.join("files.json"), f) }
    fn phone_dir(&self) -> PathBuf { self.docs.join("Phone") }

    /// One photo. Ok(answer) | Err(error code). The caller makes sure the same (id, small) is taken once.
    pub fn photo(&self, body: &Value, bytes: &[u8], mk: &dyn Makers, now: u64) -> Result<Value, &'static str> {
        let s = |k: &str| body.get(k).and_then(|v| v.as_str()).unwrap_or("");
        let u = |k: &str| body.get(k).and_then(|v| v.as_u64());
        let small = body.get("small").and_then(|v| v.as_bool()).unwrap_or(false);
        let (batch, choice) = (s("batch"), s("choice"));
        let site = superapp_phonelink::pairing::clean_text(s("site"));
        let (Some(n), Some(i)) = (u("n"), u("i")) else { return Err("bad") };
        if batch.is_empty() || batch.len() > 80 || site.is_empty() || !superapp_phonelink::phone_side::CHOICES.contains(&choice)
            || n == 0 || n > MAX_PHOTOS as u64 || i == 0 || i > n { return Err("bad"); }
        let (n, i) = (n as u32, i as u32);
        if bytes.is_empty() { return Err("empty"); }
        if bytes.len() > MAX_FILE { return Err("too_big"); }
        image_kind(bytes).ok_or("not_image")?;
        let made_ms = u("made_ms").unwrap_or(now);
        let mut all = self.batches();
        let k = match all.iter().position(|b| b.batch == batch) {
            Some(k) => {
                // the same batch always says the same thing about itself
                if all[k].n != n || all[k].choice != choice || all[k].site != site { return Err("bad"); }
                k
            }
            None => {
                let date = crate::activity_store::local(made_ms).0;
                let base = safe_name(&format!("{date} {site}"), &date);
                let used: Vec<String> = all.iter().map(|b| b.folder.clone()).collect();
                let folder = unique(&self.phone_dir(), &base, &|p| p.exists() || used.iter().any(|u| Path::new(u) == p));
                all.push(Batch { batch: batch.into(), site: site.clone(), choice: choice.into(), n, made_ms, added_ms: now,
                    folder: folder.to_string_lossy().into(), ..Default::default() });
                all.len() - 1
            }
        };
        let b = &mut all[k];
        let had = b.photos.iter().position(|p| p.i == i);
        if small && had.is_some() {
            // the smaller copy came after the original (or twice): the laptop keeps what it has
            return Ok(json!({ "got": "small", "note": b.note }));
        }
        let name = safe_name(&format!("{i:02} {}", safe_name(base_name(s("name")), "Photo.jpg")), "Photo.jpg");
        let path = match had { Some(h) => PathBuf::from(&b.photos[h].path), None => Path::new(&b.folder).join(&name) };
        write_atomic(&path, bytes).map_err(|_| "not_saved")?;
        let exif = body.get("exif").and_then(|v| v.as_str()).filter(|e| e.len() < 256 * 1024).map(str::to_string);
        let pic = Pic { i, name, path: path.to_string_lossy().into(), full: !small, exif: if small { exif } else { None }, bytes: bytes.len() as u64 };
        match had { Some(h) => b.photos[h] = pic, None => b.photos.push(pic) }
        b.photos.sort_by_key(|p| p.i);
        // every photo is there: do the choice once, and make the PDF again once when the last original replaces a copy
        let complete = b.photos.len() as u32 == b.n;
        let all_full = b.photos.iter().all(|p| p.full);
        if complete && (b.note.is_empty() || (all_full && !b.made_full && matches!(b.choice.as_str(), "report" | "library"))) {
            b.note = act(b, mk);
            b.made_full = all_full;
        }
        let note = b.note.clone();
        self.keep_batches(&all).map_err(|_| "not_saved")?;
        Ok(json!({ "got": if small { "small" } else { "full" }, "note": note }))
    }

    /// One file → Phone/Files.
    pub fn file(&self, id: &str, name: &str, bytes: &[u8], dest: &str, mk: &dyn Makers, now: u64) -> Result<Value, &'static str> {
        if bytes.is_empty() { return Err("empty"); }
        if bytes.len() > MAX_FILE { return Err("too_big"); }
        let mut list = self.files();
        let dir = self.phone_dir().join("Files");
        let used: Vec<String> = list.iter().map(|f| f.path.to_lowercase()).collect();
        let path = unique(&dir, &safe_name(base_name(name), "File"), &|p| p.exists() || used.contains(&p.to_string_lossy().to_lowercase()));
        write_atomic(&path, bytes).map_err(|_| "not_saved")?;
        let fname = path.file_name().and_then(|x| x.to_str()).unwrap_or("File").to_string();
        let dest = file_dest(&fname, dest);
        list.push(InFile { id: id.into(), name: fname.clone(), path: path.to_string_lossy().into(), bytes: bytes.len() as u64, added_ms: now, dest: dest.into() });
        self.keep_files(&list).map_err(|_| "not_saved")?;
        // SH2: the choice made on the phone, done now (the file is saved either way)
        let note = match dest {
            "library" => match mk.to_library(PHONE_FILES, &path, None) { Ok(_) => format!("library:{PHONE_FILES}"), Err(_) => format!("saved:{fname}|library_failed") },
            "transcriber" => match mk.to_transcriber(&path) { Ok(()) => format!("transcriber:{fname}"), Err(_) => format!("saved:{fname}|transcriber_failed") },
            "pdf" => format!("pdf:{fname}"),
            "ask" => format!("ask:{fname}"),
            _ => format!("saved:{fname}"),
        };
        Ok(json!({ "got": "full", "note": note }))
    }
}

/// The batch's choice, done now that every photo is there. The note the phone shows.
fn act(b: &mut Batch, mk: &dyn Makers) -> String {
    let folder_name = Path::new(&b.folder).file_name().and_then(|x| x.to_str()).unwrap_or("").to_string();
    match b.choice.as_str() {
        "save" => format!("saved:{folder_name}"),
        "ask" => if mk.picture_model() { format!("saved:{folder_name}") } else { "no_picture_model".into() },
        _ => {
            let date = crate::activity_store::local(b.made_ms).0;
            let out = Path::new(&b.folder).join(safe_name(&format!("{date} {} report.pdf", b.site), "report.pdf"));
            let spec = json!({
                "title": format!("{} — site report", b.site), "site": b.site, "date": date, "out": out.to_string_lossy(),
                "photos": b.photos.iter().map(|p| json!({ "path": p.path, "exif": p.exif, "sent_ms": b.made_ms })).collect::<Vec<_>>(),
            });
            match mk.photo_report(&spec) {
                Ok(r) if r["ok"] == true => {
                    b.pdf = out.to_string_lossy().into();
                    let file = out.file_name().and_then(|x| x.to_str()).unwrap_or("").to_string();
                    if b.choice == "library" {
                        match mk.to_library(SITES, &out, b.book) {
                            Ok(book) => { b.book = Some(book); format!("library:{SITES}") }
                            Err(_) => format!("report:{file}|library_failed"),
                        }
                    } else { format!("report:{file}") }
                }
                Ok(r) => format!("report_failed:{}", r["refused"].as_str().unwrap_or("failed")),
                Err(_) => "report_failed:pdf_engine".into(),
            }
        }
    }
}

fn read_json<T: serde::de::DeserializeOwned + Default>(p: &Path) -> T {
    std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}
fn write_json<T: Serialize + ?Sized>(p: &Path, v: &T) -> Result<(), String> {
    let t = serde_json::to_vec_pretty(v).map_err(|e| e.to_string())?;
    write_atomic(p, &t).map_err(|e| e.to_string())
}

/// B4: the files an answer made (a made file, the new copies of Ali's own files, what the code saved), to go back
/// with it. Only files that are there and at most 22 MB each, while the message stays under the link's limit;
/// the rest are named in "files_left".
pub fn made_paths(t: &crate::chats::SavedTurn) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for n in &t.tools {
        if let Some(f) = &n.file { if !f.path.is_empty() { v.push(f.path.clone()); } }
        if let Some(o) = &n.own { v.extend(o.made.iter().filter(|m| !m.path.is_empty()).map(|m| m.path.clone())); }
        if let Some(c) = &n.code { v.extend(c.saved.iter().cloned()); }
    }
    let mut seen = std::collections::HashSet::new();
    v.retain(|p| seen.insert(p.clone()));
    v
}

pub fn with_files(r: &mut Value, budget: usize) {
    use base64::Engine;
    let Some(paths) = r.as_object_mut().and_then(|o| o.remove("file_paths")) else { return };
    let mut left = budget.saturating_sub(r.to_string().len());
    let (mut files, mut not) = (vec![], vec![]);
    for p in paths.as_array().into_iter().flatten().filter_map(|p| p.as_str()) {
        let path = Path::new(p);
        let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("File").to_string();
        let fits = std::fs::symlink_metadata(path).ok().filter(|m| m.is_file()).map(|m| m.len() as usize)
            .filter(|&n| n > 0 && n <= MAX_FILE && n.div_ceil(3) * 4 + name.len() + 64 <= left);
        match fits.and_then(|_| std::fs::read(path).ok()) {
            Some(b) => {
                let data = base64::engine::general_purpose::STANDARD.encode(&b);
                left -= data.len() + name.len() + 64;
                files.push(json!({ "name": name, "data": data }));
            }
            None => not.push(name),
        }
    }
    if !files.is_empty() { r["files"] = json!(files); }
    if !not.is_empty() { r["files_left"] = json!(not); }
}
