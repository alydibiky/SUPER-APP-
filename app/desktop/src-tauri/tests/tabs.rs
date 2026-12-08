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
    // (changed openly 2026-12-08: this example dropped "100 t" and "1.2 × 1.2 m"; the number rule now catches that)
    assert!(tabs::check_translation("[0:00] Hany: the 100 t crane arrived\n[0:13] Speaker 2: use the 1.2 × 1.2 m pads", &src).is_empty());
    assert!(!tabs::check_translation("[0:00] Hany: the crane arrived\n[0:13] Speaker 2: use the pads", &src).is_empty());
    assert!(!tabs::check_translation("[0:13] Speaker 2: use the pads", &src).is_empty());
    assert_eq!(tabs::instructions("translate", true, false).contains("English"), true);
    // numbers (AI1): every number in a point must be in the line it cites; a translation keeps the original's numbers
    assert_eq!(tabs::numbers("KWD 6,820 and 1.2 × 1.2 m, ٣٤ pads at 7:00 [0:13]"), [6820.0, 1.2, 1.2, 34.0, 7.0]);
    assert_eq!(tabs::numbers("7:30, 1,50 and 2026"), [7.0, 30.0, 1.0, 50.0, 2026.0]);
    assert_eq!(tabs::why("- الونش الـ 100 طن وصل [0:00]", &src), None);
    assert_eq!(tabs::why("- الونش الـ 220 طن وصل [0:00]", &src), Some("number"));
    assert_eq!(tabs::why("- ألواح 1.2 × 1.2 متر [0:13]", &src), None);
    assert_eq!(tabs::why("- ألواح 1.2 × 1.2 متر [0:00]", &src), Some("number"), "the number is in another line, not the one cited");
    assert_eq!(tabs::why("- ألواح [0:00] [0:13] 1.2", &src), None, "two cited lines together");
    assert_eq!(tabs::check_list("- الونش الـ 220 طن وصل [0:00]", &src), ["- الونش الـ 220 طن وصل [0:00]"]);
    // a chat time cited short is written out when only one line has it
    let chat = vec![
        Src { at: "2026-12-07 09:33".into(), who: "Hany".into(), text: "اتفقنا الرفع بكرة الساعة 10".into() },
        Src { at: "2026-12-07 10:02".into(), who: "Ali".into(), text: "الونش وصل".into() },
        Src { at: "2026-12-08 10:02".into(), who: "Ali".into(), text: "الونش رجع".into() },
    ];
    assert_eq!(tabs::full_times("- الرفع بكرة الساعة 10 [09:33]\n- x [9:33]\n- y [10:02]\n- z [11:00]", &chat),
        "- الرفع بكرة الساعة 10 [2026-12-07 09:33]\n- x [2026-12-07 09:33]\n- y [10:02]\n- z [11:00]");
    assert_eq!(tabs::check_list(&tabs::full_times("- y [10:02]", &chat), &chat).len(), 1, "two lines at 10:02: left for the check");
    assert_eq!(tabs::written_in_arabic("- حط الألواح تحت الرجول — Hany [0:13]"), Some(true));
    assert_eq!(tabs::written_in_arabic("- put the pads under the outriggers — هاني [0:13]"), Some(false));
    assert_eq!(tabs::written_in_arabic("- ok [0:13]"), None, "too few letters to tell");
    // an Arabic text, a list in English: asked once more in Arabic; the Arabic answer is kept
    let mut asks = vec![];
    let t = tabs::write("todo", &src, false, &mut |_, body| { asks.push(body.to_string()); Some(if asks.len() == 1 { "- use the 1.2 × 1.2 m pads — Speaker 2 [0:13]".into() } else { "- استخدم الألواح 1.2 × 1.2 متر — Speaker 2 [0:13]".into() }) }).unwrap();
    assert_eq!((t.text.as_str(), asks.len()), ("- استخدم الألواح 1.2 × 1.2 متر — Speaker 2 [0:13]", 2));
    assert!(asks[1].contains("Write the whole list in Arabic"));
    // a second answer that is worse (a made-up time) is not taken
    let mut k = 0;
    let t = tabs::write("todo", &src, false, &mut |_, _| { k += 1; Some(if k == 1 { "- use the 1.2 × 1.2 m pads — Speaker 2 [0:13]".into() } else { "- استخدم الألواح [9:99]".into() }) }).unwrap();
    assert_eq!((t.text.as_str(), t.unchecked), ("- use the 1.2 × 1.2 m pads — Speaker 2 [0:13]", 0));
    // the fix message says where the number really is, so the AI can cite the right line
    assert!(tabs::fix_message("todo", &["- ألواح 1.2 × 1.2 متر [0:00]".into()], &src).contains("(the number 1.2 is not in the line it cites; it is said at [0:13])"));
    assert!(tabs::fix_message("todo", &["- الونش الـ 220 طن [0:00]".into()], &src).contains("nor anywhere in the text"));
    let ten = Src { at: "0:21".into(), who: "Hany".into(), text: "هبعت الصور خلال عشر دقايق الساعة ٧".into() };
    assert_eq!(tabs::number_problem("[0:21] Hany: I'll send the photos in 10 minutes at 7", &ten), None, "words and Arabic digits count");
    // a number the original wrote only as a word is allowed, but not required (مية = water or 100, تمن = price or 8, نص = half or text)
    assert_eq!(tabs::number_problem("[0:21] Hany: I'll send the photos in 15 minutes at 7", &ten).unwrap(), "15 is not in the original");
    assert_eq!(tabs::number_problem("[0:21] Hany: I'll send the photos soon", &ten).unwrap(), "the original's 7 is missing");
    assert_eq!(tabs::number_problem("[0:21] Hany: I'll send the photos at 9", &ten).unwrap(), "9 is not in the original and its 7 is missing");
    assert!(tabs::check_translation("[0:00] Hany: the 200 t crane arrived\n[0:13] Speaker 2: use the 1.2 × 1.2 m pads", &src).iter().any(|b| b.contains("200 is not in the original")));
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
    let (mut caught, mut planted, mut fixed, mut lang_fixed, mut short_fixed) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for case in 0..n {
        let chat = r.chance(40);
        let src = source(&mut r, chat);
        // parts: every line once, in order, none too big (unless one line alone)
        let ps = tabs::parts(&src);
        assert_eq!(ps.iter().flatten().cloned().collect::<Vec<_>>(), src, "case {case}: parts lose or reorder lines");
        for p in &ps { assert!(p.len() == 1 || p.iter().map(|s| tabs::line(s).chars().count() + 1).sum::<usize>() <= tabs::PART_CHARS); }
        let kind = if chat { ["summary", "todo", "decisions"][r.range(0, 2) as usize] } else { tabs::KINDS[r.range(0, 3) as usize] };
        let fault = r.range(0, 8); // 0 none, 1 wrong time, 2 no time, 3 Arabic digits, 4 headings/bold only, 5 a wrong number, 6 wrong language, 7 a chat time cited short
        let fixes = r.chance(60); // the model fixes it when told
        let mut calls = 0usize;
        let mut bad_given = 0usize;
        let mut ask = |what: &str, body: &str| -> Option<String> {
            calls += 1;
            let lines: Vec<&str> = body.lines().filter(|l| l.starts_with('[')).collect();
            let told = body.contains("Write the whole list again") || body.contains("Write it again");
            let told_lang = body.contains("Write the whole list in");
            if what.starts_with("Join these summary points") {
                return Some(body.to_string()); // joins by keeping them
            }
            if kind == "translate" {
                let mut out: Vec<String> = lines.iter().map(|l| { let i = l.find(']').unwrap(); format!("{} TRANSLATED{}", &l[..=i], &l[i + 1..]) }).collect();
                if !(told && fixes) && fault != 0 && fault != 4 && out.len() > 1 {
                    match fault { 1 => { out.remove(r.range(0, out.len() as u64 - 1) as usize); } 2 => out.swap(0, 1), 5 => { let k = r.range(0, out.len() as u64 - 1) as usize; out[k] = format!("{} 777777", out[k]); } _ => { out[0] = arabic_digits(&out[0]); } }
                    if !told { bad_given += 1; }
                }
                if fault == 4 { out.insert(0, String::new()); }
                return Some(out.join("\n"));
            }
            let mut pts: Vec<String> = lines.iter().take(6).map(|l| { let at = &l[1..l.find(']').unwrap()]; { let mut w = String::new(); for x in l[l.find(']').unwrap() + 1..].split(' ') { if w.chars().count() + x.chars().count() > 30 { break; } w.push_str(x); w.push(' '); } format!("- point about {} [{at}]", w.trim()) } }).collect();
            if fault == 6 {
                // first the whole list in the other language (times kept right: no wrong fact, so never marked ⚠);
                // told, a model that fixes it answers in the text's language
                let want_ar = if told_lang && fixes { tabs::to_english(&src) } else { !tabs::to_english(&src) };
                return Some(lines.iter().take(6).map(|l| { let at = &l[1..l.find(']').unwrap()]; if want_ar { format!("- اتكلموا عن الونش والألواح هنا [{at}]") } else { format!("- the crane and the pads were discussed here [{at}]") } }).collect::<Vec<_>>().join("\n"));
            }
            if fault == 7 {
                // "[09:33]" for "[2026-12-07 09:33]": code writes it out when only one line has that time
                pts = pts.into_iter().map(|p| match (p.find("[2026-"), p.rfind(']')) { (Some(i), Some(j)) => format!("{}[{}]", &p[..i], &p[i + 12..j]), _ => p }).collect();
                return Some(pts.join("\n"));
            }
            if !(told && fixes) && fault != 0 && fault != 4 && fault != 6 && fault != 7 {
                let k = r.range(0, pts.len() as u64 - 1) as usize;
                pts[k] = match fault { 1 => "- invented point [99:59:59]".into(), 2 => "- a point with no time".into(), 5 => pts[k].replacen(" [", " 777777 [", 1), _ => format!("- point {}", arabic_digits(&pts[k][pts[k].find('[').unwrap()..])) };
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
            let marked = got.iter().filter(|g| g.contains('⚠')).count();
            for g in &got { assert!(!g.contains("777777") || g.contains("⚠ numbers differ from the original"), "case {case}: a wrong number shown as checked: {g}"); }
            assert_eq!(marked, tab.unchecked);
            if bad_given > 0 && fixes { assert_eq!(tab.unchecked, 0, "case {case}: fixed when told"); fixed += 1; }
            if bad_given > 0 && !fixes { assert!(tab.unchecked > 0 || fault == 2, "case {case}: a dropped line must be marked"); caught += bad_given; }
        } else {
            // no point may cite a time that isn't in the text, unless marked ⚠
            let have: std::collections::HashSet<&str> = src.iter().map(|s| s.at.as_str()).collect();
            for l in tab.text.lines() {
                let ok = !tabs::cited(l).is_empty() && tabs::cited(l).iter().all(|t| have.contains(t.as_str()));
                let ok = ok && !l.contains("777777");
                assert!(ok || l.ends_with("⚠ time not found in the text") || l.ends_with("⚠ number not in that line") || l == "- none", "case {case}: unchecked point shown as checked: {l:?}");
                if l.contains("777777") { assert!(l.ends_with("⚠ number not in that line"), "case {case}: {l}"); }
                if ok { assert!(!l.contains('⚠'), "case {case}: a good point was marked: {l}"); }
                assert!(!l.contains("**") && l.starts_with("- "), "case {case}: not a clean point: {l:?}");
            }
            let marked = tab.text.lines().filter(|l| l.contains('⚠')).count();
            assert_eq!(marked, tab.unchecked);
            if bad_given > 0 && fixes { assert_eq!(tab.unchecked, 0, "case {case}"); fixed += 1; }
            if bad_given > 0 && !fixes { assert_eq!(tab.unchecked, bad_given, "case {case}: every bad point marked"); caught += bad_given; }
            if fault == 7 && chat {
                // every point either written out in full (one line has that time) or marked (two do)
                let hm = |t: &str| t.rsplit(' ').next().unwrap().trim_start_matches('0').to_string();
                for l in tab.text.lines().filter(|l| *l != "- none") {
                    if l.contains('⚠') { let c = tabs::cited(l); assert!(c.iter().any(|t| src.iter().filter(|s| hm(&s.at) == hm(t)).count() != 1), "case {case}: marked though one line has that time: {l}"); }
                    else { short_fixed += 1; }
                }
            }
            if fault == 6 {
                assert_eq!(tab.unchecked, 0, "case {case}: a list in the other language has no wrong fact");
                // told once; a model that fixes it gives the text's language (only one part: the join keeps the parts' words)
                if fixes && ps.len() == 1 && tabs::written_in_arabic(&tab.text).is_some() { assert_eq!(tabs::written_in_arabic(&tab.text), Some(tabs::to_english(&src)), "case {case}: language"); lang_fixed += 1; }
            }
        }
        assert_eq!(tab.source_hash, tabs::source_hash(&src));
        shapes.insert((kind, chat, fault, fixes, ps.len().min(3), src.len().min(3)));
    }
    println!("tabs: {n} cases, {planted} bad answers planted, {fixed} fixed when told, {caught} marked, {lang_fixed} lists put in the text's language, {short_fixed} short chat times written out; {} shapes", shapes.len());
    assert!(shapes.len() >= 60);
}

/// A real model (AI answers are measured too): realistic site talk in Egyptian Arabic, English and both, sent to a
/// running engine exactly as the app sends it (`{body}\n\n{what}`). Reports, per tab kind: right the first time,
/// right after being told, points marked ⚠, and seconds per tab. Runs only with TAB_PORT (+ TAB_MODEL, TAB_REAL_N).
#[test]
fn tabs_real_model() {
    use std::sync::atomic::AtomicBool;
    use superapp_engine::stream::{self, Msg};
    let Some(port) = std::env::var("TAB_PORT").ok().and_then(|p| p.parse::<u16>().ok()) else { return };
    let model = std::env::var("TAB_MODEL").unwrap_or_else(|_| "chat".into());
    let n: u64 = std::env::var("TAB_REAL_N").ok().and_then(|v| v.parse().ok()).unwrap_or(12);
    let mut r = Rng::new(std::env::var("TAB_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(31));
    const AR: &[&str] = &[
        "يا باشمهندس الونش الـ {t} طن وصل الموقع الساعة {h} الصبح",
        "الأرض طرية عند الركن الشمالي ومحتاجين ألواح خشب تحت الرجول",
        "تمام، استخدم الألواح {p} × {p} متر ومفيش رفع قبل ما أشوف الصور",
        "هبعتلك الصور خلال {m} دقايق",
        "لازم نجيب تصريح المرور قبل يوم الخميس",
        "السواق محتاج سلفة {k} جنيه للسولار",
        "اتفقنا إن الرفع يبدأ بكرة الساعة {h}",
        "حد يكلم صاحب الونش الـ {t} طن يأكد الحجز",
        "الريح عالية النهارده، وقفوا الرفع لحد ما تهدى",
        "ابعتلي عرض السعر بتاع الإيجار قبل الضهر",
    ];
    const EN: &[&str] = &[
        "The {t} tonne crane reached the site at {h} in the morning",
        "We need the lifting plan signed before Thursday",
        "Please send me the rental quote before noon",
        "Wind is too high today, stop lifting until it drops",
        "OK, we agreed to start the lift tomorrow at {h}",
        "Someone call the owner of the {t} tonne crane to confirm the booking",
        "The driver needs an advance of {k} pounds for diesel",
    ];
    let fill = |r: &mut Rng, s: &str| s.replace("{t}", &[50, 100, 220, 500][r.range(0, 3) as usize].to_string()).replace("{h}", &r.range(6, 10).to_string())
        .replace("{p}", "1.2").replace("{m}", &r.range(5, 15).to_string()).replace("{k}", &(r.range(5, 30) * 100).to_string());
    let mut stats: std::collections::BTreeMap<&str, [f64; 7]> = Default::default(); // tabs, first right, right in the end, marked, points, seconds, in the text's language
    for case in 0..n {
        let chat = r.chance(35);
        let lang = r.range(0, 2); // 0 Arabic, 1 English, 2 both
        let len = r.range(3, 10) as usize;
        let mut t = r.range(0, 20);
        let src: Vec<Src> = (0..len).map(|_| {
            t += r.range(4, 25);
            let ar = lang == 0 || (lang == 2 && r.chance(50));
            let s = if ar { AR[r.range(0, AR.len() as u64 - 1) as usize] } else { EN[r.range(0, EN.len() as u64 - 1) as usize] };
            let at = if chat { format!("2026-12-07 {:02}:{:02}", 9 + t / 60 % 10, t % 60) } else { stamp(t) };
            Src { at, who: ["Hany", "Ali", "Speaker 2"][r.range(0, 2) as usize].into(), text: fill(&mut r, s) }
        }).collect();
        let kinds: &[&str] = if chat { &["summary", "todo", "decisions"] } else { &["summary", "todo", "translate"] };
        if std::env::var("TAB_SRC").is_ok() {
            // TAB_SRC=1: print each case's text only (to check a flagged point by hand), no model asked
            println!("=== case {case}\n{}", src.iter().map(tabs::line).collect::<Vec<_>>().join("\n"));
            continue;
        }
        for &kind in kinds {
            if kind == "translate" && !tabs::to_english(&src) { continue; }
            let mut calls = 0;
            let t0 = std::time::Instant::now();
            let tab = tabs::write(kind, &src, chat, &mut |what, body| {
                calls += 1;
                let msgs = vec![Msg { role: "user".into(), content: format!("{body}\n\n{what}") }];
                let max = if kind == "translate" { 3000 } else { 900 };
                stream::chat(port, &model, &msgs, Some(max), &AtomicBool::new(false), &mut |_| {}).ok().map(|a| a.text)
            });
            let secs = t0.elapsed().as_secs_f64();
            let Ok(tab) = tab else { println!("case {case} {kind}: no answer"); continue };
            let s = stats.entry(kind).or_default();
            let pts = tab.text.lines().filter(|l| !l.trim().is_empty() && *l != "- none").count() as f64;
            s[0] += 1.0; s[1] += (calls == tabs::parts(&src).len()) as u8 as f64; s[2] += (tab.unchecked == 0) as u8 as f64;
            s[3] += tab.unchecked as f64; s[4] += pts; s[5] += secs;
            s[6] += (kind == "translate" || tabs::written_in_arabic(&tab.text).is_none_or(|a| a == tabs::to_english(&src))) as u8 as f64;
            { println!("--- case {case} {kind} ({calls} asks, {secs:.0} s, {} ⚠)\n{}", tab.unchecked, tab.text); }
        }
    }
    for (k, s) in &stats {
        println!("{k}: {} tabs · right first time {:.0} % · right in the end {:.0} % · {} of {} points marked ⚠ · in the text's language {:.0} % · {:.0} s per tab",
            s[0], 100.0 * s[1] / s[0], 100.0 * s[2] / s[0], s[3], s[4], 100.0 * s[6] / s[0], s[5] / s[0]);
    }
}
