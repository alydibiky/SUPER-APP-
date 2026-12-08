//! DS2a–c in the chat: the Save card (save_assistant waits for Ali's Save / Change / Not now), the
//! "Using: …" chip picked by code, "which one?" when two fit, Change for this chat, and the assistant's
//! look reaching the PowerPoint (code sets the theme). A pretend model replays scripted rounds; the REAL
//! assistants store and maker are used.

use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use superapp_desktop_lib::activity_store::from_note;
use superapp_desktop_lib::assistants_store::{Assistant, AssistantStore};
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::code_tool::CodeAsk;
use superapp_desktop_lib::file_tool::{find_maker, FileTool};
use superapp_desktop_lib::tool_box::{ToolBox, ToolNote};
use superapp_engine::stream::{Answer, ChatError, Msg, Piece, ToolCall};

fn tmp(name: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("sa_asstchat_{name}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
fn store(d: &std::path::Path) -> AssistantStore { AssistantStore::new(d.join("assistants"), d.join("brand")) }
fn desk(d: &std::path::Path) -> ChatDesk { ChatDesk::default().with_tools(ToolBox { assistants: Some(store(d)), ..Default::default() }) }
fn ans(text: &str, calls: Vec<ToolCall>) -> Answer { Answer { text: text.into(), thinking: String::new(), finish: if calls.is_empty() { "stop".into() } else { "tool_calls".into() }, first_ms: Some(1), total_ms: 2, pieces: 1, tool_calls: calls } }
fn call(name: &str, args: serde_json::Value) -> ToolCall { ToolCall { id: String::new(), name: name.into(), arguments: args.to_string() } }

/// One turn; `tap` answers the Save card (and may set Ali's own changes first).
fn turn(d: &ChatDesk, rounds: Vec<Answer>, text: &str, tap: &mut dyn FnMut(&ChatDesk, &CodeAsk) -> bool) -> (Vec<ChatEvent>, Vec<serde_json::Value>, Vec<CodeAsk>) {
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
    let (mut ev, mut asked) = (vec![], vec![]);
    d.answer_with_tools(&mut send, "m", &msgs, text, None, &AtomicBool::new(false), &mut |e| {
        if let ChatEvent::CodeAsk { ask } = &e { asked.push(ask.clone()); let yes = tap(d, ask); assert!(d.code_answer(ask.id, yes)); }
        // DS3b: every deck asks for a look first; these tests use the first look offered
        if let ChatEvent::LooksAsk { ask } = &e { assert!(d.looks_answer(ask.id, Some(format!("use:{}", ask.looks[0].look)))); }
        ev.push(e)
    }).unwrap();
    (ev, bodies, asked)
}
fn notes(ev: &[ChatEvent]) -> Vec<ToolNote> { ev.iter().filter_map(|e| match e { ChatEvent::Tool { phase, note } if phase == "done" => Some(note.clone()), _ => None }).collect() }

const ALI: &str = "لما أعمل عروض أسعار لعملاء الخليج، استخدم ثيم النيل الذهبي ورد بالعربي الفصحى والدينار بثلاث خانات";
fn save_call() -> ToolCall {
    call("save_assistant", json!({ "name": "Crane quotes · Gulf clients", "theme": "nile", "answers": "Formal Arabic, KWD with 3 decimals", "used_when": ["quote", "عرض سعر", "Gulf clients", "عملاء الخليج"] }))
}

#[test]
fn ali_says_it_in_chat_and_taps_save() {
    let d0 = tmp("save");
    let d = desk(&d0);
    let (ev, bodies, asked) = turn(&d, vec![ans("", vec![save_call()]), ans("Saved.", vec![])], ALI, &mut |_, _| true);
    // the tool is offered, the card shows what was understood, nothing saved before the tap
    assert!(bodies[0]["tools"].as_array().unwrap().iter().any(|t| t["function"]["name"] == "save_assistant"));
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].why, "assistant");
    assert_eq!(asked[0].facts.iter().map(|f| f[0].as_str()).collect::<Vec<_>>(), vec!["name", "theme", "answers", "used_when"]);
    assert_eq!(asked[0].facts[3][1], "quote · عرض سعر · Gulf clients · عملاء الخليج");
    let n = &notes(&ev)[0];
    assert_eq!((n.output.as_str(), n.input.as_str()), ("saved", "Crane quotes · Gulf clients"));
    let s = store(&d0);
    assert_eq!(s.list().len(), 1);
    assert_eq!(s.list()[0].id, n.group);
    // "What happened" gets a line with Undo (the assistant's id)
    let e = from_note(n, 1).unwrap();
    assert_eq!((e.kind.as_str(), e.what.as_str(), e.assistant.as_deref()), ("memory", "assistant_saved", Some(n.group.as_str())));
    // Undo = to the trash
    s.delete(&n.group).unwrap();
    assert!(s.list().is_empty());
}

#[test]
fn not_now_saves_nothing_and_change_saves_alis_version() {
    let d0 = tmp("change");
    let d = desk(&d0);
    let (ev, bodies, _) = turn(&d, vec![ans("", vec![save_call()]), ans("OK.", vec![])], ALI, &mut |_, _| false);
    assert_eq!(notes(&ev)[0].output, "not_now");
    assert!(store(&d0).list().is_empty());
    assert!(bodies[1].to_string().contains("Not now"));
    // Change: Ali renames it and adds a word on the card, then taps Save: his version is saved
    let (ev, _, _) = turn(&d, vec![ans("", vec![save_call()]), ans("Saved.", vec![])], ALI, &mut |d, _| {
        *d.tools.assistant_edit.lock().unwrap() = Some(Assistant { name: "Gulf quotes".into(), theme: "steel".into(), answers: "Formal Arabic".into(), used_when: vec!["quote".into(), "Kuwait".into()], ..Default::default() });
        true
    });
    assert_eq!(notes(&ev)[0].output, "saved");
    let l = store(&d0).list();
    assert_eq!((l[0].name.as_str(), l[0].theme.as_str()), ("Gulf quotes", "steel"));
    assert_eq!(l[0].used_when, vec!["quote", "Kuwait"]);
}

#[test]
fn a_bad_draft_goes_back_to_the_ai_without_a_card() {
    let d0 = tmp("bad");
    let d = desk(&d0);
    let bad = call("save_assistant", json!({ "name": "Quotes", "theme": "neon", "answers": "", "used_when": ["quote"] }));
    let (ev, bodies, asked) = turn(&d, vec![ans("", vec![bad]), ans("Fixed.", vec![])], "x", &mut |_, _| true);
    assert!(asked.is_empty(), "Ali never sees a card that can't be saved");
    assert_eq!(notes(&ev)[0].output, "refused:theme");
    assert!(bodies[1].to_string().contains("theme"));
}

fn two(s: &AssistantStore) -> (String, String) {
    let q = s.add(Assistant { name: "Crane quotes · Gulf clients".into(), theme: "nile".into(), answers: "Formal Arabic, KWD with 3 decimals, always asks the days and transport".into(), used_when: vec!["quote".into(), "عرض سعر".into(), "Kuwait".into(), "Al-Sayer".into()], ..Default::default() }, 1).unwrap();
    let f = s.add(Assistant { name: "Fleet decks".into(), theme: "steel".into(), answers: "English, short, one chart per brand".into(), used_when: vec!["fleet".into(), "PowerPoint".into(), "deck".into(), "عرض شرائح".into()], ..Default::default() }, 2).unwrap();
    (q, f)
}

fn step(d: &ChatDesk, text: &str, pick: Option<&str>) -> (Option<String>, Vec<ChatEvent>) {
    let mut ev = vec![];
    let note = d.assistant_step(text, &AtomicBool::new(false), &mut |e| {
        if let ChatEvent::AssistantAsk { id, .. } = &e { assert!(d.assistant_answer(*id, pick.map(String::from))); }
        ev.push(e)
    });
    (note, ev)
}
fn using(ev: &[ChatEvent]) -> Option<(String, String)> { ev.iter().find_map(|e| match e { ChatEvent::Using { chip } => Some((chip.id.clone(), chip.how.clone())), _ => None }) }

#[test]
fn code_picks_asks_when_two_fit_and_change_holds_for_the_chat() {
    let d0 = tmp("pick");
    let d = desk(&d0);
    let s = store(&d0);
    let (q, f) = two(&s);
    // the mock-up's example: the quote assistant, "Using: …" with how = auto, and its way of answering
    let (note, ev) = step(&d, "اعمل عرض سعر لمجموعة الساير: LTM 1100 خمس أيام بـ 1,200 دينار + نقل 350", None);
    assert_eq!(using(&ev), Some((q.clone(), "auto".into())));
    assert!(note.unwrap().contains("KWD with 3 decimals"));
    // nothing fits: no chip, no note (the brief, DS1)
    let (note, ev) = step(&d, "how is the weather?", None);
    assert!(note.is_none() && using(&ev).is_none());
    // two fit equally: Ali is asked; his pick holds for the rest of this chat
    let (_, ev) = step(&d, "a PowerPoint quote", Some(&f));
    let opts = ev.iter().find_map(|e| match e { ChatEvent::AssistantAsk { options, .. } => Some(options.clone()), _ => None }).unwrap();
    assert_eq!(opts.iter().map(|o| o.0.clone()).collect::<Vec<_>>(), vec![q.clone(), f.clone()]);
    assert_eq!(using(&ev), Some((f.clone(), "asked".into())));
    let (_, ev) = step(&d, "another PowerPoint quote", None);
    assert!(!ev.iter().any(|e| matches!(e, ChatEvent::AssistantAsk { .. })), "asked once per chat");
    assert_eq!(using(&ev), Some((f.clone(), "chosen".into())));
    // Change → "No assistant": nothing used in this chat
    d.choose_assistant(None);
    assert!(step(&d, "a quote for Kuwait", None).0.is_none());
    // a new chat lets the app pick again; "Used in N chats" counted once per chat
    d.clear();
    assert_eq!(using(&step(&d, "a quote for Kuwait", None).1), Some((q.clone(), "auto".into())));
    let uses = |id: &str| s.get(id).unwrap().uses;
    assert_eq!((uses(&q), uses(&f)), (2, 1));
    // switched off: never used
    s.set_on(&q, false).unwrap();
    d.clear();
    assert!(step(&d, "a quote for Kuwait", None).0.is_none());
}

#[test]
fn the_assistants_look_reaches_the_powerpoint() {
    let d0 = tmp("look");
    let docs = d0.join("Super App");
    let f = FileTool { python: superapp_desktop_lib::code_tool::python_for_tests(), maker: find_maker(None).unwrap(), work: d0.join("work"), templates: docs.join("Templates"), save_dir: docs, browser: None, fixed: Default::default(), brand: None, theme: Default::default(), look: Default::default(), tools: None };
    let d = ChatDesk::default().with_tools(ToolBox { files: Some(f), assistants: Some(store(&d0)), ..Default::default() });
    let (_, fleet) = two(&store(&d0));
    assert!(step(&d, "make the fleet deck", None).0.is_some());
    // the AI asked for Nile gold, but the assistant's look (Site steel) is what code builds
    let deck = json!({"type": "pptx", "name": "Fleet", "design": {"theme": "nile", "colors": {"bg": "FFFFFF"}}, "slides": [
        {"layout": "title", "title": "Our crane fleet", "sub": "150 people"},
        {"layout": "chart", "title": "XCMG is our largest brand", "chart": {"type": "bar", "rows": [["XCMG", 6], ["Sany", 5]]}}]});
    let (ev, _, _) = turn(&d, vec![ans("", vec![call("make_file", deck)]), ans("Done.", vec![])], "make the fleet deck", &mut |_, _| true);
    let n = notes(&ev);
    let dv = n[0].file.as_ref().unwrap().design.clone().expect("designed");
    assert_eq!(dv.theme, "Site steel", "{fleet}");
    // DS3b: the assistant's look is the first of the three looks, ready with one tap
    let first_look = ev.iter().find_map(|e| match e { ChatEvent::LooksAsk { ask } => Some(ask.looks[0].look.clone()), _ => None });
    assert_eq!(first_look.as_deref(), Some("steel"));
    // with no assistant, the AI's own choice is used again
    d.choose_assistant(None);
    assert!(step(&d, "make the fleet deck", None).0.is_none());
    let deck = json!({"type": "pptx", "name": "Fleet2", "design": {"theme": "nile"}, "slides": [{"layout": "title", "title": "Our crane fleet", "sub": "150 people"}, {"layout": "big", "big": "150", "title": "people"}]});
    let (ev, _, _) = turn(&d, vec![ans("", vec![call("make_file", deck)]), ans("Done.", vec![])], "x", &mut |_, _| true);
    assert_eq!(notes(&ev)[0].file.as_ref().unwrap().design.as_ref().unwrap().theme, "Nile gold");
}
