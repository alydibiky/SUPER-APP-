//! The phone link's other requests (Ali's U4/U5/F5, OK 2026-12-08): `voice` (a voice note → the laptop's
//! Transcriber), `result` (how it is going, its lines), `sync` (the offline copy: chats + chosen libraries).
//! Examples first, then a generator: PR_N random request sequences (default 2,500; PR_N=10000 for the full run,
//! PR_SEED for a held-out set) with messy names (Arabic, path tricks, device names, no extension, emoji), broken
//! base64, ids sent twice, other people's recordings and unknown libraries. Rules checked on every step:
//! - one voice note per id, ever (a repeat gets the same Transcriber id back, nothing added twice);
//! - its file is in the phone folder, byte for byte, and no file there is ever replaced;
//! - a refused voice note adds nothing, and the same id can be sent again later;
//! - `result` only shows voice notes the phone sent;
//! - `sync` holds every chat with all its turns, exactly the asked libraries that exist, and names the missing.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use base64::Engine;
use serde_json::{json, Value};
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::chats::{ChatStore, SavedTurn};
use superapp_desktop_lib::library_desk::{find_script, LibraryDesk};
use superapp_desktop_lib::phone_app::{offline_passages, voice_name, PhoneChat, PhoneExtras};
use superapp_desktop_lib::transcriber_desk::{Item, TranscriberDesk};
use superapp_phonelink::offline::Passage;

struct R(u64);
impl R { fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } fn u(&mut self, k: u64) -> u64 { self.n() % k } }

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_phonereq_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The Transcriber is the real one (in a test folder); libraries are a list here (the real library helper is
/// tried in `sync_with_a_real_library`).
struct Extras { tr: TranscriberDesk, libs: Vec<(String, Result<Vec<Passage>, String>)> }
impl PhoneExtras for Extras {
    fn add_voice(&self, path: &Path) -> Result<String, String> {
        self.tr.add(&[path.to_path_buf()], "phone", 1_700_000_000_000).pop().map(|it| it.id).ok_or_else(|| "not_added".into())
    }
    fn voice(&self, id: &str) -> Option<Item> { self.tr.get(id) }
    fn voices(&self) -> Vec<Item> { self.tr.items() }
    fn library_names(&self) -> Vec<String> { self.libs.iter().map(|(n, _)| n.clone()).collect() }
    fn library(&self, name: &str) -> Option<Result<Vec<Passage>, String>> { self.libs.iter().find(|(n, _)| n == name).map(|(_, r)| r.clone()) }
}

fn passage(t: &str) -> Passage { Passage { book: "Rigging".into(), page: "12".into(), text: t.into(), words: superapp_phonelink::offline::words(t) } }

fn setup(d: &Path) -> (PhoneChat, Arc<Extras>, PathBuf) {
    let chats = d.join("chats");
    let tr = TranscriberDesk::new(superapp_desktop_lib::code_tool::python_for_tests(), "none.py".into(), d.join("tr"), d.join("docs"));
    let ex = Arc::new(Extras { tr, libs: vec![
        ("Crane manuals".into(), Ok(vec![passage("Check the winch brake before every lift."), passage("الونش 100 طن: افحص الشاكل")])),
        ("Broken".into(), Err("unreadable".into())),
    ] });
    let inbox = d.join("phone").join("voice");
    let c = chats.clone();
    let p = PhoneChat::new(Arc::new(move || ChatDesk::with_store(ChatStore::new(c.clone()))), None).with_extras(ex.clone(), inbox.clone());
    (p, ex, inbox)
}

fn no_answer(_: &ChatDesk, _: &str, _: &mut dyn FnMut(ChatEvent)) {}

fn req(p: &PhoneChat, body: Value) -> Value {
    let mut out = vec![];
    p.request(&body, &no_answer, &mut |v| out.push(v));
    assert_eq!(out.len(), 1, "one answer for {body}");
    out.pop().unwrap()
}

fn b64(b: &[u8]) -> String { base64::engine::general_purpose::STANDARD.encode(b) }

#[test]
fn examples() {
    let d = tmp("ex");
    let (p, ex, inbox) = setup(&d);
    // Hany's voice note from WhatsApp on the phone
    let note = b"OggS fake opus bytes \x00\x01\x02";
    let r = req(&p, json!({ "t": "voice", "id": "q1", "name": "PTT-20261208-WA0004.opus", "data": b64(note) }));
    let tid = r["voice"].as_str().expect("a Transcriber id").to_string();
    assert_eq!(r["state"], "waiting");
    assert_eq!(std::fs::read(inbox.join("PTT-20261208-WA0004.opus")).unwrap(), note);
    let it = ex.tr.get(&tid).unwrap();
    assert_eq!((it.from.as_str(), it.name.as_str(), it.state.as_str()), ("phone", "PTT-20261208-WA0004", "waiting"));
    // the line was lost: sent again → the same id, nothing added
    assert_eq!(req(&p, json!({ "t": "voice", "id": "q1", "name": "PTT-20261208-WA0004.opus", "data": b64(note) })), r);
    assert_eq!(ex.tr.items().len(), 1);
    // the same name again under a new id: a second file, the first is kept
    let r2 = req(&p, json!({ "t": "voice", "id": "q2", "name": "PTT-20261208-WA0004.opus", "data": b64(b"second") }));
    assert!(r2["voice"].is_string());
    assert_eq!(std::fs::read(inbox.join("PTT-20261208-WA0004 (1).opus")).unwrap(), b"second");
    assert_eq!(std::fs::read(inbox.join("PTT-20261208-WA0004.opus")).unwrap(), note);
    // refused: not a recording, broken data, empty, missing fields
    assert_eq!(req(&p, json!({ "t": "voice", "id": "q3", "name": "plan.pdf", "data": b64(b"x") }))["error"], "not_sound");
    assert_eq!(req(&p, json!({ "t": "voice", "id": "q4", "name": "a.opus", "data": "%%%not base64" }))["error"], "bad");
    assert_eq!(req(&p, json!({ "t": "voice", "id": "q5", "name": "a.opus", "data": "" }))["error"], "bad");
    assert_eq!(req(&p, json!({ "t": "voice", "id": "q6" }))["error"], "bad");
    // a refused id can be sent again, fixed
    assert!(req(&p, json!({ "t": "voice", "id": "q3", "name": "plan.m4a", "data": b64(b"x") }))["voice"].is_string());
    // names can't leave the phone folder or take a Windows device name
    assert_eq!(voice_name("../../Windows/system32/x.opus").as_deref(), Some("x.opus"));
    assert_eq!(voice_name("C:\\Users\\Ali\\a.ogg").as_deref(), Some("a.ogg"));
    assert_eq!(voice_name("CON.opus").as_deref(), Some("_CON.opus"));
    assert_eq!(voice_name("com1.wav").as_deref(), Some("_com1.wav"));
    assert_eq!(voice_name("رسالة هاني.opus").as_deref(), Some("رسالة هاني.opus"));
    assert_eq!(voice_name(".opus"), None);
    assert_eq!(voice_name("noext"), None);
    // result: waiting → written (lines with times and coloured words)
    assert_eq!(req(&p, json!({ "t": "result", "voice": tid }))["result"]["state"], "waiting");
    let mut it = ex.tr.get(&tid).unwrap();
    it.state = "done".into();
    it.seconds = 9.0;
    it.lines = superapp_desktop_lib::transcriber_desk::lines_from(&json!([{ "start": 0.0, "end": 9.0, "text": "الألواح في العربية التانية", "sure": true, "doubt": [2] }]));
    ex.tr.save(&it).unwrap();
    let res = req(&p, json!({ "t": "result", "voice": tid }));
    assert_eq!(res["result"]["lines"][0]["doubt"], json!([2]));
    assert_eq!(res["result"]["lines"][0]["text"], "الألواح في العربية التانية");
    // a recording Ali added on the laptop is not the phone's to read
    let own = ex.tr.add(&[inbox.join("PTT-20261208-WA0004.opus")], "screen", 5).pop().unwrap();
    assert_eq!(req(&p, json!({ "t": "result", "voice": own.id }))["error"], "not_found");
    assert_eq!(req(&p, json!({ "t": "result", "voice": "../x" }))["error"], "not_found");
    // sync: the chats and the chosen libraries
    let st = ChatStore::new(d.join("chats"));
    let c = superapp_desktop_lib::chats::SavedChat { id: st.new_id(), title: "Crane lift Ahmadi".into(), created_ms: 10, updated_ms: 10,
        turns: vec![SavedTurn { user: "14 ÷ 17.5؟".into(), answer: "80 %".into(), ..Default::default() }], project: String::new() };
    st.save(&c).unwrap();
    let s = req(&p, json!({ "t": "sync", "libs": ["Crane manuals", "Crane manuals", "Gone", "Broken"] }));
    assert_eq!(s["saved"]["chats"][0]["turns"], json!([{ "who": "user", "text": "14 ÷ 17.5؟" }, { "who": "app", "text": "80 %" }]));
    assert_eq!(s["saved"]["libs"].as_array().unwrap().len(), 1);
    assert_eq!(s["saved"]["libs"][0]["passages"][1]["words"], json!(superapp_phonelink::offline::words("الونش 100 طن: افحص الشاكل")));
    assert_eq!((s["missing"].clone(), s["failed"].clone()), (json!(["Gone"]), json!(["Broken"])));
    assert_eq!(s["libraries"], json!(["Crane manuals", "Broken"]));
    // the phone searches its copy with no laptop
    let saved: superapp_phonelink::offline::Saved = serde_json::from_value(s["saved"].clone()).unwrap();
    assert_eq!(superapp_phonelink::offline::search(&saved, "winch brakes", None, 3)[0].text, "Check the winch brake before every lift.");
    // nothing asked and nothing ticked: chats only, but the library names are offered
    let s0 = req(&p, json!({ "t": "sync" }));
    assert_eq!((s0["saved"]["libs"].as_array().unwrap().len(), s0["libraries"].as_array().unwrap().len()), (0, 2));
    // U5: Ali ticks "Crane manuals" (and a name that is gone) in Settings → the phone's sync brings it by itself
    let k = p.set_kept(&["Crane manuals".to_string(), "Gone".to_string()]).unwrap();
    assert_eq!(p.kept(), vec!["Crane manuals".to_string()]);
    assert_eq!((k.chats, k.libs.len(), k.libs[0].on, k.libs[0].books, k.libs[1].on), (1, 2, true, 1, false));
    let sz = superapp_phonelink::offline::size_mb(&superapp_phonelink::offline::Saved { libs: vec![superapp_phonelink::offline::SavedLib {
        name: "Crane manuals".into(), passages: ex.libs[0].1.clone().unwrap() }], ..Default::default() });
    assert_eq!(k.libs[0].mb, Some(sz));
    assert!((k.total_mb - ((k.chats_mb + sz) * 10.0).round() / 10.0).abs() < 1e-9, "the sizes add up: {k:?}");
    let s1 = req(&p, json!({ "t": "sync" }));
    assert_eq!(s1["saved"]["libs"][0]["name"], "Crane manuals");
    // a broken library shows as failed, not as 0 MB
    assert!(p.set_kept(&["Broken".to_string()]).unwrap().libs[1].failed);
    // U7: the voice notes from the phone, newest first; the laptop's own recordings are not in the list
    let arrived = p.arrived(10);
    assert_eq!(arrived.len(), 3);
    assert!(arrived.iter().all(|a| a.id != own.id));
    // no Transcriber / libraries (an old setup): says not yet, never crashes
    let bare = PhoneChat::new(Arc::new(|| ChatDesk::default()), None);
    assert_eq!(req(&bare, json!({ "t": "voice", "id": "z", "name": "a.opus", "data": b64(b"x") }))["error"], "not_yet");
    assert_eq!(req(&bare, json!({ "t": "result", "voice": "t1" }))["error"], "not_yet");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn sync_with_a_real_library() {
    let d = tmp("reallib");
    let Some(script) = find_script(None) else { println!("SKIPPED: no library helper"); return };
    let desk = LibraryDesk::new(superapp_desktop_lib::code_tool::python_for_tests(), script, d.join("data"), d.join("Documents").join("Libraries"));
    let l = desk.create("Crane manuals", 1).unwrap();
    let book = d.join("Rigging notes.txt");
    std::fs::write(&book, "Check the winch brake before every lift. الونش 100 طن: افحص الشاكل قبل الرفع. ".repeat(200)).unwrap();
    if let Err(e) = desk.add(&l.id, &[book], &mut |_| {}) { println!("SKIPPED: the library helper can't run here: {e}"); return; }
    let got = offline_passages(&desk, "Crane manuals").unwrap().unwrap();
    assert!(got.len() > 1);
    for p in &got {
        assert_eq!(p.book, "Rigging notes");
        assert_eq!(p.words, superapp_phonelink::offline::words(&p.text), "the phone's words = the laptop's words");
    }
    assert!(offline_passages(&desk, "Nope").is_none());
    let _ = std::fs::remove_dir_all(&d);
}

const NAMES: [&str; 14] = ["PTT-20261208-WA0004.opus", "رسالة هاني.ogg", "../../evil.m4a", "C:\\x\\y.mp3", "CON.opus", "lpt9.wav",
    "noext", "plan.pdf", ".opus", "  spaced  .aac ", "a/b\\c.opus", "🎤 note.opus", "x?.amr", "\u{200f}صوت.webm"];

#[test]
fn generator() {
    let n: usize = std::env::var("PR_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2500);
    let seed: u64 = std::env::var("PR_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(4242);
    let mut r = R(seed | 1);
    let mut shapes = std::collections::HashSet::new();
    let mut fails = vec![];
    let base = tmp(&format!("gen{seed}"));
    for case in 0..n {
        let d = base.join(case.to_string());
        let (p, ex, inbox) = setup(&d);
        let mut accepted: std::collections::BTreeMap<String, (String, Vec<u8>)> = Default::default(); // qid → (tid, bytes)
        let mut shape = vec![];
        let steps = 1 + r.u(6);
        let mut bad = |m: String| fails.push(format!("case {case}: {m}"));
        for _ in 0..steps {
            let k = r.u(10);
            if k < 6 {
                let qid = format!("q{}", r.u(4));
                let ni = r.u(NAMES.len() as u64) as usize;
                let name = NAMES[ni];
                let bytes: Vec<u8> = (0..r.u(40)).map(|_| r.u(256) as u8).collect();
                let data = match r.u(6) { 0 => "@@!".to_string(), 1 => format!("  {}\n", b64(&bytes)), _ => b64(&bytes) };
                let out = req(&p, json!({ "t": "voice", "id": qid, "name": name, "data": data }));
                let ok_name = voice_name(name).is_some();
                let ok_data = data != "@@!" && !bytes.is_empty();
                shape.push(format!("v{ni}.{}{}", ok_data as u8, accepted.contains_key(&qid) as u8));
                match accepted.get(&qid) {
                    Some((tid, _)) => if out["voice"].as_str() != Some(tid) { bad(format!("repeat {qid} gave {out}")) },
                    None if ok_name && ok_data => match out["voice"].as_str() {
                        Some(tid) => { accepted.insert(qid.clone(), (tid.to_string(), bytes.clone())); }
                        None => bad(format!("good note refused: {name:?} {out}")),
                    },
                    None => if out.get("error").is_none() { bad(format!("bad note taken: {name:?} {out}")) },
                }
            } else if k < 8 {
                let pick = r.u(3);
                let id = match (pick, accepted.values().next()) { (0, Some((tid, _))) => tid.clone(), (1, _) => "t123".into(), _ => "../../etc".into() };
                let out = req(&p, json!({ "t": "result", "voice": id }));
                shape.push(format!("r{pick}"));
                let mine = accepted.values().any(|(t, _)| *t == id);
                if mine != out.get("result").is_some() { bad(format!("result {id}: {out}")) }
            } else {
                let want: Vec<&str> = (0..r.u(4)).map(|_| ["Crane manuals", "Broken", "Gone", ""][r.u(4) as usize]).collect();
                let out = req(&p, json!({ "t": "sync", "libs": want }));
                shape.push(format!("s{}", want.len()));
                let got: Vec<String> = out["saved"]["libs"].as_array().unwrap().iter().map(|l| l["name"].as_str().unwrap().to_string()).collect();
                let expect: Vec<String> = if want.contains(&"Crane manuals") { vec!["Crane manuals".into()] } else { vec![] };
                if got != expect { bad(format!("sync libs {want:?} → {got:?}")) }
                let mut missing: Vec<&str> = want.iter().copied().filter(|w| *w == "Gone" || w.is_empty()).collect();
                missing.dedup();
                let mut m2: Vec<&str> = vec![];
                for w in missing { if !m2.contains(&w) { m2.push(w) } }
                if out["missing"] != json!(m2) { bad(format!("missing {want:?} → {}", out["missing"])) }
            }
        }
        // after the run: exactly one Transcriber item per accepted id, each file byte for byte in the phone folder
        let items = ex.tr.items();
        if items.len() != accepted.len() { fails.push(format!("case {case}: {} items for {} notes", items.len(), accepted.len())) }
        let files: Vec<PathBuf> = std::fs::read_dir(&inbox).into_iter().flatten().flatten().map(|e| e.path()).collect();
        if files.len() != accepted.len() { fails.push(format!("case {case}: {} files for {} notes", files.len(), accepted.len())) }
        for (tid, bytes) in accepted.values() {
            match ex.tr.get(tid) {
                Some(it) => {
                    let src = PathBuf::from(&it.source);
                    if src.parent() != Some(inbox.as_path()) { fails.push(format!("case {case}: file outside the phone folder: {src:?}")) }
                    if std::fs::read(&src).ok().as_ref() != Some(bytes) { fails.push(format!("case {case}: bytes differ in {src:?}")) }
                }
                None => fails.push(format!("case {case}: lost item {tid}")),
            }
        }
        shapes.insert(shape.join(","));
        let _ = std::fs::remove_dir_all(&d);
    }
    let _ = std::fs::remove_dir_all(&base);
    println!("phone requests: {n} runs, seed {seed}, {} wrong, shapes {:.1} %", fails.len(), 100.0 * shapes.len() as f64 / n as f64);
    assert!(fails.is_empty(), "{} wrong, first: {:?}", fails.len(), &fails[..fails.len().min(5)]);
    assert!(shapes.len() * 100 >= n * 60, "only {} shapes", shapes.len());
}

/// The phone app's own side (`superapp_phonelink::phone_side`, what the Android app runs) against THIS laptop
/// code: the two sides must agree on every request name and reply (one version kept, 2026-12-08).
#[test]
fn the_phone_app_and_the_laptop_agree() {
    use superapp_phonelink::phone_side::{pump, Line, PhoneCore};
    let d = tmp("agree");
    let (p, ex, _inbox) = setup(&d);
    let answer = |desk: &ChatDesk, text: &str, emit: &mut dyn FnMut(ChatEvent)| {
        desk.refresh();
        desk.keep(SavedTurn { user: text.into(), answer: format!("A:{text}"), ..Default::default() });
        emit(ChatEvent::Done { model: "m".into(), finish: "stop".into(), first_ms: None, total_ms: 1, load_ms: 0 });
    };
    let core = std::sync::Mutex::new(PhoneCore::open(&d.join("phone_app")));
    let send = |b: Value| { let mut out = vec![]; p.request(&b, &answer, &mut |v| out.push(v)); async move { Ok::<_, String>(out) } };
    let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let q = core.lock().unwrap().ask("Load at 12 m?", None, 1).unwrap();
    let v = core.lock().unwrap().add_voice("PTT-20261208-WA0004.opus", b"OggS fake opus", 1).unwrap();
    assert_eq!(rt.block_on(pump(&core, 1_000, 60_000, send)), Line::Connected);
    // Ali ticks a library on the phone: it comes with the next round
    assert!(core.lock().unwrap().keep_lib("Crane manuals"));
    rt.block_on(pump(&core, 2_000, 60_000, send));
    let c = core.lock().unwrap();
    let a = c.mine.asks.iter().find(|a| a.id == q).unwrap();
    assert_eq!(a.answer.as_deref(), Some("A:Load at 12 m?"));
    let chat = a.chat.clone().expect("the laptop named the chat");
    assert_eq!(c.chat(&chat).len(), 2, "the answered chat is in the phone's saved copy");
    let voice = c.mine.voices.iter().find(|x| x.id == v).unwrap();
    let tid = voice.rec.clone().expect("the laptop's Transcriber id");
    assert_eq!(ex.tr.get(&tid).unwrap().from, "phone");
    assert_eq!(voice.state, "reading", "asked how far it is with `result` (no speech helper here)");
    assert_eq!(c.search("winch brake", None)[0].book, "Rigging", "the kept library is searched on the phone");
    assert_eq!(c.mine.libs_there.len(), 2);
}
