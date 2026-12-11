//! Handwriting → typed text (PDF app, combined page U7). The app draws Ali's ink strokes as a black-on-white
//! picture; the vision model already on the laptop (the "Photos" job) reads it. The model decides the fuzzy part
//! (what the letters are, or that it is a drawing, not writing); code checks the answer's shape before it is shown:
//! no fences or quotes, no "The text says", one short note, and NOTHING when the model says it is not writing.
//! Nothing leaves the laptop: the picture goes to the engine on 127.0.0.1 only.

/// What the model is asked. Short, with the two ways out (not writing / can't read) spelled out.
pub const ASK: &str = "This picture is a handwritten note (Arabic or English) from a PDF margin. \
Write exactly the words it says, nothing else: no quotes, no explanation, keep the language. \
If it is a drawing (a circle, arrow, line, tick or mark) and not words, answer only: NOT_WRITING. \
If you cannot read it, answer only: CANT_READ.";

/// The longest note kept (characters). A margin note is a line or two; more means the model is explaining.
pub const MAX_CHARS: usize = 280;

/// The request body: the picture as a data URL, plus the question. Streams like every chat call.
pub fn body(model: &str, png_b64: &str) -> String {
    serde_json::json!({
        "model": model, "stream": true, "max_tokens": 160, "temperature": 0.1,
        "messages": [{ "role": "user", "content": [
            { "type": "image_url", "image_url": { "url": format!("data:image/png;base64,{png_b64}") } },
            { "type": "text", "text": ASK },
        ]}],
    }).to_string()
}

/// The model's answer → the typed note. Err("not_writing") / Err("cant_read") when it says so or the answer
/// is not a short note (then the drawing simply stays a drawing; nothing invented is shown).
pub fn clean(answer: &str) -> Result<String, &'static str> {
    let mut s = answer.trim().to_string();
    // a thinking model may put its thinking first
    if let Some(i) = s.rfind("</think>") { s = s[i + 8..].trim().to_string(); }
    for fence in ["```text", "```plaintext", "```"] { s = s.replace(fence, ""); }
    let up = s.to_uppercase();
    if up.contains("NOT_WRITING") || up.contains("NOT WRITING") { return Err("not_writing"); }
    if up.contains("CANT_READ") || up.contains("CAN'T READ") || up.contains("CANNOT READ") { return Err("cant_read"); }
    // "The text says: …" / "Text: …" → just the words
    for lead in ["the handwritten text says:", "the text says:", "the note says:", "it says:", "text:", "transcription:"] {
        if s.to_lowercase().starts_with(lead) { s = s[lead.len()..].to_string(); break; }
    }
    let lines: Vec<String> = s.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect();
    let mut s = lines.join("\n");
    for (a, b) in [('"', '"'), ('“', '”'), ('«', '»'), ('\'', '\'')] {
        if s.chars().count() > 2 && s.starts_with(a) && s.ends_with(b) { s = s[a.len_utf8()..s.len() - b.len_utf8()].trim().to_string(); }
    }
    if s.is_empty() || !s.chars().any(char::is_alphanumeric) { return Err("cant_read"); }
    if s.chars().count() > MAX_CHARS || lines.len() > 6 { return Err("cant_read"); }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn answers_become_notes() {
        assert_eq!(clean("Check the wind on site before the 7 am lift").unwrap(), "Check the wind on site before the 7 am lift");
        assert_eq!(clean("\"Check pads\"").unwrap(), "Check pads");
        assert_eq!(clean("```\nالأرض طرية\n```").unwrap(), "الأرض طرية");
        assert_eq!(clean("<think>looks like Arabic</think>\n  الأرض   طرية ").unwrap(), "الأرض طرية");
        assert_eq!(clean("The text says: 14 t at 12 m").unwrap(), "14 t at 12 m");
        assert_eq!(clean("NOT_WRITING"), Err("not_writing"));
        assert_eq!(clean("It is an arrow. NOT_WRITING"), Err("not_writing"));
        assert_eq!(clean("CANT_READ"), Err("cant_read"));
        assert_eq!(clean("  "), Err("cant_read"));
        assert_eq!(clean("..."), Err("cant_read"));
        assert_eq!(clean(&"word ".repeat(80)), Err("cant_read"));
    }
    #[test]
    fn body_carries_the_picture_and_the_question() {
        let v: serde_json::Value = serde_json::from_str(&body("brain", "QUJD")).unwrap();
        assert_eq!(v["model"], "brain");
        assert_eq!(v["messages"][0]["content"][0]["image_url"]["url"], "data:image/png;base64,QUJD");
        assert_eq!(v["messages"][0]["content"][1]["text"], ASK);
    }
    /// 10,000 model answers made from real-looking notes in many wrappers (fences, quotes, "The text says:",
    /// thinking first, extra spaces and line ends, Arabic and Eastern digits) → the note itself, every time;
    /// and "not writing" / "can't read" in many phrasings → nothing shown. INK_SEED for a held-out set.
    #[test]
    fn generator() {
        let seed: u64 = std::env::var("INK_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(31);
        let mut x = seed;
        let mut r = move |n: usize| { x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((x >> 33) as usize) % n };
        let notes = ["Check the wind on site before the 7 am lift", "الأرض طرية عند الركن الشمالي", "14 t at 12 m = 75 %", "ألواح ١٫٢ متر",
            "call Hany re pads", "OK", "شيك الونش قبل الرفع", "LTM 1100: max 9.8 m/s", "pads 1.2 m\nunder every float", "٧ الصبح"];
        let wraps: [fn(&str) -> String; 8] = [|n| n.to_string(), |n| format!("\"{n}\""), |n| format!("“{n}”"), |n| format!("```\n{n}\n```"),
            |n| format!("The text says: {n}"), |n| format!("<think>Arabic or English? short note.</think>\n{n}"), |n| format!("  {}  \n", n.replace(' ', "   ")), |n| format!("«{n}»")];
        let outs = ["NOT_WRITING", "not writing", "This is an arrow, NOT_WRITING.", "CANT_READ", "I can't read this.", "Sorry, I cannot read it", "", "```\n```", "—"];
        let (mut bad, n) = (0, 10_000);
        for _ in 0..n {
            if r(5) == 0 {
                let o = outs[r(outs.len())];
                if clean(o).is_ok() { bad += 1; eprintln!("shown: {o:?}"); }
            } else {
                let note = notes[r(notes.len())];
                let a = wraps[r(wraps.len())](note);
                if clean(&a).as_deref() != Ok(note) { bad += 1; if bad < 6 { eprintln!("{a:?} → {:?}", clean(&a)); } }
            }
        }
        println!("ink answers: {}/{n} right", n - bad);
        assert_eq!(bad, 0);
    }
}

/// Any picture + a question, for the Photos model (food: what is in the fridge; the screen helper: what this part of
/// the screen shows). `mime` is image/png or image/jpeg.
pub fn look_body(model: &str, b64: &str, mime: &str, ask: &str, max_tokens: u32) -> String {
    serde_json::json!({
        "model": model, "stream": true, "max_tokens": max_tokens, "temperature": 0.2,
        "messages": [{ "role": "user", "content": [
            { "type": "image_url", "image_url": { "url": format!("data:{mime};base64,{b64}") } },
            { "type": "text", "text": ask },
        ]}],
    }).to_string()
}
