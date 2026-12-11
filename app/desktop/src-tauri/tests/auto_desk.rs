//! Automations' laptop side: the real automation_app.py end to end (a wrong rule is refused, a right one saved off,
//! run → board + reminder done and the email waiting for Ali, Undo), and unknown commands refused before Python.
use serde_json::json;
use superapp_desktop_lib::auto_desk::{find_script, AutoDesk, CMDS};
use superapp_desktop_lib::code_tool;

#[test]
fn an_rfq_rule_end_to_end() {
    let dir = std::env::temp_dir().join(format!("sa_auto_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let d = AutoDesk { python: code_tool::python_for_tests(), script: find_script(None).unwrap(), file: dir.join("automations.json"), lock: Default::default(), docs: dir.join("docs") };
    let rule = json!({ "name": "RFQ", "when": { "on": "email", "from_has": ["@deltasteel"], "subject_has": ["RFQ"] },
        "do": [{ "step": "add_to_board", "board": "RFQs" }, { "step": "remind", "in": "2 working days", "text": "Reply" },
               { "step": "send_email", "to": "samir@example.com", "asks_ali": true }] });
    let bad = json!({ "name": "x", "when": rule["when"], "do": [{ "step": "pay", "amount": "5000 EGP" }] });
    assert!(!d.call(json!({ "cmd": "save", "rule": bad })).unwrap()["problems"].as_array().unwrap().is_empty());
    let id = d.call(json!({ "cmd": "save", "rule": rule })).unwrap()["id"].clone();
    let v = d.call(json!({ "cmd": "view" })).unwrap();
    assert_eq!(v["state"]["automations"][0]["on"], false, "a new automation starts switched off");
    assert_eq!(v["state"]["auto_all"], false, "Do everything without asking me: off at the start");
    let ev = json!({ "on": "email", "from": "s@deltasteel.com", "subject": "RFQ 350 t", "at": "2026-12-10T08:15:00+00:00" });
    let r = d.call(json!({ "cmd": "run", "id": id, "event": ev })).unwrap();
    let states: Vec<_> = r["steps"].as_array().unwrap().iter().map(|s| s["state"].as_str().unwrap().to_string()).collect();
    assert_eq!(states, ["done", "done", "asks"]);
    assert_eq!(r["state"]["reminders"][0]["at"], "2026-12-14T08:15:00+00:00"); // Mon 14 Dec 10:15 Cairo
    let u = d.call(json!({ "cmd": "undo", "id": id, "run": r["id"] })).unwrap();
    assert_eq!(u["lines"].as_array().unwrap().len(), 2);
    assert!(CMDS.contains(&"run") && !CMDS.contains(&"due"));
    let _ = std::fs::remove_dir_all(&dir);
}
