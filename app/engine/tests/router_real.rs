//! Router: reading real answers, and (when a real llama-server is available) real load / unload.
//! Real test needs SUPERAPP_REAL_LLAMA (path to llama-server) and SUPERAPP_REAL_MODELS (folder with
//! SmolLM2-135M-Instruct-Q4_K_M.gguf and SmolLM2-360M-Instruct-Q4_K_M.gguf). Without them it says SKIPPED.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use superapp_engine::backoff::RestartPolicy;
use superapp_engine::http::parse;
use superapp_engine::router::{parse_models, HttpRouter, LoadError, Manager, ModelState};
use superapp_engine::supervisor::{Config, Supervisor};
use superapp_engine::memory::PlanError;

#[test]
fn reads_a_real_models_answer() {
    // Shortened from llama-server's real answer (this session's build).
    let dir = std::env::temp_dir().join(format!("sa_parse_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.gguf"), vec![0u8; 3 * 1024 * 1024 + 1]).unwrap();
    let body = r#"{"data":[
      {"id":"a","status":{"value":"loaded","args":["llama-server","--model","a.gguf"]}},
      {"id":"broken-test","status":{"value":"unloaded","args":["x","--model","missing.gguf"],"exit_code":1,"failed":true}},
      {"id":"gpu","status":{"value":"unloaded","args":[]},"memory":{"status":"measured","min":{"n_ctx":4096,"devices":[
         {"kind":"device","name":"Vulkan0","model":1048576,"context":1048576,"compute":1},{"kind":"host","name":"Host","model":999999999}]}}},
      {"id":"new-state","status":{"value":"downloading"}},
      {"no_id":true}
    ]}"#;
    let m = parse_models(body, &dir).unwrap();
    assert_eq!(m.len(), 4);
    assert_eq!((m[0].state, m[0].size_mb), (ModelState::Loaded, Some(4)), "3 MB + 1 byte rounds up to 4");
    assert_eq!((m[1].state, m[1].size_mb), (ModelState::Failed, None), "missing file = unknown size, not 0");
    assert_eq!(m[2].size_mb, Some(3), "graphics memory only; host memory not counted");
    assert_eq!(m[3].state, ModelState::Loading, "unknown states count as using memory");
    assert!(parse_models("not json", &dir).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reads_http_answers() {
    let r = parse(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nokEXTRA").unwrap();
    assert_eq!((r.status, r.body.as_str()), (200, "ok"));
    let r = parse(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n2;x=y\r\nde\r\n0\r\n\r\n").unwrap();
    assert_eq!(r.body, "abcde");
    assert!(parse(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nshort").is_err(), "cut-off answer is an error");
    assert!(parse(b"garbage").is_err());
    let r = parse("HTTP/1.1 404 Not Found\r\ncontent-length: 4\r\n\r\nعر".as_bytes()).unwrap();
    assert_eq!((r.status, r.body.as_str()), (404, "عر"));
}

fn real() -> Option<(PathBuf, PathBuf)> {
    let s = std::env::var("SUPERAPP_REAL_LLAMA").ok()?;
    let m = std::env::var("SUPERAPP_REAL_MODELS").ok()?;
    Some((PathBuf::from(s), PathBuf::from(m)))
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

#[test]
fn real_router_load_swap_pin_and_broken() {
    let Some((server, src)) = real() else {
        println!("SKIPPED: set SUPERAPP_REAL_LLAMA and SUPERAPP_REAL_MODELS to run the real router test");
        return;
    };
    let dir = std::env::temp_dir().join(format!("sa_real_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for f in ["SmolLM2-135M-Instruct-Q4_K_M.gguf", "SmolLM2-360M-Instruct-Q4_K_M.gguf"] {
        std::fs::copy(src.join(f), dir.join(f)).unwrap();
    }
    let good = std::fs::read(dir.join("SmolLM2-135M-Instruct-Q4_K_M.gguf")).unwrap();
    std::fs::write(dir.join("broken-test.gguf"), &good[..5_000_000]).unwrap();

    let port = free_port();
    let cfg = Config {
        program: server.to_string_lossy().into(),
        args: ["--host", "127.0.0.1", "--port", &port.to_string(), "--models-dir", &dir.to_string_lossy(), "--models-max", "0", "--no-models-autoload"].iter().map(|s| s.to_string()).collect(),
        port,
        startup_timeout: Duration::from_secs(30),
        check_every: Duration::from_millis(200),
        fails_allowed: 3,
        policy: RestartPolicy::default(),
        log_path: None,
        cwd: None,
        fallbacks: Vec::new(),
    };
    let sup = Supervisor::new(cfg);
    let stop = sup.stop_switch();
    let mut sup = sup;
    let t = std::thread::spawn(move || sup.run_until_stopped());
    let up = Instant::now();
    while !superapp_engine::health::is_healthy(port, Duration::from_millis(300)) {
        assert!(up.elapsed() < Duration::from_secs(30), "router never became healthy");
        std::thread::sleep(Duration::from_millis(50));
    }

    // Budget of 300 MB: each model fits alone (101 MB, 259 MB) but not both.
    let mut m = Manager::new(HttpRouter { port, timeout: Duration::from_secs(10), base_dir: dir.clone() }, 300, 0);
    let small = "SmolLM2-135M-Instruct-Q4_K_M";
    let big = "SmolLM2-360M-Instruct-Q4_K_M";
    let r1 = m.ensure_loaded(small).unwrap();
    println!("load small: {} ms", r1.took_ms);
    assert!(r1.unloaded.is_empty());
    assert_eq!(m.ensure_loaded(small).unwrap().took_ms, 0, "already loaded = nothing to do");

    let r2 = m.ensure_loaded(big).unwrap();
    println!("swap small -> big: {} ms (unloaded {:?})", r2.took_ms, r2.unloaded);
    assert_eq!(r2.unloaded, vec![small.to_string()]);
    let list = superapp_engine::router::Backend::list(&mut m.backend).unwrap();
    let (used, ids) = Manager::<HttpRouter>::in_use(&list);
    assert_eq!(ids, vec![big.to_string()]);
    assert!(used <= 300, "{used} MB");

    // The loaded model really answers.
    let body = format!(r#"{{"model":"{big}","messages":[{{"role":"user","content":"Say hi"}}],"max_tokens":8}}"#);
    let a = superapp_engine::http::request(port, "POST", "/v1/chat/completions", Some(&body), Duration::from_secs(60)).unwrap();
    assert_eq!(a.status, 200, "{}", a.body);

    // Pinned big model: loading the small one must be an honest "no", and nothing changes.
    m.pinned.insert(big.to_string());
    match m.ensure_loaded(small) {
        Err(LoadError::WontFit(PlanError::PinnedInTheWay { .. })) => {}
        other => panic!("expected PinnedInTheWay, got {other:?}"),
    }
    m.pinned.clear();

    // A broken file: reported as broken, not as "ready". (It is smaller, so it fits next to "big".)
    match m.ensure_loaded("broken-test") {
        Err(LoadError::Broken(id)) => assert_eq!(id, "broken-test"),
        other => panic!("expected Broken, got {other:?}"),
    }
    match m.ensure_loaded("does-not-exist") {
        Err(LoadError::UnknownModel(_)) => {}
        other => panic!("{other:?}"),
    }
    m.unload(big).unwrap();

    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    t.join().unwrap();
    assert!(!superapp_engine::health::is_healthy(port, Duration::from_millis(300)), "router stopped with the app");
    std::fs::remove_dir_all(&dir).unwrap();
    let _ = Path::new("");
}

/// The engine that ships inside the app (Vulkan build), started exactly the way the app starts it:
/// no console window, router mode, output into a log. Needs SUPERAPP_APP_ENGINE; otherwise SKIPPED.
/// Added after the PX13 showed the engine closing ~3 s after every start in the app, while the same
/// engine started by hand in a console ran fine (and took ~21 s to start).
#[test]
fn shipped_engine_starts_like_in_the_app() {
    let Ok(server) = std::env::var("SUPERAPP_APP_ENGINE") else {
        println!("SKIPPED: set SUPERAPP_APP_ENGINE to the shipped llama-server to run this test");
        return;
    };
    let dir = std::env::temp_dir().join(format!("sa_ship_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("models")).unwrap();
    let log = dir.join("logs").join("engine.log");
    let port = free_port();
    let cfg = Config {
        program: server,
        args: ["--host", "127.0.0.1", "--port", &port.to_string(), "--models-dir", &dir.join("models").to_string_lossy(), "--models-max", "0", "--no-models-autoload"].iter().map(|s| s.to_string()).collect(),
        port,
        startup_timeout: Duration::from_secs(120),
        check_every: Duration::from_millis(500),
        fails_allowed: 3,
        policy: RestartPolicy { base_ms: 500, max_ms: 1_000, window_ms: 600_000, max_crashes: 2 },
        log_path: Some(log.clone()),
        cwd: None,
        fallbacks: Vec::new(),
    };
    let t0 = Instant::now();
    let mut sup = Supervisor::new(cfg);
    let stop = sup.stop_switch();
    let watcher = std::thread::spawn(move || {
        // Keep it running 15 s after it becomes healthy, to see that it also STAYS up.
        let mut healthy_at = None;
        while t0.elapsed() < Duration::from_secs(150) {
            if healthy_at.is_none() && superapp_engine::health::is_healthy(port, Duration::from_millis(300)) {
                healthy_at = Some(t0.elapsed());
            }
            if healthy_at.is_some_and(|h| t0.elapsed() > h + Duration::from_secs(15)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        stop.store(true, std::sync::atomic::Ordering::SeqCst);
        healthy_at
    });
    sup.run_until_stopped();
    let healthy_at = watcher.join().unwrap();
    let text = std::fs::read_to_string(&log).unwrap_or_else(|e| format!("(no log: {e})"));
    println!("---- events: {:?}\n---- healthy after: {healthy_at:?}\n---- engine.log:\n{text}\n---- end", sup.events);
    use superapp_engine::supervisor::Event;
    assert!(sup.events.contains(&Event::Healthy), "shipped engine never became healthy");
    assert!(!sup.events.iter().any(|e| matches!(e, Event::Exited(_))), "shipped engine closed by itself");
    let _ = std::fs::remove_dir_all(&dir);
}
