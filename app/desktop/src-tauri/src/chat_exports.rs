//! TR-U8–U10 (Ali's OK 2026-12-07; W1 + W2 + W3): a WhatsApp or Telegram chat export becomes one readable record,
//! with each voice note's text in its place.
//!
//! Where things live:
//! - `<app data>/chat_exports/<id>.json`: the record: the chat's messages (as `chat_export.py` read them), and for
//!   each voice note its file, how sure that match is (exact / close / unsure / none), Ali's Right/Wrong, and the
//!   Transcriber item that writes it out;
//! - `<app data>/chat_exports/<id>/media`: a zip's files, unpacked (safely: nothing outside this folder);
//! - Ali's own files (the export, the Voice Notes folder) are only read, never changed or moved.
//!
//! The voice notes are written by the Transcriber's worker like any recording (`from` = "chat:<id>"), so the
//! queue, Stop, restart-safety and the speech model are the same ones; the record shows their lines when done.
use crate::transcriber_desk::{safe_file_name, stamp, Item};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;

/// Opening a big export (a 2 GB zip) is mostly unzipping.
const WAIT: Duration = Duration::from_secs(30 * 60);

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Voice {
    /// the message's number in the chat
    pub n: u64,
    #[serde(default)]
    pub path: Option<String>,
    /// exact | close | unsure | none
    pub how: String,
    /// close / unsure: seconds between the message's time and the file's time
    #[serde(default)]
    pub apart: i64,
    /// Ali's check: "" | right | wrong (wrong: the file is not this voice note, so its text is not used)
    #[serde(default)]
    pub check: String,
    /// the Transcriber item that writes this file out ("" until Ali presses Transcribe)
    #[serde(default)]
    pub item: String,
}

impl Voice {
    /// It has a file that may be used (not marked Wrong).
    pub fn usable(&self) -> bool { self.path.is_some() && self.how != "none" && self.check != "wrong" }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Export {
    pub id: String,
    pub name: String,
    /// whatsapp | telegram
    pub kind: String,
    /// what Ali opened (only read)
    pub source: String,
    pub added_ms: u64,
    #[serde(default)]
    pub messages: Vec<Value>,
    #[serde(default)]
    pub people: Vec<String>,
    /// the export's dates could be read two ways (day/month): the order was guessed
    #[serde(default)]
    pub date_guess: bool,
    #[serde(default)]
    pub voices: Vec<Voice>,
    /// W2: the phone's Voice Notes folder Ali pointed at ("" if none)
    #[serde(default)]
    pub voice_dir: String,
    /// TR-U10: Summary / To do / Decisions, once asked
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tabs: BTreeMap<String, crate::tabs::Tab>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Counts {
    pub exact: usize,
    pub close: usize,
    pub unsure: usize,
    pub none: usize,
    /// marked Wrong by Ali
    pub wrong: usize,
    /// sent to the Transcriber
    pub sent: usize,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct ExportView {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub added_ms: u64,
    pub messages: usize,
    pub people: usize,
    pub first: String,
    pub last: String,
    pub counts: Counts,
}

impl Export {
    pub fn counts(&self) -> Counts {
        let mut c = Counts::default();
        for v in &self.voices {
            if v.check == "wrong" { c.wrong += 1; c.none += 1; continue; }
            match v.how.as_str() { "exact" => c.exact += 1, "close" => c.close += 1, "unsure" => c.unsure += 1, _ => c.none += 1 }
            if !v.item.is_empty() { c.sent += 1; }
        }
        c
    }

    pub fn view(&self) -> ExportView {
        let time = |m: &Value| m["time"].as_str().unwrap_or("").to_string();
        ExportView {
            id: self.id.clone(),
            name: self.name.clone(),
            kind: self.kind.clone(),
            added_ms: self.added_ms,
            messages: self.messages.iter().filter(|m| !m["system"].as_bool().unwrap_or(false)).count(),
            people: self.people.len(),
            first: self.messages.first().map(time).unwrap_or_default(),
            last: self.messages.last().map(time).unwrap_or_default(),
            counts: self.counts(),
        }
    }

    /// The voice notes that still need writing out (usable and not yet sent).
    pub fn to_send(&self) -> Vec<(u64, PathBuf)> {
        self.voices.iter().filter(|v| v.usable() && v.item.is_empty()).filter_map(|v| Some((v.n, PathBuf::from(v.path.clone()?)))).collect()
    }
}

/// The Python helper's answer → the voice notes (bad entries are dropped, never guessed).
pub fn voices_from(v: &Value) -> Vec<Voice> {
    v.as_array().into_iter().flatten().filter_map(|x| {
        let how = x["how"].as_str()?;
        if !["exact", "close", "unsure", "none"].contains(&how) { return None; }
        Some(Voice {
            n: x["n"].as_u64()?,
            path: x["path"].as_str().filter(|p| !p.is_empty()).map(String::from),
            how: how.into(),
            apart: x["apart"].as_i64().unwrap_or(0),
            ..Default::default()
        })
    }).collect()
}

/// W2 again on a record Ali already checked: his Right/Wrong and the written text stay for a voice note whose
/// file did not change; a new file starts fresh.
pub fn keep_checks(old: &[Voice], new: Vec<Voice>) -> Vec<Voice> {
    let by_n: BTreeMap<u64, &Voice> = old.iter().map(|v| (v.n, v)).collect();
    new.into_iter().map(|mut v| {
        if let Some(o) = by_n.get(&v.n) {
            if o.path == v.path && v.path.is_some() {
                v.check = o.check.clone();
                v.item = o.item.clone();
            }
        }
        v
    }).collect()
}

pub struct ExportDesk {
    pub python: PathBuf,
    /// chat_export.py
    pub script: PathBuf,
    /// <app data>/chat_exports
    pub root: PathBuf,
    lock: Mutex<()>,
}

fn ok_id(id: &str) -> bool { !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') }

impl ExportDesk {
    pub fn new(python: PathBuf, script: PathBuf, root: PathBuf) -> Self { ExportDesk { python, script, root, lock: Mutex::new(()) } }

    fn file(&self, id: &str) -> PathBuf { self.root.join(format!("{id}.json")) }
    pub fn media(&self, id: &str) -> PathBuf { self.root.join(id).join("media") }

    pub fn get(&self, id: &str) -> Option<Export> {
        if !ok_id(id) { return None; }
        serde_json::from_slice(&std::fs::read(self.file(id)).ok()?).ok()
    }

    pub fn set_tab(&self, id: &str, kind: &str, tab: crate::tabs::Tab) -> Result<Export, String> {
        let mut e = self.get(id).ok_or("unknown")?;
        e.tabs.insert(kind.into(), tab);
        self.save(&e)?;
        Ok(e)
    }

    pub fn save(&self, e: &Export) -> Result<(), String> {
        if !ok_id(&e.id) { return Err("unknown".into()); }
        let _g = self.lock.lock().unwrap();
        std::fs::create_dir_all(&self.root).map_err(|x| x.to_string())?;
        let tmp = self.root.join(format!("{}.json.tmp", e.id));
        std::fs::write(&tmp, serde_json::to_vec(e).map_err(|x| x.to_string())?).map_err(|x| x.to_string())?;
        std::fs::rename(&tmp, self.file(&e.id)).map_err(|x| x.to_string())
    }

    pub fn list(&self) -> Vec<ExportView> {
        let mut v: Vec<ExportView> = std::fs::read_dir(&self.root).into_iter().flatten().flatten()
            .filter_map(|f| {
                let n = f.file_name().to_str()?.strip_suffix(".json")?.to_string();
                self.get(&n).map(|e| e.view())
            })
            .collect();
        v.sort_by(|a, b| b.added_ms.cmp(&a.added_ms).then(b.id.cmp(&a.id)));
        v
    }

    fn new_id(&self, now_ms: u64) -> String {
        let mut k = 0u32;
        loop {
            let id = format!("c{now_ms}{}", if k == 0 { String::new() } else { format!("-{k}") });
            if !self.file(&id).exists() && !self.root.join(&id).exists() { return id; }
            k += 1;
        }
    }

    fn ask(&self, path: &Path, out: &Path, voice_dir: Option<&Path>) -> Result<Value, String> {
        let mut cmd = Command::new(&self.python);
        cmd.arg("-I").arg(&self.script);
        let spec = json!({ "op": "open", "path": path, "out": out, "voice_dir": voice_dir });
        let r = crate::file_tool::run_json(cmd, &spec.to_string(), WAIT)?;
        if let Some(e) = r.get("error").and_then(|e| e.as_str()) { return Err(e.to_string()); }
        Ok(r)
    }

    /// W1: a zip / folder / .txt / result.json → a new record (nothing kept if it can't be read).
    pub fn open(&self, path: &Path, now_ms: u64) -> Result<Export, String> {
        std::fs::create_dir_all(&self.root).map_err(|x| x.to_string())?;
        let id = self.new_id(now_ms);
        let out = self.media(&id);
        let r = match self.ask(path, &out, None) {
            Ok(r) => r,
            Err(e) => { let _ = std::fs::remove_dir_all(self.root.join(&id)); return Err(e); }
        };
        // a folder or chat file is read where it is; nothing was unpacked for it
        if out.read_dir().map(|mut d| d.next().is_none()).unwrap_or(true) { let _ = std::fs::remove_dir_all(self.root.join(&id)); }
        let e = Export {
            id,
            name: r["name"].as_str().unwrap_or("Chat").to_string(),
            kind: r["kind"].as_str().unwrap_or("whatsapp").to_string(),
            source: path.to_string_lossy().to_string(),
            added_ms: now_ms,
            messages: r["messages"].as_array().cloned().unwrap_or_default(),
            people: r["people"].as_array().into_iter().flatten().filter_map(|p| p.as_str().map(String::from)).collect(),
            date_guess: r["date_guess"].as_bool().unwrap_or(false),
            voices: voices_from(&r["voices"]),
            voice_dir: String::new(),
            tabs: BTreeMap::new(),
        };
        if e.messages.is_empty() { return Err("no_chat".into()); }
        self.save(&e)?;
        Ok(e)
    }

    /// W2: the phone's Voice Notes folder → voice notes with no file of their own are matched by time.
    pub fn with_folder(&self, id: &str, voice_dir: &Path) -> Result<Export, String> {
        let mut e = self.get(id).ok_or("unknown")?;
        if !voice_dir.is_dir() { return Err("not_found".into()); }
        let media = self.media(id);
        // a zip was unpacked once: read the unpacked copy (the zip itself may have moved since)
        let from = if media.is_dir() { media.clone() } else { PathBuf::from(&e.source) };
        let r = self.ask(&from, &media, Some(voice_dir))?;
        e.voices = keep_checks(&e.voices, voices_from(&r["voices"]));
        e.voice_dir = voice_dir.to_string_lossy().to_string();
        self.save(&e)?;
        Ok(e)
    }

    /// W3 Right / Wrong on a matched voice note ("" clears it).
    pub fn check(&self, id: &str, n: u64, check: &str) -> Result<Export, String> {
        if !["", "right", "wrong"].contains(&check) { return Err("kind".into()); }
        let mut e = self.get(id).ok_or("unknown")?;
        let v = e.voices.iter_mut().find(|v| v.n == n).ok_or("unknown")?;
        if v.path.is_none() { return Err("unknown".into()); }
        v.check = check.into();
        self.save(&e)?;
        Ok(e)
    }

    /// The Transcriber items that write the voice notes out (n → item id).
    pub fn set_items(&self, id: &str, sent: &[(u64, String)]) -> Result<Export, String> {
        let mut e = self.get(id).ok_or("unknown")?;
        for (n, item) in sent {
            if let Some(v) = e.voices.iter_mut().find(|v| v.n == *n) { v.item = item.clone(); }
        }
        self.save(&e)?;
        Ok(e)
    }

    /// Remove: the app's own copy only (the record and the unpacked zip). Ali's export and voice notes stay.
    pub fn remove(&self, id: &str) -> Result<Export, String> {
        let e = self.get(id).ok_or("unknown")?;
        let _ = std::fs::remove_dir_all(self.root.join(id));
        std::fs::remove_file(self.file(id)).map_err(|x| x.to_string())?;
        Ok(e)
    }
}

// ---------- W3: the readable record, made by code (every word as in the chat and the transcript) ----------

/// One row of the record.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub time: String,
    pub who: String,
    pub text: String,
}

fn when(t: &str) -> String {
    // "2026-03-14T09:05:00" → "2026-03-14 09:05"
    let t = t.replacen('T', " ", 1);
    t.chars().take(16).collect()
}

/// What a voice note says in the record.
pub fn voice_text(v: Option<&Voice>, item: Option<&Item>) -> String {
    let Some(v) = v.filter(|v| v.usable()) else { return "🎤 Voice note — no file found for it".into() };
    let tag = match (v.how.as_str(), v.check.as_str()) {
        (_, "right") | ("exact", _) => String::new(),
        ("close", _) => format!(" (matched by time, {} s apart)", v.apart),
        _ => " (not sure it is this voice note)".into(),
    };
    match item {
        Some(it) if it.state == "done" && !it.lines.is_empty() => {
            let body = it.lines.iter().map(|l| if l.sure { l.text.clone() } else { format!("{} [not sure]", l.text) }).collect::<Vec<_>>().join(" ");
            format!("🎤 Voice note {}{tag}: {body}", stamp(it.seconds, false))
        }
        Some(it) if it.state == "done" => format!("🎤 Voice note {}{tag}: (no speech)", stamp(it.seconds, false)),
        Some(it) if it.state == "failed" => format!("🎤 Voice note{tag}: could not be written out"),
        Some(_) => format!("🎤 Voice note{tag}: still being written out"),
        None => format!("🎤 Voice note{tag}: not written out yet"),
    }
}

/// Words written with a voice note: Telegram keeps them as the message's text; WhatsApp puts the file's line first
/// ("PTT-….opus (file attached)" / "<Media omitted>") and any words on the next lines.
pub fn caption(kind: &str, text: &str) -> String {
    if kind == "telegram" { return text.trim().to_string(); }
    text.lines().skip(1).collect::<Vec<_>>().join("\n").trim().to_string()
}

/// The whole chat as rows; voice notes carry their text. `items` = the Transcriber's items by id.
pub fn rows(e: &Export, items: &BTreeMap<String, Item>) -> Vec<Row> {
    let by_n: BTreeMap<u64, &Voice> = e.voices.iter().map(|v| (v.n, v)).collect();
    e.messages.iter().map(|m| {
        let n = m["n"].as_u64().unwrap_or(u64::MAX);
        let v = by_n.get(&n).copied();
        let text = if v.is_some() {
            let vt = voice_text(v, v.and_then(|v| items.get(&v.item)));
            let cap = caption(&e.kind, m["text"].as_str().unwrap_or(""));
            if cap.is_empty() { vt } else { format!("{cap}\n{vt}") }
        } else {
            m["text"].as_str().unwrap_or("").to_string()
        };
        Row { time: when(m["time"].as_str().unwrap_or("")), who: m["sender"].as_str().unwrap_or("").to_string(), text }
    }).collect()
}

/// The chat as the tabs' source: "[2026-12-07 10:02] Hany: words" (system lines left out).
pub fn tab_source(e: &Export, items: &BTreeMap<String, Item>) -> Vec<crate::tabs::Src> {
    let sys: std::collections::HashSet<usize> = e.messages.iter().enumerate().filter(|(_, m)| m["system"].as_bool().unwrap_or(false)).map(|(i, _)| i).collect();
    rows(e, items).into_iter().enumerate().filter(|(i, _)| !sys.contains(i)).map(|(_, r)| crate::tabs::Src { at: r.time, who: r.who, text: r.text }).collect()
}

/// Save as text.
pub fn text(e: &Export, items: &BTreeMap<String, Item>) -> String {
    let mut s = format!("{}\n\n", e.name);
    for r in rows(e, items) {
        s.push_str(&format!("[{}] {}{}\n", r.time, if r.who.is_empty() { String::new() } else { format!("{}: ", r.who) }, r.text));
    }
    s
}

/// Save as Word / PDF: the same rows as a table (right-to-left when the chat is mostly Arabic).
pub fn file_spec(e: &Export, items: &BTreeMap<String, Item>, kind: &str) -> Value {
    let rs = rows(e, items);
    let count = |f: fn(char) -> bool| rs.iter().map(|r| r.text.chars().filter(|c| f(*c)).count()).sum::<usize>();
    let ar = count(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) > count(|c| c.is_ascii_alphabetic());
    let mut table = vec![json!(["Time", "Who", "Message"])];
    table.extend(rs.iter().map(|r| json!([r.time, r.who, r.text])));
    let c = e.counts();
    let v = e.view();
    let mut blocks = vec![
        json!({ "h1": e.name }),
        json!({ "p": format!("{} messages · {} people · {} to {} · {} voice notes ({} with no file) · made on this laptop", v.messages, v.people, when(&v.first), when(&v.last), e.voices.len(), c.none) }),
        json!({ "table": { "rows": table, "header": true } }),
    ];
    // To do and Decisions, once asked, and only if they were written from this same text (a stale one is left out)
    let hash = crate::tabs::source_hash(&tab_source(e, items));
    for (kind_, head) in [("todo", "To do"), ("decisions", "Decisions")] {
        let Some(t) = e.tabs.get(kind_).filter(|t| t.source_hash == hash) else { continue };
        let pts: Vec<&str> = t.text.lines().map(|l| l.trim().trim_start_matches("- ").trim()).filter(|l| !l.is_empty() && *l != "none").collect();
        if pts.is_empty() { continue; }
        blocks.push(json!({ "h2": head }));
        blocks.push(json!({ "bullets": pts }));
    }
    json!({ "type": kind, "name": safe_file_name(&e.name), "title": e.name, "rtl": ar, "blocks": blocks })
}
