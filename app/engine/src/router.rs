//! Models: load and unload them through llama-server's router mode.
//! The app's own memory planner (`memory::plan_load`) decides what to unload: it knows which
//! models are pinned (the main "brain") and says an honest "no" when something can't fit.
//! The router only carries the plan out. Its own automatic unloading is switched off
//! (`--models-max 0`, no memory margin, `--no-models-autoload`) so there is one decider.

use crate::http;
use crate::memory::{plan_load, Loaded, PlanError, Want};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelState {
    Unloaded,
    Loading,
    Loaded,
    /// The last try to load it failed (for example a broken file).
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelInfo {
    pub id: String,
    pub state: ModelState,
    /// Memory it needs, in MB (rounded up). None = unknown.
    pub size_mb: Option<u64>,
}

/// What the manager talks to: the real router over HTTP, or a pretend one in the tests.
pub trait Backend {
    fn list(&mut self) -> Result<Vec<ModelInfo>, String>;
    fn load(&mut self, id: &str) -> Result<(), String>;
    fn unload(&mut self, id: &str) -> Result<(), String>;
    fn pause(&mut self, d: Duration) {
        std::thread::sleep(d);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    UnknownModel(String),
    SizeUnknown(String),
    WontFit(PlanError),
    Broken(String),
    TimedOut(String),
    Engine(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadReport {
    pub unloaded: Vec<String>,
    pub took_ms: u64,
}

pub struct Manager<B: Backend> {
    pub backend: B,
    pub budget_mb: u64,
    pub reserve_mb: u64,
    pub pinned: HashSet<String>,
    pub wait_limit: Duration,
    pub poll: Duration,
    last_used: HashMap<String, u64>,
    clock: u64,
}

impl<B: Backend> Manager<B> {
    pub fn new(backend: B, budget_mb: u64, reserve_mb: u64) -> Self {
        Manager { backend, budget_mb, reserve_mb, pinned: HashSet::new(), wait_limit: Duration::from_secs(180), poll: Duration::from_millis(100), last_used: HashMap::new(), clock: 0 }
    }

    /// Note that a model was just used (a chat answer), so it is the last to be unloaded.
    pub fn touch(&mut self, id: &str) {
        self.clock += 1;
        self.last_used.insert(id.to_string(), self.clock);
    }

    /// Memory used by loaded (and loading) models, and their names.
    pub fn in_use(list: &[ModelInfo]) -> (u64, Vec<String>) {
        let mut used = 0u64;
        let mut ids = Vec::new();
        for m in list.iter().filter(|m| matches!(m.state, ModelState::Loaded | ModelState::Loading)) {
            used = used.saturating_add(m.size_mb.unwrap_or(0));
            ids.push(m.id.clone());
        }
        (used, ids)
    }

    fn wait_for(&mut self, id: &str, done: impl Fn(ModelState) -> bool) -> Result<ModelState, LoadError> {
        let start = Instant::now();
        let mut waited = Duration::ZERO;
        loop {
            let list = self.backend.list().map_err(LoadError::Engine)?;
            let st = list.iter().find(|m| m.id == id).map(|m| m.state).ok_or_else(|| LoadError::UnknownModel(id.to_string()))?;
            if done(st) {
                return Ok(st);
            }
            // Real time for the real router; pretend time for test backends that don't sleep.
            if start.elapsed() >= self.wait_limit || waited >= self.wait_limit {
                return Err(LoadError::TimedOut(id.to_string()));
            }
            let p = self.poll;
            self.backend.pause(p);
            waited += p;
        }
    }

    /// Make sure `id` is loaded: plan, unload what the plan says (oldest-used first, never pinned),
    /// then load and wait until it is ready.
    pub fn ensure_loaded(&mut self, id: &str) -> Result<LoadReport, LoadError> {
        let t0 = Instant::now();
        let list = self.backend.list().map_err(LoadError::Engine)?;
        let want = list.iter().find(|m| m.id == id).ok_or_else(|| LoadError::UnknownModel(id.to_string()))?.clone();
        if want.state == ModelState::Loaded {
            self.touch(id);
            return Ok(LoadReport { unloaded: vec![], took_ms: 0 });
        }
        let size = want.size_mb.ok_or_else(|| LoadError::SizeUnknown(id.to_string()))?;
        let mut loaded = Vec::new();
        for m in list.iter().filter(|m| m.id != id && matches!(m.state, ModelState::Loaded | ModelState::Loading)) {
            let Some(sz) = m.size_mb else { return Err(LoadError::SizeUnknown(m.id.clone())) };
            loaded.push(Loaded {
                id: m.id.clone(),
                size_mb: sz,
                // A model still loading can't be stopped halfway, so it counts as pinned for this plan.
                pinned: self.pinned.contains(&m.id) || m.state == ModelState::Loading,
                last_used: *self.last_used.get(&m.id).unwrap_or(&0),
            });
        }
        let plan = plan_load(self.budget_mb, self.reserve_mb, &loaded, &Want { id: id.to_string(), size_mb: size }).map_err(LoadError::WontFit)?;
        for u in &plan {
            self.backend.unload(u).map_err(LoadError::Engine)?;
            self.wait_for(u, |s| matches!(s, ModelState::Unloaded | ModelState::Failed))?;
        }
        if want.state != ModelState::Loading {
            self.backend.load(id).map_err(LoadError::Engine)?;
        }
        match self.wait_for(id, |s| matches!(s, ModelState::Loaded | ModelState::Failed))? {
            ModelState::Loaded => {
                self.touch(id);
                Ok(LoadReport { unloaded: plan, took_ms: t0.elapsed().as_millis() as u64 })
            }
            _ => Err(LoadError::Broken(id.to_string())),
        }
    }

    pub fn unload(&mut self, id: &str) -> Result<(), LoadError> {
        self.backend.unload(id).map_err(LoadError::Engine)?;
        self.wait_for(id, |s| matches!(s, ModelState::Unloaded | ModelState::Failed)).map(|_| ())
    }
}

/// The real router, reached over HTTP on 127.0.0.1.
pub struct HttpRouter {
    pub port: u16,
    pub timeout: Duration,
    /// Folder the router runs in, to find model files given with a relative path.
    pub base_dir: PathBuf,
}

impl HttpRouter {
    fn post(&self, path: &str, id: &str) -> Result<(), String> {
        let body = serde_json::json!({ "model": id }).to_string();
        let r = http::request(self.port, "POST", path, Some(&body), self.timeout)?;
        if r.status == 200 {
            Ok(())
        } else {
            Err(format!("{path} {}: {}", r.status, r.body.chars().take(200).collect::<String>()))
        }
    }
}

/// Read the router's `GET /models` answer. Kept separate so it can be tested with saved answers.
pub fn parse_models(body: &str, base_dir: &std::path::Path) -> Result<Vec<ModelInfo>, String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| format!("bad JSON: {e}"))?;
    let data = v.get("data").and_then(|d| d.as_array()).ok_or("no data list")?;
    let mut out = Vec::new();
    for m in data {
        let Some(id) = m.get("id").and_then(|x| x.as_str()) else { continue };
        let st = m.get("status");
        let value = st.and_then(|s| s.get("value")).and_then(|x| x.as_str()).unwrap_or("");
        let failed = st.and_then(|s| s.get("failed")).and_then(|x| x.as_bool()).unwrap_or(false);
        let state = match value {
            "loaded" => ModelState::Loaded,
            "unloaded" | "sleeping" if failed => ModelState::Failed,
            "unloaded" | "sleeping" => ModelState::Unloaded,
            // "loading" and anything new we don't know yet: assume it is using memory (the safe guess).
            _ => ModelState::Loading,
        };
        // Size: the router's own measurement when it has one (GPU builds), else the file size on disk.
        let measured = m.pointer("/memory/min/devices").and_then(|d| d.as_array()).map(|devs| {
            devs.iter()
                .filter(|d| d.get("kind").and_then(|k| k.as_str()) == Some("device"))
                .map(|d| ["model", "context", "compute"].iter().map(|k| d.get(*k).and_then(|x| x.as_u64()).unwrap_or(0)).sum::<u64>())
                .sum::<u64>()
        }).filter(|b| *b > 0);
        let file = st.and_then(|s| s.get("args")).and_then(|a| a.as_array()).and_then(|a| {
            let i = a.iter().position(|x| x.as_str() == Some("--model"))?;
            a.get(i + 1)?.as_str().map(|p| base_dir.join(p))
        });
        let bytes = measured.or_else(|| file.and_then(|f| std::fs::metadata(f).ok()).map(|md| md.len()));
        out.push(ModelInfo { id: id.to_string(), state, size_mb: bytes.map(|b| b.div_ceil(1024 * 1024)) });
    }
    Ok(out)
}

impl Backend for HttpRouter {
    fn list(&mut self) -> Result<Vec<ModelInfo>, String> {
        let r = http::request(self.port, "GET", "/models", None, self.timeout)?;
        if r.status != 200 {
            return Err(format!("/models {}", r.status));
        }
        parse_models(&r.body, &self.base_dir)
    }
    fn load(&mut self, id: &str) -> Result<(), String> {
        self.post("/models/load", id)
    }
    fn unload(&mut self, id: &str) -> Result<(), String> {
        self.post("/models/unload", id)
    }
}
