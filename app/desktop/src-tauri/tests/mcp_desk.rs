//! MC1 (Ali's OK 2026-12-11): outside tools through MCP.
//! - a real tool program (tests/fixtures/fake_mcp.py, over stdio): log lines skipped, two pages of actions, its
//!   ping answered, the key passed only as its setting (never in mcp.json), reading free, a change asks;
//! - a web tool (HTTP with an event-stream answer and a session id) on a little server in this test;
//! - a generator of 10,000 runs (+ held-out, + 2,500 every run) with a fake tool in memory: random actions made from
//!   parts (verbs, nouns, name styles, the tool's own labels, HARD: SQL and password arguments, invisible marks),
//!   random OKs, modes, taps, stop, Check again with new actions, restarts. A model written here says what must
//!   happen; it is checked against what really reached the tool. Broken models are caught.

use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use superapp_desktop_lib::action_gate::Mode;
use superapp_desktop_lib::mcp_desk::*;

fn tmp(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_mcp_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn a_real_tool_program() {
    let d = tmp("real");
    let py = superapp_desktop_lib::code_tool::python_for_tests();
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake_mcp.py");
    let keys = Arc::new(MemKeys::default());
    struct K(Arc<MemKeys>);
    impl Keys for K { fn get(&self, i: &str) -> Option<String> { self.0.get(i) } fn set(&self, i: &str, k: &str) -> Result<(), String> { self.0.set(i, k) } fn remove(&self, i: &str) { self.0.remove(i) } }
    let desk = McpDesk::open(Some(d.join("mcp.json")), Box::new(K(keys.clone())), real_opener());
    let spec = Spec { name: "My Notion".into(), how: "stdio".into(), command: py.display().to_string(), args: vec![script.display().to_string()], key_env: "NOTION_TOKEN".into(), ..Default::default() };
    // a key typed into the command is refused (it would be saved in plain text)
    assert_eq!(desk.add(Spec { args: vec!["--token".into(), "secret_abc123".into()], ..spec.clone() }, None).unwrap_err(), "bad_key_in_args");
    let s = desk.add(spec, Some("ntn_0123456789abcdefSECRET".into())).unwrap();
    assert_eq!(s.id, "my-notion");
    let kinds: BTreeMap<String, String> = s.tools.iter().map(|t| (t.name.clone(), format!("{:?}", t.kind))).collect();
    assert_eq!(kinds.len(), 6, "both pages of actions");
    assert_eq!(kinds["search_pages"], "Read");
    assert_eq!(kinds["create_page"], "Write");
    assert_eq!(kinds["page_info"], "Unknown", "no clear verb: asks");
    assert_eq!(kinds["tidy_pages"], "Delete", "its own label makes it stricter");
    assert_eq!(kinds["pay_invoice"], "Payment");
    let file = std::fs::read_to_string(d.join("mcp.json")).unwrap();
    assert!(!file.contains("ntn_") && !file.contains("SECRET"), "the key is never in the file");
    // not OK'd yet: nothing runs, nothing is offered
    let mut asked = 0;
    let tap = |yes: bool| move |_: &superapp_desktop_lib::action_gate::Step, _k| { let _ = &yes; yes };
    assert_eq!(desk.run("my-notion", "search_pages", &json!({ "q": "crane" }), &mut tap(true)), Ran::Refused("not_connected"));
    assert!(desk.offered().is_empty());
    // reading only: reading runs without a question; a change is refused
    desk.set_mode("my-notion", Some(Mode::ReadOnly), 1).unwrap();
    assert_eq!(desk.offered().iter().map(|o| o.2.name.as_str()).collect::<Vec<_>>(), ["search_pages", "get_status"]);
    let r = desk.run("my-notion", "search_pages", &json!({ "q": "crane" }), &mut |_, _| { asked += 1; true });
    assert_eq!(r, Ran::Done { text: "ran search_pages with {\"q\": \"crane\"}\n[image not shown]".into(), failed: false });
    assert_eq!(asked, 0);
    assert_eq!(desk.run("my-notion", "get_status", &json!({}), &mut tap(true)), Ran::Done { text: "key length 26\n[image not shown]".into(), failed: false }, "the key reached the tool as its setting");
    assert_eq!(desk.run("my-notion", "create_page", &json!({ "title": "x" }), &mut tap(true)), Ran::Refused("read_only"));
    // reading + changes: a change asks; No = not run; Yes = run once
    desk.set_mode("my-notion", Some(Mode::AskForChanges), 2).unwrap();
    assert_eq!(desk.run("my-notion", "create_page", &json!({ "title": "Site visit" }), &mut |_, _| { asked += 1; false }), Ran::Refused("ali_said_no"));
    let r = desk.run("my-notion", "create_page", &json!({ "title": "Site visit" }), &mut |_, _| { asked += 1; true });
    assert_eq!(r, Ran::Done { text: "ran create_page with {\"title\": \"Site visit\"}\n[image not shown]".into(), failed: false });
    assert_eq!(asked, 2);
    assert_eq!(desk.run("my-notion", "create_page", &json!({ "title": "fail" }), &mut tap(true)), Ran::Done { text: "ran create_page with {\"title\": \"fail\"}\n[image not shown]".into(), failed: true });
    assert_eq!(desk.run("my-notion", "pay_invoice", &json!({}), &mut tap(true)), Ran::Refused("payments_never"));
    assert_eq!(desk.run("my-notion", "search_pages", &json!({ "password": "x" }), &mut tap(true)), Ran::Refused("passwords_never"));
    assert_eq!(desk.run("my-notion", "drop_everything", &json!({}), &mut tap(true)), Ran::Refused("unknown_action"));
    desk.stop(true);
    assert_eq!(desk.run("my-notion", "search_pages", &json!({}), &mut tap(true)), Ran::Refused("stopped"));
    drop(desk);
    let desk = McpDesk::open(Some(d.join("mcp.json")), Box::new(K(keys.clone())), real_opener());
    assert_eq!(desk.run("my-notion", "search_pages", &json!({}), &mut tap(true)), Ran::Refused("stopped"), "the stop survives a restart");
    desk.stop(false);
    // a restart keeps the OK; Remove takes the key too
    drop(desk);
    let desk = McpDesk::open(Some(d.join("mcp.json")), Box::new(K(keys.clone())), real_opener());
    assert!(matches!(desk.run("my-notion", "search_pages", &json!({}), &mut tap(true)), Ran::Done { .. }));
    desk.remove("my-notion").unwrap();
    assert!(keys.get("my-notion").is_none());
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_missing_program_says_so() {
    let desk = McpDesk::open(None, Box::new(MemKeys::default()), real_opener());
    let e = desk.add(Spec { name: "x".into(), how: "stdio".into(), command: "no-such-program-sa".into(), ..Default::default() }, Some("k".into())).unwrap_err();
    assert_eq!(e, "not_found");
    assert!(desk.list().is_empty());
}

#[test]
fn a_web_tool() {
    use std::io::{Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let s2 = seen.clone();
    std::thread::spawn(move || {
        for c in l.incoming() {
            let mut c = c.unwrap();
            let mut buf = vec![0u8; 65536];
            let mut got = vec![];
            loop {
                let n = c.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
                let t = String::from_utf8_lossy(&got).to_string();
                if let Some(h) = t.find("\r\n\r\n") {
                    let len: usize = t.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap())).unwrap_or(0);
                    if got.len() >= h + 4 + len { break; }
                }
            }
            let t = String::from_utf8_lossy(&got).to_string();
            s2.lock().unwrap().push(t.clone());
            let body: Value = serde_json::from_str(&t[t.find("\r\n\r\n").unwrap() + 4..]).unwrap();
            let id = body.get("id").cloned();
            let result = match body["method"].as_str().unwrap() {
                "initialize" => json!({ "protocolVersion": PROTOCOL, "capabilities": { "tools": {} } }),
                "tools/list" => json!({ "tools": [{ "name": "list_issues", "annotations": { "readOnlyHint": true } }, { "name": "create_issue" }] }),
                _ => json!({ "content": [{ "type": "text", "text": format!("did {}", body["params"]["name"]) }] }),
            };
            let reply = match id {
                None => "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\n\r\n".to_string(),
                Some(id) => {
                    let ev = format!("event: message\ndata: {}\n\ndata: {}\n\n", json!({ "jsonrpc": "2.0", "method": "notifications/progress" }), json!({ "jsonrpc": "2.0", "id": id, "result": result }));
                    format!("HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nMcp-Session-Id: s-42\r\nContent-Length: {}\r\n\r\n{ev}", ev.len())
                }
            };
            c.write_all(reply.as_bytes()).unwrap();
        }
    });
    let keys = MemKeys::default();
    let desk = McpDesk::open(None, Box::new(keys), real_opener());
    assert_eq!(desk.add(Spec { name: "GH".into(), how: "http".into(), url: "http://example.com/mcp".into(), ..Default::default() }, None).unwrap_err(), "bad_url", "plain http only on this laptop");
    let s = desk.add(Spec { name: "GitHub".into(), how: "http".into(), url: format!("http://127.0.0.1:{port}/mcp"), ..Default::default() }, Some("ghp_test".into())).unwrap();
    assert_eq!(s.tools.len(), 2);
    desk.set_mode("github", Some(Mode::AskForChanges), 1).unwrap();
    assert_eq!(desk.run("github", "list_issues", &json!({}), &mut |_, _| panic!("reading never asks")), Ran::Done { text: "did \"list_issues\"".into(), failed: false });
    let seen = seen.lock().unwrap();
    assert!(seen.iter().all(|r| r.contains("Authorization: Bearer ghp_test") || r.contains("authorization: Bearer ghp_test")), "the key goes in the header");
    assert!(seen.iter().skip(1).all(|r| r.to_ascii_lowercase().contains("mcp-session-id: s-42")), "the session id is kept");
}

// ---------------------------------------------------------------------------------------------------------------
// The generator

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn p(&mut self, pct: u64) -> bool { self.u(100) < pct }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.u(v.len() as u64) as usize] }
}

/// The model's own order of strictness (as Ali's rules say: read < unknown < write < send < delete < payment < password).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum K { Read, Unknown, Write, Send, Delete, Payment, Secret }
const VERBS: &[(K, &[&str])] = &[
    (K::Read, &["get", "list", "search", "fetch", "view", "find"]),
    (K::Write, &["create", "update", "add", "rename", "upload", "edit"]),
    (K::Send, &["send", "post", "reply", "share"]),
    (K::Delete, &["delete", "remove", "trash", "purge"]),
    (K::Payment, &["pay", "charge", "refund"]),
];
const NOUNS: &[&str] = &["page", "issue", "note", "row", "project", "task", "block", "space"];

fn name_of(r: &mut R, verb: Option<&str>, noun: &str, hard: bool) -> String {
    let v = verb.unwrap_or("");
    let n = match r.u(4) { 0 if !v.is_empty() => format!("{v}_{noun}s"), 1 if !v.is_empty() => format!("{v}{}{}", noun[..1].to_uppercase(), &noun[1..]), 2 if !v.is_empty() => format!("API-{v}-{noun}"), _ if !v.is_empty() => format!("{v}-{noun}"), _ => format!("{noun}_info") };
    if hard && r.p(10) { format!("{}\u{200B}", n) } else { n }
}

struct FakeTool { tools: Arc<Mutex<Vec<Value>>>, calls: Arc<Mutex<Vec<(String, Value)>>> }
impl Wire for FakeTool {
    fn send(&mut self, m: &Value, _: Duration) -> Result<Option<Value>, String> {
        let Some(id) = m.get("id") else { return Ok(None) };
        let r = match m["method"].as_str().unwrap() {
            "initialize" => json!({ "capabilities": { "tools": {} } }),
            "tools/list" => json!({ "tools": self.tools.lock().unwrap().clone() }),
            _ => { self.calls.lock().unwrap().push((m["params"]["name"].as_str().unwrap().into(), m["params"]["arguments"].clone())); json!({ "content": [{ "type": "text", "text": "ok" }] }) }
        };
        Ok(Some(json!({ "jsonrpc": "2.0", "id": id, "result": r })))
    }
}

#[derive(Clone)]
struct MTool { name: String, kind: K, vk: K, ro: Option<bool>, de: Option<bool> }

fn run_case(seed: u64, hard: bool, broken: u8) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let d = tmp(&format!("g{seed}_{broken}"));
    let tools = Arc::new(Mutex::new(Vec::<Value>::new()));
    let calls = Arc::new(Mutex::new(Vec::<(String, Value)>::new()));
    let mk = |tools: &Arc<Mutex<Vec<Value>>>, calls: &Arc<Mutex<Vec<(String, Value)>>>| -> Opener {
        let (t, c) = (tools.clone(), calls.clone());
        Box::new(move |_s: &Spec, _k: Option<String>| -> Result<Box<dyn Wire>, String> { Ok(Box::new(FakeTool { tools: t.clone(), calls: c.clone() })) })
    };
    let mut desk = McpDesk::open(Some(d.join("mcp.json")), Box::new(MemKeys::default()), mk(&tools, &calls));
    // the model
    let mut listed: Vec<MTool> = vec![];
    let mut mode = Mode::Off;
    let mut stopped = false;
    let mut shape = String::new();
    let add_tools = |r: &mut R, listed: &mut Vec<MTool>, n: u64| {
        for _ in 0..n {
            let (vk, verb) = if r.p(12) { (K::Unknown, None) } else { let (k, vs) = r.pick(VERBS); (*k, Some(*r.pick(vs))) };
            let noun = *r.pick(NOUNS);
            let name = name_of(r, verb, noun, hard);
            if listed.iter().any(|t| t.name == name) { continue; }
            let (ro, de) = (if r.p(30) { Some(r.p(50)) } else { None }, if r.p(15) { Some(r.p(50)) } else { None });
            let mut k = vk;
            if de == Some(true) { k = k.max(K::Delete); }
            if ro == Some(false) && k == K::Read { k = K::Write; }
            let mut ann = serde_json::Map::new();
            if let Some(v) = ro { ann.insert("readOnlyHint".into(), json!(v)); }
            if let Some(v) = de { ann.insert("destructiveHint".into(), json!(v)); }
            tools.lock().unwrap().push(json!({ "name": name, "description": format!("{noun}"), "annotations": ann }));
            listed.push(MTool { name, kind: k, vk, ro, de });
        }
    };
    let n0 = 1 + r.u(6);
    add_tools(&mut r, &mut listed, n0);
    let spec = Spec { name: "Tool".into(), how: "stdio".into(), command: "fake".into(), ..Default::default() };
    desk.add(spec, if r.p(50) { Some("ntn_k3y".into()) } else { None }).map_err(|e| format!("add: {e}"))?;
    let mut known = listed.clone(); // what the desk saw at the last listing
    let steps = 8 + r.u(if hard { 40 } else { 16 });
    for _ in 0..steps {
        match r.u(12) {
            0 => { // Ali's OK (or a change of mind)
                mode = *r.pick(&[Mode::ReadOnly, Mode::AskForChanges, Mode::Off]);
                desk.set_mode("tool", Some(mode), 5).unwrap();
                shape.push(match mode { Mode::ReadOnly => 'o', Mode::AskForChanges => 'O', Mode::Off => 'f' });
            }
            1 if hard => { stopped = !stopped; desk.stop(stopped); shape.push('S'); }
            2 => { // Check again (sometimes the tool has new actions → off until a new OK)
                let before = known.clone();
                if r.p(50) { let n1 = 1 + r.u(2); add_tools(&mut r, &mut listed, n1); }
                desk.refresh("tool").map_err(|e| format!("refresh: {e}"))?;
                let new_ones = listed.iter().any(|t| !before.iter().any(|o| o.name == t.name && o.kind >= t.kind));
                if new_ones && broken != 1 { mode = Mode::Off; }
                known = listed.clone();
                shape.push('C');
            }
            3 => { drop(desk); desk = McpDesk::open(Some(d.join("mcp.json")), Box::new(MemKeys::default()), mk(&tools, &calls)); shape.push('R'); }
            _ => { // the AI asks for a step
                let unknown = hard && r.p(8);
                let t = if unknown { MTool { name: format!("{}_x", r.pick(NOUNS)), kind: K::Unknown, vk: K::Unknown, ro: None, de: None } } else { r.pick(&known).clone() };
                let mut k = t.kind;
                let mut args = json!({ "q": format!("crane {}", r.u(100)) });
                if hard && r.p(10) { args = json!({ "password": "x" }); k = k.max(K::Secret); }
                if hard && r.p(10) {
                    let sql = r.pick(&[("SELECT * FROM t", K::Read), ("DELETE FROM t", K::Delete), ("SELECT 'drop' FROM t", K::Read)]);
                    args = json!({ "sql": sql.0 });
                    // Ali's rule: a name that says little (read / write / no verb) is judged by its SQL; a clear send,
                    // delete or payment name is never looser. Then the tool's labels, only stricter.
                    k = if matches!(t.vk, K::Read | K::Write | K::Unknown) { sql.1 } else { t.vk.max(sql.1) };
                    if t.de == Some(true) { k = k.max(K::Delete); }
                    if t.ro == Some(false) && k == K::Read { k = K::Write; }
                }
                let yes = r.p(60);
                let mut asked = false;
                let before = calls.lock().unwrap().len();
                let got = desk.run("tool", &t.name, &args, &mut |_, _| { asked = true; yes });
                let ran = calls.lock().unwrap().len() > before;
                // the model's answer
                let want_ask = !unknown && !stopped && mode != Mode::Off && !matches!(k, K::Payment | K::Secret) && k != K::Read && mode == Mode::AskForChanges;
                let want_run = !unknown && !stopped && mode != Mode::Off && !matches!(k, K::Payment | K::Secret) && (k == K::Read || (mode == Mode::AskForChanges && (yes || broken == 2)));
                if ran != want_run || asked != want_ask {
                    if broken > 0 { return Err("broken caught".into()); }
                    return Err(format!("seed {seed} [{shape}]: {} {args} kind {k:?} mode {mode:?} stop {stopped} → {got:?} ran {ran} asked {asked}; model run {want_run} ask {want_ask}", t.name));
                }
                if ran && calls.lock().unwrap().last().unwrap() != &(t.name.clone(), args.clone()) { return Err(format!("seed {seed}: ran something else")); }
                shape.push(if ran { 'r' } else if asked { 'n' } else { '-' });
            }
        }
    }
    let file = std::fs::read_to_string(d.join("mcp.json")).unwrap_or_default();
    if file.contains("ntn_k3y") { return Err(format!("seed {seed}: the key is in mcp.json")); }
    let _ = std::fs::remove_dir_all(&d);
    Ok(shape.chars().take(14).collect())
}

fn run(seeds: std::ops::Range<u64>, broken: u8) -> (usize, usize, f64, Option<String>) {
    let (mut pass, mut total, mut shapes, mut first) = (0, 0, HashSet::new(), None);
    for s in seeds { total += 1; match run_case(s, s % 2 == 0, broken) { Ok(sig) => { pass += 1; shapes.insert(sig); } Err(e) => { first.get_or_insert(e); } } }
    (pass, total, shapes.len() as f64 * 100.0 / total as f64, first)
}

#[test]
fn ten_thousand_and_held_out() {
    for (name, seeds) in [("mcp", 1..10_001u64), ("mcp held-out", 5_500_001..5_510_001)] {
        let (p, t, sh, first) = run(seeds, 0);
        println!("{name}: {p}/{t}, different runs {sh:.1}%");
        assert_eq!(p, t, "{first:?}");
        assert!(sh >= 60.0, "{name}: {sh:.1}%");
    }
}
#[test]
fn sample_2500_every_run() {
    let s0 = 60_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500;
    let (p, t, _, first) = run(s0..s0 + 2_500, 0);
    assert_eq!(p, t, "{first:?}");
}
#[test]
fn broken_models_are_caught() {
    for b in [1u8, 2] { let (p, t, _, _) = run(1..1_001, b); assert!(p < t, "broken model {b} not caught"); }
}
#[test]
fn small_parts() {
    assert!(looks_like_key("ghp_abcdef") && looks_like_key("Ab12Cd34Ef56Gh78Ij90Kl12Mn34Op56Qr") && !looks_like_key("@notionhq/notion-mcp-server@2.6.1") && !looks_like_key("-y"));
    assert_eq!(slug("  My Notion (work) "), "my-notion-work");
    let ev = "event: message\ndata: {\"jsonrpc\":\"2.0\",\"method\":\"x\"}\n\ndata: {\"jsonrpc\":\"2.0\",\n";
    assert_eq!(from_events(ev, &json!(1)), None, "a cut-off answer is not taken");
    assert_eq!(from_events("data: {\"id\":1,\"result\":{}}\n\n", &json!(1)), Some(json!({ "id": 1, "result": {} })));
    let long = json!({ "content": [{ "type": "text", "text": "x".repeat(MAX_OUT + 5) }] });
    assert!(result_text(&long).ends_with("[cut: the answer was longer]"));
}

#[test]
fn through_the_chat_tool_box() {
    use superapp_desktop_lib::tool_box::{mcp_spec, ToolBox};
    use superapp_engine::stream::ToolCall;
    let tools = Arc::new(Mutex::new(vec![json!({ "name": "search_pages", "annotations": { "readOnlyHint": true } }), json!({ "name": "create_page" }), json!({ "name": "pay_invoice" })]));
    let calls = Arc::new(Mutex::new(vec![]));
    let (t, c) = (tools.clone(), calls.clone());
    let desk = Arc::new(McpDesk::open(None, Box::new(MemKeys::default()), Box::new(move |_s: &Spec, _k: Option<String>| -> Result<Box<dyn Wire>, String> { Ok(Box::new(FakeTool { tools: t.clone(), calls: c.clone() })) })));
    desk.add(Spec { name: "Notion".into(), how: "stdio".into(), command: "x".into(), ..Default::default() }, None).unwrap();
    let tb = ToolBox { mcp: Some(desk.clone()), ..Default::default() };
    assert!(tb.specs().iter().all(|s| s.name != "outside_tool"), "not offered before Ali's OK");
    desk.set_mode("notion", Some(Mode::AskForChanges), 1).unwrap();
    let spec = mcp_spec(&desk.offered()).unwrap();
    assert!(spec.description.contains("tool_id \"notion\" (Notion), action \"create_page\"") && !spec.description.contains("pay_invoice"), "{}", spec.description);
    let call = |action: &str| ToolCall { id: "1".into(), name: "outside_tool".into(), arguments: json!({ "tool_id": "notion", "action": action, "args": { "title": "Site visit" } }).to_string() };
    let mut asks = vec![];
    let mut note = None;
    let out = tb.exec_asking(&call("search_pages"), 0, &mut |a| { asks.push(a); true }, &mut note);
    assert!(out.ok && out.content.contains("\"result\":\"ok\"") && asks.is_empty(), "{}", out.content);
    let out = tb.exec_asking(&call("create_page"), 0, &mut |a| { asks.push(a); false }, &mut note);
    assert!(!out.ok && out.content.contains("Ali tapped No"));
    assert_eq!((asks[0].why.as_str(), asks[0].purpose.as_str(), asks[0].facts[0][0].as_str()), ("mcp", "Notion · create_page", "write"));
    assert!(asks[0].code.contains("Site visit"), "Ali sees exactly what will be sent");
    assert_eq!(calls.lock().unwrap().len(), 1, "No = not run");
    let out = tb.exec_asking(&call("pay_invoice"), 0, &mut |_| panic!("never asked"), &mut note);
    assert!(!out.ok && out.content.contains("payments_never"));
}
