//! The Transcriber's speech model (Ali's OK TR-U1, 2026-12-07): Qwen3-ASR to start; Jais-ASR joins when
//! the build has its patched engine, then Ali's own 30-voice-note test keeps the best (E4).
//! It runs in the same llama.cpp engine on this laptop (127.0.0.1 only), through the router:
//! POST /v1/audio/transcriptions with the field model=speech. Nothing is sent away.

use std::path::Path;

/// The speech model's id: its folder name under the models folder, and its name in the engine.
pub const ID: &str = "speech";

/// The speech model, from catalog/speech.json.
pub fn model() -> crate::catalog::Model {
    crate::catalog::parse(crate::catalog::SPEECH).expect("catalog/speech.json is checked by a test").remove(0)
}

/// JS3 (Ali's OK U1–U7, 2026-12-09): Jais-ASR writes Arabic notes. Its own folder under the models folder.
pub const JAIS_ID: &str = "speech-jais";

/// Jais-ASR, from catalog/speech_jais.json (run by the patched engine in engine-jais/, not by the router).
pub fn jais() -> crate::catalog::Model {
    crate::catalog::parse(crate::catalog::SPEECH_JAIS).expect("catalog/speech_jais.json is checked by a test").remove(0)
}

/// The command line for Jais's own engine: one slot, the context and cache rule from its catalog entry, 127.0.0.1 only.
pub fn jais_args(models_dir: &Path, port: u16) -> Vec<String> {
    let m = jais();
    let dir = models_dir.join(&m.id);
    let file = |i: usize| dir.join(crate::catalog::local_name(&m.files[i].path)).to_string_lossy().into_owned();
    let mut a: Vec<String> = vec!["-m".into(), file(0), "--mmproj".into(), file(1), "--host".into(), "127.0.0.1".into(), "--port".into(), port.to_string(), "-np".into(), "1".into()];
    for (k, v) in &m.engine { a.push(format!("--{k}")); a.push(v.clone()); }
    a
}

/// Its section of the engine's preset file ("" when not installed: a missing model would show as broken).
pub fn router_preset(models_dir: &Path) -> String {
    crate::catalog::router_presets(&[model()], models_dir)
}

/// What the speech model writes when it heard no words (Jais-ASR), or nothing: such pieces are left out.
pub fn is_empty_text(t: &str) -> bool {
    let t = t.trim();
    t.is_empty() || t == "[IFM-NoTranscript]"
}
