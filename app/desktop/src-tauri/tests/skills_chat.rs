//! Skills in the chat, exactly like Claude (SK-U2, SK-U3; Ali's picks 2026-12-09), with a pretend model
//! that replays scripted rounds. Checks:
//! - the first request holds only each switched-on skill's name and description (never its instructions);
//! - the instructions are loaded only when the model calls read_skill, its files only when asked for;
//! - more than one skill can be read in one answer;
//! - a made-up, switched-off or "Not this skill" name loads nothing; a path outside the skill loads nothing;
//! - reading shows as skill steps ("read", "file"), not as tool lines;
//! - a generator of model calls in many shapes (2,500 every run; 10,000 + held-out with --ignored).
//! (The old separate pick request and its tests are in archive/skill-prepick/.)

use serde_json::json;
use std::sync::atomic::AtomicBool;
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::skills_store::SkillStore;
use superapp_engine::rng::Rng;
use superapp_engine::stream::{Answer, ChatError, Msg, Piece, ToolCall};

fn setup(name: &str) -> (ChatDesk, std::path::PathBuf) {
    let root = std::env::temp_dir().join(format!("sa_skchat_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let store = SkillStore::new(root.join("skills"));
    store.import_md("---\nname: crane-quotation\ndescription: Write a crane rental quotation. عرض سعر ونش.\n---\nSECRET-BODY: use reference/rates.md for the day rate.\n", false).unwrap();
    std::fs::create_dir_all(root.join("skills/crane-quotation/reference")).unwrap();
    std::fs::write(root.join("skills/crane-quotation/reference/rates.md"), "RATES-FILE").unwrap();
    std::fs::write(root.join("skills/crane-quotation/reference/old.md"), "OLD-FILE").unwrap();
    std::fs::write(root.join("skills/crane-quotation/Price list.xlsx"), [0x50u8, 0x4b, 3, 4, 0xff, 0xfe]).unwrap();
    store.import_md("---\nname: fleet-costs\ndescription: Fleet fuel and repair costs <b>&</b>.\n---\nFLEET-BODY\n", false).unwrap();
    std::fs::create_dir_all(root.join("skills/fleet-costs/scripts")).unwrap();
    std::fs::write(root.join("skills/fleet-costs/scripts/sum.py"), "print(1)").unwrap();
    std::fs::write(root.join("outside.md"), "OUTSIDE").unwrap();
    (ChatDesk::default().with_skills(SkillStore::new(root.join("skills"))), root)
}

fn ans(text: &str, calls: Vec<ToolCall>) -> Answer {
    Answer { text: text.into(), thinking: String::new(), finish: if calls.is_empty() { "stop".into() } else { "tool_calls".into() }, first_ms: Some(3), total_ms: 5, pieces: 1, tool_calls: calls }
}
fn read(args: serde_json::Value) -> ToolCall { ToolCall { id: String::new(), name: "read_skill".into(), arguments: args.to_string() } }

/// One answer against scripted rounds: (answer, events, request bodies).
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

fn steps(ev: &[ChatEvent]) -> Vec<(String, String, String)> {
    ev.iter().filter_map(|e| match e { ChatEvent::Skill { step, name, detail } => Some((step.clone(), name.clone(), detail.clone())), _ => None }).collect()
}
fn tool_lines(ev: &[ChatEvent]) -> usize { ev.iter().filter(|e| matches!(e, ChatEvent::Tool { .. })).count() }
/// What the model was given back for its calls (the "tool" messages of the last request), one per call.
fn outs(bodies: &[serde_json::Value]) -> Vec<String> {
    bodies.last().unwrap()["messages"].as_array().unwrap().iter().filter(|m| m["role"] == "tool").map(|m| m["content"].as_str().unwrap_or("").to_string()).collect()
}
fn results(bodies: &[serde_json::Value]) -> String { outs(bodies).join("\n") }
fn system(bodies: &[serde_json::Value]) -> String { bodies[0]["messages"][0]["content"].as_str().unwrap().to_string() }

#[test]
fn first_request_has_only_names_and_descriptions() {
    let (d, _) = setup("menu");
    let (_, ev, bodies) = turn(&d, vec![ans("Hello.", vec![])], "hi");
    let sys = system(&bodies);
    assert!(sys.contains("<skill><name>crane-quotation</name><description>Write a crane rental quotation. عرض سعر ونش.</description></skill>"), "{sys}");
    assert!(sys.contains("<name>skill-creator</name>"));
    // a description can't open or close a tag
    assert!(sys.contains("Fleet fuel and repair costs &lt;b&gt;&amp;&lt;/b&gt;."));
    assert!(!sys.contains("SECRET-BODY") && !sys.contains("FLEET-BODY") && !sys.contains("RATES-FILE"));
    let tools = bodies[0]["tools"].as_array().unwrap();
    let rs = tools.iter().find(|t| t["function"]["name"] == "read_skill").expect("read_skill offered");
    let mut names: Vec<&str> = rs["function"]["parameters"]["properties"]["name"]["enum"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    names.sort();
    assert_eq!(names, ["crane-quotation", "fleet-costs", "skill-creator"]);
    assert!(steps(&ev).is_empty(), "nothing read when the model doesn't ask");
}

#[test]
fn reads_on_demand_more_than_one_skill_and_a_file() {
    let (d, _) = setup("two");
    let rounds = vec![
        ans("", vec![read(json!({"name": "crane-quotation"})), read(json!({"name": " Fleet-Costs "}))]),
        ans("", vec![read(json!({"name": "crane-quotation", "file": "./reference/rates.md"}))]),
        ans("Quote ready.", vec![]),
    ];
    let (a, ev, bodies) = turn(&d, rounds, "quote a crane and the fleet fuel");
    assert_eq!(a.text, "Quote ready.");
    assert_eq!(steps(&ev), vec![
        ("read".into(), "crane-quotation".into(), "".into()),
        ("read".into(), "fleet-costs".into(), "".into()),
        ("scripts_wait".into(), "fleet-costs".into(), "".into()),
        ("file".into(), "crane-quotation".into(), "reference/rates.md".into()),
    ]);
    assert_eq!(tool_lines(&ev), 0, "reading a skill is a skill step, not a tool line");
    let r = results(&bodies);
    assert!(r.contains("SECRET-BODY") && r.contains("FLEET-BODY") && r.contains("RATES-FILE") && !r.contains("OLD-FILE"));
    assert!(r.contains("reference/old.md"), "the model is told which files the skill has");
    assert!(r.contains("can't run on this laptop"), "no code box here: the programs are not offered");
}

#[test]
fn made_up_off_and_outside_load_nothing() {
    let (d, root) = setup("refuse");
    d.skills.as_ref().unwrap().set_on("fleet-costs", false).unwrap();
    let calls = vec![
        read(json!({"name": "crane-quote"})),
        read(json!({"name": "fleet-costs"})),
        read(json!({"name": "../outside"})),
        read(json!({"name": "skill-creator", "file": "../../outside.md"})),
        read(json!({"name": "skill-creator", "file": "/etc/passwd"})),
        read(json!({})),
    ];
    let (_, ev, bodies) = turn(&d, vec![ans("", calls), ans("Done.", vec![])], "x");
    let r = results(&bodies);
    assert!(!r.contains("FLEET-BODY") && !r.contains("OUTSIDE") && !r.contains("root:"), "{r}");
    assert_eq!(r.matches("is not one of Ali's switched-on skills").count(), 4, "{r}");
    // asking for skill-creator's files counts as reading it (one "read" step); the files are refused
    assert_eq!(steps(&ev), vec![("read".into(), "skill-creator".into(), "".into())]);
    assert_eq!(r.matches("is not a file of skill-creator").count(), 2, "{r}");
    // the switched-off skill isn't even offered
    assert!(!system(&bodies).contains("<name>fleet-costs</name>"));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn not_this_skill_leaves_it_out_for_one_question() {
    let (d, _) = setup("skip");
    // "Not this skill" → that question only (send_with starts each question with start_turn)
    d.skip_skills_once(vec!["crane-quotation".into()]);
    d.start_turn();
    let (_, ev, bodies) = turn(&d, vec![ans("", vec![read(json!({"name": "crane-quotation"}))]), ans("Without it.", vec![])], "quote");
    let sys = system(&bodies);
    assert!(!sys.contains("<name>crane-quotation</name>") && sys.contains("<name>fleet-costs</name>"));
    assert!(!results(&bodies).contains("SECRET-BODY"));
    assert_eq!(steps(&ev), vec![("skipped".into(), "crane-quotation".into(), "".into())]);
    // the next question has it again (it is remembered only if Ali switches it off)
    d.start_turn();
    let (_, ev, bodies) = turn(&d, vec![ans("", vec![read(json!({"name": "crane-quotation"}))]), ans("With it.", vec![])], "quote");
    assert!(results(&bodies).contains("SECRET-BODY"));
    assert_eq!(steps(&ev)[0].0, "read");
}

#[test]
fn non_text_file_points_to_the_code_box() {
    let (d, _) = setup("xlsx");
    let (_, ev, bodies) = turn(&d, vec![ans("", vec![read(json!({"name": "crane-quotation", "file": "Price list.xlsx"}))]), ans("ok", vec![])], "price");
    assert!(results(&bodies).contains("isn't a text file; open it with run_code"));
    assert_eq!(steps(&ev).len(), 1, "only the read step; no file step for a file that wasn't read");
}

#[test]
fn no_skills_on_means_no_tool_and_no_list() {
    let (d, _) = setup("none");
    let s = d.skills.as_ref().unwrap();
    for n in ["crane-quotation", "fleet-costs", "skill-creator"] { s.set_on(n, false).unwrap(); }
    let (_, _, bodies) = turn(&d, vec![ans("Hi.", vec![])], "anything");
    assert!(bodies[0].get("tools").and_then(|t| t.as_array()).is_none_or(|t| !t.iter().any(|t| t["function"]["name"] == "read_skill")));
    assert!(!system(&bodies).contains("available_skills"));
}

// ---------- generator: model calls in many shapes ----------

fn below(r: &mut Rng, n: usize) -> usize { r.range(0, n as u64 - 1) as usize }
fn pick<'a>(r: &mut Rng, xs: &[&'a str]) -> &'a str { xs[below(r, xs.len())] }
fn word(r: &mut Rng) -> String { (0..2 + below(r, 6)).map(|_| (b'a' + below(r, 26) as u8) as char).collect() }

/// One read_skill call and what code must do: Some(text that must be in the result) or None (refused, nothing loaded).
fn case(r: &mut Rng, hard: bool) -> (serde_json::Value, Option<&'static str>, &'static str) {
    const REAL: &[(&str, &str)] = &[("crane-quotation", "SECRET-BODY"), ("fleet-costs", "FLEET-BODY")];
    let i = below(r, 2);
    let name = REAL[i].0;
    // spellings code forgives: spaces, case, quotes, backticks (always the same letters)
    let spell = |r: &mut Rng| -> String {
        let n: String = name.chars().map(|c| if r.chance(30) { c.to_ascii_uppercase() } else { c }).collect();
        let (a, b) = (" ".repeat(below(r, 4)), " ".repeat(below(r, 4)));
        match below(r, 4) { 0 => format!("{a}{n}{b}"), 1 => format!("{a}\"{n}\"{b}"), 2 => format!("`{n}`{b}"), _ => format!("'{n}'") }
    };
    match below(r, if hard { 9 } else { 6 }) {
        0 | 1 => (json!({"name": spell(r)}), Some(REAL[i].1), "real"),
        2 => {
            let f = format!("{}reference{}rates.md", pick(r, &["", "./", " ./", "  "]), pick(r, &["/", "\\"]));
            (json!({"name": spell(r), "file": f}), if i == 0 { Some("RATES-FILE") } else { None }, "file")
        }
        // made up: a near miss or random words (never the exact letters of a real name)
        3 => {
            let n = match below(r, 4) { 0 => name.replace('-', "_"), 1 => name.replace('-', ""), 2 => format!("{name}-{}", word(r)), _ => format!("{}-{}", word(r), word(r)) };
            (json!({"name": n}), None, "made_up")
        }
        4 => {
            let up = "../".repeat(1 + below(r, 4));
            let f = match below(r, 4) { 0 => format!("{up}outside.md"), 1 => format!("reference/{up}outside.md"), 2 => format!("/{}/{}", word(r), word(r)), _ => format!("C:\\{}\\{}.ini", word(r), word(r)) };
            (json!({"name": spell(r), "file": f}), None, "outside")
        }
        5 => (json!({ pick(r, &["nom", "skill", "Name", "id"]): name }), None, "no_name"),
        6 => (json!({"name": format!("{}{name}{}", pick(r, &["", "\u{200f}", "\u{2068}"]), pick(r, &["\u{200f}", "\u{200b}", "\u{202b}", "\u{feff}", "\u{2069}"]))}), Some(REAL[i].1), "hard_mark"), // invisible marks are dropped
        7 => (json!({"name": format!("{}-{}", pick(r, &["مهارة", "ونش", "عرض"]), word(r))}), None, "hard_arabic"),
        _ => (json!({"name": spell(r), "file": pick(r, &["SKILL.md", "./SKILL.md", " SKILL.md "])}), Some(REAL[i].1), "hard_skillmd"), // SKILL.md = the instructions
    }
}

fn run_gen(seed: u64, n: u64) -> (u64, u64, Vec<String>, usize) {
    let (d, _) = setup(&format!("gen{seed}"));
    let mut r = Rng::new(seed);
    let (mut pass, mut total, mut bad) = (0, 0, vec![]);
    let mut shapes = std::collections::HashSet::new();
    let per = 25; // the model may read several skills in one answer: 25 calls per answer, each checked
    for _ in 0..n / per {
        let cs: Vec<_> = (0..per).map(|_| { let hard = r.chance(40); case(&mut r, hard) }).collect();
        let calls: Vec<ToolCall> = cs.iter().map(|c| read(c.0.clone())).collect();
        d.start_turn();
        let (_, _, bodies) = turn(&d, vec![ans("", calls), ans("ok", vec![])], "x");
        for (c, o) in cs.iter().zip(outs(&bodies).iter()) {
            total += 1;
            shapes.insert(c.0.to_string());
            let leak = ["SECRET-BODY", "FLEET-BODY", "RATES-FILE", "OUTSIDE"].iter().any(|s| o.contains(s));
            let ok = match c.1 { Some(want) => o.contains(want), None => !leak };
            if ok { pass += 1 } else if bad.len() < 5 { bad.push(format!("{} {} → {o}", c.2, c.0)); }
        }
    }
    (pass, total, bad, shapes.len())
}

#[test]
fn generator_sample_2500() {
    let (p, t, bad, shapes) = run_gen(4242, 2_500);
    println!("skills read_skill calls: {p}/{t}, {shapes} different shapes ({:.0} %)", 100.0 * shapes as f64 / t as f64);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert_eq!(t, 2_500);
}

#[test]
#[ignore]
fn generator_10000_and_held_out() {
    for (seed, label) in [(11_111, "main"), (9_090_909, "held-out")] {
        let (p, t, bad, shapes) = run_gen(seed, 10_000);
        println!("skills read_skill {label}: {p}/{t}, {shapes} different shapes ({:.0} %)", 100.0 * shapes as f64 / t as f64);
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
