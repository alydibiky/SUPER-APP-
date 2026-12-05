//! Money with Ali's rates: exact cases, then a generator (10,000 normal + 10,000 HARD + held-out,
//! and a 2,500 sample on every run). The expected value is worked out here with plain i128 integer
//! maths, separately from the code under test.

use std::collections::HashSet;
use superapp_tools::money::*;

fn rate(f: &str, t: &str, r: &str, d: &str) -> Rate {
    Rate {
        from: f.into(),
        to: t.into(),
        rate: r.into(),
        day: d.into(),
        source: "NBE".into(),
    }
}

#[test]
fn exact_cases() {
    let rates = vec![
        rate("EUR", "EGP", "52.75", "2026-12-01"),
        rate("EUR", "EGP", "53.10", "2026-12-04"),
        rate("USD", "EGP", "48.55", "2026-12-04"),
        rate("SAR", "EGP", "12.94", "2026-12-02"),
    ];
    let a = parse_ask("5,000 EUR to EGP").unwrap().unwrap();
    assert_eq!((a.from, a.to), ("EUR", "EGP"));
    let c = convert(&a.amount, a.from, a.to, &rates).unwrap();
    assert_eq!(c.value, "265,500.00", "newest EUR rate (53.10) wins");
    assert_eq!(c.used, vec![(1, false)]);
    // the other way: 1 ÷ 48.55
    let c = convert(&parse_decimal("1000").unwrap(), "EGP", "USD", &rates).unwrap();
    assert_eq!(
        (c.value.as_str(), c.used.clone()),
        ("20.60", vec![(2, true)])
    );
    // through EGP: EUR → EGP → SAR = 100 × 53.10 ÷ 12.94 = 410.355…
    let c = convert(&parse_decimal("100").unwrap(), "EUR", "SAR", &rates).unwrap();
    assert_eq!(
        (c.value.as_str(), c.used.clone()),
        ("410.36", vec![(1, false), (3, true)])
    );
    assert_eq!(
        convert(&parse_decimal("1").unwrap(), "EUR", "CNY", &rates),
        Err(MoneyError::NoRate {
            from: "EUR".into(),
            to: "CNY".into()
        })
    );
    assert_eq!(
        convert(
            &parse_decimal("1").unwrap(),
            "EUR",
            "GBP",
            &[rate("EUR", "GBP", "0", "2026-12-01")]
        ),
        Err(MoneyError::BadRate(0))
    );
    // both ways possible: through EGP first (Ali's own money), then USD
    let both = vec![
        rate("EUR", "USD", "1.08", "2026-12-04"),
        rate("USD", "SAR", "3.75", "2026-12-04"),
        rate("EUR", "EGP", "53.10", "2026-12-04"),
        rate("SAR", "EGP", "12.94", "2026-12-04"),
    ];
    let c = convert(&parse_decimal("100").unwrap(), "EUR", "SAR", &both).unwrap();
    assert_eq!(
        (c.value.as_str(), c.used.clone()),
        ("410.36", vec![(2, false), (3, true)]),
        "via EGP, not via USD (405.00)"
    );
    // Arabic
    let a = parse_ask("٥ آلاف يورو بكام جنيه؟").unwrap().unwrap();
    assert_eq!(
        (a.from, a.to, a.amount.clone()),
        ("EUR", "EGP", parse_decimal("5000").unwrap())
    );
    let a = parse_ask("حول 300 ريال لجنيه").unwrap().unwrap();
    assert_eq!((a.from, a.to), ("SAR", "EGP"));
    let a = parse_ask("$1,250.50 in EGP").unwrap().unwrap();
    assert_eq!(
        (a.from, a.amount.clone()),
        ("USD", parse_decimal("1250.50").unwrap())
    );
    assert_eq!(
        parse_ask("الجنيه الاسترليني بكام جنيه؟ 10 استرليني").map(|r| r.map(|a| (a.from, a.to))),
        Some(Ok(("GBP", "EGP")))
    );
    // asked back, never guessed
    assert_eq!(
        parse_ask("1.500 euro to egp"),
        Some(Err(AskError::AmbiguousNumber("1.500".into())))
    );
    assert!(matches!(
        parse_ask("500 دينار بكام جنيه"),
        Some(Err(AskError::AmbiguousCurrency(_)))
    ));
    assert_eq!(
        parse_ask("500 دولار بكام؟"),
        Some(Err(AskError::NoTarget("USD")))
    );
    // not money questions
    for t in [
        "I paid the driver yesterday",
        "the crane lifts 100 t to 40 m",
        "اكتبلي ايميل للعميل",
        "500 + 300",
    ] {
        assert_eq!(parse_ask(t), None, "{t}");
    }
    // rounding: half away from zero, the currency's own decimals (KWD has 3)
    assert_eq!(parse_decimal("2.0050").unwrap().show(2), "2.01");
    assert_eq!(
        parse_decimal("2.005"),
        Err("ambiguous_number"),
        "2.005 or 2,005? asked"
    );
    assert_eq!(
        parse_decimal("1234567.8915").unwrap().show(3),
        "1,234,567.892"
    );
}

// ---------- generator ----------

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

const CODES: &[&str] = &["EGP", "USD", "EUR", "SAR", "AED", "GBP", "KWD", "CNY"];
fn places(c: &str) -> u32 {
    if c == "KWD" {
        3
    } else {
        2
    }
}
fn words(c: &str, ar: bool) -> &'static [&'static str] {
    match (c, ar) {
        ("EGP", false) => &["EGP", "LE", "Egyptian pounds", "pounds"],
        ("EGP", true) => &["جنيه", "جنيه مصري", "ج.م", "جنيهات"],
        ("USD", false) => &["USD", "dollars", "US dollars", "$"],
        ("USD", true) => &["دولار", "دولار امريكي", "دولارات"],
        ("EUR", false) => &["EUR", "euro", "euros", "€"],
        ("EUR", true) => &["يورو"],
        ("SAR", false) => &["SAR", "Saudi riyal", "riyals"],
        ("SAR", true) => &["ريال", "ريال سعودي"],
        ("AED", false) => &["AED", "dirhams"],
        ("AED", true) => &["درهم", "درهم اماراتي"],
        ("GBP", false) => &["GBP", "pound sterling", "£"],
        ("GBP", true) => &["استرليني", "جنيه استرليني"],
        ("KWD", false) => &["KWD", "Kuwaiti dinar"],
        ("KWD", true) => &["دينار كويتي"],
        (_, false) => &["CNY", "yuan", "RMB"],
        (_, true) => &["يوان"],
    }
}

fn eastern(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_digit() {
                char::from_u32('٠' as u32 + (c as u32 - '0' as u32)).unwrap()
            } else {
                c
            }
        })
        .collect()
}
fn commas(int: u128) -> String {
    let s = int.to_string();
    let mut o = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            o.push(',');
        }
        o.push(ch);
    }
    o
}

/// n/d rounded half away from zero to `p` places, shown with commas (n, d > 0).
fn show(n: u128, d: u128, p: u32) -> String {
    let ten = 10u128.pow(p);
    let q = (2 * n * ten + d) / (2 * d);
    let (i, f) = (q / ten, q % ten);
    if p == 0 {
        commas(i)
    } else {
        format!("{}.{:0w$}", commas(i), f, w = p as usize)
    }
}

/// The path the rules choose (direct newest → opposite newest → via EGP → via USD); arithmetic is separate.
fn choose(
    from: &str,
    to: &str,
    rates: &[(String, String, u128, u32, String)],
) -> Option<Vec<(usize, bool)>> {
    let step = |a: &str, b: &str| -> Option<(usize, bool)> {
        let newest = |f: &str, t: &str| {
            rates
                .iter()
                .enumerate()
                .filter(|(_, r)| r.0 == f && r.1 == t)
                .max_by(|x, y| x.1 .4.cmp(&y.1 .4).then(x.0.cmp(&y.0)))
                .map(|(i, _)| i)
        };
        newest(a, b)
            .map(|i| (i, false))
            .or_else(|| newest(b, a).map(|i| (i, true)))
    };
    if let Some(s) = step(from, to) {
        return Some(vec![s]);
    }
    for via in ["EGP", "USD"] {
        if via == from || via == to {
            continue;
        }
        if let (Some(a), Some(b)) = (step(from, via), step(via, to)) {
            return Some(vec![a, b]);
        }
    }
    None
}

fn gen(seed: u64, n: usize, hard: bool) -> (usize, usize) {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut ok = 0;
    let mut shapes = HashSet::new();
    for case in 0..n {
        let mut shape: Vec<String> = Vec::new();
        // Ali's list: 0–6 rates, values with 2–4 decimals (scale 10^4)
        let k = r.range(0, 6) as usize;
        let mut rates: Vec<(String, String, u128, u32, String)> = Vec::new();
        for _ in 0..k {
            let f = r.pick(CODES).to_string();
            let mut t = r.pick(CODES).to_string();
            while t == f {
                t = r.pick(CODES).to_string();
            }
            let v = r.range(1, 9_999_999) as u128; // /10^4 → 0.0001 … 999.9999
            let day = r.range(1, 28) as u32;
            rates.push((f, t, v, day, format!("2026-11-{day:02}")));
        }
        let list: Vec<Rate> = rates
            .iter()
            .map(|x| Rate {
                from: x.0.clone(),
                to: x.1.clone(),
                rate: format!("{}.{:04}", x.2 / 10_000, x.2 % 10_000),
                day: x.4.clone(),
                source: "Ali".into(),
            })
            .collect();
        // the question
        let from = r.pick(CODES);
        let mut to = r.pick(CODES);
        while to == from {
            to = r.pick(CODES);
        }
        let cents = if r.chance(30) {
            r.range(1, 999) as u128 * 1000 * 100
        } else {
            r.range(1, 99_999_999) as u128
        }; // amount × 100
        let ar = r.chance(50);
        let (int, frac) = (cents / 100, cents % 100);
        let mut num = match r.range(0, 3) {
            0 if int >= 1000 => commas(int),
            1 if int % 1000 == 0 && frac == 0 && int >= 1000 => format!(
                "{} {}",
                int / 1000,
                if ar {
                    r.pick(&["الف", "آلاف", "ألف"])
                } else {
                    r.pick(&["thousand", "k"])
                }
            ),
            _ => int.to_string(),
        };
        if frac != 0 && !num.contains(' ') {
            num = format!("{num}.{frac:02}");
        }
        shape.push(format!("n{}{}", num.contains(','), num.contains(' ')));
        if hard && r.chance(35) {
            num = eastern(&num);
            shape.push("east".into());
        }
        let fw = r.pick(words(from, ar));
        let tw = r.pick(words(to, ar));
        let sign_first = matches!(fw, "$" | "€" | "£") && r.chance(70);
        let amount = if sign_first {
            format!("{fw}{num}")
        } else {
            format!("{num} {fw}")
        };
        let tpl = if ar {
            r.pick(&[
                "{a} بكام {t}",
                "حول {a} لل{t}",
                "{a} يعني كام {t}",
                "كام {t} في {a}",
                "عايز اعرف {a} بكام {t}",
                "{a} = كام {t}",
            ])
        } else {
            r.pick(&[
                "{a} to {t}",
                "convert {a} to {t}",
                "how much is {a} in {t}",
                "{a} in {t}?",
                "what's {a} in {t}",
                "{a} = ? {t}",
            ])
        };
        let mut q = tpl.replace("{a}", &amount).replace("{t}", tw);
        // "لل{t}" only works before an Arabic word
        if q.contains("لل") && !tw.starts_with(|c: char| ('\u{0600}'..='\u{06FF}').contains(&c)) {
            q = q.replace("لل", "لـ ");
        }
        shape.push(format!("{tpl}|{fw}|{tw}|{from}{to}|k{k}"));
        if hard {
            if r.chance(25) {
                q = q.replace(' ', "  ");
                shape.push("sp".into());
            }
            if r.chance(25) {
                q = q.replace(' ', " \u{200F}");
                shape.push("mark".into());
            }
            if r.chance(20) {
                q = format!("{q} {}", r.pick(&["🙏", "؟", "?", "لو سمحت"]));
                shape.push("tail".into());
            }
            if r.chance(25) {
                q = q.to_uppercase();
                shape.push("caps".into());
            }
        }
        // expected
        let want = choose(from, to, &rates).map(|path| {
            let (mut n, mut d) = (cents, 100u128);
            for (i, back) in &path {
                if *back {
                    n *= 10_000;
                    d *= rates[*i].2;
                } else {
                    n *= rates[*i].2;
                    d *= 10_000;
                }
            }
            (show(n, d, places(to)), path)
        });
        let got = match parse_ask(&q) {
            Some(Ok(a)) if a.from == from && a.to == to => {
                match convert(&a.amount, a.from, a.to, &list) {
                    Ok(c) => Some(Ok((c.value, c.used))),
                    Err(MoneyError::NoRate { .. }) => Some(Err(())),
                    Err(_) => None,
                }
            }
            _ => None,
        };
        let right = match (&want, &got) {
            (Some(w), Some(Ok(g))) => *w == *g,
            (None, Some(Err(()))) => true,
            _ => false,
        };
        if right {
            ok += 1;
        } else if seed == 1 && ok + 5 > case {
            eprintln!("case {case}: {q:?}\n  parsed {:?}\n  want {want:?}\n  got {got:?}\n  rates {rates:?}", parse_ask(&q));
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
    report("money (2.5k HARD)", 2_500, gen(1, 2_500, true));
}

#[test]
#[ignore = "full run: cargo test --test money_generators -- --ignored --nocapture"]
fn generator_full_10k_and_held_out() {
    report("money 10k normal", 10_000, gen(2, 10_000, false));
    report("money 10k HARD", 10_000, gen(2, 10_000, true));
    report(
        "money held-out HARD",
        10_000,
        gen(0x5EED_2026, 10_000, true),
    );
}
