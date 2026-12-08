//! S: the strength runner and store, with a stand-in model (the real models run on the PX13).
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use superapp_desktop_lib::strength_store::{asked, run, Cell, Run, StrengthStore, Table, PER_CELL};
use superapp_engine::rng::Rng;
use superapp_engine::strength::{Question, AREAS};

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_strength_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

/// A right answer the way a model writes it (the grader is tested on 10,000 shapes in the engine).
fn good(q: &Question) -> String {
    if !q.words.is_empty() { return format!("Answer: {}", q.words[0][0]); }
    if q.arabic { format!("يبقى {}\nالإجابة: {}", q.numbers.join(" و "), q.numbers.join(" و ")) } else { format!("Answer: {}", q.numbers.join(", ")) }
}

/// 10,000 graded answers: a stand-in model with its own chance of being right per area × level × tools,
/// sometimes silent (None) or answering wrong; the tables must equal our own count exactly.
#[test]
fn tables_match_every_answer_10000() {
    let mut r = Rng::new(20_261_206);
    let mut checked = 0;
    let mut runs = 0;
    while checked < 10_000 {
        runs += 1;
        let chance: HashMap<(String, u8, bool), u64> = AREAS.iter().flat_map(|a| (1..=5u8).flat_map(move |l| [true, false].map(|t| ((a.to_string(), l, t), 0))))
            .map(|(k, _)| (k, r.range(0, 100))).collect();
        let models: Vec<String> = (0..r.range(1, 3)).map(|i| format!("m{i}")).collect();
        let mut mine: HashMap<(String, bool), Table> = HashMap::new();
        let mut rr = Rng::new(r.next_u64());
        let mut ask = |q: &Question, m: &str, tools: bool| {
            let ok = rr.range(0, 99) < chance[&(q.area.to_string(), q.level, tools)];
            let silent = rr.chance(5);
            mine.entry((m.to_string(), tools)).or_default().add(q, ok && !silent);
            if silent { None } else if ok { Some(good(q)) } else { Some("Answer: 999999".into()) }
        };
        let cancel = AtomicBool::new(false);
        let mut last = None;
        let (res, finished) = run("compare", r.next_u64(), 2, &models, &mut ask, &mut |p| last = Some(p), &cancel);
        assert!(finished);
        let last = last.unwrap();
        assert_eq!((last.done, last.total), (2 * 25 * 2 * models.len(), 2 * 25 * 2 * models.len()));
        for m in &res {
            assert_eq!(m.with_tools, mine[&(m.model.clone(), true)], "{} with tools", m.model);
            assert_eq!(m.without_tools, mine[&(m.model.clone(), false)], "{} without tools", m.model);
            checked += m.with_tools.cells.iter().flatten().map(|c| c.total).sum::<u32>() as usize * 2;
        }
    }
    println!("strength runner: {checked} answers in {runs} runs, tables exact");
}

#[test]
fn stop_keeps_what_was_asked() {
    let cancel = AtomicBool::new(false);
    let mut n = 0;
    let mut ask = |q: &Question, _: &str, _: bool| { n += 1; if n == 30 { cancel.store(true, Ordering::SeqCst); } Some(good(q)) };
    let (res, finished) = run("auto", 1, PER_CELL, &["auto".to_string()], &mut ask, &mut |_| {}, &cancel);
    assert!(!finished);
    let t: u32 = res[0].with_tools.cells.iter().flatten().chain(res[0].without_tools.cells.iter().flatten()).map(|c| c.total).sum();
    assert_eq!(t, 30, "stops between questions, nothing invented");
    assert!(res[0].with_tools.cells.iter().flatten().all(|c| c.right == c.total));
}

#[test]
fn the_question_asks_for_an_answer_line_in_its_language() {
    let mut r = Rng::new(3);
    let ar = superapp_engine::strength::question(&mut r, "arabic", 2);
    assert!(asked(&ar).contains("الإجابة:"));
    let en = superapp_engine::strength::question(&mut r, "maths", 2);
    assert!(asked(&en).ends_with("\"Answer: <the result>\"."));
}

fn a_run(kind: &str, models: &[&str], version: &str, at: u64) -> Run {
    let mut t = Table::default();
    t.cells[0][4] = Cell { right: 1, total: 4 };
    Run { kind: kind.into(), at_ms: at, took_ms: 2_400_000, models: models.iter().map(|s| s.to_string()).collect(), version: version.into(), seed: at, per_cell: PER_CELL, finished: true,
        results: vec![superapp_desktop_lib::strength_store::ModelResult { model: "auto".into(), with_tools: t.clone(), without_tools: t }] }
}

#[test]
fn store_keeps_10_reminds_after_a_change_and_survives_a_broken_file() {
    let d = tmp("store");
    let s = StrengthStore::new(d.join("strength.json"));
    let v = s.view(&["jais".into(), "brain".into()], "1.0");
    assert!(v.latest.is_none() && !v.stale, "no run yet: no reminder, the screen shows example numbers");
    assert_eq!(v.minutes, 40, "100 questions × 2 × 12 s guess");
    for i in 0..12 { s.add(a_run(if i == 5 { "compare" } else { "auto" }, &["brain", "jais"], "1.0", i)).unwrap(); }
    assert_eq!(s.load().runs.len(), 10);
    let v = s.view(&["jais".into(), "brain".into()], "1.0");
    assert_eq!(v.latest.as_ref().unwrap().at_ms, 11);
    assert_eq!(v.compare.as_ref().unwrap().at_ms, 5);
    assert!(!v.stale);
    assert_eq!(v.minutes, 40, "measured: 2,400 s for 200 answers = 12 s each");
    assert_eq!(v.compare_minutes, 80);
    assert!(s.view(&["brain".into()], "1.0").stale, "a model went away");
    assert!(s.view(&["jais".into(), "brain".into(), "coder".into()], "1.0").stale, "a new model");
    assert!(s.view(&["jais".into(), "brain".into()], "1.1").stale, "the app was updated");
    assert_eq!(v.latest.unwrap().results[0].with_tools.cells[0][4].pct(), Some(25));
    // a broken file: the backup is read, nothing lost
    std::fs::write(d.join("strength.json"), "{ broken").unwrap();
    assert_eq!(s.load().runs.len(), 10);
    assert_eq!(Cell::default().pct(), None);
    let _ = std::fs::remove_dir_all(d);
}
