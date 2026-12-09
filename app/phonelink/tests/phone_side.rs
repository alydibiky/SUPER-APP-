//! The phone app's side (U5–U7) against a pretend laptop that behaves like the real one (`phone_app.rs`):
//! never does the same id twice, answers in the same chat, writes voice notes, sends libraries in pieces.
//! Each case is a random day: questions in old and new chats, voice notes, no signal, a reply lost after the
//! laptop already did the work, a busy laptop, the phone restarted, libraries kept.
//! Checked: every question answered exactly once and shown in the right chat; every voice note written once with
//! its lines back; kept libraries equal the laptop's, and the phone's own search finds the planted page; nothing
//! lost over a restart. PS_N (default 2,500; 10,000 for the full run), PS_SEED for a held-out set.
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;
use superapp_phonelink::offline::{Passage, SavedChat, Turn};
use superapp_phonelink::phone_side::{pump, Line, PhoneCore};
use superapp_phonelink::queue::Seen;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn chance(&mut self, pct: u64) -> bool { self.u(100) < pct }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Net { Up, Down, LoseReply, Busy }

struct Laptop {
    chats: Vec<SavedChat>,
    seen: Seen,
    work: HashMap<String, u32>,
    recs: HashMap<String, (String, u32)>, // rec -> (phone id, polls until done)
    voice_work: HashMap<String, u32>,
    libs: Vec<(String, String, Vec<Passage>)>,
    net: Net,
    next_chat: u32,
}

const WORDS: &[&str] = &["الونش", "الحمل", "طن", "boom", "Liebherr", "رجول", "outrigger", "٤٨", "48", "الخطاف", "مش", "كام", "crane", "site"];

impl Laptop {
    fn handle(&mut self, body: &Value) -> Result<Vec<Value>, String> {
        if self.net == Net::Down { return Err("no line".into()); }
        let t = body["t"].as_str().unwrap_or("");
        let out = match t {
            "sync" => {
                // like phone_app.rs: the libraries the phone names (none named: the laptop's ticks, here none)
                let want: Vec<String> = body["libs"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect();
                let libs: Vec<Value> = self.libs.iter().filter(|(_, n, _)| want.contains(n)).map(|(_, n, ps)| json!({"name": n, "passages": ps})).collect();
                vec![json!({ "saved": {"updated_ms": 0, "chats": self.chats, "libs": libs}, "libraries": self.libs.iter().map(|l| &l.1).collect::<Vec<_>>() })]
            }
            "ask" => {
                let id = body["id"].as_str().unwrap().to_string();
                if !self.seen.take(&id) {
                    vec![match self.seen.result(&id) { Some(r) => serde_json::from_str(r).unwrap(), None => json!({"error": "working"}) }]
                } else if self.net == Net::Busy {
                    self.seen.ids.retain(|(x, _)| x != &id);
                    vec![json!({"ev": {"Error": {"code": "busy"}}})]
                } else {
                    let chat = match body["chat"].as_str() {
                        Some(c) if self.chats.iter().any(|x| x.id == c) => c.to_string(),
                        Some(_) => { self.seen.ids.retain(|(x, _)| x != &id); return Ok(vec![json!({"error": "not_found"})]); }
                        None => { self.next_chat += 1; let c = format!("c{}", self.next_chat); self.chats.push(SavedChat { id: c.clone(), title: "t".into(), updated_ms: 0, turns: vec![] }); c }
                    };
                    *self.work.entry(id.clone()).or_default() += 1;
                    let q = body["text"].as_str().unwrap().to_string();
                    let answer = format!("answer to {q}");
                    let c = self.chats.iter_mut().find(|x| x.id == chat).unwrap();
                    c.turns.push(Turn { who: "you".into(), text: q });
                    c.turns.push(Turn { who: "app".into(), text: answer.clone() });
                    let r = json!({"done": true, "chat": chat, "answer": answer});
                    self.seen.finish(&id, &r.to_string());
                    vec![json!({"ev": "piece"}), r]
                }
            }
            "voice" => {
                let id = body["id"].as_str().unwrap().to_string();
                if !self.seen.take(&id) {
                    vec![match self.seen.result(&id) { Some(r) => serde_json::from_str(r).unwrap(), None => json!({"error": "working"}) }]
                } else {
                    *self.voice_work.entry(id.clone()).or_default() += 1;
                    let rec = format!("r{}", self.recs.len());
                    self.recs.insert(rec.clone(), (id.clone(), 1 + (id.len() as u32 % 3)));
                    let r = json!({"voice": rec, "state": "waiting"});
                    self.seen.finish(&id, &r.to_string());
                    vec![r]
                }
            }
            "result" => {
                let rec = body["voice"].as_str().unwrap();
                match self.recs.get_mut(rec) {
                    None => vec![json!({"error": "not_found"})],
                    Some((pid, left)) if *left == 0 => vec![json!({"result": {"voice": rec, "state": "done", "lines": [{"start": 0.0, "end": 1.0, "text": format!("written {pid}"), "sure": true}]}})],
                    Some((_, left)) => { *left -= 1; vec![json!({"result": {"voice": rec, "state": "reading", "lines": []}})] }
                }
            }
            _ => vec![json!({"error": "not_yet"})],
        };
        if self.net == Net::LoseReply { return Err("line dropped".into()); }
        Ok(out)
    }
}

fn passage(r: &mut R, book: &str, page: usize) -> Passage {
    let n = 3 + r.u(6) as usize;
    let words: Vec<String> = (0..n).map(|_| WORDS[r.u(WORDS.len() as u64) as usize].to_string()).collect();
    let text = words.join(" ");
    Passage { book: book.into(), page: page.to_string(), words: superapp_phonelink::offline::words(&text), text }
}

fn one(seed: u64, shapes: &mut std::collections::HashSet<String>) -> Result<(), String> {
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let dir = std::env::temp_dir().join(format!("ps_{seed}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let mut lap = Laptop { chats: vec![], seen: Seen::default(), work: HashMap::new(), recs: HashMap::new(), voice_work: HashMap::new(), libs: vec![], net: Net::Up, next_chat: 0 };
    // the laptop's libraries; one has a planted page the phone must find
    for l in 0..1 + r.u(3) {
        let n = r.u(30) as usize;
        let mut ps: Vec<Passage> = (0..n).map(|i| passage(&mut r, &format!("Book {l}"), i + 1)).collect();
        if l == 0 { let t = "Liebherr LTM 1100 torque 610 Nm"; ps.push(Passage { book: "Manual".into(), page: "187".into(), words: superapp_phonelink::offline::words(t), text: t.into() }); }
        lap.libs.push((format!("Library {l}"), format!("Library {l}"), ps));
    }
    let lap = Mutex::new(lap);
    let mut core = Mutex::new(PhoneCore::open(&dir));
    let mut now = 1_000_000u64;
    let mut asked: Vec<(String, Option<String>)> = vec![]; // phone id, chat it was asked in (if known)
    let mut voices: Vec<String> = vec![];
    let mut kept = vec![];
    let mut shape = String::new();
    let steps = 4 + r.u(16);
    for _ in 0..steps {
        let net = match r.u(10) { 0 | 1 => Net::Down, 2 => Net::LoseReply, 3 => Net::Busy, _ => Net::Up };
        lap.lock().unwrap().net = net;
        let act = r.u(6);
        shape.push(match net { Net::Up => 'u', Net::Down => 'd', Net::LoseReply => 'l', Net::Busy => 'b' });
        shape.push(char::from(b'0' + act as u8));
        match act {
            0 | 1 => {
                // a question: in an old chat (from the phone's copy) or a new one
                let chats = core.lock().unwrap().saved.chats.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
                let chat = if !chats.is_empty() && r.chance(60) { Some(chats[r.u(chats.len() as u64) as usize].clone()) } else { None };
                let text = format!("{} {}  q{}", WORDS[r.u(WORDS.len() as u64) as usize], if r.chance(30) { "\n" } else { "" }, asked.len());
                if let Some(id) = core.lock().unwrap().ask(&text, chat.as_deref(), now) { asked.push((id, chat)); }
            }
            2 => {
                let bytes: Vec<u8> = (0..1 + r.u(4000)).map(|i| (i % 251) as u8).collect();
                let name = ["PTT-20261208-WA0003.opus", "Site call.m4a", "  ", "a/b:c?.mp3", "ملاحظة.ogg"][r.u(5) as usize];
                voices.push(core.lock().unwrap().add_voice(name, &bytes, now).map_err(|e| e.to_string())?);
            }
            3 => {
                let there = core.lock().unwrap().mine.libs_there.clone();
                if let Some((id, _)) = there.get(r.u(there.len().max(1) as u64) as usize) { let ok = core.lock().unwrap().keep_lib(id); if ok && !kept.contains(id) { kept.push(id.clone()); } }
            }
            4 => {
                // the phone app was closed and opened again: everything comes back from its files
                let before = { let c = core.lock().unwrap(); (c.mine.clone(), c.queue.clone(), c.saved.clone()) };
                core = Mutex::new(PhoneCore::open(&dir));
                let after = { let c = core.lock().unwrap(); (c.mine.clone(), c.queue.clone(), c.saved.clone()) };
                if before != after { return Err("lost something over a restart".into()); }
            }
            _ => {}
        }
        let calls = std::cell::Cell::new(0u32);
        let line = rt.block_on(pump(&core, now, 60_000, |b| { calls.set(calls.get() + 1); let o = lap.lock().unwrap().handle(&b); async move { o } }));
        if net == Net::Down && line == Line::Connected { return Err("says connected with no line".into()); }
        // a round that sent nothing must not say "no line" (the screen would show "not reachable" between syncs)
        if (calls.get() == 0) != (line == Line::Quiet) { return Err(format!("{} calls but {line:?}", calls.get())); }
        now += r.u(120_000);
    }
    shapes.insert(shape);
    // then a good line for a while: everything must arrive
    lap.lock().unwrap().net = Net::Up;
    for _ in 0..60 {
        now += 6 * 60_000;
        rt.block_on(pump(&core, now, 60_000, |b| { let o = lap.lock().unwrap().handle(&b); async move { o } }));
    }
    let c = core.lock().unwrap();
    let l = lap.lock().unwrap();
    if c.waiting() != 0 { return Err(format!("{} still waiting", c.waiting())); }
    for (id, chat) in &asked {
        let n = l.work.get(id).copied().unwrap_or(0);
        if n != 1 { return Err(format!("question {id} done {n} times on the laptop")); }
        let a = c.mine.asks.iter().find(|a| &a.id == id).unwrap();
        let ans = a.answer.as_deref().ok_or("no answer")?;
        if ans != format!("answer to {}", a.text) { return Err(format!("wrong answer {ans}")); }
        if let Some(ch) = chat { if a.chat.as_deref() != Some(ch.as_str()) { return Err("answered in another chat".into()); } }
        let saved = c.saved.chats.iter().find(|x| Some(&x.id) == a.chat.as_ref()).ok_or("chat not saved")?;
        if !saved.turns.iter().any(|t| t.who == "app" && t.text == ans) { return Err("answer not in the saved chat".into()); }
    }
    // the phone's chats are the laptop's (one chat, like Claude)
    if c.saved.chats != l.chats { return Err("phone copy differs from the laptop".into()); }
    for v in &voices {
        let mine = c.mine.voices.iter().find(|x| &x.id == v).ok_or("voice gone")?;
        if mine.state != "done" { return Err(format!("voice {} {}", v, mine.state)); }
        if l.voice_work.get(v).copied().unwrap_or(0) != 1 { return Err("voice note written twice".into()); }
        if mine.lines.first().and_then(|x| x["text"].as_str()) != Some(&format!("written {v}")) { return Err("wrong lines".into()); }
    }
    for id in &kept {
        let (_, name, ps) = l.libs.iter().find(|x| &x.0 == id).unwrap();
        let got = c.saved.libs.iter().find(|x| &x.name == name).ok_or("library not kept")?;
        if &got.passages != ps { return Err(format!("library {name}: {} of {} passages", got.passages.len(), ps.len())); }
        if id == "Library 0" && !c.search("torque of the LTM 1100", Some(name)).iter().any(|h| h.page == "187") { return Err("search can't find page 187".into()); }
    }
    drop(c);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

fn run(from: u64, n: u64) -> (u64, Vec<(u64, String)>, f64) {
    let mut shapes = std::collections::HashSet::new();
    let mut bad = vec![];
    for s in from..from + n {
        if let Err(e) = one(s, &mut shapes) { bad.push((s, e)); }
    }
    (n - bad.len() as u64, bad, shapes.len() as f64 / n as f64)
}

#[test]
fn phone_days_with_a_bad_line() {
    let n: u64 = std::env::var("PS_N").ok().and_then(|x| x.parse().ok()).unwrap_or(2_500);
    let seed: u64 = std::env::var("PS_SEED").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    let (ok, bad, shapes) = run(seed, n);
    println!("phone days: {ok}/{n} right, {:.1} % different shapes, first wrong: {:?}", shapes * 100.0, bad.first());
    assert!(bad.is_empty(), "{:?}", &bad[..bad.len().min(3)]);
    assert!(shapes >= 0.6);
}

#[test]
fn small_rules() {
    let dir = std::env::temp_dir().join(format!("ps_rules_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut c = PhoneCore::open(&dir);
    assert_eq!(c.ask("   \n ", None, 1), None, "an empty question is not sent");
    assert_eq!(c.add_voice("x.m4a", &[], 1), Err("empty"));
    assert_eq!(c.add_voice("x.m4a", &vec![0u8; superapp_phonelink::phone_side::MAX_VOICE + 1], 1), Err("too_big"));
    let id = c.ask("كام طن على الخطاف؟", None, 5).unwrap();
    assert_eq!(c.chats()[0]["waiting"], true, "a new chat shows at once, waiting");
    assert_eq!(c.chat(&id)[0]["text"], "كام طن على الخطاف؟");
    // a damaged file is put aside, not lost
    drop(c);
    std::fs::write(dir.join("queue.json"), "{broken").unwrap();
    let c = PhoneCore::open(&dir);
    assert!(dir.join("queue.bad").exists());
    assert_eq!(c.waiting(), 0);
    assert_eq!(c.mine.asks.len(), 1, "the other files still open");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The phone keeps one word index (Task 19); it must never answer from libraries that changed (2026-12-09).
#[test]
fn the_index_follows_the_libraries() {
    use superapp_phonelink::offline::words;
    let dir = std::env::temp_dir().join(format!("sa_phone_index_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut c = PhoneCore::open(&dir);
    let lib = |name: &str, text: &str| json!({"name": name, "passages": [{"book": "Manual", "page": "7", "text": text, "words": words(text)}]});
    let sync = |libs: Vec<Value>, names: Vec<&str>| vec![json!({"saved": {"updated_ms": 0, "chats": [], "libs": libs}, "libraries": names})];
    assert!(c.on_sync(sync(vec![lib("A", "outrigger pressure 210 bar")], vec!["A"]), 1));
    assert_eq!(c.search("outrigger", None).len(), 1);
    // a new copy of A with other words: the old words are gone, the new ones are found
    assert!(c.on_sync(sync(vec![lib("A", "boom angle 65 degrees")], vec!["A"]), 2));
    assert!(c.search("outrigger", None).is_empty(), "answered from the old index");
    assert_eq!(c.search("boom angle", None)[0].page, "7");
    c.drop_lib("A");
    assert!(c.search("boom", None).is_empty(), "a removed library is still searched");
    let _ = std::fs::remove_dir_all(&dir);
}
