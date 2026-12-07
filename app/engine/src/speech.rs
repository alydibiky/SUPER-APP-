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

/// Its section of the engine's preset file ("" when not installed: a missing model would show as broken).
pub fn router_preset(models_dir: &Path) -> String {
    crate::catalog::router_presets(&[model()], models_dir)
}

/// What the speech model writes when it heard no words (Jais-ASR), or nothing: such pieces are left out.
pub fn is_empty_text(t: &str) -> bool {
    let t = t.trim();
    t.is_empty() || t == "[IFM-NoTranscript]"
}
