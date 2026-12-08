//! M-U1–U5 in the chat: small facts save by themselves, a price asks first (M-U2), "forget everything
//! about X" lists the facts and asks (M-U4), secrets never saved (M-U5); and the Memory screen's list
//! (M-U3). A pretend model replays scripted rounds; the REAL memory store keeps the facts.

use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::code_tool::CodeAsk;
use superapp_desktop_lib::memory_store::{is_price, secret_kind, MemoryStore};
use superapp_desktop_lib::tool_box::{ToolBox, ToolNote};
use superapp_engine::stream::{Answer, ChatError, Msg, Piece, ToolCall};

fn path(name: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("sa_memchat_{name}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d.join("memory.json") }
fn desk(p: &std::path::Path) -> ChatDesk { ChatDesk::default().with_tools(ToolBox { memory: Some(MemoryStore::new(p.to_path_buf())), ..Default::default() }) }
fn ans(text: &str, calls: Vec<ToolCall>) -> Answer { Answer { text: text.into(), thinking: String::new(), finish: if calls.is_empty() { "stop".into() } else { "tool_calls".into() }, first_ms: Some(1), total_ms: 2, pieces: 1, tool_calls: calls } }
fn call(name: &str, args: serde_json::Value) -> ToolCall { ToolCall { id: String::new(), name: name.into(), arguments: args.to_string() } }
fn remember(group: &str, text: &str) -> ToolCall { call("remember", json!({ "group": group, "text": text })) }
fn forget(q: &str) -> ToolCall { call("forget", json!({ "query": q })) }

/// One turn; `allow` answers every question (Remember / Forget them = true).
fn turn(d: &ChatDesk, rounds: Vec<Answer>, text: &str, allow: bool) -> (Vec<ChatEvent>, Vec<serde_json::Value>, Vec<CodeAsk>) {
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
        if let ChatEvent::CodeAsk { ask } = &e { asked.push(ask.clone()); assert!(d.code_answer(ask.id, allow)); }
        ev.push(e)
    }).unwrap();
    (ev, bodies, asked)
}
fn notes(ev: &[ChatEvent]) -> Vec<ToolNote> { ev.iter().filter_map(|e| match e { ChatEvent::Tool { phase, note } if phase == "done" => Some(note.clone()), _ => None }).collect() }
fn texts(m: &MemoryStore) -> Vec<String> { m.search("").unwrap().into_iter().map(|f| f.text).collect() }

#[test]
fn ali_example_small_fact_saves_price_asks() {
    let p = path("ex");
    let d = desk(&p);
    let m = MemoryStore::new(p.clone());
    // M4 mock-up: "Al-Sayer always pays after 30 days. Our LTM 1100 day rate there is 1,200 KWD."
    let (ev, bodies, asked) = turn(&d, vec![
        ans("", vec![remember("clients", "Al-Sayer Group pays after 30 days"), remember("prices", "LTM 1100 · Kuwait · day rate 1,200 KWD")]),
        ans("Remembered both.", vec![]),
    ], "Al-Sayer always pays after 30 days. Our LTM 1100 day rate there is 1,200 KWD.", true);
    // M-U1: no question for the small fact; M-U2: one question, for the price only
    assert_eq!(asked.len(), 1);
    assert_eq!((asked[0].why.as_str(), asked[0].facts[0][1].as_str()), ("price", "LTM 1100 · Kuwait · day rate 1,200 KWD"));
    assert_eq!(notes(&ev).iter().map(|n| n.output.as_str()).collect::<Vec<_>>(), vec!["saved", "saved"]);
    assert_eq!(texts(&m).len(), 2);
    assert!(bodies[0]["tools"].as_array().unwrap().iter().any(|t| t["function"]["name"] == "forget"));
    // the same price again: already saved, so no question
    let (ev, _, asked) = turn(&d, vec![ans("", vec![remember("prices", "LTM 1100  · Kuwait · day rate 1,200 KWD")]), ans("Already known.", vec![])], "again", true);
    assert!(asked.is_empty());
    assert_eq!(notes(&ev)[0].output, "already");
}

#[test]
fn no_means_the_price_is_not_saved() {
    let p = path("no");
    let d = desk(&p);
    let (ev, bodies, asked) = turn(&d, vec![ans("", vec![remember("prices", "Grove GMK day rate in Kuwait: 850.5 KWD")]), ans("OK, I won't keep it.", vec![])], "grove rate", false);
    assert_eq!(asked.len(), 1);
    assert_eq!(notes(&ev)[0].output, "price_no");
    assert!(texts(&MemoryStore::new(p)).is_empty());
    assert!(bodies[1].to_string().contains("NOT remembered"));
}

#[test]
fn secrets_never_ask_and_never_save() {
    let p = path("sec");
    let d = desk(&p);
    let (ev, _, asked) = turn(&d, vec![ans("", vec![remember("other", "Bank card 4111 1111 1111 1111 paid 500 USD")]), ans("Not kept.", vec![])], "x", true);
    assert!(asked.is_empty(), "a secret is refused without asking");
    assert_eq!(notes(&ev)[0].output, "refused:card");
    assert!(texts(&MemoryStore::new(p)).is_empty());
}

#[test]
fn forget_lists_and_asks_then_undo() {
    let p = path("fg");
    let d = desk(&p);
    let m = MemoryStore::new(p.clone());
    for (g, t) in [("clients", "Al-Sayer Group: pays in 30 days"), ("prices", "Al-Sayer LTM 1100 day rate 1,200 KWD"), ("preferences", "Tea, not coffee")] { m.add(g, t, "ali", 1).unwrap(); }
    // Keep: nothing changes
    let (ev, _, asked) = turn(&d, vec![ans("", vec![forget("Al-Sayer")]), ans("Kept.", vec![])], "forget everything about Al-Sayer", false);
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].why, "forget");
    let mut listed: Vec<_> = asked[0].facts.iter().map(|f| f[1].clone()).collect();
    listed.sort();
    assert_eq!(listed, vec!["Al-Sayer Group: pays in 30 days", "Al-Sayer LTM 1100 day rate 1,200 KWD"]);
    assert_eq!(notes(&ev)[0].output, "kept");
    assert_eq!(texts(&m).len(), 3);
    // Forget them: to the trash, Tea stays
    let (ev, bodies, _) = turn(&d, vec![ans("", vec![forget("الساير")]), ans("", vec![forget("Al-Sayer")]), ans("Forgotten.", vec![])], "انسى كل حاجة عن الساير", true);
    let n = notes(&ev);
    assert_eq!(n[0].output, "none", "Arabic spelling with no Arabic facts: nothing found, nothing asked");
    assert_eq!((n[1].output.as_str(), n[1].forgot.len()), ("forgot", 2));
    assert_eq!(texts(&m), vec!["Tea, not coffee"]);
    assert!(bodies[2].to_string().contains("\\\"forgotten\\\":2"));
    let v = m.view("").unwrap();
    assert_eq!((v.total, v.trash.len()), (1, 2));
    for id in &n[1].forgot { m.restore(*id).unwrap(); }
    assert_eq!(texts(&m).len(), 3);
    // an empty forget is refused (everything at once is a Memory-screen step)
    let (ev, _, asked) = turn(&d, vec![ans("", vec![forget("  ")]), ans("Say what.", vec![])], "forget", true);
    assert!(asked.is_empty());
    assert_eq!(notes(&ev)[0].output, "refused:empty");
}

#[test]
fn screen_view_trash_newest_first() {
    let p = path("view");
    let m = MemoryStore::new(p);
    for i in 1..=4 { m.add("people", &format!("Person {i} works in Jahra"), "ali", i).unwrap(); }
    m.delete(&[1]).unwrap();
    m.delete(&[3]).unwrap();
    let v = m.view("jahra").unwrap();
    assert_eq!(v.facts.iter().map(|f| f.id).collect::<Vec<_>>(), vec![4, 2]);
    assert_eq!(v.trash.iter().map(|f| f.id).collect::<Vec<_>>(), vec![3, 1]);
    assert_eq!(m.edit(2, "people", "Person 4 works in Jahra", 9).unwrap_err().code(), "same");
}

fn rng(seed: u64) -> impl FnMut() -> f64 { let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 } }

/// 2,500 random remember calls through the real chat loop: a question comes iff the fact is a new,
/// storable price; it is saved iff (not a price, or Ali said Remember) and it is no secret.
#[test]
fn generator_price_question_exactly_when_it_should() {
    let n: usize = std::env::var("MEM_N").ok().and_then(|v| v.parse().ok()).unwrap_or(2500);
    let from: u64 = std::env::var("MEM_FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let p = path("gen");
    let d = desk(&p);
    let m = MemoryStore::new(p.clone());
    let items = ["LTM 1100", "Grove GMK 5130", "ونش ٥٠ طن", "Liebherr LTM 1300", "Hassan", "حسن", "Al-Sayer", "الساير", "site in Jahra", "tea"];
    let money = ["1,200 KWD", "850.5 KWD", "١٬٢٠٠ دينار", "$900", "2,500 EGP", "٣٠٠٠ جنيه", "€700", "45 SAR", "1200 kd", "100 dollars"];
    let plain = ["pays in 30 days", "120 tons", "boom 60 m", "since 2019", "prefers Arabic quotes", "٣٠ يوم", "lives in Cairo", "2 drivers"];
    let secrets = ["password hunter2", "PIN 4321", "كلمة السر 1234", "card 4111 1111 1111 1111", "token abcdefghij1234567890abcd"];
    let (mut bad, mut shapes) = (vec![], std::collections::BTreeSet::new());
    for i in from..from + n as u64 {
        let mut r = rng(i);
        let item = items[(r() * items.len() as f64) as usize];
        let kind = r();
        let tail = if kind < 0.45 { money[(r() * money.len() as f64) as usize] } else if kind < 0.9 { plain[(r() * plain.len() as f64) as usize] } else { secrets[(r() * secrets.len() as f64) as usize] };
        let first = r() < 0.5;
        let mut text = if first { format!("{item}: {tail}") } else { format!("{tail} — {item}") };
        let mark = r() < 0.15;
        if mark { text = format!("  {text}\u{200f} "); }
        let wide = r() < 0.1;
        if wide { text = text.replace(' ', "  "); }
        let allow = r() < 0.6;
        let group = if is_price(&text) { "prices" } else { ["clients", "people", "preferences", "other"][(r() * 4.0) as usize] };
        let before = texts(&m);
        let already = before.iter().any(|t| superapp_desktop_lib::memory_store::same_fact(t, &text));
        let secret = secret_kind(&text).is_some();
        let price = is_price(&text);
        let (ev, _, asked) = turn(&d, vec![ans("", vec![remember(group, &text)]), ans("Done.", vec![])], &text, allow);
        let want_ask = price && !already && !secret;
        let after = texts(&m);
        let saved_new = after.len() == before.len() + 1;
        let want_saved = !secret && !already && (!price || allow);
        let eastern = text.chars().any(|c| ('\u{0660}'..='\u{0669}').contains(&c));
        let arabic = text.chars().any(|c| ('\u{0600}'..='\u{06ff}').contains(&c));
        shapes.insert(format!("{}{}{}{}{}{}{}{}{}{}", price as u8, secret as u8, already as u8, allow as u8, (kind * 3.0) as u8, first as u8, mark as u8, wide as u8, eastern as u8, arabic as u8));
        if (asked.len() == 1) != want_ask { bad.push(format!("ask {i}: {text:?}")); }
        if saved_new != want_saved { bad.push(format!("saved {i}: {text:?} {:?}", notes(&ev).first().map(|x| x.output.clone()))); }
        if after.iter().any(|t| secret_kind(t).is_some()) { bad.push(format!("SECRET STORED {i}")); }
        if !asked.is_empty() && asked[0].facts[0][1] != text.trim() { bad.push(format!("words changed {i}")); }
    }
    println!("memory chat generator: {n} cases from {from}, {} wrong, {} shapes", bad.len(), shapes.len());
    assert!(bad.is_empty(), "{:?}", &bad[..bad.len().min(5)]);
}
