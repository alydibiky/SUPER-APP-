//! Chat answers, word by word ("streaming"). llama-server sends the answer as Server-Sent Events:
//! lines like `data: {"choices":[{"delta":{"content":"Hi"}}]}`, then `data: [DONE]`.
//!
//! Like reading a fax that arrives in torn strips: a strip can end in the middle of a line, or even in
//! the middle of one Arabic letter (2 bytes). `SseReader` keeps the unfinished part until the rest
//! arrives, so the text put back together is exactly what the model wrote, letter for letter.

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// One thing read from the stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// More answer text.
    Text(String),
    /// The model's "thinking" text (reasoning models), kept apart from the answer.
    Thinking(String),
    /// Why it stopped: "stop" (finished), "length" (hit the limit), …
    Finish(String),
    /// The server reported an error inside the stream.
    Error(String),
    /// Part of a tool call (the model asks the app to use a tool). Parts with the same `index` are
    /// joined: the id and name usually come first, the arguments (JSON text) in strips.
    ToolDelta { index: usize, id: String, name: String, args: String },
    Done,
}

/// Turns raw bytes (in any size of strips) into pieces.
#[derive(Default)]
pub struct SseReader {
    buf: Vec<u8>,
    data: Vec<String>,
}

impl SseReader {
    /// Feed the next strip of bytes; get back every piece that is now complete.
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Piece> {
        self.buf.extend_from_slice(bytes);
        let mut out = Vec::new();
        // Lines end with \n (or \r\n). Only whole lines are read; a cut line waits for the rest.
        while let Some(nl) = self.buf.iter().position(|b| *b == b'\n') {
            let mut line: Vec<u8> = self.buf.drain(..=nl).collect();
            line.pop();
            if line.last() == Some(&b'\r') { line.pop(); }
            // A whole line is whole UTF-8 (the server sends valid UTF-8); a broken one is replaced, never dropped silently.
            let line = String::from_utf8_lossy(&line).into_owned();
            if line.is_empty() {
                // A blank line ends one event.
                if !self.data.is_empty() {
                    let joined = self.data.join("\n");
                    self.data.clear();
                    out.extend(event(&joined));
                }
            } else if let Some(rest) = line.strip_prefix("data:") {
                self.data.push(rest.strip_prefix(' ').unwrap_or(rest).to_string());
            }
            // Lines starting with ':' are keep-alive comments; "event:", "id:", "retry:" are not used.
        }
        out
    }

    /// The connection closed: a last event without its blank line still counts.
    pub fn finish(&mut self) -> Vec<Piece> {
        let mut out = Vec::new();
        if !self.buf.is_empty() {
            let rest = std::mem::take(&mut self.buf);
            out.extend(self.feed(&[rest.as_slice(), b"\n"].concat()));
        }
        if !self.data.is_empty() {
            let joined = self.data.join("\n");
            self.data.clear();
            out.extend(event(&joined));
        }
        out
    }
}

fn event(data: &str) -> Vec<Piece> {
    if data.trim() == "[DONE]" { return vec![Piece::Done]; }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(data) else { return vec![Piece::Error(format!("unreadable: {}", data.chars().take(120).collect::<String>()))] };
    if let Some(e) = v.get("error") {
        let msg = e.get("message").and_then(|m| m.as_str()).map(str::to_string).unwrap_or_else(|| e.to_string());
        return vec![Piece::Error(msg)];
    }
    let mut out = Vec::new();
    if let Some(c) = v.pointer("/choices/0") {
        if let Some(t) = c.pointer("/delta/reasoning_content").and_then(|x| x.as_str()) {
            if !t.is_empty() { out.push(Piece::Thinking(t.to_string())); }
        }
        if let Some(t) = c.pointer("/delta/content").and_then(|x| x.as_str()) {
            if !t.is_empty() { out.push(Piece::Text(t.to_string())); }
        }
        for tc in c.pointer("/delta/tool_calls").and_then(|x| x.as_array()).into_iter().flatten() {
            let st = |p: &str| tc.pointer(p).and_then(|x| x.as_str()).unwrap_or("").to_string();
            out.push(Piece::ToolDelta {
                index: tc.get("index").and_then(|x| x.as_u64()).unwrap_or(0) as usize,
                id: st("/id"),
                name: st("/function/name"),
                args: st("/function/arguments"),
            });
        }
        if let Some(f) = c.get("finish_reason").and_then(|x| x.as_str()) {
            out.push(Piece::Finish(f.to_string()));
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Msg {
    /// "system" | "user" | "assistant"
    pub role: String,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub text: String,
    pub thinking: String,
    /// "stop", "length", "stopped_by_you", or "cut_off" (the connection ended without saying why).
    pub finish: String,
    /// Question sent → first word arrived.
    pub first_ms: Option<u64>,
    pub total_ms: u64,
    pub pieces: u32,
    /// Tools the model asked for in this answer (joined from the stream's parts), in order.
    pub tool_calls: Vec<ToolCall>,
}

/// One tool the model asked for: `arguments` is the JSON text exactly as the model wrote it.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatError {
    /// Could not reach the engine, or it answered with an HTTP error.
    Engine(String),
    /// The engine said something went wrong while answering.
    InStream(String),
}

/// The request body for llama-server's OpenAI-style chat endpoint.
pub fn request_body(model: &str, messages: &[Msg], max_tokens: Option<u32>) -> String {
    let msgs: Vec<serde_json::Value> = messages.iter().map(|m| serde_json::json!({ "role": m.role, "content": m.content })).collect();
    let mut v = serde_json::json!({ "model": model, "messages": msgs, "stream": true });
    if let Some(n) = max_tokens { v["max_tokens"] = n.into(); }
    v.to_string()
}

/// Read pieces from `body` until done, cancelled or closed. `on_piece` sees each piece as it comes.
pub fn read_answer(body: &mut dyn Read, cancel: &AtomicBool, t0: Instant, on_piece: &mut dyn FnMut(&Piece)) -> Result<Answer, ChatError> {
    let mut r = SseReader::default();
    let mut a = Answer { text: String::new(), thinking: String::new(), finish: String::new(), first_ms: None, total_ms: 0, pieces: 0, tool_calls: vec![] };
    let mut buf = [0u8; 4096];
    let mut closed = false;
    'outer: loop {
        if cancel.load(Ordering::SeqCst) { a.finish = "stopped_by_you".into(); break; }
        let pieces = match body.read(&mut buf) {
            Ok(0) => { closed = true; r.finish() }
            Ok(n) => r.feed(&buf[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => { if a.text.is_empty() && a.thinking.is_empty() { return Err(ChatError::Engine(e.to_string())); } closed = true; r.finish() }
        };
        for p in pieces {
            match &p {
                Piece::Text(t) => { a.first_ms.get_or_insert(t0.elapsed().as_millis() as u64); a.text.push_str(t); a.pieces += 1; }
                Piece::Thinking(t) => { a.first_ms.get_or_insert(t0.elapsed().as_millis() as u64); a.thinking.push_str(t); a.pieces += 1; }
                Piece::Finish(f) => a.finish = f.clone(),
                Piece::Error(e) => { on_piece(&p); return Err(ChatError::InStream(e.clone())); }
                Piece::Done => { on_piece(&p); break 'outer; }
                Piece::ToolDelta { index, id, name, args } => {
                    a.first_ms.get_or_insert(t0.elapsed().as_millis() as u64);
                    while a.tool_calls.len() <= *index.min(&15) { a.tool_calls.push(ToolCall::default()); }
                    let c = &mut a.tool_calls[*index.min(&15)];
                    if !id.is_empty() { c.id = id.clone(); }
                    if !name.is_empty() { c.name.push_str(name); }
                    c.arguments.push_str(args);
                }
            }
            on_piece(&p);
        }
        if closed { break; }
    }
    if a.finish.is_empty() { a.finish = "cut_off".into(); }
    a.total_ms = t0.elapsed().as_millis() as u64;
    Ok(a)
}

/// Ask the engine (on 127.0.0.1:`port`) and stream the answer. Nothing leaves this computer.
pub fn chat(port: u16, model: &str, messages: &[Msg], max_tokens: Option<u32>, cancel: &AtomicBool, on_piece: &mut dyn FnMut(&Piece)) -> Result<Answer, ChatError> {
    post(port, request_body(model, messages, max_tokens), cancel, on_piece)
}

/// Send any request body (e.g. one with tools, `agent::request_body`) and stream the answer.
pub fn post(port: u16, body: String, cancel: &AtomicBool, on_piece: &mut dyn FnMut(&Piece)) -> Result<Answer, ChatError> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_recv_body(Some(Duration::from_secs(300))) // a big model may think a while before the first word
        .http_status_as_error(false)
        .build()
        .into();
    let t0 = Instant::now();
    let resp = agent
        .post(&format!("http://127.0.0.1:{port}/v1/chat/completions"))
        .header("Content-Type", "application/json")
        .send(body)
        .map_err(|e| ChatError::Engine(e.to_string()))?;
    let status = resp.status().as_u16();
    let mut body = resp.into_body().into_reader();
    if status != 200 {
        let mut s = String::new();
        let _ = body.take(2000).read_to_string(&mut s);
        let msg = serde_json::from_str::<serde_json::Value>(&s).ok().and_then(|v| v.pointer("/error/message").and_then(|m| m.as_str()).map(str::to_string)).unwrap_or(s);
        return Err(ChatError::Engine(format!("{status}: {msg}")));
    }
    read_answer(&mut body, cancel, t0, on_piece)
}
