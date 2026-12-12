//! DU-U1 on the phone: the assistant's messages and Ali's buttons (do · later · stop), adapted from actions_phone.rs. A generator of 10,000 runs (+ held-out, + 2,500 every run):
//! the laptop adds steps and answers some itself, Ali answers on the phone (some twice, some already gone), rounds fail
//! or lose the reply, the app restarts. The model: answers go before the list is asked for; an answer is sent every round
//! until the laptop takes or refuses it; what is shown is the laptop's last list minus Ali's unsent answers; the laptop
//! runs each step at most once.
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use superapp_phonelink::phone_side::PhoneCore;

struct R(u64);
impl R { fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } fn u(&mut self, k: u64) -> u64 { self.n() % k } fn p(&mut self, pct: u64) -> bool { self.u(100) < pct } }

fn run_case(seed: u64, broken: u8) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let hard = seed % 2 == 0;
    let d = std::env::temp_dir().join(format!("sa_duet_{seed}_{broken}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let mut core = PhoneCore::open(&d);
    let mut laptop: BTreeMap<String, Option<bool>> = BTreeMap::new(); // id → answered?
    let mut ran: Vec<String> = vec![];
    let mut last: BTreeSet<String> = BTreeSet::new();
    let mut pending: BTreeMap<String, bool> = BTreeMap::new();
    let (mut next, mut shape) = (0, String::new());
    for _ in 0..(6 + r.u(if hard { 30 } else { 12 })) {
        match r.u(9) {
            0..=1 => { next += 1; laptop.insert(format!("a{next}"), None); shape.push('+'); }
            2 => { if let Some((id, _)) = laptop.iter().find(|(_, a)| a.is_none()).map(|(k, v)| (k.clone(), *v)) { laptop.insert(id.clone(), Some(true)); ran.push(id); } shape.push('L'); }
            3..=4 => {
                let shown: Vec<String> = core.duet().iter().filter_map(|a| a["id"].as_str().map(String::from)).collect();
                let id = if hard && r.p(20) { format!("a{}", r.u(next + 2)) } else if let Some(i) = shown.get(r.u(shown.len().max(1) as u64) as usize) { i.clone() } else { continue };
                let act = ["do", "later", "stop"][r.u(3) as usize];
                let yes = act == "do";
                let got = core.duet_answer(&id, act);
                let may = last.contains(&id) && !pending.contains_key(&id);
                if got.is_ok() != may { return Err(format!("seed {seed}: answer {id} → {got:?}, model {may}")); }
                if may { pending.insert(id, yes); }
                shape.push(if yes { 'Y' } else { 'N' });
            }
            5 => { drop(core); core = PhoneCore::open(&d); shape.push('R'); }
            _ => {
                let line = !(hard && r.p(20));
                let lost = hard && r.p(15);
                let polls = core.polls();
                let names: Vec<&str> = polls.iter().map(|(n, _)| n.as_str()).filter(|n| n.starts_with("duet:")).collect();
                let k = names.iter().position(|n| *n == "duet:list").ok_or("no list")?;
                if names[..k].iter().any(|n| !n.starts_with("duet:answer:")) || names[k + 1..].iter().any(|n| n.starts_with("duet:")) { return Err(format!("order {names:?}")); }
                for (name, body) in polls {
                    if !name.starts_with("duet:") { continue; }
                    if !line { core.on_poll(&name, Err("no line".into()), 0); continue; }
                    if body["t"] == "duet_answer" {
                        let id = body["id"].as_str().unwrap().to_string();
                        let rep: Value = match laptop.get(&id) { None => json!({ "error": "no_item" }), Some(Some(_)) => json!({ "error": "already_answered" }),
                            Some(None) => { let y = body["act"].as_str().unwrap() == "do"; laptop.insert(id.clone(), Some(y)); if y { ran.push(id.clone()); } json!({ "done": id }) } };
                        if lost { core.on_poll(&name, Err("lost".into()), 0); } else { core.on_poll(&name, Ok(vec![rep]), 0); }
                    } else {
                        core.on_poll(&name, Ok(vec![json!({ "duet": laptop.iter().filter(|(_, a)| a.is_none()).map(|(i, _)| json!({ "id": i, "title": "Delta Steel Co. hasn't paid", "detail": "48,450 EGP" })).collect::<Vec<_>>() })]), 0);
                    }
                }
                if line {
                    if !lost { pending.clear(); }
                    if broken != 1 { last = laptop.iter().filter(|(_, a)| a.is_none()).map(|(i, _)| i.clone()).collect(); }
                }
                shape.push(if !line { 'x' } else if lost { 'l' } else { 'r' });
            }
        }
        let shown: BTreeSet<String> = core.duet().iter().filter_map(|a| a["id"].as_str().map(String::from)).collect();
        let want: BTreeSet<String> = last.iter().filter(|i| broken == 2 || !pending.contains_key(*i)).cloned().collect();
        if shown != want { return Err(if broken > 0 { "broken caught".into() } else { format!("seed {seed} [{shape}]: shown {shown:?} vs {want:?}") }); }
    }
    let mut seen = HashSet::new();
    if !ran.iter().all(|i| seen.insert(i.clone())) { return Err(format!("seed {seed}: ran twice")); }
    let _ = std::fs::remove_dir_all(&d);
    Ok(shape.chars().take(14).collect())
}
fn run(seeds: std::ops::Range<u64>, broken: u8) -> (usize, usize, f64, Option<String>) {
    let (mut p, mut t, mut sh, mut first) = (0, 0, HashSet::new(), None);
    for s in seeds { t += 1; match run_case(s, broken) { Ok(x) => { p += 1; sh.insert(x); } Err(e) => { first.get_or_insert(e); } } }
    (p, t, sh.len() as f64 * 100.0 / t as f64, first)
}
#[test]
fn ten_thousand_and_held_out() {
    for (name, seeds) in [("duet phone", 1..10_001u64), ("held-out", 5_100_001..5_110_001)] {
        let (p, t, sh, first) = run(seeds, 0);
        println!("{name}: {p}/{t}, different {sh:.1}%");
        assert_eq!(p, t, "{first:?}");
        assert!(sh >= 60.0);
    }
}
#[test]
fn sample_2500_every_run() { let s0 = 20_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500; let (p, t, _, f) = run(s0..s0 + 2_500, 0); assert_eq!(p, t, "{f:?}"); }
#[test]
fn broken_models_are_caught() { for b in [1u8, 2] { let (p, t, _, _) = run(1..1_001, b); assert!(p < t, "broken {b}"); } }
