//! C-AI + C-U1–U4 in the chat: the AI calls `run_code` itself; a pretend model replays scripted
//! rounds, the REAL locked box runs the code (bubblewrap here, AppContainer on Windows).

use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use superapp_codebox::CodeBox;
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::code_tool::{named_by_ali, save_unique, CodeTool};
use superapp_desktop_lib::tool_box::{ToolBox, ToolNote};
use superapp_engine::stream::{Answer, ChatError, Msg, Piece, ToolCall};

fn tmp(name: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("sa_code_{name}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
fn desk(name: &str) -> (ChatDesk, PathBuf) {
    let d = tmp(name);
    let cb = CodeBox { python: superapp_desktop_lib::code_tool::python(), runner: superapp_desktop_lib::code_tool::find_runner(None).expect("runner.py"), root: d.join("runs") };
    (ChatDesk::default().with_tools(ToolBox { code: Some(CodeTool { cb, save_dir: d.join("Code results") }), ..Default::default() }), d)
}
fn ans(text: &str, calls: Vec<ToolCall>) -> Answer { Answer { text: text.into(), thinking: String::new(), finish: if calls.is_empty() { "stop".into() } else { "tool_calls".into() }, first_ms: Some(1), total_ms: 2, pieces: 1, tool_calls: calls } }
fn code(args: serde_json::Value) -> ToolCall { ToolCall { id: String::new(), name: "run_code".into(), arguments: args.to_string() } }

/// One turn; `allow` answers every code question (Allow once / No). Returns events and bodies.
fn turn(d: &ChatDesk, rounds: Vec<Answer>, text: &str, allow: bool) -> (Answer, Vec<ChatEvent>, Vec<serde_json::Value>) {
    let mut i = 0;
    let mut bodies = vec![];
    let mut send = |body: String, on: &mut dyn FnMut(&Piece)| -> Result<Answer, ChatError> {
        bodies.push(serde_json::from_str::<serde_json::Value>(&body).unwrap());
        let a = rounds[i.min(rounds.len() - 1)].clone();
        i += 1;
        on(&Piece::Text(a.text.clone()));
        Ok(a)
    };
    let msgs = vec![Msg { role: "system".into(), content: "sys".into() }, Msg { role: "user".into(), content: text.into() }];
    let mut ev = vec![];
    let a = d.answer_with_tools(&mut send, "m", &msgs, text, None, &AtomicBool::new(false), &mut |e| {
        if let ChatEvent::CodeAsk { ask } = &e { assert!(d.code_answer(ask.id, allow)); }
        ev.push(e)
    }).unwrap();
    (a, ev, bodies)
}
fn notes(ev: &[ChatEvent]) -> Vec<ToolNote> { ev.iter().filter_map(|e| match e { ChatEvent::Tool { phase, note } if phase == "done" => Some(note.clone()), _ => None }).collect() }
fn asks(ev: &[ChatEvent]) -> Vec<String> { ev.iter().filter_map(|e| match e { ChatEvent::CodeAsk { ask } => Some(ask.why.clone()), _ => None }).collect() }

#[test]
fn runs_and_the_answer_is_checked_against_the_output() {
    let (d, _) = desk("run");
    let c = code(json!({"purpose": "Average day rate", "code": "rates = [1200, 1350, 980]\nprint(sum(rates) / len(rates))"}));
    let (a, ev, bodies) = turn(&d, vec![ans("", vec![c]), ans("The average day rate is 1176.67 KWD.", vec![])], "average of 1200, 1350 and 980", true);
    let n = notes(&ev);
    assert_eq!((n[0].ok, n[0].output.as_str(), n[0].input.as_str()), (true, "ok", "Average day rate"));
    assert_eq!(n[0].code.as_ref().unwrap().stdout, "1176.6666666666667\n");
    assert!(bodies[0]["tools"].as_array().unwrap().iter().any(|t| t["function"]["name"] == "run_code"));
    assert!(bodies[1].to_string().contains("1176.6666666666667"), "the AI reads the output");
    // 1176.67 is a rounding of the printed 1176.666…: the number check accepts it
    assert_eq!(a.text, "The average day rate is 1176.67 KWD.");
    assert!(asks(&ev).is_empty(), "reading and maths code runs by itself (C-U1)");
}

#[test]
fn fails_fixes_itself_at_most_3_tries() {
    let (d, _) = desk("tries");
    let bad = |i: usize| code(json!({"purpose": "p", "code": format!("print(undefined_{i})")}));
    let (_, ev, bodies) = turn(&d, vec![ans("", vec![bad(1)]), ans("", vec![bad(2)]), ans("", vec![bad(3)]), ans("", vec![bad(4)]), ans("It didn't work: a name was missing.", vec![])], "x", true);
    let n = notes(&ev);
    assert_eq!(n.iter().map(|x| x.output.as_str()).collect::<Vec<_>>(), vec!["failed", "failed", "failed", "stopped"]);
    assert_eq!(n.iter().map(|x| x.code.as_ref().unwrap().tries).collect::<Vec<_>>(), vec![1, 2, 3, 4]);
    let back = bodies[1].to_string();
    assert!(back.contains("NameError") && back.contains("2 tries left"), "{back}");
    assert!(bodies[3].to_string().contains("stop and tell Ali"));
    // a fixed second try works and says "try 2"
    let (_, ev, _) = turn(&d, vec![ans("", vec![bad(1)]), ans("", vec![code(json!({"purpose": "p", "code": "print(5)"}))]), ans("5", vec![])], "x", true);
    let n = notes(&ev);
    assert_eq!((n[1].ok, n[1].code.as_ref().unwrap().tries), (true, 2));
}

#[test]
fn internet_asks_every_time() {
    let (d, _) = desk("net");
    let c = code(json!({"purpose": "Check a site", "internet": true, "code": "import socket\nsocket.socket()\nprint('ready')"}));
    let (_, ev, bodies) = turn(&d, vec![ans("", vec![c.clone()]), ans("ok", vec![])], "x", false);
    assert_eq!(asks(&ev), vec!["internet"]);
    assert_eq!(notes(&ev)[0].output, "refused:internet");
    assert!(bodies[1].to_string().contains("Ali said No"));
    let (_, ev, _) = turn(&d, vec![ans("", vec![c]), ans("ok", vec![])], "x", true);
    assert_eq!((asks(&ev), notes(&ev)[0].ok), (vec!["internet".to_string()], true));
    assert_eq!(notes(&ev)[0].code.as_ref().unwrap().stdout, "ready\n");
}

#[test]
fn saving_asks_and_never_replaces() {
    let (d, dir) = desk("save");
    let c = code(json!({"purpose": "Make the rate table", "save": true, "code": "open('out/rates.csv','w').write('crane,day\\nLTM 1100,1200\\n')\nprint('done')"}));
    let (_, ev, _) = turn(&d, vec![ans("", vec![c.clone()]), ans("Saved.", vec![])], "x", true);
    assert_eq!(asks(&ev), vec!["save"]);
    let det = notes(&ev)[0].code.clone().unwrap();
    assert_eq!(det.saved, vec![dir.join("Code results").join("rates.csv").display().to_string()]);
    let (_, ev, _) = turn(&d, vec![ans("", vec![c.clone()]), ans("Saved.", vec![])], "x", true);
    assert!(notes(&ev)[0].code.as_ref().unwrap().saved[0].ends_with("rates (2).csv"));
    assert_eq!(std::fs::read_to_string(dir.join("Code results").join("rates.csv")).unwrap(), "crane,day\nLTM 1100,1200\n");
    let (_, ev, _) = turn(&d, vec![ans("", vec![c]), ans("ok", vec![])], "x", false);
    let det = notes(&ev)[0].code.clone().unwrap();
    assert_eq!((det.saved.len(), det.not_saved.clone()), (0, vec!["rates.csv".to_string()]));
    assert_eq!(std::fs::read_dir(dir.join("Code results")).unwrap().count(), 2, "No → nothing saved");
    // without save:true nobody is asked and nothing is kept
    let (_, ev, _) = turn(&d, vec![ans("", vec![code(json!({"purpose": "p", "code": "open('out/x.txt','w').write('1')"}))]), ans("ok", vec![])], "x", true);
    assert!(asks(&ev).is_empty());
    assert_eq!(notes(&ev)[0].code.as_ref().unwrap().not_saved, vec!["x.txt".to_string()]);
    // the run folders are cleaned
    assert_eq!(std::fs::read_dir(dir.join("runs")).map(|r| r.count()).unwrap_or(0), 0);
}

#[test]
fn only_files_ali_named() {
    let (d, dir) = desk("files");
    let f = dir.join("fleet.csv");
    std::fs::write(&f, "crane,tons\nLTM 1100,100\nGMK 5250,250\n").unwrap();
    let path = f.display().to_string();
    let read = code(json!({"purpose": "Total tons", "files": [path], "code": "import csv\nprint(sum(int(r['tons']) for r in csv.DictReader(open('in/fleet.csv'))))"}));
    let (_, ev, _) = turn(&d, vec![ans("", vec![read.clone()]), ans("350 tons.", vec![])], &format!("add up the tons in {path}"), true);
    assert_eq!(notes(&ev)[0].code.as_ref().unwrap().stdout, "350\n");
    // the same path, but Ali never named it → refused, nothing copied
    let (_, ev, bodies) = turn(&d, vec![ans("", vec![read]), ans("ok", vec![])], "add up my fleet", true);
    assert_eq!(notes(&ev)[0].output, "refused:file");
    assert!(bodies[1].to_string().contains("isn't a file Ali named"));
    assert!(named_by_ali("C:\\Users\\Ali\\Documents\\rates.xlsx", &["افتح \"c:/users/ali/documents/rates.xlsx\" من فضلك"]));
    assert!(!named_by_ali("C:\\Users\\Ali\\secrets.txt", &["افتح rates.xlsx"]));
    assert!(!named_by_ali("", &["x"]));
}

#[test]
fn save_unique_names() {
    let d = tmp("uniq");
    let src = d.join("src.txt");
    std::fs::write(&src, "a").unwrap();
    let out = d.join("out");
    let names: Vec<String> = (0..4).map(|_| save_unique(&out, "report.xlsx", &src).unwrap().file_name().unwrap().to_string_lossy().into()).collect();
    assert_eq!(names, vec!["report.xlsx", "report (2).xlsx", "report (3).xlsx", "report (4).xlsx"]);
    assert_eq!(save_unique(&out, "../../evil.txt", &src).unwrap().parent().unwrap(), out, "a path can't leave the folder");
    assert_eq!(save_unique(&out, ".bashrc", &src).unwrap().file_name().unwrap(), "result", "hidden names are renamed");
}

#[test]
fn skill_scripts_run_only_in_the_box() {
    let (d, dir) = desk("skill");
    let skills = dir.join("skills");
    std::fs::create_dir_all(skills.join("fleet-costs").join("scripts")).unwrap();
    std::fs::write(skills.join("fleet-costs").join("SKILL.md"), "---\nname: fleet-costs\ndescription: Fleet running costs.\n---\nRun scripts/cost.py.\n").unwrap();
    std::fs::write(skills.join("fleet-costs").join("scripts").join("cost.py"), "print('fuel', 3 * 450)\n").unwrap();
    std::fs::write(dir.join("outside.py"), "print('should never be copied')\n").unwrap();
    let d = d.with_skills(superapp_desktop_lib::skills_store::SkillStore::new(skills));
    d.set_turn_skill(Some("fleet-costs".into()));
    let run = code(json!({"purpose": "Fuel cost", "skill_files": ["scripts/cost.py"], "code": "import runpy\nrunpy.run_path('in/cost.py', run_name='__main__')"}));
    let (_, ev, _) = turn(&d, vec![ans("", vec![run]), ans("Fuel: 1350.", vec![])], "fuel cost", true);
    assert_eq!(notes(&ev)[0].code.as_ref().unwrap().stdout, "fuel 1350\n");
    for bad in ["../outside.py", "scripts/../../outside.py", "/etc/passwd", "SKILL.md.bak"] {
        let (_, ev, _) = turn(&d, vec![ans("", vec![code(json!({"purpose": "p", "skill_files": [bad], "code": "print(1)"}))]), ans("ok", vec![])], "x", true);
        assert_eq!(notes(&ev)[0].output, "refused:file", "{bad}");
    }
    // no skill in use this answer → none of its files
    d.set_turn_skill(None);
    let (_, ev, _) = turn(&d, vec![ans("", vec![code(json!({"purpose": "p", "skill_files": ["scripts/cost.py"], "code": "print(1)"}))]), ans("ok", vec![])], "x", true);
    assert_eq!(notes(&ev)[0].output, "refused:file");
}

/// Which Python the app uses (one place): the setting, else the one shipped with the app, else the system's.
#[test]
fn python_choice_setting_then_shipped_then_system() {
    use superapp_desktop_lib::code_tool::python_for;
    let d = std::env::temp_dir().join(format!("pyfor-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let system: std::path::PathBuf = if cfg!(windows) { "python".into() } else { "python3".into() };
    // nothing shipped yet → the system's
    assert_eq!(python_for(None, Some(&d)), system);
    assert_eq!(python_for(None, None), system);
    // shipped with the app → that one
    let shipped = if cfg!(windows) { d.join("python").join("python.exe") } else { d.join("python").join("bin").join("python3") };
    std::fs::create_dir_all(shipped.parent().unwrap()).unwrap();
    std::fs::write(&shipped, b"").unwrap();
    assert_eq!(python_for(None, Some(&d)), shipped);
    // a folder with that name is not a Python
    let d2 = d.join("other");
    std::fs::create_dir_all(if cfg!(windows) { d2.join("python").join("python.exe") } else { d2.join("python").join("bin").join("python3") }).unwrap();
    assert_eq!(python_for(None, Some(&d2)), system);
    // the setting always wins; an empty one is ignored
    assert_eq!(python_for(Some("C:/mine/python.exe".into()), Some(&d)), std::path::PathBuf::from("C:/mine/python.exe"));
    assert_eq!(python_for(Some("  ".into()), Some(&d)), shipped);
    std::fs::remove_dir_all(&d).unwrap();
}

/// Found on the first Windows build (2026-12-07): Windows' Python wrote to a pipe in cp1252 and crashed on
/// Arabic or "✓". Every helper's Python is started by `code_tool::python_cmd` (-I -X utf8): Arabic goes
/// in and comes out whole, even when the parent asks for cp1252 (which -I must ignore).
#[test]
fn python_speaks_utf8_through_pipes() {
    use std::io::Write;
    use superapp_desktop_lib::code_tool::{python_cmd, PY_FLAGS};
    assert_eq!(PY_FLAGS, ["-I", "-X", "utf8"]);
    let py = superapp_desktop_lib::code_tool::python();
    let mut c = python_cmd(&py);
    c.env("PYTHONIOENCODING", "cp1252").args(["-c", "import sys; t = sys.stdin.read(); print(sys.flags.utf8_mode, sys.stdout.encoding, t + ' ✓')"]);
    let mut ch = c.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    ch.stdin.take().unwrap().write_all("ونش ١٠٠ طن".as_bytes()).unwrap();
    let out = ch.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), "1 utf-8 ونش ١٠٠ طن ✓");
}

/// The one shared place: no other code starts Python by itself (it would miss -X utf8 or -I).
#[test]
fn python_is_started_only_by_python_cmd() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        let text = std::fs::read_to_string(e.path()).unwrap();
        for (i, line) in text.lines().enumerate() {
            let l = line.replace(' ', "");
            let bad = l.contains(".arg(\"-I\")") || (l.contains("Command::new(") && l.to_lowercase().contains("python"));
            let allowed = e.file_name() == "code_tool.rs" && l.contains("Command::new(python)");
            assert!(!bad || allowed, "{}:{} starts Python by itself: {line}", e.file_name().to_string_lossy(), i + 1);
        }
    }
}

/// Tests find Python the app's way (`code_tool::python()`: SUPERAPP_PYTHON → shipped → system), never by a
/// fixed name: Windows has no "python3", and its own Python lacks the helper libraries (the Windows build
/// points SUPERAPP_PYTHON at the packed one). Found before the 4th Windows build, 2026-12-07.
#[test]
fn tests_find_python_the_apps_way() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let fixed = ["\"python3\".into()", "Command::new(\"python"];
    for e in std::fs::read_dir(&dir).unwrap().flatten() {
        let text = std::fs::read_to_string(e.path()).unwrap();
        for (i, line) in text.lines().enumerate() {
            let l = line.replace(' ', "");
            assert!(!fixed.iter().any(|f| l.contains(f)) || l.contains("cfg!(windows)"), "{}:{} uses a fixed Python name: {line}", e.file_name().to_string_lossy(), i + 1);
        }
    }
}
