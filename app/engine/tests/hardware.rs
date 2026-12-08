//! W-U1/W-U2: the laptop check, on 10,000 generated laptops (HARD: values not known, exactly at the
//! line, a hair under it the way Windows reports 63.9 GB for 64 GB, tiny and huge disks, 0 MB), against a
//! second, separate calculation in whole bytes. Then a held-out set with new seeds.
use std::collections::HashSet;
use superapp_engine::hardware::{check, need_for, Hw, GPU_TARGET_GB, RAM_NEED_GB};
use superapp_engine::rng::Rng;

/// A value near `line` MB: exactly, a hair under/over, far under/over, 0, or not known.
fn near(r: &mut Rng, line: u64, shape: &mut Vec<String>) -> Option<u64> {
    let k = r.range(0, 8);
    shape.push(format!("k{k}"));
    match k {
        0 => None,
        1 => Some(line),
        2 => Some(line - line * r.range(1, 20) / 1000), // 0.1–2 % under: still counts
        3 => Some(line - line * r.range(21, 60) / 1000), // 2.1–6 % under: too low
        4 => Some(line + r.range(1, line)),
        5 => Some(r.range(0, line / 2)),
        6 => Some(0),
        7 => Some(line * 98 / 100 + r.range(0, 1)), // the exact edge
        _ => Some(r.range(0, 4 * line)),
    }
}

/// The separate calculation: in bytes, 2 % tolerance written another way.
fn oracle(have: Option<u64>, want_mb: u64, tol: bool) -> &'static str {
    match have {
        None => "unknown",
        Some(h) => {
            let (hb, wb) = (h as u128 * 1_048_576, want_mb as u128 * 1_048_576);
            let ok = if tol { hb as f64 >= wb as f64 * 0.98 - 0.5 } else { hb >= wb };
            if ok { "ok" } else { "low" }
        }
    }
}

fn run(seed: u64, n: usize) -> (Vec<String>, usize) {
    let mut r = Rng::new(seed);
    let mut bad = vec![];
    let mut shapes = HashSet::new();
    for i in 0..n {
        let mut shape = vec![];
        let mi = r.range(0, 5) as usize;
        let models_mb = [0, 1, 22_910, 87_000, 91_850, r.range(1, 400_000)][mi];
        shape.push(format!("m{mi}"));
        let need = need_for(models_mb);
        let disk_line = models_mb + models_mb / 10;
        let gpu_name = match r.range(0, 3) { 0 => None, 1 => Some("AMD Radeon(TM) 8060S Graphics".to_string()), 2 => Some("راديون  8060S \u{200f}".to_string()), _ => Some(String::new()) };
        shape.push(format!("g{}", gpu_name.as_ref().map_or(9, |g| g.len() % 4)));
        let hw = Hw { ram_mb: near(&mut r, RAM_NEED_GB * 1024, &mut shape), gpu_name: gpu_name.clone(), gpu_mb: near(&mut r, GPU_TARGET_GB * 1024, &mut shape), free_mb: near(&mut r, disk_line.max(1), &mut shape) };
        shapes.insert(shape.join("|"));
        let rows = check(&hw, need);
        let want = [
            ("ram", oracle(hw.ram_mb, RAM_NEED_GB * 1024, true)),
            ("gpu", if gpu_name.is_some() { "ok" } else { "unknown" }),
            ("gpu_mem", oracle(hw.gpu_mb, GPU_TARGET_GB * 1024, true)),
            ("disk", oracle(hw.free_mb, disk_line, false)),
        ];
        let got: Vec<(&str, &str)> = rows.iter().map(|r| (r.key, r.state)).collect();
        if got != want { bad.push(format!("#{i} {hw:?} need {need:?}: got {got:?} want {want:?}")); }
        // the values shown are Windows' own, never changed
        if rows[0].mb != hw.ram_mb || rows[2].mb != hw.gpu_mb || rows[3].mb != hw.free_mb || rows[1].name != gpu_name { bad.push(format!("#{i} values changed")); }
    }
    (bad, shapes.len())
}

#[test]
fn laptop_check_10000_hard() {
    let (bad, shapes) = run(20_261_206, 10_000);
    println!("laptop check 10k HARD: {} wrong; shapes {shapes} ({:.1} %)", bad.len(), shapes as f64 / 100.0);
    for b in bad.iter().take(6) { println!("  {b}"); }
    assert!(bad.is_empty());
    assert!(shapes >= 6_000, "shapes {shapes}");
}

#[test]
fn laptop_check_held_out() {
    for seed in [3, 77_777, 5_150_515] {
        let (bad, _) = run(seed, 2_500);
        assert!(bad.is_empty(), "seed {seed}: {:?}", &bad[..bad.len().min(4)]);
    }
}

/// B3: the memory plan follows the GPU memory Windows reports; Ali's setting wins; never a guess
/// above the 64 GB the wizard asks for.
#[test]
fn engine_budget_follows_the_gpu() {
    use superapp_engine::hardware::engine_budget_mb as b;
    assert_eq!(b(None, Some(65_536)), 65_536);
    assert_eq!(b(None, Some(98_304)), 98_304, "96 GB later: the plan grows by itself");
    assert_eq!(b(None, Some(4_096)), 4_096, "too low is shown as too low (the wizard's guide), not hidden");
    assert_eq!(b(None, None), 65_536);
    assert_eq!(b(None, Some(0)), 65_536, "a 0 read is not known");
    assert_eq!(b(Some(80), Some(65_536)), 81_920);
    // the real numbers: at 64 GB the brain (GPU part 52,279 MB) and Jais (21,332 MB) take turns; at 96 GB both fit
    let usable = |gb: u64| b(None, Some(gb * 1024)) - 4 * 1024;
    assert!(52_279 <= usable(64) && 52_279 + 21_332 > usable(64));
    assert!(52_279 + 21_332 <= usable(96));
}
