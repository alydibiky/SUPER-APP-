//! Generators: thousands of varied cases per feature, each checked against an independent oracle
//! (a second, simpler way of working out the right answer) and against rules that must always hold.
//! Seeds 1..=10_000 = main set. Seeds 900_001.. = held-out set, only run after fixes.

use superapp_engine::backoff::{CrashGuard, Decision, RestartPolicy};
use superapp_engine::memory::{plan_load, Loaded, PlanError, Want};
use superapp_engine::probe::{choose, ProbeResult, Strategy};
use superapp_engine::rng::Rng;
use superapp_engine::status::{summarize, State};
use superapp_engine::supervisor::Event;
use std::collections::HashSet;

// ---------- backoff ----------
fn gen_policy(r: &mut Rng, hard: bool) -> RestartPolicy {
    if hard && r.chance(40) {
        let pick = |r: &mut Rng| [0, 1, 2, u64::MAX / 2, u64::MAX][r.range(0, 4) as usize];
        return RestartPolicy { base_ms: pick(r), max_ms: pick(r), window_ms: pick(r), max_crashes: r.range(0, 3) as usize };
    }
    RestartPolicy { base_ms: r.range(1, 5_000), max_ms: r.range(1, 120_000), window_ms: r.range(1, 1_200_000), max_crashes: r.range(1, 10) as usize }
}

fn backoff_case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng::new(seed);
    let p = gen_policy(&mut r, hard);
    let mut g = CrashGuard::new(p);
    let mut oracle: Vec<u64> = Vec::new();
    let mut now = r.range(0, 1_000_000);
    let steps = r.range(1, 30);
    let mut sig = format!("{:?}", p);
    for _ in 0..steps {
        // time moves: small, big, zero, or (hard mode) backwards
        now = match r.range(0, 9) {
            0 if hard => now.saturating_sub(r.range(0, 50_000)),
            1 => now,
            2 | 3 => now.saturating_add(r.range(p.window_ms.saturating_sub(5).min(10_000_000), p.window_ms.saturating_add(5).min(u64::MAX / 4))),
            _ => now.saturating_add(r.range(0, 60_000)),
        };
        oracle.retain(|&t| now.saturating_sub(t) < p.window_ms);
        oracle.push(now);
        let n = oracle.len();
        let want = if n > p.max_crashes {
            Decision::GiveUp
        } else {
            let mut d = p.base_ms;
            for _ in 1..n {
                d = d.saturating_mul(2);
            }
            Decision::RestartAfter(d.min(p.max_ms))
        };
        let got = g.on_crash(now);
        sig.push_str(&format!("|{now}:{n}"));
        if got != want {
            return Err(format!("seed {seed}: policy {p:?} at {now}: got {got:?}, want {want:?}"));
        }
        if let Decision::RestartAfter(d) = got {
            if d > p.max_ms {
                return Err(format!("seed {seed}: delay {d} above max {}", p.max_ms));
            }
        }
    }
    Ok(sig)
}

// ---------- memory ----------
const MB_PER_GB: u64 = 1024;

fn gen_memory(r: &mut Rng, hard: bool) -> (u64, u64, Vec<Loaded>, Want) {
    let budget = if hard && r.chance(15) { [0, 1, u64::MAX][r.range(0, 2) as usize] } else { r.range(8, 128) * MB_PER_GB };
    let reserve = if hard && r.chance(15) { [0, budget, budget.saturating_add(1)][r.range(0, 2) as usize] } else { r.range(0, 8) * MB_PER_GB };
    let n = r.range(0, 7) as usize;
    let mut loaded = Vec::new();
    for i in 0..n {
        let size = if hard && r.chance(10) { [0, 1, u64::MAX / 3][r.range(0, 2) as usize] } else { r.range(1, 80_000) };
        let last = if hard && r.chance(30) { 5 } else { r.range(0, 1_000) }; // ties on purpose
        loaded.push(Loaded { id: format!("m{i}"), size_mb: size, pinned: r.chance(25), last_used: last });
    }
    let want = if n > 0 && r.chance(10) {
        let m = &loaded[r.range(0, n as u64 - 1) as usize];
        Want { id: m.id.clone(), size_mb: m.size_mb }
    } else {
        let usable = budget.saturating_sub(reserve);
        let used: u64 = loaded.iter().fold(0u64, |a, m| a.saturating_add(m.size_mb));
        let free = usable.saturating_sub(used);
        // hard mode: exact-fit boundaries, one over, zero, everything
        let size = if hard && r.chance(50) { [free, free.saturating_add(1), 0, usable, usable.saturating_add(1)][r.range(0, 4) as usize] } else { r.range(1, 90_000) };
        Want { id: "new".into(), size_mb: size }
    };
    (budget, reserve, loaded, want)
}

fn memory_case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng::new(seed);
    let (budget, reserve, loaded, want) = gen_memory(&mut r, hard);
    let got = plan_load(budget, reserve, &loaded, &want);
    let sig = format!("{budget}/{reserve}/{:?}/{:?}", loaded.iter().map(|m| (m.size_mb, m.pinned, m.last_used)).collect::<Vec<_>>(), want.size_mb);
    let usable = budget.saturating_sub(reserve);
    let sum = |v: &mut dyn Iterator<Item = &Loaded>| v.fold(0u64, |a, m| a.saturating_add(m.size_mb));
    // Oracle.
    if loaded.iter().any(|m| m.id == want.id) {
        return if got == Ok(vec![]) { Ok(sig) } else { Err(format!("seed {seed}: already loaded but got {got:?}")) };
    }
    if want.size_mb > usable {
        return match got {
            Err(PlanError::TooBig { .. }) => Ok(sig),
            _ => Err(format!("seed {seed}: should be TooBig, got {got:?}")),
        };
    }
    let pinned_used = sum(&mut loaded.iter().filter(|m| m.pinned));
    // Oracle fix (found by the generator): compare totals, not "free" space. "Free" clamps at 0 and hides
    // pinned models that already exceed the budget, which made the first oracle wrong for 0 MB models.
    let fits_after_all_unpinned = pinned_used.saturating_add(want.size_mb) <= usable;
    match got {
        Err(PlanError::PinnedInTheWay { .. }) => {
            if fits_after_all_unpinned {
                return Err(format!("seed {seed}: said pinned in the way, but pinned {pinned_used} + {} ≤ {usable}", want.size_mb));
            }
            Ok(sig)
        }
        Err(e) => Err(format!("seed {seed}: unexpected {e:?}")),
        Ok(ids) => {
            let set: HashSet<&String> = ids.iter().collect();
            if set.len() != ids.len() {
                return Err(format!("seed {seed}: unloads the same model twice"));
            }
            for id in &ids {
                match loaded.iter().find(|m| &m.id == id) {
                    Some(m) if !m.pinned => {}
                    _ => return Err(format!("seed {seed}: unloads pinned or unknown {id}")),
                }
            }
            let remain = sum(&mut loaded.iter().filter(|m| !set.contains(&m.id)));
            if remain.saturating_add(want.size_mb) > usable {
                return Err(format!("seed {seed}: plan does not fit: {remain} + {} > {usable}", want.size_mb));
            }
            // Minimal: without the last unload it would not fit.
            if let Some(last) = ids.last() {
                let back = loaded.iter().find(|m| &m.id == last).unwrap().size_mb;
                if remain.saturating_add(back).saturating_add(want.size_mb) <= usable {
                    return Err(format!("seed {seed}: unloaded {last} without needing to"));
                }
            }
            // LRU order: every unloaded model was used no later than any kept unpinned model.
            let max_out = ids.iter().map(|id| loaded.iter().find(|m| &m.id == id).unwrap().last_used).max();
            if let Some(mo) = max_out {
                if loaded.iter().any(|m| !m.pinned && !set.contains(&m.id) && m.last_used < mo) {
                    return Err(format!("seed {seed}: kept an older model and unloaded a newer one"));
                }
            }
            Ok(sig)
        }
    }
}

// ---------- probe ----------
fn probe_case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng::new(seed);
    let n = r.range(0, 6) as usize;
    let mut v = Vec::new();
    for i in 0..n {
        let strategy = match i % 3 { 0 => Strategy::VulkanFull, 1 => Strategy::RocmFull, _ => Strategy::SplitCpuMoe { cpu_moe_layers: r.range(0, 48) as u32 } };
        let tok = if hard && r.chance(20) { [0.0, -1.0, f64::NAN, f64::INFINITY, 12.5][r.range(0, 4) as usize] } else { (r.range(0, 600) as f64) / 10.0 };
        v.push(ProbeResult { strategy, loaded: r.chance(80), stable: r.chance(85), tok_s: tok });
    }
    let got = choose(&v);
    // Oracle: fastest valid; first one wins ties.
    let mut want: Option<(usize, f64)> = None;
    for (i, p) in v.iter().enumerate() {
        if p.loaded && p.stable && p.tok_s.is_finite() && p.tok_s > 0.0 && want.is_none_or(|(_, t)| p.tok_s > t) {
            want = Some((i, p.tok_s));
        }
    }
    let want = want.map(|(i, _)| v[i].strategy);
    let sig = format!("{:?}", v.iter().map(|p| (p.loaded, p.stable, p.tok_s.to_bits())).collect::<Vec<_>>());
    if got == want { Ok(sig) } else { Err(format!("seed {seed}: got {got:?}, want {want:?}")) }
}

// ---------- status ----------
fn random_event(r: &mut Rng) -> Event {
    match r.range(0, 7) {
        0 => Event::Started,
        1 => Event::Healthy,
        2 => Event::Exited(if r.chance(30) { None } else { Some(r.range(0, 255) as i32 - 127) }),
        3 => Event::StoppedAnswering,
        4 => Event::NeverHealthy,
        5 => Event::Restarting { after_ms: r.range(0, 30_000) },
        _ => if r.chance(50) { Event::GaveUp } else { Event::Stopped },
    }
}

fn status_case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng::new(seed);
    let mut ev = Vec::new();
    // Realistic lives of the engine: start -> healthy or a problem -> wait -> start again ... -> end.
    let lives = r.range(0, 8);
    for _ in 0..lives {
        ev.push(Event::Started);
        if r.chance(60) {
            ev.push(Event::Healthy);
            if r.chance(40) { continue; }
        }
        ev.push(match r.range(0, 2) { 0 => Event::Exited(Some(r.range(0, 9) as i32)), 1 => Event::StoppedAnswering, _ => Event::NeverHealthy });
        ev.push(Event::Restarting { after_ms: r.range(1, 30_000) });
    }
    match r.range(0, 3) { 0 => ev.push(Event::GaveUp), 1 => ev.push(Event::Stopped), _ => {} }
    if hard {
        // Odd orders the supervisor should never send: random events anywhere, extras after the end.
        for _ in 0..r.range(0, 6) {
            let at = r.range(0, ev.len() as u64) as usize;
            ev.insert(at, random_event(&mut r));
        }
    }
    let got = summarize(&ev);
    // Oracle: cut at the first ending event, then count and look at the last one.
    let cut = ev.iter().position(|e| matches!(e, Event::GaveUp | Event::Stopped)).map_or(ev.len(), |i| i + 1);
    let seen = &ev[..cut];
    let restarts = seen.iter().filter(|e| matches!(e, Event::Restarting { .. })).count() as u32;
    let ready = seen.iter().filter(|e| **e == Event::Healthy).count() as u32;
    let state = match seen.last() {
        None | Some(Event::Started) => State::Starting,
        Some(Event::Healthy) => State::Ready,
        Some(Event::Restarting { after_ms }) => State::Restarting { after_ms: *after_ms },
        Some(Event::GaveUp) => State::GaveUp,
        Some(Event::Stopped) => State::Stopped,
        Some(_) => State::Restarting { after_ms: 0 },
    };
    if got.state != state || got.restarts != restarts || got.times_ready != ready {
        return Err(format!("seed {seed}: {ev:?} -> got {got:?}, want {state:?} r{restarts} h{ready}"));
    }
    if got.state == State::NotInstalled {
        return Err(format!("seed {seed}: NotInstalled can never come from events"));
    }
    Ok(format!("{ev:?}"))
}

// ---------- runner ----------
fn run(name: &str, f: fn(u64, bool) -> Result<String, String>, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize, f64) {
    let mut pass = 0;
    let mut total = 0;
    let mut shapes = HashSet::new();
    let mut first_fail = None;
    for s in seeds {
        let hard = s % 2 == 0; // half the cases in HARD mode
        total += 1;
        match f(s, hard) {
            Ok(sig) => {
                pass += 1;
                shapes.insert(sig);
            }
            Err(e) => {
                if first_fail.is_none() {
                    first_fail = Some(e)
                }
            }
        }
    }
    let share = shapes.len() as f64 / total as f64 * 100.0;
    println!("{name}: {pass}/{total} passed ({:.2}%), different shapes {:.1}%", pass as f64 / total as f64 * 100.0, share);
    if let Some(e) = first_fail {
        println!("  first failure: {e}");
    }
    (pass, total, share)
}

fn check(name: &str, f: fn(u64, bool) -> Result<String, String>, seeds: std::ops::RangeInclusive<u64>) {
    let (p, t, share) = run(name, f, seeds);
    assert_eq!(p, t, "{name}: not every case passed");
    assert!(share >= 60.0, "{name}: only {share:.1}% different shapes");
}

#[test]
fn backoff_10k() { check("backoff main", backoff_case, 1..=10_000); }
#[test]
fn memory_10k() { check("memory main", memory_case, 1..=10_000); }
#[test]
fn probe_10k() { check("probe main", probe_case, 1..=10_000); }
#[test]
fn status_10k() { check("status main", status_case, 1..=10_000); }
#[test]
fn held_out() {
    check("status held-out", status_case, 900_001..=910_000);
    check("backoff held-out", backoff_case, 900_001..=910_000);
    check("memory held-out", memory_case, 900_001..=910_000);
    check("probe held-out", probe_case, 900_001..=910_000);
}
#[test]
fn sample_2500_every_run() {
    let seed = 7_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 1_000) * 2_500;
    check("memory sample", memory_case, seed..=seed + 2_499);
    check("backoff sample", backoff_case, seed..=seed + 2_499);
    check("status sample", status_case, seed..=seed + 2_499);
}

/// Real numbers from Team P on the PX13 (docs/MODELS.md): brain pinned, 96 GB, 4 GB kept free.
#[test]
fn team_p_real_sizes() {
    let gb = |x: f64| (x * 1024.0).ceil() as u64;
    let loaded = vec![
        Loaded { id: "flash-next".into(), size_mb: gb(75.8), pinned: true, last_used: 10 },
        Loaded { id: "mmproj".into(), size_mb: gb(0.9), pinned: true, last_used: 10 },
        Loaded { id: "embed+rerank".into(), size_mb: gb(5.5), pinned: false, last_used: 3 },
    ];
    // Gemma 4 31B (18.3 GB) and Jais (22.4 GB) cannot sit next to the pinned brain: honest error, not a crash.
    for (id, size) in [("gemma4-31b", 18.3), ("jais-3-mova", 22.4)] {
        let r = plan_load(gb(96.0), gb(4.0), &loaded, &Want { id: id.into(), size_mb: gb(size) });
        assert!(matches!(r, Err(PlanError::PinnedInTheWay { .. })), "{id}: {r:?}");
    }
    // A small 4 GB model fits once the embeddings are unloaded.
    let r = plan_load(gb(96.0), gb(4.0), &loaded, &Want { id: "small".into(), size_mb: gb(4.0) });
    assert_eq!(r, Ok(vec![]), "4 GB fits in the 10 GB still free");
    let r = plan_load(gb(96.0), gb(4.0), &loaded, &Want { id: "mid".into(), size_mb: gb(12.0) });
    assert_eq!(r, Ok(vec!["embed+rerank".to_string()]));
}
