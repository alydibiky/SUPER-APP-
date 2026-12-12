//! PC control (PC1–PC5, LC4): the plan, the first-time folder / app question, one OK through the action gate, the
//! ticking steps, Stop. A generator of 10,000 jobs (+ held-out, + 2,500 every run) on a real temp disk standing in for
//! C:\ : files with names that clash (other letters' case too), renames, moves into new and existing folders, folders
//! made, apps (some that are settings: they ask on their own), Ali's answers (Always / Just this job / No), his Yes / No
//! for single steps, Stop before or in the middle. A separate in-memory model predicts every tick and the disk after;
//! no file is ever lost or written over. Broken models are caught.
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::{Arc, Mutex};
use superapp_desktop_lib::pc_desk::*;

struct R(u64);
impl R { fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } fn u(&mut self, k: u64) -> u64 { self.n() % k } fn p(&mut self, pct: u64) -> bool { self.u(100) < pct } fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.u(v.len() as u64) as usize] } }

#[derive(Default)]
struct Rec(Arc<Mutex<Vec<String>>>);
impl Opener for Rec { fn open(&self, what: &str, app: bool) -> Result<(), String> { self.0.lock().unwrap().push(format!("{}{what}", if app { "app:" } else { "file:" })); Ok(()) } }

/// The model's disk: folder (lower-case path) → file names (as written).
type Fs = BTreeMap<String, Vec<String>>;
fn has(fs: &Fs, folder: &str, name: &str) -> bool { fs.get(&folder.to_lowercase()).is_some_and(|v| v.iter().any(|n| n.to_lowercase() == name.to_lowercase())) }

fn run_case(seed: u64, broken: u8) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let hard = seed % 2 == 0;
    let root = std::env::temp_dir().join(format!("sa_pc_{seed}_{broken}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let base = "C:\\Users\\Ali\\Documents\\Sokhna";
    let disk = Disk { root: Some(root.clone()) };
    let mut fs: Fs = BTreeMap::new();
    let real_dir = |f: &str| disk.real(f).unwrap();
    std::fs::create_dir_all(real_dir(base)).unwrap();
    fs.insert(base.to_lowercase(), vec![]);
    let names = ["IMG_1.jpg", "img_1.JPG", "report.pdf", "Report.pdf", "plan.dwg", "invoice 3.pdf", "notes.txt", "IMG_2.jpg", "Terex AC 100.pdf", "lift plan.xlsx", "site video.mp4", "quote 7.docx"];
    for _ in 0..(2 + r.u(5)) {
        let n = r.pick(&names).to_string();
        if has(&fs, base, &n) { continue; }
        std::fs::write(real_dir(base).join(&n), &n).unwrap();
        fs.get_mut(&base.to_lowercase()).unwrap().push(n);
    }
    let files0: usize = fs.values().map(|v| v.len()).sum();
    // the plan
    let mut steps = vec![];
    let subs = ["Photos", "Invoices", "photos", "Plans", "Videos", "2026 Dec"];
    let elsewhere = "C:\\Users\\Ali\\Desktop";
    for _ in 0..(1 + r.u(if hard { 10 } else { 6 })) {
        let f = r.pick(&names).to_string();
        let st = match r.u(6) {
            0 => PcStep { what: "make_folder".into(), path: format!("{base}\\{}", r.pick(&subs)), to: String::new(), app: String::new(), ..Default::default() },
            1 | 2 => PcStep { what: "move".into(), path: format!("{base}\\{f}"), to: if hard && r.p(20) { elsewhere.into() } else { format!("{base}\\{}", r.pick(&subs)) }, app: String::new(), ..Default::default() },
            3 => PcStep { what: "rename".into(), path: format!("{base}\\{f}"), to: r.pick(&["Site photo 1.jpg", "report.pdf", "Invoice 3 (Dec).pdf", "IMG_2.jpg", "Sokhna lift.xlsx", "notes.txt"]).to_string(), app: String::new(), ..Default::default() },
            4 => PcStep { what: "open_app".into(), path: String::new(), to: String::new(), app: r.pick(&["Excel", "Notepad", "Windows Settings", "Word", "AutoCAD"]).to_string(), ..Default::default() },
            _ => PcStep { what: "open".into(), path: format!("{base}\\{f}"), to: String::new(), app: String::new(), ..Default::default() },
        };
        steps.push(st);
    }
    let rec = Rec::default();
    let opened = rec.0.clone();
    let desk = PcDesk::open(None, disk.clone(), Box::new(rec));
    let (_job, need_f, need_a) = desk.new_job(steps.clone()).map_err(|e| format!("seed {seed}: {e}"))?;
    // Ali's answers for each first-time folder / app
    let mut said_no = false;
    for f in &need_f { let how = if hard && r.p(15) { "no" } else if r.p(50) { "always" } else { "once" }; if how == "no" { said_no = true; } desk.permit(f, false, how).unwrap(); }
    for a in &need_a { let how = if hard && r.p(10) { "no" } else { "once" }; if how == "no" { said_no = true; } desk.permit(a, true, how).unwrap(); }
    let ok = desk.ok_plan();
    // the model: a "No" on anything the plan needs refuses the whole plan (nothing runs)
    let want_refused = said_no && broken != 1;
    if ok.is_err() != want_refused { return Err(format!("seed {seed}: ok_plan {ok:?}, model refused {want_refused}")); }
    let mut shape = format!("{}{}", steps.len(), if want_refused { "X" } else { "" });
    if want_refused {
        if desk.run(&mut |_, _| true).is_ok() { return Err(format!("seed {seed}: ran without an OK")); }
        let _ = std::fs::remove_dir_all(&root);
        return Ok(shape);
    }
    let stop_at = if hard && r.p(25) { Some(r.u(steps.len() as u64) as usize) } else { None };
    let yes_settings = r.p(60);
    let mut asked = 0;
    let mut i_seen = 0;
    let desk_ref = &desk;
    let job = desk.run(&mut |s, _k| { asked += 1; let _ = (s, &mut i_seen); if stop_at.is_some() { desk_ref.press_stop(); } yes_settings }).unwrap();
    let _ = stop_at;
    // the model, step by step
    let mut want: Vec<&str> = vec![];
    let mut stopped = false;
    let mut model_asked = 0;
    for s in &steps {
        if stopped { want.push("stopped"); continue; }
        if s.what == "open_app" && s.app.contains("Settings") {
            model_asked += 1;
            if stop_at.is_some() { stopped = true; want.push(if yes_settings { "refused" } else { "skipped" }); continue; }
            if !yes_settings { want.push("skipped"); continue; }
        }
        let st = match s.what.as_str() {
            "make_folder" => { let k = s.path.to_lowercase(); let (dir, name) = k.rsplit_once('\\').unwrap(); if has(&fs, dir, name) && !fs.contains_key(&k) { "failed" } else { fs.entry(k).or_default(); "done" } }
            "open_app" => "done",
            "open" => { let (d, n) = s.path.rsplit_once('\\').unwrap(); if has(&fs, d, n) { "done" } else { "failed" } }
            "rename" => {
                // from the name as it really is on disk (Windows finds it whatever its capital letters)
                let (d, n) = s.path.rsplit_once('\\').unwrap();
                if !has(&fs, d, n) { "failed" } else {
                    let v = fs.get_mut(&d.to_lowercase()).unwrap();
                    let cur = v.iter().find(|x| x.to_lowercase() == n.to_lowercase()).cloned().unwrap();
                    if s.to == cur { "done" }
                    else if s.to.to_lowercase() != cur.to_lowercase() && v.iter().any(|x| x.to_lowercase() == s.to.to_lowercase()) { "failed" }
                    else if broken == 2 && s.to.to_lowercase() == cur.to_lowercase() { "done" } // a broken model: a case change does nothing
                    else { v.retain(|x| *x != cur); v.push(s.to.clone()); "done" }
                }
            }
            _ => { // move
                let (d, n) = s.path.rsplit_once('\\').unwrap();
                let to = s.to.to_lowercase();
                if !has(&fs, d, n) { "failed" }
                else if !fs.contains_key(&to) { "failed" }
                else if to == d.to_lowercase() { "done" }
                else if has(&fs, &to, n) { "failed" }
                else { let v = fs.get_mut(&d.to_lowercase()).unwrap(); let real = v.iter().find(|x| x.to_lowercase() == n.to_lowercase()).cloned().unwrap(); v.retain(|x| *x != real); fs.get_mut(&to).unwrap().push(real); "done" }
            }
        };
        want.push(st);
    }
    let got: Vec<&str> = job.ticks.iter().map(|t| t.state.as_str()).collect();
    if got != want || asked != model_asked { return Err(if broken > 0 { "broken caught".into() } else { format!("seed {seed}: ticks {got:?} vs {want:?} (asked {asked} vs {model_asked}) steps {steps:?}") }); }
    // the disk equals the model, and no file was lost or written over
    let mut real: BTreeSet<String> = BTreeSet::new();
    // exact names from the folder's own listing: "is_file" ignores capital letters on Windows, so a rename that only
    // changes capitals and didn't happen would pass there (found by the Windows build, run 48909715230)
    for (folder, files) in &fs {
        let on_disk: BTreeSet<String> = std::fs::read_dir(real_dir(folder)).map(|rd| rd.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
        for f in files {
            real.insert(format!("{folder}\\{}", f.to_lowercase()));
            if !on_disk.contains(f) { return Err(if broken > 0 { "broken caught".into() } else { format!("seed {seed}: {folder}\\{f} not on disk with these exact letters (disk: {on_disk:?}); steps {steps:?} ticks {:?}", job.ticks) }); }
        }
    }
    let files1: usize = fs.values().map(|v| v.len()).sum();
    if files0 != files1 { return Err(format!("seed {seed}: files lost")); }
    let opens = opened.lock().unwrap().len();
    shape.push_str(&format!("|{}|{}|{}|{}|{}", got.join(","), opens, need_f.len(), steps.iter().map(|s| format!("{}{}", &s.what[..2], s.path.len() % 7)).collect::<Vec<_>>().join(""), yes_settings));
    let _ = std::fs::remove_dir_all(&root);
    Ok(shape)
}

fn run(seeds: std::ops::Range<u64>, broken: u8) -> (usize, usize, f64, Option<String>) {
    let (mut p, mut t, mut sh, mut first) = (0, 0, HashSet::new(), None);
    for s in seeds { t += 1; match run_case(s, broken) { Ok(x) => { p += 1; sh.insert(x); } Err(e) => { first.get_or_insert(e); } } }
    (p, t, sh.len() as f64 * 100.0 / t as f64, first)
}
#[test]
fn ten_thousand_and_held_out() {
    for (name, seeds) in [("pc control", 1..10_001u64), ("held-out", 8_200_001..8_210_001)] {
        let (p, t, sh, first) = run(seeds, 0);
        println!("{name}: {p}/{t}, different {sh:.1}%");
        assert_eq!(p, t, "{first:?}");
        assert!(sh >= 60.0, "{sh}");
    }
}
#[test]
fn sample_2500_every_run() { let s0 = 10_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500; let (p, t, _, f) = run(s0..s0 + 2_500, 0); assert_eq!(p, t, "{f:?}"); }
#[test]
fn broken_models_are_caught() { for b in [1u8, 2] { let (p, t, _, _) = run(1..1_500, b); assert!(p < t, "broken {b}"); } }

#[test]
fn the_plan_and_its_words() {
    let ok = parse_plan(r#"Here: {"steps":[{"do":"rename","path":"C:\\Users\\Ali\\Downloads\\IMG_1.jpg","to":"Sokhna 1.jpg"},{"do":"open_app","app":"Excel"}]}"#).unwrap();
    assert_eq!(ok.len(), 2);
    for (bad, why) in [
        (r#"{"steps":[{"do":"delete","path":"C:\\x"}]}"#, "unknown_step"),
        (r#"{"steps":[{"do":"rename","path":"Downloads\\x.jpg","to":"y"}]}"#, "not_a_full_path"),
        (r#"{"steps":[{"do":"rename","path":"C:\\a\\x.jpg","to":"..\\..\\y"}]}"#, "bad_new_name"),
        (r#"{"steps":[{"do":"move","path":"C:\\a\\..\\Windows\\x","to":"C:\\b"}]}"#, "not_a_full_path"),
        (r#"{"steps":[{"do":"open_app","app":"C:\\evil.exe"}]}"#, "bad_app"),
    ] { assert!(parse_plan(bad).unwrap_err().ends_with(why), "{bad}"); }
    // passwords are refused by the gate even inside an OK'd plan
    let root = std::env::temp_dir().join(format!("sa_pc_pw_{}", std::process::id()));
    let d = PcDesk::open(None, Disk { root: Some(root.clone()) }, Box::new(Rec::default()));
    let (_, f, _) = d.new_job(vec![PcStep { what: "open".into(), path: "C:\\Users\\Ali\\passwords.txt".into(), to: String::new(), app: String::new(), ..Default::default() }]).unwrap();
    for x in &f { d.permit(x, false, "once").unwrap(); }
    assert!(d.ok_plan().is_ok(), "opening a file named passwords is only opening it");
    let (_, f, _) = d.new_job(vec![PcStep { what: "rename".into(), path: "C:\\Users\\Ali\\a.txt".into(), to: "b.txt".into(), app: String::new(), ..Default::default() }]).unwrap();
    assert_eq!(f, vec!["c:/users/ali".to_string()]);
    d.permit("c:/users/ali", false, "always").unwrap();
    assert_eq!(d.allowed().folders, vec!["c:/users/ali".to_string()], "Always goes on the Settings list");
    d.forget("c:/users/ali");
    assert!(d.allowed().folders.is_empty(), "and can be removed there");
    let _ = std::fs::remove_dir_all(root);
}

// ---------------------------------------------------------------------------------------------------------------
// typing into other apps (PC2 / LC4)

#[derive(Default)]
struct Typist(Arc<Mutex<Vec<String>>>);
impl Opener for Typist {
    fn open(&self, what: &str, _: bool) -> Result<(), String> { self.0.lock().unwrap().push(format!("open:{what}")); Ok(()) }
    fn type_into(&self, app: &str, text: &str) -> Result<(), String> { self.0.lock().unwrap().push(format!("type:{app}:{text}")); Ok(()) }
    fn press(&self, app: &str, key: &str) -> Result<(), String> { self.0.lock().unwrap().push(format!("key:{app}:{key}")); Ok(()) }
}
fn ty(app: &str, text: &str) -> PcStep { PcStep { what: "type".into(), app: app.into(), text: text.into(), ..Default::default() } }
fn key(app: &str, k: &str) -> PcStep { PcStep { what: "key".into(), app: app.into(), key: k.into(), ..Default::default() } }

#[test]
fn typing_exact() {
    assert!(window_matches("Untitled - Notepad", "notepad") && window_matches("Book1 - Excel", " EXCEL ") && !window_matches("Notes", "Notepad") && !window_matches("x", " "));
    for (t, w) in [("Sign in - Google Accounts - Chrome", Some("passwords_never")), ("Windows Security: credential", Some("passwords_never")), ("تسجيل الدخول", Some("passwords_never")),
                   ("CIB Bank - Online", Some("payments_never")), ("Checkout | Store", Some("payments_never")), ("Untitled - Notepad", None), ("Bankruptcy notes - Word", None), ("Login form design.docx - Word", Some("passwords_never"))] {
        assert_eq!(no_type_window(t), w, "{t}");
    }
    assert_eq!(step_problem(&ty("Notepad", "Sokhna lift: 2 × 100 t, 14 Dec\nموعد التسليم الأحد")), None);
    for (s, why) in [(ty("Notepad", ""), "nothing_to_type"), (ty("Notepad", &"x".repeat(MAX_TYPE + 1)), "too_long"), (ty("Notepad", "a\u{7}b"), "bad_text"),
                     (ty("Notepad", "my password is Nile2026!"), "passwords_never"), (ty("Notepad", "card 4111 1111 1111 1111"), "payments_never"),
                     (ty("Bank portal", "hello"), "payments_never"), (ty("C:\\evil.exe", "x"), "bad_app"), (key("Notepad", "alt+f4"), "bad_key"), (key("Notepad", "ctrl+a"), "bad_key")] {
        assert_eq!(step_problem(&s), Some(why), "{s:?}");
    }
    assert_eq!(step_problem(&key("WhatsApp", " Enter ")), None);
    let p = parse_plan(r#"{"steps":[{"do":"open_app","app":"Notepad"},{"do":"type","app":"Notepad","text":"Sokhna site visit 14 Dec"},{"do":"key","app":"Notepad","key":"ctrl+s"}]}"#).unwrap();
    assert_eq!(p[1].text, "Sokhna site visit 14 Dec");

    // the gate: typing and Ctrl+S are covered by the plan's OK; Enter (can send) asks on its own; every app is asked the first time
    let root = std::env::temp_dir().join(format!("sa_pc_type_{}", std::process::id()));
    let rec = Typist::default();
    let log = rec.0.clone();
    let d = PcDesk::open(None, Disk { root: Some(root.clone()) }, Box::new(rec));
    let (_, f, apps) = d.new_job(vec![PcStep { what: "open_app".into(), app: "Notepad".into(), ..Default::default() }, ty("Notepad", "Sokhna: 2 cranes"), key("Notepad", "ctrl+s"), ty("WhatsApp", "We arrive at 9"), key("WhatsApp", "enter")]).unwrap();
    assert!(f.is_empty());
    assert_eq!(apps, vec!["Notepad".to_string(), "WhatsApp".to_string()], "typing into an app needs that app allowed too");
    d.permit("Notepad", true, "once").unwrap();
    d.permit("WhatsApp", true, "once").unwrap();
    assert_eq!(d.ok_plan().unwrap(), (4, 1), "4 covered by the OK, Enter in WhatsApp asks on its own");
    let mut asked = vec![];
    let job = d.run(&mut |s, _| { asked.push(format!("{}:{}", s.app, s.key)); false }).unwrap();
    assert_eq!(asked, vec!["WhatsApp:enter"]);
    assert_eq!(job.ticks.iter().map(|t| t.state.as_str()).collect::<Vec<_>>(), ["done", "done", "done", "done", "skipped"]);
    assert_eq!(*log.lock().unwrap(), vec!["open:Notepad", "type:Notepad:Sokhna: 2 cranes", "key:Notepad:ctrl+s", "type:WhatsApp:We arrive at 9"], "nothing sent without the Yes");
    // No to an app stops the plan
    let _ = d.new_job(vec![ty("Notepad", "x")]).unwrap();
    d.permit("Notepad", true, "no").unwrap();
    assert!(d.ok_plan().unwrap_err().contains("No to Notepad"));
    let _ = std::fs::remove_dir_all(root);
}

/// Typing steps from random parts against a plain rule: what is refused, what the OK covers, what asks alone.
fn typing_case(seed: u64, broken: bool) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..4 { r.n(); }
    const APPS: [&str; 10] = ["Notepad", "Excel", "Word", "WhatsApp", "Outlook", "AutoCAD", "Telegram", "Paint", "OneNote", "Teams"];
    const BAD_APPS: [(&str, &str); 8] = [("Bank portal", "payments_never"), ("Sign in to Outlook", "passwords_never"), ("Login", "passwords_never"), ("Checkout", "payments_never"),
        ("كلمة المرور", "passwords_never"), ("Wallet", "payments_never"), ("Credential Manager", "passwords_never"), ("Payment details", "payments_never")];
    const WORDS: [&str; 16] = ["Sokhna lift", "2 × 100 t crawler", "موعد التسليم الأحد", "Invoice INV-2026-{n}", "Dear Nile Build,\nthank you", "{n} أوناش", "ok 👍", "site visit",
        "Port Said tender {n}/2026", "الونش جاهز", "arrive at {n}:30", "Delta Steel", "rate {n},000 EGP", "\ttab", "please confirm", "شكرا"];
    const SECRETS: [(&str, &str); 6] = [("my password is X{n}", "passwords_never"), ("PIN {n}", "passwords_never"), ("كلمة السر {n}", "passwords_never"),
        ("4111 1111 1111 1111", "payments_never"), ("api key sk_live_51Habcdefghijklmnopq{n}", "passwords_never"), ("the otp is {n}", "passwords_never")];
    let east = |s: &str| s.chars().map(|c| if c.is_ascii_digit() { char::from_u32(0x660 + c.to_digit(10).unwrap()).unwrap() } else { c }).collect::<String>();
    let hard = r.p(40);
    let mut noise = String::new();
    let mut words = |r: &mut R, k: u64| -> String {
        let mut t = String::new();
        for _ in 0..k { let w = r.pick(&WORDS).replace("{n}", &(1 + r.u(400)).to_string()); t.push_str(&w); t.push(if r.p(20) { '\n' } else { ' ' }); }
        if hard && r.p(30) { t = east(&t); noise.push('e'); }
        if hard && r.p(25) { t = format!("\u{200f}{t}"); noise.push('m'); }
        if hard && r.p(25) { t = t.replace(' ', "  "); noise.push('s'); }
        t
    };
    let app = |r: &mut R, a: &str| -> String { if hard && r.p(40) { if r.p(50) { a.to_uppercase() } else { format!("  {a} ") } } else { a.to_string() } };
    let roll = r.u(100);
    let (s, want, shape): (PcStep, Result<&str, &str>, String) = if roll < 12 {
        let (a, w) = *r.pick(&BAD_APPS); let k = 1 + r.u(2); let t = words(&mut r, k); let a2 = app(&mut r, a); (ty(&a2, &t), Err(w), format!("badapp:{a2}:{t}"))
    } else if roll < 26 {
        let (sec, w) = *r.pick(&SECRETS);
        let sec = sec.replace("{n}", &(1000 + r.u(9000)).to_string());
        let k = r.u(3); let before = words(&mut r, k); let k2 = r.u(2); let after = words(&mut r, k2);
        let a0 = *r.pick(&APPS); let a = app(&mut r, a0); let t = format!("{before}{sec} {after}");
        (ty(&a, &t), Err(w), format!("secret:{a}:{t}"))
    } else if roll < 32 {
        let k = *r.pick(&["alt+f4", "ctrl+a", "win+r", "f12", "ctrl+alt+del", "ctrl+v", "alt+tab"]); let a0 = *r.pick(&APPS); let a = app(&mut r, a0);
        (key(&a, k), Err("bad_key"), format!("badkey:{k}:{a}"))
    } else if roll < 55 {
        let k = *r.pick(&KEYS);
        let shown = if hard && r.p(50) { format!(" {} ", k.to_uppercase()) } else { k.to_string() };
        let a0 = *r.pick(&APPS); let a = app(&mut r, a0);
        (key(&a, &shown), Ok(if SEND_KEYS.contains(&k) { "asks" } else { "covered" }), format!("key:{shown}:{a}"))
    } else {
        let k = 1 + r.u(4);
        let mut t = words(&mut r, k);
        let a0 = *r.pick(&APPS); let a = app(&mut r, a0);
        let long = r.p(5);
        if long { t = t.repeat(MAX_TYPE / t.chars().count().max(1) + 1); }
        (ty(&a, &t), if long { Err("too_long") } else { Ok("covered") }, format!("type:{a}:{t}"))
    };
    let got: Result<&str, &str> = match step_problem(&s) {
        Some(p) => Err(p),
        None => {
            let gs = s.gate_step();
            let covered = superapp_desktop_lib::action_gate::Gate::plan_covers(&gs);
            Ok(if covered || (broken && s.what == "key") { "covered" } else { "asks" })
        }
    };
    if got == want { Ok(format!("{shape}|{noise}")) } else { Err(format!("seed {seed}: {s:?}: want {want:?} got {got:?}")) }
}

#[test]
fn typing_generator() {
    let full = std::env::var("PC_FULL").is_ok();
    for (from, n, name) in [(1u64, if full { 10_000 } else { 2_500 }, "typing"), (8_000_000_000, if full { 10_000 } else { 0 }, "typing held-out")] {
        if n == 0 { continue; }
        let (mut shapes, mut bad) = (HashSet::new(), vec![]);
        for s in from..from + n { match typing_case(s, false) { Ok(x) => { shapes.insert(x); } Err(e) => if bad.len() < 5 { bad.push(e) } } }
        println!("{name}: {}/{n} right, {:.1} % different shapes", n as usize - bad.len(), shapes.len() as f64 * 100.0 / n as f64);
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert!(shapes.len() as f64 / n as f64 >= 0.6);
    }
    let caught = (1..2000).filter(|s| typing_case(*s, true).is_err()).count();
    println!("typing: broken (Enter covered by the plan) caught in {caught}/1999");
    assert!(caught > 50);
}
