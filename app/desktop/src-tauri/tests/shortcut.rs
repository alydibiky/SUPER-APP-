//! Ali's K1 + Q1 (OK S1–S9): the shortcut's keys, the saved choice, "another program holds them", and the ask box's
//! own chats. Examples first, then generators:
//! - SK_N written keys (default 2,500; SK_N=10000 for the full run; SK_SEED for a held-out set), HARD: any order,
//!   other names (control, ctl, super, spacebar, KeyK, Digit3), any letter case, extra spaces / line breaks / tabs,
//!   invisible direction marks, a full-width ＋, Arabic and Persian digits, doubled keys, and broken ones
//!   (misspelt, F25, two keys, nothing but Ctrl). Every case: the right verdict, the same keys back, and the plugin
//!   can read what we give it.
//! - SK_OPS random runs of Change / Turn off / Turn on / Try again / restart while other programs take and free
//!   keys: the app never holds two shortcuts, never loses working keys to a refused change, and a restart reads
//!   back exactly the choice.

use std::collections::HashSet;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

use superapp_desktop_lib::ask_box::AskBox;
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::chats::{ChatStore, SavedTurn};
use superapp_desktop_lib::shortcut::{Keys, Registrar, ShortcutDesk, DEFAULT_KEYS};

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str { xs[self.u(xs.len() as u64) as usize] }
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_shortcut_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn examples() {
    let ok = |t: &str, want: &str| assert_eq!(Keys::parse(t).map(|k| k.text()), Ok(want.to_string()), "{t:?}");
    let no = |t: &str, code: &str| assert_eq!(Keys::parse(t).map(|k| k.text()), Err(code), "{t:?}");
    ok("Ctrl+Alt+Space", "Ctrl+Alt+Space");
    ok(" ctrl + alt + space ", "Ctrl+Alt+Space");
    ok("Alt+Control+SPACEBAR", "Ctrl+Alt+Space");
    ok("ControlLeft+AltLeft+Space", "Ctrl+Alt+Space");
    ok("Ctrl+Shift+Space", "Ctrl+Shift+Space"); // K4
    ok("Ctrl+Alt+KeyK", "Ctrl+Alt+K");
    ok("Ctrl+Shift+٣", "Ctrl+Shift+3");
    ok("Ctrl+F5", "Ctrl+F5");
    ok("Win+Ctrl+A", "Ctrl+Win+A");
    ok("Ctrl\u{200F}+Alt+\u{2067}Space\u{2069}", "Ctrl+Alt+Space");
    ok("Ctrl＋Alt＋Space", "Ctrl+Alt+Space");
    no("", "empty");
    no(" + ", "empty");
    no("Ctrl+Alt", "no_key");
    no("Space", "no_modifier");
    no("Shift+A", "no_modifier");
    no("Ctrl+Alt+Spcae", "unknown");
    no("Ctrl+F25", "unknown");
    no("Ctrl+A+B", "two_keys");
    no("Alt+Space", "windows_uses"); // K3: every window's menu
    no("Alt+F4", "windows_uses");
    no("Win+L", "windows_uses");
    no("Win+Shift+S", "windows_uses");
    no("Ctrl+Space", "apps_use"); // K2: Excel selects the column
    no("Ctrl+C", "apps_use");
    no("Alt+F", "apps_use");
    // what the plugin is given, and that it can read it
    for (t, p) in [("Ctrl+Alt+Space", "Control+Alt+Space"), ("Ctrl+Alt+K", "Control+Alt+KeyK"), ("Ctrl+Shift+3", "Control+Shift+Digit3"), ("Ctrl+Win+F12", "Control+Super+F12")] {
        let k = Keys::parse(t).unwrap();
        assert_eq!(k.plugin(), p);
        assert!(tauri_plugin_global_shortcut::Shortcut::from_str(&k.plugin()).is_ok(), "{p}");
    }
}

// ---- the written-keys generator ----

const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// The rule, written as a table (not the app's code): what Windows and other programs already use.
fn verdict(ctrl: bool, alt: bool, shift: bool, win: bool, key: &str) -> Result<(), &'static str> {
    let short = key.len() == 1 || key == "Space"; // a letter, a digit or Space
    match (ctrl, alt, shift, win) {
        (false, false, _, false) => Err("no_modifier"),
        (false, false, _, true) => Err("windows_uses"),  // Win (+Shift) + anything: Windows' own
        (true, false, _, true) | (false, true, _, true) | (true, true, _, true) => Ok(()),
        (false, true, false, false) if key == "Space" || key == "F4" => Err("windows_uses"),
        (true, false, false, false) | (false, true, false, false) if short => Err("apps_use"),
        _ => Ok(()),
    }
}

fn mod_name(r: &mut R, m: char) -> String {
    let base = match m {
        'c' => r.pick(&["Ctrl", "ctrl", "CTRL", "Control", "control", "Ctl", "ControlLeft", "controlright"]),
        'a' => r.pick(&["Alt", "alt", "ALT", "Option", "AltLeft", "AltRight", "menu"]),
        's' => r.pick(&["Shift", "shift", "SHIFT", "ShiftLeft"]),
        _ => r.pick(&["Win", "win", "Windows", "Super", "Meta", "MetaLeft", "cmd"]),
    };
    base.to_string()
}

fn key_name(r: &mut R, key: &str) -> String {
    if key == "Space" {
        return r.pick(&["Space", "space", "SPACE", "Spacebar", "spacebar"]).to_string();
    }
    if key.len() == 1 && key.as_bytes()[0].is_ascii_alphabetic() {
        let l = if r.u(2) == 0 { key.to_lowercase() } else { key.to_string() };
        return if r.u(3) == 0 { format!("Key{l}") } else { l };
    }
    if key.len() == 1 {
        let d = key.as_bytes()[0] - b'0';
        return match r.u(4) {
            0 => format!("Digit{key}"),
            1 => char::from_u32('٠' as u32 + d as u32).unwrap().to_string(),
            2 => char::from_u32('۰' as u32 + d as u32).unwrap().to_string(),
            _ => key.to_string(),
        };
    }
    if r.u(2) == 0 { key.to_lowercase() } else { key.to_string() }
}

fn noise(r: &mut R) -> &'static str {
    ["", "", " ", "  ", "\t", "\n", "\u{200F}", "\u{200E}", "\u{2067}", "\u{2069}", "\u{FEFF}", "\u{00A0}", "\u{3000}", "\u{200B}"][r.u(14) as usize]
}

#[test]
fn written_keys_generator() {
    let n: usize = std::env::var("SK_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2500);
    let seed: u64 = std::env::var("SK_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(31337);
    let mut r = R(seed | 1);
    let (mut wrong, mut shapes, mut kinds) = (0, HashSet::new(), std::collections::BTreeMap::<String, usize>::new());
    let fkeys: Vec<String> = (1..=24).map(|i| format!("F{i}")).collect();
    for case in 0..n {
        let (ctrl, alt, shift, win) = (r.u(3) > 0, r.u(2) == 0, r.u(3) == 0, r.u(5) == 0);
        let key: String = match r.u(5) {
            0 => "Space".into(),
            1 => ((b'0' + r.u(10) as u8) as char).to_string(),
            2 => fkeys[r.u(24) as usize].clone(),
            _ => (LETTERS.as_bytes()[r.u(26) as usize] as char).to_string(),
        };
        let mut parts: Vec<String> = vec![];
        for (on, m) in [(ctrl, 'c'), (alt, 'a'), (shift, 's'), (win, 'w')] {
            if on { parts.push(mod_name(&mut r, m)); if r.u(12) == 0 { parts.push(mod_name(&mut r, m)); } }
        }
        let mut want: Result<String, &str> = verdict(ctrl, alt, shift, win, &key).map(|_| {
            let mut t = vec![];
            if ctrl { t.push("Ctrl"); } if alt { t.push("Alt"); } if shift { t.push("Shift"); } if win { t.push("Win"); }
            t.push(&key);
            t.join("+")
        });
        // broken cases (a fifth of them)
        let broken = r.u(5);
        let mut tag = "ok";
        let mut kspell = String::new();
        if broken == 0 {
            match r.u(4) {
                0 => { parts.push(r.pick(&["Spcae", "F25", "F0", "Ä", "Esc", "Tab", "Enter", "😀", "ح", "Ctrl-Alt"]).into()); want = Err("unknown"); tag = "unknown"; }
                1 => { parts.push(key_name(&mut r, &key)); let other = if key == "Q" { "W" } else { "Q" }; parts.push(other.into()); want = Err("two_keys"); tag = "two"; }
                2 => { want = Err(if parts.is_empty() { "empty" } else { "no_key" }); tag = "nokey"; }
                _ => { parts.clear(); want = Err("empty"); tag = "empty"; }
            }
            if tag != "two" && tag != "unknown" { /* no key added */ } else if tag == "unknown" { kspell = key_name(&mut r, &key); parts.push(kspell.clone()); }
        } else {
            kspell = key_name(&mut r, &key);
            parts.push(kspell.clone());
        }
        // any order: shuffle
        for i in (1..parts.len()).rev() { let j = r.u(i as u64 + 1) as usize; parts.swap(i, j); }
        // unknown checks run before the key count, so a misspelt word wins over the verdict
        if tag == "ok" { /* want stays */ }
        let sep = r.pick(&["+", "+", " + ", "+ ", " +", "＋", "\n+\n"]);
        let mut text = String::new();
        let mut marks = std::collections::BTreeSet::new();
        let mut put = |r: &mut R, text: &mut String| { let z = noise(r); if !z.is_empty() { marks.insert(z); } text.push_str(z); };
        put(&mut r, &mut text);
        for (i, p) in parts.iter().enumerate() {
            if i > 0 { text.push_str(sep); }
            put(&mut r, &mut text);
            text.push_str(p);
            put(&mut r, &mut text);
        }
        if r.u(10) == 0 { text.push('+'); }
        if r.u(10) == 0 { text.insert(0, '+'); }
        let got = Keys::parse(&text);
        let got_t = got.as_ref().map(|k| k.text()).map_err(|e| *e);
        if got_t != want {
            // a misspelt word before the key, or a broken case that is also refused for its modifiers: the first
            // problem found is named; both are refusals, so only "refused vs accepted" must agree there
            let lenient = tag != "ok" && got_t.is_err() && want.is_err();
            if !lenient {
                wrong += 1;
                if wrong < 8 { eprintln!("case {case}: {text:?} → {got_t:?}, want {want:?}"); }
            }
        }
        if let Ok(k) = &got {
            // the same keys back, and the plugin can read them
            if Keys::parse(&k.text()).as_ref() != Ok(k) { wrong += 1; eprintln!("case {case}: {} doesn't read back", k.text()); }
            if tauri_plugin_global_shortcut::Shortcut::from_str(&k.plugin()).is_err() { wrong += 1; eprintln!("case {case}: plugin can't read {}", k.plugin()); }
        }
        *kinds.entry(match &got_t { Ok(_) => "ok".into(), Err(e) => e.to_string() }).or_default() += 1;
        // the shape: how it was written (each name as spelt, the key's style not its letter, the separator, which
        // invisible marks), not which letter or digit
        let style = |k: &str| -> String { k.chars().map(|c| if c.is_ascii_digit() { '9' } else if ('٠'..='٩').contains(&c) { '٩' } else if ('۰'..='۹').contains(&c) { '۹' } else { c }).collect::<String>() };
        let kst = if kspell.len() <= 1 || kspell.starts_with("Key") || kspell.starts_with("key") {
            kspell.chars().map(|c| if c.is_ascii_uppercase() && kspell.len() <= 4 { 'L' } else if c.is_ascii_lowercase() && kspell.len() <= 4 { 'l' } else { c }).collect::<String>()
        } else { style(&kspell) };
        let ps: Vec<String> = parts.iter().map(|p| if *p == kspell { kst.clone() } else { p.clone() }).collect();
        shapes.insert(format!("{tag}|{}|{sep:?}|{}", ps.join(","), marks.len()));
    }
    let share = shapes.len() as f64 / n as f64;
    eprintln!("shortcut keys: {n} cases, seed {seed}: {wrong} wrong, {} shapes ({:.0} %), verdicts {kinds:?}", shapes.len(), share * 100.0);
    assert_eq!(wrong, 0);
    assert!(kinds.len() >= 8, "every verdict is tried: {kinds:?}");
    assert!(share >= 0.6, "shapes {:.0} % (aim ≥ 60 %)", share * 100.0);
}

// ---- the saved choice and Windows ----

/// Other programs on the laptop: `taken` keys can't be had. `held` is what this app holds.
#[derive(Default, Clone)]
struct Win { taken: Arc<Mutex<HashSet<String>>>, held: Arc<Mutex<Vec<String>>> }
impl Registrar for Win {
    fn register(&self, k: &Keys) -> Result<(), String> {
        let p = k.plugin();
        if self.taken.lock().unwrap().contains(&p) { return Err("taken".into()); }
        let mut h = self.held.lock().unwrap();
        if h.contains(&p) { return Err("already".into()); }
        h.push(p);
        Ok(())
    }
    fn unregister(&self, k: &Keys) { self.held.lock().unwrap().retain(|x| x != &k.plugin()); }
}

fn plug(t: &str) -> String { Keys::parse(t).unwrap().plugin() }

#[test]
fn saved_choice_and_keys_taken() {
    let d = tmp("desk");
    let f = d.join("shortcut.json");
    let w = Win::default();
    // first start: Ctrl+Alt+Space, on, free
    let desk = ShortcutDesk::start(Some(f.clone()), Box::new(w.clone()));
    let v = desk.view();
    assert_eq!((v.keys.as_str(), v.on, v.state.as_str()), (DEFAULT_KEYS, true, "free"));
    assert_eq!(*w.held.lock().unwrap(), vec![plug(DEFAULT_KEYS)]);
    // another program holds Ctrl+Shift+K: refused, the old keys still work
    w.taken.lock().unwrap().insert(plug("Ctrl+Shift+K"));
    assert_eq!(desk.set_keys("Ctrl+Shift+K"), Err("taken".into()));
    assert_eq!(desk.view().keys, DEFAULT_KEYS);
    assert_eq!(*w.held.lock().unwrap(), vec![plug(DEFAULT_KEYS)]);
    // refused by the rules: nothing changes
    assert_eq!(desk.set_keys("Ctrl+C"), Err("apps_use".into()));
    // a free one: changed, saved
    assert_eq!(desk.set_keys("ctrl + alt + k").unwrap().keys, "Ctrl+Alt+K");
    assert_eq!(*w.held.lock().unwrap(), vec![plug("Ctrl+Alt+K")]);
    drop(desk);
    w.held.lock().unwrap().clear();
    // restart: the choice is read back
    let desk = ShortcutDesk::start(Some(f.clone()), Box::new(w.clone()));
    assert_eq!(desk.view().keys, "Ctrl+Alt+K");
    // turn off: the keys go back to Windows; restart keeps it off
    assert_eq!(desk.set_on(false).state, "off");
    assert!(w.held.lock().unwrap().is_empty());
    drop(desk);
    let desk = ShortcutDesk::start(Some(f.clone()), Box::new(w.clone()));
    assert_eq!((desk.view().on, desk.view().state.as_str()), (false, "off"));
    assert!(w.held.lock().unwrap().is_empty());
    // on again, but another program took the keys meanwhile: shown as taken; Try again after it lets go
    w.taken.lock().unwrap().insert(plug("Ctrl+Alt+K"));
    assert_eq!(desk.set_on(true).state, "taken");
    w.taken.lock().unwrap().clear();
    assert_eq!(desk.retry().state, "free");
    // a broken file, and keys changed by hand to ones that can't be used: Ctrl+Alt+Space
    for bad in ["{oops", r#"{"keys":"Ctrl+C","on":true}"#] {
        std::fs::write(&f, bad).unwrap();
        w.held.lock().unwrap().clear();
        let desk = ShortcutDesk::start(Some(f.clone()), Box::new(w.clone()));
        assert_eq!(desk.view().keys, DEFAULT_KEYS, "{bad}");
    }
}

#[test]
fn random_changes_never_lose_the_keys() {
    let n: usize = std::env::var("SK_OPS").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    let seed: u64 = std::env::var("SK_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(4242);
    let mut r = R(seed | 1);
    let pool = ["Ctrl+Alt+Space", "Ctrl+Shift+Space", "Ctrl+Alt+K", "Ctrl+Win+F12", "Ctrl+Alt+9", "Ctrl+C", "Alt+Space", "Ctrl+Alt"];
    let mut wrong = 0;
    let d = tmp("ops");
    for run in 0..n {
        let f = d.join(format!("r{run}.json"));
        let w = Win::default();
        let mut desk = ShortcutDesk::start(Some(f.clone()), Box::new(w.clone()));
        for _ in 0..(3 + r.u(12)) {
            // other programs take and free keys
            if r.u(3) == 0 { let k = plug(pool[r.u(5) as usize]); let mut t = w.taken.lock().unwrap(); if !t.remove(&k) && !w.held.lock().unwrap().contains(&k) { t.insert(k); } }
            let before = desk.view();
            match r.u(5) {
                0 | 1 => {
                    let t = pool[r.u(pool.len() as u64) as usize];
                    let res = desk.set_keys(t);
                    let after = desk.view();
                    match res {
                        Ok(v) => if v.keys != Keys::parse(t).unwrap().text() || v.state != "free" { wrong += 1; eprintln!("run {run}: {t} accepted but {v:?}"); },
                        // refused: the keys and their state are exactly as before (a working shortcut keeps working)
                        Err(_) => if after.keys != before.keys || (before.state == "free" && after.state != "free") { wrong += 1; eprintln!("run {run}: refused {t} changed {before:?} → {after:?}"); },
                    }
                }
                2 => { desk.set_on(r.u(2) == 0); }
                3 => { desk.retry(); }
                _ => { drop(desk); w.held.lock().unwrap().clear(); desk = ShortcutDesk::start(Some(f.clone()), Box::new(w.clone())); if desk.view().keys != before.keys || desk.view().on != before.on { wrong += 1; eprintln!("run {run}: restart {before:?} → {:?}", desk.view()); } }
            }
            // never two shortcuts; held ⇔ shown as free, and exactly the shown keys
            let v = desk.view();
            let h = w.held.lock().unwrap().clone();
            let ok = match v.state.as_str() { "free" => h == vec![plug(&v.keys)], _ => h.is_empty() };
            if !ok { wrong += 1; eprintln!("run {run}: {v:?} but holds {h:?}"); }
        }
    }
    eprintln!("shortcut changes: {n} runs, seed {seed}: {wrong} wrong");
    assert_eq!(wrong, 0);
}

// ---- the ask box's own chats (S5) ----

fn done() -> ChatEvent { ChatEvent::Done { model: "m".into(), finish: "stop".into(), first_ms: None, total_ms: 1, load_ms: 0 } }
fn stand_in(desk: &ChatDesk, text: &str, emit: &mut dyn FnMut(ChatEvent)) {
    desk.refresh();
    desk.keep(SavedTurn { user: text.into(), answer: format!("A:{text}"), ..Default::default() });
    emit(done());
}

#[test]
fn ask_box_chats() {
    let d = tmp("ask");
    let c = d.clone();
    let main = ChatDesk::with_store(ChatStore::new(d.clone()));
    main.keep(SavedTurn { user: "quote Al-Sayer".into(), answer: "ok".into(), ..Default::default() });
    let main_id = main.current_id().unwrap();
    let b = AskBox::new(Arc::new(move || ChatDesk::with_store(ChatStore::new(c.clone()))));
    assert_eq!(b.chat_id(), None);
    // nothing typed: nothing asked, nothing saved
    b.opened();
    assert_eq!(b.ask(" \n ", None, None, &stand_in, &mut |_| {}), None);
    // the lift question, then a second one while the box stays open: one new chat with both
    let mut evs = 0;
    let q1 = "الحمولة 12.5 طن والهوك بلوك 0.9 والسلينجات 0.6، على 18 متر الجدول 17.5 طن. نسبة كام؟";
    let a = b.ask(q1, Some("2026-12-08".into()), None, &stand_in, &mut |_| evs += 1).unwrap();
    let a2 = b.ask("and at 20 m?", None, None, &stand_in, &mut |_| evs += 1).unwrap();
    assert_eq!(a, a2);
    assert_ne!(a, main_id);
    assert_eq!(evs, 2);
    let saved = ChatStore::new(d.clone()).load(&a).unwrap();
    assert_eq!(saved.turns.iter().map(|t| t.user.as_str()).collect::<Vec<_>>(), [q1, "and at 20 m?"]);
    // closed and opened again: "Open in the app" still opens the last one; the next question is a new chat
    b.opened();
    assert_eq!(b.chat_id().as_deref(), Some(a.as_str()));
    let c3 = b.ask("permit for Ahmadi?", None, None, &stand_in, &mut |_| {}).unwrap();
    assert_ne!(c3, a);
    assert_eq!(b.chat_id().as_deref(), Some(c3.as_str()));
    // the chat open in the main window is untouched
    assert_eq!(main.current_id().as_deref(), Some(main_id.as_str()));
    assert_eq!(ChatStore::new(d.clone()).load(&main_id).unwrap().turns.len(), 1);
    assert_eq!(ChatStore::new(d).list().len(), 3);
}
