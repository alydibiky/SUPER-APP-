//! Design studio's laptop side: designs stay in the app's folder under a safe id, and an export lands only in
//! Documents/Super App/Design with an allowed type, never over a file already there. 10,000 random names
//! (+ held-out with STUDIO_FULL): path tricks, Windows names, direction marks, Arabic, emoji, cut-off text.
use serde_json::json;
use superapp_desktop_lib::studio::{valid_id, StudioDesk};
use superapp_engine::rng::Rng;

fn desk(tag: &str) -> (std::path::PathBuf, StudioDesk) {
    let t = std::env::temp_dir().join(format!("sa_studio_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&t);
    let d = StudioDesk { dir: t.join("studio"), docs: t.join("docs") };
    (t, d)
}
fn below(r: &mut Rng, n: usize) -> usize { r.range(0, n as u64 - 1) as usize }

#[test]
fn save_load_list_and_bad_ids() {
    let (_t, d) = desk("basic");
    d.save("design-l-kitchen", &json!({ "title": "L kitchen", "room": { "a": 3200 } })).unwrap();
    assert_eq!(d.load("design-l-kitchen").unwrap()["room"]["a"], 3200);
    assert_eq!(d.list(), vec![json!({ "id": "design-l-kitchen", "title": "L kitchen" })]);
    for bad in ["", "../x", "a/b", "a\\b", "a.json", "مطبخ", &"x".repeat(65)] {
        assert!(!valid_id(bad), "{bad}");
        assert_eq!(d.save(bad, &json!({})), Err("bad_id".into()));
        assert_eq!(d.load(bad), Err("bad_id".into()));
    }
    assert_eq!(d.load("not-there"), Err("not_found".into()));
}

fn name(r: &mut Rng, hard: bool) -> String {
    let stems = ["Kitchen cutting list", "مطبخ ماما", "L kitchen", "x", "CON", "aux", "..", "a  b", "سرير 160", "📐 plan"];
    let exts = ["csv", "CSV", "svg", "json", "txt", "exe", "bat", "csv.exe", "", "lnk", "Csv", "png.exe", "jpg"];
    let pre = ["", "../", "..\\..\\", "/etc/", "C:\\Windows\\", "\u{202E}", "./"];
    let words = ["Kitchen", "cutting", "list", "مطبخ", "ماما", "L", "x", "CON", "aux", "..", "سرير", "📐", "plan", "v2", "final", "  ", "غرفة", "nul", "wardrobe", "#3"];
    let stem: Vec<&str> = (0..1 + below(r, 4)).map(|_| words[below(r, words.len())]).collect();
    let mut s = format!("{}{}", pre[below(r, pre.len())], stem.join(if r.chance(50) { " " } else { "_" }));
    if r.chance(40) { s.push_str(&format!(" {}", r.range(1, 999))); }
    let _ = stems;
    let e = exts[below(r, exts.len())];
    if !e.is_empty() { s.push('.'); s.push_str(e); }
    if hard {
        if r.chance(25) { s = format!("  {s}\n"); }
        if r.chance(20) { s.insert(0, '\u{200F}'); }
        if r.chance(16) { s = s.repeat(1 + below(r, 30)); }
        if r.chance(12) { let n = s.chars().count() / 2; s = s.chars().take(n.max(1)).collect(); }
    }
    s
}

fn run(from: u64, count: u64) -> (u64, String, f64) {
    let (t, d) = desk(&format!("run{from}"));
    let design = t.join("docs").join("Design");
    let (mut bad, mut first) = (0, String::new());
    let mut shapes = std::collections::HashSet::new();
    for s in from..from + count {
        if (s - from) % 200 == 0 { let _ = std::fs::remove_dir_all(&design); } // a fresh folder now and then
        let mut r = Rng::new(s);
        let n = name(&mut r, s % 2 == 0);
        let ext = std::path::Path::new(&n).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let allowed = ["csv", "svg", "json", "txt"].contains(&ext.as_str()); // (png has its own test: it must really be a PNG)
        let before: Vec<_> = std::fs::read_dir(&design).map(|x| x.flatten().map(|e| e.path()).collect()).unwrap_or_default();
        let got = d.export(&n, b"a,b\n");
        let mut why = String::new();
        match (&got, allowed) {
            (Err(e), false) if e == "not_allowed" => {}
            (Ok(p), true) => {
                if p.parent() != Some(design.as_path()) { why = format!("outside: {}", p.display()); }
                let pe = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                if !["csv", "svg", "json", "txt"].contains(&pe.as_str()) { why = format!("type {pe}"); }
                if before.contains(p) { why = "replaced a file".into(); }
                if std::fs::read(p).ok().as_deref() != Some(&b"a,b\n"[..]) { why = "content".into(); }
                let f = p.file_name().unwrap().to_string_lossy().to_string();
                if f.contains(['\u{202E}', '\u{200F}', '/', '\\', '\n']) || f.starts_with([' ', '.']) { why = format!("unsafe name {f:?}"); }
            }
            _ => why = format!("allowed {allowed} got {got:?}"),
        }
        shapes.insert(format!("{n}|{}", got.is_ok()));
        if !why.is_empty() { bad += 1; if first.is_empty() { first = format!("seed {s}: {n:?} → {why}"); } }
    }
    (bad, first, shapes.len() as f64 / count as f64 * 100.0)
}

#[test]
fn exports_2500_each_run() {
    let start = 1 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500;
    let (bad, first, _) = run(start, 2_500);
    assert_eq!(bad, 0, "{first}");
}

#[test]
fn exports_10000_and_held_out() {
    if std::env::var("STUDIO_FULL").is_err() { return; }
    for (from, n) in [(1, "full"), (91_000_001, "held-out")] {
        let (bad, first, share) = run(from, 10_000);
        println!("studio export {n}: {}/10000 right, {share:.1}% different", 10_000 - bad);
        assert_eq!(bad, 0, "{first}");
        assert!(share >= 60.0, "only {share:.1}% different");
    }
}

#[test]
fn render_pictures_must_be_png() {
    let (_t, d) = desk("png");
    let png = [&b"\x89PNG\r\n\x1a\n"[..], b"rest"].concat();
    let p = d.export("Kitchen render.png", &png).unwrap();
    assert_eq!(p.extension().unwrap(), "png");
    assert_eq!(d.export("Kitchen render.png", b"<html>not a picture").unwrap_err(), "not_a_png");
    assert_eq!(d.export("x.PNG", b"GIF89a").unwrap_err(), "not_a_png");
    // HD1: the home's drawings: a real PDF / DXF only
    assert_eq!(d.export("Home plan.pdf", b"<script>").unwrap_err(), "not_a_pdf");
    assert_eq!(d.export("Home plan.pdf", b"%PDF-1.4\n1 0 obj").unwrap_err(), "not_a_pdf", "cut off");
    assert!(d.export("Home plan.pdf", b"%PDF-1.4\n...\n%%EOF\n").unwrap().ends_with("Home plan.pdf"));
    assert_eq!(d.export("Home plan.dxf", b"MZ\x90").unwrap_err(), "not_a_dxf");
    assert!(d.export("Home plan.DXF", b"0\r\nSECTION\r\n2\r\nENTITIES\r\n0\r\nENDSEC\r\n0\r\nEOF\r\n").is_ok());
    let p2 = d.export("Kitchen render.png", &png).unwrap();
    assert_ne!(p, p2, "never over the first picture");
}

#[test]
fn own_materials_kept_safely() {
    let (_t, d) = desk("mats");
    assert!(d.materials().is_empty());
    let a = json!({ "id": "own-ash-veneer", "name": "Ash veneer", "t": 18 });
    d.save_materials(&[a.clone()]).unwrap();
    assert_eq!(d.materials(), vec![a.clone()]);
    for bad in [json!({ "id": "oak18" }), json!({ "id": "own-../x" }), json!({ "name": "no id" })] {
        assert_eq!(d.save_materials(&[bad]), Err("bad_id".into()));
    }
    assert_eq!(d.save_materials(&[a.clone(), a.clone()]), Err("bad_id".into()), "the same id twice");
    let many: Vec<_> = (0..201).map(|i| json!({ "id": format!("own-m{i}") })).collect();
    assert_eq!(d.save_materials(&many), Err("too_many".into()));
    let big = json!({ "id": "own-big", "photo": "A".repeat(8_000_001) });
    assert_eq!(d.save_materials(&[big]), Err("too_big".into()));
    assert_eq!(d.materials(), vec![a], "a refused save leaves the old list");
}
