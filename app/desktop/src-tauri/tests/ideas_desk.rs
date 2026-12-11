//! Idea inbox: what may be saved and how tags are kept, checked against plain rules written here. 10,000 random ideas
//! (+ held-out with STUDIO_FULL): empty, too long, links that aren't links, photos that aren't pictures or are too big,
//! tags with "#", spaces, repeats in other cases, Arabic, emoji, 25 letters, more than 6. Then the store end to end.
use superapp_desktop_lib::ideas_desk::{clean_tags, idea_problem, IdeasDesk, MAX_PHOTO, MAX_TEXT};
use superapp_engine::rng::Rng;

fn pick<'a>(r: &mut Rng, a: &[&'a str]) -> &'a str { a[r.range(0, a.len() as u64 - 1) as usize] }

/// The oracle for tags, written plainly.
fn want_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for t in tags {
        let mut s = t.trim().to_string();
        while let Some(x) = s.strip_prefix('#') { s = x.to_string(); }
        let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
        if s.is_empty() || s.chars().count() > 24 || s.chars().any(char::is_control) { continue; }
        if out.iter().any(|o| o.to_lowercase() == s.to_lowercase()) { continue; }
        if out.len() < 6 { out.push(s); }
    }
    out
}

fn run(from: u64, n: u64) -> (u64, String, f64) {
    let (mut bad, mut first) = (0, String::new());
    let mut shapes = std::collections::HashSet::new();
    for s in from..from + n {
        let mut r = Rng::new(s);
        let words = ["second yard", "#cranes", " Business ", "CRANES", "مشروع جديد", "🏗 site", "x".repeat(25).leak(), "a\tb", "", "  ", "yard", "Learn", "learn ", "\u{0007}bell"];
        let tags: Vec<String> = (0..r.range(0, 9)).map(|_| pick(&mut r, &words).to_string()).collect();
        let got = clean_tags(&tags);
        if got != want_tags(&tags) { bad += 1; if first.is_empty() { first = format!("seed {s}: tags {tags:?} → {got:?}"); } }
        let text = match r.range(0, 5) { 0 => String::new(), 1 => "  ".into(), 2 => "y".repeat(MAX_TEXT + 1), 3 => "فكرة: ونش تاني".into(), _ => format!("idea {s}") };
        let link = pick(&mut r, &["", "https://example.com/x", "http://x.y", "ftp://x", "example.com", "javascript:alert(1)"]);
        static BIG: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new(); // one 10 MB photo, made once
        let big = BIG.get_or_init(|| [0xFF, 0xD8, 0xFF].into_iter().chain(std::iter::repeat(0).take(MAX_PHOTO)).collect());
        let photo: Option<&[u8]> = match r.range(0, 5) { 0 => Some(&[0xFF, 0xD8, 0xFF, 1]), 1 => Some(b"\x89PNG\r\n\x1a\nxx"), 2 => Some(b"GIF89a"), 3 => Some(big.as_slice()), _ => None };
        let want = if text.trim().is_empty() && link.is_empty() && photo.is_none() { "empty" }
            else if text.trim().chars().count() > MAX_TEXT { "too_long" }
            else if !link.is_empty() && !(link.starts_with("https://") || link.starts_with("http://")) { "not_a_link" }
            else if photo.as_ref().is_some_and(|p| p.len() > MAX_PHOTO) { "photo_too_big" }
            else if photo.as_ref().is_some_and(|p| !(p.starts_with(&[0xFF, 0xD8, 0xFF]) || p.starts_with(b"\x89PNG\r\n\x1a\n"))) { "not_a_picture" }
            else { "" };
        let p = idea_problem(&text, link, photo);
        if p != want { bad += 1; if first.is_empty() { first = format!("seed {s}: {text:.20?} {link:?} photo {:?} → {p:?}, want {want:?}", photo.as_ref().map(|x| x.len())); } }
        shapes.insert(format!("{tags:?}|{want}|{}", photo.as_ref().map(|x| x.len() / 1000).unwrap_or(0)));
    }
    (bad, first, shapes.len() as f64 / n as f64 * 100.0)
}

#[test]
fn ideas_2500_each_run() {
    let start = 1 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 10_000) * 2_500;
    let (bad, first, share) = run(start, 2_500);
    assert_eq!(bad, 0, "{first}");
    assert!(share >= 60.0, "{share}");
}

#[test]
fn ideas_10000_and_held_out() {
    if std::env::var("STUDIO_FULL").is_err() { return; }
    for (from, name) in [(1, "full"), (93_000_001, "held-out")] {
        let (bad, first, share) = run(from, 10_000);
        println!("ideas {name}: {}/10000 right, {share:.1}% different", 10_000 - bad);
        assert_eq!(bad, 0, "{first}");
    }
}

#[test]
fn the_store_end_to_end() {
    let dir = std::env::temp_dir().join(format!("sa_ideas_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let d = IdeasDesk { dir: dir.clone(), lock: Default::default() };
    let a = d.add("Second crane yard in 6th October", "", &["#business".into(), "Yard".into(), "yard".into()], None, "2026-12-11T10:00:00Z").unwrap();
    assert_eq!(a.tags, vec!["business", "Yard"]);
    let b = d.add("", "", &[], Some(&[0xFF, 0xD8, 0xFF, 9]), "2026-12-11T10:01:00Z").unwrap();
    assert_eq!(b.photo, "i2.jpg");
    assert_eq!(d.photo("i2.jpg").unwrap(), vec![0xFF, 0xD8, 0xFF, 9]);
    assert!(d.photo("../ideas.json").is_none(), "a photo name can't reach other files");
    assert_eq!(d.add("x", "", &[], Some(b"<svg>"), "t").unwrap_err(), "not_a_picture");
    d.mark_task(&a.id, "2026-12-13T10:00", "Visit plots").unwrap();
    d.delete(&b.id).unwrap();
    assert!(d.photo("i2.jpg").is_none(), "its photo goes with it");
    let l = d.list();
    assert_eq!(l.len(), 1);
    assert_eq!(l[0].task.as_ref().unwrap()["text"], "Visit plots");
    let _ = std::fs::remove_dir_all(&dir);
}
