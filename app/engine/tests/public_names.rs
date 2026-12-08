//! A maker or model is public, a person or a private company is not (bug found by the real-engine
//! test, 2026-12-05: the model listed "ليبهير LTM 1100" as a private name and the search stopped to
//! ask Ali). Exact cases + a generator (10,000 + held-out + a 2,500 sample on every run).

use std::collections::HashSet;
use superapp_engine::research::{parse_plan, public_name};
use superapp_engine::rng::Rng;

#[test]
fn makers_and_models_are_public() {
    for n in ["Liebherr", "ليبهير", "شركة ليبهير", "Liebherr LTM 1100", "LTM 1100-4.2", "XCMG QY50K", "تادانو", "GMK5250L", "Tadano cranes", "والليبهير"] {
        assert!(public_name(n), "{n}");
    }
    // the real-engine case (2026-12-05): "rate" from "what is the dollar rate today" is no one's name
    for n in ["rate", "Dollar rate", "سعر الدولار", "الدولار النهارده", "price today"] {
        assert!(public_name(n), "{n}");
    }
    for n in ["Ahmed Hassan", "أحمد حسن", "شركة النيل للنقل", "El Sewedy Contracting", "عم سيد", "Liebherr Ahmed", "Nile Cranes Co", "ابو علي", "Mr Price", "سعر أحمد", "Dollar Hassan"] {
        assert!(!public_name(n), "{n}");
    }
}

#[test]
fn the_real_case_no_longer_stops_the_search() {
    let text = "ابحث في الانترنت: سعر ونش ليبهير LTM 1100 مستعمل";
    let raw = r#"{"understood":"one simple fact or number","route":"search","queries":["1100","مستعمل"],"names":["ليبهير","LTM 1100"],"depth":"speed"}"#;
    let p = parse_plan(raw, text, Some("asked")).unwrap();
    assert!(p.names.is_empty(), "{:?}", p.names);
    let raw = r#"{"route":"search","queries":["سعر ونش LTM 1100"],"names":["ليبهير","أحمد حسن"]}"#;
    let p = parse_plan(raw, "عايز سعر ونش ليبهير LTM 1100 لأحمد حسن", None).unwrap();
    assert_eq!(p.names, vec!["أحمد حسن".to_string()], "a person stays private");
}

const MAKERS: &[&str] = &["Liebherr", "ليبهير", "Tadano", "تادانو", "XCMG", "Sany", "ساني", "Zoomlion", "Grove", "جروف", "Demag", "ديماج", "Terex", "Kato", "Hitachi", "هيتاشي", "Toyota", "تويوتا", "Opel", "اوبل"];
const MODELS: &[&str] = &["LTM 1100", "LTM 1100-4.2", "GMK5250L", "QY50K", "AC 100-4L", "XCA60", "ATF 100G-4", "LTM1030-2.1", "SAC 2200"];
const PEOPLE: &[&str] = &["Ahmed Hassan", "أحمد حسن", "محمد السيد", "Mostafa Kamal", "عم سيد", "ابو علي", "Eng. Tarek", "الحاج محمود", "Sara Adel", "منى"];
const PRIVATE_CO: &[&str] = &["شركة النيل للنقل", "Nile Cranes Co", "El Sewedy Contracting", "مؤسسة الأمل", "شركة الفجر للمقاولات", "Delta Lifting", "مكتب الهندسة", "Adrighem Logistics"];
const COMPANY_WORDS: &[&str] = &["", "شركة ", "company ", ""];

fn pick<'a>(r: &mut Rng, xs: &[&'a str]) -> &'a str { xs[r.range(0, xs.len() as u64 - 1) as usize] }

fn gen(seed: u64, n: usize, hard: bool) -> (usize, usize) {
    let mut r = Rng::new(seed);
    let mut ok = 0;
    let mut shapes = HashSet::new();
    for case in 0..n {
        let kind = r.range(0, 5);
        // random model numbers: family + digits + optional tail ("LTM 1100-4.2", "GMK5250L", "AC 100-4L")
        let fam = pick(&mut r, &["LTM", "GMK", "AC", "QY", "XCA", "ATF", "SAC", "GR", "RT", "CC", "XCT", "STC"]);
        let tail = pick(&mut r, &["", "L", "K", "-4.2", "-5.1", "G-4", "-4L", "L-1", "-2", "E", "KA"]);
        let num = r.range(10, 9999);
        let model = match r.range(0, 2) { 0 => format!("{fam} {num}{tail}"), 1 => format!("{fam}{num}{tail}"), _ => format!("{fam}-{num}{tail}") };
        let first = pick(&mut r, &["Ahmed", "أحمد", "Mohamed", "محمد", "Sayed", "سيد", "Tarek", "طارق", "Mona", "منى", "Hany", "هاني", "Karim", "كريم", "Youssef", "يوسف"]);
        let last = pick(&mut r, &["Hassan", "حسن", "Adel", "عادل", "Kamal", "كمال", "El-Masry", "المصري", "Farouk", "فاروق", "", ""]);
        let title = pick(&mut r, &["", "", "Eng. ", "م. ", "الحاج ", "عم ", "Mr ", "أستاذ "]);
        let co_a = pick(&mut r, &["النيل", "Nile", "الفجر", "Delta", "الأمل", "Sinai", "القاهرة", "Giza", "الهرم", "Red Sea"]);
        let co_t = pick(&mut r, &["شركة {a} للنقل", "{a} Cranes Co", "{a} Contracting", "مؤسسة {a}", "شركة {a} للمقاولات", "{a} Lifting", "مكتب {a} الهندسي", "{a} Logistics"]);
        let (name, public) = match kind {
            0 => (format!("{}{}", pick(&mut r, COMPANY_WORDS), pick(&mut r, MAKERS)), true),
            1 => (if r.chance(30) { pick(&mut r, MODELS).to_string() } else { model.clone() }, true),
            2 => (format!("{} {}", pick(&mut r, MAKERS), model), true),
            5 => {
                // everyday search words only: not a name (found by the real-engine test)
                let ws = ["rate", "price", "dollar", "today", "euro", "news", "سعر", "الدولار", "النهارده", "اليورو", "الجو", "مستعمل", "used", "weather"];
                let k = r.range(1, 3) as usize;
                ((0..k).map(|_| pick(&mut r, &ws)).collect::<Vec<_>>().join(" "), true)
            }
            3 => (if r.chance(20) { pick(&mut r, PEOPLE).to_string() } else { format!("{title}{first} {last}").trim().to_string() }, false),
            _ => (if r.chance(20) { pick(&mut r, PRIVATE_CO).to_string() } else { co_t.replace("{a}", co_a) }, false),
        };
        let mut shown = name.clone();
        let mut shape = format!("k{kind}|{name}");
        if hard {
            if r.chance(25) { shown = shown.to_lowercase(); shape.push_str("|low"); }
            if r.chance(20) { shown = format!("  {shown} "); shape.push_str("|sp"); }
            if r.chance(20) { shown = shown.replace(' ', " \u{200F}"); shape.push_str("|mark"); }
            // (no second "ال" on a word that has one: "الالجو" isn't Arabic; fixed in the generator, 2026-12-05)
            if r.chance(15) && shown.chars().next().is_some_and(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) && !shown.trim().starts_with("ال") { shown = format!("ال{}", shown.trim()); shape.push_str("|al"); }
        }
        // a person's name that happens to sit next to a maker is still private
        let mixed = hard && !public && r.chance(20);
        if mixed { shown = format!("{shown} {}", pick(&mut r, MAKERS)); shape.push_str("|mixed"); }
        // a person's name next to an everyday word ("سعر أحمد", "Dollar Hassan") is still private
        if !public && r.chance(15) { shown = format!("{} {shown}", pick(&mut r, &["سعر", "rate", "price", "النهارده", "used"])); shape.push_str("|every"); }
        let got = public_name(&shown);
        if got == public { ok += 1; } else if seed == 1 && ok + 5 > case { eprintln!("case {case}: {shown:?} want public={public} got {got}"); }
        shapes.insert(shape);
    }
    (ok, shapes.len())
}

fn report(name: &str, n: usize, (ok, shapes): (usize, usize)) {
    println!("{name}: {ok}/{n} ({:.2} %), shapes {shapes} ({:.1} %)", ok as f64 / n as f64 * 100.0, shapes as f64 / n as f64 * 100.0);
    assert_eq!(ok, n, "{name}: every case must be right");
}

#[test]
fn generator_sample_2500() { report("public names (2.5k HARD)", 2_500, gen(1, 2_500, true)); }

#[test]
#[ignore = "full run: cargo test --test public_names -- --ignored --nocapture"]
fn generator_full_10k_and_held_out() {
    report("public names 10k normal", 10_000, gen(2, 10_000, false));
    report("public names 10k HARD", 10_000, gen(2, 10_000, true));
    report("public names held-out HARD", 10_000, gen(0x9A3E_2026, 10_000, true));
}
