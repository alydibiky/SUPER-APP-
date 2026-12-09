//! JS3 (Ali's OK U1–U7, 2026-12-09): Jais-ASR writes Arabic voice notes. It runs only in its own patched engine
//! (`engine-jais/llama-server.exe`, built by the Windows workflow from the pinned fork + patch), so this file starts
//! that engine when an Arabic note needs it, and stops it when the Transcriber has nothing left to write (it uses
//! about 8 GB while running). 127.0.0.1 only; nothing is sent away.
//!
//! Jais is used only when all three are true: its engine is in the app, its model is downloaded (Ali pressed
//! Download, U4), and Ali did not choose "Always use Qwen3-ASR" (U6). Otherwise Qwen3-ASR writes every note, as before.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How long Jais's engine may take to load its 6.7 GB (first start, cold disk).
pub const START_WAIT: Duration = Duration::from_secs(240);
/// Stop Jais's engine after this long with nothing to write.
pub const IDLE_STOP: Duration = Duration::from_secs(120);

#[derive(Serialize, Deserialize, Default)]
struct Saved { #[serde(default)] always_qwen: bool }

/// What the Transcriber's settings line shows.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct JaisView { pub engine: bool, pub installed: bool, pub always_qwen: bool, pub running: bool }

pub struct JaisEngine {
    pub exe: Option<PathBuf>,
    pub models_dir: Option<PathBuf>,
    settings: Option<PathBuf>,
    always_qwen: Mutex<bool>,
    child: Mutex<Option<(Child, u16)>>,
    last_use: Mutex<Option<Instant>>,
}

/// `engine-jais/llama-server(.exe)` next to the app's program, or SUPERAPP_JAIS_ENGINE (tests).
pub fn find_exe(exe_dir: Option<&Path>) -> Option<PathBuf> {
    let name = if cfg!(windows) { "llama-server.exe" } else { "llama-server" };
    std::env::var_os("SUPERAPP_JAIS_ENGINE").map(PathBuf::from)
        .or_else(|| exe_dir.map(|d| d.join("engine-jais").join(name)))
        .filter(|p| p.is_file())
}

impl JaisEngine {
    pub fn new(exe: Option<PathBuf>, models_dir: Option<PathBuf>, settings: Option<PathBuf>) -> Self {
        let s: Saved = settings.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { exe, models_dir, settings, always_qwen: Mutex::new(s.always_qwen), child: Mutex::new(None), last_use: Mutex::new(None) }
    }

    pub fn installed(&self) -> bool {
        self.models_dir.as_ref().is_some_and(|d| superapp_engine::catalog::is_installed(&superapp_engine::speech::jais(), d))
    }

    /// U1/U4/U6: may Arabic notes go to Jais right now?
    pub fn usable(&self) -> bool { self.exe.is_some() && self.installed() && !*self.always_qwen.lock().unwrap_or_else(|e| e.into_inner()) }

    pub fn view(&self) -> JaisView {
        let running = self.child.lock().unwrap_or_else(|e| e.into_inner()).as_mut().is_some_and(|(c, _)| matches!(c.try_wait(), Ok(None)));
        JaisView { engine: self.exe.is_some(), installed: self.installed(), always_qwen: *self.always_qwen.lock().unwrap_or_else(|e| e.into_inner()), running }
    }

    /// U6: "Always use Qwen3-ASR". Turning it on also stops Jais's engine.
    pub fn set_always_qwen(&self, on: bool) {
        *self.always_qwen.lock().unwrap_or_else(|e| e.into_inner()) = on;
        if let Some(f) = &self.settings {
            let _ = crate::phone_app::write_atomic(f, &serde_json::to_vec_pretty(&Saved { always_qwen: on }).unwrap_or_default());
        }
        if on { self.stop(); }
    }

    /// The running engine's port, starting it if needed (waits until it answers /health). Err = a short code.
    pub fn port(&self) -> Result<u16, String> {
        if !self.usable() { return Err("not_usable".into()); }
        *self.last_use.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        let mut g = self.child.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((c, port)) = g.as_mut() {
            if matches!(c.try_wait(), Ok(None)) { return Ok(*port); }
        }
        let (exe, dir) = (self.exe.clone().ok_or("no_engine")?, self.models_dir.clone().ok_or("no_model")?);
        let port = std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map(|a| a.port()).map_err(|e| e.to_string())?;
        let mut cmd = Command::new(&exe);
        cmd.args(superapp_engine::speech::jais_args(&dir, port)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        if let Some(d) = exe.parent() { cmd.current_dir(d); }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no black window pops up
        }
        let mut child = cmd.spawn().map_err(|e| format!("start: {e}"))?;
        let t = Instant::now();
        while t.elapsed() < START_WAIT {
            if let Ok(Some(_)) = child.try_wait() { return Err("jais_stopped".into()); }
            if healthy(port) { *g = Some((child, port)); return Ok(port); }
            std::thread::sleep(Duration::from_millis(500));
        }
        let _ = child.kill();
        Err("jais_slow".into())
    }

    /// Called by the Transcriber's worker when it has nothing to write: stops Jais after IDLE_STOP.
    pub fn idle(&self) {
        let last = *self.last_use.lock().unwrap_or_else(|e| e.into_inner());
        if last.is_some_and(|t| t.elapsed() >= IDLE_STOP) { self.stop(); }
    }

    pub fn stop(&self) {
        if let Some((mut c, _)) = self.child.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        *self.last_use.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

impl Drop for JaisEngine {
    fn drop(&mut self) { self.stop(); }
}

/// GET /health answers 200 when the model is loaded.
fn healthy(port: u16) -> bool {
    use std::io::{Read, Write};
    let Ok(mut s) = std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(300)) else { return false };
    let _ = s.set_read_timeout(Some(Duration::from_millis(800)));
    if s.write_all(b"GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").is_err() { return false; }
    let mut buf = [0u8; 32];
    matches!(s.read(&mut buf), Ok(n) if n >= 12 && buf[..n].starts_with(b"HTTP/1.1 200"))
}

#[tauri::command]
pub fn jais_view(j: tauri::State<'_, std::sync::Arc<JaisEngine>>) -> JaisView { j.view() }

#[tauri::command]
pub fn jais_always_qwen(j: tauri::State<'_, std::sync::Arc<JaisEngine>>, on: bool) -> JaisView { j.set_always_qwen(on); j.view() }
