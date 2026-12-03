//! Model list tests: Ali's real list, 10,000 + 10,000 + 2,500 randomly broken lists (each must be
//! refused, each valid one accepted), random folder states for "installed" and "move in", and an
//! online check that every pinned link on Hugging Face has that exact size and SHA-256.

use std::collections::HashSet;
use superapp_engine::catalog::*;
use superapp_engine::choose::{Job, ALL_JOBS};
use superapp_engine::rng::Rng;

#[test]
fn team_p_is_valid_and_adds_up() {
    let ms = parse(TEAM_P).expect("Team P list");
    let ids: Vec<&str> = ms.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["brain", "jais", "search", "rerank", "coder", "gemma"]);
    let gb = |id: &str| ms.iter().find(|m| m.id == id).unwrap().total_bytes();
    // real sizes from Hugging Face, the same numbers the Models screen shows
    assert_eq!(gb("brain"), 37_623_740_192 + 28_800_138_432 + 907_543_008); // 67.3 GB
    assert_eq!(gb("jais"), 22_368_019_936);
    assert_eq!(gb("search") + gb("rerank"), 4_918_813_408); // 4.9 GB together
    assert_eq!(ms.iter().filter(|m| m.pinned).map(|m| m.id.as_str()).collect::<Vec<_>>(), ["brain"]);
    let team = team(&ms);
    for j in ALL_JOBS { assert!(team.iter().any(|(k, v)| *k == j && !v.is_empty()), "no model for {j:?}"); }
    assert_eq!(team.iter().find(|(j, _)| *j == Job::Photos).unwrap().1, ["brain", "gemma"]);
    for m in &ms { for f in &m.files { assert!(m.url(f).contains(&m.commit)); } }
}

// ---------- 10,000 broken lists ----------
const BREAKS: usize = 16;
fn case(seed: u64, _hard: bool) -> Result<String, String> {
    let mut r = Rng::new(seed);
    let mut v: serde_json::Value = serde_json::from_str(TEAM_P).unwrap();
    let ms = v["models"].as_array_mut().unwrap();
    // valid variety first: shuffle, drop some models (keeping helpers valid)
    for i in (1..ms.len()).rev() { let j = r.range(0, i as u64) as usize; ms.swap(i, j); }
    if r.chance(30) { ms.retain(|m| m["id"] != "rerank" || true); let k = r.range(1, ms.len() as u64) as usize; ms.truncate(k); if !ms.iter().any(|m| m["id"] == "search") { ms.retain(|m| m["id"] != "rerank"); } }
    if ms.is_empty() { return Ok("empty-list".into()); }
    let brk = r.range(0, BREAKS as u64) as usize; // 0 = no break
    let i = r.range(0, ms.len() as u64 - 1) as usize;
    let mut applied = true;
    if brk == 9 {
        if ms.len() > 1 { let id = ms[0]["id"].clone(); let last = ms.len() - 1; ms[last]["id"] = id; } else { applied = false; }
    }
    let m = &mut ms[i];
    let nf = m["files"].as_array().unwrap().len();
    let fi = r.range(0, nf as u64 - 1) as usize;
    match brk {
        1 => { let s = m["files"][fi]["sha256"].as_str().unwrap().to_string(); m["files"][fi]["sha256"] = s[..63].into(); }
        2 => { let s = m["files"][fi]["sha256"].as_str().unwrap().to_uppercase(); m["files"][fi]["sha256"] = s.into(); }
        3 => { m["files"][fi]["size"] = 0.into(); }
        4 => { if nf > 1 && m["id"] == "brain" { m["files"].as_array_mut().unwrap().remove(r.range(0, 1) as usize); } else { applied = false; } }
        5 => { let f = m["files"][fi].clone(); m["files"].as_array_mut().unwrap().push(f); }
        6 => { m["files"].as_array_mut().unwrap().push(serde_json::json!({"path":"mmproj-extra.gguf","size":5,"sha256":"a".repeat(64)})); // test bug fixed openly: a stray "!" made this label wrong; applied = the model now has 2+ vision files
            if m["files"].as_array().unwrap().iter().filter(|f| f["path"].as_str().unwrap().rsplit('/').next().unwrap().starts_with("mmproj")).count() < 2 { applied = false; } }
        7 => { m["files"][fi]["path"] = format!("../{}", m["files"][fi]["path"].as_str().unwrap()).into(); }
        8 => { m["jobs"].as_array_mut().unwrap().push("Dancing".into()); }
        9 => {}
        10 => { m["commit"] = "main".into(); }
        11 => { m["licence_note"] = serde_json::json!(["only English"]); }
        12 => { m["helper_of"] = "nobody".into(); }
        13 => { m["id"] = r#"Brain/../x"#.into(); }
        14 => { m["repo"] = "no-slash".into(); }
        15 => { m["files"][fi]["path"] = "model.bin".into(); }
        _ => applied = false,
    }
    let txt = v.to_string();
    let got = parse(&txt);
    match (applied, &got) {
        (false, Ok(list)) => {
            // valid: every model's total is the sum of its files, team only names listed ids
            let ids: HashSet<&str> = list.iter().map(|m| m.id.as_str()).collect();
            for (_, v) in team(list) { if v.iter().any(|id| !ids.contains(id.as_str())) { return Err(format!("seed {seed}: team names an unknown id")); } }
            Ok(format!("ok/{}", list.len()))
        }
        (true, Err(_)) => Ok(format!("refused/{brk}")),
        (a, g) => Err(format!("seed {seed}: break {brk} applied {a}: got {:?}", g.as_ref().map(|l| l.len()))),
    }
}

fn run(name: &str, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize) {
    let (mut pass, mut total) = (0, 0);
    let mut kinds = HashSet::new();
    let mut fails = Vec::new();
    for s in seeds {
        total += 1;
        match case(s, s % 2 == 0) { Ok(k) => { pass += 1; kinds.insert(k); } Err(e) => if fails.len() < 8 { fails.push(e) } }
    }
    println!("{name}: {pass}/{total} passed ({:.2} %), {} kinds", pass as f64 * 100.0 / total as f64, kinds.len());
    for f in &fails { println!("  FAIL {f}"); }
    (pass, total)
}
#[test] fn catalog_main_10k() { let (p, t) = run("catalog main", 1..=10_000); assert_eq!(p, t); }
#[test] fn catalog_held_out_10k() { let (p, t) = run("catalog held-out", 900_001..=910_000); assert_eq!(p, t); }
#[test] fn catalog_sample_2500_every_run() {
    let seed = 7_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 1_000) * 2_500;
    let (p, t) = run("catalog sample", seed..=seed + 2_499); assert_eq!(p, t, "seeds {seed}..");
}

// ---------- folders: installed and move in ----------
#[test]
fn installed_and_move_in_random_folders() {
    let base = std::env::temp_dir().join(format!("sa_cat_{}", std::process::id()));
    // small stand-in model so files can really be written: same rules, tiny sizes
    let small = r#"{"models":[{"id":"m","name":"m","jobs":["General"],"pinned":false,"repo":"a/b","commit":"0123456789abcdef0123456789abcdef01234567","licence":"MIT","licence_note":["x","y"],
      "files":[{"path":"Q/m-00001-of-00002.gguf","size":7,"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},{"path":"Q/m-00002-of-00002.gguf","size":5,"sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"},{"path":"mmproj-m.gguf","size":3,"sha256":"cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"}]}]}"#;
    let ms = parse(small).unwrap();
    let m = &ms[0];
    let mut seen = HashSet::new();
    for seed in 1..=10_000u64 {
        let mut r = Rng::new(seed);
        let d = base.join(seed.to_string());
        let (dl, md) = (d.join("downloads"), d.join("models"));
        std::fs::create_dir_all(dl.join("m")).unwrap();
        let mut complete = true;
        for f in &m.files {
            let p = dl.join("m").join(local_name(&f.path));
            match r.range(0, 5) {
                0 => complete = false,                                                                     // missing
                1 => { std::fs::write(&p, vec![0u8; f.size as usize - 1]).unwrap(); complete = false; }      // too short
                2 => { std::fs::write(&p, vec![0u8; f.size as usize + 1]).unwrap(); complete = false; }      // too long
                _ => std::fs::write(&p, vec![0u8; f.size as usize]).unwrap(),
            }
        }
        let stray = r.chance(20);
        if stray { std::fs::write(dl.join("m").join("x.gguf.part"), b"half").unwrap(); }
        let already = r.chance(10);
        if already { std::fs::create_dir_all(md.join("m")).unwrap(); }
        assert_eq!(is_installed(m, &dl), complete, "seed {seed}");
        let res = move_in(m, &dl, &md);
        let want_ok = complete && !stray && !already;
        assert_eq!(res.is_ok(), want_ok, "seed {seed}: complete {complete} stray {stray} already {already}: {res:?}");
        assert_eq!(is_installed(m, &md), want_ok, "seed {seed}: installed after move");
        if want_ok { assert!(!dl.join("m").exists(), "seed {seed}: download folder left"); }
        seen.insert((complete, stray, already));
        std::fs::remove_dir_all(&d).unwrap();
    }
    assert_eq!(seen.len(), 8, "all folder situations reached");
    println!("installed/move-in: 10000/10000, situations {}", seen.len());
}

/// Online: Hugging Face must report exactly our size and SHA-256 for every pinned link.
/// Run by hand (and before changing the list): cargo test --release --test catalog online -- --ignored --nocapture
#[test]
#[ignore]
fn online_links_match_hugging_face() {
    let agent: ureq::Agent = ureq::Agent::config_builder().max_redirects(0).http_status_as_error(false).build().into();
    let ms = parse(TEAM_P).unwrap();
    let mut n = 0;
    for m in &ms {
        for f in &m.files {
            let resp = agent.head(&m.url(f)).call().expect("HEAD");
            let h = |k: &str| resp.headers().get(k).and_then(|v| v.to_str().ok()).map(|s| s.trim_matches('"').to_string());
            assert!(resp.status().is_redirection() || resp.status() == 200, "{}: status {}", f.path, resp.status());
            assert_eq!(h("x-linked-size").and_then(|s| s.parse::<u64>().ok()), Some(f.size), "{} size", f.path);
            assert_eq!(h("x-linked-etag").as_deref(), Some(f.sha256.as_str()), "{} sha256", f.path);
            n += 1;
        }
    }
    println!("online: {n} files match Hugging Face");
}

/// Found by the generator (2026-12-03): a list with only "part 2 of 2" was accepted.
#[test]
fn lone_part_is_refused() {
    let t = TEAM_P.replace(r#"{"path": "Q2_0/Qwen3.8-Flash-Next-GSQ-RCO-Q2_0-00001-of-00002.gguf", "size": 37623740192, "sha256": "69820c02ec7d0b45ef2ebb19d6620299db749fe2aded7f39f93c6b88b199b720"},"#, "");
    assert_ne!(t, TEAM_P);
    assert!(parse(&t).unwrap_err().contains("part 1 of 1"));
}
