//! Transcriber (Ali's OK TR-U1–U11, 2026-12-07): recordings → text with times, on this laptop.
//!
//! Where things live:
//! - `<app data>/transcripts/<id>/item.json`: one recording: its name, where it came from, its state and its
//!   lines (start, end, text, sure, speaker);
//! - `<app data>/transcripts/<id>/sound.wav`: the sound as the model hears it (16 kHz, one channel), so ▶ on a
//!   line plays that moment even if the original file moves. The original is only read, never changed.
//! - `Documents/Super App/Transcripts/`: what Ali saves (Word, PDF, subtitles, text) (TR-U7).
//!
//! Steps for each recording, one at a time, in the order added (long ones keep going while Ali chats, TR-U3):
//! 1. read the sound: WAV and Opus (WhatsApp/Telegram voice notes) here (`superapp_engine::audio`); anything else
//!    (m4a, mp3, video) by Windows' own reader inside the app window (state `needs_reader`; the screen decodes
//!    it and hands back the sound with `put_sound`);
//! 2. `transcribe.py` cuts it at pauses and asks the speech model for each piece; every line arrives as soon as
//!    it is written ("transcriber" events) with "sure" from the model's own word scores.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

/// A 3-hour recording at CPU speed can take long; the helper is stopped only if it says nothing at all.
const WAIT: Duration = Duration::from_secs(6 * 60 * 60);
/// Sound kinds offered in the picker. Others dropped on the screen are tried too (Windows may read them).
pub const SOUND_ENDS: [&str; 16] = ["opus", "ogg", "oga", "wav", "m4a", "mp3", "aac", "mp4", "m4v", "mov", "webm", "mkv", "flac", "wma", "amr", "caf"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Line {
    pub start: f64,
    pub end: f64,
    pub text: String,
    /// false: the model's own word scores were low → coral with ▶ (TR-U11)
    #[serde(default = "yes")]
    pub sure: bool,
    #[serde(default)]
    pub language: String,
    /// "Speaker 1"… once speaker names are installed (TR-U6); empty before
    #[serde(default)]
    pub speaker: String,
    /// N-E (U1): numbers of the words (split on spaces) the model gave under a 42 % chance → coloured coral
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub doubt: Vec<usize>,
}

impl Line {
    /// N-E (U5): a line to check = a thin coral edge (the line rule) or at least one coloured word.
    pub fn to_check(&self) -> bool { !self.sure || !self.doubt.is_empty() }
}
fn yes() -> bool { true }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Item {
    pub id: String,
    pub name: String,
    /// the original file (only read)
    pub source: String,
    /// screen | chat | record | whatsapp
    pub from: String,
    pub added_ms: u64,
    /// waiting | needs_reader | reading | done | failed
    pub state: String,
    /// broken | wav_kind_not_read | not_sound | no_model | engine | slow | stopped | ...
    #[serde(default)]
    pub error: String,
    #[serde(default)]
    pub seconds: f64,
    /// how far the model has written (seconds of sound)
    #[serde(default)]
    pub done_s: f64,
    /// the file ended in the middle: what was there is written, the end is missing
    #[serde(default)]
    pub cut_short: bool,
    #[serde(default)]
    pub lines: Vec<Line>,
    /// speaker label → the name Ali gave it (TR-U5: renamed everywhere)
    #[serde(default)]
    pub names: std::collections::BTreeMap<String, String>,
    /// Summary / To do / Translate, once asked (kept so they open at once next time)
    #[serde(default)]
    pub tabs: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub model: String,
    /// JS3 (U3): the dialect Jais-ASR heard ("egyptian", "formal"); empty for English / Qwen3-ASR notes
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub dialect: String,
    /// the tabs' checks: points not confirmed by code and the source they were written from (TR-U5)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tabs_info: BTreeMap<String, crate::tabs::Tab>,
    /// TR-U6: naming the speakers didn't work (the text is kept, without names): a short code
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub names_error: String,
}

/// The list on the screen: no lines (they can be long).
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ItemView {
    pub id: String,
    pub name: String,
    pub from: String,
    pub added_ms: u64,
    pub state: String,
    pub error: String,
    pub seconds: f64,
    pub done_s: f64,
    pub cut_short: bool,
    pub lines: usize,
    pub unsure: usize,
    pub speakers: usize,
    /// JS3 (U3): which model wrote it, and the dialect label
    pub model: String,
    pub dialect: String,
}

impl Item {
    pub fn view(&self) -> ItemView {
        let mut sp: Vec<&str> = self.lines.iter().map(|l| l.speaker.as_str()).filter(|s| !s.is_empty()).collect();
        sp.sort();
        sp.dedup();
        ItemView {
            id: self.id.clone(),
            name: self.name.clone(),
            from: self.from.clone(),
            added_ms: self.added_ms,
            state: self.state.clone(),
            error: self.error.clone(),
            seconds: self.seconds,
            done_s: self.done_s,
            cut_short: self.cut_short,
            lines: self.lines.len(),
            unsure: self.lines.iter().filter(|l| l.to_check()).count(),
            speakers: sp.len(),
            model: self.model.clone(),
            dialect: self.dialect.clone(),
        }
    }
}

/// transcribe.py next to the app (or in the source folder while developing).
pub fn find_script(exe_dir: Option<PathBuf>) -> Option<PathBuf> {
    [
        std::env::var_os("SUPERAPP_TRANSCRIBE").map(PathBuf::from),
        exe_dir.map(|d| d.join("sidecar").join("transcribe").join("transcribe.py")),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("transcribe").join("transcribe.py")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_file())
}

/// A name for a file on the screen: its own name without the ending ("Site call 07-12.m4a" → "Site call 07-12").
pub fn name_of(p: &Path) -> String {
    p.file_stem().and_then(|s| s.to_str()).unwrap_or("Recording").trim().to_string()
}

/// A safe file name for saving (Windows refuses <>:"/\|?* and names ending in a dot or space).
pub fn safe_file_name(name: &str) -> String {
    let s: String = name.chars().map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() { '_' } else { c }).collect();
    // shortened first, then trimmed: a cut can land on a space or a dot (Windows refuses names ending in them)
    let s: String = s.trim().chars().take(120).collect();
    let s = s.trim().trim_end_matches(['.', ' ']).trim().to_string();
    if s.is_empty() { "Transcript".into() } else { s }
}

pub struct TranscriberDesk {
    pub python: PathBuf,
    pub script: PathBuf,
    /// <app data>/transcripts
    pub root: PathBuf,
    /// Documents/Super App/Transcripts
    pub docs: PathBuf,
    queue: Mutex<VecDeque<String>>,
    /// one change to an item's file at a time
    lock: Mutex<()>,
    /// the id being written now ("" when idle); Stop sets `stop`
    pub busy: Mutex<String>,
    pub stop: std::sync::atomic::AtomicBool,
    /// how far the one being written is, in seconds of sound (the chat shows it while it waits, TR-U3)
    pub live_s: Mutex<f64>,
}

impl TranscriberDesk {
    pub fn new(python: PathBuf, script: PathBuf, root: PathBuf, docs: PathBuf) -> Self {
        let d = TranscriberDesk { python, script, root, docs, queue: Mutex::new(VecDeque::new()), lock: Mutex::new(()), busy: Mutex::new(String::new()), stop: Default::default(), live_s: Mutex::new(0.0) };
        // after a restart: what was waiting or half-written waits again (from the start: a half item is rewritten)
        for it in d.items() {
            if it.state == "waiting" || it.state == "reading" {
                let mut it = it;
                it.state = "waiting".into();
                it.lines.clear();
                it.done_s = 0.0;
                let _ = d.save(&it);
                d.queue.lock().unwrap().push_back(it.id);
            }
        }
        d
    }

    fn dir(&self, id: &str) -> PathBuf { self.root.join(id) }

    pub fn get(&self, id: &str) -> Option<Item> {
        if id.is_empty() || id.contains(['/', '\\', '.']) { return None; }
        serde_json::from_slice(&std::fs::read(self.dir(id).join("item.json")).ok()?).ok()
    }

    /// Written to a side file first, then renamed: a half-written list is never read.
    pub fn save(&self, it: &Item) -> Result<(), String> {
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let d = self.dir(&it.id);
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let tmp = d.join("item.json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(it).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, d.join("item.json")).map_err(|e| e.to_string())
    }

    /// Newest first.
    pub fn items(&self) -> Vec<Item> {
        let mut v: Vec<Item> = std::fs::read_dir(&self.root).into_iter().flatten().flatten()
            .filter_map(|e| self.get(e.file_name().to_str()?))
            .collect();
        v.sort_by(|a, b| b.added_ms.cmp(&a.added_ms).then(b.id.cmp(&a.id)));
        v
    }

    pub fn views(&self) -> Vec<ItemView> { self.items().iter().map(Item::view).collect() }

    fn new_id(&self, now_ms: u64) -> String {
        let mut k = 0u32;
        loop {
            let id = format!("t{now_ms}{}", if k == 0 { String::new() } else { format!("-{k}") });
            if !self.dir(&id).exists() { return id; }
            k += 1;
        }
    }

    /// TR-U2 / TR-U4: recordings join the queue (the originals are only read).
    pub fn add(&self, paths: &[PathBuf], from: &str, now_ms: u64) -> Vec<Item> {
        let mut out = vec![];
        for p in paths.iter().filter(|p| p.is_file()) {
            let it = Item {
                id: self.new_id(now_ms),
                name: name_of(p),
                source: p.to_string_lossy().to_string(),
                from: from.into(),
                added_ms: now_ms,
                state: "waiting".into(),
                ..Default::default()
            };
            if self.save(&it).is_ok() {
                self.queue.lock().unwrap().push_back(it.id.clone());
                out.push(it);
            }
        }
        out
    }

    /// The next recording to write, if any (the worker takes one at a time).
    pub fn next(&self) -> Option<String> { self.queue.lock().unwrap().pop_front() }

    pub fn queued(&self) -> Vec<String> { self.queue.lock().unwrap().iter().cloned().collect() }

    /// Back in the queue (once).
    pub fn requeue(&self, id: &str) {
        let mut q = self.queue.lock().unwrap();
        if !q.iter().any(|x| x == id) { q.push_back(id.to_string()); }
    }

    /// Step 1: the sound. Ok(true) = ready (sound.wav written); Ok(false) = Windows' own reader is needed
    /// (state needs_reader: the screen decodes it, then `put_sound`).
    pub fn read_sound(&self, it: &mut Item) -> Result<bool, String> {
        let bytes = std::fs::read(&it.source).map_err(|_| "not_found".to_string())?;
        // Ogg Opus (WhatsApp, Telegram): the window's reader (WebView2 = the official Opus library) reads it; the
        // pure-Rust reader differed from the official one in 48 of 9,609 test files (0.5 %, bursts of damaged sound,
        // mostly with error protection "FEC" on, measured 2026-12-07), so here it only tells whether the file was
        // cut short, and is the backup if the window can't read the file (see `reader_failed`).
        if superapp_engine::audio::kind(&bytes) == superapp_engine::audio::Kind::OggOpus {
            it.cut_short = superapp_engine::audio::decode(&bytes).map(|d| d.cut_short).unwrap_or(false);
            return Ok(false);
        }
        match superapp_engine::audio::decode(&bytes) {
            Ok(d) => {
                it.cut_short = d.cut_short;
                self.write_sound(it, &d.samples)?;
                Ok(true)
            }
            Err(superapp_engine::audio::AudioError::NeedsSystemReader) => Ok(false),
            Err(e) => Err(e.code().to_string()),
        }
    }

    fn write_sound(&self, it: &mut Item, samples: &[f32]) -> Result<(), String> {
        it.seconds = (samples.len() as f64 / superapp_engine::audio::RATE as f64 * 100.0).round() / 100.0;
        if samples.len() < superapp_engine::audio::RATE as usize / 5 { return Err("no_sound".into()); }
        std::fs::create_dir_all(self.dir(&it.id)).map_err(|e| e.to_string())?;
        std::fs::write(self.dir(&it.id).join("sound.wav"), superapp_engine::audio::wav16(samples)).map_err(|e| e.to_string())
    }

    /// The screen read a file Windows' way and hands back 16 kHz mono 16-bit WAV bytes.
    pub fn put_sound(&self, id: &str, wav: &[u8]) -> Result<Item, String> {
        let mut it = self.get(id).ok_or("unknown")?;
        if it.state != "needs_reader" { return Err("not_waiting".into()); }
        let d = superapp_engine::audio::decode(wav).map_err(|e| e.code().to_string());
        match d.and_then(|d| self.write_sound(&mut it, &d.samples)) {
            Ok(()) => { it.state = "waiting".into(); self.save(&it)?; self.requeue(&it.id); }
            Err(e) => { it.state = "failed".into(); it.error = e; self.save(&it)?; }
        }
        Ok(it)
    }

    /// The screen couldn't read it. Ogg Opus: the pure-Rust reader is the backup (a voice note cut short in a
    /// way the window refuses is still read up to where it stops). Anything else: not a sound file Windows knows.
    pub fn reader_failed(&self, id: &str) -> Result<Item, String> {
        let mut it = self.get(id).ok_or("unknown")?;
        if it.state != "needs_reader" { return Err("not_waiting".into()); }
        let bytes = std::fs::read(&it.source).unwrap_or_default();
        let backup = (superapp_engine::audio::kind(&bytes) == superapp_engine::audio::Kind::OggOpus)
            .then(|| superapp_engine::audio::decode(&bytes));
        match backup {
            Some(Ok(d)) => {
                it.cut_short = d.cut_short;
                match self.write_sound(&mut it, &d.samples) {
                    Ok(()) => { it.state = "waiting".into(); self.save(&it)?; self.requeue(&it.id); }
                    Err(e) => { it.state = "failed".into(); it.error = e; self.save(&it)?; }
                }
            }
            Some(Err(e)) => { it.state = "failed".into(); it.error = e.code().into(); self.save(&it)?; }
            None => { it.state = "failed".into(); it.error = "not_sound".into(); self.save(&it)?; }
        }
        Ok(it)
    }

    /// Step 2: write it. `on_line` hears every progress line from the helper.
    /// JS3: with `jais` (its engine's port), Arabic notes are written by Jais-ASR (the helper decides from the
    /// first piece, U2); `it.model` and `it.dialect` then say which model wrote it and the dialect it heard.
    pub fn write(&self, it: &mut Item, port: u16, jais: Option<u16>, on_line: &mut dyn FnMut(&Value)) -> Result<(), String> {
        let mut spec = json!({ "op": "transcribe", "path": self.dir(&it.id).join("sound.wav").to_string_lossy(),
            "engine": format!("http://127.0.0.1:{port}"), "model": superapp_engine::speech::ID, "progress": true });
        if let Some(j) = jais { spec["jais"] = json!(format!("http://127.0.0.1:{j}")); }
        let mut cmd = crate::code_tool::py_cmd(&self.python);
        cmd.arg(&self.script);
        let r = crate::library_desk::run_lines_until(cmd, &spec.to_string(), WAIT, &self.stop, on_line)?;
        if let Some(e) = r.get("error").and_then(|e| e.as_str()) { return Err(e.to_string()); }
        it.lines = lines_from(&r["pieces"]);
        it.done_s = it.seconds;
        it.model = if r["model"] == "jais" { superapp_engine::speech::jais().name } else { superapp_engine::speech::model().name };
        it.dialect = r["dialect"].as_str().unwrap_or("").to_string();
        Ok(())
    }

    /// TR-U4: out of the Transcriber only (the screen asked first). The original file is never touched.
    pub fn remove(&self, id: &str) -> Result<(), String> {
        let it = self.get(id).ok_or("unknown")?;
        if *self.busy.lock().unwrap() == it.id { return Err("busy".into()); }
        self.queue.lock().unwrap().retain(|q| q != id);
        std::fs::remove_dir_all(self.dir(id)).map_err(|e| e.to_string())
    }

    /// TR-U5: a speaker's name, everywhere in this recording.
    pub fn rename_speaker(&self, id: &str, label: &str, name: &str) -> Result<Item, String> {
        let mut it = self.get(id).ok_or("unknown")?;
        let name = name.trim();
        if name.is_empty() { it.names.remove(label); } else { it.names.insert(label.to_string(), name.chars().take(60).collect()); }
        self.save(&it)?;
        Ok(it)
    }

    pub fn sound_path(&self, id: &str) -> Option<PathBuf> {
        self.get(id).map(|it| self.dir(&it.id).join("sound.wav")).filter(|p| p.is_file())
    }
}

/// The helper's pieces → lines (anything odd is left out, never guessed).
pub fn lines_from(v: &Value) -> Vec<Line> {
    v.as_array().into_iter().flatten().filter_map(|p| {
        let text = p["text"].as_str()?.trim().to_string();
        if superapp_engine::speech::is_empty_text(&text) { return None; }
        let n = text.split_whitespace().count();
        let mut doubt: Vec<usize> = p["doubt"].as_array().into_iter().flatten().filter_map(|i| i.as_u64())
            .map(|i| i as usize).filter(|&i| i < n).collect();
        doubt.sort_unstable();
        doubt.dedup();
        Some(Line {
            start: p["start"].as_f64()?,
            end: p["end"].as_f64()?,
            text,
            sure: p["sure"].as_bool().unwrap_or(true),
            language: p["language"].as_str().unwrap_or("").to_string(),
            speaker: p["speaker"].as_str().unwrap_or("").to_string(),
            doubt, // only word numbers that exist in this text (never past the end), in order, once each
        })
    }).collect()
}

/// 00:01:02,345 (subtitles) or 1:02 (the screen and Word).
pub fn stamp(s: f64, srt: bool) -> String {
    let ms = (s.max(0.0) * 1000.0).round() as u64;
    let (h, m, sec, rest) = (ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000);
    if srt { format!("{h:02}:{m:02}:{sec:02},{rest:03}") } else if h > 0 { format!("{h}:{m:02}:{sec:02}") } else { format!("{m}:{sec:02}") }
}

/// The speaker as shown: Ali's name for it, else its label.
pub fn who(it: &Item, l: &Line) -> String {
    it.names.get(&l.speaker).cloned().unwrap_or_else(|| l.speaker.clone())
}

/// TR-U7: subtitles (SRT).
pub fn srt(it: &Item) -> String {
    it.lines.iter().enumerate().map(|(i, l)| {
        let w = who(it, l);
        format!("{}\n{} --> {}\n{}{}\n\n", i + 1, stamp(l.start, true), stamp(l.end, true), if w.is_empty() { String::new() } else { format!("{w}: ") }, l.text)
    }).collect()
}

/// TR-U7: plain text with times (also what goes into a library and what the AI reads for Summary / To do).
pub fn text(it: &Item) -> String {
    let mut s = format!("{}\n\n", it.name);
    for l in &it.lines {
        let w = who(it, l);
        s.push_str(&format!("[{}] {}{}\n", stamp(l.start, false), if w.is_empty() { String::new() } else { format!("{w}: ") }, l.text));
    }
    s
}

/// TR-U7: Word or PDF through the app's file maker (the same look as every Word/PDF the app makes): the name,
/// then one row per line (time, who, text), then To do if it was asked. Arabic transcripts are right to left.
/// The recording as the tabs' source: "[0:13] Hany: words".
pub fn tab_source(it: &Item) -> Vec<crate::tabs::Src> {
    it.lines.iter().map(|l| crate::tabs::Src { at: stamp(l.start, false), who: who(it, l), text: l.text.clone() }).collect()
}

pub fn file_spec(it: &Item, kind: &str) -> Value {
    let ar = it.lines.iter().map(|l| l.text.chars().filter(|c| ('\u{0600}'..='\u{06FF}').contains(c)).count()).sum::<usize>()
        > it.lines.iter().map(|l| l.text.chars().filter(|c| c.is_ascii_alphabetic()).count()).sum::<usize>();
    let any_speaker = it.lines.iter().any(|l| !l.speaker.is_empty());
    let mut rows = vec![if any_speaker { json!(["Time", "Who", "Text"]) } else { json!(["Time", "Text"]) }];
    for l in &it.lines {
        let t = stamp(l.start, false);
        rows.push(if any_speaker { json!([t, who(it, l), l.text]) } else { json!([t, l.text]) });
    }
    let mut blocks = vec![
        json!({ "h1": it.name }),
        json!({ "p": format!("{} · {} lines · written on this laptop by {}", stamp(it.seconds, false), it.lines.len(), it.model) }),
        json!({ "table": { "rows": rows, "header": true } }),
    ];
    if let Some(todo) = it.tabs.get("todo").filter(|t| !t.trim().is_empty()) {
        blocks.push(json!({ "h2": "To do" }));
        blocks.push(json!({ "bullets": todo.lines().map(|l| l.trim().trim_start_matches(['-', '•', '*']).trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>() }));
    }
    json!({ "type": kind, "name": safe_file_name(&it.name), "title": it.name, "rtl": ar, "blocks": blocks })
}

// ---------- TR-U2/U3: a recording sent in the chat ----------

/// What the chat shows above the answer: the exact text, written by code from the saved lines (the AI never
/// retypes the transcript, so it can't change a word or a time).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Heard {
    pub id: String,
    pub name: String,
    pub seconds: f64,
    pub lines: Vec<Line>,
    #[serde(default)]
    pub names: BTreeMap<String, String>,
    pub model: String,
    #[serde(default)]
    pub cut_short: bool,
}

impl Heard {
    pub fn of(it: &Item) -> Heard {
        Heard { id: it.id.clone(), name: it.name.clone(), seconds: it.seconds, lines: it.lines.clone(), names: it.names.clone(), model: it.model.clone(), cut_short: it.cut_short }
    }
}

/// The most transcript text given to the model (about 15,000 words); a longer one is cut and the model is told.
pub const HEARD_CHARS: usize = 90_000;

/// What the chat's model is told about a doubtful line: the whole line, or the words the speech model doubted.
fn unsure_tag(l: &Line) -> String {
    if !l.sure { return " (not sure)".into(); }
    let ws: Vec<&str> = l.text.split_whitespace().collect();
    let d: Vec<&str> = l.doubt.iter().filter_map(|&i| ws.get(i).copied()).collect();
    if d.is_empty() { String::new() } else { format!(" (not sure of: {})", d.join(", ")) }
}

/// The note the chat's model gets: the recordings' text with times and speakers, "(not sure)" on doubtful lines,
/// and what to do with it (the user already sees the text, so: answer what they asked, quote times).
pub fn heard_note(heard: &[Heard]) -> String {
    if heard.is_empty() { return String::new(); }
    let mut s = String::from("The user attached recordings. They were written out on this laptop by the speech model, and the full text with times is already shown to the user above your answer: do not repeat it. Answer what the user asked (for example the to-do list, a summary, decisions, who said what) from this text, in the user's language, and give the time of each point like [0:13]. Lines marked (not sure), and words listed after (not sure of:), may be misheard: say so when your answer depends on one. If the user only asked to write it out, reply with one short sentence.\n");
    let mut used = 0usize;
    for h in heard {
        s.push_str(&format!("\nRecording \"{}\" ({}{}):\n", h.name, stamp(h.seconds, false), if h.cut_short { ", the file ends early" } else { "" }));
        for l in &h.lines {
            let w = h.names.get(&l.speaker).cloned().unwrap_or_else(|| l.speaker.clone());
            let line = format!("[{}] {}{}{}\n", stamp(l.start, false), if w.is_empty() { String::new() } else { format!("{w}: ") }, l.text, unsure_tag(l));
            if used + line.chars().count() > HEARD_CHARS {
                s.push_str(&format!("(the rest, from {}, is left out here because it is long; it is in the Transcriber)\n", stamp(l.start, false)));
                return s;
            }
            used += line.chars().count();
            s.push_str(&line);
        }
        if h.lines.is_empty() { s.push_str("(no words were heard)\n"); }
    }
    s
}
