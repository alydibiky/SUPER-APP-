//! Memory probe: try each way of running the models, then keep the fastest one that loaded and stayed stable.
//! The list is in order of lowest risk first, so on a speed tie the safer way wins.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Strategy {
    /// Whole model in graphics memory through the Vulkan driver.
    VulkanFull,
    /// Whole model in graphics memory through AMD ROCm/HIP.
    RocmFull,
    /// Some expert layers kept in normal RAM (`--n-cpu-moe`): always loads, slower.
    SplitCpuMoe { cpu_moe_layers: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProbeResult {
    pub strategy: Strategy,
    pub loaded: bool,
    pub stable: bool,
    /// Measured tokens per second (0 if it did not load).
    pub tok_s: f64,
}

/// Pick the fastest strategy that loaded and stayed stable. Earlier entries win ties.
pub fn choose(results: &[ProbeResult]) -> Option<Strategy> {
    let mut best: Option<&ProbeResult> = None;
    for r in results {
        if !(r.loaded && r.stable && r.tok_s.is_finite() && r.tok_s > 0.0) {
            continue;
        }
        match best {
            Some(b) if r.tok_s <= b.tok_s => {}
            _ => best = Some(r),
        }
    }
    best.map(|r| r.strategy)
}
