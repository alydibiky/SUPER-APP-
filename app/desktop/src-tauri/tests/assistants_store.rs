//! DS2 / DS2a–c: the assistants store, the brand kit and code's pick, with a 10,000-message generator.
//!
//! Generator: random sets of assistants (each a kind of Ali's work with its own "used when" words),
//! messages built from many phrasings in English, Egyptian and formal Arabic, mixed; HARD mode adds
//! extra spaces, line breaks, direction marks, tatweel, short vowels, Eastern digits, joined Arabic
//! prefixes (و ب ل ف + ال), capitals, plurals, emoji and cut-off filler. Expected answers come from what
//! was put in the message, never from the code under test:
//!   one kind's words → that assistant; two kinds' phrases covering the same number of words → ask Ali (both);
//!   no kind's words → none (the brief); a switched-off assistant is never picked.
//! `ASST_N` (default 10,000) and `ASST_SEED` (default 1) choose the run; the held-out run uses new seeds.

use std::collections::HashSet;
use superapp_desktop_lib::assistants_store::{check, check_brand, logo_kind, pick, Assistant, AssistantStore, Brand, Pick};

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa-asst-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.below(v.len())] }
    fn chance(&mut self, p: f64) -> bool { (self.next() % 10_000) as f64 / 10_000.0 < p }
}

/// Kinds of work: (name, one-word phrases, two-word phrases). No word is shared between kinds or with the filler.
const KINDS: &[(&str, &[&str], &[&str])] = &[
    ("Crane quotes · Gulf clients", &["quote", "عرض_سعر", "Kuwait", "الكويت"], &["Al-Sayer group", "مجموعة الساير"]),
    ("Fleet decks", &["fleet", "PowerPoint", "deck", "أسطول"], &["slide show", "عرض شرائح"]),
    ("Maintenance reports", &["maintenance", "صيانة", "inspection", "فحص"], &["service report", "تقرير صيانة_"]),
    ("Safety talks", &["safety", "سلامة", "toolbox", "PPE"], &["safety talk", "حديث السلامة_"]),
    ("Thesis chapters", &["thesis", "رسالة", "chapter", "فصل"], &["literature review", "مراجعة الأدبيات"]),
    ("Turkish lessons", &["Turkish", "تركي", "Türkçe", "grammar"], &["Turkish lesson", "درس تركي_"]),
    ("Invoices", &["invoice", "فاتورة", "billing", "receipt"], &["tax invoice", "فاتورة ضريبية"]),
    ("Interior design", &["interior", "ديكور", "couch", "كنبة"], &["living room", "أوضة المعيشة"]),
];

/// Two-word phrases ending in "_" are written as one Arabic phrase whose last word is shared with
/// another phrase of the same kind only; the "_" is removed. A one-word "عرض_سعر" is the two-word
/// phrase "عرض سعر" (kept in the one-word list to test multi-word phrases from Ali's own lists).
fn clean(p: &str) -> String { p.replace('_', " ").trim().to_string() }

const FILLER_EN: &[&str] = &["please prepare", "can you do", "I need", "for tomorrow", "by Sunday", "quickly", "with 3 pages", "for 5 days", "short one", "as usual", "thanks", "today"];
const FILLER_AR: &[&str] = &["عايز", "اعملي", "من فضلك", "بكرة", "بسرعة", "النهارده", "لو سمحت", "ابعتلي", "شكرا", "يوم الحد", "حاجة قصيرة", "زي كل مرة"];
const EMOJI: &[&str] = &["🙏", "👍", "🏗️", "✅"];

fn arabic(s: &str) -> bool { s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) }

/// HARD: how Ali may really type a phrase.
fn messy(r: &mut Rng, phrase: &str) -> String {
    let mut out = Vec::new();
    for w in phrase.split(' ') {
        let mut w = w.to_string();
        if arabic(&w) {
            if r.chance(0.3) && !w.starts_with("ال") { w = format!("{}{w}", r.pick(&["و", "ب", "ل", "ف", "وب", "بال", "وال"])); }
            if r.chance(0.2) && w.chars().count() > 2 { let mid = w.char_indices().nth(2).unwrap().0; w.insert(mid, '\u{0640}'); }
            if r.chance(0.2) { w.push('\u{064E}'); }
            if r.chance(0.15) { w = w.replace('ة', "ه").replace('أ', "ا"); }
        } else {
            match r.below(5) { 0 => w = w.to_uppercase(), 1 => w = w.to_lowercase(), 2 if w.chars().all(|c| c.is_ascii_alphabetic()) && w.len() > 3 => { if w.to_lowercase().ends_with("is") { w.truncate(w.len() - 2); w.push_str("es"); } else { w.push('s'); } } _ => {} }
        }
        out.push(w);
    }
    let sep = if r.chance(0.2) { "  " } else { " " };
    out.join(sep)
}

fn digits(r: &mut Rng, s: String) -> String {
    if !r.chance(0.5) { return s; }
    s.chars().map(|c| if c.is_ascii_digit() { char::from_u32(0x0660 + c.to_digit(10).unwrap()).unwrap() } else { c }).collect()
}

/// One generated case: the assistants, the message, and what must happen.
struct Case { list: Vec<Assistant>, msg: String, want: Pick, shape: String }

fn assistant(id: usize, k: usize, r: &mut Rng) -> Assistant {
    let (name, ones, twos) = KINDS[k];
    let mut used: Vec<String> = ones.iter().map(|w| clean(w)).collect();
    used.extend(twos.iter().map(|w| clean(w)));
    // Ali's list has some of the words, in any order
    let mut keep: Vec<String> = used.into_iter().filter(|_| r.chance(0.8)).collect();
    if keep.is_empty() { keep.push(clean(ones[0])); }
    Assistant { id: format!("a{id}"), name: name.into(), theme: (*r.pick(&["nile", "steel", "blueprint"])).into(), answers: String::new(), used_when: keep, on: true, ..Default::default() }
}

fn gen(seed: u64, hard: bool) -> Case {
    let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..4 { r.next(); }
    let n = 1 + r.below(6);
    let mut kinds: Vec<usize> = (0..KINDS.len()).collect();
    for i in (1..kinds.len()).rev() { let j = r.below(i + 1); kinds.swap(i, j); }
    let kinds = &kinds[..n];
    let mut list: Vec<Assistant> = kinds.iter().enumerate().map(|(i, &k)| assistant(i + 1, k, &mut r)).collect();
    let shape_kind = r.below(10); // 0-5 one kind, 6-7 two kinds tie, 8 none, 9 one kind but switched off
    let mut parts: Vec<String> = Vec::new();
    let mut want = Pick::None;
    let mut tag = "none";
    let phrase_of = |r: &mut Rng, a: &Assistant, words: usize| -> Option<String> {
        let c: Vec<&String> = a.used_when.iter().filter(|p| superapp_desktop_lib::assistants_store::words(p).len() == words).collect();
        if c.is_empty() { None } else { Some((*r.pick(&c)).clone()) }
    };
    match shape_kind {
        0..=5 => {
            let i = r.below(list.len());
            let words = 1 + r.below(3);
            let p = (1..=3).map(|k| (words + k - 1) % 3 + 1).find_map(|w| phrase_of(&mut r, &list[i], w)).unwrap();
            parts.push(if hard { messy(&mut r, &p) } else { p });
            want = Pick::One(list[i].id.clone());
            tag = "one";
        }
        6 | 7 if list.len() >= 2 => {
            let i = r.below(list.len());
            let mut j = r.below(list.len());
            while j == i { j = r.below(list.len()); }
            // the same length on both sides, so neither fits better
            let common = [1usize, 2, 3].into_iter().find(|w| phrase_of(&mut r, &list[i], *w).is_some() && phrase_of(&mut r, &list[j], *w).is_some());
            if let Some(w) = common {
                for k in [i, j] { let p = phrase_of(&mut r, &list[k], w).unwrap(); parts.push(if hard { messy(&mut r, &p) } else { p }); }
                let mut ids = vec![list[i].id.clone(), list[j].id.clone()];
                ids.sort();
                want = Pick::Ask(ids);
                tag = "two";
            }
        }
        9 => {
            let i = r.below(list.len());
            let p = (1..=3).find_map(|w| phrase_of(&mut r, &list[i], w)).unwrap();
            parts.push(if hard { messy(&mut r, &p) } else { p });
            list[i].on = false;
            tag = "off";
        }
        _ => {}
    }
    let lang = r.below(3); // 0 English filler, 1 Arabic filler, 2 mixed
    for _ in 0..1 + r.below(3) {
        let f = match lang { 0 => *r.pick(FILLER_EN), 1 => *r.pick(FILLER_AR), _ => if r.chance(0.5) { *r.pick(FILLER_EN) } else { *r.pick(FILLER_AR) } };
        let at = r.below(parts.len() + 1);
        parts.insert(at, f.to_string());
    }
    let mut msg = parts.join(if hard && r.chance(0.2) { "\n" } else { " " });
    if hard {
        if r.chance(0.3) { msg = format!("\u{200F}{msg}\u{200E}"); }
        if r.chance(0.3) { msg.push(' '); msg.push_str(r.pick(EMOJI)); }
        if r.chance(0.3) { msg = format!("  {msg}   "); }
        msg = digits(&mut r, msg);
    }
    let shape = format!("{tag}-{n}-{lang}-{}", if hard { "H" } else { "n" });
    Case { list, msg, want, shape }
}

fn norm(p: Pick) -> Pick { match p { Pick::Ask(mut v) => { v.sort(); Pick::Ask(v) } x => x } }

fn run(seed0: u64, n: u64) -> (u64, Vec<String>, usize) {
    let mut wrong = 0;
    let mut ex = vec![];
    let mut shapes = HashSet::new();
    for s in seed0..seed0 + n {
        let c = gen(s, s % 2 == 1);
        shapes.insert(c.shape.clone());
        let got = norm(pick(&c.list, &c.msg));
        if got != c.want {
            wrong += 1;
            if ex.len() < 8 { ex.push(format!("seed {s} [{}] {:?} → got {got:?}, want {:?}", c.shape, c.msg, c.want)); }
        }
    }
    (wrong, ex, shapes.len())
}

#[test]
fn generator_10000_messages() {
    let n: u64 = std::env::var("ASST_N").ok().and_then(|v| v.parse().ok()).unwrap_or(10_000);
    let seed: u64 = std::env::var("ASST_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let (wrong, ex, shapes) = run(seed, n);
    println!("assistants pick: {n} messages from seed {seed}: {wrong} wrong, {shapes} shapes");
    assert_eq!(wrong, 0, "{}", ex.join("\n"));
}

#[test]
fn held_out_2500_new_seeds() {
    let (wrong, ex, _) = run(9_000_001, 2_500);
    assert_eq!(wrong, 0, "{}", ex.join("\n"));
}

fn a(name: &str, words: &[&str]) -> Assistant {
    Assistant { name: name.into(), theme: "nile".into(), answers: "Formal Arabic, KWD with 3 decimals".into(), used_when: words.iter().map(|w| w.to_string()).collect(), ..Default::default() }
}

#[test]
fn the_examples_from_the_mock_up() {
    let mut q = a("Crane quotes · Gulf clients", &["quote", "عرض سعر", "Kuwait", "Al-Sayer"]);
    q.id = "a1".into(); q.on = true;
    let mut d = a("Fleet decks", &["fleet", "PowerPoint", "deck", "عرض شرائح"]);
    d.id = "a2".into(); d.on = true;
    let l = vec![q, d];
    assert_eq!(pick(&l, "اعمل عرض سعر لمجموعة الساير: LTM 1100 خمس أيام بـ 1,200 دينار + نقل 350"), Pick::One("a1".into()));
    assert_eq!(pick(&l, "وبعرض السعر ده للكويت"), Pick::One("a1".into()));
    assert_eq!(pick(&l, "Make a PowerPoint of the fleet"), Pick::One("a2".into()));
    assert_eq!(pick(&l, "two Quotes please"), Pick::One("a1".into()));
    let t = vec![Assistant { id: "t".into(), on: true, ..a("Thesis", &["thesis"]) }];
    assert_eq!(pick(&t, "compare the two theses"), Pick::One("t".into()), "plural of thesis (found by the generator)");
    assert_eq!(pick(&t, "these numbers"), Pick::None, "\"these\" is not \"thesis\"");
    assert_eq!(pick(&l, "a PowerPoint quote"), Pick::Ask(vec!["a1".into(), "a2".into()]));
    assert_eq!(pick(&l, "what's the weather tomorrow?"), Pick::None);
    // "عرض" alone is not "عرض سعر" nor "عرض شرائح"
    assert_eq!(pick(&l, "عرض جديد"), Pick::None);
}

#[test]
fn fields_are_checked_before_saving() {
    assert_eq!(check(a("", &["x1"])).unwrap_err().code(), "name_empty");
    assert_eq!(check(a(&"n".repeat(61), &["x1"])).unwrap_err().code(), "name_long");
    assert_eq!(check(Assistant { theme: "neon".into(), ..a("x", &["quote"]) }).unwrap_err().code(), "theme");
    assert_eq!(check(a("x", &[])).unwrap_err().code(), "words_empty");
    assert_eq!(check(a("x", &["the", "of"])).unwrap_err().code(), "words_empty");
    assert_eq!(check(a("x", &[] as &[&str])).unwrap_err().code(), "words_empty");
    let many: Vec<String> = (0..21).map(|i| format!("w{i}")).collect();
    assert_eq!(check(Assistant { used_when: many, ..a("x", &[]) }).unwrap_err().code(), "words_many");
    assert_eq!(check(a("x", &[&"w".repeat(41)])).unwrap_err().code(), "word_long");
    assert_eq!(check(Assistant { answers: "my password is hunter2".into(), ..a("x", &["quote"]) }).unwrap_err().code(), "secret:password");
    // spaces cleaned, repeats (also by spelling) kept once, theme lower-cased
    let ok = check(Assistant { theme: " Nile ".into(), ..a("  Crane   quotes ", &["quote", " Quotes ", "عرض  سعر", "عرض سعر"]) }).unwrap();
    assert_eq!(ok.name, "Crane quotes");
    assert_eq!(ok.theme, "nile");
    assert_eq!(ok.used_when, vec!["quote", "عرض سعر"]);
}

#[test]
fn add_change_switch_off_delete_and_undo() {
    let d = tmp("store");
    let s = AssistantStore::new(d.join("assistants"), d.join("brand"));
    let id = s.add(a("Crane quotes", &["quote"]), 5).unwrap();
    let id2 = s.add(a("Fleet decks", &["fleet"]), 6).unwrap();
    assert_ne!(id, id2);
    assert!(s.get(&id).unwrap().on);
    s.used(&id);
    s.used(&id);
    let mut x = s.get(&id).unwrap();
    x.name = "Crane quotes · Gulf".into();
    x.uses = 99; // the screen can't change the count
    s.update(x).unwrap();
    assert_eq!(s.get(&id).unwrap().name, "Crane quotes · Gulf");
    assert_eq!(s.get(&id).unwrap().uses, 2);
    s.set_on(&id, false).unwrap();
    assert_eq!(pick(&s.list(), "a quote"), Pick::None, "switched off is never picked");
    s.delete(&id).unwrap();
    assert!(s.get(&id).is_none());
    assert_eq!(s.delete(&id).unwrap_err().code(), "not_found");
    s.restore(&id).unwrap();
    assert_eq!(s.get(&id).unwrap().name, "Crane quotes · Gulf");
    // the same name twice is refused (capitals, spaces and Arabic spellings don't make it different)
    assert_eq!(s.add(a("  fleet   DECKS ", &["x1"]), 8).unwrap_err().code(), "exists");
    let mut y = s.get(&id).unwrap();
    y.name = "Fleet decks".into();
    assert_eq!(s.update(y).unwrap_err().code(), "exists");
    // a new id is never reused after a delete
    s.delete(&id2).unwrap();
    let id3 = s.add(a("Invoices", &["invoice"]), 7).unwrap();
    assert!(id3 != id2 && id3 != id);
}

#[test]
fn brand_kit_and_logo() {
    let d = tmp("brand");
    let s = AssistantStore::new(d.join("assistants"), d.join("brand"));
    let b = s.set_brand(Brand { name: " Adrighem and Aldibiki ".into(), name_ar: "أدريجم والدبيكي".into(), colors: superapp_desktop_lib::assistants_store::Colors { accent: "#e9b949".into(), ..Default::default() }, head_font: "Georgia".into(), ..Default::default() }).unwrap();
    assert_eq!(b.name, "Adrighem and Aldibiki");
    assert_eq!(b.colors.accent, "E9B949");
    assert_eq!(check_brand(Brand { colors: superapp_desktop_lib::assistants_store::Colors { bg: "gold".into(), ..Default::default() }, ..Default::default() }).unwrap_err().code(), "color");
    assert_eq!(check_brand(Brand { head_font: "Comic Sans MS".into(), ..Default::default() }).unwrap_err().code(), "font");
    // logos: only real PNG / JPEG by their bytes, at most 5 MB
    assert_eq!(s.set_logo(b"GIF89a....").unwrap_err().code(), "logo_type");
    assert_eq!(s.set_logo(&vec![0xFF; 5 * 1024 * 1024 + 1]).unwrap_err().code(), "logo_big");
    let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3];
    assert_eq!(logo_kind(&png), Some("png"));
    assert_eq!(s.set_logo(&png).unwrap(), "logo.png");
    assert_eq!(s.brand().logo, "logo.png");
    assert_eq!(s.logo().unwrap(), png.to_vec());
    // saving the kit again keeps the logo; a new logo keeps the old one as logo-old.*
    s.set_brand(Brand { name: "A&A".into(), ..Default::default() }).unwrap();
    assert_eq!(s.brand().logo, "logo.png");
    s.set_logo(&[0xFF, 0xD8, 0xFF, 0xE0, 9]).unwrap();
    assert_eq!(s.brand().logo, "logo.jpg");
    assert!(d.join("brand/logo-old.png").is_file());
    s.remove_logo().unwrap();
    assert!(s.logo().is_none());
    assert!(d.join("brand/logo-old.jpg").is_file(), "never deleted for good");
}
