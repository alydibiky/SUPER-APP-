//! The daily agent's tasks (LC2 + LC3): exact cases with Egypt's real weekend and holidays, then a generator of 10,000
//! schedules (+ held-out) checked against a plain day-by-day count; the read_site tool through the tool box; the
//! Needs-you report; the assistant's new "tasks" source starting on for an existing assistant.
//! AGENT_FULL=1 runs 10,000 + 10,000 held-out; the normal run keeps a 2,500 sample at 100 %.

use superapp_desktop_lib::agent_tasks::*;
use superapp_desktop_lib::sites_desk::{find_site, SiteReader};
use superapp_desktop_lib::sites_store::Page;
use superapp_desktop_lib::tool_box::ToolBox;
use superapp_engine::stream::ToolCall;
use superapp_tools::hijri::{Calc, Fixes};

fn cairo(y: i16, m: i8, d: i8, h: i8, mi: i8) -> u64 {
    let tz = jiff::tz::TimeZone::get("Africa/Cairo").unwrap();
    tz.to_timestamp(jiff::civil::date(y, m, d).at(h, mi, 0, 0)).unwrap().as_millisecond() as u64
}
fn hol() -> Vec<jiff::civil::Date> { holidays(&[2025, 2026, 2027], Calc::UmmAlQura, &Fixes::default()) }
fn task(at: u32, days: Days, made: u64, last: u64) -> Task {
    Task { id: "t1".into(), name: "Tenders".into(), instruction: "Check the tenders site for new crane tenders".into(), at, days, on: true, made_ms: made, last_run_ms: last, runs: vec![], archived: false }
}

#[test]
fn working_days_skip_the_weekend_and_holidays() {
    let h = hol();
    let d = |m: i8, dd: i8| jiff::civil::date(2026, m, dd);
    // Fri 11 Dec / Sat 12 Dec 2026: weekend; Sun 13 Dec: working
    assert!(!runs_on(&Days::Working, d(12, 11), &h) && !runs_on(&Days::Working, d(12, 12), &h) && runs_on(&Days::Working, d(12, 13), &h));
    // 7 Jan (Coptic Christmas) and 25 Apr (Sinai) 2026 are official holidays even on a weekday
    assert!(h.contains(&d(1, 7)) && !runs_on(&Days::Working, d(1, 7), &h));
    assert!(runs_on(&Days::Every, d(12, 11), &h));
    assert!(runs_on(&Days::Pick { days: vec![4] }, d(12, 11), &h) && !runs_on(&Days::Pick { days: vec![4] }, d(12, 12), &h));
}

#[test]
fn due_once_and_late_once() {
    let h = hol();
    let made = cairo(2026, 12, 1, 8, 0);
    // Thursday 10 Dec 09:00 → due at 09:00, not at 08:59
    let t = task(540, Days::Working, made, 0);
    assert_eq!(due(&t, cairo(2026, 12, 10, 8, 59), &h).map(|x| x.0), Some(cairo(2026, 12, 9, 9, 0)), "Wednesday's run is still owed");
    let t = task(540, Days::Working, made, cairo(2026, 12, 9, 9, 0));
    assert_eq!(due(&t, cairo(2026, 12, 10, 8, 59), &h), None);
    assert_eq!(due(&t, cairo(2026, 12, 10, 9, 0), &h), Some((cairo(2026, 12, 10, 9, 0), false)));
    // asleep Thursday 09:00 → Sunday 07:30: runs ONCE (Thursday's time), late; not again for the weekend
    assert_eq!(due(&t, cairo(2026, 12, 13, 7, 30), &h), Some((cairo(2026, 12, 10, 9, 0), true)));
    let t = task(540, Days::Working, made, cairo(2026, 12, 10, 9, 0));
    assert_eq!(due(&t, cairo(2026, 12, 13, 7, 30), &h), None);
    assert_eq!(next_slot(&t, cairo(2026, 12, 10, 9, 1), &h), Some(cairo(2026, 12, 13, 9, 0)), "next after Thursday is Sunday");
    // made at 10:00 for 09:00: tomorrow, not now
    let t = task(540, Days::Every, cairo(2026, 12, 12, 10, 0), 0);
    assert_eq!(due(&t, cairo(2026, 12, 12, 10, 5), &h), None);
    assert_eq!(due(&t, cairo(2026, 12, 13, 9, 0), &h).map(|x| x.1), Some(false));
    // switched off: never
    let mut t = task(540, Days::Every, made, 0);
    t.on = false;
    assert_eq!(due(&t, cairo(2026, 12, 13, 9, 0), &h), None);
    // off for 3 weeks: nothing older than 14 days... but the latest time is yesterday, so once, late
    let t = task(540, Days::Every, made, cairo(2026, 11, 20, 9, 0));
    assert_eq!(due(&t, cairo(2026, 12, 13, 8, 0), &h), Some((cairo(2026, 12, 12, 9, 0), true)));
}

#[test]
fn list_checks_words_and_keeps() {
    let dir = std::env::temp_dir().join(format!("agent_tasks_{}", std::process::id()));
    let f = dir.join("t.json");
    let s = Tasks::open(Some(f.clone()));
    assert_eq!(s.save("", "  ", "x", 540, &Days::Every, 1).unwrap_err(), "no_name");
    assert_eq!(s.save("", "a", " \u{200f} ", 540, &Days::Every, 1).unwrap_err(), "no_instruction");
    assert_eq!(s.save("", "a", "b", 1440, &Days::Every, 1).unwrap_err(), "bad_time");
    assert_eq!(s.save("", "a", "b", 60, &Days::Pick { days: vec![] }, 1).unwrap_err(), "bad_days");
    assert_eq!(s.save("", "a", "b", 60, &Days::Pick { days: vec![9] }, 1).unwrap_err(), "bad_days");
    // a day sent twice counts once
    let t = s.save("", " Tenders \u{200f}", "Check  the tenders site\nfor new crane tenders", 540, &Days::Pick { days: vec![6, 0, 6] }, 5).unwrap();
    assert_eq!((t.name.as_str(), t.instruction.as_str()), ("Tenders", "Check the tenders site\nfor new crane tenders"));
    assert_eq!(t.days, Days::Pick { days: vec![0, 6] });
    assert_eq!(days_words(&t.days), "Mon, Sun");
    // marked before running: a second start of the same time is refused (no double run after a crash)
    assert!(s.start(&t.id, 100) && !s.start(&t.id, 100));
    s.unstart(&t.id, 0);
    assert!(s.start(&t.id, 100));
    s.record(&t.id, Run { at_ms: 101, late: false, answer: "2 new tenders".into(), chat: Some("c1".into()), waiting: 1, failed: false, actions: vec![], done_ms: 0 });
    let again = Tasks::open(Some(f));
    assert_eq!(again.list()[0].runs[0].answer, "2 new tenders");
    // the run's words: the instruction is the plan; send/submit/sign-up/buy wait; never pay (LC3)
    let txt = run_text(&again.list()[0], true);
    for w in ["Do exactly this", "Check the tenders site", "waits for Ali's Yes", "never pay", "running late"] { assert!(txt.contains(w), "{w}"); }
    // changing the time doesn't run a time already passed today
    let c = again.save(&t.id, "Tenders", "x", 600, &Days::Every, 999).unwrap();
    assert_eq!(c.made_ms, 999);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn report_in_needs_you() {
    let t = task(540, Days::Working, 0, 0);
    let r = Run { at_ms: 1, late: true, answer: "Found 2 new tenders: crawler 100 t Port Said; mobile 60 t Suez.\nDrafted the reply.".into(), chat: Some("c9".into()), waiting: 1, failed: false, actions: vec![], done_ms: 0 };
    let n = notice(&t, 77, &r);
    assert_eq!((n.source.as_str(), n.kind.as_str(), n.title.as_str(), n.open.as_str()), ("tasks", "task", "Tenders: 1 waiting for your Yes", "chat:c9"));
    assert!(n.detail.starts_with("Ran late (the laptop was asleep). Found 2 new tenders") && n.urgent);
    assert_eq!(n.key, "task:t1:77");
    assert_eq!(notice(&t, 77, &Run { waiting: 0, late: false, ..r.clone() }).title, "Tenders: done");
    assert_eq!(notice(&t, 77, &Run { failed: true, ..r }).title, "Tenders: couldn't run");
}

#[test]
fn an_existing_assistant_gets_the_tasks_source_on() {
    let dir = std::env::temp_dir().join(format!("agent_duet_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("assistant.json");
    // the file as yesterday's version wrote it: 5 sources, Ali switched websites off
    {
        let d = superapp_desktop_lib::duet::Duet::open(Some(f.clone()));
        d.set(None, Some(("web", false)), None).unwrap();
    }
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    v["sources"].as_object_mut().unwrap().remove("tasks");
    std::fs::write(&f, v.to_string()).unwrap();
    let d = superapp_desktop_lib::duet::Duet::open(Some(f));
    assert!(d.watching("tasks"));
    assert!(!d.watching("web"), "Ali's own choice is kept");
    let _ = std::fs::remove_dir_all(dir);
}

// ---------- read_site through the tool box ----------

struct Fake;
impl SiteReader for Fake {
    fn sites(&self) -> Vec<(String, String, String)> {
        vec![("s1".into(), "Tenders site".into(), "tenders.example.gov.eg".into()), ("s2".into(), "Spare-parts supplier portal".into(), "parts.example.com".into())]
    }
    fn read(&self, id: &str) -> Result<Page, String> {
        match id {
            "s1" => Ok(Page { url: "https://tenders.example.gov.eg/".into(), text: "Tender 311/2026 · Port Said crane hire".into(), login_form: false, ..Default::default() }),
            _ => Ok(Page { url: "https://parts.example.com/login".into(), text: "Sign in".into(), login_form: true, ..Default::default() }),
        }
    }
}

#[test]
fn read_site_tool() {
    let tb = ToolBox { sites: Some(std::sync::Arc::new(Fake)), ..Default::default() };
    let spec = tb.specs().into_iter().find(|s| s.name == "read_site").expect("offered when there are sites");
    assert!(spec.description.contains("\"Tenders site\" (tenders.example.gov.eg)") && spec.description.contains("use site_act"));
    let call = |q: &str| { let mut n = None; let o = tb.exec(&ToolCall { id: "1".into(), name: "read_site".into(), arguments: serde_json::json!({ "site": q }).to_string() }, 0, &mut n); (o, n.unwrap()) };
    let (o, n) = call("tenders");
    assert!(n.ok && format!("{o:?}").contains("Tender 311/2026"), "{o:?}");
    let (o, n) = call("PARTS.example.com");
    assert!(!n.ok && n.output == "signed_out" && format!("{o:?}").contains("sign in once"));
    let (o, _) = call("bank.example.com");
    assert!(format!("{o:?}").contains("no such site"));
    // no sites → no tool
    assert!(ToolBox::default().specs().iter().all(|s| s.name != "read_site"));
    let l = Fake.sites();
    assert_eq!(find_site(&l, "s2").as_deref(), Some("s2"));
    assert_eq!(find_site(&l, "https://tenders.example.gov.eg/").as_deref(), Some("s1"));
    assert_eq!(find_site(&l, "example"), None, "two fit: ask, don't guess");
    assert_eq!(find_site(&l, "  spare-parts SUPPLIER   portal \u{200f}").as_deref(), Some("s2"));
}

// ---------- the generator ----------

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn n(&mut self, k: u64) -> u64 { self.next() % k.max(1) }
}

/// The plain way: walk every day from 15 days ago to today, keep the last time at or before now.
fn oracle(t: &Task, now: u64, h: &[jiff::civil::Date], utc: bool, no_holidays: bool) -> Option<(u64, bool)> {
    if !t.on { return None; }
    let tz = if utc { jiff::tz::TimeZone::UTC } else { jiff::tz::TimeZone::get("Africa/Cairo").unwrap() };
    let today = jiff::Timestamp::from_millisecond(now as i64).unwrap().to_zoned_datetime(tz.clone()).date();
    let mut best = None;
    for back in (0..=14i64).rev() {
        let d = today.checked_sub(jiff::Span::new().days(back)).unwrap();
        let wd = d.weekday();
        let ok = match &t.days {
            Days::Every => true,
            Days::Working => wd != jiff::civil::Weekday::Friday && wd != jiff::civil::Weekday::Saturday && (no_holidays || !h.contains(&d)),
            Days::Pick { days } => days.contains(&(wd.to_monday_zero_offset() as u8)),
        };
        if !ok { continue; }
        let s = tz.to_timestamp(d.at((t.at / 60) as i8, (t.at % 60) as i8, 0, 0)).unwrap().as_millisecond() as u64;
        if s <= now { best = Some(s); }
    }
    let s = best?;
    if t.last_run_ms >= s || s < t.made_ms { return None; }
    Some((s, now - s > 30 * 60 * 1000))
}

fn case(seed: u64, h: &[jiff::civil::Date]) -> (Task, u64, String) {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..3 { r.next(); }
    let start = cairo(2026, 1, 1, 0, 0);
    let now = start + r.n(360) * 86_400_000 + r.n(86_400_000);
    let at = match r.n(4) { 0 => 540, 1 => r.n(1440) as u32, 2 => 0, _ => 1439 - r.n(30) as u32 };
    let dk = r.n(3);
    let days = match dk { 0 => Days::Every, 1 => Days::Working, _ => { let mut v: Vec<u8> = (0..7).filter(|_| r.n(3) == 0).collect(); if v.is_empty() { v.push(r.n(7) as u8); } Days::Pick { days: v } } };
    let mk = r.n(4);
    let made = match mk { 0 => 0, 1 => now.saturating_sub(r.n(3 * 86_400_000)), 2 => now.saturating_sub(r.n(3_600_000)), _ => now.saturating_sub(40 * 86_400_000) };
    let lk = r.n(4);
    let last = match lk { 0 => 0, 1 => now.saturating_sub(r.n(86_400_000)), 2 => now.saturating_sub(r.n(10 * 86_400_000)), _ => now.saturating_sub(r.n(3_600_000)) };
    let mut t = task(at, days, made, last);
    t.on = r.n(10) != 0;
    let today = jiff::Timestamp::from_millisecond(now as i64).unwrap().to_zoned_datetime(jiff::tz::TimeZone::get("Africa/Cairo").unwrap()).date();
    let shape = format!("{dk}{:?}{mk}{lk}{}{}{}{}{}{}{}", t.days, today.day(), at / 120, today.weekday().to_monday_zero_offset(), h.contains(&today), today.month(), t.on, oracle(&t, now, h, false, false).map(|x| x.1).map_or("n".into(), |l| l.to_string()));
    (t, now, shape)
}

fn run_gen(from: u64, n: u64, h: &[jiff::civil::Date]) -> (u64, f64, Vec<String>) {
    let mut ok = 0;
    let mut shapes = std::collections::HashSet::new();
    let mut bad = vec![];
    for s in from..from + n {
        let (t, now, shape) = case(s, h);
        let got = due(&t, now, h);
        let want = oracle(&t, now, h, false, false);
        if got == want { ok += 1; shapes.insert(shape); } else if bad.len() < 5 { bad.push(format!("seed {s}: {t:?} now {now}: got {got:?}, expected {want:?}")); }
    }
    (ok, shapes.len() as f64 / n as f64, bad)
}

#[test]
fn generator_sample_and_full() {
    let h = hol();
    let full = std::env::var("AGENT_FULL").is_ok();
    let (n, held) = if full { (10_000, 10_000) } else { (2_500, 0) };
    let (ok, share, bad) = run_gen(1, n, &h);
    println!("schedules: {ok}/{n} right ({:.2} %), {:.1} % different shapes", ok as f64 * 100.0 / n as f64, share * 100.0);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert!(share >= 0.6, "only {:.1} % different shapes", share * 100.0);
    if held > 0 {
        let (ok, _, bad) = run_gen(5_000_000_000, held, &h);
        println!("schedules held-out: {ok}/{held}");
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    // broken versions are noticed: UTC instead of Egypt time; holidays forgotten
    let utc = (1..2000u64).filter(|s| { let (t, now, _) = case(*s, &h); oracle(&t, now, &h, true, false) != due(&t, now, &h) }).count();
    let noh = (1..2000u64).filter(|s| { let (t, now, _) = case(*s, &h); oracle(&t, now, &h, false, true) != due(&t, now, &h) }).count();
    println!("broken: UTC caught {utc}/1999, holidays forgotten caught {noh}/1999");
    assert!(utc > 100 && noh > 5);
}

// ---------- TLD: the Tasks lists, like Claude Duet ----------

fn a_run(at: u64, actions: usize, failed: bool, done: u64) -> Run {
    Run { at_ms: at, late: false, answer: format!("run {at}"), chat: None, waiting: actions, failed, actions: (0..actions).map(|i| format!("a{at}-{i}")).collect(), done_ms: done }
}

#[test]
fn lists_exact() {
    let mut t1 = task(540, Days::Working, 0, 0);
    t1.runs = vec![a_run(30, 1, false, 0), a_run(20, 0, false, 0), a_run(10, 1, false, 15)];
    let mut t2 = task(1020, Days::Every, 0, 0);
    t2.id = "t2".into(); t2.name = "Invoices".into();
    t2.runs = vec![a_run(25, 0, true, 0)];
    let mut t3 = task(600, Days::Every, 0, 0);
    t3.id = "t3".into(); t3.archived = true;
    let tasks = vec![t1, t2, t3];
    let b = board(&tasks, &|t| if t.archived || !t.on { None } else { Some(1000 + t.at as u64) }, Some("t2"), false);
    let at = |k: &str| b[k].as_array().unwrap().iter().map(|x| x["at_ms"].as_u64().unwrap_or(0)).collect::<Vec<_>>();
    assert_eq!(at("waiting"), vec![30, 25], "a step for the Yes, or a failed run; newest first");
    assert_eq!(at("resolved"), vec![20, 10], "a report only resolves itself; marked complete → resolved (newest first by when it resolved)");
    assert_eq!(b["active"][0]["task_id"], "t2");
    assert_eq!(b["upcoming"].as_array().unwrap().len(), 1, "running and archived tasks are not upcoming");
    assert_eq!(b["all"], 2 + 1 + 1 + 2);
    assert_eq!(b["scheduled"], serde_json::json!(["t1", "t2"]));
    assert_eq!(b["archived"], serde_json::json!(["t3"]));
    let p = board(&tasks, &|_| Some(5), None, true);
    assert!(p["upcoming"].as_array().unwrap().is_empty() && p["paused"] == true);

    // the kept list: complete, archive, pause
    let dir = std::env::temp_dir().join(format!("tld_{}", std::process::id()));
    let s = Tasks::open(Some(dir.join("t.json")));
    let t = s.save("", "Tenders", "Check tenders", 540, &Days::Working, 100).unwrap();
    s.record(&t.id, a_run(200, 1, false, 0));
    assert_eq!(s.complete(&t.id, 999, 300), Err("not_found"));
    s.complete(&t.id, 200, 300).unwrap();
    s.complete(&t.id, 200, 400).unwrap();
    assert_eq!(s.get(&t.id).unwrap().runs[0].done_ms, 300, "marked once; a second tap keeps the first time");
    s.archive(&t.id, true, 500).unwrap();
    assert_eq!(due(&s.get(&t.id).unwrap(), cairo(2026, 12, 13, 9, 5), &hol()), None, "archived never runs");
    s.archive(&t.id, false, 600).unwrap();
    assert_eq!(s.get(&t.id).unwrap().made_ms, 600, "brought back: missed times are not run");
    s.set_paused(true);
    let again = Tasks::open(Some(dir.join("t.json")));
    assert!(again.paused() && again.get(&t.id).unwrap().runs[0].done_ms == 300, "kept on disk");
    let _ = std::fs::remove_dir_all(dir);
}

/// The lists against a plain count: every run is in exactly one of Waiting on you / Resolved (Resolved keeps the 30
/// newest); Upcoming has every switched-on, not archived, not running task with a next time, unless paused.
fn check_lists(seed: u64, broken: bool) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let nt = 1 + r.n(6) as usize;
    let mut tasks = vec![];
    let mut shape = vec![];
    for i in 0..nt {
        let mut t = task(r.n(1440) as u32, Days::Every, 0, 0);
        t.id = format!("t{i}");
        t.on = r.n(100) < 75;
        t.archived = r.n(100) < 15;
        for k in 0..r.n(8) {
            let acts = if r.n(100) < 35 { 1 + r.n(3) as usize } else { 0 };
            let failed = r.n(100) < 10;
            let done = if r.n(100) < 30 { 5_000 + r.n(1000) } else { 0 };
            t.runs.push(a_run(1_000 + i as u64 * 100 + k, acts, failed, done));
            shape.push(format!("{}{}{}", acts.min(1), failed as u8, (done > 0) as u8));
        }
        shape.push(format!("{}{}|", t.on as u8, t.archived as u8));
        tasks.push(t);
    }
    let running = if r.n(100) < 30 { Some(format!("t{}", r.n(nt as u64))) } else { None };
    let paused = r.n(100) < 15;
    let has_next = |t: &Task| if t.on && !t.archived { Some(10_000 + t.at as u64) } else { None };
    let b = board(&tasks, &has_next, running.as_deref(), paused);
    // the plain count
    let waits = |x: &Run| x.done_ms == 0 && (!x.actions.is_empty() || x.failed || (broken && x.answer.ends_with('3')));
    let total: usize = tasks.iter().map(|t| t.runs.len()).sum();
    let w = tasks.iter().flat_map(|t| &t.runs).filter(|x| waits(x)).count();
    let res = (total - w).min(30);
    let up = if paused { 0 } else { tasks.iter().filter(|t| t.on && !t.archived && Some(t.id.clone()) != running).count() };
    let act = running.is_some() as usize;
    let len = |k: &str| b[k].as_array().map_or(usize::MAX, |a| a.len());
    let got = (len("waiting"), len("resolved"), len("upcoming"), len("active"), b["all"].as_u64().unwrap_or(0) as usize);
    let want = (w, res, up, act, w + res + up + act);
    // newest first, and a waiting run never also resolved
    let ws: Vec<u64> = b["waiting"].as_array().unwrap().iter().map(|x| x["at_ms"].as_u64().unwrap()).collect();
    let sorted = ws.windows(2).all(|p| p[0] >= p[1]);
    let both = b["resolved"].as_array().unwrap().iter().any(|x| ws.contains(&x["at_ms"].as_u64().unwrap()));
    if got == want && sorted && !both { Ok(format!("{}{}{}", shape.join(","), paused as u8, running.is_some() as u8)) } else { Err(format!("seed {seed}: got {got:?}, wanted {want:?}, sorted {sorted}, both {both}")) }
}

#[test]
fn lists_generator() {
    let full = std::env::var("AGENT_FULL").is_ok();
    let (n, held) = if full { (10_000u64, 10_000u64) } else { (2_500, 0) };
    for (from, count, name) in [(1u64, n, "lists"), (5_000_000_000, held, "lists held-out")] {
        if count == 0 { continue; }
        let mut shapes = std::collections::HashSet::new();
        let mut bad = vec![];
        for s in from..from + count { match check_lists(s, false) { Ok(x) => { shapes.insert(x); } Err(e) => if bad.len() < 5 { bad.push(e) } } }
        println!("{name}: {}/{count} right, {:.1} % different shapes", count as usize - bad.len().min(count as usize), shapes.len() as f64 * 100.0 / count as f64);
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert!(shapes.len() as f64 / count as f64 >= 0.6);
    }
    let caught = (1..2000).filter(|s| check_lists(*s, true).is_err()).count();
    println!("lists: broken version caught in {caught}/1999");
    assert!(caught > 100);
}
