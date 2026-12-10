//! Support drafts by the laptop's model (the laptop side): a pretend engine on 127.0.0.1 answers like llama-server
//! (no internet, no real model). Checked: the model gets only the email's new words and Ali's approved answers; a
//! clean draft lands on the card; a draft with a promise or an invented number goes back once with the exact problem,
//! then "Draft needs you"; HARD → Needs you + Ask Claude; a busy engine leaves the card queued; Ali opening the card
//! stops the model; one card at a time; nothing is ever sent by itself.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use superapp_desktop_lib::local_model::{Model, PortModel};
use superapp_desktop_lib::support_desk::{Drafted, Support};
use superapp_engine::stream::Msg;

/// Answers each request with the next reply (the last one again when they run out). Keeps every request body.
fn engine(replies: Vec<&'static str>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(vec![]));
    let s2 = seen.clone();
    std::thread::spawn(move || {
        for (i, c) in l.incoming().flatten().enumerate() {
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
            s2.lock().unwrap().push(String::from_utf8(body).unwrap());
            let reply = replies[i.min(replies.len() - 1)];
            let chunk = json!({"choices":[{"delta":{"content": reply},"finish_reason":"stop"}]});
            let sse = format!("data: {chunk}\n\ndata: [DONE]\n\n");
            let mut c = c;
            let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{sse}", sse.len());
        }
    });
    (port, seen)
}

fn desk(name: &str) -> Support {
    let d = std::env::temp_dir().join(format!("sa_drafts_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let file = d.join("support.json");
    std::fs::write(&file, json!({ "emails": {}, "order": [], "answers": { "a1": { "id": "a1", "name": "Dark mode",
        "text": "Settings → Look → Dark.", "keys": ["how do i turn on dark mode"], "ok": 3, "alone": 0, "stopped": false } } }).to_string()).unwrap();
    let script = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sidecar/support/board.py");
    Support::new(superapp_desktop_lib::code_tool::python_for_tests(), script, Some(file))
}

fn sort(s: &Support, emails: &[(&str, &str)]) {
    let e: Vec<Value> = emails.iter().map(|(id, body)| json!({ "id": id, "from": "nour@gmail.com", "subject": "Question", "body": body, "at": "2026-12-09T09:30" })).collect();
    s.call(json!({ "cmd": "sort", "emails": e })).unwrap();
}
fn card(s: &Support, id: &str) -> Value { s.mem.lock().unwrap()["emails"][id].clone() }
fn model(port: u16) -> PortModel { PortModel { port, model: "writer".into() } }

const WIDGET: &str = "Hi,\nDoes the widget work on Android 14? 🙏\n\nOn Mon, 7 Dec 2026 Attune <support@attune> wrote:\n> Your ticket #904411 is open.";
const GOOD: &str = "Yes, the widget works on Android 14. Press and hold the home screen, then Widgets.";

#[test]
fn a_clean_draft_lands_on_the_card_and_is_not_sent() {
    let s = desk("clean");
    sort(&s, &[("1", WIDGET), ("2", "I want my money back!!!")]);
    assert_eq!(card(&s, "1")["ai"]["state"], "queued");
    assert!(card(&s, "2")["ai"].is_null(), "an always-you email is never drafted");
    let (port, seen) = engine(vec![GOOD]);
    assert_eq!(s.draft_one(&model(port)).unwrap(), Drafted::Card { id: "1".into(), state: "done".into(), asks: 1 });
    let c = card(&s, "1");
    assert_eq!((c["draft"].as_str().unwrap(), c["ai"]["state"].as_str().unwrap(), &c["sent_by"], c["column"].as_str().unwrap()), (GOOD, "done", &Value::Null, "drafts"));
    // only the email's new words and the approved answers went to the model (no quoted older mail, nothing else)
    let req = &seen.lock().unwrap()[0];
    assert!(req.contains("Android 14") && req.contains("Settings → Look → Dark.") && !req.contains("904411"), "{req}");
    assert!(req.contains("Write in the email's language: English"));
    assert_eq!(s.draft_one(&model(port)).unwrap(), Drafted::Nothing, "the always-you email is not queued");
}

#[test]
fn a_promise_goes_back_once_with_the_problem_then_fixed() {
    let s = desk("fix");
    sort(&s, &[("1", WIDGET)]);
    let (port, seen) = engine(vec!["Yes, it works on Android 14. We'll refund you 50 EGP.", GOOD]);
    assert_eq!(s.draft_one(&model(port)).unwrap(), Drafted::Card { id: "1".into(), state: "done".into(), asks: 2 });
    let second = &seen.lock().unwrap()[1];
    assert!(second.contains("Code checked your draft") && second.contains("refund") && second.contains("50"), "{second}");
    assert_eq!(card(&s, "1")["draft"], GOOD);
}

#[test]
fn twice_wrong_says_draft_needs_you_with_the_reason() {
    let s = desk("twice");
    sort(&s, &[("1", "ازاي اشغل الدارك مود؟")]);
    let (port, seen) = engine(vec!["افتح الإعدادات. رقم التذكرة 55821.", "افتح الإعدادات. رقم التذكرة 55821."]);
    assert_eq!(s.draft_one(&model(port)).unwrap(), Drafted::Card { id: "1".into(), state: "needs_you".into(), asks: 2 });
    let c = card(&s, "1");
    assert_eq!((c["draft"].as_str().unwrap(), c["ai"]["reason"].as_str().unwrap()), ("", "it wrote numbers that are not in the email (55821)"));
    assert!(seen.lock().unwrap()[0].contains("Egyptian Arabic"));
    assert_eq!(seen.lock().unwrap().len(), 2, "one rewrite only");
}

#[test]
fn hard_goes_to_needs_you_with_ask_claude() {
    let s = desk("hard");
    sort(&s, &[("1", "Sync between my two phones skips some reminders")]);
    let (port, _) = engine(vec!["HARD"]);
    assert_eq!(s.draft_one(&model(port)).unwrap(), Drafted::Card { id: "1".into(), state: "hard".into(), asks: 1 });
    let c = card(&s, "1");
    assert_eq!((c["column"].as_str().unwrap(), c["kind"].as_str().unwrap(), c["ask_claude"].as_bool().unwrap()), ("needs_you", "hard", true));
}

struct Busy;
impl Model for Busy {
    fn ask(&self, _: &str, _: &[Msg], _: u32, _: &AtomicBool) -> Result<String, String> { Err("busy".into()) }
}
/// Ali opens the card while the model is writing it.
struct OpensIt<'a>(&'a Support);
impl Model for OpensIt<'_> {
    fn ask(&self, _: &str, _: &[Msg], _: u32, cancel: &AtomicBool) -> Result<String, String> {
        self.0.open("1").unwrap();
        assert!(cancel.load(std::sync::atomic::Ordering::SeqCst), "opening the card stops the model");
        Err("stopped".into())
    }
}

#[test]
fn busy_engine_waits_and_opening_the_card_stops_it() {
    let s = desk("busy");
    sort(&s, &[("1", WIDGET), ("2", "How do I turn on dark mode?")]);
    // "2" matches the approved answer exactly: it is not for the AI
    assert!(card(&s, "2")["ai"].is_null());
    assert_eq!(s.draft_one(&Busy).unwrap(), Drafted::Wait("busy".into()));
    assert_eq!(card(&s, "1")["ai"]["state"], "queued");
    assert_eq!(s.queued(), 1);
    assert_eq!(s.draft_one(&OpensIt(&s)).unwrap(), Drafted::Card { id: "1".into(), state: "cancelled".into(), asks: 1 });
    assert_eq!((card(&s, "1")["ai"]["state"].as_str().unwrap(), card(&s, "1")["draft"].as_str().unwrap()), ("stopped", ""));
    assert_eq!(s.draft_one(&Busy).unwrap(), Drafted::Nothing, "a card Ali opened is not written by itself again");
    // "Write a draft with the AI" queues it again
    s.call(json!({ "cmd": "draft_again", "id": "1" })).unwrap();
    let (port, _) = engine(vec![GOOD]);
    assert_eq!(s.draft_one(&model(port)).unwrap(), Drafted::Card { id: "1".into(), state: "done".into(), asks: 1 });
}

#[test]
fn queued_cards_are_written_one_at_a_time_oldest_first() {
    let s = desk("order");
    sort(&s, &[("a", WIDGET), ("b", "Where is the weekly habits chart?"), ("c", "كيف أفعّل الوضع الداكن؟")]);
    let (port, seen) = engine(vec![GOOD, "The weekly chart is under Habits, then Week.", "افتح الإعدادات ثم المظهر ثم داكن."]);
    let ids: Vec<String> = (0..3).map(|_| match s.draft_one(&model(port)).unwrap() { Drafted::Card { id, .. } => id, d => panic!("{d:?}") }).collect();
    assert_eq!(ids, ["a", "b", "c"]);
    assert_eq!(seen.lock().unwrap().len(), 3);
    assert!(seen.lock().unwrap()[2].contains("formal Arabic"));
    assert!(s.mem.lock().unwrap()["emails"].as_object().unwrap().values().all(|c| c["sent_by"].is_null()), "nothing sent by itself");
}
