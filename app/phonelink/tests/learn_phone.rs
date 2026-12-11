//! LP1 (Ali's OK 2026-12-11): Learn on the Super App phone app, the phone's side.
//! A generator plays 10,000 random runs (+ a held-out seed, + 2,500 every run): the laptop's due cards change,
//! Ali practises on the phone (some cards twice, some already gone, odd ratings), rounds fail or lose the reply,
//! Ali also practises on the laptop, the app restarts. A small model written here keeps what should be true:
//! - answers go before the list is asked for, each with the rating and the time Ali gave it;
//! - an answered card leaves the phone at once and is never answered twice;
//! - every answer is sent each round until the laptop takes or refuses it, and the laptop reviews a card once;
//! - what is shown is the laptop's last list minus the answers not yet settled.
//! Broken versions of the model are caught (the generator is not blind).

use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use superapp_phonelink::phone_side::PhoneCore;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn p(&mut self, pct: u64) -> bool { self.u(100) < pct }
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_learn_phone_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn card(id: i64) -> Value { json!({ "id": id, "front": format!("kelime {id}"), "back": "word", "example": "", "new": id % 2 == 0, "after": { "again": 60, "hard": 360, "good": 600, "easy": 86400 } }) }

/// The laptop: cards that exist, which are due now, and every review it made (card, rating, when).
#[derive(Default)]
struct Laptop { exists: BTreeSet<i64>, due: BTreeSet<i64>, reviews: Vec<(i64, String, u64)> }
impl Laptop {
    fn list(&self) -> Value { json!({ "deck": "tr", "new": 0, "review": self.due.len(), "total": self.due.len(), "streak": 1, "cards": self.due.iter().map(|i| card(*i)).collect::<Vec<_>>() }) }
    fn answer(&mut self, b: &Value) -> Value {
        let id = b["id"].as_i64().unwrap();
        let r = b["rating"].as_str().unwrap_or("");
        if !["again", "hard", "good", "easy"].contains(&r) { return json!({ "error": "bad_rating" }) }
        if !self.exists.contains(&id) { return json!({ "error": "no_item" }) }
        // like learn_app's answer_phone: a card reviewed at or after the time Ali answered has its next due later → refused
        let at = b["at"].as_u64().unwrap();
        if !self.due.contains(&id) || self.reviews.iter().any(|(i, _, t)| *i == id && *t >= at) { return json!({ "error": "not_due" }) }
        self.due.remove(&id);
        self.reviews.push((id, r.into(), b["at"].as_u64().unwrap()));
        json!({ "done": id })
    }
}

/// One round as `pump` runs it: the polls in order, each answered by the "laptop".
fn round(core: &mut PhoneCore, lap: &mut Laptop, line: bool, lost: bool, busy: bool) -> Result<(), String> {
    let polls = core.polls();
    let names: Vec<&str> = polls.iter().map(|(n, _)| n.as_str()).collect();
    let k = names.iter().position(|n| *n == "learn:due").ok_or("no list asked")?;
    if names[..k].iter().any(|n| n.starts_with("learn:") && !n.starts_with("learn:answer:")) || names[k + 1..].iter().any(|n| n.starts_with("learn:")) {
        return Err(format!("order: {names:?}"));
    }
    for (name, body) in polls {
        if !name.starts_with("learn:") { continue; }
        if !line { core.on_poll(&name, Err("no line".into()), 0); continue; }
        if body["t"] == "learn_answer" {
            if busy { core.on_poll(&name, Ok(vec![json!({ "error": "busy" })]), 0); continue; }
            let rep = lap.answer(&body);
            // a lost reply: the laptop did it, the phone never heard (it sends it again next round → refused, not reviewed twice)
            if lost { core.on_poll(&name, Err("lost".into()), 0); } else { core.on_poll(&name, Ok(vec![rep]), 0); }
        } else {
            core.on_poll(&name, Ok(vec![lap.list()]), 0);
        }
    }
    Ok(())
}

fn shown(core: &PhoneCore) -> BTreeSet<i64> {
    core.learn().get("cards").and_then(|c| c.as_array()).map(|c| c.iter().filter_map(|x| x["id"].as_i64()).collect()).unwrap_or_default()
}

fn run_case(seed: u64, hard: bool, broken: u8) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let d = dir(&format!("{seed}_{broken}"));
    let mut core = PhoneCore::open(&d);
    let mut lap = Laptop::default();
    // the model
    let mut last: BTreeSet<i64> = BTreeSet::new();          // the laptop's due list as the phone last heard it
    let mut pending: BTreeMap<i64, (String, u64)> = BTreeMap::new(); // Ali's answers not yet settled
    let mut given: Vec<(i64, String, u64)> = vec![];         // every answer the phone accepted
    let mut next = 0i64;
    let mut clock = 1_765_000_000u64;
    let mut shape = String::new();
    let steps = 6 + r.u(if hard { 30 } else { 12 });
    for _ in 0..steps {
        clock += 1 + r.u(600);
        match r.u(11) {
            0..=2 => { // new cards fall due on the laptop (new words, or reviews coming back)
                for _ in 0..1 + r.u(5) {
                    if r.p(30) && !lap.exists.is_empty() { let i = *lap.exists.iter().nth(r.u(lap.exists.len() as u64) as usize).unwrap(); lap.due.insert(i); }
                    else { next += 1; lap.exists.insert(next); lap.due.insert(next); }
                }
                shape.push('+');
            }
            3 => { // Ali practises on the laptop, or deletes a card there
                if let Some(i) = lap.due.iter().next().cloned() {
                    lap.due.remove(&i);
                    if r.p(30) { lap.exists.remove(&i); shape.push('d'); } else { lap.reviews.push((i, "good".into(), clock)); shape.push('-'); }
                }
            }
            4..=6 => { // Ali answers a card on the phone (HARD: one not shown, the same twice, an odd rating)
                let s: Vec<i64> = shown(&core).into_iter().collect();
                let id = if hard && r.p(25) { r.u(next as u64 + 3) as i64 } else if let Some(i) = s.get(r.u(s.len().max(1) as u64) as usize) { *i } else { continue };
                let rating = if hard && r.p(10) { "perfect" } else { ["again", "hard", "good", "easy"][r.u(4) as usize] };
                let got = core.learn_answer(id, rating, clock);
                let may = ["again", "hard", "good", "easy"].contains(&rating) && last.contains(&id) && !pending.contains_key(&id);
                if got.is_ok() != may { return Err(format!("seed {seed}: answer {id} {rating} → {got:?}, model says {may}")); }
                if may { pending.insert(id, (rating.into(), clock)); given.push((id, rating.into(), clock)); }
                shape.push(rating.chars().next().unwrap());
            }
            7 => { drop(core); core = PhoneCore::open(&d); shape.push('R'); }
            _ => { // a round (sometimes no line, a lost reply, or the laptop busy)
                let line = !(hard && r.p(20));
                let lost = hard && r.p(15);
                let busy = hard && r.p(10);
                round(&mut core, &mut lap, line, lost, busy).map_err(|e| format!("seed {seed}: {e}"))?;
                if line {
                    // settled: taken or refused for good; a lost or busy reply keeps it waiting
                    if !lost && !busy { pending.clear(); }
                    if broken != 1 { last = lap.due.clone(); }
                }
                shape.push(if !line { 'x' } else if lost { 'l' } else if busy { 'b' } else { 'r' });
            }
        }
        // the answers still to send are exactly the unsettled ones, with Ali's rating and time
        let sent: BTreeMap<i64, (String, u64)> = core.polls().into_iter().filter(|(_, b)| b["t"] == "learn_answer")
            .map(|(_, b)| (b["id"].as_i64().unwrap(), (b["rating"].as_str().unwrap().to_string(), b["at"].as_u64().unwrap()))).collect();
        if sent != pending { return Err(format!("seed {seed} [{shape}]: sends {sent:?}, model {pending:?}")); }
        // what is shown: the laptop's last list minus the answers not yet settled
        let want: BTreeSet<i64> = last.iter().filter(|i| broken == 2 || !pending.contains_key(i)).cloned().collect();
        let got = shown(&core);
        if got != want && broken == 0 { return Err(format!("seed {seed} [{shape}]: shown {got:?}, model {want:?}")); }
        if got != want { return Err("broken caught".into()); }
    }
    // the laptop reviewed each phone answer at most once, with Ali's own rating and time
    let mut seen = HashSet::new();
    for (i, rt, at) in lap.reviews.iter().filter(|(_, _, at)| given.iter().any(|g| g.2 == *at)) {
        if !seen.insert(*i) && given.iter().filter(|g| g.0 == *i).count() < 2 { return Err(format!("seed {seed} [{shape}]: card {i} reviewed twice {:?} given {:?}", lap.reviews, given)); }
        if !given.iter().any(|g| g.0 == *i && &g.1 == rt && g.2 == *at) { return Err(format!("seed {seed}: card {i} reviewed with a rating/time Ali didn't give")); }
    }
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
    for (name, seeds) in [("learn phone", 1..10_001u64), ("learn phone held-out", 4_400_001..4_410_001)] {
        let (p, t, sh, first) = run(seeds, 0);
        println!("{name}: {p}/{t}, different runs {sh:.1}%");
        assert_eq!(p, t, "{first:?}");
        assert!(sh >= 60.0, "{name}: {sh:.1}%");
    }
}
#[test]
fn sample_2500_every_run() {
    let s0 = 70_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500;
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
    assert_eq!(c.learn_answer(1, "good", 5), Err("no_item"), "nothing to answer yet");
    c.on_poll("learn:due", Ok(vec![json!({ "total": 2, "cards": [card(1), card(2)] })]), 0);
    assert_eq!(c.learn_answer(1, "perfect", 5), Err("bad_rating"));
    c.learn_answer(1, "good", 5).unwrap();
    assert_eq!(c.learn_answer(1, "easy", 6), Err("already_answered"));
    assert_eq!(shown(&c), BTreeSet::from([2]), "the answered card leaves at once");
    let p: Vec<_> = c.polls().into_iter().filter(|(n, _)| n.starts_with("learn:")).collect();
    assert_eq!(p[0].1, json!({ "t": "learn_answer", "id": 1, "rating": "good", "at": 5 }));
    assert_eq!(p[1].1, json!({ "t": "learn_due" }));
    c.on_poll("learn:answer:1", Ok(vec![json!({ "error": "busy" })]), 0);
    assert!(c.polls().iter().any(|(n, _)| n == "learn:answer:1"), "busy: sent again");
    c.on_poll("learn:answer:1", Ok(vec![json!({ "done": 1 })]), 0);
    assert!(c.polls().iter().all(|(n, _)| !n.starts_with("learn:answer:")), "taken: not sent again");
    assert_eq!(shown(&c), BTreeSet::from([2]), "taken: not shown again before the next list");
    drop(c);
    assert_eq!(shown(&PhoneCore::open(&d)), BTreeSet::from([2]), "kept after a restart");
    let _ = std::fs::remove_dir_all(d);
}
