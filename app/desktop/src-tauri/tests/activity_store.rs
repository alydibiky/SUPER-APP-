//! A-U1–U5: "What happened" (order, filters, search, damaged lines, 12 months), the one shared place
//! where a tool's result becomes a line (`from_note`), the chat writing into it, and the daily backup
//! rule (09:15, once a day, old ones removed by 14 days + 8 weeks).

use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use superapp_desktop_lib::activity_store::{from_note, local, ActivityStore, Event, KINDS};
use superapp_desktop_lib::backup_desk::{daily_due, BackupDesk};
use superapp_desktop_lib::backup_store::Backups;
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::code_tool::CodeDetail;
use superapp_desktop_lib::file_tool::FileDetail;
use superapp_desktop_lib::memory_store::MemoryStore;
use superapp_desktop_lib::tool_box::{ToolBox, ToolNote};
use superapp_engine::stream::{Answer, ChatError, Msg, Piece, ToolCall};

fn tmp(name: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("sa_activity_{name}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
fn ev(ms: u64, kind: &str, text: &str, money: bool) -> Event { Event { ms, kind: kind.into(), what: "x".into(), text: text.into(), money, ..Default::default() } }
/// 2026-12-05 at hh:mm UTC (the test container's clock is UTC; `local` uses the laptop's own zone).
fn at(day: u64, hh: u64, mm: u64) -> u64 { (20_792 + day) * 86_400_000 + (hh * 60 + mm) * 60_000 }

#[test]
fn local_time_is_read() {
    let (date, _, month, days) = local(at(0, 12, 0));
    assert_eq!(date.len(), 10);
    assert_eq!(&date[..7], month);
    assert!((20_791..=20_793).contains(&days), "{days}");
}

#[test]
fn list_newest_first_with_filters_and_search() {
    let a = ActivityStore::new(tmp("list"));
    a.add(&ev(1, "files", "Quote Al-Sayer.xlsx", true), "2026-11").unwrap();
    a.add(&ev(3, "memory", "Tea, not coffee", false), "2026-12").unwrap();
    a.add(&ev(2, "memory", "LTM 1100 day rate 1,200 KWD", true), "2026-12").unwrap();
    a.add(&ev(4, "internet", "KWD to EGP rate", false), "2026-12").unwrap();
    // a damaged line is skipped, not the month
    std::fs::OpenOptions::new().append(true).open(a.dir.join("2026-12.jsonl")).and_then(|mut f| std::io::Write::write_all(&mut f, b"{broken\n")).unwrap();
    a.add(&ev(5, "backups", "12 chats, 37 facts, 4 skills", false), "2026-12").unwrap();
    std::fs::write(a.dir.join("notes.txt"), "x").unwrap();
    let ms = |v: Vec<Event>| v.into_iter().map(|e| e.ms).collect::<Vec<_>>();
    assert_eq!(ms(a.list("all", "", 100)), vec![5, 4, 3, 2, 1]);
    assert_eq!(ms(a.list("memory", "", 100)), vec![3, 2]);
    assert_eq!(ms(a.list("money", "", 100)), vec![2, 1], "Money = money lines of any kind");
    assert_eq!(ms(a.list("", "al-sayer", 100)), vec![1]);
    assert_eq!(ms(a.list("all", "", 2)), vec![5, 4]);
}

#[test]
fn twelve_months_are_kept() {
    let a = ActivityStore::new(tmp("prune"));
    for m in ["2025-11", "2025-12", "2026-01", "2026-06", "2026-12"] { a.add(&ev(1, "files", m, false), m).unwrap(); }
    assert_eq!(a.prune("2026-12"), 2);
    let left: Vec<String> = a.list("all", "", 100).into_iter().map(|e| e.text).collect();
    assert_eq!(left.len(), 3);
    assert!(!left.contains(&"2025-12".to_string()) && left.contains(&"2026-01".to_string()));
}

fn file(money: bool) -> FileDetail {
    FileDetail { kind: "xlsx".into(), name: "Quote Al-Sayer.xlsx".into(), path: "/d/Super App/Quote Al-Sayer.xlsx".into(), formulas: 5, formulas_ok: 5, money: if money { vec![["Total".into(), "9,834.23".into(), "D6".into()]] } else { vec![] }, tries: 1, ..Default::default() }
}

#[test]
fn ali_examples_become_lines() {
    let n = ToolNote { tool: "make_file".into(), ok: true, output: "saved".into(), file: Some(Box::new(file(true))), ..Default::default() };
    let e = from_note(&n, 7).unwrap();
    assert_eq!((e.kind.as_str(), e.text.as_str(), e.detail.as_str(), e.money), ("files", "Quote Al-Sayer.xlsx", "5 formulas ✓ · Total 9,834.23 · you tapped Looks right", true));
    assert_eq!(e.path.as_deref(), Some("/d/Super App/Quote Al-Sayer.xlsx"));
    let r = |text: &str, out: &str| ToolNote { tool: "remember".into(), ok: true, input: text.into(), output: out.into(), memory_id: Some(9), ..Default::default() };
    let e = from_note(&r("LTM 1100 · Kuwait · day rate 1,200 KWD", "saved"), 7).unwrap();
    assert_eq!((e.detail.as_str(), e.money, e.ids.clone()), ("you tapped Remember", true, vec![9]));
    let e = from_note(&r("Al-Sayer Group pays after 30 days", "saved"), 7).unwrap();
    assert_eq!((e.detail.as_str(), e.money), ("", false));
    assert_eq!(from_note(&r("Grove 850.5 KWD", "price_no"), 7).unwrap().detail, "you tapped No");
    assert!(from_note(&r("x", "already"), 7).is_none(), "nothing changed: not logged");
    let f = ToolNote { tool: "forget".into(), ok: true, input: "Al-Sayer".into(), output: "forgot".into(), forgot: vec![2, 3], ..Default::default() };
    assert_eq!(from_note(&f, 7).unwrap().detail, "2 facts, in the Memory trash");
    let c = ToolNote { tool: "run_code".into(), ok: true, input: "Day-rate table".into(), output: "saved:1".into(), code: Some(Box::new(CodeDetail { saved: vec!["/d/rates.csv".into()], ..Default::default() })), ..Default::default() };
    assert_eq!(from_note(&c, 7).unwrap().path.as_deref(), Some("/d/rates.csv"));
    assert!(from_note(&ToolNote { tool: "maths".into(), ok: true, output: "x = 10".into(), ..Default::default() }, 7).is_none());
}

#[test]
fn the_chat_writes_what_happened() {
    let d = tmp("chat");
    let desk = ChatDesk::default().with_tools(ToolBox { memory: Some(MemoryStore::new(d.join("memory.json"))), ..Default::default() }).with_activity(ActivityStore::new(d.join("activity")));
    let calls = vec![ToolCall { id: String::new(), name: "remember".into(), arguments: json!({"group": "clients", "text": "Al-Sayer Group pays after 30 days"}).to_string() }];
    let rounds = [Answer { text: String::new(), thinking: String::new(), finish: "tool_calls".into(), first_ms: Some(1), total_ms: 2, pieces: 1, tool_calls: calls }, Answer { text: "Remembered.".into(), thinking: String::new(), finish: "stop".into(), first_ms: Some(1), total_ms: 2, pieces: 1, tool_calls: vec![] }];
    let mut i = 0;
    let mut send = |_b: String, on: &mut dyn FnMut(&Piece)| -> Result<Answer, ChatError> { let a = rounds[i.min(1)].clone(); i += 1; on(&Piece::Text(a.text.clone())); Ok(a) };
    let msgs = vec![Msg { role: "user".into(), content: "Al-Sayer always pays after 30 days".into() }];
    desk.answer_with_tools(&mut send, "m", &msgs, "Al-Sayer always pays after 30 days", None, &AtomicBool::new(false), &mut |e: ChatEvent| { if let ChatEvent::CodeAsk { ask } = &e { desk.code_answer(ask.id, true); } }).unwrap();
    let l = ActivityStore::new(d.join("activity")).list("all", "", 10);
    assert_eq!(l.len(), 1);
    assert_eq!((l[0].kind.as_str(), l[0].what.as_str(), l[0].text.as_str(), l[0].ids.len()), ("memory", "remembered", "Al-Sayer Group pays after 30 days", 1));
}

#[test]
fn daily_backup_rule() {
    assert!(!daily_due(("2026-12-05", "0914"), None), "not before 09:15");
    assert!(daily_due(("2026-12-05", "0915"), None));
    assert!(daily_due(("2026-12-05", "2210"), Some("2026-12-04")), "laptop was off at 09:15: backs up when the app runs");
    assert!(!daily_due(("2026-12-05", "2210"), Some("2026-12-05")), "once a day");
    // the desk: one daily backup a day, written to What happened, old ones removed by 14 days + 8 weeks
    let d = tmp("desk");
    std::fs::create_dir_all(d.join("data/memory")).unwrap();
    std::fs::write(d.join("data/memory/memory.json"), "{\"facts\":[{},{}]}").unwrap();
    let desk = BackupDesk::new(Backups { data: d.join("data"), templates: d.join("Templates"), dir: d.join("Backups") }, Some(ActivityStore::new(d.join("activity"))));
    let mut made = 0;
    for day in 0..120 { for (h, m) in [(8, 0), (9, 30), (13, 0), (23, 0)] { if desk.tick(at(day, h, m)) { made += 1; } } }
    assert_eq!(made, 120, "once each day");
    let kept = desk.backups.list();
    assert_eq!(kept.len(), 22, "14 days + 8 weeks");
    let log = ActivityStore::new(d.join("activity")).list("backups", "", 1000);
    assert_eq!(log.len(), 120);
    assert!(log[0].text.contains("2 facts"));
}

fn rng(seed: u64) -> impl FnMut() -> f64 { let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 } }

/// 2,500 random histories: every filter shows exactly the right lines, newest first; search finds
/// exactly the lines with every word; money lines appear under Money whatever their kind.
#[test]
fn generator_filters_and_search() {
    let words = ["Quote", "Al-Sayer", "الساير", "LTM", "1100", "KWD", "Grove", "شاي", "backup", "Jais-3", "rate", "عرض"];
    let (mut bad, mut shapes) = (vec![], std::collections::BTreeSet::new());
    for i in 0..2500u64 {
        let mut r = rng(i + 3);
        let a = ActivityStore::new(tmp(&format!("gen{}", i % 8)));
        let _ = std::fs::remove_dir_all(&a.dir);
        let n = (r() * 25.0) as usize;
        let mut all = vec![];
        for k in 0..n {
            let kind = KINDS[(r() * KINDS.len() as f64) as usize];
            let kind = if kind == "money" { "files" } else { kind };
            let text = (0..1 + (r() * 3.0) as usize).map(|_| words[(r() * words.len() as f64) as usize]).collect::<Vec<_>>().join(" ");
            let e = Event { ms: (r() * 1e6) as u64 * 10 + k as u64, kind: kind.into(), what: "x".into(), text, money: r() < 0.3, ..Default::default() };
            let month = ["2026-10", "2026-11", "2026-12"][(e.ms % 3) as usize];
            a.add(&e, month).unwrap();
            all.push((e, month));
        }
        let filter = ["all", "files", "memory", "money", "internet", "models", "backups"][(r() * 7.0) as usize];
        let q = if r() < 0.5 { String::new() } else { words[(r() * words.len() as f64) as usize].to_string() };
        let got: Vec<u64> = a.list(filter, &q, 1000).into_iter().map(|e| e.ms).collect();
        let mut want: Vec<(&str, u64)> = all.iter().filter(|(e, _)| match filter { "all" => true, "money" => e.money, k => e.kind == k })
            .filter(|(e, _)| q.is_empty() || superapp_engine::jobs::clean(&e.text).contains(&superapp_engine::jobs::clean(&q))).map(|(e, m)| (*m, e.ms)).collect();
        want.sort_by(|x, y| y.0.cmp(x.0).then(y.1.cmp(&x.1)));
        let want: Vec<u64> = want.into_iter().map(|x| x.1).collect();
        shapes.insert(format!("{}-{}-{}", filter, q.is_empty(), n.min(5)));
        if got != want { bad.push(format!("case {i}: {filter} {q:?}")); }
    }
    println!("activity generator: 2,500 cases, {} wrong, {} shapes", bad.len(), shapes.len());
    assert!(bad.is_empty(), "{:?}", &bad[..bad.len().min(3)]);
}
