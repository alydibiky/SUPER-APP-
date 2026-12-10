//! Attune questions answered by the laptop's model (ask_model): 10,000 generated days of Attune sending questions
//! over the paired channel (sometimes from a phone that isn't paired, or one Ali just removed), lines dropping so the
//! same id comes again, Attune asking for the answer before and after it is ready, the engine busy, off or giving
//! nothing, Ali turning the stop switch on and off, and the clock moving past the busy limit.
//! HARD questions: Eastern digits, Egyptian vs formal Arabic, mixed Arabic/English, direction marks, emoji, cut-off
//! text, extra spaces and line breaks; bodies with extra fields (file paths, "context") that must never reach the model.
//! Never allowed: an id answered twice by the model, or two different answers for one id; anything answered or taken
//! while the link is stopped; a phone that isn't paired reaching the link; anything but the question's own words in
//! the prompt (no other field, no task, receipt or photo of Ali's); a busy engine not saying BUSY_LINE; a question
//! lost (all answered once the engine is free).
//! ATA_N (default 2,500), ATA_SEED (held-out: another seed).

use serde_json::{json, Value};
use std::sync::Mutex;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicBool;
use superapp_desktop_lib::attune_link::*;
use superapp_desktop_lib::local_model::Model;
use superapp_engine::stream::Msg;
use superapp_phonelink::link::attune_allowed;
use superapp_phonelink::pairing::{hex, Devices};

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn b(&mut self, pct: u64) -> bool { self.u(100) < pct }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.u(v.len() as u64) as usize] }
}

const QS: [&str; 10] = [
    "What's the capital of Japan?", "ازاي اكتب ايميل اعتذار لعميل؟", "كيف أحسب مساحة دائرة نصف قطرها 3 م؟",
    "ايه الفرق بين ال crane وال hoist؟", "Translate 'site visit tomorrow 10 am' to Arabic", "عايز فكرة لعشا سريع النهارده",
    "How many days are in February 2028?", "اكتبلي رسالة لمهندس سمير عن ميعاد المعاينة", "ما معنى كلمة load chart؟", "Give me 3 tips for a toolbox talk 🦺",
];
const SECRETS: [&str; 4] = ["C:/Users/Ali/Documents/quote_Q-2026-0147.pdf", "Phone/2026-12-09 Sokhna/02 receipt.jpg", "MEMORY: Ali's wife's birthday", "library:crane-manuals"];

fn east(s: &str) -> String { s.chars().map(|c| c.to_digit(10).map(|d| char::from_u32(0x660 + d).unwrap()).unwrap_or(c)).collect() }

/// A question as a person types it on a phone (HARD), and its shape.
fn question(r: &mut R, shape: &mut Vec<u64>) -> String {
    let i = r.u(QS.len() as u64);
    shape.push(i);
    let mut q = QS[i as usize].to_string();
    let f = r.u(8);
    shape.push(f);
    q = match f {
        0 => east(&q),
        1 => format!("\u{200F}{q}\u{200F}"),
        2 => q.replacen(' ', "   ", 2),
        3 => q.replacen(' ', "\n", 1),
        4 => format!("{q} 🙏🙏"),
        5 => q.chars().take(q.chars().count() * 2 / 3).collect(), // cut off
        6 => format!("  {q}\u{200E}  "),
        _ => q,
    };
    q
}

/// The pretend model: records every prompt; answers from the question, or is busy / off / gives nothing.
struct Fake { prompts: Mutex<Vec<Vec<Msg>>>, mode: Mutex<u8> }
impl Model for Fake {
    fn ask(&self, _job: &str, msgs: &[Msg], _max: u32, _c: &AtomicBool) -> Result<String, String> {
        match *self.mode.lock().unwrap() {
            1 => return Err("busy".into()),
            2 => return Err("not_ready".into()),
            _ => {}
        }
        self.prompts.lock().unwrap().push(msgs.to_vec());
        if *self.mode.lock().unwrap() == 3 { return Err("empty".into()); }
        Ok(format!("ANSWER[{}]", msgs.last().map(|m| m.content.chars().count()).unwrap_or(0)))
    }
}

/// One day; the problems found and its shape. `broken` 0 = the real code; 1..5 pushed in by hand: the paired check
/// skipped; the stop switch ignored; an answered question taken again; the whole body sent to the model; the seen
/// ids forgotten (a resend becomes a new question).
fn day(seed: u64, broken: u8) -> (Vec<String>, Vec<u64>) {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut bad = vec![];
    let mut shape = vec![];
    let mut devices = Devices::default();
    let phones: Vec<[u8; 32]> = (0..3).map(|k| { let mut p = [0u8; 32]; p[0] = k as u8 + 1; p[1] = (seed % 251) as u8; p }).collect();
    devices.allow(&phones[0], "Ali's Honor", 0).unwrap();
    if r.b(40) { devices.allow(&phones[1], "Ali's tablet", 0).unwrap(); shape.push(1); }
    let desk = AttuneDesk::open(None);
    // Ali's own things on the link (must never reach the model)
    desk.with(|l| {
        let _ = l.add_task("Call the crane yard", 0);
        let _ = l.add_receipt("Safety shoes ×4", "2,370.00", "Site materials", Some(SECRETS[1].into()), 0);
    });
    let fake = Fake { prompts: Mutex::new(vec![]), mode: Mutex::new(0) };
    let mut now = 1_000u64;
    let mut sent: HashMap<String, (String, Value)> = HashMap::new(); // id -> (question words, body)
    let mut from_unpaired: HashSet<String> = HashSet::new();
    let mut shown: HashMap<String, String> = HashMap::new(); // id -> the answer Attune got
    let mut n = 0;
    for _ in 0..(4 + r.u(14)) {
        let step = r.u(10);
        shape.push(step);
        now += r.u(40_000);
        match step {
            0..=2 => {
                // Attune sends a question (or the same one again after a dropped line)
                let again = !sent.is_empty() && r.b(25);
                let peer = if r.b(15) { shape.push(9); phones[2] } else if r.b(10) && devices.is_paired(&phones[1]) { phones[1] } else { phones[0] };
                let (id, body) = if again {
                    let k: Vec<&String> = sent.keys().collect();
                    let id = (*r.pick(&k)).clone();
                    (id.clone(), sent[&id].1.clone())
                } else {
                    n += 1;
                    let q = question(&mut r, &mut shape);
                    let mut body = json!({ "question": q });
                    if r.b(30) { body["files"] = json!([r.pick(&SECRETS)]); body["context"] = json!(r.pick(&SECRETS)); shape.push(7); }
                    (format!("q-{n}"), body)
                };
                let msg = json!({ "op": "send", "msg": { "v": 1, "kind": "ask_model", "id": id, "made": now, "body": body } });
                let paired = attune_allowed(&devices, &peer);
                if !paired { from_unpaired.insert(id.clone()); }
                if !paired && broken != 1 { continue; }
                if broken == 5 { desk.with(|l| l.seen.ids.clear()); }
                let on = desk.with(|l| l.rules.on);
                let out = desk.with(|l| l.handle_at(&msg, now));
                if !on {
                    if out != json!({ "refused": "link_off" }) { bad.push(format!("send while stopped answered {out}")); }
                    continue;
                }
                if out.get("refused").is_some() { if !body["question"].as_str().unwrap_or("").trim().is_empty() { bad.push(format!("refused {out}")); } continue; }
                if out["again"] != json!(sent.contains_key(&id)) { bad.push(format!("again wrong for {id}: {out}")); }
                if !paired { continue; }
                sent.entry(id.clone()).or_insert((body["question"].as_str().unwrap_or("").to_string(), body.clone()));
                if let Some(t) = out["answer"]["text"].as_str().filter(|_| out["answer"]["state"] == "answered") {
                    if let Some(old) = shown.insert(id.clone(), t.to_string()) { if old != t { bad.push(format!("two answers for {id}")); } }
                }
            }
            3..=5 => {
                // the engine has a moment: busy, off, nothing, or answers
                let mode = if r.b(25) { (1 + r.u(3)) as u8 } else { 0 };
                *fake.mode.lock().unwrap() = mode;
                shape.push(10 + mode as u64);
                let on = desk.with(|l| l.rules.on);
                if broken == 2 { desk.with(|l| l.rules.on = true); }
                if broken == 3 { desk.with(|l| for q in l.questions.iter_mut().filter(|q| q.state == QState::Answered) { q.state = QState::Waiting; }); }
                if broken == 4 { desk.with(|l| for q in l.questions.iter_mut() { if let Some((_, b)) = sent.get(&q.id) { q.question = b.to_string(); } }); }
                let before = fake.prompts.lock().unwrap().len();
                let got = answer_one(&desk, &fake, &|| now);
                if !on && (fake.prompts.lock().unwrap().len() > before || got.is_some()) { bad.push("answered while stopped".into()); }
                if mode == 1 || mode == 2 {
                    if let Some(id) = desk.with(|l| l.questions.iter().find(|q| q.state == QState::Waiting && !q.wait.is_empty()).map(|q| q.id.clone())) {
                        let a = desk.with(|l| l.answer_of(&id, now)).unwrap();
                        if a["text"] != BUSY_LINE { bad.push(format!("busy engine, Attune got {a}")); }
                    }
                }
            }
            6 | 7 => {
                // Attune asks for an answer
                let k: Vec<String> = sent.keys().cloned().collect();
                if k.is_empty() { continue; }
                let id = r.pick(&k).clone();
                let on = desk.with(|l| l.rules.on);
                let out = desk.with(|l| l.handle_at(&json!({ "op": "answer", "id": id }), now));
                if !on { if out != json!({ "refused": "link_off" }) { bad.push("answer while stopped".into()); } continue; }
                match out["state"].as_str() {
                    Some("answered") | Some("failed") => {
                        let t = out["text"].as_str().unwrap().to_string();
                        if let Some(old) = shown.insert(id.clone(), t.clone()) { if old != t { bad.push(format!("two answers for {id}")); } }
                    }
                    Some("writing") => {
                        let q = desk.with(|l| l.questions.iter().find(|q| q.id == id).cloned()).unwrap();
                        if now - q.got >= BUSY_AFTER_MS { bad.push("past the limit but not busy".into()); }
                    }
                    Some("busy") => if out["text"] != BUSY_LINE { bad.push("busy without the line".into()); },
                    _ => bad.push(format!("answer op: {out}")),
                }
            }
            8 => { let on = !desk.with(|l| l.rules.on); desk.with(|l| l.rules.on = on); shape.push(20 + on as u64); }
            _ => { if r.b(50) && devices.remove(&hex(&phones[1])) { shape.push(30); } }
        }
    }
    // the end of the day: the engine is free and the link on: every question is answered, once
    *fake.mode.lock().unwrap() = 0;
    desk.with(|l| l.rules.on = true);
    for _ in 0..(sent.len() * 3 + 3) { if broken != 3 { answer_one(&desk, &fake, &|| now); } else { desk.with(|l| for q in l.questions.iter_mut().filter(|q| q.state == QState::Answered) { q.state = QState::Waiting; }); answer_one(&desk, &fake, &|| now); } }
    let qs = desk.with(|l| l.questions.clone());
    for id in sent.keys() {
        match qs.iter().filter(|q| &q.id == id).count() {
            1 => {}
            c => bad.push(format!("{id} is {c} questions")),
        }
    }
    for q in &qs {
        if from_unpaired.contains(&q.id) && !sent.contains_key(&q.id) { bad.push(format!("{} came from a phone that isn't paired", q.id)); }
        if !matches!(q.state, QState::Answered | QState::Failed) { bad.push(format!("{} lost ({:?})", q.id, q.state)); }
        if q.asks > 1 { bad.push(format!("{} asked {} times", q.id, q.asks)); }
        if let Some(old) = shown.get(&q.id) { if old != &q.answer { bad.push(format!("{} changed its answer", q.id)); } }
    }
    // what the model saw: only the instructions and the question's words, and each question once
    let mut asked: HashMap<String, u32> = HashMap::new();
    for p in fake.prompts.lock().unwrap().iter() {
        if p.len() != 2 || p[0].role != "system" || p[0].content != ATTUNE_SYSTEM || p[1].role != "user" { bad.push("prompt shape".into()); continue; }
        let u = &p[1].content;
        if SECRETS.iter().any(|s| u.contains(s)) || u.contains("Call the crane yard") || u.contains("Safety shoes") { bad.push(format!("Ali's things in the prompt: {u}")); }
        if !sent.values().any(|(q, _)| q.trim().chars().take(QUESTION_MAX).collect::<String>() == *u) { bad.push(format!("not a question's words: {u}")); }
        *asked.entry(u.clone()).or_default() += 1;
    }
    let mut per_q: HashMap<String, u32> = HashMap::new();
    for (q, _) in sent.values() { *per_q.entry(q.trim().to_string()).or_default() += 1; }
    for (u, c) in asked { if c > per_q.get(&u).copied().unwrap_or(0) { bad.push(format!("asked {c} times: {u}")); } }
    (bad, shape)
}

fn run(seed: u64, n: u64, broken: u8) -> (usize, f64) {
    let mut fails = 0;
    let mut shapes = HashSet::new();
    for d in 0..n {
        let (bad, shape) = day(seed.wrapping_add(d), broken);
        if !bad.is_empty() { fails += 1; if broken == 0 && fails <= 5 { eprintln!("day {d}: {bad:?}"); } }
        shapes.insert(shape);
    }
    (fails, shapes.len() as f64 / n as f64)
}

#[test]
fn attune_answers_generated() {
    let n = std::env::var("ATA_N").ok().and_then(|v| v.parse().ok()).unwrap_or(2_500);
    let seed = std::env::var("ATA_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(20_261_210);
    let (fails, shapes) = run(seed, n, 0);
    eprintln!("attune answers: {n} days (seed {seed}), {fails} failures, shapes {:.0}%", shapes * 100.0);
    assert_eq!(fails, 0);
    assert!(shapes >= 0.6, "{shapes}");
}

#[test]
fn broken_versions_are_caught() {
    for b in 1..=5 {
        let (fails, _) = run(4242, 600, b);
        eprintln!("broken {b}: {fails} failing days");
        assert!(fails > 0, "broken version {b} not caught");
    }
}

#[test]
fn one_question_end_to_end() {
    let desk = AttuneDesk::open(None);
    let fake = Fake { prompts: Mutex::new(vec![]), mode: Mutex::new(1) };
    let send = json!({ "op": "send", "msg": { "v": 1, "kind": "ask_model", "id": "q-1", "made": 5, "body": { "question": "  ازاي اكتب ايميل اعتذار؟ ", "files": [SECRETS[0]] } } });
    let out = desk.with(|l| l.handle_at(&send, 1_000));
    assert_eq!(out, json!({ "got": "q-1", "again": false, "answer": { "id": "q-1", "state": "writing" } }));
    // the engine is busy: Attune is told so; the question waits
    assert_eq!(answer_one(&desk, &fake, &|| 2_000), None);
    assert_eq!(desk.with(|l| l.handle_at(&json!({ "op": "answer", "id": "q-1" }), 2_000)), json!({ "id": "q-1", "state": "busy", "text": BUSY_LINE }));
    *fake.mode.lock().unwrap() = 0;
    assert_eq!(answer_one(&desk, &fake, &|| 3_000), Some("q-1".into()));
    assert_eq!(fake.prompts.lock().unwrap()[0][1].content, "ازاي اكتب ايميل اعتذار؟");
    // a resend gets the stored answer; the model is not asked again
    let out = desk.with(|l| l.handle_at(&send, 4_000));
    assert_eq!(out["again"], true);
    assert_eq!(out["answer"], json!({ "id": "q-1", "state": "answered", "text": "ANSWER[23]" }));
    assert_eq!(answer_one(&desk, &fake, &|| 5_000), None);
    assert_eq!(fake.prompts.lock().unwrap().len(), 1);
    // the stop switch: nothing answered, every request refused
    desk.with(|l| l.rules.on = false);
    assert_eq!(desk.with(|l| l.handle_at(&json!({ "op": "answer", "id": "q-1" }), 6_000)), json!({ "refused": "link_off" }));
    // the Settings list shows it with a count
    desk.with(|l| l.rules.on = true);
    let v = desk.view();
    assert_eq!((v["answered"].as_u64(), v["questions"][0]["answer"].as_str()), (Some(1), Some("ANSWER[23]")));
    // past the limit with no answer yet: the busy line
    let send2 = json!({ "op": "send", "msg": { "v": 1, "kind": "ask_model", "id": "q-2", "made": 9, "body": { "question": "hi" } } });
    desk.with(|l| l.handle_at(&send2, 10_000));
    assert_eq!(desk.with(|l| l.answer_of("q-2", 10_000 + BUSY_AFTER_MS)).unwrap()["text"], BUSY_LINE);
}
