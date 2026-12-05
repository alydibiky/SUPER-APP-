//! The app's engine host with a real (fake) server process.

use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};
use superapp_desktop_lib::host::{find_server, status_from, EngineHost, DEFAULT_BUDGET_MB};
use superapp_engine::backoff::RestartPolicy;
use superapp_engine::supervisor::Event;

/// Build the stand-in server from the engine crate once, and return its path.
fn fake() -> PathBuf {
    let engine = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    let ok = Command::new(env!("CARGO"))
        .args(["build", "-q", "--bin", "fake_llama", "--manifest-path"])
        .arg(engine.join("Cargo.toml"))
        .status()
        .unwrap();
    assert!(ok.success());
    let p = engine.join("target/debug").join(if cfg!(windows) {
        "fake_llama.exe"
    } else {
        "fake_llama"
    });
    assert!(p.is_file(), "{p:?}");
    p
}

fn wait_for(host: &EngineHost, want: &str, limit: Duration) -> bool {
    let end = Instant::now() + limit;
    while Instant::now() < end {
        if host.status().state == want {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn starts_quietly_and_says_ready() {
    let host = EngineHost::new(Some(fake()), vec![], DEFAULT_BUDGET_MB);
    assert_eq!(host.status().state, "starting");
    host.start();
    assert!(
        wait_for(&host, "ready", Duration::from_secs(5)),
        "{:?}",
        host.status()
    );
    let s = host.status();
    assert_eq!((s.restarts, s.used_mb, s.budget_mb), (0, 0, 96 * 1024));
    assert_eq!(
        s.events.iter().map(|e| e.kind).collect::<Vec<_>>(),
        vec!["started", "healthy"]
    );
    host.shutdown();
    assert_eq!(host.status().state, "stopped");
}

#[test]
fn crash_shows_restarting_then_ready_again() {
    // 1.5 s, not 0.3 s: on Windows a new program needs ~0.33 s just to start, so with 0.3 s the
    // stand-in died before it was ever ready (Windows build, fixed openly in the test).
    let mut host = EngineHost::new(
        Some(fake()),
        vec!["--die-after-ms".into(), "1500".into()],
        DEFAULT_BUDGET_MB,
    );
    host.policy = RestartPolicy {
        base_ms: 400,
        max_ms: 400,
        window_ms: 60_000,
        max_crashes: 50,
    };
    host.check_every = Duration::from_millis(25);
    host.start();
    assert!(
        wait_for(&host, "restarting", Duration::from_secs(10)),
        "{:?}",
        host.status()
    );
    assert!(
        wait_for(&host, "ready", Duration::from_secs(10)),
        "{:?}",
        host.status()
    );
    assert!(host.status().restarts >= 1);
    host.shutdown();
}

#[test]
fn gives_up_then_try_again_starts_fresh() {
    let mut host = EngineHost::new(
        Some(fake()),
        vec!["--die-after-ms".into(), "50".into()],
        DEFAULT_BUDGET_MB,
    );
    host.policy = RestartPolicy {
        base_ms: 10,
        max_ms: 20,
        window_ms: 60_000,
        max_crashes: 2,
    };
    host.check_every = Duration::from_millis(25);
    host.start();
    assert!(
        wait_for(&host, "gave_up", Duration::from_secs(5)),
        "{:?}",
        host.status()
    );
    let before = host.status().events.len();
    host.try_again();
    // Fresh start: the old "gave up" stays in the history but no longer decides the state.
    let s = host.status();
    assert_ne!(s.state, "gave_up", "{s:?}");
    assert_eq!(s.restarts, 0, "restarts count the current run only");
    assert_eq!(s.events.len(), before, "history kept");
    assert!(
        wait_for(&host, "gave_up", Duration::from_secs(5)),
        "the new run follows the same rules"
    );
    host.shutdown();
}

#[test]
fn no_server_says_not_installed_and_starts_nothing() {
    let host = EngineHost::new(None, vec![], DEFAULT_BUDGET_MB);
    host.start();
    let s = host.status();
    assert_eq!(s.state, "not_installed");
    assert_eq!(s.events[0].kind, "notInstalled");
}

#[test]
fn finds_the_server_in_the_right_order() {
    let dir = std::env::temp_dir().join(format!("sa_find_{}", std::process::id()));
    let name = if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    };
    let data = dir.join("data");
    let exe = dir.join("exe");
    std::fs::create_dir_all(data.join("engine")).unwrap();
    std::fs::create_dir_all(exe.join("engine")).unwrap();
    std::fs::write(exe.join("engine").join(name), b"x").unwrap();
    assert_eq!(
        find_server(None, Some(&data), Some(&exe)),
        Some(exe.join("engine").join(name))
    );
    std::fs::write(data.join("engine").join(name), b"x").unwrap();
    assert_eq!(
        find_server(None, Some(&data), Some(&exe)),
        Some(data.join("engine").join(name)),
        "data folder wins"
    );
    assert_eq!(
        find_server(Some("   ".into()), None, None),
        None,
        "blank setting is ignored"
    );
    assert_eq!(
        find_server(Some("/no/such/file".into()), None, None),
        None,
        "missing file is not 'installed'"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn status_rules_match_the_shared_engine_rules() {
    let ev = vec![
        (0, Event::Started),
        (10, Event::Exited(Some(1))),
        (10, Event::Restarting { after_ms: 4000 }),
    ];
    let s = status_from(true, &ev, 0, DEFAULT_BUDGET_MB);
    assert_eq!((s.state, s.after_ms, s.restarts), ("restarting", 4000, 1));
    let long: Vec<(u64, Event)> = (0..500).map(|i| (i, Event::Started)).collect();
    assert_eq!(
        status_from(true, &long, 0, 1).events.len(),
        200,
        "list stays short"
    );
    let after_try_again = vec![
        (0, Event::Started),
        (5, Event::GaveUp),
        (9, Event::Started),
        (12, Event::Healthy),
    ];
    assert_eq!(status_from(true, &after_try_again, 2, 1).state, "ready");
    assert_eq!(
        status_from(true, &after_try_again, 0, 1).state,
        "gave_up",
        "without the run start it would be stuck"
    );
    assert_eq!(
        status_from(true, &after_try_again, 99, 1).state,
        "starting",
        "a bad index can't crash the app"
    );
}

/// Real llama-server in router mode (skipped with a clear message when not available, see the engine's router_real.rs).
#[test]
fn real_router_through_the_app_host() {
    let (Ok(server), Ok(src)) = (
        std::env::var("SUPERAPP_REAL_LLAMA"),
        std::env::var("SUPERAPP_REAL_MODELS"),
    ) else {
        println!("SKIPPED: set SUPERAPP_REAL_LLAMA and SUPERAPP_REAL_MODELS");
        return;
    };
    let dir = std::env::temp_dir().join(format!("sa_host_real_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for f in [
        "SmolLM2-135M-Instruct-Q4_K_M.gguf",
        "SmolLM2-360M-Instruct-Q4_K_M.gguf",
    ] {
        std::fs::copy(PathBuf::from(&src).join(f), dir.join(f)).unwrap();
    }
    let mut host = EngineHost::new(Some(PathBuf::from(server)), vec![], 300);
    host.reserve_mb = 0;
    host.models_dir = Some(dir.clone());
    host.check_every = Duration::from_millis(200);
    host.start();
    assert!(
        wait_for(&host, "ready", Duration::from_secs(30)),
        "{:?}",
        host.status()
    );
    assert_eq!(host.status().used_mb, 0);
    assert_eq!(host.models().len(), 2);

    let r = host.load("SmolLM2-135M-Instruct-Q4_K_M");
    assert!(r.ok, "{r:?}");
    let s = host.status();
    assert_eq!(
        (s.used_mb, s.models.clone()),
        (101, vec!["SmolLM2-135M-Instruct-Q4_K_M".to_string()])
    );

    let r = host.load("SmolLM2-360M-Instruct-Q4_K_M");
    assert!(
        r.ok && r.unloaded == vec!["SmolLM2-135M-Instruct-Q4_K_M".to_string()],
        "{r:?}"
    );
    println!("swap through the app host: {} ms", r.took_ms);
    assert_eq!(host.status().used_mb, 259);

    let r = host.load("nope");
    assert_eq!(r.error, "unknown");
    let port = host.port().unwrap();
    host.shutdown();
    std::thread::sleep(Duration::from_millis(500));
    // Works on Windows and Linux: the engine no longer answers on its port after the app stops it.
    assert!(
        !superapp_engine::health::is_healthy(port, Duration::from_millis(300)),
        "engine still answering after shutdown"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn not_running_load_is_an_honest_no() {
    let host = EngineHost::new(None, vec![], DEFAULT_BUDGET_MB);
    assert_eq!(host.load("x").error, "not_running");
    assert!(host.models().is_empty());
}

#[test]
fn ladder_uses_the_cpu_engine_only_when_shipped() {
    use superapp_desktop_lib::host::ladder_for;
    let root = std::env::temp_dir().join(format!("sa_ladder_host_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let name = if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    };
    std::fs::create_dir_all(root.join("engine")).unwrap();
    let main = root.join("engine").join(name);
    std::fs::write(&main, b"x").unwrap();
    let (cwd, rungs) = ladder_for(&main);
    assert_eq!(
        cwd,
        Some(root.join("engine")),
        "starts in the engine's own folder"
    );
    assert_eq!(rungs.len(), 1, "no CPU build shipped: only the no-job rung");
    assert!(!rungs[0].use_job && rungs[0].program.is_none());
    std::fs::create_dir_all(root.join("engine-cpu")).unwrap();
    std::fs::write(root.join("engine-cpu").join(name), b"x").unwrap();
    let (_, rungs) = ladder_for(&main);
    assert_eq!(rungs.len(), 2);
    assert_eq!(
        rungs[1].program.as_deref(),
        Some(
            root.join("engine-cpu")
                .join(name)
                .to_string_lossy()
                .as_ref()
        )
    );
    let _ = std::fs::remove_dir_all(&root);
}
