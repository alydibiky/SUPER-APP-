//! Streaming answers: 10,000 random answers (Arabic, emoji, quotes, new lines, thinking text) are sent
//! as the server would, cut into random strips (even inside one Arabic letter), and put back together.
//! The text must come back exactly. Plus held-out seeds, the 2,500 sample, and the odd cases.

use std::io::Read;
use std::sync::atomic::AtomicBool;
use std::time::Instant;
use superapp_engine::rng::Rng;
use superapp_engine::stream::{read_answer, request_body, ChatError, Msg, Piece, SseReader};

fn below(r: &mut Rng, n: u64) -> u64 { r.next_u64() % n.max(1) }

const BITS: &[&str] = &["Hi", " there", "مرحبا", " يا علي", "!", "\n", "\n\n", "\"quoted\"", "\\", "😀", "👍🏽", " 100-ton", " ونش ", "٣٥", " كده", "{", "}", "data: fake", "[DONE] not really", "\r", "\t", "é", "ـــ", "\u{200F}", " ", ""];

/// One random answer: the pieces the model writes, and how they look on the wire.
fn wire(r: &mut Rng) -> (String, String, String, Vec<u8>) {
    let mut text = String::new();
    let mut thinking = String::new();
    let crlf = r.chance(30);
    let nl = if crlf { "\r\n" } else { "\n" };
    let mut out = String::new();
    if r.chance(30) { out.push_str(&format!(": keep-alive{nl}{nl}")); }
    out.push_str(&format!("data: {}{nl}{nl}", serde_json::json!({"choices":[{"index":0,"delta":{"role":"assistant","content":null}}]})));
    let n = below(r, 40);
    for _ in 0..n {
        let piece: String = (0..1 + below(r, 3)).map(|_| BITS[below(r, BITS.len() as u64) as usize]).collect();
        let think = r.chance(15);
        let delta = if think { serde_json::json!({"reasoning_content": piece}) } else { serde_json::json!({"content": piece}) };
        if think { thinking.push_str(&piece) } else { text.push_str(&piece) }
        let space = if r.chance(20) { "" } else { " " };
        out.push_str(&format!("data:{space}{}{nl}{nl}", serde_json::json!({"choices":[{"index":0,"finish_reason":null,"delta":delta}]})));
        if r.chance(5) { out.push_str(&format!(": ping{nl}{nl}")); }
    }
    let finish = ["stop", "length"][below(r, 2) as usize].to_string();
    out.push_str(&format!("data: {}{nl}{nl}", serde_json::json!({"choices":[{"index":0,"finish_reason":finish,"delta":{}}]})));
    out.push_str(&format!("data: [DONE]{nl}{nl}"));
    (text, thinking, finish, out.into_bytes())
}

/// Cut the bytes into random strips (1 byte up to 300), like a network does.
fn strips(r: &mut Rng, b: &[u8]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let cap = if r.chance(50) { 4 } else { 300 };
        let n = (1 + below(r, cap) as usize).min(b.len() - i);
        out.push(b[i..i + n].to_vec());
        i += n;
    }
    out
}

fn check(seed: u64) -> Result<(), String> {
    let mut r = Rng::new(seed);
    let (text, thinking, finish, bytes) = wire(&mut r);
    let mut rd = SseReader::default();
    let (mut got_t, mut got_k, mut got_f, mut done) = (String::new(), String::new(), String::new(), false);
    let mut take = |ps: Vec<Piece>| for p in ps { match p { Piece::Text(t) => got_t.push_str(&t), Piece::Thinking(t) => got_k.push_str(&t), Piece::Finish(f) => got_f = f, Piece::Done => done = true, Piece::ToolDelta { .. } => panic!("seed {seed}: no tools here"), Piece::Error(e) => panic!("seed {seed}: error {e}") } };
    for s in strips(&mut r, &bytes) { take(rd.feed(&s)); }
    take(rd.finish());
    if got_t != text { return Err(format!("seed {seed}: text {got_t:?} != {text:?}")); }
    if got_k != thinking { return Err(format!("seed {seed}: thinking differs")); }
    if got_f != finish || !done { return Err(format!("seed {seed}: finish {got_f} done {done}")); }
    Ok(())
}

fn run(from: u64, n: u64) -> Vec<String> {
    (from..from + n).filter_map(|s| check(s).err()).take(5).collect()
}

#[test]
fn ten_thousand_streams_come_back_exactly() { assert_eq!(run(1, 10_000), Vec::<String>::new()); }
#[test]
fn held_out_streams() { assert_eq!(run(7_000_001, 10_000), Vec::<String>::new()); }
#[test]
fn sample_2500() { assert_eq!(run(55_555, 2_500), Vec::<String>::new()); }

/// A body that gives bytes slowly, in given strips.
struct Strips(Vec<Vec<u8>>);
impl Read for Strips {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.0.is_empty() { return Ok(0); }
        let s = self.0.remove(0);
        buf[..s.len()].copy_from_slice(&s);
        Ok(s.len())
    }
}

#[test]
fn odd_cases() {
    let no = AtomicBool::new(false);
    // Arabic letter split across two reads
    let b = "data: {\"choices\":[{\"delta\":{\"content\":\"ع\"}}]}\n\ndata: [DONE]\n\n".as_bytes().to_vec();
    let cut = b.iter().position(|x| *x == 0xD8 || *x == 0xD9).unwrap() + 1;
    let a = read_answer(&mut Strips(vec![b[..cut].to_vec(), b[cut..].to_vec()]), &no, Instant::now(), &mut |_| {}).unwrap();
    assert_eq!((a.text.as_str(), a.finish.as_str(), a.pieces), ("ع", "cut_off", 1), "no finish_reason was sent, so it says cut_off honestly");
    // Connection closes with no blank line after the last event: still read.
    let a = read_answer(&mut Strips(vec![b"data: {\"choices\":[{\"delta\":{\"content\":\"x\"},\"finish_reason\":\"stop\"}]}".to_vec()]), &no, Instant::now(), &mut |_| {}).unwrap();
    assert_eq!((a.text.as_str(), a.finish.as_str()), ("x", "stop"));
    // An error inside the stream
    let e = read_answer(&mut Strips(vec![b"data: {\"error\":{\"message\":\"context too long\"}}\n\n".to_vec()]), &no, Instant::now(), &mut |_| {}).unwrap_err();
    assert_eq!(e, ChatError::InStream("context too long".into()));
    // Stop pressed: ends at once, says so
    let yes = AtomicBool::new(true);
    let a = read_answer(&mut Strips(vec![b"data: {\"choices\":[{\"delta\":{\"content\":\"x\"}}]}\n\n".to_vec()]), &yes, Instant::now(), &mut |_| {}).unwrap();
    assert_eq!((a.text.as_str(), a.finish.as_str()), ("", "stopped_by_you"));
    // Garbage line is reported, not silently skipped
    let e = read_answer(&mut Strips(vec![b"data: {not json\n\n".to_vec()]), &no, Instant::now(), &mut |_| {}).unwrap_err();
    assert!(matches!(e, ChatError::InStream(m) if m.starts_with("unreadable")));
    // Multi-line data joined with \n (SSE rule)
    let mut rd = SseReader::default();
    assert_eq!(rd.feed(b"data: {\"choices\":[{\"delta\":\ndata: {\"content\":\"y\"}}]}\n\n"), vec![Piece::Text("y".into())]);
}

#[test]
fn request_is_valid_json_with_arabic() {
    let body = request_body("brain", &[Msg { role: "user".into(), content: "عايز \"ونش\" 100 طن\n".into() }], Some(64));
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["messages"][0]["content"], "عايز \"ونش\" 100 طن\n");
    assert_eq!((v["stream"].as_bool(), v["max_tokens"].as_u64(), v["model"].as_str()), (Some(true), Some(64), Some("brain")));
}
