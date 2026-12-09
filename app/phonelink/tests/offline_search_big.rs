//! Helper Task 19: the phone's saved-library search (`offline::search`) on BIG libraries: 1,000 / 20,000 / 50,000
//! passages. (1) Correctness: queries typed in many ways (Arabic + English + mixed, Eastern digits, ة/ه, أ/ا,
//! ى/ي, tashkeel, hidden marks, extra spaces, cut-off words, و/بال prefixes, plurals) must find the right book and
//! page FIRST when it is clearly the best (it holds a word no other passage has, and every other word asked).
//! (2) Speed and memory per size (run in release: `cargo test --release --test offline_search_big -- --nocapture`).
//! PS_N queries (default 2,500; 10,000 for the full run), PS_SEED (held-out: another seed).
//! Since 2026-12-09 `offline.rs` has the word index the notes proposed (`Index` + `search_in`); every query here is
//! also run through `scan`, the old full search kept below as the reference, and both must give the same hits.

use std::collections::{HashMap, HashSet};
use std::time::Instant;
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

// Words a crane company's manuals and reports use (common: in many passages).
const AR: [&str; 40] = ["الرافعة", "الونش", "الحمولة", "طن", "متر", "الذراع", "الأوزان", "إطار", "آمنة", "مؤشر", "التصريح",
    "الكابل", "السرعة", "الرياح", "الموقع", "مستشفى", "شركة", "الهيدروليك", "زيت", "ضغط", "قراءة", "لوحة", "سلامة", "الصيانة",
    "المعاينة", "إسكندرية", "السائق", "الفرامل", "الإطارات", "المحرك", "الوقود", "التأمين", "الرخصة", "الموانئ", "المصنع",
    "الخرسانة", "الحديد", "الأرضية", "الجاذبية", "الكفاءة"];
const EN: [&str; 40] = ["crane", "boom", "lifting", "winch", "load", "radius", "counterweight", "outrigger", "chart", "pressure",
    "hydraulic", "inspection", "service", "engine", "brake", "tyre", "insurance", "licence", "operator", "rigger", "hook", "sling",
    "shackle", "wind", "speed", "angle", "jib", "slewing", "luffing", "telescopic", "crawler", "mobile", "tower", "port", "site",
    "steel", "concrete", "permit", "manual", "warning"];
const FILL: [&str; 12] = ["the", "and", "of", "to", "in", "is", "في", "من", "على", "إلى", "مع", "عن"];
// syllables for made-up rare words (a part code, a place, a person): each passage gets its own
const SYL_AR: [&str; 16] = ["زع", "فر", "ان", "قط", "مس", "بو", "لي", "شم", "رك", "تن", "دو", "حي", "صا", "غل", "نم", "جو"];
const SYL_EN: [&str; 16] = ["kar", "vel", "zon", "tri", "mox", "pla", "dun", "rek", "sil", "wam", "gor", "fen", "lux", "bro", "tav", "qin"];
const TASH: [char; 6] = ['\u{64E}', '\u{64F}', '\u{650}', '\u{651}', '\u{652}', '\u{640}'];
const HIDDEN: [&str; 6] = ["\u{200F}", "\u{200E}", "\u{2067}", "\u{FEFF}", "\u{AD}", "\u{200B}"];
const NOISE: [&str; 8] = ["where", "page", "please", "find", "فين", "صفحة", "لو سمحت", "عايز"];

/// One rare word: Arabic, English or a number; `k` makes it unique (no two passages share one): 5 syllables of 16
/// = 1,048,576 words per kind (first version had 3 = 4,096, so at 20,000 passages words repeated: a generator bug).
fn rare(r: &mut R, k: usize, kind: u64) -> String {
    let mut x = k;
    let mut s = String::new();
    match kind {
        0 => { s.push_str("ال"); for _ in 0..5 { s.push_str(SYL_AR[x % 16]); x /= 16; } s.push_str(SYL_AR[(k * 7 + 3) % 16]); s.push('ة'); }
        1 => { for _ in 0..5 { s.push_str(SYL_EN[x % 16]); x /= 16; } s.push_str(SYL_EN[(k * 5 + 1) % 16]); }
        _ => { s = format!("{},{:03}.{:02}", 10 + k / 1000, k % 1000, (k * 37 + r.u(1) as usize) % 100); }
    }
    s
}

struct Lib { saved: Saved, idx: Index, keys: Vec<Vec<String>>, at: Vec<(usize, usize)> }

/// The search as it was before the index (Task 19's measured version): reads every passage's words. Kept as the
/// reference: the index must give exactly the same hits, scores and order.
fn scan(saved: &Saved, question: &str, lib: Option<&str>, max: usize) -> Vec<Hit> {
    let mut q = words(question);
    q.sort(); q.dedup();
    let libs: Vec<&SavedLib> = saved.libs.iter().filter(|l| lib.is_none_or(|n| n == l.name)).collect();
    let total: usize = libs.iter().map(|l| l.passages.len()).sum();
    if q.is_empty() || total == 0 { return vec![]; }
    let weight: Vec<f64> = q.iter().map(|w| {
        let have = libs.iter().flat_map(|l| &l.passages).filter(|p| p.words.iter().any(|x| x == w)).count();
        if have == 0 { 0.0 } else { ((total as f64 + 1.0) / (have as f64 + 0.5)).ln() }
    }).collect();
    let full: f64 = weight.iter().sum();
    if full <= 0.0 { return vec![]; }
    let mut hits = vec![];
    for l in &libs { for p in &l.passages {
        let got: f64 = q.iter().zip(&weight).filter(|(w, _)| p.words.iter().any(|x| x == *w)).map(|(_, v)| v).sum();
        if got > 0.0 { hits.push(Hit { lib: l.name.clone(), book: p.book.clone(), page: p.page.clone(), text: p.text.clone(), score: (got / full * 100.0).round() as usize }); }
    } }
    hits.sort_by(|a, b| b.score.cmp(&a.score));
    hits.truncate(max);
    hits
}

/// `n` passages over 3 libraries and many books; passage i holds 2 rare words of its own + 30–70 common words.
fn build(n: usize, seed: u64) -> Lib {
    let mut r = R(seed);
    let mut libs = vec![
        SavedLib { name: "Manuals".into(), passages: vec![] },
        SavedLib { name: "Site reports".into(), passages: vec![] },
        SavedLib { name: "تقارير".into(), passages: vec![] },
    ];
    let mut keys = vec![];
    let mut at = vec![];
    for i in 0..n {
        let (t1, t2) = (r.u(3), r.u(2));
        let k1 = rare(&mut r, 2 * i, t1);
        let k2 = rare(&mut r, 2 * i + 1, t2);
        let len = 30 + r.u(41) as usize;
        let mut ws: Vec<String> = (0..len).map(|_| match r.u(5) { 0 | 1 => r.pick(&AR).to_string(), 2 | 3 => r.pick(&EN).to_string(), _ => r.pick(&FILL).to_string() }).collect();
        ws.insert(r.u(ws.len() as u64) as usize, k1.clone());
        ws.insert(r.u(ws.len() as u64) as usize, k2.clone());
        let text = ws.join(" ");
        let li = i % 3;
        let p = Passage { book: format!("Book {}", i / 400), page: (i % 400 + 1).to_string(), words: words(&text), text };
        at.push((li, libs[li].passages.len()));
        libs[li].passages.push(p);
        keys.push(vec![k1, k2]);
    }
    let saved = Saved { updated_ms: 0, chats: vec![], libs };
    Lib { idx: Index::new(&saved), saved, keys, at }
}

/// The ways Ali might type a word that still means the same word.
fn variant(r: &mut R, w: &str, shape: &mut Vec<String>) -> String {
    let ar = w.chars().any(|c| ('\u{600}'..='\u{6FF}').contains(&c));
    let mut s = w.to_string();
    if ar {
        let k = r.u(7);
        shape.push(format!("a{k}"));
        match k {
            0 => s = s.replace('ة', "ه"),
            1 => s = s.replacen('ا', ["أ", "إ", "آ"][r.u(3) as usize], 1),
            2 => s = s.replace('ي', "ى"),
            3 => { let c: Vec<char> = s.chars().collect(); let at = 1 + r.u(c.len() as u64 - 1) as usize; s = c[..at].iter().chain([TASH[r.u(6) as usize]].iter()).chain(c[at..].iter()).collect(); }
            4 => if s.starts_with("ال") && s.chars().count() >= 5 { s = format!("{}{}", ["و", "ب", "ف", "ك"][r.u(4) as usize], s); },
            5 => { let c: Vec<char> = s.chars().collect(); let at = r.u(c.len() as u64) as usize; s = format!("{}{}{}", c[..at].iter().collect::<String>(), HIDDEN[r.u(6) as usize], c[at..].iter().collect::<String>()); }
            _ => {}
        }
    } else if s.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        let k = r.u(3);
        shape.push(format!("d{k}"));
        match k {
            0 => s = s.chars().map(|c| if c.is_ascii_digit() { char::from_u32(c as u32 - '0' as u32 + 0x660).unwrap() } else { c }).collect(),
            1 => s = s.chars().map(|c| if c.is_ascii_digit() { char::from_u32(c as u32 - '0' as u32 + 0x6F0).unwrap() } else { c }).collect(),
            _ => {}
        }
    } else {
        let k = r.u(4);
        shape.push(format!("e{k}"));
        match k {
            0 => s = s.to_uppercase(),
            1 => { let mut c = s.chars(); if let Some(f) = c.next() { s = f.to_uppercase().chain(c).collect(); } }
            2 if !s.ends_with('s') && s.chars().count() >= 3 && words(&format!("{s}s")) == words(&s) => s.push('s'),
            _ => {}
        }
    }
    s
}

struct Case { lib: usize, q: String, filter: Option<String>, want: Option<(usize, usize)>, shape: String }

fn make_case(r: &mut R, l: &Lib, hard: bool) -> Case {
    let i = r.u(l.keys.len() as u64) as usize;
    let (li, pi) = l.at[i];
    let p = &l.saved.libs[li].passages[pi];
    let mut shape = vec![];
    let mut parts: Vec<String> = vec![];
    // 1 or 2 of its own rare words
    let nk = 1 + r.u(2) as usize;
    for k in l.keys[i].iter().take(nk) { parts.push(variant(r, k, &mut shape)); }
    // up to 3 more words from the same passage (so it holds everything asked)
    let ws: Vec<&str> = p.text.split(' ').collect();
    for _ in 0..r.u(4) {
        let w = ws[r.u(ws.len() as u64) as usize];
        parts.push(variant(r, w, &mut shape));
    }
    // words no library has ("where", "صفحة"): they must weigh nothing
    if r.u(3) == 0 { parts.push(r.pick(&NOISE).to_string()); shape.push("noise".into()); }
    // a cut-off word (typed half): it may match nothing; the rare word still decides
    if hard && r.u(3) == 0 {
        let w: Vec<char> = r.pick(&EN).chars().collect();
        parts.push(w[..(w.len() / 2).max(2)].iter().collect());
        shape.push("cut".into());
    }
    // shuffle, then join with messy spaces
    for k in (1..parts.len()).rev() { let j = r.u(k as u64 + 1) as usize; parts.swap(k, j); }
    let seps = [" ", "  ", "\n", "\t", " \u{A0}", "،", ", "];
    let mut q = String::new();
    for (k, w) in parts.iter().enumerate() {
        if k > 0 { let s = if hard { seps[r.u(seps.len() as u64) as usize] } else { " " }; q.push_str(s); }
        q.push_str(w);
    }
    if hard && r.u(2) == 0 { q = format!("  {q}  "); shape.push("pad".into()); }
    // sometimes only one library: its own (still found) or another one (must not be found)
    let (filter, want) = match r.u(4) {
        0 => (Some(l.saved.libs[li].name.clone()), Some((li, pi))),
        1 => (Some(l.saved.libs[(li + 1) % 3].name.clone()), None),
        _ => (None, Some((li, pi))),
    };
    shape.push(match (&filter, want) { (None, _) => "all", (Some(_), Some(_)) => "own", _ => "other" }.into());
    shape.sort();
    shape.dedup();
    Case { lib: li, q, filter, want, shape: shape.join(" ") }
}

/// Checks one case; Err says what went wrong.
fn check(l: &Lib, c: &Case) -> Result<(), String> {
    let hits = search_in(&l.saved, &l.idx, &c.q, c.filter.as_deref(), 10);
    // the index gives exactly what the full scan gave (on the 20,000+ libraries every 10th query, the scan is slow)
    if (l.at.len() <= 1_000 || c.q.len().is_multiple_of(10)) && hits != scan(&l.saved, &c.q, c.filter.as_deref(), 10) { return Err("the index and the full scan differ".into()); }
    if hits.windows(2).any(|w| w[0].score < w[1].score) { return Err("not best first".into()); }
    if hits.iter().any(|h| h.score > 100 || h.score == 0) { return Err("a score outside 1–100".into()); }
    if let Some(f) = &c.filter { if hits.iter().any(|h| &h.lib != f) { return Err("a hit from another library".into()); } }
    match c.want {
        Some((li, pi)) => {
            let p = &l.saved.libs[li].passages[pi];
            let h = hits.first().ok_or("nothing found")?;
            if (h.lib.as_str(), h.book.as_str(), h.page.as_str()) != (l.saved.libs[li].name.as_str(), p.book.as_str(), p.page.as_str()) {
                return Err(format!("first is {} {} p.{} ({}), wanted {} p.{}", h.lib, h.book, h.page, h.score, p.book, p.page));
            }
            if h.score != 100 && !c.shape.contains("cut") && !c.shape.contains("noise") { return Err(format!("it holds every word asked but scores {}", h.score)); }
            if hits.get(1).is_some_and(|h2| h2.score >= h.score) { return Err("a tie at the top".into()); }
        }
        None => {
            let _ = c.lib;
        }
    }
    Ok(())
}

fn run(n: usize, seed: u64, sizes: &[usize]) -> (usize, usize, usize) {
    let mut wrong = 0;
    let mut shapes = HashSet::new();
    let mut done = 0;
    for (si, &size) in sizes.iter().enumerate() {
        let l = build(size, seed ^ (size as u64) ^ 0xA5A5);
        let mut r = R(seed.wrapping_add(si as u64 * 7919));
        // more cases on the small library, fewer on the big ones (each big search takes longer)
        let shares = &[5usize, 3, 2][..sizes.len().min(3)];
        let m = if si + 1 == sizes.len() { n - done } else { n * shares[si] / shares.iter().sum::<usize>() };
        for k in 0..m {
            let c = make_case(&mut r, &l, k % 2 == 1);
            shapes.insert(format!("{size} {}", c.shape));
            if let Err(e) = check(&l, &c) { if wrong < 5 { eprintln!("size {size}: {e} · query {:?}", c.q); } wrong += 1; }
            done += 1;
        }
    }
    (done, wrong, shapes.len())
}

#[test]
fn big_libraries_find_the_right_page_first() {
    let n: usize = std::env::var("PS_N").ok().and_then(|v| v.parse().ok()).unwrap_or(2500);
    let seed: u64 = std::env::var("PS_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1919);
    // in a debug build the 50,000 library is slow; the default run uses 1,000 and 20,000 (release adds 50,000)
    let sizes: Vec<usize> = if cfg!(debug_assertions) && std::env::var("PS_BIG").is_err() { vec![1_000, 20_000] } else { vec![1_000, 20_000, 50_000] };
    let (done, wrong, shapes) = run(n, seed, &sizes);
    println!("phone search: {done} queries on {sizes:?} passages, seed {seed}: {wrong} wrong, {shapes} shapes ({} %)", shapes * 100 / done.max(1));
    assert_eq!(wrong, 0);
    assert!(shapes * 100 / done >= 60, "too few different shapes");
}

#[test]
fn examples_on_a_big_library() {
    let l = build(1_000, 42);
    let (li, pi) = l.at[123];
    let p = &l.saved.libs[li].passages[pi];
    for q in [l.keys[123][0].clone(), format!("  {}\u{200F}  page ", l.keys[123][0]), l.keys[123][1].to_uppercase()] {
        let h = search_in(&l.saved, &l.idx, &q, None, 3);
        assert_eq!(h, search(&l.saved, &q, None, 3), "search() = search_in() with a fresh index");
        assert_eq!((h[0].book.as_str(), h[0].page.as_str()), (p.book.as_str(), p.page.as_str()), "query {q:?}");
    }
    // only words every passage has: nothing stands out, and nothing breaks
    assert!(search(&l.saved, "the and of في من", None, 5).len() <= 5);
    assert!(search(&l.saved, "", None, 5).is_empty());
}

fn rss_kb() -> usize {
    std::fs::read_to_string("/proc/self/status").ok().and_then(|s| s.lines().find(|l| l.starts_with("VmRSS:")).and_then(|l| l.split_whitespace().nth(1)?.parse().ok())).unwrap_or(0)
}

/// Speed and memory per size. Run in release with --nocapture; prints a table for the notes.
#[test]
#[ignore]
fn speed_and_memory() {
    let qn: usize = std::env::var("PS_TQ").ok().and_then(|v| v.parse().ok()).unwrap_or(200);
    println!("size | saved copy (JSON MB) | memory (MB, RSS growth) | words per passage | p50 ms | p95 ms | max ms");
    for size in [1_000usize, 20_000, 50_000] {
        let before = rss_kb();
        let l = build(size, 777 + size as u64);
        let grown = rss_kb().saturating_sub(before);
        let mut r = R(31337 + size as u64);
        let mut ms = vec![];
        for k in 0..qn {
            let c = make_case(&mut r, &l, k % 2 == 1);
            let t = Instant::now();
            let h = search_in(&l.saved, &l.idx, &c.q, c.filter.as_deref(), 10);
            ms.push(t.elapsed().as_secs_f64() * 1000.0);
            std::hint::black_box(h);
        }
        ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let wpp = l.saved.libs.iter().flat_map(|x| &x.passages).map(|p| p.words.len()).sum::<usize>() as f64 / size as f64;
        println!("{size} | {:.1} | {:.1} | {:.0} | {:.1} | {:.1} | {:.1}", size_mb(&l.saved), grown as f64 / 1024.0, wpp, ms[ms.len() / 2], ms[ms.len() * 95 / 100], ms[ms.len() - 1]);
        // where the time goes: the two passes over every passage's words
        let q = words(&l.keys[0][0]);
        let t = Instant::now();
        let mut have = 0usize;
        for p in l.saved.libs.iter().flat_map(|x| &x.passages) { if p.words.iter().any(|x| x == &q[0]) { have += 1; } }
        let one_pass = t.elapsed().as_secs_f64() * 1000.0;
        std::hint::black_box(have);
        // what an index made once would cost: build time, then one lookup
        let t = Instant::now();
        let mut idx: HashMap<&str, Vec<u32>> = HashMap::new();
        for (k, p) in l.saved.libs.iter().flat_map(|x| &x.passages).enumerate() {
            let mut seen = HashSet::new();
            for w in &p.words { if seen.insert(w.as_str()) { idx.entry(w.as_str()).or_default().push(k as u32); } }
        }
        let build_ms = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        let n = idx.get(q[0].as_str()).map_or(0, |v| v.len());
        let look_us = t.elapsed().as_secs_f64() * 1e6;
        std::hint::black_box(n);
        println!("   one word, one pass over all passages: {one_pass:.1} ms · an index: built once in {build_ms:.0} ms ({} words), a lookup {look_us:.1} µs", idx.len());
    }
}

#[test]
fn rare_words_are_really_rare() {
    // the generator's promise, checked: no two passages share a rare word, even at 50,000 (after cleaning)
    let mut r = R(5);
    let mut seen = HashSet::new();
    for k in 0..100_000 { for kind in 0..3 { let w = words(&rare(&mut r, k, kind)); assert!(seen.insert((kind, w.clone())), "{kind} {w:?} twice"); } }
}
