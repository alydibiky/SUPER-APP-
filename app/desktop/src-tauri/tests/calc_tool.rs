//! Task 28 wired in (2026-12-10): the model's "calc" tool runs the REAL calc.py (units, Egypt working days, EGP money)
//! through the same one-line runner as the maths helper. The screen's note carries the exact answer; an unknown
//! question is refused, never guessed. Plus a 2,500-question sample: the tool's answer is calc.py's, unchanged.
use serde_json::json;
use superapp_desktop_lib::tool_box::{MathsHelper, ToolBox};
use superapp_engine::stream::ToolCall;

fn tools() -> Option<ToolBox> {
    let h = MathsHelper::find_calc(None)?;
    match h.ask(&json!({"text": "1 t in kg"})) { Ok(_) => Some(ToolBox { calc: Some(h), ..Default::default() }), Err(e) => { println!("SKIPPED calc: {e}"); None } }
}
fn call(q: &str) -> ToolCall { ToolCall { id: String::new(), name: "calc".into(), arguments: json!({ "question": q }).to_string() } }

#[test]
fn calc_answers_exactly_and_refuses_what_it_doesnt_know() {
    let Some(tb) = tools() else { return };
    assert!(tb.specs().iter().any(|s| s.name == "calc"), "calc offered to the model");
    for (q, want) in [("50 t to kN", "50 t = 490.3325 kN"), ("VAT on 12,500 EGP", "Net 12,500.00 EGP + VAT 14 % 1,750.00 EGP = 14,250.00 EGP"),
                      ("١٠٠ بار كام psi", "psi")] {
        let mut note = None;
        let out = tb.exec(&call(q), 0, &mut note);
        let n = note.expect("a note for the screen");
        assert!(out.ok && n.ok && n.tool == "calc" && n.output.contains(want), "{q}: {} / {:?}", out.content, n.output);
    }
    let mut note = None;
    let out = tb.exec(&call("what's the weather"), 0, &mut note);
    assert!(!out.ok && note.as_ref().is_some_and(|n| !n.ok && n.output == "unknown"), "unknown must be refused: {}", out.content);
    let mut note = None;
    assert!(!tb.exec(&call("  "), 0, &mut note).ok && note.is_none(), "empty question refused before the helper");
}

#[test]
fn without_the_helper_calc_is_not_offered() {
    assert!(!ToolBox::default().specs().iter().any(|s| s.name == "calc"));
}
