//! Task 15: the speech engine's memory setting (`cache-ram = 0`) really reaches the engine the way the app
//! starts it: `host.rs` writes `superapp_engine::speech::router_preset(models_dir)` into router_preset.ini and
//! passes it to llama-server with `--models-preset`. Numbers (300 clips through the router, before → after):
//! docs/HELPER_NOTES.md, Task 15.

use std::path::{Path, PathBuf};

/// A models folder where the speech model counts as installed: each file has its exact size (sparse, no disk used).
fn fake_installed(dir: &Path) {
    let m = superapp_engine::speech::model();
    std::fs::create_dir_all(dir.join(&m.id)).unwrap();
    for f in &m.files {
        let name = f.path.rsplit('/').next().unwrap();
        std::fs::File::create(dir.join(&m.id).join(name)).unwrap().set_len(f.size).unwrap();
    }
}

/// The `key = value` lines of one `[section]` of the preset text.
fn section(ini: &str, name: &str) -> Vec<(String, String)> {
    let mut inside = false;
    let mut out = Vec::new();
    for l in ini.lines().map(str::trim) {
        if l.starts_with('[') {
            inside = l == format!("[{name}]");
        } else if inside {
            if let Some((k, v)) = l.split_once('=') {
                out.push((k.trim().to_string(), v.trim().to_string()));
            }
        }
    }
    out
}

#[test]
fn speech_preset_holds_cache_ram_0() {
    let dir = std::env::temp_dir().join(format!("sa-speech-mem-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    fake_installed(&dir);
    let ini = superapp_engine::speech::router_preset(&dir);
    let s = section(&ini, "speech");
    let get = |k: &str| s.iter().filter(|(a, _)| a == k).map(|(_, v)| v.as_str()).collect::<Vec<_>>();
    // exactly one cache-ram line, and it is 0: no old prompts kept (each recording is new audio)
    assert_eq!(get("cache-ram"), vec!["0"], "preset was:\n{ini}");
    assert_eq!(get("ctx-size"), vec!["4096"]);
    // its own two files, by full path (an old file in the folder can never be loaded by mistake)
    let model = get("model");
    let mmproj = get("mmproj");
    assert!(model.len() == 1 && model[0].ends_with("/speech/Qwen3-ASR-1.7B-Q8_0.gguf"), "{model:?}");
    assert!(mmproj.len() == 1 && mmproj[0].ends_with("/speech/mmproj-Qwen3-ASR-1.7B-Q8_0.gguf"), "{mmproj:?}");
    // every value survives llama.cpp's preset reader whole (no ; or # cutting the line short)
    assert!(s.iter().all(|(_, v)| superapp_engine::catalog::ini_safe(v)));
    // the speech section is the one the app adds after the Team P sections: those never carry it
    let team = superapp_engine::catalog::router_presets(&superapp_engine::catalog::parse(superapp_engine::catalog::TEAM_P).unwrap(), &dir);
    assert!(section(&team, "speech").is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Writes the preset exactly as the app would for a real models folder, for the 300-clip run
/// (tests/speech_memory_run.py). Needs SPEECH_MODELS_DIR (holding speech/ with the two real files) and
/// SPEECH_PRESET_OUT; without them it says SKIPPED.
#[test]
fn write_real_speech_preset() {
    let (Ok(models), Ok(out)) = (std::env::var("SPEECH_MODELS_DIR"), std::env::var("SPEECH_PRESET_OUT")) else {
        eprintln!("SKIPPED: set SPEECH_MODELS_DIR and SPEECH_PRESET_OUT");
        return;
    };
    let ini = superapp_engine::speech::router_preset(&PathBuf::from(&models));
    assert!(!ini.is_empty(), "the speech model is not installed in {models} (exact sizes needed)");
    std::fs::write(&out, &ini).unwrap();
    eprintln!("wrote {out}:\n{ini}");
}
