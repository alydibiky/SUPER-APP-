//! T2 in the chat ("the big brain thinks, Jais writes"), with a pretend engine on 127.0.0.1 that
//! answers like llama-server: Jais's first reply, and its reply after code's fix message.
//! The real models are tested on the PX13 (speed, switching) — here: the steps, the events, the check.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use superapp_desktop_lib::chat::{record, ChatDesk, ChatEvent};
use superapp_desktop_lib::chats::SavedTurn;

/// `first`: Jais's reply; `fixed`: its reply after "Code checked your reply…". Keeps every request body.
fn engine(first: &'static str, fixed: &'static str) -> (u16, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(vec![]));
    let s2 = seen.clone();
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let mut r = BufReader::new(c.try_clone().unwrap());
            let mut len = 0;
            loop {
                let mut line = String::new();
                if r.read_line(&mut line).unwrap_or(0) == 0 { break; }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") { len = v.trim().parse().unwrap(); }
                if line == "\r\n" { break; }
            }
            let mut body = vec![0; len];
            r.read_exact(&mut body).unwrap();
            let body = String::from_utf8(body).unwrap();
            let reply = if body.contains("Code checked your reply") { fixed } else { first };
            s2.lock().unwrap().push(body);
            let chunk = serde_json::json!({"choices":[{"delta":{"content": reply},"finish_reason":"stop"}]});
            let sse = format!("data: {chunk}\n\ndata: [DONE]\n\n");
            let mut c = c;
            let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{sse}", sse.len());
        }
    });
    (port, seen)
}

const Q: &str = "عايز رد للعميل: عرض السعر 8,551.50 دينار + ضريبة 15%، وعايزين نقدم خصم 10%";
const WORK: &str = "Subtotal 8,551.50. VAT 15% = 1,282.73.\nRESULT: total 9,834.23 KWD; with 10% off 8,850.80 KWD (you give 983.43).";
const GOOD: &str = "أهلاً يا فندم 🙏 الإجمالي ٩٬٨٣٤٫٢٣ دينار شامل الضريبة، ولو حابين خصم ١٠٪ يبقى ٨٬٨٥٠٫٨٠ (بنتنازل عن ٩٨٣٫٤٣).";
const ROUNDED: &str = "الإجمالي ٩٨٣٤ دينار، وبعد خصم ١٠٪ ٨٨٥١ (بنتنازل عن ٩٨٣٫٤٣).";

fn write(first: &'static str, fixed: &'static str, loaded: Option<u64>) -> (String, &'static str, Vec<ChatEvent>, Vec<String>) {
    let (port, seen) = engine(first, fixed);
    let chat = ChatDesk::default();
    let mut ev = vec![];
    let (reply, state, _) = chat.write_reply(port, "jais", "EgyptianArabic", Q, WORK, loaded, Some(400), &AtomicBool::new(false), &mut |e| ev.push(e));
    let seen = seen.lock().unwrap().clone();
    (reply, state, ev, seen)
}

#[test]
fn jais_writes_and_numbers_are_kept() {
    let (reply, state, ev, seen) = write(GOOD, "unused", Some(6_100));
    assert_eq!((reply.as_str(), state), (GOOD, "ok"));
    assert_eq!(seen.len(), 1, "no fix needed: one request");
    // Jais gets Ali's words exactly and the brain's work; the rules say Egyptian Arabic and exact numbers
    assert!(seen[0].contains("\"model\":\"jais\"") && seen[0].contains("8,551.50 دينار") && seen[0].contains("RESULT: total 9,834.23"));
    assert!(seen[0].contains("Egyptian Arabic") && seen[0].contains("never round"));
    assert_eq!(ev[0], ChatEvent::Route { model: "jais".into(), job: "EgyptianArabic".into(), load_ms: 6_100, other: None, step: 2 });
    assert_eq!(ev[1], ChatEvent::Token { text: GOOD.into() });
}

#[test]
fn a_changed_number_goes_back_once_and_is_fixed() {
    let (reply, state, ev, seen) = write(ROUNDED, GOOD, Some(0));
    assert_eq!((reply.as_str(), state), (GOOD, "fixed"));
    assert_eq!(seen.len(), 2);
    // the fix message names the exact numbers
    assert!(seen[1].contains("missing: 9,834.23, 8,850.80") && seen[1].contains("٩٨٣٤, ٨٨٥١"), "{}", seen[1]);
    assert_eq!(ev.last().unwrap(), &ChatEvent::Replace { text: GOOD.into() });
}

#[test]
fn still_wrong_shows_the_brains_own_answer() {
    let (reply, state, ev, _) = write(ROUNDED, ROUNDED, Some(0));
    assert_eq!(state, "brain");
    assert_eq!(reply, "Subtotal 8,551.50. VAT 15% = 1,282.73.\ntotal 9,834.23 KWD; with 10% off 8,850.80 KWD (you give 983.43).");
    // shown once: the work box is emptied, the answer replaced
    let n = ev.len();
    assert_eq!(ev[n - 2], ChatEvent::Work { text: String::new(), all: true });
    assert_eq!(ev[n - 1], ChatEvent::Replace { text: reply.clone() });
}

#[test]
fn jais_could_not_load_or_answer() {
    let (_, state, ev, seen) = write(GOOD, GOOD, None);
    assert_eq!(state, "load");
    assert!(seen.is_empty(), "nothing is asked of a model that isn't loaded");
    assert!(!ev.iter().any(|e| matches!(e, ChatEvent::Route { .. })), "no step-2 line when Jais never came");
    // an engine that is gone
    let chat = ChatDesk::default();
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    drop(l);
    let mut ev = vec![];
    let (reply, state, _) = chat.write_reply(port, "jais", "EgyptianArabic", Q, WORK, Some(0), None, &AtomicBool::new(false), &mut |e| ev.push(e));
    assert_eq!(state, "load");
    assert!(reply.starts_with("Subtotal 8,551.50"));
}

/// The saved chat keeps both steps, so a reopened chat shows the same thing.
#[test]
fn saved_turn_keeps_both_steps() {
    let mut t = SavedTurn::default();
    for e in [
        ChatEvent::Plan { job: "EgyptianArabic".into(), sure: true, model: "brain".into(), why: "best".into(), unload: vec![] },
        ChatEvent::Route { model: "brain".into(), job: "EgyptianArabic".into(), load_ms: 9_400, other: None, step: 1 },
        ChatEvent::Work { text: "Subtotal ".into(), all: false },
        ChatEvent::Work { text: "8,551.50".into(), all: false },
        ChatEvent::Route { model: "jais".into(), job: "EgyptianArabic".into(), load_ms: 6_100, other: None, step: 2 },
        ChatEvent::Token { text: GOOD.into() },
        ChatEvent::Writer { state: "ok".into() },
    ] { record(&mut t, &e); }
    let th = t.think.clone().unwrap();
    assert_eq!((th.model.as_str(), th.load_ms, th.text.as_str()), ("brain", 9_400, "Subtotal 8,551.50"));
    assert_eq!((t.model.as_str(), t.load_ms, t.answer.as_str(), t.writer.as_str()), ("jais", 6_100, GOOD, "ok"));
    // the screen reads these shapes (src/chat.ts)
    let j = |e: ChatEvent| serde_json::to_string(&e).unwrap();
    assert_eq!(j(ChatEvent::Work { text: "x".into(), all: false }), r#"{"kind":"work","text":"x","all":false}"#);
    assert_eq!(j(ChatEvent::Writer { state: "fixed".into() }), r#"{"kind":"writer","state":"fixed"}"#);
    let saved = serde_json::to_string(&t).unwrap();
    assert!(saved.contains(r#""think":{"model":"brain","load_ms":9400,"text":"Subtotal 8,551.50"}"#) && saved.contains(r#""writer":"ok""#));
    // an old saved chat (no think, no writer) still opens
    let old: SavedTurn = serde_json::from_str(r#"{"user":"a","answer":"b"}"#).unwrap();
    assert!(old.think.is_none() && old.writer.is_empty());
}
