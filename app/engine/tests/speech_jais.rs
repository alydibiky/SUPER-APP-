//! JS3: Jais-ASR's catalog entry and its own engine's command line (it never joins the router).
use superapp_engine::{catalog, speech};

#[test]
fn jais_entry_and_command_line() {
    let m = speech::jais();
    assert_eq!((m.id.as_str(), m.licence.as_str(), m.commit.as_str()), (speech::JAIS_ID, "Apache-2.0", "3e7418cf479a454782a95b03db32c41f3002a0e2"));
    assert_eq!(m.files.iter().map(|f| (f.path.as_str(), f.size)).collect::<Vec<_>>(), vec![("Jais-ASR-Q8_0.gguf", 5_386_367_072), ("mmproj-Jais-ASR-F16.gguf", 1_328_274_272)]);
    assert!(m.files.iter().all(|f| f.sha256.len() == 64 && f.sha256.chars().all(|c| c.is_ascii_hexdigit())));
    let d = std::path::Path::new("/m");
    let a = speech::jais_args(d, 8123);
    let has = |k: &str, v: &str| a.windows(2).any(|w| w[0] == k && w[1] == v);
    assert!(has("--mmproj", &d.join("speech-jais").join("mmproj-Jais-ASR-F16.gguf").to_string_lossy()));
    assert!(has("-m", &d.join("speech-jais").join("Jais-ASR-Q8_0.gguf").to_string_lossy()));
    assert!(has("--host", "127.0.0.1") && has("--port", "8123") && has("-np", "1") && has("--cache-ram", "0") && has("--ctx-size", "4096"));
    // the router's preset never names Jais (its engine can't run it)
    let tmp = std::env::temp_dir().join(format!("sa_jais_{}", std::process::id()));
    std::fs::create_dir_all(tmp.join("speech-jais")).unwrap();
    assert!(!speech::router_preset(&tmp).contains("jais"));
    assert!(!catalog::is_installed(&m, &tmp), "not installed until both files are there at their exact size");
    let _ = std::fs::remove_dir_all(&tmp);
}
