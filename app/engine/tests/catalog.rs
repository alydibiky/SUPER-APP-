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
    assert_eq!(ids, ["brain", "qwen4", "jais", "search", "rerank", "coder", "gemma"]);
    let gb = |id: &str| ms.iter().find(|m| m.id == id).unwrap().total_bytes();
    // real sizes from Hugging Face, the same numbers the Models screen shows
    // B3 (2026-12-06): the 3.5-bit brain, 78.7 GB; part 2 (26.8 GB) is the lookup table kept off the GPU
    assert_eq!(gb("brain"), 54_817_524_224 + 28_800_138_432 + 907_543_008);
    assert_eq!(ms[0].size_mb(), 80_610);
    assert_eq!(ms[0].engine, vec![("override-tensor".to_string(), "per_layer_token_embd=CPU".to_string())]);
    // 2026-12-07: Qwen4-35B-A3B (Apache-2.0), 33.5 GB; its 11.5 GB lookup table also stays off the GPU,
    // so it (about 22 GB on the GPU) and Jais (22.4 GB) fit together in 64 GB without taking turns
    assert_eq!(gb("qwen4"), 10_948_032 + 27_989_660_224 + 4_897_230_240 + 614_194_208);
    assert_eq!(ms[1].engine, ms[0].engine);
    assert!(ms[2..].iter().all(|m| m.engine.is_empty()), "only the brain and Qwen4 have their own engine settings");
    assert_eq!(gb("jais"), 22_368_019_936);
    assert_eq!(gb("search") + gb("rerank"), 4_918_813_408); // 4.9 GB together
    // B3-U3: with 64 GB of GPU memory the brain and Jais take turns, so the brain may be unloaded
    assert!(ms.iter().all(|m| !m.pinned), "a pinned brain would keep Jais out at 64 GB");
    let team = team(&ms);
    for j in ALL_JOBS { assert!(team.iter().any(|(k, v)| *k == j && !v.is_empty()), "no model for {j:?}"); }
    assert_eq!(team.iter().find(|(j, _)| *j == Job::Photos).unwrap().1, ["brain", "qwen4", "gemma"]);
    // Qwen4 is second: the brain stays first until Ali's comparison on the PX13 says otherwise
    assert_eq!(team.iter().find(|(j, _)| *j == Job::General).unwrap().1, ["brain", "qwen4"]);
    for m in &ms { for f in &m.files { assert!(m.url(f).contains(&m.commit)); } }
}

#[test]
fn speech_model_list_is_pinned_and_apart() {
    // TR-U1: Qwen3-ASR (Apache-2.0), 2.5 GB with its sound reader, never chosen for chatting
    let m = superapp_engine::speech::model();
    assert_eq!(m.id, "speech");
    assert!(m.jobs.is_empty());
    assert_eq!(m.total_bytes(), 2_165_035_232 + 355_709_376);
    assert_eq!(m.licence, "Apache-2.0");
    assert!(m.files.iter().all(|f| f.sha256.len() == 64 && m.url(f).contains(&m.commit)));
    // cache-ram 0: no old prompts kept (each recording is new audio); stops the engine growing past memory
    assert_eq!(m.engine, vec![("cache-ram".to_string(), "0".to_string()), ("ctx-size".to_string(), "4096".to_string())]);
    assert!(!parse(TEAM_P).unwrap().iter().any(|t| t.id == m.id));
    // not installed → no engine section (a missing model would show as broken)
    let dir = std::env::temp_dir().join(format!("sa-speech-{}", std::process::id()));
    assert_eq!(superapp_engine::speech::router_preset(&dir), "");
}

// ---------- 10,000 broken lists ----------
fn pick<'a>(r: &mut Rng, xs: &[&'a str]) -> &'a str { xs[r.range(0, xs.len() as u64 - 1) as usize] }
const BREAKS: usize = 20;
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
        // B3-U2: engine settings may never point at another file, start a new section or hide a comment
        16 => { m["engine"] = serde_json::json!({ pick(&mut r, &["model", "m", "mmproj", "port", "host", "models-dir", "hf-repo", "alias", "api-key", "Override-Tensor", "--ot", "o t", ""]): "x" }); }
        17 => { m["engine"] = serde_json::json!({ "override-tensor": pick(&mut r, &["a=CPU\n[jais]", "a=CPU ; x", "a=CPU#x", "[x]", " a=CPU", "", "a=CPU\r", "a]"]) }); }
        18 => { m["engine"] = serde_json::json!({ "override-tensor": 5 }); }
        19 => { m["engine"] = serde_json::json!(["override-tensor"]); }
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
    // what sits in the models folder before: 0 nothing, 1 an empty folder, 2 an older version (other names),
    // 3 an older version with today's names but other sizes, 4 today's version already installed
    let total = |p: &std::path::Path| -> u64 { fn walk(p: &std::path::Path) -> u64 { std::fs::read_dir(p).map(|rd| rd.flatten().map(|e| if e.path().is_dir() { walk(&e.path()) } else { e.metadata().unwrap().len() }).sum()).unwrap_or(0) } walk(p) };
    for seed in 1..=10_000u64 {
        let mut r = Rng::new(seed);
        let d = base.join(seed.to_string());
        let (dl, md) = (d.join("downloads"), d.join("models"));
        let old = old_dir(&md);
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
        let before = r.range(0, 4);
        let mut old_names: Vec<(String, usize)> = vec![];
        if before > 0 { std::fs::create_dir_all(md.join("m")).unwrap(); }
        if before == 2 { for k in 0..r.range(1, 3) { old_names.push((format!("m-Q2_0-0000{k}.gguf"), r.range(1, 40) as usize)); } }
        if before == 3 { for f in &m.files { old_names.push((local_name(&f.path).to_string(), f.size as usize + r.range(1, 9) as usize)); } }
        if before == 4 { for f in &m.files { old_names.push((local_name(&f.path).to_string(), f.size as usize)); } }
        for (n, z) in &old_names { std::fs::write(md.join("m").join(n), vec![1u8; *z]).unwrap(); }
        let old_bytes: u64 = old_names.iter().map(|(_, z)| *z as u64).sum();
        // a folder of the same stamp already kept from an earlier day: the new one must not mix with it
        let taken = r.chance(4);
        if taken { std::fs::create_dir_all(old.join("m-77")).unwrap(); std::fs::write(old.join("m-77").join("keep.gguf"), b"k").unwrap(); }
        let all_before = total(&d);
        assert_eq!(is_installed(m, &dl), complete, "seed {seed}");
        let res = move_in(m, &dl, &md, &old, "77");
        let want_ok = complete && !stray && before != 4;
        assert_eq!(res.is_ok(), want_ok, "seed {seed}: complete {complete} stray {stray} before {before}: {res:?}");
        assert_eq!(is_installed(m, &md), want_ok || before == 4, "seed {seed}: installed after move");
        // nothing is ever deleted: every byte is still somewhere
        assert_eq!(total(&d), all_before, "seed {seed}: bytes lost");
        if let Ok(mi) = &res {
            assert!(!dl.join("m").exists(), "seed {seed}: download folder left");
            match (before, &mi.kept) {
                (0, None) => {}
                (1..=3, Some(k)) => {
                    assert_eq!(k.bytes, old_bytes, "seed {seed}: kept size");
                    assert_eq!(k.folder, old.join(if taken { "m-77-2" } else { "m-77" }).join("m").parent().unwrap(), "seed {seed}: kept folder");
                    for (n, z) in &old_names { assert_eq!(std::fs::metadata(k.folder.join("m").join(n)).unwrap().len(), *z as u64, "seed {seed}: kept {n}"); }
                }
                other => panic!("seed {seed}: kept {other:?}"),
            }
            if taken { assert!(old.join("m-77").join("keep.gguf").is_file(), "seed {seed}: earlier kept folder touched"); }
        } else if before > 0 {
            // refused: the models folder is as it was
            for (n, z) in &old_names { assert_eq!(std::fs::metadata(md.join("m").join(n)).unwrap().len(), *z as u64, "seed {seed}: {n} moved on a refusal"); }
        }
        seen.insert((complete, stray, before));
        let _ = std::fs::remove_dir_all(&d);
    }
    assert_eq!(seen.len(), 20, "all folder situations reached");
    println!("installed/move-in: 10000/10000, situations {}", seen.len());
}

/// Files of an older version in the download folder: found exactly (a second calculation), moved aside
/// with their names and sizes, nothing deleted; today's files and their `.part` stay.
#[test]
fn stray_files_set_aside_10k() {
    let base = std::env::temp_dir().join(format!("sa_stray_{}", std::process::id()));
    let ms = parse(TEAM_P).unwrap();
    let mut shapes = HashSet::new();
    for seed in 1..=10_000u64 {
        let mut r = Rng::new(seed);
        let m = &ms[r.range(0, ms.len() as u64 - 1) as usize];
        let d = base.join(seed.to_string());
        let dir = d.join("downloads").join(&m.id);
        std::fs::create_dir_all(&dir).unwrap();
        let mut want: Vec<String> = vec![];
        let mut want_bytes = 0u64;
        let mut kinds = vec![];
        for _ in 0..r.range(0, 6) {
            let f = &m.files[r.range(0, m.files.len() as u64 - 1) as usize];
            let ln = local_name(&f.path);
            let (name, stray) = match r.range(0, 7) {
                0 => (ln.to_string(), false),
                1 => (format!("{ln}.part"), false),
                2 => (format!("{ln}.part.part"), true),
                3 => { let n = ln.replace("IQ3_S", "Q2_0").replace("Q4_K_M", "Q3_K_M"); let s = n != ln; (n, s) }
                4 => (format!("{}.part", ln.replace("IQ3_S", "Q2_0").replace("Q4_K_M", "Q3_K_M")), false),
                5 => (format!(" {ln}"), true),
                6 => (ln.to_uppercase(), ln != ln.to_uppercase()),
                _ => ("notes.txt".into(), true),
            };
            // case 3/4 keep today's name when nothing was replaced: then it is ours, not stray
            let stray = stray || (name != ln && name != format!("{ln}.part") && !m.files.iter().any(|g| { let l = local_name(&g.path); name == l || name == format!("{l}.part") }));
            let p = dir.join(&name);
            if p.exists() { continue; }
            let z = r.range(1, 50);
            std::fs::write(&p, vec![2u8; z as usize]).unwrap();
            kinds.push(stray);
            if stray { want.push(name); want_bytes += z; }
        }
        want.sort();
        shapes.insert((m.id.clone(), kinds.len(), kinds.iter().filter(|k| **k).count()));
        let got = stray_files(m, &d.join("downloads"));
        let names: Vec<String> = got.iter().map(|p| p.file_name().unwrap().to_string_lossy().to_string()).collect();
        assert_eq!(names, want, "seed {seed} {}", m.id);
        let kept = set_aside(&m.id, &got, &d.join("old_models"), "5").unwrap();
        match kept {
            None => assert!(want.is_empty(), "seed {seed}"),
            Some(k) => {
                assert_eq!(k.bytes, want_bytes, "seed {seed}");
                for n in &want { assert!(k.folder.join(n).is_file(), "seed {seed}: {n} not kept"); assert!(!dir.join(n).exists(), "seed {seed}: {n} left"); }
            }
        }
        assert!(stray_files(m, &d.join("downloads")).is_empty(), "seed {seed}: strays left");
        let _ = std::fs::remove_dir_all(&d);
    }
    println!("stray files 10k: 0 wrong, shapes {}", shapes.len());
    assert!(shapes.len() >= 60);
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
    let t = TEAM_P.replace(r#"{"path": "IQ3_S/Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S-00001-of-00002.gguf", "size": 54817524224, "sha256": "4c1eb2ceb4915e1192f4f386021897bde56a97f40a0bb78bb86465e0f7d2aca3"},"#, "");
    assert_ne!(t, TEAM_P);
    assert!(parse(&t).unwrap_err().contains("part 1 of 1"));
}

// ---------- B3-U2: the engine's preset file ----------
/// A second, separate reader with llama.cpp's own preset rules (common/preset.cpp, b12966): a value
/// ends at spaces followed by `;`, `#` or the line end. What it reads must be exactly what we meant.
fn read_like_llama(ini: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut out: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for line in ini.split('\n') {
        let l = line.trim_start_matches([' ', '\t']);
        if l.is_empty() || l.starts_with(';') || l.starts_with('#') { continue; }
        if let Some(rest) = l.strip_prefix('[') { out.push((rest.split(']').next().unwrap().trim().to_string(), vec![])); continue; }
        let (k, v) = l.split_once('=').expect("key = value");
        let cut = v.find([';', '#']).unwrap_or(v.len());
        out.last_mut().expect("a section first").1.push((k.trim().to_string(), v[..cut].trim().to_string()));
    }
    out
}

#[test]
fn router_presets_10k_folders() {
    let ms = parse(TEAM_P).unwrap();
    let base = std::env::temp_dir().join(format!("sa_preset_{}", std::process::id()));
    let names = ["models", "Super App/models", "Ali #1/models", "a;b/models", "نماذج/models", "x y  z/models", "C#/m"];
    let mut shapes = HashSet::new();
    let (mut bad, n) = (Vec::new(), 10_000u64);
    for seed in 1..=n {
        let mut r = Rng::new(seed);
        let dir = base.join(seed.to_string()).join(names[r.range(0, names.len() as u64 - 1) as usize]);
        // a stand-in with the real ids and file names (tiny files with the listed sizes would be 100 GB):
        // the same list, sizes 1..9 bytes
        let mut small = ms.clone();
        let mut want_installed = Vec::new();
        for m in small.iter_mut() {
            for f in m.files.iter_mut() { f.size = r.range(1, 9); }
            if m.files.len() > 1 && r.chance(30) { m.files.reverse(); } // parts listed out of order
            let state = r.range(0, 3); // 0 none, 1 half, 2/3 all
            for (i, f) in m.files.iter().enumerate() {
                if state == 0 || (state == 1 && i == 0) { continue; }
                let p = dir.join(&m.id).join(local_name(&f.path));
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::write(&p, vec![0u8; f.size as usize]).unwrap();
            }
            if state >= 2 { want_installed.push(m.id.clone()); }
        }
        // an old file left in the brain's folder must never be the one loaded
        if r.chance(25) { let d = dir.join("brain"); std::fs::create_dir_all(&d).unwrap(); std::fs::write(d.join("Qwen3.8-Flash-Next-GSQ-RCO-Q2_0-00001-of-00002.gguf"), b"old").unwrap(); }
        let ini = router_presets(&small, &dir);
        let got = read_like_llama(&ini);
        // the test's own rule, apart from the code's: a path with ; or # would be cut by llama.cpp
        let safe = !dir.to_string_lossy().contains([';', '#']);
        shapes.insert(format!("{}{safe}{}", want_installed.len(), want_installed.contains(&"brain".to_string())));
        let ids: Vec<&str> = got.iter().map(|(s, _)| s.as_str()).collect();
        if ids != want_installed.iter().map(String::as_str).collect::<Vec<_>>() { bad.push(format!("seed {seed}: sections {ids:?} want {want_installed:?}")); }
        for (id, kv) in &got {
            let m = small.iter().find(|m| &m.id == id).unwrap();
            let get = |k: &str| kv.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
            let main = m.files.iter().find(|f| { let n = local_name(&f.path); !n.starts_with("mmproj") && (m.files.len() < 3 || n.contains("-00001-of-")) }).unwrap();
            // the app writes "/" on purpose (llama.cpp's reader and Windows both take it); the test's first version
            // wanted Windows' "\\" and failed on the Windows build (runs 47798929761, 48154679640): fixed here, in the test
            let want_model = safe.then(|| dir.join(&m.id).join(local_name(&main.path)).to_string_lossy().replace('\\', "/"));
            if get("model") != want_model { bad.push(format!("seed {seed} {id}: model {:?} want {want_model:?}", get("model"))); }
            if let Some(p) = get("model") { if !std::path::Path::new(&p).is_file() { bad.push(format!("seed {seed}: {p} is not a file")); } }
            let vision = m.files.iter().find(|f| local_name(&f.path).starts_with("mmproj"));
            if get("mmproj").is_some() != (vision.is_some() && safe) { bad.push(format!("seed {seed} {id}: mmproj")); }
            for (k, v) in &m.engine { if get(k).as_deref() != Some(v.as_str()) { bad.push(format!("seed {seed} {id}: {k} lost")); } }
            if kv.len() != usize::from(get("model").is_some()) + usize::from(get("mmproj").is_some()) + m.engine.len() { bad.push(format!("seed {seed} {id}: extra lines {kv:?}")); }
        }
        let _ = std::fs::remove_dir_all(base.join(seed.to_string())); // a case with nothing installed made no folder
    }
    println!("router presets 10k: {} wrong, {} shapes", bad.len(), shapes.len());
    assert!(bad.is_empty(), "{:?}", &bad[..bad.len().min(6)]);
    assert!(shapes.len() >= 12, "{shapes:?}");
}

#[test]
fn brain_preset_exact_text() {
    // what the engine gets for the installed brain (sizes shrunk; same names)
    let mut ms = parse(TEAM_P).unwrap();
    ms.truncate(1);
    for f in ms[0].files.iter_mut() { f.size = 1; }
    let dir = std::env::temp_dir().join(format!("sa_brainini_{}", std::process::id())).join("models");
    for f in &ms[0].files { let p = dir.join("brain").join(local_name(&f.path)); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, b"x").unwrap(); }
    let d = dir.to_string_lossy().replace('\\', "/");
    assert_eq!(router_presets(&ms, &dir), format!("[brain]\nmodel = {d}/brain/Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S-00001-of-00002.gguf\nmmproj = {d}/brain/mmproj-Qwen3.8-Flash-Next-BF16.gguf\noverride-tensor = per_layer_token_embd=CPU\n\n"));
    std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}
