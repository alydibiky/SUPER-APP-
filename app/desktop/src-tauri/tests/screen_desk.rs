//! Screen helper: the box cut out of the picture is exactly those pixels (and kept inside the picture), and the
//! model's "where to click" answer is drawn only when it is a real box inside the picture. 10,000 random cases
//! (+ held-out): boxes over the edge, zero size, NOT_FOUND, words around the JSON, negative or huge numbers, NaN.
use superapp_desktop_lib::screen_desk::{crop_png, parse_box, Rect};
use superapp_engine::rng::Rng;

fn pixel(x: u32, y: u32) -> [u8; 4] { [(x % 251) as u8, (y % 241) as u8, ((x * 7 + y * 3) % 256) as u8, 255] }

fn run(from: u64, n: u64) -> (u64, String) {
    let (mut bad, mut first) = (0, String::new());
    for s in from..from + n {
        let mut r = Rng::new(s);
        let (w, h) = (r.range(20, 160) as u32, r.range(20, 120) as u32);
        let (x, y, bw, bh) = (r.range(0, w as u64 + 20) as f64, r.range(0, h as u64 + 20) as f64, r.range(0, w as u64) as f64, r.range(0, h as u64) as f64);
        let style = r.range(0, 5);
        let ans = match style {
            0 => "NOT_FOUND".to_string(),
            1 => format!("Click here: {{\"x\": {x}, \"y\": {y}, \"w\": {bw}, \"h\": {bh}}} — the Storage button"),
            2 => format!("{{\"x\": -{x}, \"y\": {y}, \"w\": {bw}, \"h\": {bh}}}"),
            3 => "{\"x\": \"left\", \"y\": 1, \"w\": 2, \"h\": 3}".to_string(),
            _ => format!("{{\"x\":{x},\"y\":{y},\"w\":{bw},\"h\":{bh}}}"),
        };
        // the oracle, plainly
        let want = if style == 0 || style == 3 || (style == 2 && x > 0.0) { None }
            else if bw < 2.0 || bh < 2.0 || x + bw > w as f64 + 1.0 || y + bh > h as f64 + 1.0 || bw * bh > 0.8 * (w * h) as f64 { None }
            else { Some(Rect { x: x as u32, y: y as u32, w: bw as u32, h: bh as u32 }) };
        let got = parse_box(&ans, w, h);
        if got != want { bad += 1; if first.is_empty() { first = format!("seed {s}: {ans} in {w}×{h} → {got:?}, want {want:?}"); } continue; }
        // the cut: exactly the pixels of the (kept-inside) box
        let rgba: Vec<u8> = (0..h).flat_map(|yy| (0..w).flat_map(move |xx| pixel(xx, yy))).collect();
        let rect = Rect { x: x as u32, y: y as u32, w: (bw as u32).max(1), h: (bh as u32).max(1) };
        let png = crop_png(w, h, &rgba, rect).unwrap();
        let img = image::load_from_memory(&png).unwrap().to_rgba8();
        let (cx, cy) = (rect.x.min(w - 1), rect.y.min(h - 1));
        let (cw, ch) = (rect.w.min(w - cx).max(1), rect.h.min(h - cy).max(1));
        if img.width() != cw || img.height() != ch || img.get_pixel(cw - 1, ch - 1).0 != pixel(cx + cw - 1, cy + ch - 1) || img.get_pixel(0, 0).0 != pixel(cx, cy) {
            bad += 1; if first.is_empty() { first = format!("seed {s}: crop {rect:?} of {w}×{h} → {}×{}", img.width(), img.height()); }
        }
    }
    (bad, first)
}

#[test]
fn boxes_2500_each_run() {
    let start = 1 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500;
    let (bad, first) = run(start, 2_500);
    assert_eq!(bad, 0, "{first}");
}
#[test]
fn boxes_10000_and_held_out() {
    if std::env::var("STUDIO_FULL").is_err() { return; }
    for (from, name) in [(1, "full"), (95_000_001, "held-out")] {
        let (bad, first) = run(from, 10_000);
        println!("screen {name}: {}/10000 right", 10_000 - bad);
        assert_eq!(bad, 0, "{first}");
    }
}
#[test]
fn the_whole_screen_or_nan_is_not_an_answer() {
    assert_eq!(parse_box(r#"{"x":0,"y":0,"w":1000,"h":800}"#, 1000, 800), None);
    assert_eq!(parse_box(r#"{"x":NaN,"y":0,"w":10,"h":8}"#, 1000, 800), None);
    assert_eq!(parse_box(r#"{"x":10,"y":20,"w":100,"h":40}"#, 1000, 800), Some(Rect { x: 10, y: 20, w: 100, h: 40 }));
}
