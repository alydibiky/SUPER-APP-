//! Tools like Claude (agent.rs): the stream's tool-call parts, the hidden `<tool_call>` text, and the
//! loop (model → tool → result → model). A pretend engine replays scripted rounds; what must happen is
//! known from how each script was built: which tools run, how often, what the model is told, what the
//! screen shows. 2,500 every run; 10,000 + held-out with --ignored.

use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;
use superapp_engine::agent::{run, text_calls, Step, TagFilter, ToolOut, ToolSpec, MAX_ROUNDS};
use superapp_engine::rng::Rng;
use superapp_engine::stream::{read_answer, Answer, ChatError, Piece, SseReader, ToolCall};

fn specs() -> Vec<ToolSpec> {
    ["maths", "remember", "recall"].iter().map(|n| ToolSpec { name: n.to_string(), description: format!("{n} tool"), parameters: json!({"type": "object"}) }).collect()
}

#[test]
fn text_calls_exact() {
    let (t, c) = text_calls("Let me check.<tool_call>{\"name\": \"maths\", \"arguments\": {\"op\": \"solve\", \"expr\": \"x^2=4\"}}</tool_call> Done.");
    assert_eq!(t, "Let me check. Done.");
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].name, "maths");
    assert_eq!(serde_json::from_str::<Value>(&c[0].arguments).unwrap(), json!({"op": "solve", "expr": "x^2=4"}));
    // arguments given as a string, and an unclosed tag at the very end
    let (_, c) = text_calls("<tool_call>{\"name\":\"recall\",\"arguments\":\"{\\\"query\\\":\\\"ساير\\\"}\"}");
    assert_eq!(c[0].arguments, "{\"query\":\"ساير\"}");
    assert_eq!(text_calls("no tags < here").0, "no tags < here");
}

#[test]
fn stream_joins_tool_parts() {
    let wire = "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"function\":{\"name\":\"maths\",\"arguments\":\"\"}}]}}]}\n\n\
data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"{\\\"op\\\":\"}}]}}]}\n\n\
data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\"det\\\"}\"}}]}}]}\n\n\
data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":1,\"id\":\"c2\",\"function\":{\"name\":\"recall\",\"arguments\":\"{}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\ndata: [DONE]\n\n";
    let a = read_answer(&mut std::io::Cursor::new(wire.as_bytes().to_vec()), &AtomicBool::new(false), std::time::Instant::now(), &mut |_| {}).unwrap();
    assert_eq!(a.tool_calls, vec![ToolCall { id: "c1".into(), name: "maths".into(), arguments: "{\"op\":\"det\"}".into() }, ToolCall { id: "c2".into(), name: "recall".into(), arguments: "{}".into() }]);
    assert_eq!(a.finish, "tool_calls");
    // cut into strips anywhere: the reader keeps the unfinished part
    let mut r = SseReader::default();
    let mut deltas = 0;
    for ch in wire.as_bytes().chunks(7) { deltas += r.feed(ch).iter().filter(|p| matches!(p, Piece::ToolDelta { .. })).count(); }
    assert_eq!(deltas, 4);
}

// ---------- the tag filter, cut at random places ----------

fn filter_case(r: &mut Rng, hard: bool) -> (String, String) {
    let words = ["Let me", " compute", " this.", " الحل", " هو", " x = 2", " ✓", " 🧮", " <b>", " a < b", " <tool", " ٣٫٥"];
    let (mut full, mut want) = (String::new(), String::new());
    for _ in 0..r.range(1, 12) {
        if r.chance(25) {
            let call = format!("<tool_call>{{\"name\":\"maths\",\"arguments\":{{\"expr\":\"{}\"}}}}</tool_call>", r.range(1, 99));
            full.push_str(&call);
        } else {
            let w = words[r.range(0, words.len() as u64 - 1) as usize];
            // " <tool" stays text only when it does not become a real tag
            full.push_str(w);
            want.push_str(w);
        }
        if hard && r.chance(20) { full.push('\u{200f}'); want.push('\u{200f}'); }
    }
    (full, want)
}

fn strips(r: &mut Rng, s: &str) -> Vec<String> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < cs.len() { let n = r.range(1, 9) as usize; out.push(cs[i..(i + n).min(cs.len())].iter().collect()); i += n; }
    out
}

#[test]
fn tag_filter_generator() {
    let mut r = Rng::new(9);
    let mut bad = vec![];
    for i in 0..20_000 {
        let (full, want) = filter_case(&mut r, i % 2 == 0);
        // a stray " <tool" followed by "_call>" from the next tag would be a real tag: skip such joins
        if full.replace("<tool_call>", "").contains("<tool_call") { continue; }
        let mut f = TagFilter::default();
        let mut got: String = strips(&mut r, &full).iter().map(|s| f.feed(s)).collect();
        got.push_str(&f.finish());
        if got != want && bad.len() < 5 { bad.push(format!("#{i}: {full:?} → {got:?}, want {want:?}")); }
        assert_eq!(text_calls(&full).0, want);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

// ---------- the loop, with a pretend engine ----------

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind { Native, TextTag, Unknown, BadArgs, Repeat, Final }

/// One scripted round: what the pretend engine answers.
fn answer(text: &str, calls: Vec<ToolCall>) -> Answer {
    Answer { text: text.into(), thinking: String::new(), finish: if calls.is_empty() { "stop".into() } else { "tool_calls".into() }, first_ms: Some(5), total_ms: 9, pieces: 1, tool_calls: calls }
}

struct Script { rounds: Vec<(Kind, Answer)> }

fn script(r: &mut Rng, hard: bool) -> Script {
    let mut rounds = vec![];
    let mut made: Vec<String> = vec![];
    let n = r.range(0, MAX_ROUNDS as u64 + 2) as usize;
    for k in 0..n {
        let kind = match r.range(0, 9) { 0..=3 => Kind::Native, 4 => Kind::TextTag, 5 => Kind::Unknown, 6 => Kind::BadArgs, 7 if !made.is_empty() => Kind::Repeat, _ => Kind::Native };
        let args = if kind == Kind::Repeat { made[r.range(0, made.len() as u64 - 1) as usize].clone() } else { json!({ "expr": format!("x+{k}"), "n": r.range(0, 1000) }).to_string() };
        let args = if hard && kind == Kind::Native && r.chance(30) { format!(" {} ", args.replace(':', ": ")) } else { args };
        let (text, calls) = match kind {
            Kind::Native | Kind::Repeat => ("thinking aloud ".to_string(), vec![ToolCall { id: if r.chance(50) { format!("id{k}") } else { String::new() }, name: "maths".into(), arguments: args.clone() }]),
            Kind::TextTag => (format!("let me check <tool_call>{{\"name\":\"recall\",\"arguments\":{args}}}</tool_call>"), vec![]),
            Kind::Unknown => (String::new(), vec![ToolCall { id: String::new(), name: "send_email".into(), arguments: args.clone() }]),
            Kind::BadArgs => (String::new(), vec![ToolCall { id: String::new(), name: "maths".into(), arguments: "{\"expr\": \"x+1\"".into() }]),
            Kind::Final => unreachable!(),
        };
        // the last allowed round gets no tools: whatever it says is the final answer
        if rounds.len() + 1 == MAX_ROUNDS { break; }
        if kind == Kind::Native { made.push(args.clone()); }
        rounds.push((kind, answer(&text, calls)));
    }
    rounds.push((Kind::Final, answer(if hard { "الإجابة: x = ٢ ✓\u{200f}" } else { "The answer is 2." }, vec![])));
    Script { rounds }
}

fn run_script(s: &Script) -> Result<(usize, usize, String, Vec<Value>), ChatError> {
    let mut i = 0;
    let mut bodies: Vec<Value> = vec![];
    let mut send = |body: String, on: &mut dyn FnMut(&Piece)| -> Result<Answer, ChatError> {
        bodies.push(serde_json::from_str(&body).unwrap());
        let a = s.rounds[i.min(s.rounds.len() - 1)].1.clone();
        i += 1;
        on(&Piece::Text(a.text.clone()));
        Ok(a)
    };
    let mut execs = 0;
    let mut exec = |_c: &ToolCall| { execs += 1; ToolOut::ok(json!({ "ok": true, "n": execs })) };
    let mut errs = 0;
    let mut shown = String::new();
    let end = run(&mut send, "m", vec![json!({"role":"user","content":"q"})], &specs(), None, &mut exec, &mut |st| match st {
        Step::Text(t) => shown.push_str(&t),
        Step::Result(_, o) if !o.ok => errs += 1,
        _ => {}
    })?;
    assert_eq!(end.text, shown);
    Ok((execs, errs, shown, bodies))
}

fn loop_gen(seed: u64, n: usize) -> Vec<String> {
    let mut r = Rng::new(seed);
    let mut fails = vec![];
    for i in 0..n {
        let hard = r.chance(50);
        let s = script(&mut r, hard);
        let (execs, errs, shown, bodies) = run_script(&s).unwrap();
        let mut why = vec![];
        // reference: every round but the last one sent had its calls handled; a call runs only if its
        // tool is on the list, its arguments are one JSON object, and the same call wasn't made before
        let mut seen: Vec<(String, Value)> = vec![];
        let mut want_exec = 0;
        for (_, a) in s.rounds.iter().take(bodies.len().saturating_sub(1)) {
            let calls: Vec<ToolCall> = if a.tool_calls.is_empty() { text_calls(&a.text).1 } else { a.tool_calls.clone() };
            for c in calls {
                let Ok(v) = serde_json::from_str::<Value>(&c.arguments) else { continue };
                if !["maths", "remember", "recall"].contains(&c.name.as_str()) || !v.is_object() { continue; }
                if seen.iter().any(|(n, x)| *n == c.name && *x == v) { continue; }
                seen.push((c.name.clone(), v));
                want_exec += 1;
            }
        }
        let want_err = s.rounds.iter().take(bodies.len().saturating_sub(1)).filter(|(k, _)| matches!(k, Kind::Unknown | Kind::BadArgs)).count();
        if errs != want_err { why.push(format!("errors {errs}, want {want_err}")); }
        if execs != want_exec { why.push(format!("ran {execs}, want {want_exec}")); }
        if shown.contains("<tool_call>") || shown.contains("</tool_call>") { why.push("tag shown".into()); }
        if bodies.len() > MAX_ROUNDS { why.push(format!("{} rounds", bodies.len())); }
        // the last round of a full loop is sent without tools
        if bodies.len() == MAX_ROUNDS && bodies.last().unwrap().get("tools").is_some() { why.push("last round had tools".into()); }
        // every tool result goes back to the model with its call id
        for b in &bodies {
            let ms = b["messages"].as_array().unwrap();
            for m in ms.iter().filter(|m| m["role"] == "tool") {
                let id = m["tool_call_id"].as_str().unwrap();
                if !ms.iter().any(|a| a["role"] == "assistant" && a["tool_calls"].as_array().is_some_and(|c| c.iter().any(|c| c["id"] == id))) { why.push("result without its call".into()); }
            }
        }
        if !why.is_empty() && fails.len() < 5 { fails.push(format!("seed {seed} #{i}: {why:?}")); }
    }
    fails
}

#[test]
fn loop_exact() {
    // unknown tool and broken arguments are told back to the model; the next round fixes it
    let s = Script { rounds: vec![
        (Kind::Unknown, answer("", vec![ToolCall { id: "a".into(), name: "send_email".into(), arguments: "{}".into() }])),
        (Kind::BadArgs, answer("", vec![ToolCall { id: "b".into(), name: "maths".into(), arguments: "{oops".into() }])),
        (Kind::Native, answer("", vec![ToolCall { id: "c".into(), name: "maths".into(), arguments: "{\"expr\":\"2+2\"}".into() }])),
        (Kind::Repeat, answer("", vec![ToolCall { id: "d".into(), name: "maths".into(), arguments: "{ \"expr\": \"2+2\" }".into() }])),
        (Kind::Final, answer("4", vec![])),
    ] };
    let (execs, errs, shown, bodies) = run_script(&s).unwrap();
    assert_eq!((execs, errs, shown.as_str(), bodies.len()), (1, 2, "4", 5));
    let last = bodies.last().unwrap()["messages"].as_array().unwrap().clone();
    let tool_texts: Vec<&str> = last.iter().filter(|m| m["role"] == "tool").map(|m| m["content"].as_str().unwrap()).collect();
    assert!(tool_texts[0].contains("unknown tool") && tool_texts[1].contains("JSON object") && tool_texts[3].contains("already made"));
    // a model that never stops asking: the 6th round has no tools and ends the loop
    let s = Script { rounds: (0..10).map(|k| (Kind::Native, answer("", vec![ToolCall { id: String::new(), name: "maths".into(), arguments: format!("{{\"k\":{k}}}") }]))).collect() };
    let (execs, _, _, bodies) = run_script(&s).unwrap();
    assert_eq!((execs, bodies.len()), (MAX_ROUNDS - 1, MAX_ROUNDS));
    assert!(bodies.last().unwrap().get("tools").is_none() && bodies[0].get("tools").is_some());
}

#[test]
fn loop_sample_2500() {
    let f = loop_gen(1, 2_500);
    assert!(f.is_empty(), "{f:#?}");
}

#[test]
#[ignore]
fn loop_10000_and_held_out() {
    for seed in [2, 77_001] {
        let f = loop_gen(seed, 10_000);
        println!("seed {seed}: {} failures", f.len());
        assert!(f.is_empty(), "{f:#?}");
    }
}
