//! The support helper's laptop side (SU-U3, SU-U5): Gmail is read only through Connections, and every reply goes
//! out only through Connections' one-approval-per-exact-email rule. Fake inboxes only: nothing reaches Google.

use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use superapp_desktop_lib::connections::*;
use superapp_desktop_lib::support_desk::{Mail, Support};

#[derive(Clone, Default)]
struct Keys(Arc<Mutex<HashSet<String>>>);
impl KeyStore for Keys {
    fn has(&self, app: &str) -> bool { self.0.lock().unwrap().contains(app) }
    fn remove(&mut self, app: &str) { self.0.lock().unwrap().remove(app); }
}

#[derive(Default)]
struct Fake { inbox: Vec<Value>, fetched: u32, sent: Vec<Card>, fail_send: bool }
impl Mail for Fake {
    fn fetch(&mut self) -> Result<Vec<Value>, String> { self.fetched += 1; Ok(std::mem::take(&mut self.inbox)) }
    fn send(&mut self, card: &Card) -> Result<(), String> {
        if self.fail_send { return Err("line_down".into()); }
        self.sent.push(card.clone());
        Ok(())
    }
}

const ANSWER: &str = "Press and hold the task, then choose Tomorrow.";

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_support_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn board(dir: &std::path::Path, ok: u32) -> Support {
    let script = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sidecar/support/board.py");
    let file = dir.join("support.json");
    let key = "how do i move a task to tomorrow";
    std::fs::write(&file, json!({ "emails": {}, "order": [], "answers": { "a1": { "id": "a1", "name": "Move a task", "text": ANSWER,
        "keys": [key], "ok": ok, "alone": 0, "stopped": false } } }).to_string()).unwrap();
    Support::new(superapp_desktop_lib::code_tool::python_for_tests(), script, Some(file))
}

fn mail(id: &str, body: &str) -> Value {
    json!({ "id": id, "from": "sara.m@gmail.com", "subject": "Question", "body": body, "at": "2026-12-09T09:30" })
}

fn conn(state: &str) -> Connections {
    let keys = Keys::default();
    let mut c = Connections::open(None, Box::new(keys.clone()));
    if state != "off" {
        keys.0.lock().unwrap().insert("gmail".into());
        c.connected("gmail").unwrap();
        if state == "sending" { c.allow_sending("gmail", true).unwrap(); }
    }
    c
}

fn card(s: &Support, id: &str) -> Value { s.view("2026-12-09", &conn("off")).unwrap()["cards"].as_array().unwrap().iter().find(|c| c["id"] == id).unwrap().clone() }

#[test]
fn gmail_is_read_only_through_connections() {
    let dir = tmp("gmail_read");
    let s = board(&dir, 0);
    let mut f = Fake { inbox: vec![mail("1", "How do I move a task to tomorrow?")], ..Default::default() };
    assert_eq!(s.fetch(&mut conn("off"), &mut f, "2026-12-10"), Err("gmail_not_connected".into()));
    assert_eq!(f.fetched, 0, "not connected: the inbox is never opened");
    let mut c = conn("reading");
    assert_eq!(s.fetch(&mut c, &mut f, "2026-12-10"), Ok(1));
    assert_eq!(c.view("2026-12-10").iter().find(|r| r.app.id == "gmail").unwrap().today.read, 1);
    assert_eq!(card(&s, "1")["column"], "drafts");
    // the board is kept on the laptop, in the app's folder
    assert!(std::fs::read_to_string(dir.join("support.json")).unwrap().contains("How do I move a task"));
}

#[test]
fn twenty_oks_go_alone_only_while_sending_is_allowed() {
    let dir = tmp("twenty");
    let s = board(&dir, 20);
    let mut f = Fake { inbox: vec![mail("1", "how do I move a task to tomorrow? 🙏")], ..Default::default() };
    s.fetch(&mut conn("reading"), &mut f, "2026-12-10").unwrap();
    assert!(f.sent.is_empty(), "reading only: nothing goes");
    assert_eq!(card(&s, "1")["column"], "drafts");
    f.inbox = vec![mail("2", "How do I move a task to tomorrow?"), mail("3", "How do I move a task to tomorrow? I was charged twice!")];
    s.fetch(&mut conn("sending"), &mut f, "2026-12-10").unwrap();
    assert_eq!(f.sent.len(), 1, "one exact email went by itself; the money one did not");
    assert_eq!((f.sent[0].text.as_str(), f.sent[0].to[0].as_str(), f.sent[0].subject.as_str()), (ANSWER, "sara.m@gmail.com", "Re: Question"));
    assert_eq!((card(&s, "2")["sent_by"].as_str(), card(&s, "3")["column"].as_str()), (Some("rule"), Some("needs_you")));
}

#[test]
fn ali_press_sends_once_and_a_failed_send_goes_back() {
    let dir = tmp("press");
    let s = board(&dir, 5);
    let mut f = Fake { inbox: vec![mail("1", "How do I move a task to tomorrow?"), mail("2", "How do I move a task to tomorrow?")], ..Default::default() };
    s.fetch(&mut conn("reading"), &mut f, "2026-12-10").unwrap();
    assert_eq!(s.decide(&mut conn("reading"), &mut f, "1", "send", None, "2026-12-10"), Err("sending_off".into()));
    assert_eq!(card(&s, "1")["column"], "drafts", "refused: nothing changed");
    let mut c = conn("sending");
    s.decide(&mut c, &mut f, "1", "send", None, "2026-12-10").unwrap();
    assert_eq!(f.sent.len(), 1);
    assert_eq!(s.view("2026-12-09", &c).unwrap()["answers"][0]["ok"], 6);
    assert!(s.decide(&mut c, &mut f, "1", "send", None, "2026-12-10").is_err(), "already answered: not sent twice");
    assert_eq!(f.sent.len(), 1);
    f.fail_send = true;
    assert_eq!(s.decide(&mut c, &mut f, "2", "edit", Some("Hold it, then Tomorrow.".into()), "2026-12-10"), Err("line_down".into()));
    let v = s.view("2026-12-09", &c).unwrap();
    assert_eq!(card(&s, "2")["column"], "drafts", "back in Drafts");
    assert_eq!(v["answers"][0]["ok"], 6, "a send that didn't go changes no count");
    s.decide(&mut c, &mut f, "2", "dont", None, "2026-12-10").unwrap();
    assert_eq!(s.view("2026-12-09", &c).unwrap()["answers"][0]["ok"], 0, "Don't send resets to 0");
}

#[test]
fn morning_card_adds_up() {
    let dir = tmp("morning");
    let s = board(&dir, 0);
    let mut f = Fake { inbox: vec![mail("1", "Refund please"), mail("2", "Thanks!"), mail("3", "How do I move a task to tomorrow?"), mail("4", "Where is the chart?")], ..Default::default() };
    s.fetch(&mut conn("reading"), &mut f, "2026-12-10").unwrap();
    let n = s.view("2026-12-09", &conn("reading")).unwrap()["summary"]["counts"].clone();
    assert_eq!(n, json!({ "answered": 0, "drafts": 2, "always": 1, "hard": 0, "no_reply": 1, "emails": 4 }));
}
