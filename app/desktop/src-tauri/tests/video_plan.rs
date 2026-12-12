//! VI1: the exact checks on the AI's video plan (parts inside the video, in order, no overlap, seconds that add up),
//! silences, subtitles moved to the new times, the platform frame. Exact cases (the approved 3:00 → 45 s example),
//! then a generator checked against a plain 10 ms-step model. Full: VIDEO_FULL=1 cargo test --test video_plan -- --nocapture
use superapp_desktop_lib::video_plan::*;

fn p(a: f64, b: f64) -> Part { Part { from: a, to: b } }
fn cue(a: f64, b: f64, t: &str) -> Cue { Cue { from: a, to: b, text: t.into() } }

#[test]
fn approved_example_and_rules() {
    // the approved page: 0:12 → 0:24 (12 s), 0:51 → 1:06 (15 s), 1:40 → 1:58 (18 s) = 45 s of a 3:00 video
    let (parts, total) = check_parts(&[p(100.0, 118.0), p(12.0, 24.0), p(51.0, 66.0)], 180.0, asked_length("Make a 45-second post from this 3-minute site video")).unwrap();
    assert_eq!((parts[0], total), (p(12.0, 24.0), 45.0));
    assert!(check_parts(&[p(12.0, 24.0), p(51.0, 66.0)], 180.0, Some(45.0)).unwrap_err().contains("add up to 27.00 s, not the 45 s"));
    assert!(check_parts(&[p(170.0, 190.0)], 180.0, None).unwrap_err().contains("outside the video"));
    assert!(check_parts(&[p(10.0, 20.0), p(19.0, 30.0)], 180.0, None).unwrap_err().contains("overlap at 19.00"));
    assert!(check_parts(&[p(10.0, 10.3)], 180.0, None).unwrap_err().contains("shorter"));
    assert!(check_parts(&[p(f64::NAN, 3.0)], 180.0, None).is_err());
    for (w, s) in [("45-second post", Some(45.0)), ("٤٥ ثانية", Some(45.0)), ("make it 30s", Some(30.0)), ("1:30 for youtube", Some(90.0)), ("2 minutes", Some(120.0)),
                   ("فيديو دقيقة للريلز", Some(60.0)), ("our logo top right", None), ("from the 3 cranes", None)] {
        assert_eq!(asked_length(w), s, "{w}");
    }
    // silences: loudness every 50 ms
    let mut rms = vec![0.3f32; 200];
    for x in &mut rms[40..60] { *x = 0.001; }   // 2.0–3.0 s quiet (1 s)
    for x in &mut rms[100..104] { *x = 0.001; } // 0.2 s: too short to count
    assert_eq!(silences(&rms, 0.05, 0.01, 0.5), vec![p(2.0, 3.0)]);
    assert_eq!(without_silences(&[p(0.0, 10.0)], &[p(2.0, 3.0)], 0.15), vec![p(0.0, 2.15), p(2.85, 10.0)]);
    assert_eq!(without_silences(&[p(1.8, 2.4)], &[p(2.0, 3.0)], 0.0), vec![], "a piece left under 0.5 s is dropped");
    // subtitles: moved, split across a cut, dropped when cut out
    let cues = [cue(13.0, 15.0, "الونش وصل"), cue(23.0, 26.0, "crossing the cut"), cue(30.0, 32.0, "cut out")];
    let r = retime(&cues, &[p(12.0, 24.0), p(51.0, 66.0)]);
    assert_eq!(r, vec![cue(1.0, 3.0, "الونش وصل"), cue(11.0, 12.0, "crossing the cut")]);
    // frames
    assert_eq!(cover(1920, 1080, 1080, 1920), (656, 0, 606, 1080));
    assert_eq!(cover(1080, 1920, 1920, 1080), (0, 656, 1080, 606));
    assert_eq!(cover(1080, 1080, 1080, 1080), (0, 0, 1080, 1080));
    assert_eq!(platform("Reels"), Some(Size { w: 1080, h: 1920, kbps: 6000 }));
    assert_eq!(platform("vhs"), None);
    // the whole answer
    let a = Answer { parts: vec![p(12.0, 24.0), p(51.0, 66.0), p(100.0, 118.0)], platform: "reels".into(), subtitles: true, logo: "top_right".into(),
        texts: vec![cue(0.0, 3.0, "Sokhna lift · 100 t")], understood: vec!["3 best moments".into()], ..Default::default() };
    let e = make_edit(&a, 180.0, Some(45.0), &[], &cues).unwrap();
    assert_eq!((e.total, e.subtitles.len(), e.size.unwrap().h), (45.0, 2, 1920));
    let mut b = a.clone(); b.texts = vec![cue(44.0, 50.0, "too late")];
    assert!(make_edit(&b, 180.0, Some(45.0), &[], &cues).unwrap_err().contains("outside the new video"));
    let mut c = a.clone(); c.remove_silences = true;
    assert!(make_edit(&c, 180.0, Some(45.0), &[p(14.0, 18.0)], &cues).unwrap_err().contains("not the 45 s"), "silences come out before the length check");
    let mut d = a.clone(); d.logo = "middle".into();
    assert!(make_edit(&d, 180.0, None, &[], &cues).is_err());
}

// ---------------------------------------------------------------------------------------------------------------
// the generator, against a plain model on a 10 ms grid

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn n(&mut self, k: u64) -> u64 { self.next() % k.max(1) }
    fn yes(&mut self, pct: u64) -> bool { self.n(100) < pct }
}
fn rng(seed: u64) -> R { let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1); for _ in 0..4 { r.next(); } r }
const T: f64 = 100.0; // ticks per second

/// Kept ticks → parts (runs of kept ticks, each at least MIN_PART).
fn runs(kept: &[bool]) -> Vec<Part> {
    let mut v = vec![];
    let mut s: Option<usize> = None;
    for i in 0..=kept.len() {
        let k = i < kept.len() && kept[i];
        match (k, s) { (true, None) => s = Some(i), (false, Some(a)) => { if (i - a) as f64 / T >= MIN_PART - 1e-9 { v.push(p(a as f64 / T, i as f64 / T)); } s = None; } _ => {} }
    }
    v
}

fn case(seed: u64, broken: bool) -> Result<String, String> {
    let mut r = rng(seed);
    let dur = (30 + r.n(570)) as f64; // 30 s – 10 min
    let ticks = (dur * T) as usize;
    // 1–8 parts in order, sometimes bad
    let n = 1 + r.n(8) as usize;
    let mut parts = vec![];
    let mut at = r.n(200) as f64 / 10.0;
    let mut bad = None::<&str>;
    for _ in 0..n {
        let len = (5 + r.n(300)) as f64 / 10.0;
        let a = (at * 10.0).round() / 10.0;
        parts.push(p(a, a + len));
        at = a + len + (r.n(300) as f64 / 10.0);
    }
    if r.yes(8) { let i = r.n(parts.len() as u64) as usize; parts[i].to = parts[i].from + 0.3; bad = Some("short"); }
    else if r.yes(8) && parts.len() > 1 { let i = 1 + r.n(parts.len() as u64 - 1) as usize; parts[i].from = parts[i - 1].to - 0.5; if parts[i].to - parts[i].from < MIN_PART { parts[i].to = parts[i].from + 1.0; } bad = Some("overlap"); }
    let shuffled = r.yes(30);
    if shuffled { parts.reverse(); }
    let outside = parts.iter().any(|q| q.to > dur);
    // silences
    let nq = r.n(6) as usize;
    let mut quiet = vec![];
    for _ in 0..nq { let a = r.n((dur * 10.0) as u64) as f64 / 10.0; let l = (5 + r.n(40)) as f64 / 10.0; quiet.push(p(a, (a + l).min(dur))); }
    quiet.sort_by(|a, b| a.from.total_cmp(&b.from));
    let pad = if r.yes(50) { 0.15 } else { 0.0 };
    let shape = format!("{n}{}{}{}{nq}{}", bad.unwrap_or("ok"), shuffled as u8, outside as u8, (pad > 0.0) as u8);

    // the plain model of check_parts
    let checked = check_parts(&parts, dur, None);
    let expect_err = bad.is_some() || outside;
    if checked.is_ok() == expect_err { return Err(format!("seed {seed}: check_parts {checked:?}, bad {bad:?} outside {outside}")); }
    let Ok((sorted, total)) = checked else { return Ok(shape) };
    let sum: f64 = sorted.iter().map(|q| q.len()).sum();
    if (total - sum).abs() > 0.011 || sorted.windows(2).any(|w| w[0].from > w[1].from) { return Err(format!("seed {seed}: total/order")); }
    if check_parts(&sorted, dur, Some(total + 0.6)).is_ok() || check_parts(&sorted, dur, Some(total + 0.4)).is_err() { return Err(format!("seed {seed}: asked length tolerance")); }

    // without_silences against the grid: a kept tick is in a part and not in (silence shrunk by pad)
    let tick = |x: f64| (x * T).round() as usize;
    let mut kept = vec![false; ticks];
    for q in &sorted { for k in tick(q.from)..tick(q.to).min(ticks) { kept[k] = true; } }
    for q in &quiet { let (a, b) = (tick(q.from + pad), tick(q.to - pad)); if b > a { for k in a..b.min(ticks) { kept[k] = false; } } }
    // per part: runs shorter than MIN_PART dropped (inside each part separately)
    let mut want = vec![];
    for q in &sorted { let mut m = vec![false; ticks]; for k in tick(q.from)..tick(q.to).min(ticks) { m[k] = kept[k]; } want.extend(runs(&m)); }
    let got = without_silences(&sorted, &quiet, if broken { 0.0 } else { pad });
    let close = |a: &[Part], b: &[Part]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x.from - y.from).abs() < 0.011 && (x.to - y.to).abs() < 0.011);
    if !close(&got, &want) { return Err(format!("seed {seed}: without_silences\n got  {got:?}\n want {want:?}")); }

    // retime: every cue's time in the new video = the plain mapping of its kept ticks
    let cues: Vec<Cue> = (0..r.n(6)).map(|i| { let a = r.n((dur * 10.0) as u64) as f64 / 10.0; cue(a, (a + 1.0 + r.n(50) as f64 / 10.0).min(dur), &format!("c{i}")) }).collect();
    let out = retime(&cues, &got);
    let mut at = 0.0;
    let mut want_c = vec![];
    for q in &got { for c in &cues { let (a, b) = (c.from.max(q.from), c.to.min(q.to)); if b - a >= 0.2 { want_c.push((at + a - q.from, at + b - q.from, c.text.clone())); } } at += q.len(); }
    want_c.sort_by(|a, b| a.0.total_cmp(&b.0));
    if out.len() != want_c.len() || out.iter().zip(&want_c).any(|(o, w)| (o.from - w.0).abs() > 0.011 || (o.to - w.1).abs() > 0.011 || o.text != w.2) { return Err(format!("seed {seed}: retime")); }
    if out.iter().any(|c| c.to > at + 0.011) { return Err(format!("seed {seed}: a cue after the end")); }

    // cover: same shape as the frame, inside the source, centred
    let (sw, sh) = (2 * (100 + r.n(1900) as u32), 2 * (100 + r.n(1900) as u32));
    let s = *[Size { w: 1080, h: 1920, kbps: 0 }, Size { w: 1080, h: 1080, kbps: 0 }, Size { w: 1920, h: 1080, kbps: 0 }][r.n(3) as usize..].first().unwrap();
    let (x, y, w, h) = cover(sw, sh, s.w, s.h);
    let ratio = |a: u32, b: u32| a as f64 / b as f64;
    if x + w > sw || y + h > sh || (ratio(w, h) - ratio(s.w, s.h)).abs() > 0.01 * ratio(s.w, s.h) + 2.0 / h as f64 || (x as i64 * 2 + w as i64 - sw as i64).abs() > 4 || (y as i64 * 2 + h as i64 - sh as i64).abs() > 4 {
        return Err(format!("seed {seed}: cover {sw}x{sh} → {:?} = {:?}", (s.w, s.h), (x, y, w, h)));
    }
    let lens: Vec<String> = sorted.iter().map(|q| format!("{}", q.len().round() as i64)).collect();
    Ok(format!("{shape}{}{}|{}", out.len(), got.len(), lens.join(",")))
}

#[test]
fn generator() {
    let full = std::env::var("VIDEO_FULL").is_ok();
    for (from, n, name) in [(1u64, if full { 10_000 } else { 2_500 }, "video"), (6_000_000_000, if full { 10_000 } else { 0 }, "video held-out")] {
        if n == 0 { continue; }
        let (mut shapes, mut bad) = (std::collections::HashSet::new(), vec![]);
        for s in from..from + n { match case(s, false) { Ok(x) => { shapes.insert(x); } Err(e) => if bad.len() < 4 { bad.push(e) } } }
        println!("{name}: {}/{n} right, {:.1} % different shapes", n as usize - bad.len(), shapes.len() as f64 * 100.0 / n as f64);
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert!(shapes.len() as f64 / n as f64 >= 0.6);
    }
    let caught = (1..2000).filter(|s| case(*s, true).is_err()).count();
    println!("video: broken (pad forgotten) caught in {caught}/1999");
    assert!(caught > 100);
}

// ---------------------------------------------------------------------------------------------------------------
// the AI's plan through a stand-in model; file names

use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use superapp_desktop_lib::local_model::Model;
use superapp_engine::stream::Msg;

struct Fake { answers: Mutex<Vec<String>>, asked: Mutex<Vec<Vec<Msg>>> }
impl Model for Fake {
    fn ask(&self, _: &str, msgs: &[Msg], _: u32, _: &AtomicBool) -> Result<String, String> {
        self.asked.lock().unwrap().push(msgs.to_vec());
        let mut a = self.answers.lock().unwrap();
        if a.is_empty() { Err("busy".into()) } else { Ok(a.remove(0)) }
    }
}
fn fake(a: &[&str]) -> Fake { Fake { answers: Mutex::new(a.iter().map(|s| s.to_string()).collect()), asked: Mutex::new(vec![]) } }

#[test]
fn plan_through_the_model() {
    let words = "Make a 45-second post from this 3-minute site video, Arabic subtitles, our logo";
    let cues = [cue(13.0, 15.0, "الونش وصل الموقع"), cue(52.0, 55.0, "بنرفع الحمولة")];
    let stop = AtomicBool::new(false);
    // first: 40 s (wrong) → told exactly; second: right
    let m = fake(&[r#"{"parts":[{"from":12,"to":24},{"from":51,"to":66},{"from":100,"to":113}],"platform":"reels","subtitles":true,"logo":"top_right"}"#,
                   r#"Here: {"parts":[{"from":12,"to":24},{"from":51,"to":66},{"from":100,"to":118}],"platform":"reels","subtitles":true,"logo":"top_right","understood":["3 best moments: arrival, the lift, the crane folding","Arabic subtitles","logo top right · 1080×1920"]}"#]);
    let e = plan_with(&m, words, 180.0, &[], &cues, &stop).unwrap();
    assert_eq!((e.total, e.parts.len(), e.subtitles.len(), e.logo.as_str()), (45.0, 3, 2, "top_right"));
    assert_eq!(e.subtitles[1], cue(13.0, 16.0, "بنرفع الحمولة"), "52–55 s in the source → 13–16 s in the post (12 s first part, then 1 s into the second)");
    let asked = m.asked.lock().unwrap();
    assert!(asked[0][1].content.contains("Video length: 180.00 s (3:00.00)") && asked[0][1].content.contains("13.0–15.0 s: الونش وصل الموقع"));
    assert!(asked[1].last().unwrap().content.contains("add up to 40.00 s, not the 45 s asked"));
    drop(asked);
    // wrong twice / not JSON / engine busy → no plan
    assert!(plan_with(&fake(&["no", "still no"]), words, 180.0, &[], &cues, &stop).unwrap_err().starts_with("no_plan"));
    assert_eq!(plan_with(&fake(&[]), words, 180.0, &[], &cues, &stop).unwrap_err(), "busy");
    // file names: never over an existing file; odd letters removed
    let dir = std::env::temp_dir().join(format!("sa_video_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let a = superapp_desktop_lib::video_desk::new_name(&dir, "Sokhna lift: 14/12", 45.0, "reels", "mp4");
    assert_eq!(a.file_name().unwrap().to_string_lossy(), "Sokhna lift 1412 · 45 s · reels.mp4");
    std::fs::write(&a, b"x").unwrap();
    assert_eq!(superapp_desktop_lib::video_desk::new_name(&dir, "Sokhna lift: 14/12", 45.0, "reels", "mp4").file_name().unwrap().to_string_lossy(), "Sokhna lift 1412 · 45 s · reels (2).mp4");
    assert_eq!(superapp_desktop_lib::video_desk::percent("%D9%88%D9%86%D8%B4%20100%25"), "ونش 100%");
    assert_eq!(superapp_desktop_lib::video_desk::percent("a%2"), "a%2");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn crop_follows_the_source() {
    let e = Edit { size: platform("reels"), ..Default::default() }.with_crop(1920, 1080);
    assert_eq!(e.crop, Some((656, 0, 606, 1080)));
    assert_eq!(Edit { size: platform("original"), ..Default::default() }.with_crop(1920, 1080).crop, None, "the source's own size: nothing cut");
}
