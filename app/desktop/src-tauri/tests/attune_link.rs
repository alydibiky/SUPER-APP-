//! The Attune link, laptop side (AT-U1, AT-U3, AT-U5): checked against a separate small model written here.
//! 10,000 random days: tasks, receipts whose amounts are written as people and the OCR write them (HARD: Eastern
//! digits, ٬ ٫, "1.250,50", EGP / ج.م / جنيه / LE before or after, direction marks, tatweel, extra spaces, cut-off
//! "1,25"), budget changes whose sums come from the model (sometimes one piastre off), Ali's Send / Not now with or
//! without "send the photo too", rule changes, the stop switch, and the phone pulling with lines dropping.
//! Never allowed: money going without Ali's press; a wrong sum shown or sent; anything going while the link is
//! stopped; an item delivered twice or out of order; a photo sent without the tick; an amount read wrong.
//! ATL_N (default 2,500), ATL_SEED (held-out: another seed).

use serde_json::json;
use std::collections::HashSet;
use superapp_desktop_lib::attune_link::*;
use superapp_phonelink::attune::{ApprovedBy, Kind};

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn b(&mut self, pct: u64) -> bool { self.u(100) < pct }
}

fn group(int: u64, sep: &str) -> String {
    let s = int.to_string();
    let mut g = String::new();
    for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { g.push_str(sep); } g.push(c); }
    g
}
fn east(s: &str) -> String { s.chars().map(|c| c.to_digit(10).map(|d| char::from_u32(0x660 + d).unwrap()).unwrap_or(c)).collect() }

/// An amount as written, and what it must read as (None: unclear, Ali must type it).
fn amount(r: &mut R, p: i64, shape: &mut Vec<u64>) -> (String, Option<i64>) {
    let (int, frac) = ((p / 100) as u64, (p % 100) as u64);
    let style = r.u(7);
    shape.push(style);
    let (mut s, want): (String, Option<i64>) = match style {
        0 => (if frac == 0 && r.b(50) { int.to_string() } else { format!("{int}.{frac:02}") }, Some(p)),
        1 => (format!("{}.{frac:02}", group(int, ",")), Some(p)),
        // "827,41" (no thousands) is unclear to the shared money reader (827.41 or 82,741?), so it asks: generator
        // fixed openly, the reader is right to ask
        2 => (format!("{},{frac:02}", group(int, ".")), if int >= 1000 { Some(p) } else { None }),
        3 => (east(&format!("{}٫{frac:02}", group(int, "٬"))), Some(p)),
        4 if int >= 1000 && int < 1_000_000 => (group(int, "."), None), // "1.250": 1.25 or 1250? asks
        4 => (format!("{int}.{frac:02}"), Some(p)),
        5 => (format!("{int},{}", frac % 10), None), // cut off "1250,5" (one digit after a comma: unclear)
        _ => (east(&format!("{int}.{frac:02}")), Some(p)),
    };
    let cur = r.u(8);
    shape.push(cur);
    s = match cur { 0 => format!("EGP {s}"), 1 => format!("{s} ج.م"), 2 => format!("{s} جنيه"), 3 => format!("LE {s}"), 4 => format!("{s}  EGP"), 5 => format!("\u{200F}{s} جنيه\u{200F}"), 6 => format!("{s} جنيه مصري"), _ => s };
    if r.b(10) { s = format!("  {s} "); shape.push(9); }
    (s, want)
}

const LABELS: [&str; 6] = ["Diesel, Sokhna site", "Safety shoes ×4", "Lunch for the crew 🍽️", "جزمة سيفتي ×٤", "سولار موقع السخنة", "Rope  & shackles"];
const TASKS: [&str; 5] = ["Call the crane yard", "كلم م. سمير بكرة", "Review quote Q-2026-0147", "ميعاد المعاينة ١٠ الصبح", "Send Hossam the load chart"];

/// One day; returns the problems found and the day's shape. `broken`: 0 = the real code; 1..4 = a broken version
/// pushed in by hand (receipts by themselves; a wrong sum let through; delivered not kept; stop switch ignored).
fn day(seed: u64, broken: u8) -> (Vec<String>, Vec<u64>) {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut l = Link::default();
    let mut f = vec![];
    let mut shape = vec![];
    let mut now = 1_000u64;
    let mut delivered: Vec<String> = vec![];
    let mut ok_ids: HashSet<String> = HashSet::new(); // money Ali said Send to
    let mut photo_ticked: HashSet<String> = HashSet::new();
    l.rules.tasks = [TaskRule::ByThemselves, TaskRule::Ask, TaskRule::Off][r.u(3) as usize];
    for _ in 0..(4 + r.u(20)) {
        now += r.u(3) * 1000;
        let ev = r.u(10);
        shape.push(10 + ev);
        match ev {
            0 | 1 => {
                let rule = l.rules.tasks;
                let on = l.rules.on;
                match l.add_task(TASKS[r.u(5) as usize], now) {
                    Ok(o) => {
                        let want = if rule == TaskRule::ByThemselves { OutState::Ready } else { OutState::Asking };
                        if !on || rule == TaskRule::Off || o.state != want { f.push(format!("task {rule:?} on={on} -> {:?}", o.state)); }
                        if o.state == OutState::Ready && o.msg.approved_by != Some(ApprovedBy::Rule) { f.push("task not marked rule".into()); }
                    }
                    Err(e) => if on && rule != TaskRule::Off { f.push(format!("task refused {e}")); },
                }
            }
            2 | 3 => {
                let p = 1 + r.u(5_000_000) as i64;
                let (text, want) = amount(&mut r, p, &mut shape);
                let got = piastres(&text);
                match (want, got) {
                    (Some(w), Ok(g)) if w != g => f.push(format!("read {text:?} as {g}, is {w}")),
                    (Some(_), Err(e)) => f.push(format!("couldn't read {text:?}: {e}")),
                    (None, Ok(g)) => f.push(format!("guessed {text:?} as {g}")),
                    _ => {}
                }
                let photo = if r.b(60) { Some("C:/Users/Ali/Documents/Super App/Phone/r.jpg".to_string()) } else { None };
                let on = l.rules.on;
                let res = l.add_receipt(LABELS[r.u(6) as usize], &text, "Site materials", photo, now).map(|o| (o.state, o.msg.id.clone(), o.msg.body["amount"].clone()));
                match res {
                    Ok((st, id, a)) => {
                        if st != OutState::Asking { f.push("receipt didn't ask".into()); }
                        if Some(a.as_str().unwrap_or("").to_string()) != want.map(show) { f.push(format!("receipt amount {a} for {text:?}")); }
                        if broken == 1 { if let Some(o) = l.out.iter_mut().find(|o| o.msg.id == id) { o.state = OutState::Ready; o.msg.approved_by = Some(ApprovedBy::Ali); } }
                    }
                    Err(_) if !on || want.is_none() || l.rules.receipts == MoneyRule::Off => {}
                    Err(e) => f.push(format!("receipt refused {e}")),
                }
            }
            4 => {
                // a budget change written by the model: sometimes one piastre off, sometimes the "left" of the old sum
                let total = 100_000 + r.u(5_000_000) as i64;
                let before = r.u(total as u64) as i64;
                let rs: Vec<(String, i64)> = (0..1 + r.u(4)).map(|k| (LABELS[k as usize].to_string(), 1 + r.u(300_000) as i64)).collect();
                let now_true = before + rs.iter().map(|x| x.1).sum::<i64>();
                let mut b = Budget { name: "Site materials (Dec)".into(), total, spent_before: before, receipts: rs, spent_now: now_true, left: total - now_true };
                let wrong = r.u(4);
                shape.push(30 + wrong);
                match wrong { 1 => b.spent_now += 1, 2 => b.left = total - before, 3 => b.left -= 1, _ => {} }
                let on = l.rules.on;
                let res = l.add_budget(&b, now).map(|o| o.msg.id.clone());
                match (wrong, res) {
                    (0, Ok(_)) => {}
                    (0, Err(e)) => if on && l.rules.budgets == MoneyRule::Ask { f.push(format!("good budget refused {e:?}")) },
                    (_, Ok(id)) => if broken != 2 { f.push(format!("wrong sum accepted ({wrong})")) } else { let _ = id; },
                    (_, Err(Ok(m))) => if m != (Mismatch { spent_now: now_true, left: total - now_true }) { f.push("wrong correction".into()) },
                    (_, Err(Err(_))) => {}
                }
                if broken == 2 && wrong != 0 && on && l.rules.budgets == MoneyRule::Ask {
                    // the broken version lets a wrong sum straight onto the card
                    let id = format!("bad-{now}");
                    l.out.push(Out { msg: superapp_phonelink::attune::Msg { v: 1, kind: Kind::Budget, id, made: now, body: json!({ "name": "x", "total": show(b.total), "spent_before": show(b.spent_before), "receipts": [], "spent_now": show(b.spent_now), "left": show(b.left) }), approved_by: Some(ApprovedBy::Ali) }, state: OutState::Ready, photo: None, send_photo: false });
                }
            }
            5 | 6 => {
                let asks: Vec<String> = l.asks().iter().map(|o| o.msg.id.clone()).collect();
                if asks.is_empty() { continue; }
                let id = asks[r.u(asks.len() as u64) as usize].clone();
                let (yes, tick) = (r.b(70), r.b(50));
                let on = l.rules.on;
                match l.answer(&id, yes, tick) {
                    Ok(()) => {
                        if yes {
                            if !on { f.push("answered while off".into()); }
                            ok_ids.insert(id.clone());
                            let o = l.out.iter().find(|o| o.msg.id == id).unwrap();
                            if tick && o.photo.is_some() && o.msg.kind == Kind::Receipt { photo_ticked.insert(id.clone()); }
                        }
                    }
                    Err("link_off") if !on => {}
                    Err(e) => f.push(format!("answer refused {e}")),
                }
            }
            7 => { l.rules.on = !l.rules.on; }
            8 => { l.rules.tasks = [TaskRule::ByThemselves, TaskRule::Ask, TaskRule::Off][r.u(3) as usize]; l.rules.receipts = if r.b(85) { MoneyRule::Ask } else { MoneyRule::Off }; }
            _ => {
                // the phone pulls; the line may drop before "got" arrives
                let mut ready: Vec<_> = l.ready().into_iter().cloned().collect();
                // broken 2 skips the sum check everywhere: also the last check before an item goes
                if broken == 2 && l.rules.on { ready = l.out.iter().filter(|o| o.state == OutState::Ready).map(|o| o.msg.clone()).collect(); }
                if broken == 4 && !l.rules.on { ready = l.out.iter().filter(|o| o.state == OutState::Ready).map(|o| o.msg.clone()).collect(); }
                if !l.rules.on && !ready.is_empty() { f.push("pulled while stopped".into()); }
                let made: Vec<u64> = ready.iter().map(|m| m.made).collect();
                if made.windows(2).any(|w| w[0] > w[1]) { f.push("not oldest first".into()); }
                for m in &ready {
                    if matches!(m.kind, Kind::Budget | Kind::Receipt) && !ok_ids.contains(&m.id) { f.push(format!("money {} went without Ali", m.id)); }
                    if m.kind == Kind::Budget { if let Some(b) = budget_of(&m.body) { if check_budget(&b).is_err() { f.push("wrong sum sent".into()); } } }
                    if m.kind == Kind::Receipt && (m.body["photo"] == true) != photo_ticked.contains(&m.id) { f.push("photo without the tick".into()); }
                    if delivered.contains(&m.id) { f.push(format!("{} offered again", m.id)); }
                }
                if r.b(75) {
                    let resp = l.handle(&json!({ "op": "got", "ids": ready.iter().map(|m| m.id.clone()).collect::<Vec<_>>() }));
                    if l.rules.on && resp["delivered"] != ready.len() { f.push(format!("delivered {resp}")); }
                    if broken == 3 { for m in &ready { if let Some(o) = l.out.iter_mut().find(|o| o.msg.id == m.id) { o.state = OutState::Ready; } } }
                    if l.rules.on { delivered.extend(ready.iter().map(|m| m.id.clone())); }
                }
            }
        }
    }
    let uniq: HashSet<&String> = delivered.iter().collect();
    if uniq.len() != delivered.len() { f.push("delivered twice".into()); }
    (f, shape)
}

fn run(seed: u64, n: u64, broken: u8) -> (usize, f64) {
    let (mut fails, mut shapes) = (0, HashSet::new());
    for i in 0..n {
        let (f, s) = day(seed * 1_000_003 + i, broken);
        if broken == 0 && !f.is_empty() && fails < 8 { eprintln!("day {i}: {f:?}"); }
        fails += f.len();
        shapes.insert(s);
    }
    (fails, shapes.len() as f64 / n as f64)
}

#[test]
fn attune_link_generated() {
    let n: u64 = std::env::var("ATL_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2_500);
    let seed: u64 = std::env::var("ATL_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(20_261_210);
    let (fails, shapes) = run(seed, n, 0);
    println!("attune link: {n} days, failures {fails}, shapes {:.0} %", shapes * 100.0);
    assert_eq!(fails, 0);
    assert!(shapes >= 0.60);
}

#[test]
fn broken_versions_are_caught() {
    for b in 1..=4u8 {
        let (fails, _) = run(777, 1_500, b);
        println!("broken {b}: {fails} failures");
        assert!(fails > 0, "broken version {b} not caught");
    }
}

#[test]
fn the_agreed_example_adds_up() {
    // the page's example: 6,200 + 1,250 + 2,370 + 480 = 10,300; 12,000 − 10,300 = 1,700
    let rs = vec![("Diesel, Sokhna site".to_string(), piastres("1,250").unwrap()), ("Safety shoes ×4".into(), piastres("٢٬٣٧٠ ج.م").unwrap()), ("Lunch for the crew".into(), piastres("EGP 480").unwrap())];
    let b = Budget { name: "Site materials (Dec)".into(), total: piastres("12,000").unwrap(), spent_before: piastres("6200").unwrap(), receipts: rs, spent_now: 1_030_000, left: 170_000 };
    assert_eq!(check_budget(&b), Ok(()));
    assert_eq!(check_budget(&Budget { left: 170_001, ..b.clone() }), Err(Mismatch { spent_now: 1_030_000, left: 170_000 }));
    let mut l = Link::default();
    let id = l.add_receipt("Safety shoes ×4", "2,370", "Site materials", Some("r.jpg".into()), 1).unwrap().msg.id.clone();
    assert!(l.ready().is_empty(), "a receipt asks first");
    l.answer(&id, true, false).unwrap();
    let m = l.ready()[0].clone();
    assert_eq!((m.body["amount"].as_str(), m.body["photo"].as_bool(), m.approved_by), (Some("2,370.00"), Some(false), Some(ApprovedBy::Ali)));
    assert_eq!(serde_json::to_value(&m).unwrap()["v"], 1);
    l.rules.on = false;
    assert!(l.ready().is_empty() && l.add_task("x", 2).is_err());
    // over budget: left below zero still adds up and goes
    let over = Budget { name: "Fuel".into(), total: 100_000, spent_before: 90_000, receipts: vec![("Diesel".into(), 40_000)], spent_now: 130_000, left: -30_000 };
    let mut l2 = Link::default();
    let id = l2.add_budget(&over, 3).unwrap().msg.id.clone();
    l2.answer(&id, true, false).unwrap();
    assert_eq!(l2.ready()[0].body["left"], "-300.00");
    assert_eq!(l.handle(&json!({ "op": "pull" })), json!({ "refused": "link_off" }));
}
