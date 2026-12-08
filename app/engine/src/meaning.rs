//! Finding paragraphs by meaning (Ali's R3): a small "embedding" model (multilingual-e5-small, MIT)
//! turns each paragraph and the question into a list of 384 numbers, a "meaning fingerprint". Two
//! texts that mean the same thing get fingerprints that point the same way, even when one is Arabic
//! and the other English. Code then combines this with the word score (`fuse`): neither alone decides.
//!
//! The model runs in the same llama.cpp engine on this laptop (127.0.0.1 only); nothing is sent away.

use crate::http;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The meaning model's id: its folder name under the models folder, and its name in the engine.
pub const ID: &str = "meaning";

/// The meaning model, from catalog/meaning.json.
pub fn model() -> crate::catalog::Model {
    crate::catalog::parse(crate::catalog::MEANING).expect("catalog/meaning.json is checked by a test").remove(0)
}

/// The installed meaning model's file, if every file is in place (see `catalog::is_installed`).
pub fn installed_file(models_dir: &Path) -> Option<PathBuf> {
    let m = model();
    crate::catalog::is_installed(&m, models_dir).then(|| models_dir.join(&m.id).join(crate::catalog::local_name(&m.files[0].path)))
}

/// The engine's per-model settings (`--models-preset`): the meaning model needs embeddings switched
/// on and mean pooling (as the model card says). Written only when the model is installed: a preset
/// for a missing model would show up as a broken model.
pub fn router_preset(file: &Path) -> String {
    let path = file.to_string_lossy().replace('\\', "/");
    // a path the preset reader would cut short (`;` or `#`) is left out: the engine finds the file in its folder
    let model = if crate::catalog::ini_safe(&path) { format!("model = {path}\n") } else { String::new() };
    format!("[{ID}]\n{model}embeddings = true\npooling = mean\nctx-size = 2048\nbatch-size = 512\nubatch-size = 512\n")
}

/// Asks the meaning model for fingerprints of texts, in order (the query first, then paragraphs).
pub type FingerprintFn<'a> = dyn Fn(&[String]) -> Result<Vec<Vec<f32>>, String> + 'a;

/// e5 models expect these prefixes (from the model's own instructions).
pub fn as_query(q: &str) -> String { format!("query: {}", q.split_whitespace().collect::<Vec<_>>().join(" ")) }
pub fn as_passage(p: &str) -> String { format!("passage: {}", p.split_whitespace().collect::<Vec<_>>().join(" ")) }

/// Ask the engine for the fingerprints of `texts`, in the same order. `model`: the router's model id
/// (None for a server that runs only the meaning model).
pub fn embed(port: u16, model: Option<&str>, texts: &[String], timeout: Duration) -> Result<Vec<Vec<f32>>, String> {
    if texts.is_empty() { return Ok(vec![]); }
    let mut body = serde_json::json!({ "input": texts });
    if let Some(m) = model { body["model"] = serde_json::json!(m); }
    let r = http::request(port, "POST", "/v1/embeddings", Some(&body.to_string()), timeout)?;
    if r.status != 200 { return Err(format!("embeddings: HTTP {}", r.status)); }
    parse_embeddings(&r.body, texts.len())
}

/// The engine's answer → one fingerprint per text, by its `index` (never trusting the order).
pub fn parse_embeddings(body: &str, n: usize) -> Result<Vec<Vec<f32>>, String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let data = v.get("data").and_then(|d| d.as_array()).ok_or("no data")?;
    let mut out: Vec<Option<Vec<f32>>> = vec![None; n];
    for (k, d) in data.iter().enumerate() {
        let i = d.get("index").and_then(|x| x.as_u64()).map_or(k, |x| x as usize);
        let e: Vec<f32> = d.get("embedding").and_then(|x| x.as_array()).ok_or("no embedding")?.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect();
        if i >= n || e.is_empty() { return Err("bad index".into()); }
        out[i] = Some(e);
    }
    let dim = out.iter().flatten().map(|e| e.len()).next().unwrap_or(0);
    out.into_iter().map(|e| e.filter(|e| e.len() == dim).ok_or_else(|| "missing or uneven fingerprint".to_string())).collect()
}

/// How much two fingerprints point the same way: 1 = same meaning, 0 = unrelated.
pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() { return 0.0; }
    let (mut d, mut na, mut nb) = (0.0f64, 0.0f64, 0.0f64);
    for (x, y) in a.iter().zip(b) { d += (*x as f64) * (*y as f64); na += (*x as f64).powi(2); nb += (*y as f64).powi(2); }
    if na == 0.0 || nb == 0.0 { 0.0 } else { (d / (na.sqrt() * nb.sqrt())) as f32 }
}

/// Combine two rankings of the same paragraphs (reciprocal-rank fusion, as in the search merge):
/// each paragraph scores 1/(60 + its place) in the word ranking plus the same in the meaning ranking.
/// Ties keep the word order. Returns one score per paragraph, in the input order.
pub fn fuse(word: &[f64], meaning: &[f32]) -> Vec<f64> {
    let n = word.len().min(meaning.len());
    let place = |vals: &dyn Fn(usize) -> f64| -> Vec<usize> {
        let mut idx: Vec<usize> = (0..n).collect();
        idx.sort_by(|&a, &b| vals(b).partial_cmp(&vals(a)).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(&b)));
        let mut p = vec![0; n];
        for (rank, i) in idx.into_iter().enumerate() { p[i] = rank; }
        p
    };
    let pw = place(&|i| word[i]);
    let pm = place(&|i| meaning[i] as f64);
    (0..n).map(|i| 1.0 / (61.0 + pw[i] as f64) + 1.0 / (61.0 + pm[i] as f64)).collect()
}

/// How much the word score counts next to meaning (meaning decides; words only break near-ties).
pub const WORD_WEIGHT: f64 = 0.02;

/// The score used to choose paragraphs when the meaning model is ready: meaning (cosine) plus a small
/// share of the word score (scaled so the best word score counts WORD_WEIGHT).
/// Measured in tests/meaning.rs on 10,000 + 2,500 held-out cases: top-3 found 80.3% → 97.2%.
pub fn blend(word: &[f64], meaning: &[f32]) -> Vec<f64> {
    let top = word.iter().cloned().fold(0.0f64, f64::max).max(1e-9);
    word.iter().zip(meaning).map(|(w, m)| *m as f64 + WORD_WEIGHT * (w.max(0.0) / top)).collect()
}

/// Whether paragraphs are chosen by `blend` when the meaning model is ready. Set from the measured
/// comparison in tests/meaning.rs (that test fails if this disagrees with the numbers).
pub const USE_MEANING: bool = true;
