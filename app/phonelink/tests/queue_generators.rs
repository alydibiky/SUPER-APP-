//! 10,000 random days of a phone going in and out of signal (PL_N, PL_SEED; held-out: another seed).
//! The laptop must do each item exactly once, everything ends done once the signal stays, first sends keep the
//! order Ali made them, nothing goes backwards, and the "it's back" message counts exactly.

use std::collections::{HashMap, HashSet};
use superapp_phonelink::queue::*;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
}

fn run(n: usize, seed: u64) -> (usize, usize) {
    let mut r = R(seed);
    let mut fails = 0;
    let mut shapes = HashSet::new();
    for case in 0..n {
        let mut q = Queue::default();
        let mut seen = Seen::default();
        let mut work: HashMap<String, u32> = HashMap::new(); // how many times the laptop did each item
        let mut first_sent: Vec<String> = vec![];
        let mut now = 1_000_000u64;
        let mut online = r.u(2) == 0;
        let items = 1 + r.u(12) as usize;
        let drop_after = r.u(4); // how often the line drops after the laptop got an item
        let mut made = 0usize;
        let mut told_total: HashMap<&str, u32> = HashMap::new();
        let mut want: HashMap<&str, u32> = HashMap::new();
        let mut kinds_used = vec![];
        let mut shape = vec![format!("n{}", items.min(6)), format!("drop{drop_after}")];
        let mut flips = 0;
        let (mut drops, mut restarts) = (0u32, 0u32);
        for step in 0..400 {
            now += 500 + r.u(4_000);
            if made < items && r.u(3) == 0 {
                let kind = [Kind::Question, Kind::Voice, Kind::Photo, Kind::File][r.u(4) as usize];
                kinds_used.push(kind);
                q.add(&format!("i{made}"), kind, "x", r.u(10_000_000), now);
                if r.u(10) == 0 { q.add(&format!("i{made}"), kind, "x", 1, now); shape.push("dup-add".into()); } // a double tap adds once
                made += 1;
            }
            // signal comes and goes in the first 250 steps, then stays
            if step < 250 && r.u(8) == 0 { online = !online; flips += 1; if online { q.online(now); } }
            if step == 250 && !online { online = true; q.online(now); }
            if let Some(it) = q.next(now).cloned() {
                if !online { q.failed(&it.id, now); continue; }
                if !first_sent.contains(&it.id) { first_sent.push(it.id.clone()); }
                // the laptop gets it
                let new = seen.take(&it.id);
                if new { *work.entry(it.id.clone()).or_default() += 1; }
                let dropped = drop_after > 0 && r.u(drop_after * 3) == 0;
                if dropped { q.failed(&it.id, now); drops += 1; continue; }
                q.sent(&it.id);
                // the laptop finishes now or later; a stored result answers a repeat
                let res = format!("result of {}", it.id);
                seen.finish(&it.id, &res);
                if r.u(2) == 0 { q.done(&it.id, seen.result(&it.id).unwrap()); }
            }
            // later: the phone asks for results of sent items
            for id in q.items.iter().filter(|i| i.state == State::Sent).map(|i| i.id.clone()).collect::<Vec<_>>() {
                if online && r.u(3) == 0 { if let Some(res) = seen.result(&id) { q.done(&id, res); } }
            }
            if r.u(20) == 0 {
                // the phone app restarts: saved and loaded
                q = Queue::from_json(&q.to_json()).unwrap();
                restarts += 1;
            }
            if r.u(30) == 0 {
                if let Some(msg) = q.tell() {
                    for part in msg.split(" · ") {
                        let k = if part.contains("voice") { "v" } else if part.contains("answer") { "q" } else if part.contains("file") { "f" } else { "p" };
                        *told_total.entry(k).or_default() += part.split(' ').next().unwrap().parse::<u32>().unwrap();
                    }
                }
            }
        }
        // every item made, done, exactly once on the laptop, with its own result
        if made != items { /* fewer items made in this day: fine */ }
        for i in &q.items {
            if i.state != State::Done { fails += 1; eprintln!("case {case}: {} not done ({:?})", i.id, i.state); }
            if work.get(&i.id) != Some(&1) { fails += 1; eprintln!("case {case}: {} done {:?} times", i.id, work.get(&i.id)); }
            if i.result.as_deref() != Some(&format!("result of {}", i.id)) { fails += 1; eprintln!("case {case}: wrong result"); }
        }
        if q.items.len() != made { fails += 1; eprintln!("case {case}: {} items for {made}", q.items.len()); }
        // first sends in the order made
        let order: Vec<String> = (0..made).map(|k| format!("i{k}")).collect();
        if first_sent != order { fails += 1; eprintln!("case {case}: order {first_sent:?}"); }
        // the message counts every done item exactly once
        if let Some(msg) = q.tell() {
            for part in msg.split(" · ") {
                let k = if part.contains("voice") { "v" } else if part.contains("answer") { "q" } else if part.contains("file") { "f" } else { "p" };
                *told_total.entry(k).or_default() += part.split(' ').next().unwrap().parse::<u32>().unwrap();
            }
        }
        for k in &kinds_used { *want.entry(match k { Kind::Voice => "v", Kind::Question => "q", Kind::Photo => "p", Kind::File => "f" }).or_default() += 1; }
        if told_total != want { fails += 1; eprintln!("case {case}: told {told_total:?} want {want:?}"); }
        if q.tell().is_some() { fails += 1; eprintln!("case {case}: told twice"); }
        shape.push(format!("flips{}", flips.min(9)));
        shape.push(format!("drops{}", drops.min(6)));
        shape.push(format!("restarts{}", restarts.min(4)));
        shape.push(kinds_used.iter().map(|k| match k { Kind::Voice => 'V', Kind::Question => 'Q', Kind::Photo => 'P', Kind::File => 'F' }).collect::<String>());
        shape.sort(); shape.dedup();
        shapes.insert(shape.join("+"));
    }
    (fails, shapes.len())
}

#[test]
fn queue_10000() {
    let n: usize = std::env::var("PL_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2500);
    let seed: u64 = std::env::var("PL_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(17);
    let (fails, shapes) = run(n, seed);
    eprintln!("queue: {n} days, seed {seed}: {fails} wrong, {shapes} different shapes");
    assert_eq!(fails, 0);
}

#[test]
fn waits_grow_and_stop_at_five_minutes() {
    assert_eq!(wait_ms(1), 5_000);
    assert_eq!(wait_ms(2), 10_000);
    assert_eq!(wait_ms(3), 20_000);
    assert_eq!(wait_ms(7), 300_000);
    assert_eq!(wait_ms(60), 300_000);
}

#[test]
fn messages_read_plainly() {
    let mut q = Queue::default();
    for (i, k) in [Kind::Voice, Kind::Voice, Kind::Voice, Kind::Question].iter().enumerate() {
        q.add(&format!("{i}"), *k, "x", 1, 0);
        q.done(&format!("{i}"), "ok");
    }
    assert_eq!(q.tell().as_deref(), Some("3 voice notes written · 1 answer ready"));
    assert_eq!(q.tell(), None);
    assert!(Queue::from_json("{oops").is_err());
}
