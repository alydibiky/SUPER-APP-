//! The router's manager in the chat, with a pretend engine on 127.0.0.1 that answers like llama-server:
//! a clear one-word job, an unclear answer, and a slow engine (code's guess must not wait on it).
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use superapp_desktop_lib::chat::ChatDesk;
use superapp_engine::choose::Job;

fn engine(reply: &'static str, delay: Duration) -> (u16, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(vec![]));
    let s2 = seen.clone();
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let s3 = s2.clone();
            std::thread::spawn(move || {
                let mut r = BufReader::new(c.try_clone().unwrap());
                let mut len = 0;
                loop {
                    let mut line = String::new();
                    if r.read_line(&mut line).unwrap_or(0) == 0 { break; }
                    if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") { len = v.trim().parse().unwrap(); }
                    if line == "\r\n" { break; }
                }
                let mut body = vec![0; len];
                r.read_exact(&mut body).unwrap();
                s3.lock().unwrap().push(String::from_utf8(body).unwrap());
                std::thread::sleep(delay);
                let chunk = serde_json::json!({"choices":[{"delta":{"content": reply},"finish_reason":"stop"}]});
                let sse = format!("data: {chunk}\n\ndata: [DONE]\n\n");
                let mut c = c;
                let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{sse}", sse.len());
            });
        }
    });
    (port, seen)
}

const Q: &str = "ممكن تشوفلي الموضوع ده"; // Arabic with no clear Egyptian or formal sign: code isn't sure

#[test]
fn manager_names_one_job() {
    let (port, seen) = engine("**EgyptianArabic**", Duration::ZERO);
    let got = ChatDesk::default().ask_manager(port, "brain", Q, &AtomicBool::new(false));
    assert_eq!(got, Some(Job::EgyptianArabic));
    let body = seen.lock().unwrap()[0].clone();
    assert!(body.contains("\"model\":\"brain\""), "{body}");
    assert!(body.contains(Q), "Ali's words as he typed them");
    assert!(body.contains("\"max_tokens\":24"), "{body}");
}

#[test]
fn unclear_answer_keeps_codes_guess() {
    let (port, _) = engine("General or Coding", Duration::ZERO);
    assert_eq!(ChatDesk::default().ask_manager(port, "brain", Q, &AtomicBool::new(false)), None);
}

#[test]
fn slow_manager_is_not_waited_for() {
    let (port, _) = engine("Coding", Duration::from_secs(8));
    let t = Instant::now();
    let got = ChatDesk::default().ask_manager(port, "brain", Q, &AtomicBool::new(false));
    let took = t.elapsed();
    assert_eq!(got, None);
    assert!(took < Duration::from_millis(superapp_engine::manager::WAIT_MS + 1_500), "waited {took:?}");
}

#[test]
fn no_engine_keeps_codes_guess() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    drop(l);
    assert_eq!(ChatDesk::default().ask_manager(port, "brain", Q, &AtomicBool::new(false)), None);
}
