//! PA3: steps from the phone wait for Ali's Yes / No (phone or laptop); one press = that one step, once.
//! A generator of 10,000 runs (+ held-out, + 2,500 every run): steps added (the same exact step twice), answers from
//! the phone and the laptop in any order (some twice, some for unknown ids), runs that work or fail, restarts. A model
//! says what must be true: every step runs at most once and only after a Yes; an answered step can't be answered again;
//! the waiting list is exactly the unanswered steps. Then end to end through the chat's tool box: an outside tool's step
//! from the phone is NOT run, waits with its exact arguments, runs once on Yes; a price waits and is remembered on Yes.
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use superapp_desktop_lib::action_gate::Mode;
use superapp_desktop_lib::mcp_desk::{McpDesk, MemKeys, Spec, Wire};
use superapp_desktop_lib::memory_store::MemoryStore;
use superapp_desktop_lib::pending_actions::PendingActions;
use superapp_desktop_lib::tool_box::ToolBox;
use superapp_engine::stream::ToolCall;

struct R(u64);
impl R { fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } fn u(&mut self, k: u64) -> u64 { self.n() % k } fn p(&mut self, pct: u64) -> bool { self.u(100) < pct } }

fn run_case(seed: u64, broken: u8) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let d = std::env::temp_dir().join(format!("sa_pa_{seed}_{broken}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let file = d.join("waiting.json");
    let mut p = PendingActions::open(Some(file.clone()));
    let mut model: BTreeMap<String, (Value, Option<bool>)> = BTreeMap::new(); // id → (payload, answered yes/no)
    let mut ran: Vec<String> = vec![];
    let mut shape = String::new();
    let mut now = 1_765_000_000_000u64;
    for _ in 0..(6 + r.u(30)) {
        now += 1 + r.u(5000);
        match r.u(7) {
            0..=2 => {
                let payload = json!({ "server": "notion", "tool": "API-post-page", "args": { "title": format!("Visit {}", r.u(4)) } });
                let id = p.add("mcp", "Notion · API-post-page", "{…}", payload.clone(), now).map_err(|e| e.to_string())?;
                let same = model.iter().find(|(_, (pl, a))| a.is_none() && *pl == payload).map(|(i, _)| i.clone());
                if let Some(s) = same { if s != id { return Err(format!("seed {seed}: the same waiting step was added twice")); } shape.push('='); }
                else { if model.contains_key(&id) { return Err(format!("seed {seed}: id reused")); } model.insert(id, (payload, None)); shape.push('+'); }
            }
            3..=4 => {
                let ids: Vec<String> = model.keys().cloned().collect();
                let id = if ids.is_empty() || r.p(10) { "a-nope".to_string() } else { ids[r.u(ids.len() as u64) as usize].clone() };
                let yes = r.p(70);
                let works = r.p(80);
                let by = if r.p(50) { "phone" } else { "laptop" };
                let mut called = 0;
                let got = p.answer(&id, yes, by, &mut |a| { called += 1; ran.push(a.id.clone()); if works { Ok("ok".into()) } else { Err("tool off".into()) } });
                let want = match model.get(&id) { None => Err("no_item"), Some((_, Some(_))) => Err("already_answered"), Some((_, None)) => Ok(()) };
                match (&got, want) {
                    (Ok(a), Ok(())) => {
                        let st = if !yes { "declined" } else if works { "done" } else { "failed" };
                        if a.state != st || called != usize::from(yes) { return Err(format!("seed {seed}: answer {id} → {} (ran {called})", a.state)); }
                        model.get_mut(&id).unwrap().1 = Some(yes);
                    }
                    (Err(e), Err(w)) if *e == w => {
                        if called != 0 { return Err(format!("seed {seed}: refused but ran")); }
                        // broken 1: a model that lets a second answer through
                        if broken == 1 && w == "already_answered" { return Err("broken caught".into()); }
                    }
                    _ => return Err(format!("seed {seed}: answer {id}: {got:?} vs model {want:?}")),
                }
                shape.push(if yes { 'Y' } else { 'N' });
            }
            5 => { drop(p); p = PendingActions::open(Some(file.clone())); shape.push('R'); }
            _ => {}
        }
        let waiting: HashSet<String> = p.waiting().into_iter().map(|a| a.id).collect();
        let want: HashSet<String> = model.iter().filter(|(_, (_, a))| a.is_none() || broken == 2).map(|(i, _)| i.clone()).collect();
        if waiting != want { return Err(if broken > 0 { "broken caught".into() } else { format!("seed {seed} [{shape}]: waiting {waiting:?} vs {want:?}") }); }
    }
    let mut seen = HashSet::new();
    if !ran.iter().all(|i| seen.insert(i.clone())) { return Err(format!("seed {seed}: a step ran twice")); }
    let _ = std::fs::remove_dir_all(&d);
    Ok(shape.chars().take(14).collect())
}

fn run(seeds: std::ops::Range<u64>, broken: u8) -> (usize, usize, f64, Option<String>) {
    let (mut pass, mut total, mut sh, mut first) = (0, 0, HashSet::new(), None);
    for s in seeds { total += 1; match run_case(s, broken) { Ok(x) => { pass += 1; sh.insert(x); } Err(e) => { first.get_or_insert(e); } } }
    (pass, total, sh.len() as f64 * 100.0 / total as f64, first)
}
#[test]
fn ten_thousand_and_held_out() {
    for (name, seeds) in [("waiting actions", 1..10_001u64), ("held-out", 6_600_001..6_610_001)] {
        let (p, t, sh, first) = run(seeds, 0);
        println!("{name}: {p}/{t}, different {sh:.1}%");
        assert_eq!(p, t, "{first:?}");
        assert!(sh >= 60.0);
    }
}
#[test]
fn sample_2500_every_run() {
    let s0 = 30_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500;
    let (p, t, _, first) = run(s0..s0 + 2_500, 0);
    assert_eq!(p, t, "{first:?}");
}
#[test]
fn broken_models_are_caught() { for b in [1u8, 2] { let (p, t, _, _) = run(1..500, b); assert!(p < t, "broken {b}"); } }

struct Fake { calls: Arc<Mutex<Vec<(String, Value)>>> }
impl Wire for Fake {
    fn send(&mut self, m: &Value, _: Duration) -> Result<Option<Value>, String> {
        let Some(id) = m.get("id") else { return Ok(None) };
        let r = match m["method"].as_str().unwrap() {
            "initialize" => json!({ "capabilities": { "tools": {} } }),
            "tools/list" => json!({ "tools": [{ "name": "API-post-page" }, { "name": "search", "annotations": { "readOnlyHint": true } }] }),
            _ => { self.calls.lock().unwrap().push((m["params"]["name"].as_str().unwrap().into(), m["params"]["arguments"].clone())); json!({ "content": [{ "type": "text", "text": "made" }] }) }
        };
        Ok(Some(json!({ "jsonrpc": "2.0", "id": id, "result": r })))
    }
}

#[test]
fn from_the_phone_through_the_tool_box() {
    let d = std::env::temp_dir().join(format!("sa_pa_e2e_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let calls = Arc::new(Mutex::new(vec![]));
    let c2 = calls.clone();
    let mcp = Arc::new(McpDesk::open(None, Box::new(MemKeys::default()), Box::new(move |_s: &Spec, _k: Option<String>| -> Result<Box<dyn Wire>, String> { Ok(Box::new(Fake { calls: c2.clone() })) })));
    mcp.add(Spec { name: "Notion".into(), how: "stdio".into(), command: "x".into(), ..Default::default() }, None).unwrap();
    mcp.set_mode("notion", Some(Mode::AskForChanges), 1).unwrap();
    let pending = Arc::new(PendingActions::open(Some(d.join("w.json"))));
    let tb = ToolBox { mcp: Some(mcp), pending: Some(pending.clone()), memory: Some(MemoryStore::new(d.join("memory.json"))), ..Default::default() };
    tb.defer.store(true, std::sync::atomic::Ordering::SeqCst);
    let mut note = None;
    // reading still runs at once from the phone
    let read = ToolCall { id: "1".into(), name: "outside_tool".into(), arguments: json!({ "tool_id": "notion", "action": "search", "args": { "q": "Sokhna" } }).to_string() };
    assert!(tb.exec_asking(&read, 5, &mut |_| panic!("never asks"), &mut note).ok);
    let make = ToolCall { id: "2".into(), name: "outside_tool".into(), arguments: json!({ "tool_id": "notion", "action": "API-post-page", "args": { "title": "Ahmadi GC-15 · 12 Dec" } }).to_string() };
    let out = tb.exec_asking(&make, 6, &mut |_| panic!("the phone can't be asked mid-turn"), &mut note);
    assert!(!out.ok && out.content.contains("NOT done yet"), "{}", out.content);
    assert_eq!(calls.lock().unwrap().len(), 1, "only the read ran");
    let w = pending.waiting();
    assert_eq!((w.len(), w[0].title.as_str()), (1, "Notion · API-post-page"));
    assert!(w[0].detail.contains("Ahmadi GC-15 · 12 Dec"), "Ali sees the exact details");
    // Yes from the laptop runs exactly that step, once; the phone's later Yes changes nothing
    let a = pending.answer(&w[0].id, true, "laptop", &mut |a| tb.run_pending(a, 7)).unwrap();
    assert_eq!(a.state, "done");
    assert_eq!(calls.lock().unwrap().last().unwrap(), &("API-post-page".to_string(), json!({ "title": "Ahmadi GC-15 · 12 Dec" })));
    assert_eq!(pending.answer(&w[0].id, true, "phone", &mut |a| tb.run_pending(a, 8)).unwrap_err(), "already_answered");
    assert_eq!(calls.lock().unwrap().len(), 2);
    // a price from the phone waits, and is remembered on Yes
    let price = ToolCall { id: "3".into(), name: "remember".into(), arguments: json!({ "group": "prices", "text": "LTM 1100 day rate in Kuwait is 1,200 KWD" }).to_string() };
    let out = tb.exec_asking(&price, 9, &mut |_| panic!("no asking"), &mut note);
    assert!(out.content.contains("waits for Ali's Yes"));
    let id = pending.waiting()[0].id.clone();
    assert_eq!(pending.answer(&id, true, "phone", &mut |a| tb.run_pending(a, 10)).unwrap().state, "done");
    assert!(tb.memory.as_ref().unwrap().search("LTM 1100").unwrap().iter().any(|f| f.text.contains("1,200 KWD")));
    let _ = std::fs::remove_dir_all(d);
}
