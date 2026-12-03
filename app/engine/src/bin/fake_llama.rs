//! A stand-in for llama-server, used only by tests. It answers GET /health and can be told to
//! crash after some time (--die-after-ms), never be healthy (--never-healthy), or stop answering
//! while still running (--hang-after-ms).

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
    if let Some(ms) = die {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(ms));
            std::process::exit(3);
        });
    }
    let start = Instant::now();
    let l = TcpListener::bind(("127.0.0.1", port)).expect("bind");
    for s in l.incoming() {
        let Ok(mut s) = s else { continue };
        if let Some(ms) = hang {
            if start.elapsed() >= Duration::from_millis(ms) {
                std::thread::sleep(Duration::from_secs(5)); // accept but never answer
                continue;
            }
        }
        let mut buf = [0u8; 512];
        let _ = s.read(&mut buf);
        let reply: &[u8] = if never { b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n" } else { b"HTTP/1.1 200 OK\r\nContent-Length: 15\r\n\r\n{\"status\":\"ok\"}" };
        let _ = s.write_all(reply);
    }
}
