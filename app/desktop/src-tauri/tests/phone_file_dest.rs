//! SH2 (Ali's OK 2026-12-10): a file shared on the phone carries where Ali sent it; the laptop checks the place fits
//! the kind of file, saves the file either way, and does the choice: Library → "From the phone", Transcriber → the
//! Transcriber, Open in PDF / Ask about it → the note the laptop shows its button from, Just save → nothing more.
//! A generator sends 10,000 random files (+ a held-out seed, + 2,500 every run) through `PhoneChat::request` exactly as
//! the phone sends them, with HARD names (capital endings, Arabic, emoji, spaces, two endings, no ending, path tricks)
//! and any place (also none, an unknown one, or one that doesn't fit the kind). An oracle written here from the agreed
//! lists must agree on the note, on what was called, and the file must be kept byte for byte.

use base64::Engine;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::chats::ChatStore;
use superapp_desktop_lib::phone_app::{PhoneChat, PhoneExtras};
use superapp_desktop_lib::phone_inbox::{file_dests, file_kind, PHONE_FILES};
use superapp_desktop_lib::transcriber_desk::Item;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn p(&mut self, pct: u64) -> bool { self.u(100) < pct }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.u(v.len() as u64) as usize] }
}

#[derive(Default)]
struct Ex { docs: PathBuf, libs: Mutex<Vec<(String, PathBuf)>>, voices: Mutex<Vec<PathBuf>>, lib_fails: bool }
impl PhoneExtras for Ex {
    fn add_voice(&self, p: &Path) -> Result<String, String> { self.voices.lock().unwrap().push(p.into()); Ok("v1".into()) }
    fn voice(&self, _: &str) -> Option<Item> { None }
    fn voices(&self) -> Vec<Item> { vec![] }
    fn library_names(&self) -> Vec<String> { vec![] }
    fn library(&self, _: &str) -> Option<Result<Vec<superapp_phonelink::offline::Passage>, String>> { None }
    fn docs(&self) -> Option<PathBuf> { Some(self.docs.clone()) }
    fn to_library(&self, lib: &str, p: &Path, _old: Option<i64>) -> Result<i64, String> {
        if self.lib_fails { return Err("not_a_book".into()); }
        let mut l = self.libs.lock().unwrap();
        l.push((lib.into(), p.into()));
        Ok(l.len() as i64)
    }
}

fn setup(tag: &str, lib_fails: bool) -> (PhoneChat, Arc<Ex>, PathBuf) {
    let d = std::env::temp_dir().join(format!("sa_filedest_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let chats = d.join("chats");
    let ex = Arc::new(Ex { docs: d.join("Documents").join("Super App"), lib_fails, ..Default::default() });
    let p = PhoneChat::new(Arc::new(move || ChatDesk::with_store(ChatStore::new(chats.clone()))), None).with_extras(ex.clone(), d.join("voice"));
    (p, ex, d)
}
fn no_answer(_: &ChatDesk, _: &str, _: &mut dyn FnMut(ChatEvent)) {}
fn req(p: &PhoneChat, body: &Value) -> Value {
    let mut out = vec![];
    p.request(body, &no_answer, &mut |v| out.push(v));
    out.pop().unwrap()
}
fn b64(b: &[u8]) -> String { base64::engine::general_purpose::STANDARD.encode(b) }

/// The agreed lists (the combined page, SH-U2), written again here.
fn oracle_kind(name: &str) -> &'static str {
    let e = match name.rfind('.') { Some(i) => name[i + 1..].to_lowercase(), None => String::new() };
    if e == "pdf" { "pdf" } else if ["opus", "ogg", "m4a", "mp3", "wav", "aac", "amr", "flac", "3gp"].contains(&e.as_str()) { "audio" }
    else if ["doc", "docx", "txt", "md", "rtf", "odt", "xls", "xlsx", "csv", "ppt", "pptx"].contains(&e.as_str()) { "doc" } else { "other" }
}
fn oracle_dest(name: &str, asked: &str) -> &'static str {
    let ok: &[&str] = match oracle_kind(name) { "pdf" => &["pdf", "library", "ask", "save"], "audio" => &["transcriber", "ask", "save"], "doc" => &["library", "ask", "save"], _ => &["ask", "save"] };
    ok.iter().copied().find(|d| *d == asked).unwrap_or("save")
}

#[test]
fn the_lists_are_the_agreed_ones() {
    assert_eq!(file_dests("Liebherr load chart.PDF"), &["pdf", "library", "ask", "save"]);
    assert_eq!(file_dests("PTT-20261210-WA0001.opus"), &["transcriber", "ask", "save"]);
    assert_eq!(file_dests("Price list 2026.xlsx"), &["library", "ask", "save"]);
    assert_eq!(file_dests("site.jpg.exe"), &["ask", "save"]);
    assert_eq!(file_kind("no ending"), "other");
    // the same names and kinds are checked on the phone's copy of the rule (tests/fileDests.test.ts)
    for (n, k) in [("a.pdf", "pdf"), ("b.M4A", "audio"), ("c.docx", "doc"), ("d.csv", "doc"), ("e.zip", "other"), ("f.pdf.exe", "other"), (".pdf", "pdf"), ("g.", "other")] {
        assert_eq!(file_kind(n), k, "{n}");
    }
}

#[test]
fn examples() {
    let (p, ex, d) = setup("ex", false);
    let r = req(&p, &json!({ "t": "file", "id": "f1", "name": "Liebherr load chart.pdf", "data": b64(b"%PDF chart"), "dest": "library" }));
    assert_eq!(r["note"], json!(format!("library:{PHONE_FILES}")));
    assert_eq!(ex.libs.lock().unwrap()[0].0, PHONE_FILES);
    let r = req(&p, &json!({ "t": "file", "id": "f2", "name": "PTT-20261210-WA0001.opus", "data": b64(b"OggS"), "dest": "transcriber" }));
    assert_eq!(r["note"], json!("transcriber:PTT-20261210-WA0001.opus"));
    assert_eq!(ex.voices.lock().unwrap().len(), 1);
    let r = req(&p, &json!({ "t": "file", "id": "f3", "name": "quote.pdf", "data": b64(b"%PDF q"), "dest": "pdf" }));
    assert_eq!(r["note"], json!("pdf:quote.pdf"));
    // a place that doesn't fit, or an older phone that sends none: saved, nothing else
    let r = req(&p, &json!({ "t": "file", "id": "f4", "name": "photo.zip", "data": b64(b"PK"), "dest": "transcriber" }));
    assert_eq!(r["note"], json!("saved:photo.zip"));
    let r = req(&p, &json!({ "t": "file", "id": "f5", "name": "old.pdf", "data": b64(b"%PDF o") }));
    assert_eq!(r["note"], json!("saved:old.pdf"));
    assert_eq!(ex.libs.lock().unwrap().len() + ex.voices.lock().unwrap().len(), 2, "nothing else was done");
    let _ = std::fs::remove_dir_all(d);
    // the library refuses: still saved, and said
    let (p, _, d) = setup("exfail", true);
    let r = req(&p, &json!({ "t": "file", "id": "g1", "name": "notes.docx", "data": b64(b"PK doc"), "dest": "library" }));
    assert_eq!(r["note"], json!("saved:notes.docx|library_failed"));
    let _ = std::fs::remove_dir_all(d);
}

const STEMS: [&str; 8] = ["Quote 12", "مخطط الحمولة", "PTT-20261210-WA0001", "site report ✓", "Price list 2026", "a", "  spaced  ", "CON"];
const ENDS: [&str; 14] = [".pdf", ".PDF", ".opus", ".M4A", ".mp3", ".docx", ".xlsx", ".csv", ".zip", ".jpg.exe", "", ".pdf.exe", ".txt", ".aac"];
const PLACES: [&str; 8] = ["pdf", "library", "transcriber", "ask", "save", "", "delete", "PDF"];

fn case(p: &PhoneChat, ex: &Ex, docs: &Path, seed: u64, hard: bool) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x2545_F491_4F6C_DD1D) | 1);
    // the name from random parts: a stem, maybe a number or "(2)", the ending with its letters in any case
    let stem = *r.pick(&STEMS);
    let extra = *r.pick(&["", " (2)", " 2026-12-10", "_final", " نسخة", " v3", "-WA0007"]);
    let end_base = *r.pick(&ENDS);
    let end: String = end_base.chars().map(|c| if r.p(30) { c.to_ascii_uppercase() } else { c }).collect();
    let mut name = format!("{stem}{extra}{end}");
    let mut how = String::new();
    if hard && r.p(20) { name = format!("../{name}"); how.push('p'); }
    if hard && r.p(15) { name = name.replace('a', "\u{200F}a"); how.push('m'); }
    if hard && r.p(10) { name = format!("{name} "); how.push('s'); }
    let asked = *r.pick(&PLACES);
    let data = format!("bytes {seed} {name}").into_bytes();
    let (libs0, voices0) = (ex.libs.lock().unwrap().len(), ex.voices.lock().unwrap().len());
    let mut body = json!({ "t": "file", "id": format!("s{seed}"), "name": name, "data": b64(&data) });
    if !asked.is_empty() || !hard { body["dest"] = json!(asked); }
    let ans = req(p, &body);
    let note = ans["note"].as_str().ok_or(format!("seed {seed}: {ans}"))?.to_string();
    let (kind, saved_name) = note.split_once(':').ok_or(format!("seed {seed}: note {note}"))?;
    // the file is kept byte for byte in Phone/Files under the name the note says (or the library got it)
    let kept: Vec<PathBuf> = std::fs::read_dir(docs.join("Phone").join("Files")).map_err(|e| e.to_string())?.flatten().map(|e| e.path())
        .filter(|f| std::fs::read(f).ok().as_deref() == Some(&data[..])).collect();
    if kept.len() != 1 { return Err(format!("seed {seed}: kept {} copies of {name:?}", kept.len())); }
    let real = kept[0].file_name().unwrap().to_string_lossy().to_string();
    let want = oracle_dest(&real, asked);
    let (libs1, voices1) = (ex.libs.lock().unwrap().len(), ex.voices.lock().unwrap().len());
    let ok = match want {
        "library" => kind == "library" && saved_name == PHONE_FILES && libs1 == libs0 + 1 && voices1 == voices0,
        "transcriber" => kind == "transcriber" && saved_name == real && voices1 == voices0 + 1 && libs1 == libs0,
        "pdf" | "ask" => kind == want && saved_name == real && libs1 == libs0 && voices1 == voices0,
        _ => kind == "saved" && saved_name == real && libs1 == libs0 && voices1 == voices0,
    };
    if !ok { return Err(format!("seed {seed}: {name:?} asked {asked:?} → {note:?}, want {want} (kept as {real:?})")); }
    Ok(format!("{stem}|{extra}|{end}|{asked}|{want}|{how}"))
}

fn run(tag: &str, seeds: std::ops::Range<u64>) -> (usize, usize, f64, Option<String>) {
    // a fresh laptop every 200 files (one folder of 10,000 files made each case scan all of them: a test problem only)
    let (mut pass, mut total, mut shapes, mut first) = (0, 0, HashSet::new(), None);
    let all: Vec<u64> = seeds.collect();
    for (k, chunk) in all.chunks(200).enumerate() {
        let (p, ex, d) = setup(&format!("{tag}{k}"), false);
        let docs = ex.docs.clone();
        for &s in chunk { total += 1; match case(&p, &ex, &docs, s, s % 2 == 0) { Ok(sig) => { pass += 1; shapes.insert(sig); } Err(e) => { first.get_or_insert(e); } } }
        let _ = std::fs::remove_dir_all(d);
    }
    (pass, total, shapes.len() as f64 * 100.0 / total as f64, first)
}

#[test]
fn generator_10000_and_held_out() {
    for (tag, seeds) in [("full", 1..10_001u64), ("held", 8_800_001..8_810_001)] {
        let (pass, total, sh, first) = run(tag, seeds);
        println!("file dest {tag}: {pass}/{total}, different cases {sh:.1}%");
        assert_eq!(pass, total, "{first:?}");
        assert!(sh >= 60.0, "only {sh:.1}% different cases");
    }
}
#[test]
fn sample_2500_every_run() {
    let s0 = 70_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500;
    let (pass, total, _, first) = run("sample", s0..s0 + 2_500);
    assert_eq!(pass, total, "{first:?}");
}
