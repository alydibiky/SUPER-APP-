//! Super App engine core.
//!
//! - `backoff`: when the AI server crashes, how long to wait before restarting, and when to give up.
//! - `memory`: which loaded models to unload so a new one fits in graphics memory.
//! - `probe`: which way of running the models (Vulkan, ROCm, split) is fastest and stable.
//! - `health`: asks the server "are you OK?" over HTTP.
//! - `http`: a tiny HTTP client for 127.0.0.1.
//! - `router`: loads and unloads models through llama-server's router mode, following `memory`'s plan.
//! - `supervisor`: starts the server, watches it, restarts it, and records what happened.
//! - `service`: the engine as a quiet Windows background task (per-user Scheduled Task): the exact XML, start and undo steps.
//! - `status`: turns what happened into the one line the app shows ("Engine ready").
//!
//! Ideas from llama-swap (MIT, LRU unloading with TTL) and Jan's tauri-plugin-llamacpp (Apache-2.0, process lifecycle).

pub mod agent;
pub mod audio;
pub mod backoff;
pub mod catalog;
pub mod choose;
pub mod download;
pub mod hardware;
pub mod health;
pub mod http;
pub mod jobs;
pub mod manager;
pub mod freesearch;
pub mod research;
pub mod webcache;
pub mod web;
pub mod websearch;
pub mod meaning;
pub mod memory;
pub mod probe;
pub mod rng;
pub mod router;
pub mod service;
pub mod skills;
pub mod speech;
pub mod status;
pub mod strength;
pub mod stream;
pub mod supervisor;
pub mod trust;
pub mod two_step;
pub mod crosscheck;
pub mod winjob;
