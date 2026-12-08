//! One chat on the laptop and the phone, like Claude (Ali, 2026-12-08): two chat desks share the chats folder.
//! 10,000 random runs (SC_N, SC_SEED; held-out: another seed) of turns kept from either side, reopenings and
//! re-reads: no turn is ever lost, they stay in the order they were finished, and a desk that re-reads sees them all.
//! Plus: two desks saving memory at the same moment lose nothing.

use superapp_desktop_lib::chat::ChatDesk;
use superapp_desktop_lib::chats::{ChatStore, SavedTurn};
use superapp_desktop_lib::memory_store::MemoryStore;

struct R(u64);
impl R { fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } fn u(&mut self, k: u64) -> u64 { self.n() % k } }

fn dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_shared_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn turn(t: &str) -> SavedTurn { SavedTurn { user: format!("q {t}"), answer: format!("a {t}"), ..Default::default() } }

#[test]
fn two_sides_one_chat() {
    let n: usize = std::env::var("SC_N").ok().and_then(|s| s.parse().ok()).unwrap_or(1000);
    let seed: u64 = std::env::var("SC_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(77);
    let mut r = R(seed | 1);
    let mut fails = 0;
    let mut shapes = std::collections::HashSet::new();
    let d = dir(&format!("run{seed}"));
    for case in 0..n {
        let sub = d.join(format!("c{case}"));
        let (laptop, phone) = (ChatDesk::with_store(ChatStore::new(sub.clone())), ChatDesk::with_store(ChatStore::new(sub.clone())));
        // the chat starts on one side
        let first_on_phone = r.u(2) == 0;
        let (a, b) = if first_on_phone { (&phone, &laptop) } else { (&laptop, &phone) };
        a.keep(turn("0"));
        let id = a.current_id().unwrap();
        b.open(&id).unwrap();
        let mut want = vec!["0".to_string()];
        let mut shape = vec![if first_on_phone { 'P' } else { 'L' }];
        for k in 1..(2 + r.u(10)) {
            let side = if r.u(2) == 0 { &laptop } else { &phone };
            shape.push(if std::ptr::eq(side, &laptop) { 'l' } else { 'p' });
            if r.u(4) == 0 { side.refresh(); shape.push('r'); }
            if r.u(6) == 0 { side.open(&id).unwrap(); shape.push('o'); }
            side.keep(turn(&k.to_string()));
            want.push(k.to_string());
        }
        let saved = ChatStore::new(sub.clone()).load(&id).unwrap();
        let got: Vec<String> = saved.turns.iter().map(|t| t.answer.trim_start_matches("a ").to_string()).collect();
        if got != want { fails += 1; if fails < 5 { eprintln!("case {case} {}: {got:?} want {want:?}", shape.iter().collect::<String>()); } }
        // after a re-read both sides hold every turn, in order, for the model
        for side in [&laptop, &phone] {
            side.refresh();
            let h: Vec<String> = side.history().iter().filter(|m| m.role == "assistant").map(|m| m.content.trim_start_matches("a ").to_string()).collect();
            if h != want { fails += 1; if fails < 5 { eprintln!("case {case}: history {h:?}"); } }
        }
        // only one chat file: the two sides never split it into two chats
        if ChatStore::new(sub.clone()).list().len() != 1 { fails += 1; eprintln!("case {case}: split into two chats"); }
        shapes.insert(shape.into_iter().collect::<String>());
        let _ = std::fs::remove_dir_all(&sub);
    }
    eprintln!("shared chat: {n} runs, seed {seed}: {fails} wrong, {} shapes", shapes.len());
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(fails, 0);
}

#[test]
fn memory_saved_from_both_sides_at_once_keeps_everything() {
    let p = dir("mem").join("memory.json");
    let (a, b) = (MemoryStore::new(p.clone()), MemoryStore::new(p.clone()));
    let ta = std::thread::spawn(move || for i in 0..300 { a.add("other", &format!("laptop fact {i}"), "chat", i).unwrap(); });
    let tb = std::thread::spawn(move || for i in 0..300 { b.add("other", &format!("phone fact {i}"), "chat", i).unwrap(); });
    ta.join().unwrap(); tb.join().unwrap();
    let all = MemoryStore::new(p).search("").unwrap();
    assert_eq!(all.len(), 600);
}

// ---- the phone's questions, answered on the laptop (phone_app::PhoneChat) ----
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use superapp_desktop_lib::chat::ChatEvent;
use superapp_desktop_lib::phone_app::PhoneChat;

fn done() -> ChatEvent { ChatEvent::Done { model: "m".into(), finish: "stop".into(), first_ms: None, total_ms: 1, load_ms: 0 } }

/// A stand-in for the model: the turn is kept like a real one ("A:<question>"), after the same re-read.
fn stand_in(calls: Arc<AtomicUsize>) -> impl Fn(&ChatDesk, &str, &mut dyn FnMut(ChatEvent)) {
    move |desk, text, emit| {
        calls.fetch_add(1, Ordering::SeqCst);
        desk.refresh();
        desk.keep(SavedTurn { user: text.into(), answer: format!("A:{text}"), ..Default::default() });
        emit(done());
    }
}

fn phone_for(sub: &std::path::Path, seen: Option<std::path::PathBuf>) -> PhoneChat {
    let d = sub.to_path_buf();
    PhoneChat::new(Arc::new(move || ChatDesk::with_store(ChatStore::new(d.clone()))), seen)
}

type Ans<'a> = &'a dyn Fn(&ChatDesk, &str, &mut dyn FnMut(ChatEvent));

fn ask(p: &PhoneChat, a: Ans, qid: &str, chat: Option<&str>, text: &str) -> Vec<serde_json::Value> {
    let mut out = vec![];
    let mut body = serde_json::json!({ "t": "ask", "id": qid, "text": text });
    if let Some(c) = chat { body["chat"] = c.into(); }
    p.request(&body, a, &mut |v| out.push(v));
    out
}

#[test]
fn phone_continues_a_laptop_chat_and_the_laptop_sees_it() {
    let sub = dir("cont");
    let laptop = ChatDesk::with_store(ChatStore::new(sub.clone()));
    laptop.keep(turn("1"));
    let id = laptop.current_id().unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let a = stand_in(calls.clone());
    let p = phone_for(&sub, None);
    let out = ask(&p, &a, "q1", Some(&id), "from phone");
    let last = out.last().unwrap();
    assert_eq!(last["done"], true);
    assert_eq!(last["chat"], id.as_str());
    assert_eq!(last["answer"], "A:from phone");
    assert!(out.iter().any(|v| v["ev"]["kind"] == "done"));
    // the laptop's next turn sees the phone's turn, and goes after it
    assert!(laptop.refresh());
    assert_eq!(laptop.history().len(), 4);
    laptop.keep(turn("3"));
    let c = ChatStore::new(sub.clone()).load(&id).unwrap();
    assert_eq!(c.turns.iter().map(|t| t.answer.as_str()).collect::<Vec<_>>(), ["a 1", "A:from phone", "a 3"]);
    // the list and the chat as the phone sees them
    let mut got = vec![];
    p.request(&serde_json::json!({ "t": "chats" }), &a, &mut |v| got.push(v));
    assert_eq!(got[0]["chats"].as_array().unwrap().len(), 1);
    got.clear();
    p.request(&serde_json::json!({ "t": "chat", "id": id }), &a, &mut |v| got.push(v));
    assert_eq!(got[0]["chat"]["turns"].as_array().unwrap().len(), 3);
}

#[test]
fn the_same_question_sent_twice_is_answered_once_even_after_a_restart() {
    let sub = dir("twice");
    let seen = sub.join("asked.json");
    let calls = Arc::new(AtomicUsize::new(0));
    let a = stand_in(calls.clone());
    let p = phone_for(&sub, Some(seen.clone()));
    let first = ask(&p, &a, "q7", None, "hello");
    let again = ask(&p, &a, "q7", None, "hello");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(first.last(), again.last());
    let p2 = phone_for(&sub, Some(seen));
    let after = ask(&p2, &a, "q7", None, "hello");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(first.last(), after.last());
    // a new chat started on the phone is in the laptop's list
    assert_eq!(ChatStore::new(sub.clone()).list().len(), 1);
}

#[test]
fn a_question_not_answered_or_for_a_missing_chat_can_be_asked_again() {
    let sub = dir("again");
    let p = phone_for(&sub, None);
    let busy = |_: &ChatDesk, _: &str, emit: &mut dyn FnMut(ChatEvent)| emit(ChatEvent::Error { code: "busy".into(), detail: String::new() });
    let out = ask(&p, &busy, "q1", None, "hi");
    assert_eq!(out.last().unwrap()["ev"]["code"], "busy");
    let missing = ask(&p, &busy, "q2", Some("nope"), "hi");
    assert_eq!(missing.last().unwrap()["error"], "not_found");
    let calls = Arc::new(AtomicUsize::new(0));
    let a = stand_in(calls.clone());
    assert_eq!(ask(&p, &a, "q1", None, "hi").last().unwrap()["done"], true);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

/// 10,000 runs (PC_N, PC_SEED): a chat goes back and forth between the laptop's window and the phone, with
/// questions sent again (lost line) and re-reads: nothing lost, nothing twice, the order kept.
#[test]
fn laptop_and_phone_back_and_forth() {
    let n: usize = std::env::var("PC_N").ok().and_then(|s| s.parse().ok()).unwrap_or(1000);
    let seed: u64 = std::env::var("PC_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(5);
    let mut r = R(seed | 1);
    let (mut fails, mut shapes) = (0, std::collections::HashSet::new());
    let d = dir(&format!("bf{seed}"));
    let calls = Arc::new(AtomicUsize::new(0));
    let a = stand_in(calls.clone());
    for case in 0..n {
        let sub = d.join(format!("c{case}"));
        let laptop = ChatDesk::with_store(ChatStore::new(sub.clone()));
        let p = phone_for(&sub, None);
        let (mut want, mut shape, mut id): (Vec<String>, String, Option<String>) = (vec![], String::new(), None);
        let mut asked: Vec<(String, String)> = vec![];
        calls.store(0, Ordering::SeqCst);
        let mut answers = 0;
        for k in 0..(2 + r.u(9)) {
            match r.u(5) {
                0 | 1 => {
                    shape.push('L');
                    if r.u(3) == 0 { laptop.refresh(); shape.push('r'); }
                    // a chat the phone started: Ali opens it on the laptop first (he taps it in the list)
                    if id.is_some() && laptop.current_id() != id { laptop.open(id.as_deref().unwrap()).unwrap(); shape.push('o'); }
                    laptop.keep(turn(&k.to_string()));
                    if id.is_none() { id = laptop.current_id(); }
                    want.push(format!("a {k}"));
                }
                2 | 3 => {
                    shape.push('P');
                    let qid = format!("q{case}-{k}");
                    let out = ask(&p, &a, &qid, id.as_deref(), &format!("p{k}"));
                    answers += 1;
                    let last = out.last().cloned().unwrap_or_default();
                    if id.is_none() { id = last["chat"].as_str().map(str::to_string); }
                    if last["chat"].as_str() != id.as_deref() { fails += 1; eprintln!("case {case}: phone answered in another chat"); }
                    want.push(format!("A:p{k}"));
                    asked.push((qid, format!("p{k}")));
                }
                _ => {
                    // the phone lost the line and sends an earlier question again
                    shape.push('R');
                    if let Some((qid, text)) = asked.get(r.u(asked.len().max(1) as u64) as usize).cloned() {
                        let out = ask(&p, &a, &qid, id.as_deref(), &text);
                        if out.last().map(|v| v["answer"] != format!("A:{text}")).unwrap_or(true) { fails += 1; eprintln!("case {case}: resend got {:?}", out.last()); }
                    }
                }
            }
        }
        if calls.load(Ordering::SeqCst) != answers { fails += 1; eprintln!("case {case} {shape}: answered {} times for {answers}", calls.load(Ordering::SeqCst)); }
        if let Some(id) = &id {
            let got: Vec<String> = ChatStore::new(sub.clone()).load(id).unwrap().turns.into_iter().map(|t| t.answer).collect();
            if got != want { fails += 1; if fails < 5 { eprintln!("case {case} {shape}: {got:?} want {want:?}"); } }
            if laptop.current_id().as_ref() != Some(id) { laptop.open(id).unwrap(); } else { laptop.refresh(); }
            if laptop.history().len() != 2 * want.len() { fails += 1; eprintln!("case {case}: laptop history {}", laptop.history().len()); }
        }
        if ChatStore::new(sub.clone()).list().len() > 1 { fails += 1; eprintln!("case {case} {shape}: split into two chats"); }
        shapes.insert(shape);
        let _ = std::fs::remove_dir_all(&sub);
    }
    eprintln!("laptop+phone: {n} runs, seed {seed}: {fails} wrong, {} shapes", shapes.len());
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(fails, 0);
}

/// The phone's offline copy end to end: the laptop sends every chat and a real library in pieces; the phone puts
/// them together and its own search finds the right page with no laptop.
#[test]
fn offline_copy_chats_and_a_library_in_pieces() {
    use superapp_desktop_lib::library_desk::LibraryDesk;
    use superapp_phonelink::offline::{self, Saved, SavedLib, Passage};
    let script = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sidecar/library/library.py");
    let sub = dir("sync");
    let lib = Arc::new(LibraryDesk::new("python3".into(), script, sub.join("libraries"), sub.join("docs")));
    let l = lib.create("Crane manuals", 1).unwrap();
    let book = sub.join("ltm.txt");
    let mut text = String::new();
    for i in 0..400 { text += &format!("Section {i}. The outrigger pads are checked before every lift. "); }
    text += "The slewing ring bolts are torqued to 610 Nm every 500 hours. ";
    std::fs::write(&book, text).unwrap();
    lib.add(&l.id, &[book], &mut |_| {}).unwrap();
    let chats = sub.join("chats");
    let laptop = ChatDesk::with_store(ChatStore::new(chats.clone()));
    laptop.keep(turn("1"));
    laptop.keep(turn("2"));
    let (c, lb) = (chats.clone(), lib.clone());
    let p = PhoneChat::new(Arc::new(move || ChatDesk::with_store(ChatStore::new(c.clone())).with_library(lb.clone())), None);
    let a = stand_in(Arc::new(AtomicUsize::new(0)));
    let mut got = vec![];
    p.request(&serde_json::json!({ "t": "sync" }), &a, &mut |v| got.push(v));
    let mut saved: Saved = Saved { chats: serde_json::from_value(got[0]["chats"].clone()).unwrap(), ..Default::default() };
    assert_eq!(saved.chats.len(), 1);
    assert_eq!(saved.chats[0].turns.len(), 4);
    assert_eq!(got[0]["libs"][0]["name"], "Crane manuals");
    // the library, piece by piece
    let (mut after, mut pieces, mut passages) = (0i64, 0, Vec::<Passage>::new());
    loop {
        let mut part = vec![];
        p.request(&serde_json::json!({ "t": "lib", "id": l.id, "after": after }), &a, &mut |v| part.push(v));
        let r = &part[0];
        assert!(r.get("error").is_none(), "{r}");
        passages.extend(serde_json::from_value::<Vec<Passage>>(r["passages"].clone()).unwrap());
        pieces += 1;
        match r["next"].as_i64() { Some(n) => after = n, None => { assert_eq!(passages.len() as i64, r["total"].as_i64().unwrap()); break } }
    }
    assert!(!passages.is_empty() && pieces >= 1);
    saved.libs.push(SavedLib { name: "Crane manuals".into(), passages });
    let hits = offline::search(&saved, "what torque for the slewing ring bolts?", None, 3);
    assert!(hits.first().is_some_and(|h| h.text.contains("610 Nm")), "{hits:?}");
    // a library that is not there
    let mut miss = vec![];
    p.request(&serde_json::json!({ "t": "lib", "id": "nope" }), &a, &mut |v| miss.push(v));
    assert_eq!(miss[0]["error"], "not_found");
}

/// Voice notes from the phone: kept in the inbox under a safe name, queued in the Transcriber once, even when sent
/// twice; too big or broken is refused and may be sent again; voice_state tells how far it is.
#[test]
fn phone_voice_notes_reach_the_transcriber_once() {
    use base64::Engine;
    use superapp_desktop_lib::transcriber_desk::{Line, TranscriberDesk};
    let sub = dir("voice");
    let t = TranscriberDesk::new("python3".into(), sub.join("transcribe.py"), sub.join("transcripts"), sub.join("docs").join("Transcripts"));
    let inbox = sub.join("docs").join("Phone voice notes");
    let p = phone_for(&sub.join("chats"), None);
    let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
    let send = |body: serde_json::Value| { let mut o = vec![]; p.voice(&t, &inbox, &body, 1_000, &mut |v| o.push(v)); o.pop().unwrap() };
    let note = b"OggS fake opus bytes";
    let r1 = send(serde_json::json!({ "t": "voice", "id": "v1", "name": "../../GC-15 lift.ogg", "data": b64(note) }));
    assert_eq!(r1["queued"], true, "{r1}");
    let rec = r1["rec"].as_str().unwrap().to_string();
    // kept inside the inbox, under the phone's own name made safe
    let saved: Vec<_> = std::fs::read_dir(&inbox).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    assert_eq!(saved.len(), 1);
    assert!(!saved[0].contains('/') && saved[0].ends_with(".ogg"), "{saved:?}");
    assert_eq!(std::fs::read(inbox.join(&saved[0])).unwrap(), note);
    // sent again (lost line): the same answer, not a second recording
    assert_eq!(send(serde_json::json!({ "t": "voice", "id": "v1", "name": "x.ogg", "data": b64(note) })), r1);
    assert_eq!(t.items().len(), 1);
    assert_eq!(t.queued(), vec![rec.clone()]);
    // the same name again → " (2)"
    let r2 = send(serde_json::json!({ "t": "voice", "id": "v2", "name": "../../GC-15 lift.ogg", "data": b64(b"second") }));
    assert_eq!(r2["queued"], true);
    assert_eq!(std::fs::read_dir(&inbox).unwrap().count(), 2);
    // broken, empty and too big are refused, and the same id can be sent again
    assert_eq!(send(serde_json::json!({ "t": "voice", "id": "v3", "data": "%%%not base64" }))["error"], "bad");
    assert_eq!(send(serde_json::json!({ "t": "voice", "id": "v3", "data": "" }))["error"], "empty");
    let big = vec![0u8; superapp_desktop_lib::phone_app::MAX_VOICE + 1];
    assert_eq!(send(serde_json::json!({ "t": "voice", "id": "v3", "data": b64(&big) }))["error"], "too_big");
    assert_eq!(send(serde_json::json!({ "t": "voice", "id": "v3", "name": "ok.m4a", "data": b64(b"fine") }))["queued"], true);
    // how far it is: waiting, then done with its lines (coral ones included)
    let s = send(serde_json::json!({ "t": "voice_state", "rec": rec }));
    assert_eq!(s["state"], "waiting");
    assert_eq!(s["lines"].as_array().unwrap().len(), 0);
    let mut it = t.get(&rec).unwrap();
    it.state = "done".into();
    it.lines = vec![Line { start: 0.0, end: 3.0, text: "الحمل 48 طن".into(), sure: false, ..Default::default() }];
    t.save(&it).unwrap();
    let s = send(serde_json::json!({ "t": "voice_state", "rec": rec }));
    assert_eq!(s["lines"][0]["sure"], false);
    assert_eq!(send(serde_json::json!({ "t": "voice_state", "rec": "../x" }))["error"], "not_found");
}
