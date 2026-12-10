//! Memory probe, the deciding part (helper Task 30; docs/MODELS.md "Using all 96 GB on Windows" + "The 96 GB plan").
//!
//! On Windows, AMD's Vulkan driver stops one program at about 48–64 GB even when 96 GB is given to the GPU.
//! The engine therefore tries the ways around it IN ORDER and keeps the first that works for the strongest team
//! that fits. Loading and timing happen elsewhere (`probe`, on the PX13); this file only DECIDES, from measured
//! results passed in, so it is exact and testable here:
//!
//! 1. `Way::RocmFull`    whole team on the GPU with the ROCm/HIP engine (`n-gpu-layers 999`).
//! 2. `Way::VulkanFull`  the same with the Vulkan engine (works when the team fits under the driver's cap).
//! 3. `Way::SplitCpuMoe` the GPU holds what the driver allows; expert layers of the MoE models go to normal RAM
//!                       (`n-cpu-moe N`). Always loads, slower.
//! 4. `Way::PerProcess`  one engine process per model, in case the cap is per process, not system-wide.
//! (MODELS.md ways 2 "smaller dedicated split" and 5 "Linux" need Ali's hands; they are only ever ADVICE in the
//! line for Ali, never tried by the app.)
//!
//! "Fits?" in whole MiB, for the team's resident models (swap models are planned at load time by `memory`):
//!   need    = Σ (file size + context) of the resident models
//!   margin  = max(2 GiB, 5 % of need)                                  — the safety margin
//!   cpu_ram = installed RAM − GPU share − 16 GiB for Windows and apps  — must not be negative
//!   gpu_room = min(GPU share, the way's measured single-process cap)
//!   Full ways:   need + margin ≤ gpu_room
//!   PerProcess:  every model + its own margin ≤ cap, and need + margin ≤ GPU share
//!   Split:       GPU part = gpu_room − margin; the rest ("overflow") must be expert layers moved to RAM,
//!                biggest MoE model first, whole layers (`n-cpu-moe` rounds UP), and moved + margin ≤ cpu_ram.

use crate::hardware::Hw;
use crate::probe::{ProbeResult, Strategy};

pub const GIB: u64 = 1024;
/// Windows + the app + the browser engine keep this much normal memory (MODELS.md: "~15–18 GB").
pub const OS_RESERVE_MB: u64 = 16 * GIB;
pub const MIN_MARGIN_MB: u64 = 2 * GIB;
pub const MARGIN_PERCENT: u64 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way { RocmFull, VulkanFull, SplitCpuMoe, PerProcess }

/// The order the app tries them: lowest risk and fastest first.
pub const ORDER: [Way; 4] = [Way::RocmFull, Way::VulkanFull, Way::SplitCpuMoe, Way::PerProcess];

impl Way {
    pub fn engine(self) -> &'static str {
        match self { Way::RocmFull => "rocm", _ => "vulkan" }
    }
    pub fn name(self) -> &'static str {
        match self {
            Way::RocmFull => "whole team on the GPU (ROCm engine)",
            Way::VulkanFull => "whole team on the GPU (Vulkan engine)",
            Way::SplitCpuMoe => "split: GPU + some expert layers in normal memory",
            Way::PerProcess => "one engine per model",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Machine {
    /// Memory installed (e.g. 131,072 for 128 GB).
    pub ram_mb: u64,
    /// MyASUS "Memory allocated to GPU".
    pub gpu_mb: u64,
}

impl Machine {
    /// From the laptop check. Unknown values stay unknown: no decision on a guess.
    pub fn from_hw(hw: &Hw) -> Option<Machine> {
        Some(Machine { ram_mb: hw.ram_mb?, gpu_mb: hw.gpu_mb? })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelNeed {
    pub id: String,
    pub size_mb: u64,
    /// KV cache for the context the app asks for.
    pub ctx_mb: u64,
    pub ctx_tokens: u32,
    /// Expert (MoE) layers that may move to normal memory, and the size of ONE layer's experts. 0 = dense.
    pub expert_layers: u32,
    pub expert_layer_mb: u64,
}

impl ModelNeed {
    pub fn need(&self) -> u64 { self.size_mb + self.ctx_mb }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Team { pub name: String, pub resident: Vec<ModelNeed> }

/// What the probe measured for one way on this laptop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    pub way: Way,
    pub loaded: bool,
    pub stable: bool,
    pub tok_s: f64,
    /// The biggest GPU allocation one engine process got with this way (the driver's cap), in MiB.
    pub cap_mb: u64,
}

impl Measured {
    /// From the speed probe's result (`probe.rs`) plus the cap it measured.
    pub fn from_probe(r: &ProbeResult, cap_mb: u64) -> Measured {
        let way = match r.strategy { Strategy::RocmFull => Way::RocmFull, Strategy::VulkanFull => Way::VulkanFull, Strategy::SplitCpuMoe { .. } => Way::SplitCpuMoe };
        Measured { way, loaded: r.loaded, stable: r.stable, tok_s: r.tok_s, cap_mb }
    }
    pub fn works(&self) -> bool {
        self.loaded && self.stable && self.tok_s.is_finite() && self.tok_s > 0.0
    }
}

/// The rules as numbers, so a test can prove that a wrong rule is caught.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules { pub os_reserve_mb: u64, pub min_margin_mb: u64, pub margin_percent: u64 }

pub const RULES: Rules = Rules { os_reserve_mb: OS_RESERVE_MB, min_margin_mb: MIN_MARGIN_MB, margin_percent: MARGIN_PERCENT };

impl Rules {
    pub fn margin(&self, need_mb: u64) -> u64 {
        self.min_margin_mb.max(need_mb * self.margin_percent / 100)
    }
}

/// llama-server settings for one model (preset keys, as in the catalog's "engine" map), in one process.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings { pub model: String, pub process: usize, pub args: Vec<(String, String)> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick {
    pub team: String,
    pub way: Way,
    pub engine: &'static str,
    pub settings: Vec<Settings>,
    pub gpu_mb: u64,
    pub ram_mb: u64,
    pub margin_mb: u64,
    /// One plain sentence for Ali.
    pub line: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    Pick(Pick),
    /// Nothing fits: why, per team and way, and one clear line for Ali.
    NoneFits { line: String, why: Vec<(String, Way, String)> },
}

fn gb(mb: u64) -> String {
    let t = mb * 10 / GIB; // tenths, rounded down: never shows more room than there is
    if t % 10 == 0 { format!("{} GB", t / 10) } else { format!("{}.{} GB", t / 10, t % 10) }
}

fn args(m: &ModelNeed, cpu_moe: u32) -> Vec<(String, String)> {
    let mut a = vec![("n-gpu-layers".to_string(), "999".to_string()), ("ctx-size".to_string(), m.ctx_tokens.to_string())];
    if cpu_moe > 0 { a.push(("n-cpu-moe".to_string(), cpu_moe.to_string())); }
    a
}

/// Does `team` fit with `way` on `machine`, given what was measured? Ok = the plan, Err = why not.
pub fn fits(machine: &Machine, team: &Team, m: &Measured, rules: Rules) -> Result<Pick, String> {
    if !m.works() {
        return Err(if !m.loaded { "did not load".into() } else if !m.stable { "loaded but was not stable".into() } else { "no speed measured".into() });
    }
    if team.resident.is_empty() {
        return Err("the team has no models".into());
    }
    if let Some(x) = team.resident.iter().find(|x| x.expert_layers as u64 * x.expert_layer_mb > x.size_mb) {
        return Err(format!("{}: its expert layers add up to more than the file; the catalog numbers are wrong", x.id));
    }
    let need: u64 = team.resident.iter().map(ModelNeed::need).sum();
    let margin = rules.margin(need);
    let cpu_ram = machine.ram_mb.checked_sub(machine.gpu_mb).and_then(|r| r.checked_sub(rules.os_reserve_mb));
    let Some(cpu_ram) = cpu_ram else {
        return Err(format!("Windows would keep less than {} of normal memory", gb(rules.os_reserve_mb)));
    };
    let gpu_room = machine.gpu_mb.min(m.cap_mb);
    let one = |settings: Vec<Settings>, gpu: u64, ram: u64| Pick {
        team: team.name.clone(), way: m.way, engine: m.way.engine(), settings, gpu_mb: gpu, ram_mb: ram, margin_mb: margin, line: String::new(),
    };
    let mut pick = match m.way {
        Way::RocmFull | Way::VulkanFull => {
            if need + margin > gpu_room {
                return Err(format!("needs {} + {} margin, the GPU can hold {}", gb(need), gb(margin), gb(gpu_room)));
            }
            one(team.resident.iter().map(|x| Settings { model: x.id.clone(), process: 0, args: args(x, 0) }).collect(), need, 0)
        }
        Way::PerProcess => {
            if let Some(x) = team.resident.iter().find(|x| x.need() + rules.margin(x.need()) > m.cap_mb) {
                return Err(format!("{} alone needs {} + margin, one process can hold {}", x.id, gb(x.need()), gb(m.cap_mb)));
            }
            if need + margin > machine.gpu_mb {
                return Err(format!("needs {} + {} margin, the GPU share is {}", gb(need), gb(margin), gb(machine.gpu_mb)));
            }
            one(team.resident.iter().enumerate().map(|(i, x)| Settings { model: x.id.clone(), process: i, args: args(x, 0) }).collect(), need, 0)
        }
        Way::SplitCpuMoe => {
            let gpu_part = gpu_room.saturating_sub(margin);
            let overflow = need.saturating_sub(gpu_part);
            // biggest MoE model first; ties by id so the same input always gives the same plan
            let mut order: Vec<&ModelNeed> = team.resident.iter().filter(|x| x.expert_layers > 0 && x.expert_layer_mb > 0).collect();
            order.sort_by(|a, b| (b.expert_layers as u64 * b.expert_layer_mb).cmp(&(a.expert_layers as u64 * a.expert_layer_mb)).then(a.id.cmp(&b.id)));
            let mut left = overflow;
            let mut moved = 0u64;
            let mut n_of = std::collections::HashMap::new();
            for x in order {
                if left == 0 { break; }
                let n = left.div_ceil(x.expert_layer_mb).min(x.expert_layers as u64);
                let mb = n * x.expert_layer_mb;
                n_of.insert(x.id.clone(), n as u32);
                moved += mb;
                left = left.saturating_sub(mb);
            }
            if left > 0 {
                return Err(format!("{} must leave the GPU but only {} of expert layers can move", gb(overflow), gb(moved)));
            }
            if moved + margin > cpu_ram {
                return Err(format!("{} of expert layers + {} margin, normal memory has {} left", gb(moved), gb(margin), gb(cpu_ram)));
            }
            let settings = team.resident.iter().map(|x| {
                let n = n_of.get(&x.id).copied().unwrap_or(0);
                Settings { model: x.id.clone(), process: 0, args: args(x, n) }
            }).collect();
            one(settings, need - moved, moved)
        }
    };
    pick.line = match m.way {
        Way::SplitCpuMoe if pick.ram_mb > 0 => format!(
            "{}: {} on the graphics chip and {} in normal memory ({}). Answers are a little slower; it always loads.",
            team.name, gb(pick.gpu_mb), gb(pick.ram_mb), m.way.name()),
        _ => format!("{}: {} — {} on the graphics chip, {} kept free as a safety margin.", team.name, m.way.name(), gb(pick.gpu_mb), gb(margin)),
    };
    Ok(pick)
}

/// Teams in Ali's order of preference, ways in `order`; the first (team, way) that was measured working AND fits.
/// A way that was not measured is never picked.
pub fn decide(machine: &Machine, teams: &[Team], measured: &[Measured], order: &[Way], rules: Rules) -> Decision {
    let mut why = Vec::new();
    for t in teams {
        for w in order {
            match measured.iter().find(|m| m.way == *w) {
                None => why.push((t.name.clone(), *w, "not measured yet".to_string())),
                Some(m) => match fits(machine, t, m, rules) {
                    Ok(p) => return Decision::Pick(p),
                    Err(e) => why.push((t.name.clone(), *w, e)),
                },
            }
        }
    }
    let mut line = none_line(machine, teams, rules);
    if let Some((g, team)) = better_setting(machine, teams, measured, order, rules) {
        line = format!(
            "Nothing fits with the graphics chip at {}. Open MyASUS → Memory allocated to GPU → {g} GB and restart: \
             then {team} fits. The app tests again after the restart and can guide you step by step.", gb(machine.gpu_mb));
    }
    Decision::NoneFits { line, why }
}

/// MyASUS "Memory allocated to GPU" choices, Ali's daily 64 GB first (hardware::GPU_TARGET_GB), then the others.
pub const GPU_SETTINGS_GB: [u64; 6] = [crate::hardware::GPU_TARGET_GB, 48, 96, 32, 24, 16];

/// Would another GPU setting let a team fit (with the same measured ways and caps)? -> (GB, team name), the
/// earliest team in Ali's order wins; among settings for it, the first in `GPU_SETTINGS_GB`.
/// Only advice: the caps are re-measured after Ali changes the setting.
pub fn better_setting(machine: &Machine, teams: &[Team], measured: &[Measured], order: &[Way], rules: Rules) -> Option<(u64, String)> {
    let mut best: Option<(usize, u64)> = None;
    for g in GPU_SETTINGS_GB {
        if g * GIB == machine.gpu_mb || g * GIB >= machine.ram_mb { continue; }
        let m = Machine { ram_mb: machine.ram_mb, gpu_mb: g * GIB };
        let hit = teams.iter().position(|t| order.iter().any(|w| measured.iter().find(|x| x.way == *w).is_some_and(|x| fits(&m, t, x, rules).is_ok())));
        if let Some(i) = hit {
            if best.is_none_or(|(bi, _)| i < bi) { best = Some((i, g)); }
        }
    }
    best.map(|(i, g)| (g, teams[i].name.clone()))
}

/// The clear line for Ali when nothing fits: what is short, and the one thing to do.
pub fn none_line(machine: &Machine, teams: &[Team], rules: Rules) -> String {
    let smallest = teams.iter().map(|t| t.resident.iter().map(ModelNeed::need).sum::<u64>()).min().unwrap_or(0);
    let total = smallest + rules.margin(smallest) + rules.os_reserve_mb;
    if machine.ram_mb < total {
        return format!(
            "None of the model teams fits this laptop: the smallest needs {} of memory with Windows, it has {}. \
             Pick a smaller team in Models.", gb(total), gb(machine.ram_mb));
    }
    if machine.gpu_mb + rules.os_reserve_mb < machine.ram_mb && machine.gpu_mb < smallest + rules.margin(smallest) {
        return format!(
            "The graphics chip has only {} (the smallest team needs {}). Open MyASUS → Memory allocated to GPU → 64 GB, \
             restart, and the app tests again. The app can guide you step by step.", gb(machine.gpu_mb), gb(smallest + rules.margin(smallest)));
    }
    if machine.ram_mb.saturating_sub(machine.gpu_mb) < rules.os_reserve_mb {
        return format!(
            "The graphics chip takes {} of {}, leaving Windows too little. Open MyASUS → Memory allocated to GPU → 64 GB, \
             restart, and the app tests again.", gb(machine.gpu_mb), gb(machine.ram_mb));
    }
    "No way of running the models worked on this laptop yet. The app will test again after the next AMD driver update; \
     nothing was changed."
        .to_string()
}

/// Model teams from docs/MODELS.md (sizes from the Hugging Face files, GB = 10^9 bytes → MiB). The expert-layer
/// numbers are ESTIMATES (≈ 90 % of an MoE file is expert weights) until the probe reads them from the GGUF.
pub fn teams_from_models_md() -> Vec<Team> {
    let mib = |gb_tenths: u64| gb_tenths * 100_000_000 / 1_048_576;
    let moe = |id: &str, gb10: u64, ctx_gb10: u64, layers: u32| {
        let size = mib(gb10);
        ModelNeed { id: id.into(), size_mb: size, ctx_mb: mib(ctx_gb10), ctx_tokens: 32768, expert_layers: layers, expert_layer_mb: size * 9 / 10 / layers as u64 }
    };
    let dense = |id: &str, gb10: u64, ctx_gb10: u64| ModelNeed { id: id.into(), size_mb: mib(gb10), ctx_mb: mib(ctx_gb10), ctx_tokens: 8192, expert_layers: 0, expert_layer_mb: 0 };
    vec![
        Team { name: "Team P (personal max)".into(), resident: vec![moe("qwen3.8-flash-next-iq3_s", 846, 40, 48), moe("jais-3-mova-36b-a4b", 224, 15, 40), dense("qwen3-embed-rerank", 55, 5)] },
        Team { name: "Team B (absolute max)".into(), resident: vec![moe("qwen3.8-flash-next-iq4_xs", 937, 40, 48), dense("qwen3-embed-rerank", 55, 5)] },
        Team { name: "Team A (max strength)".into(), resident: vec![moe("ling-3.2-air-iq4_xs", 711, 50, 48), moe("jais-3-mova-36b-a4b", 224, 15, 40), dense("qwen3-embed-rerank", 55, 5)] },
        Team { name: "Team C (proven and safe)".into(), resident: vec![moe("gpt-oss-120b-mxfp4", 634, 30, 36), moe("qwen3.6-35b-a3b", 227, 15, 40), dense("qwen3-embed-rerank", 55, 5)] },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_work(cap: u64) -> Vec<Measured> {
        ORDER.iter().map(|w| Measured { way: *w, loaded: true, stable: true, tok_s: 20.0, cap_mb: cap }).collect()
    }

    #[test]
    fn px13_with_the_vulkan_cap() {
        // 128 GB laptop; ROCm did not load; Vulkan stops at 60 GB per process.
        let mut m = all_work(60 * GIB);
        m[0].loaded = false;
        // At 96 GB for the GPU only 128 − 96 − 16 = 16 GB of normal memory is left for a split: nothing fits,
        // and the line says which setting would.
        let px96 = Machine { ram_mb: 128 * GIB, gpu_mb: 96 * GIB };
        match decide(&px96, &teams_from_models_md(), &m, &ORDER, RULES) {
            Decision::NoneFits { line, .. } => assert!(line.contains("→ 64 GB") && line.contains("Team B"), "{line}"),
            d => panic!("{d:?}"),
        }
        // At 64 GB: Team B (96.5 GB): 55.2 GB on the GPU, 41.3+ GB of Flash-Next's expert layers in RAM (≤ 48 − 4.8).
        let px64 = Machine { ram_mb: 128 * GIB, gpu_mb: 64 * GIB };
        match decide(&px64, &teams_from_models_md(), &m, &ORDER, RULES) {
            Decision::Pick(p) => {
                assert_eq!((p.team.as_str(), p.way), ("Team B (absolute max)", Way::SplitCpuMoe));
                let n: Vec<_> = p.settings.iter().filter(|s| s.args.iter().any(|a| a.0 == "n-cpu-moe")).map(|s| s.model.as_str()).collect();
                assert_eq!(n, vec!["qwen3.8-flash-next-iq4_xs"], "{:?}", p.settings);
                assert!(p.ram_mb > 0 && p.gpu_mb + p.margin_mb <= 60 * GIB);
                assert!(p.ram_mb + p.margin_mb <= 128 * GIB - 64 * GIB - OS_RESERVE_MB);
            }
            d => panic!("{d:?}"),
        }
    }

    #[test]
    fn rocm_full_first_when_it_works() {
        // The team comes first, then the way: with 112 GB for the GPU, Team P (110.3 + 5.5 GB) can't go whole,
        // so it is split, rather than Team B whole. With 128 GB for the GPU, ROCm takes Team P whole.
        let m112 = Machine { ram_mb: 160 * GIB, gpu_mb: 112 * GIB };
        let Decision::Pick(p) = decide(&m112, &teams_from_models_md(), &all_work(112 * GIB), &ORDER, RULES) else { panic!() };
        assert_eq!((p.team.as_str(), p.way), ("Team P (personal max)", Way::SplitCpuMoe));
        let big = Machine { ram_mb: 160 * GIB, gpu_mb: 128 * GIB };
        match decide(&big, &teams_from_models_md(), &all_work(128 * GIB), &ORDER, RULES) {
            Decision::Pick(p) => assert_eq!((p.team.as_str(), p.way, p.engine), ("Team P (personal max)", Way::RocmFull, "rocm")),
            d => panic!("{d:?}"),
        }
    }

    #[test]
    fn a_clear_line_when_nothing_fits() {
        let small = Machine { ram_mb: 32 * GIB, gpu_mb: 8 * GIB };
        match decide(&small, &teams_from_models_md(), &all_work(8 * GIB), &ORDER, RULES) {
            Decision::NoneFits { line, why } => {
                assert!(line.contains("smaller team"), "{line}");
                assert_eq!(why.len(), 16);
            }
            d => panic!("{d:?}"),
        }
        let low_gpu = Machine { ram_mb: 128 * GIB, gpu_mb: 4 * GIB };
        let Decision::NoneFits { line, .. } = decide(&low_gpu, &teams_from_models_md(), &all_work(4 * GIB), &ORDER, RULES) else { panic!() };
        assert!(line.contains("MyASUS") && line.contains("4 GB"), "{line}");
    }

    #[test]
    fn unmeasured_ways_are_never_picked() {
        let px = Machine { ram_mb: 128 * GIB, gpu_mb: 96 * GIB };
        assert!(matches!(decide(&px, &teams_from_models_md(), &[], &ORDER, RULES), Decision::NoneFits { .. }));
        assert_eq!(Machine::from_hw(&Hw { ram_mb: Some(1), gpu_mb: None, ..Default::default() }), None);
    }
}
