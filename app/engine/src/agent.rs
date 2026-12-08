//! Tools, the way Claude uses them (Ali's AI1 + X-AI / M-AI, 2026-12-05): the model answers, and when
//! it needs a tool it asks for it (a "tool call"); the app runs the tool and gives the result back; the
//! model reads it and goes on, until it writes its final answer.
//!
//! Two ways a model can ask, both understood:
//! - the engine's own tool calls (llama-server's OpenAI-style `tool_calls`, streamed in parts);
//! - text like `<tool_call>{"name": "maths", "arguments": {…}}</tool_call>` (models whose chat
//!   format the engine can't read for tools). That text is hidden from the screen as it streams.
//!
//! Code's part (the checks): only tools on the list run; arguments must be JSON (if not, the model is
//! told and can fix it); the same call twice gets the earlier result back instead of running again;
//! at most `MAX_ROUNDS` rounds, the last one without tools so the model must answer.

use crate::stream::{Answer, ChatError, Piece, ToolCall};
use serde_json::{json, Value};

pub const MAX_ROUNDS: usize = 6;

/// One tool the model may use: its name, when to use it, and its arguments (a JSON Schema).
#[derive(Clone, Debug)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

/// What a tool gave back: the text the model reads (JSON) and whether it worked.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolOut {
    pub content: String,
    pub ok: bool,
}

impl ToolOut {
    pub fn ok(v: Value) -> Self { Self { content: v.to_string(), ok: true } }
    pub fn err(why: &str) -> Self { Self { content: json!({ "error": why }).to_string(), ok: false } }
}

/// What the screen hears while the loop runs.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Text(String),
    Thinking(String),
    /// The model asked for a tool (before it runs).
    Call(ToolCall),
    /// The tool ran (or was refused by code).
    Result(ToolCall, ToolOut),
}

/// How the loop ended.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopEnd {
    /// Everything the screen showed, all rounds joined (tool-call text left out).
    pub text: String,
    pub finish: String,
    pub first_ms: Option<u64>,
    pub total_ms: u64,
    pub rounds: usize,
    pub calls: Vec<(ToolCall, ToolOut)>,
}

/// The request body with tools (OpenAI style, as llama-server reads it).
pub fn request_body(model: &str, messages: &[Value], tools: &[ToolSpec], max_tokens: Option<u32>) -> String {
    let mut v = json!({ "model": model, "messages": messages, "stream": true });
    if !tools.is_empty() {
        v["tools"] = tools.iter().map(|t| json!({ "type": "function", "function": { "name": t.name, "description": t.description, "parameters": t.parameters } })).collect();
    }
    if let Some(n) = max_tokens { v["max_tokens"] = n.into(); }
    v.to_string()
}

pub fn msg(role: &str, content: &str) -> Value { json!({ "role": role, "content": content }) }

const OPEN: &str = "<tool_call>";
const CLOSE: &str = "</tool_call>";

/// Tool calls written as text: `<tool_call>{"name": …, "arguments": {…}}</tool_call>`. Returns the
/// text without them, and the calls. An unclosed tag at the end counts as a call if its JSON is whole.
pub fn text_calls(text: &str) -> (String, Vec<ToolCall>) {
    let mut out = String::new();
    let mut calls = vec![];
    let mut rest = text;
    while let Some(i) = rest.find(OPEN) {
        out.push_str(&rest[..i]);
        let after = &rest[i + OPEN.len()..];
        let (inner, next) = match after.find(CLOSE) { Some(j) => (&after[..j], &after[j + CLOSE.len()..]), None => (after, "") };
        if let Some(v) = crate::research::first_json(inner) {
            let name = v.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
            let args = match v.get("arguments").or_else(|| v.get("parameters")) {
                Some(Value::String(s)) => s.clone(),
                Some(a) => a.to_string(),
                None => "{}".into(),
            };
            calls.push(ToolCall { id: String::new(), name, arguments: args });
        }
        rest = next;
    }
    out.push_str(rest);
    (out, calls)
}

/// Hides `<tool_call>…</tool_call>` from text that arrives in strips (a tag can be cut anywhere).
#[derive(Default)]
pub struct TagFilter { held: String, inside: bool }

impl TagFilter {
    /// The next strip in; the part that is safe to show now comes out.
    pub fn feed(&mut self, strip: &str) -> String {
        self.held.push_str(strip);
        let mut show = String::new();
        loop {
            if self.inside {
                match self.held.find(CLOSE) {
                    Some(j) => { self.held.drain(..j + CLOSE.len()); self.inside = false; }
                    None => { let keep = self.held.len().saturating_sub(CLOSE.len()); let cut = floor(&self.held, keep); self.held.drain(..cut); return show; }
                }
            } else {
                match self.held.find(OPEN) {
                    Some(i) => { show.push_str(&self.held[..i]); self.held.drain(..i + OPEN.len()); self.inside = true; }
                    None => {
                        // keep back only a tail that could be the start of "<tool_call>"
                        let keep = (1..OPEN.len()).rev().find(|&k| self.held.ends_with(&OPEN[..k])).unwrap_or(0);
                        let cut = self.held.len() - keep;
                        show.push_str(&self.held[..cut]);
                        self.held.drain(..cut);
                        return show;
                    }
                }
            }
        }
    }
    /// The answer ended: a held tail that never became a tag is shown.
    pub fn finish(&mut self) -> String { if self.inside { self.held.clear(); String::new() } else { std::mem::take(&mut self.held) } }
}

fn floor(s: &str, mut i: usize) -> usize { while i > 0 && !s.is_char_boundary(i) { i -= 1; } i }

/// Asks the engine once: the request body in, each piece out as it streams, the whole answer back.
pub type SendFn<'a> = dyn FnMut(String, &mut dyn FnMut(&Piece)) -> Result<Answer, ChatError> + 'a;

/// Run the loop. `send(body, on_piece)` asks the engine (a pretend one in tests); `exec` runs one tool.
#[allow(clippy::too_many_arguments)]
pub fn run(
    send: &mut SendFn,
    model: &str,
    mut messages: Vec<Value>,
    tools: &[ToolSpec],
    max_tokens: Option<u32>,
    exec: &mut dyn FnMut(&ToolCall) -> ToolOut,
    on: &mut dyn FnMut(Step),
) -> Result<LoopEnd, ChatError> {
    let t0 = std::time::Instant::now();
    let mut end = LoopEnd { text: String::new(), finish: String::new(), first_ms: None, total_ms: 0, rounds: 0, calls: vec![] };
    let mut seen: Vec<(String, String, ToolOut)> = vec![];
    for round in 0..MAX_ROUNDS {
        end.rounds = round + 1;
        let last = round + 1 == MAX_ROUNDS;
        let body = request_body(model, &messages, if last { &[] } else { tools }, max_tokens);
        let mut filter = TagFilter::default();
        let mut shown = String::new();
        let a = send(body, &mut |p| match p {
            Piece::Text(t) => { let s = filter.feed(t); if !s.is_empty() { shown.push_str(&s); on(Step::Text(s)); } }
            Piece::Thinking(t) => on(Step::Thinking(t.clone())),
            _ => {}
        })?;
        let tail = filter.finish();
        if !tail.is_empty() { shown.push_str(&tail); on(Step::Text(tail)); }
        if round == 0 { end.first_ms = a.first_ms; }
        end.text.push_str(&shown);
        end.finish = a.finish.clone();
        let mut calls: Vec<ToolCall> = a.tool_calls.into_iter().filter(|c| !c.name.trim().is_empty()).collect();
        if calls.is_empty() { calls = text_calls(&a.text).1.into_iter().filter(|c| !c.name.trim().is_empty()).collect(); }
        if calls.is_empty() || a.finish == "stopped_by_you" || last { break; }
        for (i, c) in calls.iter_mut().enumerate() {
            if c.id.is_empty() { c.id = format!("call_{round}_{i}"); }
            c.name = c.name.trim().to_string();
            if c.arguments.trim().is_empty() { c.arguments = "{}".into(); }
        }
        messages.push(json!({ "role": "assistant", "content": shown, "tool_calls": calls.iter().map(|c| json!({ "id": c.id, "type": "function", "function": { "name": c.name, "arguments": c.arguments } })).collect::<Vec<_>>() }));
        for c in &calls {
            on(Step::Call(c.clone()));
            let out = if !tools.iter().any(|t| t.name == c.name) {
                ToolOut::err(&format!("unknown tool \"{}\"; the tools are: {}", c.name, tools.iter().map(|t| t.name.as_str()).collect::<Vec<_>>().join(", ")))
            } else if serde_json::from_str::<Value>(&c.arguments).map(|v| !v.is_object()).unwrap_or(true) {
                ToolOut::err("the arguments must be one JSON object; fix them and call again")
            } else if let Some((_, _, o)) = seen.iter().find(|(n, a, _)| *n == c.name && same_json(a, &c.arguments)) {
                ToolOut { content: format!("{{\"note\":\"this exact call was already made; its result was\",\"result\":{}}}", o.content), ok: o.ok }
            } else {
                let o = exec(c);
                seen.push((c.name.clone(), c.arguments.clone(), o.clone()));
                o
            };
            on(Step::Result(c.clone(), out.clone()));
            messages.push(json!({ "role": "tool", "tool_call_id": c.id, "name": c.name, "content": out.content }));
            end.calls.push((c.clone(), out));
        }
    }
    end.total_ms = t0.elapsed().as_millis() as u64;
    Ok(end)
}

fn same_json(a: &str, b: &str) -> bool {
    match (serde_json::from_str::<Value>(a), serde_json::from_str::<Value>(b)) { (Ok(x), Ok(y)) => x == y, _ => a == b }
}
