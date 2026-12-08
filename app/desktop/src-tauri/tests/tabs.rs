//! Tabs (TR-U5 / TR-U10): code checks what the AI wrote. A stand-in AI (with the faults real models make: wrong or
//! missing times, Arabic digits in a time, headings, bold, dropped or swapped lines in a translation) on 10,000
//! generated recordings and chats; every bad point must be caught, sent back once, and what stays wrong marked ⚠,
//! never hidden and never a good point marked. Held-out: TAB_SEED / TAB_N.
use superapp_desktop_lib::tabs::{self, Src};
use superapp_engine::rng::Rng;

const WORDS: &[&str] = &["الونش", "وصل", "الموقع", "100 طن", "crane", "pads", "  1.2 × 1.2 m ", "يا باشا", "😀", "\u{200f}mark", "KWD 6,820", "بكرة", "tomorrow", "Hany"];

fn stamp(s: u64) -> String { if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) } }

fn source(r: &mut Rng, chat: bool) -> Vec<Src> {
    let hi = if r.chance(5) { 900 } else { 40 };
    let n = r.range(1, hi) as usize;
    let mut t = r.range(0, 30);
    (0..n).map(|_| {
        t += r.range(1, 40);
        let hi = if r.chance(3) { 400 } else { 14 };
        let words: Vec<&str> = (0..r.range(1, hi)).map(|_| WORDS[r.range(0, WORDS.len() as u64 - 1) as usize]).collect();
        let at = if chat { format!("2026-12-{:02} {:02}:{:02}", 1 + t / 1440 % 28, t / 60 % 24, t % 60) } else { stamp(t) };
        Src { at, who: ["", "Hany", "Speaker 2", "علي"][r.range(0, 3) as usize].into(), text: words.join(" ") }
    }).collect()
}

fn arabic_digits(s: &str) -> String { s.chars().map(|c| if c.is_ascii_digit() { "٠١٢٣٤٥٦٧٨٩".chars().nth(c as usize - 48).unwrap() } else { c }).collect() }

#[test]
fn examples() {
    let src = vec![
        Src { at: "0:00".into(), who: "Hany".into(), text: "الونش الـ 100 طن وصل".into() },
        Src { at: "0:13".into(), who: "Speaker 2".into(), text: "استخدم الألواح 1.2 × 1.2 متر".into() },
    ];
    assert_eq!(tabs::cited("- ألواح خشب [0:13]"), ["0:13"]);
    assert_eq!(tabs::cited("- x [2026-12-07 10:02] and [note]"), ["2026-12-07 10:02"]);
    assert!(tabs::check_list("- الونش وصل [0:00]\n- ألواح [0:13]", &src).is_empty());
    assert_eq!(tabs::check_list("- الونش وصل [0:05]\n- ألواح\n- none", &src), ["- الونش وصل [0:05]", "- ألواح"]);
    assert_eq!(tabs::clean_list("**Summary**\n- **ألواح** [0:13]\n• الونش [0:00]\nthanks"), "- ألواح [0:13]\n- الونش [0:00]");
    assert!(tabs::to_english(&src));
    assert!(tabs::check_translation("[0:00] Hany: the crane arrived\n[0:13] Speaker 2: use the pads", &src).is_empty());
    assert!(!tabs::check_translation("[0:13] Speaker 2: use the pads", &src).is_empty());
    assert_eq!(tabs::instructions("translate", true, false).contains("English"), true);
    // a model that answers right the first time
    let mut asked = 0;
    let t = tabs::write("todo", &src, false, &mut |_, _| { asked += 1; Some("- ألواح خشب تحت الرجول — Hany [0:13]".into()) }).unwrap();
    assert_eq!((t.text.as_str(), t.unchecked, asked), ("- ألواح خشب تحت الرجول — Hany [0:13]", 0, 1));
    // no model: said plainly
    assert_eq!(tabs::write("summary", &src, false, &mut |_, _| None).unwrap_err(), "no_answer");
    assert_eq!(tabs::write("other", &src, false, &mut |_, _| None).unwrap_err(), "kind");
    assert_eq!(tabs::write("summary", &[], false, &mut |_, _| None).unwrap_err(), "empty");
}

#[test]
fn tabs_10000() {
    let mut r = Rng::new(std::env::var("TAB_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(2026));
    let n = std::env::var("TAB_N").ok().and_then(|v| v.parse().ok()).unwrap_or(10_000u64);
    let mut shapes = std::collections::HashSet::new();
    let (mut caught, mut planted, mut fixed) = (0usize, 0usize, 0usize);
    for case in 0..n {
        let chat = r.chance(40);
        let src = source(&mut r, chat);
        // parts: every line once, in order, none too big (unless one line alone)
        let ps = tabs::parts(&src);
        assert_eq!(ps.iter().flatten().cloned().collect::<Vec<_>>(), src, "case {case}: parts lose or reorder lines");
        for p in &ps { assert!(p.len() == 1 || p.iter().map(|s| tabs::line(s).chars().count() + 1).sum::<usize>() <= tabs::PART_CHARS); }
        let kind = if chat { ["summary", "todo", "decisions"][r.range(0, 2) as usize] } else { tabs::KINDS[r.range(0, 3) as usize] };
        let fault = r.range(0, 5); // 0 none, 1 wrong time, 2 no time, 3 Arabic digits, 4 headings/bold only
        let fixes = r.chance(60); // the model fixes it when told
        let mut calls = 0usize;
        let mut bad_given = 0usize;
        let mut ask = |what: &str, body: &str| -> Option<String> {
            calls += 1;
            let lines: Vec<&str> = body.lines().filter(|l| l.starts_with('[')).collect();
            let told = body.contains("Write the whole list again") || body.contains("Write it again");
            if what.starts_with("Join these summary points") {
                return Some(body.to_string()); // joins by keeping them
            }
            if kind == "translate" {
                let mut out: Vec<String> = lines.iter().map(|l| { let i = l.find(']').unwrap(); format!("{} TRANSLATED{}", &l[..=i], &l[i + 1..]) }).collect();
                if !(told && fixes) && fault != 0 && fault != 4 && out.len() > 1 {
                    match fault { 1 => { out.remove(r.range(0, out.len() as u64 - 1) as usize); } 2 => out.swap(0, 1), _ => { out[0] = arabic_digits(&out[0]); } }
                    if !told { bad_given += 1; }
                }
                if fault == 4 { out.insert(0, String::new()); }
                return Some(out.join("\n"));
            }
            let mut pts: Vec<String> = lines.iter().take(6).map(|l| { let at = &l[1..l.find(']').unwrap()]; format!("- point about {} [{at}]", &l[l.find(']').unwrap() + 1..].chars().take(30).collect::<String>().trim()) }).collect();
            if !(told && fixes) && fault != 0 && fault != 4 {
                let k = r.range(0, pts.len() as u64 - 1) as usize;
                pts[k] = match fault { 1 => "- invented point [99:59:59]".into(), 2 => "- a point with no time".into(), _ => format!("- point {}", arabic_digits(&pts[k][pts[k].find('[').unwrap()..])) };
                if !told { bad_given += 1; }
            }
            if fault == 4 { pts.insert(0, "**Summary:**".into()); pts = pts.into_iter().map(|p| p.replacen("- ", "- **", 1).replacen(" [", "** [", 1)).collect(); }
            Some(pts.join("\n"))
        };
        let tab = tabs::write(kind, &src, chat, &mut ask).unwrap();
        planted += bad_given;
        if kind == "translate" {
            // every source line is there once, in order, with its time; untranslated ones are marked
            let got: Vec<&str> = tab.text.lines().collect();
            assert_eq!(got.len(), src.len(), "case {case}: {} lines for {}", got.len(), src.len());
            for (g, s) in got.iter().zip(&src) { assert!(g.starts_with(&format!("[{}]", s.at)), "case {case}: {g:?} vs {}", s.at); }
            let marked = got.iter().filter(|g| g.ends_with("⚠ not translated")).count();
            assert_eq!(marked, tab.unchecked);
            if bad_given > 0 && fixes { assert_eq!(tab.unchecked, 0, "case {case}: fixed when told"); fixed += 1; }
            if bad_given > 0 && !fixes { assert!(tab.unchecked > 0 || fault == 2, "case {case}: a dropped line must be marked"); caught += bad_given; }
        } else {
            // no point may cite a time that isn't in the text, unless marked ⚠
            let have: std::collections::HashSet<&str> = src.iter().map(|s| s.at.as_str()).collect();
            for l in tab.text.lines() {
                let ok = !tabs::cited(l).is_empty() && tabs::cited(l).iter().all(|t| have.contains(t.as_str()));
                assert!(ok || l.ends_with("⚠ time not found in the text") || l == "- none", "case {case}: unchecked point shown as checked: {l:?}");
                if ok { assert!(!l.contains('⚠'), "case {case}: a good point was marked: {l}"); }
                assert!(!l.contains("**") && l.starts_with("- "), "case {case}: not a clean point: {l:?}");
            }
            let marked = tab.text.lines().filter(|l| l.contains('⚠')).count();
            assert_eq!(marked, tab.unchecked);
            if bad_given > 0 && fixes { assert_eq!(tab.unchecked, 0, "case {case}"); fixed += 1; }
            if bad_given > 0 && !fixes { assert_eq!(tab.unchecked, bad_given, "case {case}: every bad point marked"); caught += bad_given; }
        }
        assert_eq!(tab.source_hash, tabs::source_hash(&src));
        shapes.insert((kind, chat, fault, fixes, ps.len().min(3), src.len().min(3)));
    }
    println!("tabs: {n} cases, {planted} bad answers planted, {fixed} fixed when told, {caught} marked; {} shapes", shapes.len());
    assert!(shapes.len() >= 60);
}
