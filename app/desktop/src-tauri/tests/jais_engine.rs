//! JS3 (Ali's OK U1–U7): Jais-ASR for Arabic notes. The rules always; with the real engine and model (the patched
//! fork's llama-server + the two Jais files), a real Egyptian-speaker clip written end to end.
//! Real part: SUPERAPP_JAIS_ENGINE=<llama-server of the fork>, SUPERAPP_JAIS_MODELS=<folder with speech-jais/>,
//! SA_JAIS_WAV=<a 16 kHz WAV clip>. Without them it prints SKIPPED.
use superapp_desktop_lib::jais_engine::{find_exe, JaisEngine, JaisView};
use superapp_desktop_lib::transcriber_desk::TranscriberDesk;

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_jais_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn used_only_with_engine_model_and_not_always_qwen() {
    let d = tmp("rules");
    let settings = d.join("settings").join("speech.json");
    let exe = d.join("llama-server");
    std::fs::write(&exe, b"x").unwrap();
    // no model files yet: not used (U4: until Download, Qwen writes every note)
    let j = JaisEngine::new(Some(exe.clone()), Some(d.join("models")), Some(settings.clone()));
    assert_eq!(j.view(), JaisView { engine: true, installed: false, always_qwen: false, running: false });
    assert!(!j.usable());
    assert_eq!(j.port(), Err("not_usable".into()), "never started when it can't be used");
    // the model "downloaded" (both files at their exact size; sparse files, no 6.7 GB written)
    let m = superapp_engine::speech::jais();
    std::fs::create_dir_all(d.join("models").join(&m.id)).unwrap();
    for f in &m.files { std::fs::File::create(d.join("models").join(&m.id).join(&f.path)).unwrap().set_len(f.size).unwrap(); }
    assert!(j.usable());
    // U6: "Always use Qwen3-ASR" is kept across a restart
    j.set_always_qwen(true);
    assert!(!j.usable());
    let again = JaisEngine::new(Some(exe), Some(d.join("models")), Some(settings));
    assert!(again.view().always_qwen && !again.usable());
    again.set_always_qwen(false);
    assert!(again.usable());
    // no engine in the app: never used
    assert!(!JaisEngine::new(None, Some(d.join("models")), None).usable());
    if std::env::var_os("SUPERAPP_JAIS_ENGINE").is_none() { assert_eq!(find_exe(Some(&d.join("nowhere"))), None); }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_real_arabic_note_is_written_by_jais_with_its_label() {
    let (Ok(exe), Ok(models), Ok(wav)) = (std::env::var("SUPERAPP_JAIS_ENGINE"), std::env::var("SUPERAPP_JAIS_MODELS"), std::env::var("SA_JAIS_WAV")) else {
        eprintln!("SKIPPED: set SUPERAPP_JAIS_ENGINE, SUPERAPP_JAIS_MODELS and SA_JAIS_WAV");
        return;
    };
    let d = tmp("real");
    let j = JaisEngine::new(Some(exe.into()), Some(models.into()), None);
    assert!(j.usable(), "the model files are not complete");
    let port = j.port().expect("Jais's engine starts and answers");
    assert_eq!(j.port().unwrap(), port, "a running engine is re-used, not started twice");
    let script = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sidecar/transcribe/transcribe.py");
    let t = TranscriberDesk::new(superapp_desktop_lib::code_tool::python_for_tests(), script, d.join("transcripts"), d.join("docs"));
    let mut it = t.add(&[std::path::PathBuf::from(wav)], "screen", 1).remove(0);
    assert!(t.read_sound(&mut it).unwrap());
    // the same engine stands in for Qwen3-ASR's first listen here (no Qwen files in this box); it hears Arabic
    t.write(&mut it, port, Some(port), &mut |_| {}).unwrap();
    println!("model {:?} dialect {:?}: {:?}", it.model, it.dialect, it.lines.iter().map(|l| &l.text).collect::<Vec<_>>());
    assert_eq!(it.model, superapp_engine::speech::jais().name);
    assert!(["egyptian", "formal"].contains(&it.dialect.as_str()), "label {:?}", it.dialect);
    assert!(!it.lines.is_empty() && it.lines.iter().all(|l| !l.text.trim_start().starts_with('[')), "no tag left in the text");
    j.stop();
    assert!(!j.view().running);
    let _ = std::fs::remove_dir_all(&d);
}
