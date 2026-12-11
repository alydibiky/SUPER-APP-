//! Learn's laptop side: the real learn_app.py is called end to end (the starter lessons come in on the first view,
//! a lesson finished adds its 5 words as cards, the next card says what each button does, answers move the counts,
//! Undo puts it back), and commands the screen may not send are refused before Python runs.
use serde_json::json;
use superapp_desktop_lib::code_tool;
use superapp_desktop_lib::learn_desk::{find_script, LearnDesk, CMDS, LOCAL_CMDS};

fn desk(tag: &str) -> LearnDesk {
    let dir = std::env::temp_dir().join(format!("sa_learn_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    LearnDesk { python: code_tool::python_for_tests(), script: find_script(None).expect("learn_app.py"), dir }
}
const NOW: &str = "2026-12-11T07:00:00+00:00";

#[test]
fn a_day_of_learning() {
    let d = desk("day");
    let v = d.call(json!({ "cmd": "view", "now": NOW })).unwrap();
    assert_eq!(v["lessons"].as_array().unwrap().len(), 4, "the starter lessons");
    assert_eq!(v["counts"], json!({ "new": 0, "review": 0, "total": 0 }));
    let l = d.call(json!({ "cmd": "lesson", "id": "tr-greetings-1" })).unwrap();
    assert_eq!(l["words"].as_array().unwrap().len(), 5);
    let g = d.call(json!({ "cmd": "grade", "exercise": l["exercises"][3], "given": "tesekkur ederim" })).unwrap();
    assert_eq!(g["grade"], "almost");
    assert_eq!(d.call(json!({ "cmd": "finish", "id": "tr-greetings-1", "now": NOW })).unwrap(), json!({ "done": true, "added": 5 }));
    let n = d.call(json!({ "cmd": "next", "now": NOW })).unwrap();
    assert_eq!(n["after"], json!({ "again": 60, "hard": 330, "good": 600, "easy": 691200 }));
    let a = d.call(json!({ "cmd": "answer", "id": n["id"], "rating": "easy", "now": NOW })).unwrap();
    assert_eq!(a["counts"]["total"], 4);
    assert_eq!(a["streak"], 1);
    assert_eq!(d.call(json!({ "cmd": "undo" })).unwrap()["id"], n["id"]);
    let c = d.call(json!({ "cmd": "add", "now": NOW, "card": { "front": "su", "back": "water", "tags": ["drinks"] } })).unwrap();
    assert_eq!(c["added"], true);
    let dup = d.call(json!({ "cmd": "add", "now": NOW, "card": { "front": "SU ", "back": "water" } })).unwrap();
    assert_eq!(dup["problems"], json!(["already_in_your_cards"]));
    let s = d.call(json!({ "cmd": "view", "now": NOW, "q": "drinks" })).unwrap();
    assert_eq!(s["cards"].as_array().unwrap().len(), 1);
    assert_eq!(d.call(json!({ "cmd": "morning", "now": NOW })).unwrap()["total"], 6);
    let _ = std::fs::remove_dir_all(&d.dir);
}

#[test]
fn only_known_commands() {
    assert!(CMDS.contains(&"view") && LOCAL_CMDS.contains(&"grade"));
    assert!(!CMDS.contains(&"read_photo"), "the photo goes through its own command (size limit, the pack check)");
    let d = desk("bad");
    assert_eq!(d.call(json!({ "cmd": "drop_everything" })).unwrap_err(), "bad_cmd");
    let _ = std::fs::remove_dir_all(&d.dir);
}
