//! A stand-in for llama-server, used only by tests. It answers GET /health and can be told to
//! crash after some time (--die-after-ms), never be healthy (--never-healthy), or stop answering
//! while still running (--hang-after-ms), or close at once unless a setting is present
//! (--die-unless-env NAME) or unless it was started in the right folder (--die-unless-cwd-has FILE).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<u64>().ok());
    let port = get("--port").expect("--port") as u16;
    let die = get("--die-after-ms");
    let hang = get("--hang-after-ms");
    let never = args.iter().any(|a| a == "--never-healthy");
    let word = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    // Start-up ladder tests: close at once unless a setting is present / unless started in the right folder.
    if let Some(name) = word("--die-unless-env") {
        if std::env::var(&name).is_err() {
            eprintln!("fake_llama: error: {name} not set");
            std::process::exit(5);
        }
    }
    if let Some(file) = word("--die-unless-cwd-has") {
        if !std::path::Path::new(&file).exists() {
            eprintln!("fake_llama: error: started in the wrong folder");
            std::process::exit(6);
        }
    }
    if let Some(ms) = die {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(ms));
            eprintln!("fake_llama: error: pretend crash"); // like a real server's last words, for the log test
            std::process::exit(3);
        });
    }
    // --hang-after-ms counts from the FIRST answer, not from program start: on Windows a new program
    // can take longer than that to start (antivirus scan), and then it would "hang" before ever
    // answering, which tests a different case (never healthy). Found on the Windows build, fixed openly.
    let mut first_answer: Option<Instant> = None;
    let l = TcpListener::bind(("127.0.0.1", port)).expect("bind");
    for s in l.incoming() {
        let Ok(mut s) = s else { continue };
        if let (Some(ms), Some(t)) = (hang, first_answer) {
            if t.elapsed() >= Duration::from_millis(ms) {
                std::thread::sleep(Duration::from_secs(5)); // accept but never answer
                continue;
            }
        }
        let mut buf = [0u8; 512];
        let _ = s.read(&mut buf);
        let reply: &[u8] = if never { b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n" } else { b"HTTP/1.1 200 OK\r\nContent-Length: 15\r\n\r\n{\"status\":\"ok\"}" };
        let _ = s.write_all(reply);
        first_answer.get_or_insert_with(Instant::now);
    }
}
