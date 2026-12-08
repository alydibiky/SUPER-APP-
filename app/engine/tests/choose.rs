//! Auto chooser tests: 10,000 + 10,000 held-out + 2,500 sample random situations (teams, downloads,
//! loaded models, pins, memory, Ali's own pick). The oracle is written separately from the code: it
//! checks the RULES (feasibility, order, minimal unloading), not a copy of the algorithm.

use std::collections::HashSet;
use superapp_engine::choose::*;
use superapp_engine::memory::Loaded;
use superapp_engine::rng::Rng;

const IDS: [&str; 9] = ["brain", "brain-small", "jais", "gemma", "coder", "coder-small", "emb", "rerank", "fanar"];

fn case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng::new(seed);
    let tag = |s: String| format!("seed {seed}: {s}");
    let big = if hard { 4_000_000 } else { 100_000 };
    // sizes in MB; HARD: huge numbers too
    let mut sizes: Vec<u64> = Vec::new();
    for _ in IDS { let huge = hard && r.chance(5); sizes.push(if huge { r.range(u64::MAX / 4, u64::MAX / 2) } else { r.range(500, big) }); }
    let size = |id: &str| sizes[IDS.iter().position(|x| *x == id).unwrap()];
    let mut team: Team = Vec::new();
    for job in ALL_JOBS {
        if hard && r.chance(10) { continue; } // a job with no list at all
        let n = r.range(0, 3) as usize;
        let mut ids: Vec<String> = (0..n).map(|_| IDS[r.range(0, 8) as usize].to_string()).collect();
        if hard && r.chance(20) && !ids.is_empty() { let d = ids[0].clone(); ids.push(d); } // duplicates
        team.push((job, ids));
    }
    let mut installed: Vec<(String, u64)> = Vec::new();
    for id in IDS { if r.chance(65) { installed.push((id.to_string(), size(id))); } }
    let mut loaded: Vec<Loaded> = Vec::new();
    for (id, s) in &installed {
        if r.chance(40) { let pinned = r.chance(25); let last_used = r.range(0, 20); loaded.push(Loaded { id: id.clone(), size_mb: *s, pinned, last_used }); }
    }
    let budget = r.range(1_000, if hard { 9_000_000 } else { 300_000 });
    let reserve = r.range(0, budget / 4);
    let job = ALL_JOBS[r.range(0, 5) as usize];
    let roll = r.range(0, 9);
    let manual: Option<String> = match roll { 0 => Some(IDS[r.range(0, 8) as usize].to_string()), 1 if hard => Some("not-a-model".into()), _ => None };
    let got = decide(job, &team, &installed, manual.as_deref(), &loaded, budget, reserve);

    // ---------- oracle ----------
    let usable = budget.saturating_sub(reserve) as u128;
    let is_inst = |id: &str| installed.iter().any(|(i, _)| i == id);
    let pinned_sum: u128 = loaded.iter().filter(|m| m.pinned).map(|m| m.size_mb as u128).sum();
    let feasible = |id: &str| loaded.iter().any(|m| m.id == id) || (size(id) as u128 <= usable && pinned_sum + size(id) as u128 <= usable);
    let own: Vec<String> = team.iter().filter(|(j, _)| *j == job).flat_map(|(_, v)| v.clone()).collect();
    let general: Vec<String> = team.iter().filter(|(j, _)| *j == Job::General).flat_map(|(_, v)| v.clone()).collect();
    let check_unload = |model: &str, unload: &[String]| -> Result<(), String> {
        if loaded.iter().any(|m| m.id == model) { return if unload.is_empty() { Ok(()) } else { Err("unloads for a model already loaded".into()) }; }
        let mut used: u128 = loaded.iter().map(|m| m.size_mb as u128).sum();
        for u in unload {
            let m = loaded.iter().find(|m| &m.id == u).ok_or(format!("unloads {u}, which is not loaded"))?;
            if m.pinned { return Err(format!("unloads pinned {u}")); }
            // minimal: before this unload it did not fit yet
            if used + size(model) as u128 <= usable { return Err(format!("unloaded {u} although it already fitted")); }
            used -= m.size_mb as u128;
            // least recently used first among the unpinned that stay
            if loaded.iter().any(|k| !k.pinned && !unload.contains(&k.id) && k.last_used < m.last_used) { return Err(format!("unloaded {u} before an older one")); }
        }
        if used + size(model) as u128 > usable { return Err("still does not fit after unloading".into()); }
        Ok(())
    };
    let shape;
    match (&manual, &got) {
        (Some(m), _) if is_inst(m) => match &got {
            Ok(d) => { if d.model != *m || d.why != Why::Manual { return Err(tag(format!("manual {m} not used: {d:?}"))); } check_unload(m, &d.unload).map_err(&tag)?; shape = "manual-ok" }
            Err(ChooseError::ManualDoesNotFit { model, .. }) => { if model != m || feasible(m) { return Err(tag(format!("manual {m} refused but it fits"))); } shape = "manual-nofit" }
            Err(e) => return Err(tag(format!("manual {m}: {e:?}"))),
        },
        _ => {
            let mut order: Vec<String> = Vec::new();
            for id in own.iter().chain(general.iter()) { if !order.contains(id) { order.push(id.clone()); } }
            let expected = order.iter().find(|id| is_inst(id) && feasible(id));
            match (&got, expected) {
                (Ok(d), Some(e)) => {
                    if &d.model != e { return Err(tag(format!("chose {}, expected {e}", d.model))); }
                    check_unload(&d.model, &d.unload).map_err(&tag)?;
                    let want_why = if own.first() == Some(&d.model) { Why::Best } else { Why::Fallback };
                    if d.why != want_why { return Err(tag(format!("why {:?}, expected {want_why:?}", d.why))); }
                    let want_sugg = own.first().filter(|id| !is_inst(id)).cloned();
                    if d.suggest_download != want_sugg { return Err(tag(format!("suggest {:?}, expected {want_sugg:?}", d.suggest_download))); }
                    let want_missing = manual.clone().filter(|m| !is_inst(m));
                    if d.manual_missing != want_missing { return Err(tag("manual_missing wrong".into())); }
                    shape = if d.unload.is_empty() { "ok" } else { "ok-unload" };
                }
                (Err(ChooseError::NothingDownloaded), None) if !order.iter().any(|id| is_inst(id)) => shape = "none-downloaded",
                (Err(ChooseError::NothingFits { tried }), None) => {
                    let want: Vec<String> = order.iter().filter(|id| is_inst(id)).cloned().collect();
                    if *tried != want || want.is_empty() { return Err(tag(format!("tried {tried:?}, expected {want:?}"))); }
                    shape = "nothing-fits";
                }
                (g, e) => return Err(tag(format!("got {g:?}, expected {e:?}"))),
            }
        }
    }
    let chosen = got.as_ref().map(|d| format!("{}-u{}", d.model, d.unload.len())).unwrap_or_default();
    Ok(format!("{job:?}/{shape}/{chosen}/m{}/i{}/l{}/p{}/t{}", manual.is_some() as u8, installed.len(), loaded.len(), loaded.iter().filter(|m| m.pinned).count(), own.len()))
}

fn run(name: &str, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize) {
    let (mut pass, mut total) = (0, 0);
    let mut shapes = HashSet::new();
    let mut kinds = HashSet::new();
    let mut fails = Vec::new();
    for s in seeds {
        total += 1;
        match case(s, s % 2 == 0) {
            Ok(sig) => { pass += 1; kinds.insert(sig.split('/').nth(1).unwrap().to_string()); shapes.insert(sig); }
            Err(e) => if fails.len() < 8 { fails.push(e) },
        }
    }
    println!("{name}: {pass}/{total} passed ({:.2} %), {} shapes ({:.0} %), outcomes {kinds:?}", pass as f64 * 100.0 / total as f64, shapes.len(), shapes.len() as f64 * 100.0 / total as f64);
    for f in &fails { println!("  FAIL {f}"); }
    (pass, total)
}

#[test]
fn choose_main_10k() { let (p, t) = run("choose main", 1..=10_000); assert_eq!(p, t); }
#[test]
fn choose_held_out_10k() { let (p, t) = run("choose held-out", 900_001..=910_000); assert_eq!(p, t); }
#[test]
fn choose_sample_2500_every_run() {
    let seed = 7_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 1_000) * 2_500;
    let (p, t) = run("choose sample", seed..=seed + 2_499);
    assert_eq!(p, t, "seeds {seed}..");
}

/// Ali's real Team P with real sizes (MB): the screen's own example must come out as shown.
#[test]
fn team_p_example() {
    let s = |v: &str| v.to_string();
    let team: Team = vec![
        (Job::General, vec![s("brain")]),
        (Job::EgyptianArabic, vec![s("jais")]),
        (Job::Search, vec![s("emb")]),
        (Job::Coding, vec![s("coder")]),
        (Job::SecondOpinion, vec![s("gemma")]),
        (Job::Photos, vec![s("brain"), s("gemma")]),
    ];
    let installed = vec![(s("brain"), 67_300), (s("emb"), 5_500), (s("jais"), 22_400), (s("gemma"), 18_300)];
    let loaded = vec![Loaded { id: s("brain"), size_mb: 67_300, pinned: true, last_used: 5 }, Loaded { id: s("emb"), size_mb: 5_500, pinned: false, last_used: 3 }];
    // Egyptian Arabic: Jais fits next to the brain (72.8 + 22.4 = 95.2 of 96 GB)
    let d = decide(Job::EgyptianArabic, &team, &installed, None, &loaded, 96_000, 0).unwrap();
    assert_eq!((d.model.as_str(), d.why.clone(), d.unload.is_empty()), ("jais", Why::Best, true));
    // Coding: the coder isn't downloaded → the brain answers, and the coder is offered
    let d = decide(Job::Coding, &team, &installed, None, &loaded, 96_000, 0).unwrap();
    assert_eq!((d.model.as_str(), d.why.clone(), d.suggest_download.as_deref()), ("brain", Why::Fallback, Some("coder")));
    // Ali picks Gemma himself: search is unloaded to make room (67.3 + 5.5 + 18.3 = 91.1 > 90 usable)
    let d = decide(Job::General, &team, &installed, Some("gemma"), &loaded, 96_000, 6_000).unwrap();
    assert_eq!((d.model.as_str(), d.why.clone(), d.unload.clone()), ("gemma", Why::Manual, vec![s("emb")]));
}
