//! VI1 video editing (Ali's picks V1 + L3, VI1–VI3 OK 2026-12-09; VI4-N: no FFmpeg). The AI plans the cut ("a 45-second
//! post from this 3-minute site video"); THIS file checks the exact things, the same for every plan, before anything
//! is made: the parts are inside the video, in order, not overlapping, long enough, and their seconds add up to what
//! Ali asked; silences come out; the Transcriber's subtitles move to the new times; the picture fits the platform.
//! The result is an edit list the screen's video engine (WebCodecs, the browser engine of Windows) carries out.
use serde::{Deserialize, Serialize};

pub const MIN_PART: f64 = 0.5;
/// How far the total may be from the length Ali asked (frames and rounding).
pub const TOLERANCE: f64 = 0.5;
/// Computer maths: 56.45 − 55.95 is 0.4999…; a part of exactly MIN_PART must still count (found by the generator).
const EPS: f64 = 1e-6;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Part { pub from: f64, pub to: f64 }
impl Part { pub fn len(&self) -> f64 { self.to - self.from } }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Cue { pub from: f64, pub to: f64, pub text: String }

/// A platform's picture: width × height, and the bitrate that keeps the file small enough.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Size { pub w: u32, pub h: u32, pub kbps: u32 }

pub fn platform(name: &str) -> Option<Size> {
    let n = name.trim().to_lowercase();
    Some(match n.as_str() {
        "reels" | "instagram" | "tiktok" | "shorts" | "story" | "vertical" => Size { w: 1080, h: 1920, kbps: 6000 },
        "square" | "post" | "facebook" => Size { w: 1080, h: 1080, kbps: 5000 },
        "youtube" | "wide" | "landscape" => Size { w: 1920, h: 1080, kbps: 8000 },
        "whatsapp" | "small" | "compress" => Size { w: 720, h: 1280, kbps: 1800 },
        "original" => Size { w: 0, h: 0, kbps: 8000 },
        _ => return None,
    })
}

/// The seconds Ali asked for, from his words: "45-second", "45 s", "45 sec", "45 ثانية", "٤٥ ثانيه", "1:30", "a minute".
pub fn asked_length(words: &str) -> Option<f64> {
    let t: String = crate::duet_watch::norm(words);
    let t = t.replace(['-', '–'], " ");
    let toks: Vec<&str> = t.split_whitespace().collect();
    for (i, w) in toks.iter().enumerate() {
        // 1:30
        if let Some((m, s)) = w.split_once(':') {
            if let (Ok(m), Ok(s)) = (m.parse::<u32>(), s.trim_end_matches(|c: char| !c.is_ascii_digit()).parse::<u32>()) { if s < 60 && m < 60 { return Some((m * 60 + s) as f64); } }
        }
        let num: String = w.chars().take_while(|c| c.is_ascii_digit()).collect();
        let rest = &w[num.len()..];
        let Ok(n) = num.parse::<u32>() else { continue };
        let unit = if rest.is_empty() { toks.get(i + 1).copied().unwrap_or("") } else { rest };
        let u = unit.trim_matches(|c: char| !c.is_alphanumeric());
        if ["s", "sec", "secs", "second", "seconds", "ثانية", "ثانيه", "ثواني", "ث"].contains(&u) { return Some(n as f64); }
        if ["min", "mins", "minute", "minutes", "دقيقة", "دقيقه", "دقايق", "دقائق"].contains(&u) { return Some(n as f64 * 60.0); }
    }
    if t.contains("a minute") || t.contains("one minute") || toks.contains(&"دقيقة") || toks.contains(&"دقيقه") { return Some(60.0); }
    None
}

fn r2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }

/// The plan's parts, checked: inside the video, at least MIN_PART each, in order, no overlap, and (when Ali asked a
/// length) adding up to it within TOLERANCE. Err = the problem, in words the model is told.
pub fn check_parts(parts: &[Part], duration: f64, asked: Option<f64>) -> Result<(Vec<Part>, f64), String> {
    if parts.is_empty() { return Err("no parts".into()); }
    if parts.len() > 200 { return Err("more than 200 parts".into()); }
    let mut v: Vec<Part> = parts.iter().map(|p| Part { from: r2(p.from), to: r2(p.to) }).collect();
    for (i, p) in v.iter().enumerate() {
        if !p.from.is_finite() || !p.to.is_finite() { return Err(format!("part {} has no times", i + 1)); }
        if p.from < 0.0 || p.to > r2(duration) + 0.01 { return Err(format!("part {} ({:.2}–{:.2} s) is outside the video (0–{:.2} s)", i + 1, p.from, p.to, duration)); }
        if p.len() < MIN_PART - EPS { return Err(format!("part {} is shorter than {MIN_PART} s", i + 1)); }
    }
    v.sort_by(|a, b| a.from.total_cmp(&b.from));
    for w in v.windows(2) { if w[1].from < w[0].to { return Err(format!("parts overlap at {:.2} s", w[1].from)); } }
    let total = r2(v.iter().map(Part::len).sum());
    if let Some(a) = asked { if (total - a).abs() > TOLERANCE { return Err(format!("the parts add up to {total:.2} s, not the {a} s asked")); } }
    Ok((v, total))
}

/// Silences from the sound's loudness (RMS per step, 0..1): stretches below `floor` for at least `min_s`.
pub fn silences(rms: &[f32], step_s: f64, floor: f32, min_s: f64) -> Vec<Part> {
    let mut out = vec![];
    let mut start: Option<usize> = None;
    for (i, &v) in rms.iter().chain(std::iter::once(&1.0)).enumerate() {
        let quiet = v < floor && i < rms.len();
        match (quiet, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => { let p = Part { from: r2(s as f64 * step_s), to: r2(i as f64 * step_s) }; if p.len() >= min_s - EPS { out.push(p); } start = None; }
            _ => {}
        }
    }
    out
}

/// The parts without the silences inside them; `pad` seconds of each silence are kept so words aren't clipped. Pieces
/// shorter than MIN_PART are dropped.
pub fn without_silences(parts: &[Part], quiet: &[Part], pad: f64) -> Vec<Part> {
    let mut out = vec![];
    for p in parts {
        let mut cur = p.from;
        for q in quiet.iter().filter(|q| q.to > p.from && q.from < p.to) {
            let (a, b) = ((q.from + pad).max(p.from), (q.to - pad).min(p.to));
            if b - a <= 0.0 { continue; }
            if a - cur >= MIN_PART - EPS { out.push(Part { from: r2(cur), to: r2(a) }); }
            cur = cur.max(b);
        }
        if p.to - cur >= MIN_PART - EPS { out.push(Part { from: r2(cur), to: r2(p.to) }); }
    }
    out
}

/// The subtitles moved to the new video's times: a cue inside a part moves with it; one that crosses a cut is split;
/// one in a removed stretch is dropped.
pub fn retime(cues: &[Cue], parts: &[Part]) -> Vec<Cue> {
    let mut out = vec![];
    let mut at = 0.0;
    for p in parts {
        for c in cues {
            let (a, b) = (c.from.max(p.from), c.to.min(p.to));
            if b - a >= 0.2 { out.push(Cue { from: r2(at + a - p.from), to: r2(at + b - p.from), text: c.text.clone() }); }
        }
        at += p.len();
    }
    out.sort_by(|a, b| a.from.total_cmp(&b.from));
    out
}

/// The part of the source picture that fills the platform's frame without stretching (cut the sides or the top and
/// bottom equally): (x, y, w, h) in source pixels, even numbers.
pub fn cover(sw: u32, sh: u32, dw: u32, dh: u32) -> (u32, u32, u32, u32) {
    if sw == 0 || sh == 0 || dw == 0 || dh == 0 { return (0, 0, sw, sh); }
    let even = |x: f64| ((x / 2.0).floor() * 2.0).max(2.0) as u32;
    let (src, dst) = (sw as f64 / sh as f64, dw as f64 / dh as f64);
    if src > dst { let w = even(sh as f64 * dst).min(sw); ((sw - w) / 2 / 2 * 2, 0, w, sh) }
    else { let h = even(sw as f64 / dst).min(sh); (0, (sh - h) / 2 / 2 * 2, sw, h) }
}

/// The edit list the screen's engine carries out.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Edit {
    pub parts: Vec<Part>,
    pub total: f64,
    pub size: Option<Size>,
    pub subtitles: Vec<Cue>,
    /// "top_right" | "top_left" | "bottom_right" | "bottom_left" | ""
    pub logo: String,
    pub texts: Vec<Cue>,
    pub music: bool,
    pub understood: Vec<String>,
    /// the part of the source picture that fills the frame (`cover`), set once the source's size is known
    pub crop: Option<(u32, u32, u32, u32)>,
}

impl Edit {
    /// The crop for this source size (None when the size is the source's own).
    pub fn with_crop(mut self, sw: u32, sh: u32) -> Self {
        self.crop = self.size.filter(|s| s.w > 0 && s.h > 0).map(|s| cover(sw, sh, s.w, s.h));
        self
    }
}

/// What the model answers (checked): {"parts":[{"from":12,"to":24}],"platform":"reels","remove_silences":true,
/// "subtitles":true,"logo":"top_right","texts":[{"from":0,"to":3,"text":"…"}],"music":false,"understood":["…"]}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Answer { pub parts: Vec<Part>, pub platform: String, pub remove_silences: bool, pub subtitles: bool, pub logo: String, pub texts: Vec<Cue>, pub music: bool, pub understood: Vec<String> }

pub const LOGO_PLACES: [&str; 5] = ["", "top_right", "top_left", "bottom_right", "bottom_left"];

/// The model's answer → the checked edit list. The silences come out first, then the length is checked (Ali hears
/// the length he asked, not a longer one with the silences in).
pub fn make_edit(a: &Answer, duration: f64, asked: Option<f64>, quiet: &[Part], cues: &[Cue]) -> Result<Edit, String> {
    let size = if a.platform.trim().is_empty() { None } else { Some(platform(&a.platform).ok_or_else(|| format!("unknown platform {}", a.platform))?) };
    let (sorted, _) = check_parts(&a.parts, duration, None)?;
    let parts = if a.remove_silences { without_silences(&sorted, quiet, 0.15) } else { sorted };
    let (parts, total) = check_parts(&parts, duration, asked)?;
    if !LOGO_PLACES.contains(&a.logo.as_str()) { return Err(format!("unknown logo place {}", a.logo)); }
    let mut texts = vec![];
    for t in &a.texts {
        let text = crate::action_gate::clean(&t.text).trim().chars().take(80).collect::<String>();
        if text.is_empty() { continue; }
        if t.from < 0.0 || t.to > total + 0.01 || t.to - t.from < 0.5 { return Err(format!("the text \"{text}\" is outside the new video (0–{total:.2} s)")); }
        texts.push(Cue { from: r2(t.from), to: r2(t.to), text });
    }
    let understood: Vec<String> = a.understood.iter().map(|u| u.trim().to_string()).filter(|u| !u.is_empty()).take(6).collect();
    Ok(Edit { subtitles: if a.subtitles { retime(cues, &parts) } else { vec![] }, parts, total, size, logo: a.logo.clone(), texts, music: a.music, understood, crop: None })
}

pub const PLAN_SYSTEM: &str = "You plan a short video cut for a crane-rental business owner (Ali). You get the video's length, \
what is said in it with times (if transcribed), its silences, and what Ali wants. Answer JSON only: {\"parts\":[{\"from\":seconds,\
\"to\":seconds}], \"platform\":\"reels\"|\"square\"|\"youtube\"|\"whatsapp\"|\"original\", \"remove_silences\":true|false, \
\"subtitles\":true|false, \"logo\":\"top_right\"|\"top_left\"|\"bottom_right\"|\"bottom_left\"|\"\", \"texts\":[{\"from\":s,\"to\":s,\
\"text\":\"…\"}] (times in the NEW video), \"music\":true|false, \"understood\":[2 to 5 short lines of what you will make]}. Pick the \
best moments (the lift, the crane working, clear speech). If Ali asked a length, the parts minus their silences must add up to it.";

// ---------- the AI's plan, checked; one more try with the problem told ----------

fn mmss(s: f64) -> String { format!("{}:{:05.2}", (s / 60.0).floor() as u64, s % 60.0) }

/// What the model is shown: the video's length, what is said with times, the silences, and Ali's own words.
pub fn plan_prompt(words: &str, duration: f64, quiet: &[Part], cues: &[Cue]) -> String {
    let said: String = cues.iter().take(400).map(|c| format!("{:.1}–{:.1} s: {}\n", c.from, c.to, c.text.chars().take(200).collect::<String>())).collect();
    let q: Vec<String> = quiet.iter().take(200).map(|p| format!("{:.1}–{:.1}", p.from, p.to)).collect();
    format!("Video length: {duration:.2} s ({})\nSilences (s): {}\nWhat is said:\n{}\nAli wants: {words}",
        mmss(duration), if q.is_empty() { "none".into() } else { q.join(", ") }, if said.is_empty() { "(not transcribed)\n".into() } else { said })
}

pub fn parse_answer(a: &str) -> Result<Answer, String> {
    let (i, j) = (a.find('{').ok_or("no JSON")?, a.rfind('}').ok_or("no JSON")?);
    if j < i { return Err("no JSON".into()); }
    serde_json::from_str(&a[i..=j]).map_err(|e| format!("the JSON can't be read: {e}"))
}

pub fn plan_with(m: &dyn crate::local_model::Model, words: &str, duration: f64, quiet: &[Part], cues: &[Cue], cancel: &std::sync::atomic::AtomicBool) -> Result<Edit, String> {
    use superapp_engine::stream::Msg;
    let asked = asked_length(words);
    let mut msgs = vec![Msg { role: "system".into(), content: PLAN_SYSTEM.into() }, Msg { role: "user".into(), content: plan_prompt(words, duration, quiet, cues) }];
    let mut problem = String::new();
    for _ in 0..2 {
        let a = m.ask("video", &msgs, 1500, cancel)?;
        match parse_answer(&a).and_then(|x| make_edit(&x, duration, asked, quiet, cues)) {
            Ok(e) => return Ok(e),
            Err(p) => {
                problem = p;
                msgs.push(Msg { role: "assistant".into(), content: a });
                msgs.push(Msg { role: "user".into(), content: format!("The check refused it: {problem}. Fix that and answer again with the whole JSON.") });
            }
        }
    }
    Err(format!("no_plan: {problem}"))
}
