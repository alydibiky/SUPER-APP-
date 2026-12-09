//! Connections (Ali's OK U1–U9, 2026-12-09): the rules in `connections.rs`, checked against a separate small model
//! written here. 10,000 random days of use (connect, allow/stop sending, disconnect, press Send, edit the email by
//! one letter or one invisible mark, the helper trying to send, a new day, the app reopened) must give the same
//! answer from both, and the safety promises must hold after every step:
//! - nothing is ever sent without Ali's press on that exact email, and one press sends once (U6, AF1);
//! - connecting gives reading only; sending rights are asked only while sending is allowed (U3, CN4);
//! - Disconnect removes the key, and a removed key means not connected after a restart (U7).
//! CONN_N (default 2,500), CONN_SEED (held-out: another seed).

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex};
use superapp_desktop_lib::connections::*;

#[derive(Clone, Default)]
struct Keys(Arc<Mutex<HashSet<String>>>);
impl KeyStore for Keys {
    fn has(&self, app: &str) -> bool { self.0.lock().unwrap().contains(app) }
    fn remove(&mut self, app: &str) { self.0.lock().unwrap().remove(app); }
}

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T { &xs[self.u(xs.len() as u64) as usize] }
}

const IDS: [&str; 5] = ["onedrive", "gmail", "outlook", "drive", "whatsapp"];
const TO: [&str; 5] = ["samir@deltasteel.example", "م. سمير <samir@deltasteel.example>", "accounts@nilecement.example", "  hossam@sokhna.example ", "+20 100 555 0147"];
const SUBJ: [&str; 5] = ["Quote Q-2026-0147: Terex AC 100, 17–22 Dec", "عرض سعر ونش ٣٥٠ طن", "Invoice INV-2026-0311", "Re: موعد المعاينة 🏗️", "Quote  Q-2026-0147\u{200F}"];
const TEXT: [&str; 5] = [
    "Dear Eng. Samir,\nTotal 313,745.10 EGP including VAT; deposit 94,123.53 EGP.",
    "السلام عليكم،\nالإجمالي ٣١٣٬٧٤٥٫١٠ جنيه شامل الضريبة.",
    "Please find the invoice attached.\r\nBest regards",
    "مرفق عرض السعر Q-2026-0147 for the AC 100",
    "ok",
];
const FILES: [&str; 3] = ["Q-2026-0147.pdf", "INV-2026-0311.pdf", "rates.xlsx"];

fn card(r: &mut R, app: &str) -> Card {
    Card {
        app: app.into(),
        from: if r.u(2) == 0 { "you@gmail.com".into() } else { "ali@company.example".into() },
        to: (0..1 + r.u(2)).map(|_| r.pick(&TO).to_string()).collect(),
        subject: r.pick(&SUBJ).to_string(),
        text: r.pick(&TEXT).to_string(),
        files: (0..r.u(3)).map(|_| r.pick(&FILES).to_string()).collect(),
    }
}

/// One small change Ali (or the AI) makes after pressing Send. Every one must need a new press.
fn change(r: &mut R, c: &mut Card) -> &'static str {
    match r.u(8) {
        0 => { c.text.push('\u{200F}'); "invisible mark" }
        1 => { c.text = c.text.replacen('3', "8", 1) + if c.text.contains('3') { "" } else { "." }; "one digit" }
        2 => { c.subject.push(' '); "trailing space" }
        3 => { c.to.push("someone.else@example.com".into()); "another person" }
        4 => { if c.files.pop().is_none() { c.files.push("rates.xlsx".into()); } "attachment" }
        5 => { c.from = format!("{}x", c.from); "from account" }
        6 => { c.text = c.text.replace('٣', "3") + if c.text.contains('٣') { "" } else { "!" }; "Eastern digit" }
        _ => { c.app = if c.app == "gmail" { "outlook".into() } else { "gmail".into() }; "other app" }
    }
}

/// The model: the rules as Ali agreed them, written again in the simplest way.
#[derive(Default)]
struct Model { st: BTreeMap<String, State>, pressed: Option<(String, Card)>, sent: Vec<String> }
fn reads(id: &str) -> bool { id != "whatsapp" }

fn one(seed: u64, shapes: &mut HashSet<String>) -> Result<(), String> {
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let dir = std::env::temp_dir().join(format!("sa_conn_{}_{seed}", std::process::id()));
    let file = dir.join("connections.json");
    let _ = std::fs::remove_dir_all(&dir);
    let keys = Keys::default();
    let mut c = Connections::open(Some(file.clone()), Box::new(keys.clone()));
    let mut m = Model::default();
    let mut day = 9u32;
    let mut shape = vec![];
    for step in 0..(6 + r.u(20)) {
        let id = *r.pick(&IDS);
        let what = r.u(12);
        match what {
            0 | 1 => { // the sign-in worked (or a key is missing)
                let key = r.u(5) != 0;
                if key { keys.0.lock().unwrap().insert(id.into()); }
                let got = c.connected(id);
                let want = if !keys.has(id) { Err("no_key") } else { let s = m.st.entry(id.into()).or_insert(State::Reading); Ok(*s) };
                if got != want { return Err(format!("step {step}: connect {id}: {got:?} vs {want:?}")); }
                shape.push(if key { "connect" } else { "connect-nokey" });
            }
            2 | 3 => {
                let on = r.u(3) != 0;
                let got = c.allow_sending(id, on);
                let cur = m.st.get(id).copied().unwrap_or_default();
                let want = if cur == State::Off { Err("not_connected") } else { m.st.insert(id.into(), if on { State::Sending } else { State::Reading }); if !on { m.pressed = None; } Ok(if on { State::Sending } else { State::Reading }) };
                if got != want { return Err(format!("step {step}: sending {on} {id}: {got:?} vs {want:?}")); }
                shape.push(if on { "allow" } else { "stop" });
            }
            4 => {
                c.disconnect(id);
                m.st.remove(id);
                if m.pressed.as_ref().is_some_and(|(a, _)| a == id) { m.pressed = None; }
                if keys.has(id) { return Err("disconnect left the key".into()); }
                shape.push("disconnect");
            }
            5 | 6 | 7 => { // press Send, maybe change the email, then the helper tries to send it
                let mut k = card(&mut r, id);
                let got = c.press_send(&k);
                let may_send = m.st.get(id) == Some(&State::Sending);
                let want = if !may_send { Err("sending_off") } else if k.to.iter().all(|t| t.trim().is_empty()) { Err("no_one_to_send_to") } else { m.pressed = Some((id.into(), k.clone())); Ok(()) };
                if got != want { return Err(format!("step {step}: press {id}: {got:?} vs {want:?}")); }
                let changed = if r.u(3) == 0 { Some(change(&mut r, &mut k)) } else { None };
                let tries = 1 + r.u(2);
                for t in 0..tries {
                    let got = c.take_approval(&k, &format!("2026-12-{day:02}"));
                    let ok_state = m.st.get(&k.app) == Some(&State::Sending);
                    let want = if !ok_state { m.pressed = None; Err("sending_off") } else {
                        match m.pressed.take() {
                            Some((a, p)) if a == k.app && p == k => { m.sent.push(k.subject.clone()); Ok(()) }
                            Some(x) => { m.pressed = Some(x); Err("changed_since_ok") }
                            None => Err("not_pressed"),
                        }
                    };
                    if got != want { return Err(format!("step {step}: send try {t} ({changed:?}) {id}: {got:?} vs {want:?}")); }
                    // the promise itself, whatever the model says: a send never goes after a change, and never twice
                    if got.is_ok() && (changed.is_some() && changed != Some("other app") || t > 0) { return Err(format!("sent after {changed:?}, try {t}")); }
                }
                shape.push(match (changed, may_send) { (Some(ch), true) => ch, (None, true) => "send", (_, false) => "send-off" });
            }
            8 => { c.record_read(id, 1 + r.u(20) as u32, &format!("2026-12-{day:02}")); shape.push("read"); }
            9 => { day += 1; shape.push("new day"); }
            10 => { // the app is closed and opened again; sometimes a key was removed outside the app
                if r.u(3) == 0 { keys.0.lock().unwrap().remove(id); m.st.remove(id); if m.pressed.as_ref().is_some_and(|(a, _)| a == id) { m.pressed = None; } }
                c = Connections::open(Some(file.clone()), Box::new(keys.clone()));
                m.pressed = None; // a press is never kept across a restart
                shape.push("reopen");
            }
            _ => { // what the chat offers (CN3)
                let act = *r.pick(&[Action::Read, Action::Draft, Action::Send, Action::SaveFile]);
                let st = m.st.get(id).copied().unwrap_or_default();
                let able = match act { Action::Read => reads(id), Action::Draft => id == "gmail", Action::SaveFile => id == "onedrive" || id == "drive", Action::Send => true };
                let want = if !able { Offer::CantDo } else if st == State::Off { Offer::Connect } else if matches!(act, Action::Send | Action::SaveFile) && st == State::Reading { Offer::AllowSending } else { Offer::Nothing };
                let got = c.offer(id, act);
                if got != want { return Err(format!("step {step}: offer {id} {act:?}: {got:?} vs {want:?}")); }
                shape.push("offer");
            }
        }
        // after every step: states, permissions asked, what may be done
        for a in IDS {
            let st = m.st.get(a).copied().unwrap_or_default();
            if c.state(a) != st { return Err(format!("step {step}: {a} is {:?}, model {st:?}", c.state(a))); }
            let sc = Connections::scopes(a, st);
            let send_scopes = app(a).unwrap().send;
            if st != State::Sending && sc.iter().any(|s| send_scopes.contains(s)) { return Err(format!("{a}: sending rights asked while {st:?}")); }
            if st == State::Off && !sc.is_empty() { return Err(format!("{a}: rights asked while not connected")); }
            for act in [Action::Read, Action::Draft, Action::Send, Action::SaveFile] {
                let may = c.may(a, act);
                if may == May::Yes && matches!(act, Action::Send | Action::SaveFile) { return Err(format!("{a}: {act:?} without asking")); }
                if st == State::Off && may != May::No("not_connected") { return Err(format!("{a}: {act:?} while not connected")); }
            }
        }
    }
    let today = format!("2026-12-{day:02}");
    let rows = c.view(&today);
    if rows.len() != 5 { return Err("five apps on the screen".into()); }
    // a shape = the order of the kinds of steps (the same steps in another order is another day of use)
    shapes.insert(shape.join(">"));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

fn run(seed: u64, n: u64) -> (u64, Vec<String>, usize) {
    let mut shapes = HashSet::new();
    let mut bad = vec![];
    for i in 0..n { if let Err(e) = one(seed.wrapping_add(i), &mut shapes) { bad.push(format!("case {i}: {e}")); } }
    (n, bad, shapes.len())
}

#[test]
fn ten_thousand_days_of_use() {
    let n = std::env::var("CONN_N").ok().and_then(|v| v.parse().ok()).unwrap_or(2_500);
    let seed = std::env::var("CONN_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(9_1209);
    let (n, bad, shapes) = run(seed, n);
    println!("connections: {n} cases, seed {seed}: {} wrong, {shapes} shapes ({} %)", bad.len(), shapes as u64 * 100 / n);
    assert!(bad.is_empty(), "{:#?}", &bad[..bad.len().min(5)]);
    assert!(shapes as u64 * 100 / n >= 60, "too few different shapes");
}

#[test]
fn small_rules() {
    let keys = Keys::default();
    let mut c = Connections::open(None, Box::new(keys.clone()));
    assert_eq!(c.connected("gmail"), Err("no_key"), "no sign-in, no connection");
    keys.0.lock().unwrap().insert("gmail".into());
    assert_eq!(c.connected("gmail"), Ok(State::Reading), "connecting gives reading only (CN4)");
    assert_eq!(Connections::scopes("gmail", State::Reading), vec!["gmail.readonly"]);
    assert_eq!(Connections::scopes("gmail", State::Sending), vec!["gmail.readonly", "gmail.send"]);
    assert_eq!(c.may("gmail", Action::Send), May::No("sending_off"));
    assert_eq!(c.offer("gmail", Action::Send), Offer::AllowSending);
    assert_eq!(c.offer("whatsapp", Action::Read), Offer::CantDo, "WhatsApp can't read (U1)");
    assert_eq!(c.offer("outlook", Action::Read), Offer::Connect);
    c.allow_sending("gmail", true).unwrap();
    assert_eq!(c.may("gmail", Action::Send), May::Ask, "sending always asks (U6)");
    let k = Card { app: "gmail".into(), from: "you@gmail.com".into(), to: vec!["samir@deltasteel.example".into()], subject: "Quote Q-2026-0147".into(), text: "Total 313,745.10 EGP".into(), files: vec!["Q-2026-0147.pdf".into()] };
    assert_eq!(c.take_approval(&k, "2026-12-09"), Err("not_pressed"));
    c.press_send(&k).unwrap();
    let mut k2 = k.clone();
    k2.text = "Total 318,745.10 EGP".into();
    assert_eq!(c.take_approval(&k2, "2026-12-09"), Err("changed_since_ok"), "one digit changed");
    assert_eq!(c.take_approval(&k, "2026-12-09"), Ok(()));
    assert_eq!(c.take_approval(&k, "2026-12-09"), Err("not_pressed"), "one press sends once");
    assert_eq!(c.view("2026-12-09")[1].today.sent, vec!["Quote Q-2026-0147"]);
    c.disconnect("gmail");
    assert!(!keys.has("gmail"), "Disconnect removes the key (U7)");
    assert_eq!(c.state("gmail"), State::Off);
}

/// The screen keeps its own copy of the five apps (to show them outside the app); it must be the same as here.
#[test]
fn the_screen_lists_the_same_apps() {
    let ts = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../src/connections.ts")).unwrap();
    for a in APPS {
        let line = ts.lines().find(|l| l.contains(&format!("A(\"{}\", \"{}\"", a.id, a.code))).unwrap_or_else(|| panic!("{} missing on the screen", a.id));
        let list = |xs: &[&str]| format!("[{}]", xs.iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(", "));
        let want = format!("A(\"{}\", \"{}\", \"{}\", \"{}\", \"{}\", \"{}\", {}, {}, {}", a.id, a.code, a.name, a.provider, a.helper, a.version, a.reads, list(a.read), list(a.send));
        assert!(line.contains(&want), "{}:\n screen {line}\n wants  {want}", a.id);
        // what follows the send list: ", drafts, files" (each false when left out)
        let rest = &line[line.find(&want).unwrap() + want.len()..];
        let rest = &rest[..rest.find(')').unwrap()];
        let flags: Vec<bool> = rest.split(',').map(str::trim).filter(|x| !x.is_empty()).map(|x| x == "true").collect();
        assert_eq!((flags.first().copied().unwrap_or(false), flags.get(1).copied().unwrap_or(false)), (a.drafts, a.files), "{} drafts/files", a.id);
    }
}
