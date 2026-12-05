//! Ali's M6 note: the AI model reads the money question "like Claude would"; code checks what it read
//! (the amount is really in his words and is one way to read them; the currency is named in the
//! message or the chat). Exact cases, then a generator: 10,000 normal + 10,000 HARD + held-out, and a
//! 2,500 sample on every run. Expected answers are worked out here from how each case was built.

use std::collections::HashSet;
use superapp_tools::money::*;

fn shown(v: &[Frac]) -> Vec<String> {
    v.iter().map(|x| x.show(3)).collect()
}

#[test]
fn exact_readings_and_checks() {
    assert_eq!(
        shown(&readings("1.500", "")),
        vec!["1.500", "1,500.000"],
        "1.5 or 1,500"
    );
    assert_eq!(
        shown(&readings("1,500", "")),
        vec!["1,500.000"],
        "a comma before 3 digits groups thousands"
    );
    assert_eq!(shown(&readings("١٬٥٠٠", "")), vec!["1,500.000"]);
    assert_eq!(shown(&readings("1,5", "")), vec!["1.500"]);
    assert_eq!(shown(&readings("5", " آلاف يورو")), vec!["5,000.000"]);
    assert_eq!(shown(&readings("1.500.000", "")), vec!["1,500,000.000"]);
    assert_eq!(shown(&readings("1.500,50", "")), vec!["1,500.500"]);
    assert!(
        readings("1,50,0", "").is_empty()
            && readings("abc", "").is_empty()
            && readings(".5", "").is_empty()
    );
    // the M6 example: "قطعة الغيار بـ 1.500 يورو" read as 1,500; 1.5 is offered under "Change"
    let (got, others) =
        check_read("قطعة الغيار بـ 1.500 يورو، يعني كام جنيه؟", "1.500", "1500").unwrap();
    assert_eq!(
        (got.show(2), shown(&others)),
        ("1,500.00".into(), vec!["1.500".to_string()])
    );
    assert_eq!(
        check_read("٥ آلاف يورو بكام جنيه", "٥", "5000").map(|x| x.0.show(0)),
        Ok("5,000".into())
    );
    assert_eq!(
        check_read("5,000 EUR to EGP", "5,000", "50000"),
        Err(ReadError::WrongValue)
    );
    assert_eq!(
        check_read("5,000 EUR to EGP", "6,000", "6000"),
        Err(ReadError::NotInText),
        "a made-up amount"
    );
    assert_eq!(
        check_read("1,500 EUR to EGP", "500", "500"),
        Err(ReadError::NotInText),
        "part of a bigger number"
    );
    assert_eq!(
        check_read("15000 EUR to EGP", "500", "500"),
        Err(ReadError::NotInText)
    );
    // currencies: named, by family, by the chat, EGP as the target when "بكام" names none
    assert_eq!(
        check_currency("200 دينار بكام؟", "", "KWD", false),
        Some(vec!["JOD", "BHD"])
    );
    assert_eq!(
        check_currency(
            "وكمان 200 دينار؟",
            "Ali: شغلانة الكويت محتاجة 3 ونش، والدفع بالدينار الكويتي",
            "KWD",
            false
        ),
        Some(vec![])
    );
    assert_eq!(
        check_currency("100 euro to SAR", "", "SAR", true),
        Some(vec![])
    );
    assert_eq!(
        check_currency("100 euro to SAR", "", "GBP", true),
        None,
        "not named anywhere"
    );
    assert_eq!(
        check_currency("100 يورو بكام؟", "", "EGP", true),
        Some(vec![]),
        "Egypt: بكام means pounds"
    );
    assert_eq!(
        check_currency("100 يورو بكام؟", "", "EGP", false),
        None,
        "but not as the source currency"
    );
    assert_eq!(
        check_currency("1 BTC", "", "BTC", false),
        None,
        "unknown code"
    );
}

// ---------------- generator ----------------
struct R(u64);
impl R {
    fn n(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn range(&mut self, lo: u64, hi: u64) -> u64 {
        lo + self.n() % (hi - lo + 1)
    }
    fn chance(&mut self, p: u64) -> bool {
        self.range(1, 100) <= p
    }
    fn pick<'a, T: ?Sized>(&mut self, xs: &'a [&'a T]) -> &'a T {
        xs[self.range(0, xs.len() as u64 - 1) as usize]
    }
}
fn eastern(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0'..='9' => char::from_u32('٠' as u32 + (c as u32 - '0' as u32)).unwrap(),
            ',' => '٬',
            '.' => '٫',
            _ => c,
        })
        .collect()
}
fn group(n: u64, sep: char) -> String {
    let s = n.to_string();
    let mut o = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            o.push(sep);
        }
        o.push(ch);
    }
    o
}
/// value in thousandths (so 1.5 and 12.345 are whole numbers here: separate maths from the code)
fn milli(f: &Frac) -> Option<i128> {
    let n: i128 = f.n.to_string().parse().ok()?;
    let d: i128 = f.d.to_string().parse().ok()?;
    (n * 1000 % d == 0).then(|| n * 1000 / d)
}

const CUR: &[(&str, &[&str], &[&str])] = &[
    ("EUR", &["EUR", "euro", "€"], &["يورو"]),
    ("USD", &["USD", "dollars", "$"], &["دولار"]),
    ("SAR", &["SAR", "Saudi riyal"], &["ريال سعودي"]),
    ("KWD", &["Kuwaiti dinar", "KWD"], &["دينار كويتي"]),
    ("GBP", &["GBP", "pound sterling"], &["جنيه استرليني"]),
    ("AED", &["AED", "dirham"], &["درهم"]),
    ("JOD", &["Jordanian dinar"], &["دينار اردني"]),
    ("CNY", &["yuan"], &["يوان"]),
    ("TRY", &["Turkish lira"], &["ليرة تركية"]),
];

fn gen(seed: u64, n: usize, hard: bool) -> (usize, usize) {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let (mut ok, mut shapes) = (0, HashSet::new());
    for case in 0..n {
        let ar = r.chance(55);
        // ---- the amount Ali writes, and every value it can mean (worked out from how it was built) ----
        let whole = match r.range(0, 3) {
            0 => r.range(1, 999),
            1 => r.range(1_000, 99_999),
            2 => r.range(100_000, 9_999_999),
            _ => r.range(1, 20),
        };
        let cents = if r.chance(30) { r.range(1, 99) } else { 0 };
        let style = r.range(0, 4);
        let (text_amt, mut means, after): (String, Vec<i128>, &str) = match style {
            0 => (
                if cents > 0 {
                    format!("{whole}.{cents:02}")
                } else {
                    whole.to_string()
                },
                vec![whole as i128 * 1000 + cents as i128 * 10],
                "",
            ),
            1 => (
                if cents > 0 {
                    format!("{}.{cents:02}", group(whole, ','))
                } else {
                    group(whole, ',')
                },
                vec![whole as i128 * 1000 + cents as i128 * 10],
                "",
            ),
            2 => {
                // European: dots group thousands, comma for decimals
                let t = if cents > 0 {
                    format!("{},{cents:02}", group(whole, '.'))
                } else {
                    group(whole, '.')
                };
                let mut m = vec![whole as i128 * 1000 + cents as i128 * 10];
                // exactly one dot and no decimals: also 1.5-style (the two-way case)
                if cents == 0 && t.matches('.').count() == 1 {
                    m.push(whole as i128);
                }
                (t, m, "")
            }
            3 => {
                let w = r.range(1, 99);
                let (word, mul) = *r.pick(
                    &[
                        &("آلاف", 1000u64),
                        &("الف", 1000),
                        &("k", 1000),
                        &("thousand", 1000),
                        &("مليون", 1_000_000),
                        &("million", 1_000_000),
                    ][..],
                );
                (w.to_string(), vec![(w * mul) as i128 * 1000], word)
            }
            _ => {
                let t = if cents > 0 {
                    format!("{}.{cents:02}", group(whole, ','))
                } else {
                    group(whole, ',')
                };
                (
                    eastern(&t),
                    vec![whole as i128 * 1000 + cents as i128 * 10],
                    "",
                )
            }
        };
        means.sort();
        let (from, fw_en, fw_ar) = *r.pick(&CUR.iter().collect::<Vec<_>>()[..]);
        let fw = if ar { r.pick(fw_ar) } else { r.pick(fw_en) };
        let tgt = if ar {
            r.pick(&["بكام جنيه", "يعني كام بالجنيه", "بكام؟", "بالمصري كام"])
        } else {
            r.pick(&[
                "to EGP",
                "in Egyptian pounds",
                "how much in EGP",
                "in pounds?",
            ])
        };
        let mult = if after.is_empty() {
            String::new()
        } else {
            format!(" {after}")
        };
        let sym = fw.chars().count() == 1;
        let tpl = r.range(0, 2);
        let mut msg = match (ar, tpl, sym) {
            (_, _, true) => format!("{fw}{text_amt}{mult} {tgt}"),
            (true, 0, _) => format!("{text_amt}{mult} {fw} {tgt}"),
            (true, 1, _) => format!("عايز اعرف {text_amt}{mult} {fw} {tgt}"),
            (true, _, _) => format!("قطعة الغيار بـ {text_amt}{mult} {fw}، {tgt}"),
            (false, 0, _) => format!("{text_amt}{mult} {fw} {tgt}"),
            (false, 1, _) => format!("The spare part is {text_amt}{mult} {fw}, {tgt}"),
            (false, _, _) => format!("how much is {text_amt}{mult} {fw} {tgt}"),
        };
        let mut shape = vec![
            format!("{ar}"),
            format!("s{style}"),
            format!("c{}", cents > 0),
            fw.to_string(),
            tgt.to_string(),
            format!("t{tpl}"),
            format!("d{}", text_amt.chars().count()),
            after.to_string(),
        ];
        if hard {
            if r.chance(25) {
                msg = msg.replace(' ', "  ");
                shape.push("sp".into());
            }
            if r.chance(20) {
                msg = format!("\u{200F}{msg}\n");
                shape.push("rlm".into());
            }
            if r.chance(15) {
                msg = format!("{msg} 🏗️");
                shape.push("emoji".into());
            }
            if r.chance(15) && style != 4 {
                msg = msg.replacen(&text_amt, &eastern(&text_amt), 1);
                shape.push("east".into());
            }
            if r.chance(10) {
                msg = format!("{msg} (urgent)");
                shape.push("tail".into());
            }
        }
        // ---- what the "model" says it read: right, the other way, wrong, made up, or a piece ----
        let kind = r.range(0, 4);
        let as_plain = |m: i128| {
            if m % 1000 == 0 {
                (m / 1000).to_string()
            } else {
                format!("{}.{:03}", m / 1000, m % 1000)
                    .trim_end_matches('0')
                    .to_string()
            }
        };
        let (said_text, said, want): (String, String, Result<i128, ReadError>) = match kind {
            0 => {
                let m = means[r.range(0, means.len() as u64 - 1) as usize];
                (text_amt.clone(), as_plain(m), Ok(m))
            }
            1 => {
                let m = *r.pick(
                    &[
                        &(means[0] * 10),
                        &(means[0] + 1000),
                        &(means[means.len() - 1] * 100),
                    ][..],
                );
                (
                    text_amt.clone(),
                    as_plain(m),
                    if means.contains(&m) {
                        Ok(m)
                    } else {
                        Err(ReadError::WrongValue)
                    },
                )
            }
            2 => {
                let fake = (r.range(1, 9) * 111_111 + 7).to_string();
                (fake.clone(), fake, Err(ReadError::NotInText))
            }
            3 if text_amt.chars().count() >= 5 && text_amt.contains([',', '.', '٬', '٫']) => {
                // the part after the first separator ("500" from "1,500"): glued to digits, so not alone
                let piece: String = text_amt
                    .chars()
                    .skip_while(|c| !matches!(c, ',' | '.' | '٬' | '٫'))
                    .skip(1)
                    .take_while(|c| c.is_numeric())
                    .collect();
                (
                    piece.clone(),
                    piece
                        .chars()
                        .map(|c| {
                            c.to_digit(10)
                                .map_or(c, |d| char::from_digit(d, 10).unwrap())
                        })
                        .collect(),
                    Err(ReadError::NotInText),
                )
            }
            _ => {
                let m = means[0];
                (text_amt.clone(), as_plain(m), Ok(m))
            }
        };
        shape.push(format!("k{kind}"));
        let got = check_read(&msg, &said_text, &said).map(|(c, others)| {
            (
                milli(&c).unwrap_or(-1),
                others.iter().filter_map(milli).collect::<Vec<_>>(),
            )
        });
        let good = match (&got, &want) {
            (Ok((c, others)), Ok(w)) => {
                c == w && {
                    let mut all = others.clone();
                    all.push(*c);
                    all.sort();
                    all == means
                }
            }
            (Err(e), Err(w)) => e == w,
            _ => false,
        };
        // ---- the currency: named, a family word, or one never said ----
        let ck = r.range(0, 2);
        let (pick_code, cwant) = match ck {
            0 => (from, true),
            1 => ("EGP", true),
            _ => {
                let other = CUR
                    .iter()
                    .map(|c| c.0)
                    .find(|c| {
                        *c != from
                            && !msg.contains(c)
                            && !(from == "JOD" && *c == "KWD")
                            && !(from == "KWD" && *c == "JOD")
                    })
                    .unwrap();
                (other, false)
            }
        };
        let cgot = check_currency(&msg, "", pick_code, ck == 1).is_some();
        let cgood = cgot == cwant;
        shape.push(format!("c{ck}"));
        if good && cgood {
            ok += 1;
        } else if seed == 1 && ok + 6 > case {
            eprintln!("case {case}: {msg:?} said {said_text:?}={said} got {got:?} want {want:?} means {means:?}; currency {pick_code} got {cgot} want {cwant}");
        }
        shapes.insert(shape.join("|"));
    }
    (ok, shapes.len())
}

fn report(name: &str, n: usize, (ok, shapes): (usize, usize)) {
    println!(
        "{name}: {ok}/{n} ({:.2} %), shapes {shapes} ({:.1} %)",
        ok as f64 / n as f64 * 100.0,
        shapes as f64 / n as f64 * 100.0
    );
    assert_eq!(ok, n, "{name}: every case must be right");
}

#[test]
fn generator_sample_2500() {
    report("money reading (2.5k HARD)", 2_500, gen(1, 2_500, true));
}

#[test]
#[ignore = "full run: cargo test --test money_reading -- --ignored --nocapture"]
fn generator_full_10k_and_held_out() {
    report("money reading 10k normal", 10_000, gen(2, 10_000, false));
    report("money reading 10k HARD", 10_000, gen(2, 10_000, true));
    report(
        "money reading held-out HARD",
        10_000,
        gen(0x51D_2026, 10_000, true),
    );
}
