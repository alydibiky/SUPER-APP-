//! Ali's PX13 (2026-12-10): the brain was downloaded, but every chat said "No model fits in memory".
//! Cause: the chooser counted the whole 78.7 GB download against the 64 GB of GPU memory, though the brain's
//! 26.8 GB lookup table stays in normal memory (override-tensor per_layer_token_embd=CPU). The planner now
//! uses `gpu_mb()` = download − `cpu_bytes` (measured from the GGUF's own tensor table).
//! Tests: the real list, the real 64 GB setting, parse rules, and a 10,000 + held-out generator.

use superapp_engine::catalog::{self, parse, Model, TEAM_P};
use superapp_engine::choose::{decide, Why};
use superapp_engine::rng::Rng;

const MIB: u64 = 1024 * 1024;
/// The app's own numbers: 64 GB GPU memory (hardware::GPU_TARGET_GB) and 4 GB reserve (host::DEFAULT_RESERVE_MB).
const BUDGET: u64 = 64 * 1024;
const RESERVE: u64 = 4 * 1024;

fn team_p() -> Vec<Model> { parse(TEAM_P).expect("team_p.json parses") }
fn get<'a>(ms: &'a [Model], id: &str) -> &'a Model { ms.iter().find(|m| m.id == id).unwrap() }

#[test]
fn the_brain_counts_only_what_goes_on_the_gpu() {
    let ms = team_p();
    let b = get(&ms, "brain");
    assert_eq!(b.total_bytes(), 84_525_205_664);
    assert_eq!(b.cpu_bytes, 28_800_138_240, "measured from part 2's tensor table: one tensor, per_layer_token_embd");
    assert_eq!(b.gpu_mb(), (84_525_205_664u64 - 28_800_138_240).div_ceil(MIB));
    assert_eq!(b.gpu_mb(), 53_144); // 51.9 GB
    assert!(b.size_mb() > BUDGET, "the download alone would never fit: that was the bug");
    assert!(b.gpu_mb() + RESERVE <= BUDGET, "what goes on the GPU fits in 64 GB with the reserve");
    let q = get(&ms, "qwen4");
    assert_eq!(q.cpu_bytes, 11_520_258_048);
    assert!(q.gpu_mb() < q.size_mb());
}

#[test]
fn every_model_in_the_list_is_sane() {
    for m in team_p() {
        assert!(m.gpu_mb() <= m.size_mb(), "{}", m.id);
        if m.cpu_bytes > 0 {
            assert!(m.engine.iter().any(|(k, v)| k == "override-tensor" && v.contains("=CPU")), "{}: cpu_bytes without the rule", m.id);
        } else {
            assert_eq!(m.gpu_mb(), m.size_mb(), "{}", m.id);
        }
    }
}

/// Ali's exact situation: only the brain + search helpers downloaded, 64 GB GPU memory, nothing loaded.
#[test]
fn ali_px13_the_brain_answers_with_64_gb() {
    let ms = team_p();
    let team = catalog::team(&ms);
    let installed: Vec<(String, u64)> = ["brain", "search", "rerank"].iter().map(|id| (id.to_string(), get(&ms, id).gpu_mb())).collect();
    let d = decide(superapp_engine::choose::Job::General, &team, &installed, None, &[], BUDGET, RESERVE).expect("the brain fits");
    assert_eq!((d.model.as_str(), d.why), ("brain", Why::Best));
    // the old count (the whole download) is what refused it on Ali's laptop
    let old: Vec<(String, u64)> = ["brain", "search", "rerank"].iter().map(|id| (id.to_string(), get(&ms, id).size_mb())).collect();
    assert!(decide(superapp_engine::choose::Job::General, &team, &old, None, &[], BUDGET, RESERVE).is_err());
}

fn entry(files: &[(String, u64)], cpu: Option<&str>, rule: bool) -> String {
    let fs: Vec<String> = files.iter().map(|(p, s)| format!(r#"{{"path":"{p}","size":{s},"sha256":"{}"}}"#, "a".repeat(64))).collect();
    let eng = if rule { r#","engine":{"override-tensor":"per_layer_token_embd=CPU"}"# } else { "" };
    let cpu = cpu.map(|c| format!(r#","cpu_bytes":{c}"#)).unwrap_or_default();
    format!(
        r#"{{"models":[{{"id":"m","name":"M","jobs":["General"],"pinned":false,"repo":"o/r","commit":"{}","licence":"x","licence_note":["a","b"],"files":[{}]{eng}{cpu}}}]}}"#,
        "b".repeat(40),
        fs.join(",")
    )
}

#[test]
fn parse_rules() {
    let f = vec![("x.gguf".to_string(), 10 * MIB), ("mmproj-x.gguf".to_string(), MIB)];
    assert!(parse(&entry(&f, Some("5"), true)).is_ok());
    assert!(parse(&entry(&f, None, true)).unwrap()[0].cpu_bytes == 0);
    assert!(parse(&entry(&f, Some("5"), false)).unwrap_err().contains("override-tensor"));
    assert!(parse(&entry(&f, Some(&(10 * MIB).to_string()), true)).unwrap_err().contains("less than"));
    assert!(parse(&entry(&f, Some("\"5\""), true)).unwrap_err().contains("whole number"));
    assert!(parse(&entry(&f, Some("-5"), true)).is_err());
    assert!(parse(&entry(&f, Some("5.5"), true)).is_err());
}

/// One random case: a model with 1–4 main parts + maybe a vision file, a random cpu_bytes (or none, or a
/// wrong one), a random GPU budget and reserve. Oracle (written apart from the code): accept/refuse by the
/// rules; gpu_mb = ceil((total − cpu) / MiB); the chooser picks it exactly when gpu_mb ≤ budget − reserve.
fn case(seed: u64) -> Result<&'static str, String> {
    let mut r = Rng::new(seed);
    let parts = r.range(1, 4);
    let mut files: Vec<(String, u64)> = (1..=parts)
        .map(|k| (if parts == 1 { "x.gguf".to_string() } else { format!("x-{k:05}-of-{parts:05}.gguf") }, r.range(1, 60_000) * MIB + r.range(0, MIB - 1)))
        .collect();
    if r.chance(50) { files.push(("mmproj-x.gguf".into(), r.range(1, 2_000) * MIB)); }
    let total: u64 = files.iter().map(|f| f.1).sum();
    let main: u64 = files.iter().filter(|f| !f.0.starts_with("mmproj")).map(|f| f.1).sum();
    let rule = r.chance(70);
    let cpu: Option<u64> = match r.range(0, 5) {
        0 => None,
        1 => Some(0),
        2 => Some(main),                                   // all of it: refused
        3 => Some(main + r.range(1, 5 * MIB)),             // more than the model: refused
        _ => Some(r.range(1, main - 1)),
    };
    let cpu_text = cpu.map(|c| c.to_string());
    let res = parse(&entry(&files, cpu_text.as_deref(), rule));
    let c = cpu.unwrap_or(0);
    let should_ok = c == 0 || (rule && c < main);
    match (&res, should_ok) {
        (Ok(_), false) => return Err(format!("seed {seed}: accepted a wrong cpu_bytes {c} (main {main}, rule {rule})")),
        (Err(e), true) => return Err(format!("seed {seed}: refused a good entry: {e}")),
        (Err(_), false) => return Ok("refused"),
        _ => {}
    }
    let m = &res.unwrap()[0];
    let want = (total - c).div_ceil(MIB);
    if m.gpu_mb() != want { return Err(format!("seed {seed}: gpu_mb {} != {want}", m.gpu_mb())); }
    if m.size_mb() != total.div_ceil(MIB) { return Err(format!("seed {seed}: size_mb changed")); }
    let budget = r.range(8, 128) * 1024;
    let reserve = r.range(0, 8) * 1024;
    let team = catalog::team(std::slice::from_ref(m));
    let installed = vec![("m".to_string(), m.gpu_mb())];
    let d = decide(superapp_engine::choose::Job::General, &team, &installed, None, &[], budget, reserve);
    let fits = want <= budget.saturating_sub(reserve);
    match (d.is_ok(), fits) {
        (true, true) => Ok(if c > 0 { "fits-split" } else { "fits-whole" }),
        (false, false) => Ok(if c > 0 { "too-big-split" } else { "too-big-whole" }),
        (got, _) => Err(format!("seed {seed}: chooser said {got} for {want} MB in {budget}−{reserve}")),
    }
}

fn run(seeds: std::ops::RangeInclusive<u64>) -> (usize, std::collections::BTreeMap<&'static str, usize>) {
    let mut bad = 0;
    let mut shapes = std::collections::BTreeMap::new();
    for s in seeds {
        match case(s) {
            Ok(k) => *shapes.entry(k).or_insert(0) += 1,
            Err(e) => { bad += 1; if bad <= 5 { eprintln!("{e}"); } }
        }
    }
    (bad, shapes)
}

#[test]
#[ignore = "full run: cargo test --test gpu_size -- --ignored"]
fn gpu_size_10k_and_held_out() {
    for (name, seeds) in [("main", 1..=10_000u64), ("held-out", 770_001..=780_000)] {
        let (bad, shapes) = run(seeds);
        eprintln!("{name}: {bad} wrong of 10,000; shapes {shapes:?}");
        assert_eq!(bad, 0);
        assert!(shapes.len() == 5, "every kind of case shows up");
    }
}

#[test]
fn gpu_size_sample_2500_every_run() {
    let (bad, shapes) = run(1..=2_500);
    assert_eq!(bad, 0);
    assert_eq!(shapes.len(), 5, "{shapes:?}");
}
