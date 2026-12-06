//! The AI's tools in the chat (AI1, X-AI, M-AI), with a pretend model that replays scripted rounds and
//! the REAL maths helper (Python + SymPy) and the real memory store.
//! - maths: the model calls the tool, the helper computes and checks, the model explains; a wrong
//!   number in the explanation is caught by code and the model is made to correct it ("✎").
//! - remember / recall: saved safely, passwords refused, the same fact kept once, found in any spelling.
//! - generators: the number check (2,500 every run; 10,000 + held-out --ignored) and memory calls.

use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::memory_store::MemoryStore;
use superapp_desktop_lib::tool_box::{unknown_numbers, MathsHelper, ToolBox};
use superapp_engine::rng::Rng;
use superapp_engine::stream::{Answer, ChatError, Msg, Piece, ToolCall};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_tools_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn helper() -> Option<MathsHelper> {
    let m = MathsHelper::find(None)?;
    // the helper needs Python with SymPy; say so plainly if this machine has none
    match m.ask(&json!({"op": "evaluate", "expr": "1+1"})) { Ok(_) => Some(m), Err(e) => { println!("SKIPPED maths: {e}"); None } }
}

fn ans(text: &str, calls: Vec<ToolCall>) -> Answer {
    Answer { text: text.into(), thinking: String::new(), finish: if calls.is_empty() { "stop".into() } else { "tool_calls".into() }, first_ms: Some(3), total_ms: 5, pieces: 1, tool_calls: calls }
}
fn call(name: &str, args: serde_json::Value) -> ToolCall { ToolCall { id: String::new(), name: name.into(), arguments: args.to_string() } }

/// Run one turn against scripted rounds; returns the answer, the events and the request bodies.
fn turn(desk: &ChatDesk, rounds: Vec<Answer>, text: &str) -> (Answer, Vec<ChatEvent>, Vec<serde_json::Value>) {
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
    // M-U2: a price to remember now asks Ali first; these tests answer "Remember" (no-answer cases: memory_chat.rs)
    let a = desk.answer_with_tools(&mut send, "m", &msgs, text, None, &AtomicBool::new(false), &mut |e| {
        if let ChatEvent::CodeAsk { ask } = &e { assert!(desk.code_answer(ask.id, true)); }
        ev.push(e)
    }).unwrap();
    (a, ev, bodies)
}

fn notes(ev: &[ChatEvent]) -> Vec<superapp_desktop_lib::tool_box::ToolNote> {
    ev.iter().filter_map(|e| match e { ChatEvent::Tool { phase, note } if phase == "done" => Some(note.clone()), _ => None }).collect()
}
fn check_of(ev: &[ChatEvent]) -> Option<superapp_desktop_lib::tool_box::ToolCheck> {
    ev.iter().find_map(|e| match e { ChatEvent::ToolCheck { check } => Some(check.clone()), _ => None })
}

#[test]
fn maths_tool_right_and_wrong_explanations() {
    let Some(m) = helper() else { return };
    let desk = ChatDesk::default().with_tools(ToolBox { maths: Some(m), memory: None, code: None, files: None });
    let solve = call("maths", json!({"op": "solve", "expr": "x^2 - 25x + 150 = 0"}));
    // right: the explanation's numbers are the tool's
    let (a, ev, bodies) = turn(&desk, vec![ans("", vec![solve.clone()]), ans("The answers are x = 10 and x = 15.", vec![])], "حل x² − 25x + 150 = 0");
    let n = notes(&ev);
    assert_eq!(n.len(), 1);
    assert!(n[0].ok && n[0].checked && n[0].output == "x = 10 ; x = 15", "{:?}", n[0]);
    // X-U1/X-U2: the card gets what was understood, the request (for Edit) and the checked steps
    let md = n[0].maths.clone().expect("maths detail");
    assert_eq!(md.understood, vec!["x^2 - 25*x + 150 = 0".to_string()]);
    assert_eq!(md.req, json!({"op": "solve", "expr": "x^2 - 25x + 150 = 0"}));
    assert_eq!(md.steps.iter().map(|s| s.say.as_str()).collect::<Vec<_>>(), ["zero_form", "factor", "each_factor", "answers", "put_back"]);
    assert!(md.steps.iter().all(|s| s.ok));
    assert_eq!(check_of(&ev).unwrap().verdict, "ok");
    assert_eq!(a.text, "The answers are x = 10 and x = 15.");
    assert!(bodies[0]["tools"].as_array().unwrap().iter().any(|t| t["function"]["name"] == "maths"));
    assert!(bodies[0]["messages"][0]["content"].as_str().unwrap().contains("Use `maths`"));
    // wrong: 16 isn't in the tool's result → the model is told and corrects itself
    let (a, ev, bodies) = turn(&desk, vec![ans("Let me solve it.", vec![solve.clone()]), ans("x = 10 or x = 16.", vec![]), ans("The answers are x = 10 and x = 15.", vec![])], "solve it");
    // Ali's pick (2026-12-05 "Yes"): the wrong number never reaches the screen
    let shown: String = ev.iter().filter_map(|e| match e { ChatEvent::Token { text } => Some(text.clone()), _ => None }).collect();
    assert_eq!(shown, "Let me solve it.", "only the text before the tool ran streams");
    assert!(ev.iter().any(|e| matches!(e, ChatEvent::Checking {})));
    assert!(ev.iter().any(|e| matches!(e, ChatEvent::Replace { text } if text == "The answers are x = 10 and x = 15.")));
    assert!(!format!("{ev:?}").contains("Token { text: \"x = 10 or x = 16.\" }"));
    let c = check_of(&ev).unwrap();
    assert_eq!((c.unknown.clone(), c.verdict.as_str()), (vec!["16".to_string()], "fixed"));
    assert_eq!(a.text, "The answers are x = 10 and x = 15.");
    // a rewrite that is still wrong is shown, marked ⚠ with the number still not found
    let (a, ev, _) = turn(&desk, vec![ans("", vec![solve.clone()]), ans("x = 16.", vec![]), ans("x = 17.", vec![])], "solve");
    let c = check_of(&ev).unwrap();
    assert_eq!((c.verdict.as_str(), c.unknown.clone(), a.text.as_str()), ("still_unknown", vec!["17".to_string()], "x = 17."));
    // a right answer after the tool is held, then shown whole after the check
    let (_, ev, _) = turn(&desk, vec![ans("", vec![solve]), ans("x = 10 and x = 15.", vec![])], "solve");
    let pos = |f: &dyn Fn(&ChatEvent) -> bool| ev.iter().position(f).unwrap();
    let shown_at = pos(&|e| matches!(e, ChatEvent::Token { text } if text == "x = 10 and x = 15."));
    let last_done = ev.iter().rposition(|e| matches!(e, ChatEvent::Tool { phase, .. } if phase == "done")).unwrap();
    assert!(last_done < shown_at && pos(&|e| matches!(e, ChatEvent::Checking {})) < shown_at);
    assert_eq!(ev.iter().filter(|e| matches!(e, ChatEvent::Token { .. })).count(), 1, "shown once, whole");
    assert!(bodies.last().unwrap()["messages"].as_array().unwrap().last().unwrap()["content"].as_str().unwrap().contains("16"));
    assert!(bodies.last().unwrap().get("tools").is_none());
    // the model says the number is right after all → kept, marked
    // X-U4: no exact formula → approximate, with how many real and complex answers
    let quintic = call("maths", json!({"op": "solve", "expr": "x^5 - x + 1 = 0"}));
    let (_, ev, _) = turn(&desk, vec![ans("", vec![quintic]), ans("x ≈ -1.1673040 is the only real answer.", vec![])], "x^5 - x + 1 = 0");
    let q = notes(&ev)[0].clone();
    let qm = q.maths.unwrap();
    assert_eq!((q.kind.as_str(), qm.real_count, qm.complex_count), ("approximate", Some(1), Some(4)));
    let det = call("maths", json!({"op": "det", "matrix": [["12", "3"], ["4", "5"]]}));
    let (_, ev, _) = turn(&desk, vec![ans("", vec![det]), ans("The determinant is 48, so the area doubles to 96.", vec![]), ans("OK", vec![])], "det");
    let c = check_of(&ev).unwrap();
    assert_eq!((c.unknown, c.verdict.as_str()), (vec!["96".to_string()], "model_says_ok"));
    // a refusal from the helper reaches the model as an error, not a crash
    let bad = call("maths", json!({"op": "solve", "expr": "__import__('os')"}));
    let (_, ev, bodies) = turn(&desk, vec![ans("", vec![bad]), ans("I couldn't read that.", vec![])], "x");
    assert!(!notes(&ev)[0].ok);
    let tool_msg = bodies[1]["messages"].as_array().unwrap().iter().find(|m| m["role"] == "tool").unwrap()["content"].as_str().unwrap().to_string();
    assert!(tool_msg.contains("refused"), "{tool_msg}");
}

#[test]
fn memory_tools() {
    let d = tmp("mem");
    let desk = ChatDesk::default().with_tools(ToolBox { maths: None, memory: Some(MemoryStore::new(d.join("memory.json"))), code: None, files: None });
    let fact = "Day rate LTM 1100 in Kuwait: 1,200 KWD";
    let (_, ev, _) = turn(&desk, vec![ans("", vec![call("remember", json!({"group": "prices", "text": fact}))]), ans("Remembered.", vec![])], "LTM 1100 day rate in Kuwait is 1,200 KWD");
    let n = notes(&ev);
    assert_eq!((n[0].output.as_str(), n[0].group.as_str()), ("saved", "prices"));
    let id = n[0].memory_id.unwrap();
    // the same fact again → kept once
    let (_, ev, _) = turn(&desk, vec![ans("", vec![call("remember", json!({"group": "prices", "text": format!("  {fact} ")}))]), ans("ok", vec![])], "again");
    assert_eq!(notes(&ev)[0].output, "already");
    // a password → refused, and the model is told to say so
    let (_, ev, bodies) = turn(&desk, vec![ans("", vec![call("remember", json!({"group": "other", "text": "my password is Nile2026"}))]), ans("I won't keep that.", vec![])], "remember my password");
    assert_eq!(notes(&ev)[0].output, "refused:password");
    assert!(bodies[1].to_string().contains("NOT saved"));
    // an unknown group → told the right ones
    let (_, ev, _) = turn(&desk, vec![ans("", vec![call("remember", json!({"group": "cranes", "text": "x"}))]), ans("ok", vec![])], "x");
    assert_eq!(notes(&ev)[0].output, "refused:group");
    // recall finds it in another spelling; its number counts as a tool result for the check
    desk.tools.memory.as_ref().unwrap().add("clients", "الساير بيدفع بعد ٣٠ يوم", "chat", 1).unwrap();
    let (_, ev, bodies) = turn(&desk, vec![ans("", vec![call("recall", json!({"query": "الساير"}))]), ans("Al-Sayer pays after 30 days.", vec![])], "امتى الساير بيدفع؟");
    assert_eq!(notes(&ev)[0].output, "1");
    assert!(bodies[1].to_string().contains("بعد ٣٠ يوم"));
    assert_eq!(check_of(&ev).unwrap().verdict, "ok");
    // Undo = to the trash
    let m = desk.tools.memory.as_ref().unwrap();
    m.delete(&[id]).unwrap();
    assert!(m.search("LTM").unwrap().is_empty());
    assert_eq!(m.load().unwrap().trash.len(), 1);
}

#[test]
fn no_tools_means_a_plain_answer() {
    let desk = ChatDesk::default();
    let (a, ev, bodies) = turn(&desk, vec![ans("hello", vec![])], "hi");
    assert_eq!(a.text, "hello");
    assert!(bodies[0].get("tools").is_none() && ev.iter().all(|e| !matches!(e, ChatEvent::ToolCheck { .. })));
}

// ---------- generator: the number check ----------

fn fmt(r: &mut Rng, v: u64, hard: bool) -> String {
    let mut s = v.to_string();
    if v >= 1000 && r.chance(50) { let t = s.clone(); let n = t.len(); s = t.chars().enumerate().flat_map(|(i, c)| { let mut o = vec![]; if i > 0 && (n - i).is_multiple_of(3) { o.push(','); } o.push(c); o }).collect(); }
    if hard && r.chance(50) { s = s.chars().map(|c| match c { '0'..='9' => char::from_u32(0x660 + c as u32 - '0' as u32).unwrap(), ',' => '٬', c => c }).collect(); }
    s
}

fn number_case(r: &mut Rng, hard: bool) -> (String, Vec<String>, String, Vec<u64>) {
    let k = r.range(1, 4);
    let vals: Vec<u64> = (0..k).map(|_| r.range(10, 2_000_000)).collect();
    let result = json!({ "ok": true, "answer": vals.iter().map(|v| format!("x = {v}")).collect::<Vec<_>>() }).to_string();
    let user = format!("solve for {} days", r.range(10, 99));
    let mut wrong: Vec<u64> = vec![];
    let mut parts = vec![if hard { "الحل: ".to_string() } else { "The answer: ".to_string() }];
    for v in &vals {
        if r.chance(25) { let w = v + r.range(1, 9) * 10u64.pow(r.range(0, 2) as u32); if !vals.contains(&w) { wrong.push(w); parts.push(format!("x = {} ", fmt(r, w, hard))); continue; } }
        parts.push(format!("x = {} ", fmt(r, *v, hard)));
    }
    if r.chance(30) { parts.push("\n1. first step\n2. second step ".into()); }
    if hard && r.chance(30) { parts.push(" \u{200f}✓ 🧮 ".into()); }
    (parts.concat(), vec![result], user, wrong)
}

fn number_gen(seed: u64, n: usize) -> Vec<String> {
    let mut r = Rng::new(seed);
    let mut fails = vec![];
    for i in 0..n {
        let hard = r.chance(50);
        let (answer, results, user, wrong) = number_case(&mut r, hard);
        let (_, unknown) = unknown_numbers(&answer, &results, &[&user]);
        let got: Vec<u64> = unknown.iter().map(|u| superapp_engine::research::plain(u).parse::<u64>().unwrap_or(0)).collect();
        let mut w = wrong.clone(); w.sort(); w.dedup();
        let mut g = got.clone(); g.sort(); g.dedup();
        if g != w && fails.len() < 5 { fails.push(format!("seed {seed} #{i}: {answer:?} → {unknown:?}, want {wrong:?}")); }
    }
    fails
}

#[test]
fn number_check_sample_2500() { let f = number_gen(3, 2_500); assert!(f.is_empty(), "{f:#?}"); }

#[test]
#[ignore]
fn number_check_10000_and_held_out() { for s in [4, 66_001] { let f = number_gen(s, 10_000); println!("seed {s}: {} failures", f.len()); assert!(f.is_empty(), "{f:#?}"); } }

// ---------- generator: memory calls (what goes in, what must happen) ----------

fn memory_gen(seed: u64, n: usize) -> Vec<String> {
    let d = tmp(&format!("memgen{seed}"));
    let desk = ChatDesk::default().with_tools(ToolBox { maths: None, memory: Some(MemoryStore::new(d.join("memory.json"))), code: None, files: None });
    let mut r = Rng::new(seed);
    let mut saved: Vec<String> = vec![];
    let mut fails = vec![];
    let clients = ["الساير", "Al-Sayer", "حسن علام", "Orascom", "طلعت مصطفى", "NBE"];
    for i in 0..n {
        let hard = r.chance(50);
        let kind = r.range(0, 9);
        let c = clients[r.range(0, clients.len() as u64 - 1) as usize];
        let (group, text, want) = match kind {
            0..=4 => ("clients", format!("{c} pays after {} days #{i}", r.range(10, 90)), "saved"),
            5 => ("other", if hard { format!("كلمة السر بتاعتي {}", r.range(1000, 9999)) } else { format!("my password is X{}", r.range(1000, 9999)) }, "refused:password"),
            6 if !saved.is_empty() => ("clients", { let s = saved[r.range(0, saved.len() as u64 - 1) as usize].clone(); if hard { format!("  {} ", s.replace(' ', "  ")) } else { s } }, "already"),
            7 => ("cranes", "x".to_string(), "refused:group"),
            8 => ("prices", "   ".to_string(), "refused:empty"),
            _ => ("prices", format!("LTM 1100 day rate {} KWD #{i}", r.range(500, 3000)), "saved"),
        };
        let (_, ev, _) = turn(&desk, vec![ans("", vec![call("remember", json!({"group": group, "text": text}))]), ans("ok", vec![])], "x");
        let got = notes(&ev).first().map(|n| n.output.clone()).unwrap_or_default();
        // memory holds at most MAX_FACTS facts; past that a new fact must be refused as "full"
        let want = if want == "saved" && saved.len() >= superapp_desktop_lib::memory_store::MAX_FACTS { "refused:full" } else { want };
        if want == "saved" && got == "saved" { saved.push(text.clone()); }
        if got != want && fails.len() < 5 { fails.push(format!("seed {seed} #{i} {text:?}: {got} want {want}")); }
    }
    let _ = std::fs::remove_dir_all(&d);
    fails
}

#[test]
fn memory_calls_sample_2500() { let f = memory_gen(5, 2_500); assert!(f.is_empty(), "{f:#?}"); }

#[test]
#[ignore]
fn memory_calls_10000_and_held_out() { for s in [6, 55_001] { let f = memory_gen(s, 10_000); println!("seed {s}: {} failures", f.len()); assert!(f.is_empty(), "{f:#?}"); } }
