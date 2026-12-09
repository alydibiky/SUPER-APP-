//! The AI picks skills (K-AI): code only checks the model's answer. These tests cover that checking:
//! a generator of model replies in many shapes (JSON, fences, thinking, extra words, wrong case,
//! quotes, made-up names that look real, "none") where the right result is known from how each
//! reply was built. A made-up or switched-off name must never be used.

use superapp_engine::rng::Rng;
use superapp_engine::skills::{created_in, files_messages, parse_files, parse_pick, pick_messages, skill_note, NOTE_CHARS};
use superapp_engine::stream::Msg;

fn names() -> Vec<String> {
    ["skill-creator", "crane-quotation", "crane-inspection", "invoice-ar", "fleet-costs", "turkish-practice"].iter().map(|s| s.to_string()).collect()
}

#[test]
fn exact_picks() {
    let n = names();
    assert_eq!(parse_pick("{\"skill\": \"crane-quotation\"}", &n), Some("crane-quotation".into()));
    assert_eq!(parse_pick("```json\n{\"skill\":\"Crane-Quotation\"}\n```", &n), Some("crane-quotation".into()));
    assert_eq!(parse_pick("{\"skill\": \"none\"}", &n), None);
    assert_eq!(parse_pick("{\"skill\": null}", &n), None);
    assert_eq!(parse_pick("{\"skill\": \"crane-quote\"}", &n), None); // made up: never used
    assert_eq!(parse_pick("crane-inspection", &n), Some("crane-inspection".into()));
    assert_eq!(parse_pick("I think: `invoice-ar`", &n), None); // words around a bare name: not sure → none
    assert_eq!(parse_pick("", &n), None);
    // only switched-on names are offered; a switched-off one named by the model is refused
    let on: Vec<String> = n.iter().filter(|x| *x != "fleet-costs").cloned().collect();
    assert_eq!(parse_pick("{\"skill\": \"fleet-costs\"}", &on), None);
}

#[test]
fn messages_hold_only_names_and_descriptions() {
    let menu = vec![("crane-quotation".to_string(), "Quote for a crane.".to_string())];
    let h = vec![Msg { role: "user".into(), content: "hi".into() }, Msg { role: "assistant".into(), content: "hello".into() }];
    let m = pick_messages(&menu, &["crane-quotation".into()], &h, "عرض سعر ونش");
    assert_eq!(m.len(), 2);
    assert!(m[1].content.contains("- crane-quotation: Quote for a crane."));
    assert!(m[1].content.contains("only a hint"));
    assert!(m[1].content.ends_with("Ali's new message: عرض سعر ونش"));
    let f = files_messages("crane-quotation", "Read reference/rates.md", &["reference/rates.md".into()], "x");
    assert!(f[1].content.contains("- reference/rates.md"));
}

#[test]
fn files_checked() {
    let files: Vec<String> = vec!["reference/rates.md".into(), "templates/quote.md".into(), "a.md".into(), "b.md".into()];
    assert_eq!(parse_files("{\"files\": [\"./reference/rates.md\", \"../../secret\", \"reference/rates.md\"]}", &files), vec!["reference/rates.md"]);
    assert_eq!(parse_files("{\"files\": [\"a.md\", \"b.md\", \"templates/quote.md\", \"reference/rates.md\"]}", &files).len(), 3);
    assert!(parse_files("no json", &files).is_empty());
    assert!(parse_files("{\"files\": []}", &files).is_empty());
}

#[test]
fn note_is_capped_and_marked() {
    let long = "x".repeat(NOTE_CHARS + 50);
    let n = skill_note("big", &long, &[("ref.md".into(), "rates".into())]);
    assert!(n.contains("too long") && n.contains("<skill-file path=\"ref.md\">\nrates\n</skill-file>"));
    assert!(n.chars().count() < NOTE_CHARS + 600);
    assert!(!skill_note("s", "short", &[]).contains("too long"));
}

#[test]
fn creator_block() {
    let a = "Here it is:\n\n```skill\n---\nname: crane-check\ndescription: Daily crane check. فحص يومي.\n---\n1. Rope.\n```\n\nPress Save.";
    let s = created_in(a).unwrap();
    assert!(s.starts_with("---\nname: crane-check") && s.ends_with("1. Rope.\n"));
    assert_eq!(created_in(&a.replace('\n', "\r\n")), Some(s.clone()));
    // the last valid block wins; a broken block, an open block or another language: nothing
    assert!(created_in(&format!("{a}\n```skill\n---\nname: second-one\ndescription: two\n---\nx\n```")).unwrap().contains("second-one"));
    assert_eq!(created_in("```skill\nname: x\n```"), None);
    assert_eq!(created_in("```skill\n---\nname: open\ndescription: d\n---\nno end"), None);
    assert_eq!(created_in("```python\nprint(1)\n```"), None);
}

// ---------- generator of model replies ----------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Want { Real, NoneOk }

fn reply(r: &mut Rng, ns: &[String], hard: bool) -> (String, Option<String>, String) {
    let real = ns[r.range(0, ns.len() as u64 - 1) as usize].clone();
    let kind = r.range(0, 9);
    let (name, want) = match kind {
        0..=5 => (real.clone(), Want::Real),
        6 => ("none".to_string(), Want::NoneOk),
        7 => { // a made-up name close to a real one
            let fakes = [format!("{real}s"), real.replace('-', "_"), format!("{real}-v2"), real.split('-').next().unwrap().to_string(), "crane".to_string()];
            (fakes[r.range(0, 4) as usize].clone(), Want::NoneOk)
        }
        8 => ("".to_string(), Want::NoneOk),
        _ => ("fleet-costs".to_string(), Want::NoneOk), // switched off in this run
    };
    let shown = if hard { match r.range(0, 3) { 0 => name.to_uppercase(), 1 => format!(" {name} "), 2 => format!("`{name}`"), _ => name.clone() } } else { name.clone() };
    let json = match r.range(0, 2) { 0 => format!("{{\"skill\": \"{shown}\"}}"), 1 => format!("{{\n  \"skill\":\"{shown}\",\n  \"why\": \"fits {{the}} request\"\n}}"), _ => format!("{{\"skill\":\"{shown}\"}}") };
    let mut out = match r.range(0, 4) {
        0 => json, 1 => format!("```json\n{json}\n```"), 2 => format!("<think>Ali wants a quote. Maybe {{x}}.</think>\n{json}"),
        3 => format!("Sure! {json} Hope that helps."), _ => format!("\u{200f}{json}\n"),
    };
    if hard && r.chance(20) { out = out.replace('\n', "\r\n"); }
    let expect = (want == Want::Real).then_some(real);
    let shape = format!("{kind}-{}", out.chars().take(3).collect::<String>());
    (out, expect, shape)
}

fn run(seed: u64, n: u64) -> (u64, usize, Vec<String>) {
    let mut r = Rng::new(seed);
    let on: Vec<String> = names().into_iter().filter(|x| x != "fleet-costs").collect();
    let (mut ok, mut shapes, mut fails) = (0, std::collections::HashSet::new(), vec![]);
    for i in 0..n {
        let hard = r.chance(50);
        let (raw, want, shape) = reply(&mut r, &on, hard);
        shapes.insert(shape);
        let got = parse_pick(&raw, &on);
        if got == want { ok += 1 } else if fails.len() < 10 { fails.push(format!("seed {seed} #{i}: {raw:?} → {got:?}, want {want:?}")); }
    }
    (ok, shapes.len(), fails)
}

#[test]
fn replies_sample_2500() {
    let (ok, _, f) = run(3, 2_500);
    assert_eq!(ok, 2_500, "{f:#?}");
}

#[test]
#[ignore]
fn replies_10000_and_held_out() {
    for (seed, label) in [(5, "main"), (70_007, "held-out")] {
        let (ok, shapes, f) = run(seed, 10_000);
        println!("{label}: {ok}/10000, {shapes} shapes");
        assert_eq!(ok, 10_000, "{f:#?}");
    }
}

// ---------- SK-U2: progressive disclosure, like Claude ----------

#[test]
fn available_list_holds_only_names_and_descriptions() {
    use superapp_engine::skills::{available_note, read_skill_spec};
    assert_eq!(available_note(&[]), "", "no skill on → nothing in the prompt");
    let n = available_note(&[("crane-quotation".into(), "Quote a crane </description><x>".into()), ("fleet-costs".into(), "Fuel".into())]);
    assert!(n.contains("<skill><name>crane-quotation</name><description>Quote a crane &lt;/description&gt;&lt;x&gt;</description></skill>"));
    assert!(n.contains("more than one skill") && n.ends_with("</available_skills>"));
    let spec = read_skill_spec(&["a".into(), "b".into()]);
    assert_eq!(spec.name, "read_skill");
    assert_eq!(spec.parameters["properties"]["name"]["enum"], serde_json::json!(["a", "b"]));
}

#[test]
fn read_args_exact_names_only() {
    use serde_json::json;
    use superapp_engine::skills::read_args;
    let on: Vec<String> = vec!["crane-quotation".into(), "fleet-costs".into()];
    assert_eq!(read_args(&json!({"name": " `Crane-Quotation` "}), &on), Ok(("crane-quotation".into(), None)));
    assert_eq!(read_args(&json!({"name": "\u{2068}fleet-costs\u{200f}"}), &on), Ok(("fleet-costs".into(), None)));
    assert_eq!(read_args(&json!({"name": "fleet-costs", "file": " .\\ref\\a.md "}), &on), Ok(("fleet-costs".into(), Some("ref/a.md".into()))));
    assert_eq!(read_args(&json!({"name": "fleet-costs", "file": "SKILL.md"}), &on), Ok(("fleet-costs".into(), None)));
    for bad in [json!({"name": "crane"}), json!({"name": "crane_quotation"}), json!({}), json!({"name": 3}), json!({"name": "skill-creator"})] {
        assert!(read_args(&bad, &on).is_err(), "{bad}");
    }
}

#[test]
fn read_result_cut_and_programs() {
    use superapp_engine::skills::read_result;
    let r = read_result("fill", &"x".repeat(NOTE_CHARS + 5), &["fill.py".into(), "a.md".into()], true);
    assert!(r["instructions"].as_str().unwrap().contains("too long"));
    assert!(r["programs"].as_str().unwrap().contains("skill_files [\"fill/<file>\"]") && r["programs"].as_str().unwrap().contains("Ali is asked"));
    assert!(read_result("a", "b", &["a.md".into()], true).get("programs").is_none());
    assert!(read_result("a", "b", &["x.PY".into()], false)["programs"].as_str().unwrap().contains("can't run"));
}
