//! Attune tests (QA2): which steps ask first (send, pay, delete, approve, confirm; same rules as website actions),
//! which are refused (passwords, card numbers), what a test needs to be kept, the AI writing steps (one retry), and the
//! whole path for real: save → run on the made-up sample app (the runner in Python) → ask → answer → report.
//! Full: ATTUNE_FULL=1 cargo test --test attune_tests -- --nocapture
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use superapp_desktop_lib::attune_test_desk::*;
use superapp_desktop_lib::local_model::Model;
use superapp_engine::stream::Msg;

fn st(kind: &str, a: &str, b: &str) -> StepJ { StepJ { kind: kind.into(), said: format!("{kind} {a}"), a: a.into(), b: b.into() } }

#[test]
fn flags_exact() {
    for (s, f) in [(st("tap", "Save", ""), Flag::Go), (st("tap", "Add task", ""), Flag::Go), (st("open", "Budgets", ""), Flag::Go),
                   (st("tap", "Send", ""), Flag::Ask("send")), (st("tap", "Approve", ""), Flag::Ask("confirm")), (st("tap", "Delete budget", ""), Flag::Ask("delete")),
                   (st("tap", "Confirm", ""), Flag::Ask("confirm")), (st("tap", "Pay now", ""), Flag::Ask("pay")), (st("tap", "إرسال", ""), Flag::Ask("send")),
                   (st("tap", "Sign in", ""), Flag::Go), (st("type", "250", ""), Flag::Go), (st("type", "Buy safety shoes", "task title"), Flag::Go),
                   (st("type", "my password is X9", ""), Flag::Refuse("passwords_never")), (st("type", "4111 1111 1111 1111", ""), Flag::Refuse("payments_never")),
                   (st("type", "1234", "PIN"), Flag::Refuse("passwords_never")), (st("type", "x", "Card number"), Flag::Refuse("payments_never")),
                   (st("check", "total", "1,250"), Flag::Go)] {
        assert_eq!(step_flag(&s), f, "{s:?}");
    }
    let ok = vec![st("open", "Budgets", ""), st("tap", "Add", ""), st("type", "250", ""), st("tap", "Save", ""), st("check", "total", "1,250"), st("tap", "Send report", "")];
    assert_eq!(check_steps(&ok), Ok(vec![6]));
    assert!(check_steps(&ok[..4]).unwrap_err().starts_with("nothing is checked"));
    assert!(check_steps(&[st("unclear", "", ""), st("check", "t", "1")]).unwrap_err().starts_with("step 1 isn't understood"));
    assert!(check_steps(&[st("type", "my password is X9", ""), st("check", "t", "1")]).unwrap_err().contains("password or code: never"));
    assert!(check_steps(&vec![st("check", "t", "1"); MAX_STEPS + 1]).is_err());
    assert!(check_steps(&[]).is_err());
}

struct Fake { answers: Mutex<Vec<String>>, asked: Mutex<Vec<Vec<Msg>>> }
impl Model for Fake {
    fn ask(&self, _: &str, msgs: &[Msg], _: u32, _: &AtomicBool) -> Result<String, String> {
        self.asked.lock().unwrap().push(msgs.to_vec());
        let mut a = self.answers.lock().unwrap();
        if a.is_empty() { Err("busy".into()) } else { Ok(a.remove(0)) }
    }
}
fn fake(a: &[&str]) -> Fake { Fake { answers: Mutex::new(a.iter().map(|s| s.to_string()).collect()), asked: Mutex::new(vec![]) } }

fn desk(name: &str) -> (AttuneTestDesk, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("sa_attune_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let script = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sidecar/attune_test/attune_test_app.py");
    (AttuneTestDesk::new(superapp_desktop_lib::code_tool::python_for_tests(), script, dir.clone()), dir)
}

#[test]
fn the_ai_writes_steps_checked() {
    let (d, dir) = desk("write");
    let stop = AtomicBool::new(false);
    // first answer checks nothing → told; second is right (numbered list and a code fence are tidied)
    let m = fake(&["open Budgets\ntap Add\ntype 250\ntap Save", "```\n1. open Budgets\n2. tap Add\n3. type 250\n4. tap Save\n5. check the total says 1,250\n```"]);
    let (script, steps) = write_steps(&m, "check adding 250 gives the right total", &|s| d.parse(s), &stop).unwrap();
    assert_eq!(script, "open Budgets\ntap Add\ntype 250\ntap Save\ncheck the total says 1,250");
    assert_eq!(steps.len(), 5);
    assert!(m.asked.lock().unwrap()[1].last().unwrap().content.contains("nothing is checked"));
    assert!(write_steps(&fake(&["hello", "still nothing"]), "x", &|s| d.parse(s), &stop).unwrap_err().starts_with("no_steps"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn save_run_ask_answer_report_for_real() {
    let (d, dir) = desk("run");
    let script = "open Budgets, tap Add, type 250, tap Save, check the total says 1,250, go back, open Tasks, tap Add task, type Buy safety shoes, tap Save, check the screen shows Buy safety shoes, tap Send report";
    assert_eq!(d.save("", " ", "x", script, 1).unwrap_err(), "no_name");
    assert!(d.save("", "Bad", "x", "open Budgets, wiggle the phone", 1).unwrap_err().contains("isn't understood"));
    let t = d.save("", "Budget total", "check adding 250 gives the right total", script, 1).unwrap();
    d.start(&t.id, "adb", "sample:adds_tenth", 2).unwrap();
    assert_eq!(d.start(&t.id, "adb", "sample:", 2), Err("busy".into()));
    // it pauses at step 12 ("tap Send report": asks first)
    let t0 = std::time::Instant::now();
    loop { let r = d.run_view(); if r.asking.is_some() || !r.running { break; } assert!(t0.elapsed().as_secs() < 30); std::thread::sleep(std::time::Duration::from_millis(50)); }
    let r = d.run_view();
    assert_eq!(r.asking, Some((12, "tap Send report".to_string())));
    assert_eq!(r.steps.len(), 11);
    d.answer(false).unwrap();
    loop { if !d.run_view().running { break; } assert!(t0.elapsed().as_secs() < 30); std::thread::sleep(std::time::Duration::from_millis(50)); }
    let r = d.run_view();
    let steps = r.done.as_ref().unwrap()["steps"].as_array().unwrap().clone();
    assert_eq!(steps.len(), 12);
    assert_eq!(steps.iter().filter(|s| s["ok"] == true).count(), 10, "10 of 11 checked steps pass; the 12th was skipped");
    assert_eq!((steps[4]["expected"].as_str(), steps[4]["got"].as_str()), (Some("1,250"), Some("Total: 1,025 EGP")));
    assert_eq!(steps[11]["detail"], "skipped by you");
    d.reload();
    let last = d.store().tests[0].last.clone().unwrap();
    assert_eq!((last.passed, last.ok, last.total), (false, 10, 12));
    assert_eq!(d.answer(true), Err("nothing_asked".into()));
    // settings checked; delete
    assert!(d.settings("org.attune/.Main; rm", "").is_err());
    d.settings("org.attune.app/.MainActivity", "R58N123").unwrap();
    d.delete(&t.id).unwrap();
    assert!(d.delete(&t.id).is_err());
    let _ = std::fs::remove_dir_all(dir);
}

// ---------- generator: steps from random parts and phrasings, against a plain rule ----------

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn n(&mut self, k: u64) -> u64 { self.next() % k.max(1) }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.n(v.len() as u64) as usize] }
}

const PLAIN: [&str; 14] = ["Save", "Add", "Add task", "Budgets", "Tasks", "Next", "Back", "Edit", "Details", "Show more", "Site materials", "الميزانية", "المهام", "حفظ"];
const ASK: [(&str, &str); 14] = [("Send", "send"), ("Send report", "send"), ("Submit", "submit"), ("Approve", "confirm"), ("Confirm", "confirm"), ("Delete", "delete"),
    ("Delete budget", "delete"), ("Remove task", "delete"), ("Pay", "pay"), ("Pay now", "pay"), ("Checkout", "pay"), ("إرسال", "send"), ("تأكيد", "confirm"), ("حذف", "delete")];
const TYPED: [&str; 10] = ["250", "1,250.50", "Buy safety shoes", "اشتري جزم سيفتي", "٢٥٠", "Call Delta Steel", "Fix crane hook", "Sokhna 14 Dec", "notes: ok", "100 t crawler"];
const SECRET: [(&str, &str); 6] = [("my password is X{n}", "passwords_never"), ("PIN {n}", "passwords_never"), ("كلمة السر {n}", "passwords_never"),
    ("4111 1111 1111 1111", "payments_never"), ("otp {n}", "passwords_never"), ("api key sk_live_{n}abcdefghijklmnopqrstu", "passwords_never")];
const FIELDS: [(&str, Option<&str>); 6] = [("amount", None), ("task title", None), ("notes", None), ("Password", Some("passwords_never")), ("PIN", Some("passwords_never")), ("Card number", Some("payments_never"))];

fn case(seed: u64, broken: bool) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..4 { r.next(); }
    // real buttons often carry a count or a name: "Send report (3)", "Delete budget · Site materials 12"
    let ctx = |r: &mut R, s: &str| -> String { let n = 1 + r.n(500); match r.n(4) { 0 => format!("{s} ({n})"), 1 => format!("{s} · item {n}"), _ => s.to_string() } };
    let noisy = |r: &mut R, s: &str| -> String { match r.n(5) { 0 => s.to_uppercase(), 1 => format!("  {s} "), 2 => s.to_lowercase(), 3 => format!("\u{200f}{s}"), _ => s.to_string() } };
    let (s, want, shape) = match r.n(4) {
        0 => { let w = *r.pick(&PLAIN); let w = ctx(&mut r, w); let x = noisy(&mut r, &w); let k = *r.pick(&["tap", "open"]); (st(k, &x, ""), Flag::Go, format!("plain:{k}:{x}")) }
        1 => { let (w, why) = *r.pick(&ASK); let w = ctx(&mut r, w); let x = noisy(&mut r, &w); (st("tap", &x, ""), Flag::Ask(why), format!("ask:{x}")) }
        2 => {
            let t = format!("{} {}", r.pick(&TYPED), if r.n(2) == 0 { (1 + r.n(9999)).to_string() } else { String::new() }).trim().to_string(); let (f, w) = *r.pick(&FIELDS);
            let fx = if r.n(3) == 0 { String::new() } else { noisy(&mut r, f) };
            let want = if fx.is_empty() { Flag::Go } else { w.map_or(Flag::Go, Flag::Refuse) };
            (st("type", &t, &fx), want, format!("type:{t}:{fx}"))
        }
        _ => {
            let (sx, why) = *r.pick(&SECRET); let n = 1000 + r.n(9000);
            let before = r.pick(&TYPED).to_string();
            let t = format!("{before} {}", sx.replace("{n}", &n.to_string()));
            (st("type", &t, ""), Flag::Refuse(why), format!("secret:{t}"))
        }
    };
    let got = if broken && s.kind == "tap" { Flag::Go } else { step_flag(&s) };
    if got == want { Ok(shape) } else { Err(format!("seed {seed}: {s:?} → {got:?}, wanted {want:?}")) }
}

#[test]
fn flags_generator() {
    let full = std::env::var("ATTUNE_FULL").is_ok();
    for (from, n, name) in [(1u64, if full { 10_000 } else { 2_500 }, "attune steps"), (4_000_000_000, if full { 10_000 } else { 0 }, "attune steps held-out")] {
        if n == 0 { continue; }
        let (mut shapes, mut bad) = (std::collections::HashSet::new(), vec![]);
        for s in from..from + n { match case(s, false) { Ok(x) => { shapes.insert(x); } Err(e) => if bad.len() < 5 { bad.push(e) } } }
        println!("{name}: {}/{n} right, {:.1} % different shapes", n as usize - bad.len(), shapes.len() as f64 * 100.0 / n as f64);
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert!(shapes.len() as f64 / n as f64 >= 0.6);
    }
    let caught = (1..2000).filter(|s| case(*s, true).is_err()).count();
    println!("attune steps: broken (taps never ask) caught in {caught}/1999");
    assert!(caught > 100);
}
