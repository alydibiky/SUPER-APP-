//! Unit conversion generator tests (Egyptian units, Arabic unit words, which-ton). Each case comes from a seed.
//! The expected answer comes from our own exact fractions (i128) and exact unit factors, never from fend.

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

fn to_arabic_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0'..='9' => char::from_u32(0x0660 + (c as u32 - '0' as u32)).unwrap(),
            '.' => '\u{066B}',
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

// ---------- units: exact factors to the base unit of each kind ----------
struct U {
    out: &'static [&'static str],
    en: &'static [&'static str],
    ar: &'static [&'static str],
    f: (i128, i128),
}
const fn u(
    out: &'static [&'static str],
    en: &'static [&'static str],
    ar: &'static [&'static str],
    n: i128,
    d: i128,
) -> U {
    U {
        out,
        en,
        ar,
        f: (n, d),
    }
}
const LB: (i128, i128) = (45_359_237, 100_000_000); // 1 lb = 0.45359237 kg exactly (1959 agreement)

// area in m²: feddan 4200, qirat 175 (= feddan/24), sahm 175/24 (= qirat/24): Egyptian land sales today.
const AREA: &[U] = &[
    u(
        &["m^2"],
        &["m^2", "m²"],
        &["متر مربع", "م٢", "م2", "أمتار مربعة"],
        1,
        1,
    ),
    u(
        &["feddan", "feddans"],
        &["feddan", "feddans"],
        &["فدان", "فدادين", "أفدنة"],
        4200,
        1,
    ),
    u(
        &["qirat", "qirats"],
        &["qirat", "qirats"],
        &["قيراط", "قراريط"],
        175,
        1,
    ),
    u(
        &["sahm", "sahms"],
        &["sahm", "sahms"],
        &["سهم", "أسهم"],
        175,
        24,
    ),
    u(
        &["hectare", "hectares"],
        &["hectare", "hectares"],
        &["هكتار"],
        10_000,
        1,
    ),
    u(
        &["acre", "acres"],
        &["acre", "acres"],
        &[],
        40_468_564_224,
        10_000_000,
    ),
    u(&["cm^2"], &["cm^2"], &["سم مربع", "سم٢"], 1, 10_000),
    u(&["km^2"], &["km^2"], &["كيلومتر مربع"], 1_000_000, 1),
];
const MASS: &[U] = &[
    u(&["kg"], &["kg"], &["كيلوجرام", "كجم", "كيلوغرام"], 1, 1),
    u(&["g"], &["g"], &["جرام", "جم", "غرام"], 1, 1000),
    u(&["mg"], &["mg"], &["ملليجرام", "مجم"], 1, 1_000_000),
    // "t" in the answer only when "t" was asked: correct (test expectation fixed openly, 2026-12-03)
    u(
        &["tonne", "tonnes", "t"],
        &["tonne", "tonnes", "metric ton", "metric tons", "t"],
        &["طن", "أطنان"],
        1000,
        1,
    ),
    u(&["lb", "lbs"], &["lb"], &[], LB.0, LB.1),
    u(
        &["short_ton", "short_tons"],
        &["short ton", "short tons"],
        &[],
        2000 * LB.0,
        LB.1,
    ),
    u(
        &["long_ton", "long_tons"],
        &["long ton", "long tons"],
        &[],
        2240 * LB.0,
        LB.1,
    ),
];
const LENGTH: &[U] = &[
    u(&["m"], &["m"], &["متر", "م", "أمتار"], 1, 1),
    u(&["cm"], &["cm"], &["سم", "سنتيمتر", "سنتي"], 1, 100),
    u(&["mm"], &["mm"], &["مم", "ملليمتر"], 1, 1000),
    u(&["km"], &["km"], &["كيلومتر"], 1000, 1),
    u(&["ft"], &["ft"], &[], 3048, 10_000),
    u(
        &["mi", "mile", "miles"],
        &["mile", "miles"],
        &[],
        1_609_344,
        1000,
    ),
];
const VOLUME: &[U] = &[
    u(&["L", "l"], &["L"], &["لتر", "لترات"], 1, 1),
    u(&["mL", "ml"], &["mL"], &["مل", "ملليلتر"], 1, 1000),
    u(&["m^3"], &["m^3", "m³"], &["متر مكعب", "م٣"], 1000, 1),
];
const TIME: &[U] = &[
    u(
        &["s", "second", "seconds"],
        &["seconds"],
        &["ثانية", "ثواني"],
        1,
        1,
    ),
    u(
        &["min", "minute", "minutes"],
        &["minutes"],
        &["دقيقة", "دقائق", "دقايق"],
        60,
        1,
    ),
    u(
        &["h", "hour", "hours"],
        &["hours"],
        &["ساعة", "ساعات"],
        3600,
        1,
    ),
    u(&["day", "days"], &["days"], &["يوم", "أيام"], 86_400, 1),
    u(
        &["week", "weeks"],
        &["weeks"],
        &["أسبوع", "أسابيع"],
        604_800,
        1,
    ),
];
const KINDS: &[(&str, &[U])] = &[
    ("area", AREA),
    ("mass", MASS),
    ("length", LENGTH),
    ("volume", VOLUME),
    ("time", TIME),
];

/// A random amount as text, with its exact value.
fn amount(r: &mut Rng) -> (String, Q) {
    let top = if r.chance(20) { 999_999 } else { 999 };
    let int = r.range(0, top);
    let decimals = r.range(0, 3) as u32;
    let frac = if decimals == 0 {
        0
    } else {
        r.range(0, 10i128.pow(decimals) - 1)
    };
    let text = if decimals == 0 {
        int.to_string()
    } else {
        format!("{int}.{frac:0w$}", w = decimals as usize)
    };
    (text.clone(), Q::parse(&text).unwrap())
}

/// HARD noise on Arabic words: short vowels, alef/taa-marbuta spelling variants.
fn arabic_noise(r: &mut Rng, w: &str) -> String {
    let mut s: String = w
        .chars()
        .map(|c| match c {
            'أ' if r.chance(40) => 'ا',
            'ة' if r.chance(40) => 'ه',
            _ => c,
        })
        .collect();
    if r.chance(25) && s.chars().count() > 1 {
        let mut it: Vec<char> = s.chars().collect();
        it.insert(
            1,
            *r.pick(&['\u{064E}', '\u{064F}', '\u{0650}', '\u{0651}', '\u{0652}']),
        ); // a short vowel
        s = it.into_iter().collect();
    }
    s
}

/// The unit as written: English or Arabic, as a source ("50 طن") or target ("بالطن", "إلى طن", "to t").
fn unit_text(r: &mut Rng, unit: &U, arabic: bool, target: bool, hard: bool) -> String {
    if !arabic || unit.ar.is_empty() {
        let w = r.pick(unit.en).to_string();
        return if target { format!("to {w}") } else { w };
    }
    let mut w = r.pick(unit.ar).to_string();
    if hard {
        w = arabic_noise(r, &w);
    }
    if !target {
        return w;
    }
    let single = !w.contains(' ')
        && !w
            .chars()
            .any(|c| c.is_ascii_digit() || ('\u{0660}'..='\u{0669}').contains(&c));
    match r.range(0, 3) {
        0 if single => format!("بال{w}"),
        1 if single => format!("ل{w}"),
        2 => format!("إلى {w}"),
        _ => format!("الى {w}"),
    }
}

const LIMIT: Duration = Duration::from_millis(500);

fn case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng(seed);
    let tag = |s: String| format!("seed {seed}: {s}");
    // ~12 % of HARD cases must be refused, with the right reason
    if hard && r.chance(12) {
        let (a, _) = amount(&mut r);
        let (input, want) = match r.range(0, 3) {
            0 => (
                format!("{a} {} to kg", r.pick(&["ton", "tons", "Ton", "TONS"])),
                "ambiguous_ton",
            ),
            1 => (
                format!("{a} {}", r.pick(&["كيلو", "كيلو بالجرام", "طن بالكيلو"])),
                "ambiguous_kilo",
            ),
            2 => {
                let from = *r.pick(&["kg", "طن", "lb"]);
                (
                    format!("{a} {from} to {}", r.pick(&["m^2", "feddan", "L"])),
                    "units_mismatch",
                )
            }
            _ => (
                format!("{a} {} طن", r.pick(&["حاجة", "بتاع", "يعني"])),
                "unknown_word",
            ),
        };
        let got = calculate_with_limit(&input, LIMIT);
        return if !got.ok && got.error == want {
            Ok(format!("refused/{want}"))
        } else {
            Err(tag(format!("{input:?}: want error {want}, got {got:?}")))
        };
    }
    let (kind, units) = *r.pick(KINDS);
    let parts = if r.chance(25) { 2 } else { 1 };
    let mut want = Q(0, 1);
    let mut pieces = Vec::new();
    let mut shape = format!("{kind}/");
    for _ in 0..parts {
        let unit = r.pick(units);
        let arabic = r.chance(50);
        let (mut a, q) = amount(&mut r);
        want = want
            .add(q.mul(Q::new(unit.f.0, unit.f.1).unwrap()).unwrap())
            .ok_or("overflow")
            .map_err(|e| tag(e.into()))?;
        if hard && r.chance(40) {
            a = to_arabic_digits(&a);
        }
        let sp = if hard && r.chance(20) {
            ""
        } else if hard && r.chance(20) {
            "   "
        } else {
            " "
        };
        let t = unit_text(&mut r, unit, arabic, false, hard);
        shape.push_str(&format!("{t}|{}|{}|", sp.len(), a.contains('.')));
        pieces.push(format!("{a}{sp}{t}"));
    }
    let target = r.pick(units);
    let arabic_t = r.chance(50);
    let t = unit_text(&mut r, target, arabic_t, true, hard);
    shape.push_str(&format!(">{t}"));
    let mut input = format!("{} {t}", pieces.join(" + "));
    if hard && r.chance(20) {
        input = format!("\u{200F}{input}\u{200F}");
        shape.push('m');
    }
    let want = want
        .div(Q::new(target.f.0, target.f.1).unwrap())
        .ok_or("overflow")
        .map_err(|e| tag(e.into()))?;
    let got = calculate_with_limit(&input, LIMIT);
    matches(&got, want).map_err(|e| tag(format!("{input:?}: {e}")))?;
    // the answer is in the asked unit
    let unit_out = got.value.split_whitespace().nth(1).unwrap_or("");
    if !target.out.contains(&unit_out) && !(want.0 == 0 && unit_out.is_empty()) {
        return Err(tag(format!(
            "{input:?}: answer '{}' not in {:?}",
            got.value, target.out
        )));
    }
    Ok(shape)
}

fn run(name: &str, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize) {
    let (mut pass, mut total) = (0, 0);
    let mut shapes = HashSet::new();
    let mut fails = Vec::new();
    for s in seeds {
        total += 1;
        match case(s, s % 2 == 0) {
            Ok(sig) => {
                pass += 1;
                shapes.insert(sig);
            }
            Err(e) => {
                if fails.len() < 8 || std::env::var("SHOW_ALL").is_ok() {
                    fails.push(e)
                }
            }
        }
    }
    println!(
        "{name}: {pass}/{total} passed ({:.2} %), {} shapes ({:.0} %)",
        pass as f64 * 100.0 / total as f64,
        shapes.len(),
        shapes.len() as f64 * 100.0 / total as f64
    );
    for f in &fails {
        println!("  FAIL {f}");
    }
    (pass, total)
}

#[test]
fn units_main_10k() {
    let (p, t) = run("units main", 1..=10_000);
    assert_eq!(p, t);
}
#[test]
fn units_held_out_10k() {
    let (p, t) = run("units held-out", 900_001..=910_000);
    assert_eq!(p, t);
}
#[test]
fn units_sample_2500_every_run() {
    let seed = 7_000_000
        + (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            % 1_000)
            * 2_500;
    let (p, t) = run("units sample", seed..=seed + 2_499);
    assert_eq!(p, t, "seeds {seed}..");
}
/// Big sweep, run by hand: SWEEP=1000000 cargo test --release --test units_generators sweep -- --ignored --nocapture
#[test]
#[ignore]
fn units_sweep() {
    let n: u64 = std::env::var("SWEEP")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100_000);
    let (p, t) = run("units sweep", 20_000_001..=20_000_000 + n);
    assert_eq!(p, t);
}

#[test]
fn units_known_cases() {
    let v = |q: &str| {
        let r = calculate_with_limit(q, LIMIT);
        assert!(r.ok, "{q}: {r:?}");
        r.value
    };
    assert_eq!(v("1 feddan to m^2"), "4200 m^2");
    assert_eq!(v("24 qirat to feddan"), "1 feddan");
    assert_eq!(v("٥٠ طن بالكيلوجرام"), "50000 kg");
    assert_eq!(v("٣ قيراط بالمتر المربع"), "525 m^2");
    assert_eq!(v("1 short ton to kg"), "907.18474 kg");
    assert_eq!(v("10 long tons to tonne"), "10.160469088 tonnes");
    assert_eq!(
        calculate_with_limit("1 ton to kg", LIMIT).error,
        "ambiguous_ton"
    );
    assert_eq!(
        calculate_with_limit("٥ كيلو", LIMIT).error,
        "ambiguous_kilo"
    );
}
