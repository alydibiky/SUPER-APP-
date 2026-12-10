//! Memory probe (helper Task 30): 10,000 generated machines (RAM, GPU share, driver caps, measured ways) and
//! teams (1–4 models, MoE or dense, sizes 0.5–100 GB) against a separate, simple reference rule.
//! HARD mode puts a team exactly on the edge (need + margin = room, ± 1 MiB), adds NaN / zero speeds, cap 0,
//! a GPU share bigger than the RAM, and empty teams.
//! The reference walks layers one at a time (the code uses div_ceil) and adds in u128.
//! A 2,500 sample runs every time; full run + held-out seeds:
//!   cargo test --test memory_probe -- --ignored --nocapture

use std::collections::HashSet;
use superapp_engine::memory_probe::*;
use superapp_engine::rng::Rng;

const G: u64 = 1024;

fn margin_ref(need: u128, r: Rules) -> u128 {
    let p = need * r.margin_percent as u128 / 100;
    if p > r.min_margin_mb as u128 { p } else { r.min_margin_mb as u128 }
}

/// The reference "fits?": Some((gpu, ram)) or None.
fn fits_ref(mc: &Machine, t: &Team, m: &Measured, r: Rules) -> Option<(u128, u128)> {
    if !(m.loaded && m.stable && m.tok_s.is_finite() && m.tok_s > 0.0) || t.resident.is_empty() {
        return None;
    }
    if t.resident.iter().any(|x| x.expert_layers as u128 * x.expert_layer_mb as u128 > x.size_mb as u128) {
        return None; // wrong catalog numbers: never planned
    }
    let need: u128 = t.resident.iter().map(|x| x.size_mb as u128 + x.ctx_mb as u128).sum();
    let margin = margin_ref(need, r);
    let (ram, gpu, cap) = (mc.ram_mb as u128, mc.gpu_mb as u128, m.cap_mb as u128);
    if ram < gpu + r.os_reserve_mb as u128 {
        return None;
    }
    let cpu = ram - gpu - r.os_reserve_mb as u128;
    let room = if gpu < cap { gpu } else { cap };
    match m.way {
        Way::RocmFull | Way::VulkanFull => (need + margin <= room).then_some((need, 0)),
        Way::PerProcess => {
            let each = t.resident.iter().all(|x| {
                let n = x.size_mb as u128 + x.ctx_mb as u128;
                n + margin_ref(n, r) <= cap
            });
            (each && need + margin <= gpu).then_some((need, 0))
        }
        Way::SplitCpuMoe => {
            let gpu_part = room.saturating_sub(margin);
            let overflow = need.saturating_sub(gpu_part);
            let mut moe: Vec<&superapp_engine::memory_probe::ModelNeed> =
                t.resident.iter().filter(|x| x.expert_layers > 0 && x.expert_layer_mb > 0).collect();
            moe.sort_by_key(|x| (std::cmp::Reverse(x.expert_layers as u128 * x.expert_layer_mb as u128), x.id.clone()));
            let mut moved = 0u128;
            for x in moe {
                let mut layers = 0;
                while moved < overflow && layers < x.expert_layers {
                    moved += x.expert_layer_mb as u128;
                    layers += 1;
                }
            }
            (moved >= overflow && moved + margin <= cpu).then_some((need - moved, moved))
        }
    }
}

fn decide_ref(mc: &Machine, teams: &[Team], ms: &[Measured], r: Rules) -> Option<(usize, Way, u128, u128)> {
    for (i, t) in teams.iter().enumerate() {
        for w in ORDER {
            if let Some(m) = ms.iter().find(|m| m.way == w) {
                if let Some((g, c)) = fits_ref(mc, t, m, r) {
                    return Some((i, w, g, c));
                }
            }
        }
    }
    None
}

fn model(rng: &mut Rng, i: usize) -> ModelNeed {
    let size = rng.range(512, 100 * G);
    let moe = rng.chance(60);
    let layers = if moe { rng.range(24, 64) as u32 } else { 0 };
    ModelNeed {
        id: format!("m{i}"), size_mb: size, ctx_mb: rng.range(0, 8 * G), ctx_tokens: [4096, 8192, 32768][rng.range(0, 2) as usize],
        expert_layers: layers, expert_layer_mb: if moe { (size * rng.range(70, 95) / 100 / layers as u64).max(1) } else { 0 },
    }
}

struct Case { mc: Machine, teams: Vec<Team>, ms: Vec<Measured> }

fn gen(rng: &mut Rng, hard: bool) -> Case {
    let ram = [16, 24, 32, 48, 64, 96, 128][rng.range(0, 6) as usize] * G - if rng.chance(30) { rng.range(0, 900) } else { 0 };
    let mut gpu = [4, 8, 16, 24, 32, 48, 64, 96, 112][rng.range(0, 8) as usize] * G;
    if !hard && gpu >= ram { gpu = ram / 2; }
    let nt = rng.range(1, 4) as usize;
    let mut teams: Vec<Team> = Vec::new();
    for t in 0..nt {
        let k = rng.range(if hard { 0 } else { 1 }, 4) as usize;
        let resident = (0..k).map(|i| model(rng, i)).collect();
        teams.push(Team { name: format!("T{t}"), resident });
    }
    let caps = [48 * G, 56 * G, 60 * G, 64 * G, gpu, 112 * G];
    let mut ms: Vec<Measured> = Vec::new();
    for w in ORDER {
        if !rng.chance(85) { continue; }
        let (loaded, stable) = (rng.chance(70), rng.chance(90));
        let tok_s = if hard && rng.chance(15) { [0.0, f64::NAN, -1.0, f64::INFINITY][rng.range(0, 3) as usize] } else { rng.range(1, 60) as f64 };
        let cap_mb = if hard && rng.chance(5) { 0 } else { caps[rng.range(0, 5) as usize] };
        ms.push(Measured { way: w, loaded, stable, tok_s, cap_mb });
    }
    if hard && !ms.is_empty() && !teams[0].resident.is_empty() && gpu.min(ms[0].cap_mb) >= 4 * G {
        // put team 0 exactly on the edge of a full way: need + margin == room (+0 or +1)
        let room = gpu.min(ms[0].cap_mb);
        let others: u64 = teams[0].resident[1..].iter().map(|x| x.size_mb + x.ctx_mb).sum();
        let mut need = room * 100 / 105;
        for _ in 0..200 {
            let s = need + RULES.margin(need);
            if s == room { break; }
            if s > room { need -= 1 } else { need += 1 }
        }
        let extra = rng.range(0, 1);
        let m0 = &mut teams[0].resident[0];
        if need + extra > others + m0.ctx_mb {
            m0.size_mb = need + extra - others - m0.ctx_mb;
        }
        // HARD: sometimes the expert numbers are left wrong (bigger than the file) on purpose
        if m0.expert_layers > 0 && !rng.chance(10) {
            m0.expert_layer_mb = (m0.size_mb * 9 / 10 / m0.expert_layers as u64).max(1).min(m0.size_mb / m0.expert_layers as u64);
            if m0.expert_layer_mb == 0 { m0.expert_layers = 0; }
        }
    }
    Case { mc: Machine { ram_mb: ram, gpu_mb: gpu }, teams, ms }
}

/// -> (wrong, shapes)
fn run(seed: u64, n: usize, hard: bool, rules_code: Rules, order_code: &[Way]) -> (Vec<String>, HashSet<String>) {
    let mut rng = Rng::new(seed);
    let (mut bad, mut shapes) = (Vec::new(), HashSet::new());
    for i in 0..n {
        let c = gen(&mut rng, hard);
        let want = decide_ref(&c.mc, &c.teams, &c.ms, RULES);
        let got = decide(&c.mc, &c.teams, &c.ms, order_code, rules_code);
        let shape = match (&got, &want) {
            (Decision::Pick(p), Some((ti, w, g, cpu))) => {
                let ti_got = c.teams.iter().position(|t| t.name == p.team).unwrap();
                if (ti_got, p.way) != (*ti, *w) || (p.gpu_mb as u128, p.ram_mb as u128) != (*g, *cpu) {
                    bad.push(format!("#{i} got {} {:?} gpu {} ram {}, want T{ti} {w:?} gpu {g} ram {cpu}", p.team, p.way, p.gpu_mb, p.ram_mb));
                }
                // the settings: every model once, n-cpu-moe only when splitting, never more layers than it has
                let t = &c.teams[*ti];
                let mut moved = 0u64;
                for x in &t.resident {
                    let s = p.settings.iter().filter(|s| s.model == x.id).collect::<Vec<_>>();
                    if s.len() != 1 { bad.push(format!("#{i} {} appears {} times", x.id, s.len())); continue; }
                    if let Some((_, v)) = s[0].args.iter().find(|a| a.0 == "n-cpu-moe") {
                        let v: u64 = v.parse().unwrap();
                        if p.way != Way::SplitCpuMoe || v == 0 || v > x.expert_layers as u64 { bad.push(format!("#{i} bad n-cpu-moe {v} for {}", x.id)); }
                        moved += v * x.expert_layer_mb;
                    }
                    if !s[0].args.contains(&("n-gpu-layers".into(), "999".into())) { bad.push(format!("#{i} no n-gpu-layers")); }
                }
                if moved != p.ram_mb { bad.push(format!("#{i} layers moved {moved} != ram {}", p.ram_mb)); }
                let procs: HashSet<_> = p.settings.iter().map(|s| s.process).collect();
                if (p.way == Way::PerProcess) != (procs.len() == t.resident.len() && t.resident.len() > 1) && t.resident.len() > 1 {
                    bad.push(format!("#{i} processes {procs:?} for {:?}", p.way));
                }
                if p.line.is_empty() || p.line.contains('{') { bad.push(format!("#{i} bad line")); }
                let multi = p.settings.iter().filter(|s| s.args.iter().any(|a| a.0 == "n-cpu-moe")).count() > 1;
                format!("{:?}/T{ti}/{}/{hard}", p.way, if multi { "multi" } else { "one" })
            }
            (Decision::NoneFits { line, why }, None) => {
                if line.is_empty() || line.contains('{') { bad.push(format!("#{i} bad line")); }
                if why.len() != c.teams.len() * order_code.len() { bad.push(format!("#{i} why has {} rows", why.len())); }
                let kind = if line.contains("smaller team") { "smaller" } else if line.contains("MyASUS") { "setting" } else { "driver" };
                format!("none/{kind}/{hard}")
            }
            (g, w) => {
                bad.push(format!("#{i} got {g:?}, want {w:?} ({:?})", c.mc));
                "mismatch".into()
            }
        };
        shapes.insert(shape);
    }
    (bad, shapes)
}

/// Shapes that can happen: 3 whole/per-process ways × 4 teams, split × 4 teams × (one / several models move
/// layers), + 3 kinds of "none" line; × normal/HARD. ("several models move" can only happen when splitting.)
const POSSIBLE: usize = (3 * 4 + 4 * 2 + 3) * 2;

fn report(name: &str, n: usize, (bad, shapes): (Vec<String>, HashSet<String>)) -> usize {
    println!("{name}: {n} machines, {} wrong, {} shapes of {POSSIBLE}", bad.len(), shapes.len());
    for b in bad.iter().take(8) { println!("  {b}"); }
    assert!(bad.is_empty(), "{name}: {}", bad[0]);
    shapes.len()
}

#[test]
fn sample_2500_every_time() {
    let mut s = run(1, 2_500, false, RULES, &ORDER).1;
    s.extend(run(2, 2_500, true, RULES, &ORDER).1);
    report("sample", 5_000, (Vec::new(), s.clone()));
    let (b1, _) = run(1, 2_500, false, RULES, &ORDER);
    let (b2, _) = run(2, 2_500, true, RULES, &ORDER);
    assert!(b1.is_empty() && b2.is_empty(), "{:?} {:?}", b1.first(), b2.first());
    assert!(s.len() * 100 >= POSSIBLE * 60, "shapes {} of {POSSIBLE}", s.len());
}

#[test]
fn broken_versions_are_caught() {
    let no_margin = Rules { min_margin_mb: 0, margin_percent: 0, ..RULES };
    let no_windows = Rules { os_reserve_mb: 0, ..RULES };
    let mut reversed = ORDER;
    reversed.reverse();
    for (name, rules, order) in [("no safety margin", no_margin, &ORDER), ("Windows' 16 GB forgotten", no_windows, &ORDER), ("ways in the wrong order", RULES, &reversed)] {
        let (bad, _) = run(5, 2_500, false, rules, order);
        assert!(!bad.is_empty(), "broken version '{name}' was not caught");
        println!("broken '{name}': {} of 2,500 wrong", bad.len());
    }
}

#[test]
#[ignore = "full run: cargo test --test memory_probe -- --ignored --nocapture"]
fn full_10k_and_held_out() {
    let mut s = HashSet::new();
    for (name, seed, hard) in [("10k normal", 11, false), ("10k HARD", 12, true), ("held-out normal", 0xC0FFEE_2026, false), ("held-out HARD", 0xBEEF_3030, true)] {
        let r = run(seed, 10_000, hard, RULES, &ORDER);
        s.extend(r.1.clone());
        report(name, 10_000, r);
    }
    println!("all shapes: {} of {POSSIBLE} ({}%)", s.len(), s.len() * 100 / POSSIBLE);
}
