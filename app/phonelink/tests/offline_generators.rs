//! The phone's saved-library search (U5): (1) the phone's word rules give exactly the laptop library's words
//! (library.py `words`, run with python3) on 10,000 messy strings; (2) 10,000 searches typed in many ways find the
//! right book and page. PL_N, PL_SEED (held-out: another seed).

use std::collections::HashSet;
use superapp_phonelink::offline::*;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str { xs[self.u(xs.len() as u64) as usize] }
}

const AR: [&str; 24] = ["الونش", "الحمولة", "طن", "متر", "الذراع", "الأوزان", "إطار", "آمنة", "مؤشر", "رافعة", "التصريح",
    "والكابل", "بالسرعة", "للرياح", "فالموقع", "كالعادة", "مستشفى", "شركة", "الهيدروليك", "زيت", "ضغط", "قراءة", "لوحة", "سلامة"];
const EN: [&str; 24] = ["crane", "cranes", "boom", "booms", "lifting", "winches", "boxes", "batteries", "class", "status",
    "axis", "hoses", "outrigger", "load", "loads", "radius", "counterweight", "passes", "luffing", "chart", "pressure", "STRASSE", "Ölstand", "pad"];
const TASH: [&str; 6] = ["\u{64E}", "\u{64F}", "\u{650}", "\u{651}", "\u{652}", "\u{640}"];
const HIDDEN: [&str; 6] = ["\u{200F}", "\u{200E}", "\u{2067}", "\u{FEFF}", "\u{AD}", "\u{200B}"];
const NUMS: [&str; 10] = ["18.6", "1,250.50", "٣٠٠", "۱۲", "36.4", "007", "12,5", "3,4,5", "٢٠٢٦", "100"];
const PRES: [&str; 4] = ["\u{FEE9}", "\u{FE8D}", "\u{FEDF}\u{FEE0}", "ﷲ"]; // Arabic presentation forms (NFKC)

fn messy(r: &mut R, shape: &mut Vec<String>) -> String {
    let n = 1 + r.u(9);
    let mut s = String::new();
    for _ in 0..n {
        let k = r.u(6);
        shape.push(format!("k{k}"));
        let mut w = match k {
            0 | 1 => r.pick(&AR).to_string(),
            2 | 3 => r.pick(&EN).to_string(),
            4 => r.pick(&NUMS).to_string(),
            _ => r.pick(&PRES).to_string(),
        };
        if k <= 1 && r.u(3) == 0 { // diacritics inside an Arabic word
            let at = w.char_indices().nth(1 + r.u(2) as usize).map(|x| x.0).unwrap_or(w.len());
            w.insert_str(at, r.pick(&TASH)); shape.push("tash".into());
        }
        if r.u(8) == 0 { w.push_str(r.pick(&HIDDEN)); shape.push("hidden".into()); }
        s.push_str(&w);
        s.push_str(r.pick(&[" ", "  ", "\n", ", ", ". ", "؟ ", "، ", "\t", "-", "/"]));
    }
    s
}

#[test]
fn same_words_as_the_laptop_library() {
    let n: usize = std::env::var("PL_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2500);
    let seed: u64 = std::env::var("PL_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(23);
    let lib = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../sidecar/library");
    if !lib.join("library.py").exists() { eprintln!("library.py not found: skipped"); return; }
    let mut r = R(seed);
    let mut shapes = HashSet::new();
    let texts: Vec<String> = (0..n).map(|_| { let mut sh = vec![]; let t = messy(&mut r, &mut sh); shapes.insert(sh.join("+")); t }).collect();
    let tmp = std::env::temp_dir().join(format!("pl-words-{seed}-{n}.json"));
    std::fs::write(&tmp, serde_json::to_string(&texts).unwrap()).unwrap();
    let out = std::process::Command::new("python3")
        .args(["-I", "-c", "import json,sys; sys.path.insert(0, sys.argv[1]); import library; print(json.dumps([library.words(t) for t in json.load(open(sys.argv[2], encoding='utf-8'))], ensure_ascii=False))"])
        .arg(&lib).arg(&tmp)
        .output().expect("python3");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let want: Vec<Vec<String>> = serde_json::from_slice(&out.stdout).unwrap();
    let mut wrong = 0;
    for (t, w) in texts.iter().zip(&want) {
        let got = words(t);
        if &got != w { wrong += 1; if wrong <= 5 { eprintln!("{t:?}\n  phone  {got:?}\n  laptop {w:?}"); } }
    }
    eprintln!("words: {n} strings, seed {seed}: {wrong} different, {} shapes", shapes.len());
    let _ = std::fs::remove_file(tmp);
    assert_eq!(wrong, 0);
}

#[test]
fn search_finds_the_right_page() {
    let n: usize = std::env::var("PL_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2500);
    let seed: u64 = std::env::var("PL_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(29);
    let mut r = R(seed);
    let mut fails = 0;
    let mut shapes = HashSet::new();
    for case in 0..n {
        // a library of 30 passages; one holds a rare pair of words the question asks about
        let mut saved = Saved::default();
        let mut lib = SavedLib { name: "Crane manuals".into(), passages: vec![] };
        for k in 0..30 {
            let text = format!("{} {} {}", r.pick(&AR), r.pick(&EN), r.pick(&NUMS));
            lib.passages.push(Passage { book: format!("Manual {}", k % 6), page: format!("{}", 100 + k), words: words(&text), text });
        }
        let target = r.u(30) as usize;
        let key_en = format!("zq{}x", r.u(100_000));           // words only that page has
        let key_ar = format!("مفتاح{}", ["ا", "ب", "ت", "ث", "ج"][r.u(5) as usize]);
        let t = &mut lib.passages[target];
        t.text = format!("{} the {} الحمولة {}", t.text, key_en, key_ar);
        t.words = words(&t.text);
        saved.libs.push(lib);
        saved.libs.push(SavedLib { name: "Permits".into(), passages: vec![] });
        // the question, typed in many ways
        let mut shape: Vec<String> = vec![];
        let style = r.u(4);
        shape.push(format!("s{style}"));
        let (a, b) = match style {
            0 => (format!("{key_en}"), String::new()),
            1 => (key_ar.clone(), key_en.clone()),
            2 => (key_en.to_uppercase(), key_ar.clone()),
            _ => (format!("{key_en}s"), key_ar.clone()),
        };
        let (a, b) = if r.u(2) == 0 { (a, b) } else { shape.push("swap".into()); (b, a) };
        // 0–3 everyday words around the key words (the 60 % rule must still find the page)
        let fill = r.u(3);
        shape.push(format!("f{fill}"));
        let mut parts: Vec<String> = vec![];
        for _ in 0..fill { let k = r.u(3); shape.push(format!("w{k}")); parts.push(match k { 0 => r.pick(&["where", "what", "show", "page"]).into(), 1 => r.pick(&["فين", "إيه", "عايز", "صفحة"]).into(), _ => r.pick(&["١٢", "the", "في"]).into() }); }
        let at = r.u(parts.len() as u64 + 1) as usize;
        parts.insert(at, a);
        if !b.is_empty() { parts.push(b); }
        shape.push(format!("at{at}"));
        let sep = r.pick(&[" ", "  ", "\n", " ، ", "? "]);
        let mut q = parts.join(sep);
        if r.u(3) == 0 { q = format!("  {q}\u{200F} "); shape.push("marks".into()); }
        let only = if r.u(3) == 0 { shape.push("one-lib".into()); Some("Crane manuals") } else { None };
        shapes.insert(shape.join("+"));
        let hits = search(&saved, &q, only, 5);
        let want_page = format!("{}", 100 + target);
        if hits.first().map(|h| (&h.page, &h.lib)) != Some((&want_page, &"Crane manuals".to_string())) {
            fails += 1; if fails <= 5 { eprintln!("case {case}: {q:?} → {:?}", hits.first()); }
        }
        // the other library alone finds nothing
        if !search(&saved, &q, Some("Permits"), 5).is_empty() { fails += 1; }
    }
    eprintln!("search: {n} questions, seed {seed}: {fails} wrong, {} shapes", shapes.len());
    assert_eq!(fails, 0);
}

#[test]
fn examples() {
    assert_eq!(words("الرافعةُ تحمل ١٨٫٥ طن"), vec!["رافعه", "تحمل", "18", "5", "طن"]);
    assert_eq!(words("Cranes lifting BATTERIES"), vec!["crane", "lift", "battery"]);
    assert_eq!(words("1,250.50 kg"), vec!["1250.50", "kg"]);
    let s = Saved { updated_ms: 1, chats: vec![], libs: vec![] };
    assert!(search(&s, "anything", None, 5).is_empty());
    assert!(search(&s, "   ", None, 5).is_empty());
    assert!(size_mb(&s) < 0.1);
}
