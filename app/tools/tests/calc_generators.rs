//! Calculator generator tests. Every case is made from a seed, so a failure can be replayed exactly.
//! The expected answer comes from our own exact fractions (i128), never from fend itself.

use std::collections::HashSet;
use std::time::Duration;
use superapp_tools::calc::{calculate_with_limit, CalcResult};

// ---------- tiny random generator (SplitMix64) ----------
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn range(&mut self, lo: i128, hi: i128) -> i128 {
        lo + (self.next() % ((hi - lo + 1) as u64)) as i128
    }
    fn chance(&mut self, pct: u64) -> bool {
        self.next() % 100 < pct
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[(self.next() % v.len() as u64) as usize]
    }
}

// ---------- exact fractions ----------
#[derive(Clone, Copy, Debug, PartialEq)]
struct Q(i128, i128); // numerator, denominator > 0, reduced

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.max(1)
}
impl Q {
    fn new(n: i128, d: i128) -> Option<Q> {
        if d == 0 {
            return None;
        }
        let g = gcd(n, d);
        let s = if d < 0 { -1 } else { 1 };
        Some(Q(s * n / g, s * d / g))
    }
    fn add(self, o: Q) -> Option<Q> {
        Q::new(
            self.0
                .checked_mul(o.1)?
                .checked_add(o.0.checked_mul(self.1)?)?,
            self.1.checked_mul(o.1)?,
        )
    }
    fn sub(self, o: Q) -> Option<Q> {
        self.add(Q(-o.0, o.1))
    }
    fn mul(self, o: Q) -> Option<Q> {
        Q::new(self.0.checked_mul(o.0)?, self.1.checked_mul(o.1)?)
    }
    fn div(self, o: Q) -> Option<Q> {
        if o.0 == 0 {
            None
        } else {
            Q::new(self.0.checked_mul(o.1)?, self.1.checked_mul(o.0)?)
        }
    }
    fn f64(self) -> f64 {
        self.0 as f64 / self.1 as f64
    }
    /// Exact decimal parse: "-12.5" → -25/2.
    fn parse(s: &str) -> Option<Q> {
        let (neg, s) = match s.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, s),
        };
        let (i, f) = s.split_once('.').unwrap_or((s, ""));
        if i.is_empty() && f.is_empty()
            || !i.chars().chain(f.chars()).all(|c| c.is_ascii_digit())
            || f.len() > 30
        {
            return None;
        }
        let digits = format!("{i}{f}");
        let digits = digits.trim_start_matches('0');
        // Too many digits for i128: unknown (None), never 0. (Oracle bug found on 2026-12-03.)
        let n: i128 = if digits.is_empty() {
            0
        } else {
            digits.parse().ok()?
        };
        let q = Q::new(n, 10i128.checked_pow(f.len() as u32)?)?;
        Some(if neg { Q(-q.0, q.1) } else { q })
    }
}

// ---------- expressions ----------
enum E {
    Num(Q, String),
    Bin(Box<E>, char, Box<E>),
}

fn number(r: &mut Rng, hard: bool) -> E {
    let places = *r.pick(&[0u32, 0, 1, 2, 3]);
    let int = if r.chance(15) {
        r.range(0, 9)
    } else {
        r.range(0, if hard { 9_999_999 } else { 99_999 })
    };
    let frac = if places == 0 {
        0
    } else {
        r.range(0, 10i128.pow(places) - 1)
    };
    let q = Q::new(int * 10i128.pow(places) + frac, 10i128.pow(places)).unwrap();
    let mut int_text = int.to_string();
    if hard && int >= 1_000 && r.chance(50) {
        // thousands commas: 1234567 → 1,234,567
        let d: Vec<char> = int_text.chars().collect();
        let mut s = String::new();
        for (k, c) in d.iter().enumerate() {
            if k > 0 && (d.len() - k).is_multiple_of(3) {
                s.push(',');
            }
            s.push(*c);
        }
        int_text = s;
    }
    let text = if places == 0 {
        int_text
    } else {
        format!("{int_text}.{:0w$}", frac, w = places as usize)
    };
    E::Num(q, text)
}

fn expr(r: &mut Rng, depth: u32, hard: bool) -> E {
    if depth == 0 || r.chance(35) {
        return number(r, hard);
    }
    let op = *r.pick(&['+', '-', '*', '/']);
    E::Bin(
        Box::new(expr(r, depth - 1, hard)),
        op,
        Box::new(expr(r, depth - 1, hard)),
    )
}

fn eval(e: &E) -> Result<Q, &'static str> {
    match e {
        E::Num(q, _) => Ok(*q),
        E::Bin(a, op, b) => {
            let (x, y) = (eval(a)?, eval(b)?);
            match op {
                '+' => x.add(y).ok_or("overflow"),
                '-' => x.sub(y).ok_or("overflow"),
                '*' => x.mul(y).ok_or("overflow"),
                _ => {
                    if y.0 == 0 {
                        Err("div0")
                    } else {
                        x.div(y).ok_or("overflow")
                    }
                }
            }
        }
    }
}

/// Children that are operations always get brackets, so the oracle never depends on precedence.
fn show(e: &E, sp: &str) -> String {
    match e {
        E::Num(_, t) => t.clone(),
        E::Bin(a, op, b) => {
            let side = |x: &E| match x {
                E::Num(..) => show(x, sp),
                _ => format!("({})", show(x, sp)),
            };
            format!("{}{sp}{op}{sp}{}", side(a), side(b))
        }
    }
}

fn to_arabic_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0'..='9' => char::from_u32(0x0660 + (c as u32 - '0' as u32)).unwrap(),
            '.' => '\u{066B}',
            ',' => '\u{066C}',
            _ => c,
        })
        .collect()
}

/// Is `got` the right answer for `want`? Exact answers must be equal; rounded ones must be close.
fn matches(got: &CalcResult, want: Q) -> Result<(), String> {
    if !got.ok {
        return Err(format!(
            "expected {want:?}, got error {} ({})",
            got.error, got.detail
        ));
    }
    let num = got.value.split_whitespace().next().unwrap_or("");
    if got.exact {
        match Q::parse(num) {
            Some(q) if q == want => Ok(()),
            None if num.trim_start_matches('-').len() > 36 => Err("skip-overflow".into()),
            _ => Err(format!(
                "exact answer '{}' ≠ {}/{}",
                got.value, want.0, want.1
            )),
        }
    } else {
        let v: f64 = num
            .parse()
            .map_err(|_| format!("unreadable answer '{}'", got.value))?;
        let w = want.f64();
        if (v - w).abs() <= 1e-9 * w.abs().max(1.0) {
            Ok(())
        } else {
            Err(format!("rounded answer {v} far from {w}"))
        }
    }
}

const LIMIT: Duration = Duration::from_millis(300);

// ---------- one case ----------
fn case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng(seed);
    let kind = if hard { r.range(0, 9) } else { 0 };
    let tag = |s: &str| format!("seed {seed}: {s}");
    match kind {
        // plain arithmetic (also Arabic digits and odd spacing in hard mode)
        0..=2 => {
            let e = expr(&mut r, if hard { 4 } else { 3 }, hard);
            let sp = *r.pick(&[" ", "", "  "]);
            let mut text = show(&e, sp);
            let arabic = hard && r.chance(40);
            if arabic {
                text = to_arabic_digits(&text);
            }
            let got = calculate_with_limit(&text, LIMIT);
            match eval(&e) {
                Err("overflow") => Ok("skip-overflow".into()), // too big for the oracle: counted, not judged
                Err(_) => {
                    if got.error == "divide_by_zero" {
                        Ok(format!("div0/{arabic}"))
                    } else {
                        Err(tag(&format!("'{text}' should divide by zero, got {got:?}")))
                    }
                }
                Ok(q) => match matches(&got, q) {
                    Ok(()) => Ok(format!("arith/{arabic}/{}/{}", text.len() / 8, got.exact)),
                    Err(e) if e == "skip-overflow" => Ok(e),
                    Err(e) => Err(tag(&format!("'{text}': {e}"))),
                },
            }
        }
        // comma that is not a thousands separator → refused
        3 => {
            let text = r
                .pick(&[
                    "1,5 + 1",
                    "12,34 * 2",
                    "1.000,5",
                    "3,1415",
                    "1,00",
                    "1234,567",
                    "2,5 m to ft",
                    "max(1, 2)",
                    "١٬٥ + ١",
                ])
                .to_string();
            let got = calculate_with_limit(&text, LIMIT);
            if got.error == "ambiguous_comma" {
                Ok(format!("comma/{text}"))
            } else {
                Err(tag(&format!(
                    "'{text}' should be refused (comma), got {got:?}"
                )))
            }
        }
        // "X + N%" / "X - N%" → refused; "N% of X" and "X * N%" → exact
        4 => {
            let x = r.range(1, 99_999);
            let n = r.range(1, 99);
            let form = r.range(0, 3);
            let (text, want) = match form {
                0 => (format!("{x} + {n}%"), None),
                1 => (format!("{x}-{n}%"), None),
                2 => (format!("{n}% of {x}"), Q::new(n * x, 100)),
                _ => (format!("{x} * {n}%"), Q::new(n * x, 100)),
            };
            let got = calculate_with_limit(&text, LIMIT);
            match want {
                None => {
                    if got.error == "ambiguous_percent" {
                        Ok(format!("pct-refused/{form}"))
                    } else {
                        Err(tag(&format!(
                            "'{text}' should be refused (percent), got {got:?}"
                        )))
                    }
                }
                Some(q) => matches(&got, q)
                    .map(|_| format!("pct/{form}/{}", got.exact))
                    .map_err(|e| tag(&format!("'{text}': {e}"))),
            }
        }
        // missing or extra bracket → refused
        5 => {
            let e = expr(&mut r, 3, false);
            let base = format!("({})", show(&e, " "));
            let text = if r.chance(50) {
                base[..base.len() - 1].to_string()
            } else {
                format!("{base})")
            };
            let got = calculate_with_limit(&text, LIMIT);
            if got.error == "unbalanced" {
                Ok(format!("brackets/{}", text.len() / 10))
            } else {
                Err(tag(&format!(
                    "'{text}' should be refused (brackets), got {got:?}"
                )))
            }
        }
        // unit conversion with exact definitions
        6 | 7 => {
            let length: &[(&str, Q)] = &[
                ("m", Q(1, 1)),
                ("cm", Q(1, 100)),
                ("mm", Q(1, 1000)),
                ("km", Q(1000, 1)),
                ("ft", Q(3048, 10000)),
                ("inch", Q(254, 10000)),
                ("mile", Q(1609344, 1000)),
                ("yd", Q(9144, 10000)),
            ];
            let mass: &[(&str, Q)] = &[
                ("kg", Q(1, 1)),
                ("g", Q(1, 1000)),
                ("t", Q(1000, 1)),
                ("lb", Q(45359237, 100000000)),
            ];
            let table = if r.chance(50) { length } else { mass };
            let (a, fa) = *r.pick(table);
            let (b, fb) = *r.pick(table);
            let E::Num(x, xt) = number(&mut r, false) else {
                unreachable!()
            };
            let text = format!("{xt} {a} to {b}");
            let want = x.mul(fa).and_then(|v| v.div(fb)).unwrap();
            let got = calculate_with_limit(&text, LIMIT);
            matches(&got, want)
                .map(|_| format!("units/{a}/{b}/{}", got.exact))
                .map_err(|e| tag(&format!("'{text}': {e}")))
        }
        // different kinds of unit → refused
        8 => {
            let (a, b) = *r.pick(&[("m", "kg"), ("kg", "ft"), ("t", "km"), ("inch", "lb")]);
            let text = format!("{} {a} + {} {b}", r.range(1, 999), r.range(1, 999));
            let got = calculate_with_limit(&text, LIMIT);
            if got.error == "units_mismatch" {
                Ok(format!("mismatch/{a}/{b}"))
            } else {
                Err(tag(&format!(
                    "'{text}' should be a units mismatch, got {got:?}"
                )))
            }
        }
        // too big to compute / too long to read → stopped, never frozen
        _ => {
            let text = if r.chance(50) {
                format!("{}^{}^{}", r.range(7, 99), r.range(50, 99), r.range(50, 99))
            } else {
                "1+".repeat(600) + "1"
            };
            let started = std::time::Instant::now();
            let got = calculate_with_limit(&text, LIMIT);
            let took = started.elapsed();
            let ok_error = ["too_slow", "too_big", "too_long_input"].contains(&got.error);
            if ok_error && took < Duration::from_secs(2) {
                Ok(format!("stop/{}", got.error))
            } else {
                Err(tag(&format!(
                    "'{}…' should stop quickly, got {} in {took:?}",
                    text.chars().take(12).collect::<String>(),
                    got.error
                )))
            }
        }
    }
}

fn run(name: &str, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize, usize, f64) {
    let (mut pass, mut total, mut skipped) = (0, 0, 0);
    let mut shapes = HashSet::new();
    let mut fails = Vec::new();
    for s in seeds {
        match case(s, s % 2 == 0) {
            Ok(sig) if sig == "skip-overflow" => skipped += 1,
            Ok(sig) => {
                pass += 1;
                total += 1;
                shapes.insert(sig);
            }
            Err(e) => {
                total += 1;
                if fails.len() < 5 || !e.contains("should stop quickly") {
                    fails.push(e);
                }
            }
        }
    }
    let share = shapes.len() as f64 / total.max(1) as f64 * 100.0;
    println!("{name}: {pass}/{total} passed ({:.2} %), {skipped} skipped (too big for the oracle), {} shapes", pass as f64 * 100.0 / total.max(1) as f64, shapes.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    (pass, total, skipped, share)
}

#[test]
fn calc_main_5k() {
    let (p, t, skipped, _) = run("calc main", 1..=5_000);
    assert_eq!(p, t, "not every case passed");
    assert!(skipped * 100 < t, "too many skipped: {skipped}");
}

#[test]
fn calc_held_out_5k() {
    let (p, t, _, _) = run("calc held-out", 900_001..=905_000);
    assert_eq!(p, t, "not every case passed");
}

#[test]
fn calc_sample_every_run() {
    let seed = 5_000_000
        + (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            % 1_000)
            * 1_000;
    let (p, t, _, _) = run("calc sample", seed..=seed + 999);
    assert_eq!(p, t, "not every case passed (seeds {seed}..)");
}

#[test]
fn rounding_known_cases() {
    use superapp_tools::calc::round_fraction as r;
    let cases = [
        ("98218/3", "32739.3333333333"),
        ("137967911006909081/4214176089890", "32739.0000000001"), /* = 32739.000000000088…; fend said 32740 */
        ("1/3", "0.333333333333333"),
        ("-7/2", "-3.5"),
        ("2/3", "0.666666666666667"),
        ("1/300000000000", "0.00000000000333333333333333"),
        ("0", "0"),
        ("123456789012345678901/1", "123456789012346000000"),
        ("-1/7", "-0.142857142857143"),
        ("5/4", "1.25"),
        ("999999999999999999/1000000000000000000", "1"),
        ("1250/1143", "1.09361329833771"),
    ];
    for (inp, want) in cases {
        assert_eq!(r(inp, 15).as_deref(), Some(want), "{inp}");
    }
    for bad in ["", "abc", "1/0", "1/-3", "1.5/2", "--1", "/3"] {
        assert_eq!(r(bad, 15), None, "{bad}");
    }
}

/// Mistakes found by hand get a test, so they can never come back.
#[test]
fn found_by_hand() {
    use superapp_tools::calc::calculate;
    // 2026-12-03: e^(i*pi) came out as "-1 - 4708i/6148914691236517205" instead of being refused.
    for t in ["e^(i*pi)", "sqrt(-4)", "i", "2i + 1", "(-8)^(1/3)"] {
        let r = calculate(t);
        assert!(!r.ok, "{t} should be refused, got {:?}", r.value);
    }
    // Units with digits and real answers must still work.
    for (t, want) in [
        ("3 m * 2 m", "6 m^2"),
        ("1 mi to km", "1.609344 km"),
        ("sin(30 degrees)", "0.5"),
        ("100 choose 3", "161700"),
        ("10!", "3628800"),
    ] {
        assert_eq!(calculate(t).value, want, "{t}");
    }
}
