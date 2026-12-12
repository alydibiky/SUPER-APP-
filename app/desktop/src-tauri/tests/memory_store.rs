//! Memory store: every action checked against a separate simple model (a plain list), after every step.
//! - 2,000 random sequences of 30 actions (add / same-fact-again / edit / delete / undo / empty trash /
//!   search, in English and Arabic spellings) every run; 10,000 more + held-out with `--ignored`.
//! - Secrets: card numbers (Luhn-valid, spaces, dashes, Eastern digits), passwords, keys are refused;
//!   phone numbers, prices, dates and plate numbers are NOT refused (a generator of each).
//! - Safety on disk: a broken file is reported and never overwritten; a leftover .tmp is ignored;
//!   the previous copy is kept as .bak.

use std::path::PathBuf;
use superapp_desktop_lib::memory_store::{is_price, secret_kind, Added, MemError, MemoryStore, GROUPS};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_mem_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.join("memory.json")
}

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str { xs[self.below(xs.len())] }
}
fn seed(s: u64) -> R { R(s.wrapping_mul(0x9E3779B97F4A7C15) | 1) }

#[test]
fn ali_examples() {
    let p = tmp("ex");
    let m = MemoryStore::new(p.clone());
    assert_eq!(m.add("clients", "Al-Sayer Group pays after 30 days", "chat", 1), Ok(Added::New(1)));
    assert_eq!(m.add("clients", "  al-sayer group   PAYS after 30 days ", "chat", 2), Ok(Added::Already(1)));
    assert_eq!(m.add("prices", "سعر يوم LTM 1100 في الكويت ١٬٢٠٠ دينار", "ali", 3), Ok(Added::New(2)));
    assert_eq!(m.add("prices", "سعر يوم LTM 1100 فى الكويت ١٬٢٠٠ دينار", "ali", 4), Ok(Added::Already(2))); // ى/ي
    assert_eq!(m.search("الكويت").unwrap().len(), 1);
    assert_eq!(m.search("sayer 30").unwrap()[0].id, 1);
    assert_eq!(m.delete(&[1]), Ok(1));
    assert!(m.search("sayer").unwrap().is_empty());
    m.restore(1).unwrap();
    assert_eq!(m.search("sayer").unwrap().len(), 1);
    assert_eq!(m.add("people", "My bank password is Nile2026", "chat", 5), Err(MemError::Secret("password")));
    assert_eq!(m.add("other", "الباسورد بتاع الايميل 1234", "chat", 5), Err(MemError::Secret("password")));
    assert_eq!(m.add("other", "card 4111 1111 1111 1111", "chat", 5), Err(MemError::Secret("card")));
    assert_eq!(m.add("cranes", "x", "chat", 5), Err(MemError::BadGroup("cranes".into())));
    assert!(p.with_extension("json.bak").exists());
    assert!(is_price("Day rate LTM 1100 in Kuwait: 1,200 KWD") && is_price("الإيجار ٥٠٠ جنيه في اليوم") && is_price("$300 per hour"));
    assert!(!is_price("Al-Sayer pays after 30 days") && !is_price("LTM 1100 lifts 100 t"));
}

#[test]
fn broken_file_is_never_overwritten() {
    let p = tmp("broken");
    std::fs::write(&p, b"{ not json").unwrap();
    let m = MemoryStore::new(p.clone());
    assert!(matches!(m.add("other", "x", "chat", 1), Err(MemError::Unreadable(_))));
    assert_eq!(std::fs::read(&p).unwrap(), b"{ not json");
    // duplicate ids (a hand edit) are refused too
    std::fs::write(&p, br#"{"version":1,"next_id":5,"facts":[{"id":2,"group":"other","text":"a","source":"ali","created_ms":1,"updated_ms":1},{"id":2,"group":"other","text":"b","source":"ali","created_ms":1,"updated_ms":1}],"trash":[]}"#).unwrap();
    assert!(matches!(m.search(""), Err(MemError::Unreadable(_))));
    // a leftover .tmp from a crash doesn't matter
    let p2 = tmp("leftover");
    std::fs::write(p2.with_extension("json.tmp"), b"garbage").unwrap();
    let m2 = MemoryStore::new(p2);
    assert_eq!(m2.add("other", "fine", "chat", 1), Ok(Added::New(1)));
}

// ---------- the model and the generator ----------

#[derive(Clone)]
struct F { id: u64, group: String, text: String }

const TEXTS: &[&str] = &["Al-Sayer Group pays after 30 days", "مجموعة الساير بتدفع بعد ٣٠ يوم", "Ali prefers tea", "علي بيحب الشاي", "LTM 1100 day rate Kuwait 1,200 KWD", "سعر يوم الونش ٥٠٠٠ جنيه", "Hassan is the site engineer", "حسن مهندس الموقع", "Grove GMK 4080 is in Alexandria", "الونش الجروف في اسكندرية", "Quotes in Arabic for Al-Sayer", "invoice terms 30 days"];
const SPELL: &[(&str, &str)] = &[("ي", "ى"), ("ا", "أ"), ("ه", "ة"), (" ", "  "), ("a", "A")];

fn norm(s: &str) -> String { superapp_engine::jobs::clean(s).split_whitespace().collect::<Vec<_>>().join(" ") }

fn run(from: u64, n: u64, steps: usize) -> Result<(), String> {
    for s in from..from + n {
        let mut r = seed(s);
        let p = tmp(&format!("g{s}"));
        let m = MemoryStore::new(p.clone());
        let (mut facts, mut trash, mut next): (Vec<F>, Vec<F>, u64) = (vec![], vec![], 1);
        for step in 0..steps {
            let ctx = |what: &str| format!("seed {s} step {step}: {what}");
            match r.below(7) {
                0 | 1 => { // add, sometimes a spelling variant of a saved fact
                    let mut t = r.pick(TEXTS).to_string();
                    if r.below(3) == 0 { let (a, b) = SPELL[r.below(SPELL.len())]; t = t.replacen(a, b, 1); }
                    let g = r.pick(GROUPS).to_string();
                    let got = m.add(&g, &t, "chat", step as u64).map_err(|e| ctx(&format!("{e:?}")))?;
                    let want = match facts.iter().find(|f| norm(&f.text) == norm(&t)) { Some(f) => Added::Already(f.id), None => { facts.push(F { id: next, group: g, text: t.trim().into() }); next += 1; Added::New(next - 1) } };
                    if got != want { return Err(ctx(&format!("add {t}: got {got:?} want {want:?}"))); }
                }
                2 if !facts.is_empty() => { // edit to another text
                    let i = r.below(facts.len());
                    let t = r.pick(TEXTS).to_string();
                    let clash = facts.iter().any(|f| f.id != facts[i].id && norm(&f.text) == norm(&t));
                    let got = m.edit(facts[i].id, "other", &t, step as u64);
                    if clash != got.is_err() { return Err(ctx(&format!("edit clash {clash} got {got:?}"))); }
                    if !clash { facts[i].text = t; facts[i].group = "other".into(); }
                }
                3 if !facts.is_empty() => {
                    let k = 1 + r.below(2.min(facts.len()));
                    let ids: Vec<u64> = (0..k).map(|_| facts[r.below(facts.len())].id).collect();
                    let got = m.delete(&ids).map_err(|e| ctx(&format!("{e:?}")))?;
                    let (gone, keep): (Vec<F>, Vec<F>) = facts.drain(..).partition(|f| ids.contains(&f.id));
                    if got != gone.len() { return Err(ctx("delete count")); }
                    facts = keep; trash.extend(gone);
                }
                4 if !trash.is_empty() => {
                    let i = r.below(trash.len());
                    let f = trash.remove(i);
                    m.restore(f.id).map_err(|e| ctx(&format!("{e:?}")))?;
                    if !facts.iter().any(|x| norm(&x.text) == norm(&f.text)) { facts.push(f); facts.sort_by_key(|f| f.id); }
                }
                5 if r.below(4) == 0 => { let got = m.empty_trash().map_err(|e| ctx(&format!("{e:?}")))?; if got != trash.len() { return Err(ctx("empty count")); } trash.clear(); }
                _ => { // search by one word of a random text
                    let t = r.pick(TEXTS);
                    let w: Vec<&str> = t.split_whitespace().collect();
                    let q = w[r.below(w.len())];
                    let got: Vec<u64> = { let mut v: Vec<u64> = m.search(q).map_err(|e| ctx(&format!("{e:?}")))?.iter().map(|f| f.id).collect(); v.sort(); v };
                    let qn = norm(q);
                    let want: Vec<u64> = { let mut v: Vec<u64> = facts.iter().filter(|f| norm(&f.text).contains(&qn)).map(|f| f.id).collect(); v.sort(); v };
                    if got != want { return Err(ctx(&format!("search {q}: got {got:?} want {want:?}"))); }
                }
            }
            // the whole file always equals the model
            let all: Vec<(u64, String, String)> = { let mut v: Vec<_> = m.search("").unwrap().into_iter().map(|f| (f.id, f.group, f.text)).collect(); v.sort(); v };
            let want: Vec<(u64, String, String)> = facts.iter().map(|f| (f.id, f.group.clone(), f.text.clone())).collect();
            if all != want { return Err(ctx(&format!("state differs:\n got {all:?}\n want {want:?}"))); }
        }
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }
    Ok(())
}

#[test]
fn generator_sample() { run(1, 2_000, 30).unwrap(); }

#[test]
#[ignore]
fn generator_main_and_held_out() { run(10_000, 10_000, 30).unwrap(); run(800_000, 10_000, 30).unwrap(); }

// ---------- secrets ----------

fn luhn_card(r: &mut R) -> String {
    let len = [13, 15, 16, 16, 16, 19][r.below(6)];
    let mut d: Vec<u32> = (0..len - 1).map(|_| r.below(10) as u32).collect();
    d[0] = [3, 4, 5, 6][r.below(4)];
    let sum: u32 = d.iter().rev().enumerate().map(|(i, &v)| if i % 2 == 0 { let x = v * 2; if x > 9 { x - 9 } else { x } } else { v }).sum();
    d.push((10 - sum % 10) % 10);
    let s: String = d.iter().map(|v| char::from(b'0' + *v as u8)).collect();
    s
}

#[test]
fn secrets_generator() {
    let mut r = seed(5);
    let mut refused_bad = 0;
    let n = 5_000;
    for _ in 0..n {
        // must be refused
        let card = luhn_card(&mut r);
        let shown = match r.below(4) {
            0 => card.clone(),
            1 => card.as_bytes().chunks(4).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join(" "),
            2 => card.as_bytes().chunks(4).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join("-"),
            _ => card.chars().map(|c| char::from_u32(0x0660 + (c as u32 - '0' as u32)).unwrap()).collect(),
        };
        let bad = [
            format!("{} {shown}", r.pick(&["my card", "كارت البنك", "Visa", "رقم الفيزا"])),
            format!("{} {}", r.pick(&["the password is", "كلمة السر", "الباسورد", "pin", "OTP code", "api key:"]), r.pick(&["Nile2026", "١٢٣٤", "abc"])),
            format!("key {}", (0..32).map(|i| if i % 3 == 0 { char::from(b'0' + r.below(10) as u8) } else { char::from(b'a' + r.below(26) as u8) }).collect::<String>()),
        ];
        for b in &bad { if secret_kind(b).is_some() { refused_bad += 1 } else { panic!("not refused: {b}") } }
        // must NOT be refused
        let ok = [
            format!("Hassan's phone 01{}{}", r.pick(&["0", "1", "2", "5"]), (0..8).map(|_| char::from(b'0' + r.below(10) as u8)).collect::<String>()),
            format!("Day rate {} KWD", 100 + r.below(5000)),
            format!("Plate {} ق ط ع", 1000 + r.below(9000)),
            format!("Invoice 2026-{:04} due {}/12/2026", r.below(9999), 1 + r.below(28)),
            format!("{} the hotpot restaurant, pinned spot", r.pick(&["Ali likes", "علي بيحب"])),
        ];
        for o in &ok { if secret_kind(o).is_some() { panic!("wrongly refused: {o}") } }
    }
    println!("secrets: refused {refused_bad}/{} bad, wrongly refused 0/{} ok", 3 * n, 5 * n);
}

/// Found by the PC typing generator (2026-12-12): a card number next to other numbers was not seen as a card.
#[test]
fn card_next_to_other_numbers() {
    use superapp_desktop_lib::memory_store::secret_kind;
    for t in ["arrive at 169:30 Invoice INV-2026-291 4111 1111 1111 1111 Delta Steel", "شكرا 4111 1111 1111 1111 61 أوناش", "4111-1111-1111-1111", "٤١١١ ١١١١ ١١١١ ١١١١", "card 4111111111111111 ok"] {
        assert_eq!(secret_kind(t), Some("card"), "{t}");
    }
    for t in ["Invoice INV-2026-0212 · 48,450 EGP", "call 0100 123 4567 at 9:30", "tender 311/2026 closes 20 Dec", "1234 5678 9012 3456"] {
        assert_eq!(secret_kind(t), None, "{t}");
    }
}
