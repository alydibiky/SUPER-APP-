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
    // photos and files (PF1–PF9): how many times each arrived small / in full, and with what
    small: HashMap<String, u32>,
    full: HashMap<String, u32>,
    photo_meta: HashMap<String, (String, String, u64, u64)>, // id -> (site, choice, n, i)
    files_back: HashMap<String, Vec<(String, String)>>,      // ask id -> files made (name, text)
    // D5 broken: a full photo (that has a smaller copy) or a big file sent away from home
    d5_broken: Vec<String>,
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
                    let mut r = json!({"done": true, "chat": chat, "answer": answer});
                    // B4: some answers made files; they come with the answer
                    if let Some(f) = self.files_back.get(&id) {
                        use base64::Engine;
                        r["files"] = json!(f.iter().map(|(n, t)| json!({"name": n, "data": base64::engine::general_purpose::STANDARD.encode(t)})).collect::<Vec<_>>());
                    }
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
            "photo" | "file" => {
                let id = body["id"].as_str().unwrap().to_string();
                let small = body["small"].as_bool().unwrap_or(false);
                let key = format!("{t}:{id}:{small}");
                if !self.seen.take(&key) {
                    vec![match self.seen.result(&key) { Some(r) => serde_json::from_str(r).unwrap(), None => json!({"error": "working"}) }]
                } else {
                    *(if small { &mut self.small } else { &mut self.full }).entry(id.clone()).or_default() += 1;
                    if t == "photo" {
                        self.photo_meta.insert(id.clone(), (body["site"].as_str().unwrap_or("").into(), body["choice"].as_str().unwrap_or("").into(), body["n"].as_u64().unwrap_or(0), body["i"].as_u64().unwrap_or(0)));
                    }
                    let mut r = json!({"got": if small { "small" } else { "full" }});
                    if body["choice"] == "ask" { r["note"] = json!("no_picture_model"); }
                    self.seen.finish(&key, &r.to_string());
                    vec![r]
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
    let mut lap = Laptop { chats: vec![], seen: Seen::default(), work: HashMap::new(), recs: HashMap::new(), voice_work: HashMap::new(), libs: vec![], net: Net::Up, next_chat: 0,
        small: HashMap::new(), full: HashMap::new(), photo_meta: HashMap::new(), files_back: HashMap::new(), d5_broken: vec![] };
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
    let mut photos: Vec<(String, String, String, u64, u64, bool)> = vec![]; // id, site, choice, n, i, has a smaller copy
    let mut files: Vec<String> = vec![];
    let mut backs: Vec<(String, String, String)> = vec![]; // ask id, name, text
    let mut shape = String::new();
    let steps = 4 + r.u(16);
    for _ in 0..steps {
        let net = match r.u(10) { 0 | 1 => Net::Down, 2 => Net::LoseReply, 3 => Net::Busy, _ => Net::Up };
        lap.lock().unwrap().net = net;
        let act = r.u(9);
        // U4/D5: home Wi-Fi or away, and now and then "Send all now on 4G"
        { let mut c = core.lock().unwrap(); c.set_way(if r.chance(40) { "wifi" } else { "tunnel" }); if r.chance(8) { c.send_all_now(now); } }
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
                if before != after {
                    // say exactly what differs, so a rare failure can be read from its message
                    let j = |v: &dyn erased::Ser| v.json();
                    let parts = [("mine", j(&before.0), j(&after.0)), ("queue", j(&before.1), j(&after.1)), ("saved", j(&before.2), j(&after.2))];
                    let (part, b, a) = parts.iter().find(|(_, b, a)| b != a).cloned().unwrap_or(("?", String::new(), String::new()));
                    let k = b.chars().zip(a.chars()).take_while(|(x, y)| x == y).count();
                    let near = |t: &str| t.chars().skip(k.saturating_sub(80)).take(200).collect::<String>();
                    return Err(format!("lost something over a restart: {part}: before …{}… after …{}…", near(&b), near(&a)));
                }
            }
            6 => {
                // a batch of site photos (S5); some can be made smaller (D5), some are big
                let k = 1 + r.u(4) as usize;
                let site = ["GC-15", " Ahmadi  GC-15 ", "موقع الأحمدي", "KOC-7"][r.u(4) as usize];
                let choice = ["ask", "report", "library", "save"][r.u(4) as usize];
                let batch: Vec<(String, Vec<u8>)> = (0..k).map(|i| (["IMG_2041.jpg", "  ", "pad/1.jpg", "صورة.png"][r.u(4) as usize].to_string(), vec![(i % 251) as u8 + 1; 50 + r.u(400) as usize])).collect();
                let ids = core.lock().unwrap().add_photos(&batch, site, choice, now).map_err(|e| e.to_string())?;
                let mut c = core.lock().unwrap();
                for (i, id) in ids.iter().enumerate() {
                    // the bytes above are not a real picture: give some photos a smaller copy and a big size, as a
                    // real 12 MP photo would have (the real shrinking is tested in `small_copy_of_a_real_photo`)
                    let shrink = r.chance(60);
                    let o = c.mine.outs.iter_mut().find(|o| &o.id == id).unwrap();
                    if shrink {
                        let f = format!("{}.small.jpg", o.file);
                        std::fs::write(&f, b"small").unwrap();
                        o.small = Some(f); o.small_bytes = 5;
                    }
                    if r.chance(50) { o.bytes = 2_000_000 + r.u(8_000_000); }
                    photos.push((id.clone(), superapp_phonelink::pairing::clean_text(site), choice.into(), k as u64, i as u64 + 1, shrink));
                }
                c.keep();
            }
            7 => {
                // a file picked or shared (PF6); some are over 5 MB
                let id = core.lock().unwrap().add_file(["KOC lifting permit.pdf", "Load chart 100t.pdf", "../x.docx", "تصريح.pdf"][r.u(4) as usize], &vec![7u8; 10 + r.u(300) as usize], now).map_err(|e| e.to_string())?;
                if r.chance(40) { let mut c = core.lock().unwrap(); c.mine.outs.iter_mut().find(|o| o.id == id).unwrap().bytes = 5_242_881 + r.u(10_000_000); c.keep(); }
                files.push(id);
            }
            8 => {
                // a question whose answer makes a file (B4)
                if let Some(id) = core.lock().unwrap().ask("Make the Al-Sayer quote", None, now) {
                    let made = vec![("Quote Q-2026-114.docx".to_string(), format!("docx {id}")), ("Quote Q-2026-114.pdf".to_string(), format!("pdf {id}"))];
                    for (n, t) in &made { backs.push((id.clone(), n.clone(), t.clone())); }
                    lap.lock().unwrap().files_back.insert(id.clone(), made);
                    asked.push((id, None));
                }
            }
            _ => {}
        }
        // D5: watch what goes out this round against what the phone may send now
        let (away, outs) = { let c = core.lock().unwrap(); (c.mine.way != "wifi" && !c.mine.all_now, c.mine.outs.clone()) };
        let calls = std::cell::Cell::new(0u32);
        let line = rt.block_on(pump(&core, now, 60_000, |b| {
            calls.set(calls.get() + 1);
            if away && matches!(b["t"].as_str(), Some("photo" | "file")) && b["small"] != true {
                let o = outs.iter().find(|o| Some(o.id.as_str()) == b["id"].as_str()).unwrap();
                if o.small.is_some() || o.bytes > superapp_phonelink::phone_side::WIFI_OVER { lap.lock().unwrap().d5_broken.push(o.id.clone()); }
            }
            let o = lap.lock().unwrap().handle(&b); async move { o } }));
        if net == Net::Down && line == Line::Connected { return Err("says connected with no line".into()); }
        // a round that sent nothing must not say "no line" (the screen would show "not reachable" between syncs)
        if (calls.get() == 0) != (line == Line::Quiet) { return Err(format!("{} calls but {line:?}", calls.get())); }
        now += r.u(120_000);
    }
    shapes.insert(shape);
    // then a good line for a while: everything must arrive
    lap.lock().unwrap().net = Net::Up;
    core.lock().unwrap().set_way("wifi"); // home: the originals and big files go now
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
    if !l.d5_broken.is_empty() { return Err(format!("sent in full away from home: {:?}", l.d5_broken)); }
    for (id, site, choice, n, i, shrink) in &photos {
        if l.full.get(id).copied().unwrap_or(0) != 1 { return Err(format!("photo {id} arrived in full {:?} times", l.full.get(id))); }
        let sm = l.small.get(id).copied().unwrap_or(0);
        if sm > 1 || (!shrink && sm != 0) { return Err(format!("photo {id}: smaller copy {sm} times")); }
        if l.photo_meta.get(id) != Some(&(site.clone(), choice.clone(), *n, *i)) { return Err(format!("photo {id}: batch data {:?}", l.photo_meta.get(id))); }
        let o = c.mine.outs.iter().find(|o| &o.id == id).unwrap();
        if o.state != "done" { return Err(format!("photo {id} {}", o.state)); }
        if choice == "ask" && o.note != "no_picture_model" { return Err("the picture-model note did not come back".into()); }
    }
    for id in &files {
        if l.full.get(id).copied().unwrap_or(0) != 1 || l.small.contains_key(id) { return Err(format!("file {id} arrived {:?} times", l.full.get(id))); }
    }
    for (ask, name, text) in &backs {
        let a = c.mine.asks.iter().find(|a| &a.id == ask).unwrap();
        let got: Vec<_> = c.backs(a.chat.as_deref().unwrap_or("")).into_iter().filter(|b| &b.ask == ask && &b.name == name).collect();
        if got.len() != 1 { return Err(format!("file {name} of {ask} kept {} times", got.len())); }
        if std::fs::read_to_string(&got[0].file).ok().as_deref() != Some(text.as_str()) { return Err("file kept wrong".into()); }
    }
    if c.mine.all_now { return Err("send-all-now left on with nothing waiting".into()); }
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

mod erased {
    pub trait Ser { fn json(&self) -> String; }
    impl<T: serde::Serialize> Ser for T { fn json(&self) -> String { serde_json::to_string(self).unwrap_or_default() } }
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

#[test]
fn small_copy_of_a_real_photo() {
    use superapp_phonelink::phone_side::{small_copy, SMALL_SIDE};
    // a real 12 MP-sized photo (4000 × 3000, JPEG quality 95) with detail, like a site photo
    let img = image::RgbImage::from_fn(4000, 3000, |x, y| image::Rgb([(x * 7 % 256) as u8, (y * 5 % 256) as u8, ((x ^ y) % 256) as u8]));
    let mut big = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut big, 95).encode_image(&img).unwrap();
    let (small, _) = small_copy(&big);
    let small = small.expect("a big photo gets a smaller copy");
    let back = image::load_from_memory(&small).unwrap();
    assert_eq!((back.width(), back.height()), (SMALL_SIDE, 1536), "long side 2048, same shape (4:3)");
    assert!(small.len() * 10 <= big.len() * 8, "at least 20 % smaller: {} vs {}", small.len(), big.len());
    // a PNG screenshot is read too
    let mut png = vec![];
    image::DynamicImage::ImageRgb8(img.clone()).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
    assert!(small_copy(&png).0.is_some());
    // already small: not made "smaller" (it would not save anything)
    let tiny = image::RgbImage::from_pixel(640, 480, image::Rgb([200, 180, 40]));
    let mut t = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut t, 60).encode_image(&tiny).unwrap();
    assert!(small_copy(&t).0.is_none());
    // not a picture (or one the phone can't read, e.g. HEIC): no copy, and the original goes on Wi-Fi only if big
    assert_eq!(small_copy(b"not a picture at all").0, None);
    assert_eq!(small_copy(&[]).0, None);
}

#[test]
fn photo_and_file_rules() {
    use superapp_phonelink::phone_side::MAX_FILE;
    let dir = std::env::temp_dir().join(format!("ps_photo_rules_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut c = PhoneCore::open(&dir);
    let p = |n: &str, k: usize| (n.to_string(), vec![1u8; k]);
    assert_eq!(c.add_photos(&[], "GC-15", "report", 1), Err("empty"));
    assert_eq!(c.add_photos(&[p("a.jpg", 10)], "   ", "report", 1), Err("no_site"), "PF1: the site name is typed once");
    assert_eq!(c.add_photos(&[p("a.jpg", 10)], "\u{200f} \u{2066}", "report", 1), Err("no_site"), "only invisible marks is no name");
    assert_eq!(c.add_photos(&[p("a.jpg", 10)], "GC-15", "print", 1), Err("bad_choice"));
    assert_eq!(c.add_photos(&[p("a.jpg", 10), p("b.jpg", 0)], "GC-15", "report", 1), Err("empty"));
    assert_eq!(c.add_photos(&[p("a.jpg", MAX_FILE + 1)], "GC-15", "report", 1), Err("too_big"), "PF9: 22 MB per photo");
    assert_eq!(c.waiting(), 0, "a refused batch keeps nothing");
    let ids = c.add_photos(&[p("a.jpg", 10), p("b.jpg", 10)], " GC-15 ", "library", 2).unwrap();
    assert_eq!(ids.len(), 2);
    assert_eq!(c.last_choice("GC-15").as_deref(), Some("library"), "S5: the last choice for that site");
    assert_eq!(c.last_choice("KOC-7"), None);
    let o = &c.mine.outs[1];
    assert_eq!((o.n, o.i, o.site.as_str(), o.choice.as_str()), (2, 2, "GC-15", "library"));
    assert_eq!(c.add_file("x.pdf", &vec![0u8; MAX_FILE + 1], 3), Err("too_big"));
    assert_eq!(c.add_file("x.pdf", &[], 3), Err("empty"));
    let f = c.add_file("C:\\Users\\Ali\\KOC permit.pdf", b"%PDF", 3).unwrap();
    assert_eq!(c.mine.outs.iter().find(|o| o.id == f).unwrap().name, "KOC permit.pdf", "only the file's own name");
    // D5: a file over 5 MB waits for Wi-Fi away from home; "Send all now" lets it go
    c.mine.outs.iter_mut().find(|o| o.id == f).unwrap().bytes = 6_000_000;
    c.set_way("tunnel");
    let mut sent = vec![];
    while let Some((id, _)) = c.next_send(10) { sent.push(id.clone()); c.on_reply(&id, Ok(vec![json!({"got": "full"})]), 10); }
    assert!(!sent.contains(&f) && sent.len() == 2, "the two small photos go, the big file waits");
    assert_eq!(c.wifi_waiting(), 1);
    c.send_all_now(11);
    assert_eq!(c.next_send(11).map(|x| x.0), Some(f.clone()));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Found by the 40,000-day hunt (4 days failed): when the line came back, a file kept for Wi-Fi was made ready in
/// memory only; after the app restarted it waited out its old retry time again. Now "line back" is saved at once.
#[test]
fn line_back_is_saved_for_what_waits_for_wifi() {
    let dir = std::env::temp_dir().join(format!("ps_lineback_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut c = PhoneCore::open(&dir);
    c.set_way("tunnel");
    let big = vec![7u8; (superapp_phonelink::phone_side::WIFI_OVER + 1) as usize];
    let id = c.add_file("Load chart 100t.pdf", &big, 1_000).unwrap();
    c.queue.failed(&id, 2_000); // the line dropped: try again later
    let later = c.queue.items.iter().find(|i| i.id == id).unwrap().next_ms;
    assert!(later > 3_000);
    c.online(3_000);
    drop(c);
    let c = PhoneCore::open(&dir);
    assert_eq!(c.queue.items.iter().find(|i| i.id == id).unwrap().next_ms, 3_000, "the restart keeps 'may go now'");
    let _ = std::fs::remove_dir_all(&dir);
}
