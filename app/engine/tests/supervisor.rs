//! Real-process tests: the supervisor runs the fake server and must react correctly.

use superapp_engine::backoff::RestartPolicy;
use superapp_engine::supervisor::{Config, Event, Supervisor};
use std::time::Duration;

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn cfg(extra: &[&str], policy: RestartPolicy) -> Config {
    let port = free_port();
    let mut args = vec!["--port".to_string(), port.to_string()];
    args.extend(extra.iter().map(|s| s.to_string()));
    Config {
        program: env!("CARGO_BIN_EXE_fake_llama").into(),
        args,
        port,
        startup_timeout: Duration::from_millis(1_500),
        check_every: Duration::from_millis(50),
        fails_allowed: 3,
        policy,
        log_path: None,
    }
}

fn quick() -> RestartPolicy {
    RestartPolicy { base_ms: 20, max_ms: 80, window_ms: 60_000, max_crashes: 3 }
}

#[test]
fn healthy_server_stays_up() {
    let mut s = Supervisor::new(cfg(&[], quick()));
    s.run_for(Duration::from_millis(700));
    assert_eq!(s.events, vec![Event::Started, Event::Healthy, Event::Stopped], "{:?}", s.events);
}

#[test]
fn crashing_server_restarts_then_gives_up() {
    let mut s = Supervisor::new(cfg(&["--die-after-ms", "150"], quick()));
    s.run_for(Duration::from_secs(10));
    let exits = s.events.iter().filter(|e| matches!(e, Event::Exited(_))).count();
    let restarts: Vec<u64> = s.events.iter().filter_map(|e| if let Event::Restarting { after_ms } = e { Some(*after_ms) } else { None }).collect();
    assert_eq!(exits, 4, "{:?}", s.events);
    assert_eq!(restarts, vec![20, 40, 80], "waits double, capped at 80");
    assert_eq!(s.events.last(), Some(&Event::GaveUp));
}

#[test]
fn log_keeps_the_servers_last_words_and_exit_code() {
    let dir = std::env::temp_dir().join(format!("superapp_log_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("logs").join("engine.log"); // the folder does not exist yet: the supervisor makes it
    let mut c = cfg(&["--die-after-ms", "150"], quick());
    c.log_path = Some(path.clone());
    let mut s = Supervisor::new(c);
    s.run_for(Duration::from_secs(10));
    let log = std::fs::read_to_string(&path).expect("log written");
    assert_eq!(log.matches("=== start").count(), 4, "one header per start:\n{log}");
    assert_eq!(log.matches("fake_llama: error: pretend crash").count(), 4, "server's own words kept:\n{log}");
    assert_eq!(log.matches("code Some(3)").count(), 4, "exit code kept:\n{log}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn log_is_rotated_when_too_big() {
    let dir = std::env::temp_dir().join(format!("superapp_log_rot_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("engine.log");
    std::fs::write(&path, vec![b'x'; (superapp_engine::supervisor::LOG_MAX_BYTES + 1) as usize]).unwrap();
    let mut c = cfg(&[], quick());
    c.log_path = Some(path.clone());
    Supervisor::new(c).run_for(Duration::from_millis(400));
    assert!(std::fs::metadata(&path).unwrap().len() < 10_000, "new log starts small");
    assert!(dir.join("engine.old.log").exists(), "old log kept once");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn never_healthy_counts_as_a_crash() {
    let mut c = cfg(&["--never-healthy"], quick());
    c.startup_timeout = Duration::from_millis(300);
    let mut s = Supervisor::new(c);
    s.run_for(Duration::from_secs(10));
    assert!(s.events.iter().filter(|e| **e == Event::NeverHealthy).count() == 4, "{:?}", s.events);
    assert_eq!(s.events.last(), Some(&Event::GaveUp));
}

#[test]
fn hung_server_is_killed_and_restarted() {
    let mut s = Supervisor::new(cfg(&["--hang-after-ms", "200"], quick()));
    s.run_for(Duration::from_secs(10));
    assert!(s.events.contains(&Event::StoppedAnswering), "{:?}", s.events);
    assert!(s.events.contains(&Event::Restarting { after_ms: 20 }), "{:?}", s.events);
}

#[test]
fn missing_program_gives_up_cleanly() {
    let mut c = cfg(&[], quick());
    c.program = "/nonexistent/llama-server".into();
    let mut s = Supervisor::new(c);
    s.run_for(Duration::from_secs(5));
    assert_eq!(s.events.last(), Some(&Event::GaveUp), "{:?}", s.events);
}

#[test]
fn hook_sees_every_event_live() {
    use std::sync::{Arc, Mutex};
    let seen = Arc::new(Mutex::new(Vec::new()));
    let s2 = seen.clone();
    let mut s = Supervisor::new(cfg(&[], quick())).with_hook(Box::new(move |e| s2.lock().unwrap().push(e.clone())));
    s.run_for(Duration::from_millis(500));
    assert_eq!(*seen.lock().unwrap(), s.events);
}

#[test]
fn stop_switch_ends_quickly_even_during_a_long_wait() {
    use std::sync::atomic::Ordering;
    use std::time::Instant;
    // A crashing server with a 30 s wait between restarts: stop must still end it fast.
    let slow = RestartPolicy { base_ms: 30_000, max_ms: 30_000, window_ms: 60_000, max_crashes: 5 };
    let mut s = Supervisor::new(cfg(&["--die-after-ms", "100"], slow));
    let stop = s.stop_switch();
    let t = std::thread::spawn(move || {
        s.run_until_stopped();
        s.events
    });
    std::thread::sleep(Duration::from_millis(600));
    let asked = Instant::now();
    stop.store(true, Ordering::SeqCst);
    let events = t.join().unwrap();
    assert!(asked.elapsed() < Duration::from_millis(500), "took {:?}", asked.elapsed());
    assert!(events.contains(&Event::Restarting { after_ms: 30_000 }), "{events:?}");
}

#[test]
fn stop_switch_stops_a_healthy_server() {
    use std::sync::atomic::Ordering;
    let mut s = Supervisor::new(cfg(&[], quick()));
    let stop = s.stop_switch();
    let t = std::thread::spawn(move || {
        s.run_until_stopped();
        s.events
    });
    std::thread::sleep(Duration::from_millis(400));
    stop.store(true, Ordering::SeqCst);
    let events = t.join().unwrap();
    assert_eq!(events, vec![Event::Started, Event::Healthy, Event::Stopped]);
}

/// Windows only: closing the job (what happens when the app dies, even in Task Manager)
/// must close the server with it, so its memory always comes back.
#[cfg(windows)]
#[test]
fn windows_job_closes_the_server_with_the_app() {
    use superapp_engine::winjob::KillOnClose;
    let port = free_port();
    let job = KillOnClose::new().expect("job object");
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_fake_llama")).args(["--port", &port.to_string()]).spawn().unwrap();
    assert!(job.add(&child), "Windows refused to add the server to the job");
    std::thread::sleep(Duration::from_millis(300));
    assert!(child.try_wait().unwrap().is_none(), "server should be running");
    drop(job); // the app's last handle goes away
    std::thread::sleep(Duration::from_millis(500));
    assert!(child.try_wait().unwrap().is_some(), "server still running after the job closed");
}
