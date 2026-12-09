//! X1–X5 in the chat: the AI calls `excel_folder` itself (a pretend model replays scripted rounds), the REAL reader
//! opens real .xlsx files, the note lists file › sheet › cell (X2), and code's number check (AI1) catches a number
//! that is not in the file.

use rust_xlsxwriter::Workbook;
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::excel_folder::{ExcelFolder, Source};
use superapp_desktop_lib::tool_box::{ToolBox, ToolNote};
use superapp_engine::stream::{Answer, ChatError, Msg, Piece, ToolCall};

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_xlchat_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Cranes").unwrap();
    for (r, row) in [["Crane", "Tons", "Day rate EGP"], ["LTM 1100", "100", "38000"], ["GMK 5250", "250", "61500"]].iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            if let Ok(n) = v.parse::<f64>() { ws.write_number(r as u32, c as u16, n).unwrap(); } else { ws.write_string(r as u32, c as u16, *v).unwrap(); }
        }
    }
    wb.save(d.join("Price list 2026.xlsx")).unwrap();
    d
}
fn desk(f: &PathBuf) -> ChatDesk {
    let x = ExcelFolder::open(None);
    x.choose(Some(f.clone())).unwrap();
    ChatDesk::default().with_tools(ToolBox { excel: Some(Arc::new(x)), ..Default::default() })
}
fn ans(text: &str, calls: Vec<ToolCall>) -> Answer { Answer { text: text.into(), thinking: String::new(), finish: if calls.is_empty() { "stop".into() } else { "tool_calls".into() }, first_ms: Some(1), total_ms: 2, pieces: 1, tool_calls: calls } }
fn xl(args: serde_json::Value) -> ToolCall { ToolCall { id: String::new(), name: "excel_folder".into(), arguments: args.to_string() } }

fn turn(d: &ChatDesk, rounds: Vec<Answer>, text: &str) -> (Answer, Vec<ChatEvent>, Vec<serde_json::Value>) {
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
    let a = d.answer_with_tools(&mut send, "m", &msgs, text, None, &AtomicBool::new(false), &mut |e| ev.push(e)).unwrap();
    (a, ev, bodies)
}
fn notes(ev: &[ChatEvent]) -> Vec<ToolNote> { ev.iter().filter_map(|e| match e { ChatEvent::Tool { phase, note } if phase == "done" => Some(note.clone()), _ => None }).collect() }

#[test]
fn the_ai_finds_the_rate_and_says_where_it_came_from() {
    let f = folder("rate");
    let d = desk(&f);
    let (a, ev, bodies) = turn(&d, vec![
        ans("", vec![xl(json!({"op": "find", "query": "LTM 1100 day rate"}))]),
        ans("The LTM 1100 day rate is 38,000 EGP (Price list 2026.xlsx › Cranes › C2).", vec![]),
    ], "what's the day rate of the LTM 1100?");
    assert!(bodies[0]["tools"].as_array().unwrap().iter().any(|t| t["function"]["name"] == "excel_folder"), "offered when the folder exists");
    // read the text the AI gets (decoded), not the JSON spelling: in JSON a Windows path's "\" is written "\\"
    // (test rule corrected 2026-12-09 after Windows run 48319283199; the app was right)
    fn texts(v: &serde_json::Value, out: &mut Vec<String>) {
        match v { serde_json::Value::String(s) => out.push(s.clone()), serde_json::Value::Array(a) => a.iter().for_each(|x| texts(x, out)),
                  serde_json::Value::Object(o) => o.values().for_each(|x| texts(x, out)), _ => {} }
    }
    let mut said = vec![];
    texts(&bodies[0]["tools"], &mut said);
    assert!(said.iter().any(|s| s.contains(&f.display().to_string())), "the AI is told which folder");
    let n = notes(&ev);
    assert_eq!((n[0].ok, n[0].input.as_str()), (true, "find: LTM 1100 day rate"));
    assert_eq!(n[0].excel.as_ref().unwrap().sources, vec![Source { file: "Price list 2026.xlsx".into(), sheet: "Cranes".into(), cell: "A2".into() }]);
    assert!(bodies[1].to_string().contains("38000") && bodies[1].to_string().contains("Day rate EGP"), "the AI reads the row and its column titles");
    assert_eq!(a.text, "The LTM 1100 day rate is 38,000 EGP (Price list 2026.xlsx › Cranes › C2).");
    let checks: Vec<_> = ev.iter().filter_map(|e| match e { ChatEvent::ToolCheck { check } => Some(check.clone()), _ => None }).collect();
    assert!(checks.iter().all(|c| c.unknown.is_empty()), "38,000 is in the file: {checks:?}");
    let _ = std::fs::remove_dir_all(&f);
}

#[test]
fn a_number_not_in_the_file_is_caught() {
    let f = folder("wrong");
    let d = desk(&f);
    let (_, ev, bodies) = turn(&d, vec![
        ans("", vec![xl(json!({"op": "read", "file": "Price list 2026.xlsx"}))]),
        ans("The GMK 5250 costs 65,100 EGP a day.", vec![]),
        ans("Sorry: the GMK 5250 is 61,500 EGP a day (Price list 2026.xlsx › Cranes › C3).", vec![]),
    ], "GMK 5250 rate?");
    let checks: Vec<_> = ev.iter().filter_map(|e| match e { ChatEvent::ToolCheck { check } => Some(check.clone()), _ => None }).collect();
    assert!(checks.iter().any(|c| c.unknown.iter().any(|u| u.contains("65"))), "65,100 is not in the file: {checks:?}");
    assert!(bodies.len() >= 3, "the AI was told and answered again");
    let _ = std::fs::remove_dir_all(&f);
}

#[test]
fn nothing_outside_the_folder_and_no_tool_without_a_folder() {
    let f = folder("out");
    let d = desk(&f);
    let (_, ev, bodies) = turn(&d, vec![ans("", vec![xl(json!({"op": "read", "file": "../../etc/passwd.xlsx"}))]), ans("I can't open that.", vec![])], "x");
    assert!(!notes(&ev)[0].ok);
    assert!(bodies[1].to_string().contains("outside_folder"));
    // no folder at all → the tool isn't offered
    let none = ChatDesk::default().with_tools(ToolBox { excel: Some(Arc::new(ExcelFolder::open(None))), ..Default::default() });
    std::env::remove_var("OneDrive");
    if superapp_desktop_lib::excel_folder::find_onedrive(&|k| std::env::var(k).ok()).is_none() {
        let (_, _, bodies) = turn(&none, vec![ans("ok", vec![])], "x");
        assert!(!bodies[0].to_string().contains("excel_folder"), "not offered without a folder");
    }
    let _ = std::fs::remove_dir_all(&f);
}
