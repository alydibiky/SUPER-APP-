//! PQ2 (Ali's OK 2026-12-10): Attune's money cards on the Super App phone app, the phone's side.
//! A generator plays 10,000 random runs (+ a held-out seed, + 2,500 every run): the laptop adds and removes cards,
//! rounds succeed or fail, Ali answers Send or Not now (some twice, some for cards already gone), the app restarts.
//! A small model written here keeps what should be true, and after every step:
//! - a card is told once (one notification), never again, and the count told is the cards waiting then;
//! - a card Ali answered is never shown again, and its answer is sent every round until the laptop takes it;
//! - the answers go before the list is asked for, and nothing else is asked;
//! - what is shown is the laptop's last list minus the answers not yet taken.
//! Broken versions of the model are caught (the generator is not blind).

use serde_json::{json, Value};
use std::collections::{BTreeSet, HashSet};
use superapp_phonelink::phone_side::PhoneCore;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn p(&mut self, pct: u64) -> bool { self.u(100) < pct }
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_attune_phone_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn card(id: &str) -> Value { json!({ "id": id, "kind": if id.starts_with('b') { "budget" } else { "receipt" }, "made": 1, "body": { "label": id, "amount": "1,250" } }) }

/// One round as `pump` runs it: the polls in order, each answered by the "laptop".
fn round(core: &mut PhoneCore, laptop: &mut BTreeSet<String>, taken: &mut Vec<(String, bool)>, line: bool, lost_reply: bool) -> Result<(), String> {
    let polls = core.polls();
    let names: Vec<&str> = polls.iter().map(|(n, _)| n.as_str()).collect();
    let k = names.iter().position(|n| *n == "attune:asks").ok_or("no list asked")?;
    if names[..k].iter().any(|n| !n.starts_with("attune:answer:")) || names[k + 1..].iter().any(|n| n.starts_with("attune:")) {
        return Err(format!("order: {names:?}"));
    }
    for (name, body) in polls {
        if !line { core.on_poll(&name, Err("no line".into()), 0); continue; }
        let reply = if body["t"] == "attune_answer" {
            let id = body["id"].as_str().unwrap().to_string();
            if laptop.remove(&id) { taken.push((id.clone(), body["yes"].as_bool().unwrap())); json!({ "done": id }) }
            else { json!({ "error": "no_item" }) }
        } else {
            json!({ "on": true, "asks": laptop.iter().map(|i| card(i)).collect::<Vec<_>>() })
        };
        // a lost reply: the laptop did it, the phone never heard (it asks again next round)
        if lost_reply && body["t"] == "attune_answer" { core.on_poll(&name, Err("lost".into()), 0); continue; }
        core.on_poll(&name, Ok(vec![reply]), 0);
    }
    Ok(())
}

fn run_case(seed: u64, hard: bool, broken: u8) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let d = dir(&format!("{seed}_{broken}"));
    let mut core = PhoneCore::open(&d);
    let mut laptop: BTreeSet<String> = BTreeSet::new();
    let mut taken: Vec<(String, bool)> = vec![];
    // the model
    let mut last_list: BTreeSet<String> = BTreeSet::new(); // the laptop's list as the phone last heard it
    let mut answered: Vec<(String, bool)> = vec![];        // Ali's answers not yet confirmed by the laptop
    let mut told: HashSet<String> = HashSet::new();
    let mut next = 0;
    let mut shape = String::new();
    let steps = 6 + r.u(if hard { 30 } else { 12 });
    for _ in 0..steps {
        match r.u(10) {
            0..=2 => { // the laptop has new cards (a budget and receipts)
                for _ in 0..1 + r.u(4) { next += 1; laptop.insert(format!("{}{next:04}", if r.p(25) { 'b' } else { 'r' })); }
                shape.push('+');
            }
            3 => { // answered on the laptop (or the link switched off): the card leaves the laptop's list
                if let Some(id) = laptop.iter().next().cloned() { laptop.remove(&id); }
                shape.push('-');
            }
            4..=5 => { // Ali answers a card he sees (or, HARD, one already gone, or the same one twice)
                let shown: Vec<String> = core.attune_asks().iter().filter_map(|a| a["id"].as_str().map(String::from)).collect();
                let id = if hard && r.p(25) { format!("r{:04}", r.u(next + 2)) } else if let Some(i) = shown.get(r.u(shown.len().max(1) as u64) as usize) { i.clone() } else { continue };
                let yes = r.p(70);
                let got = core.attune_answer(&id, yes);
                let may = last_list.contains(&id) && !answered.iter().any(|(i, _)| i == &id);
                if got.is_ok() != may { return Err(format!("seed {seed}: answer {id} → {got:?}, model says {may}")); }
                if may { answered.push((id, yes)); }
                shape.push(if yes { 'Y' } else { 'N' });
            }
            6 => { // the app restarts: everything comes back from disk
                drop(core);
                core = PhoneCore::open(&d);
                shape.push('R');
            }
            _ => { // a round (sometimes no line, sometimes a lost reply)
                let line = !(hard && r.p(20));
                let lost = hard && r.p(15);
                let before: BTreeSet<String> = laptop.clone();
                round(&mut core, &mut laptop, &mut taken, line, lost).map_err(|e| format!("seed {seed}: {e}"))?;
                if line {
                    // answers the laptop took leave; a lost reply means the phone still thinks it's waiting
                    if !lost { answered.retain(|(i, _)| before.contains(i) && laptop.contains(i)); }
                    else { answered.retain(|(i, _)| before.contains(i) && laptop.contains(i) || !laptop.contains(i)); }
                    if broken != 1 { last_list = laptop.clone(); }
                }
                shape.push(if line { if lost { 'l' } else { 'r' } } else { 'x' });
            }
        }
        // what is shown: the laptop's last list minus the answers not yet taken
        let shown: BTreeSet<String> = core.attune_asks().iter().filter_map(|a| a["id"].as_str().map(String::from)).collect();
        let want: BTreeSet<String> = last_list.iter().filter(|i| !answered.iter().any(|(a, _)| a == *i)).cloned().collect();
        if shown != want && broken == 0 { return Err(format!("seed {seed} [{shape}]: shown {shown:?}, model {want:?}")); }
        if shown != want { return Err("broken caught".into()); }
        // told once: the count is the cards waiting, and only when one is new
        let fresh = shown.iter().any(|i| !told.contains(i));
        let n = core.attune_tell();
        let want_n = if fresh || broken == 2 { shown.len() } else { 0 };
        if n != want_n { return Err(format!("seed {seed} [{shape}]: told {n}, model {want_n}")); }
        told.extend(shown.iter().cloned());
    }
    // every answer the laptop took was Ali's, once
    let mut seen = HashSet::new();
    if !taken.iter().all(|(i, _)| seen.insert(i.clone())) { return Err(format!("seed {seed}: an answer was taken twice")); }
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
    for (name, seeds) in [("attune phone", 1..10_001u64), ("attune phone held-out", 3_300_001..3_310_001)] {
        let (p, t, sh, first) = run(seeds, 0);
        println!("{name}: {p}/{t}, different runs {sh:.1}%");
        assert_eq!(p, t, "{first:?}");
        assert!(sh >= 60.0, "{name}: {sh:.1}%");
    }
}
#[test]
fn sample_2500_every_run() {
    let s0 = 90_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500;
    let (p, t, _, first) = run(s0..s0 + 2_500, 0);
    assert_eq!(p, t, "{first:?}");
}
#[test]
fn broken_models_are_caught() {
    for b in [1u8, 2] { let (p, t, _, _) = run(1..1_001, b); assert!(p < t, "broken model {b} not caught"); }
}
#[test]
fn examples() {
    let d = dir("ex");
    let mut c = PhoneCore::open(&d);
    assert_eq!(c.attune_answer("r0001", true), Err("no_item"), "nothing to answer yet");
    c.on_poll("attune:asks", Ok(vec![json!({ "on": true, "asks": [card("r0001"), card("b0002")] })]), 0);
    assert_eq!(c.attune_tell(), 2);
    assert_eq!(c.attune_tell(), 0, "told once");
    c.attune_answer("r0001", true).unwrap();
    assert_eq!(c.attune_answer("r0001", false), Err("already_answered"));
    assert_eq!(c.attune_asks().len(), 1, "the answered card leaves at once");
    let p = c.polls();
    assert_eq!(p[0].1, json!({ "t": "attune_answer", "id": "r0001", "yes": true }));
    assert_eq!(p[1].1, json!({ "t": "attune_asks" }));
    c.on_poll("attune:answer:r0001", Ok(vec![json!({ "done": "r0001" })]), 0);
    assert!(c.polls().iter().all(|(n, _)| !n.starts_with("attune:answer:")), "taken: not sent again");
    let _ = std::fs::remove_dir_all(d);
}
