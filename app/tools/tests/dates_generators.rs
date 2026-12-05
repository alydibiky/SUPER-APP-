//! Date maths generator tests. The expected answers come from our own separate calendar maths
//! (Howard Hinnant's public-domain days_from_civil) and day-by-day counting, never from jiff.

use jiff::civil::{Date, Weekday};
use std::collections::HashSet;
use superapp_tools::dates::*;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % ((hi - lo + 1) as u64)) as i64
    }
    fn chance(&mut self, pct: u64) -> bool {
        self.next() % 100 < pct
    }
}

// ---------- our own calendar (oracle) ----------
fn leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}
fn month_len(y: i64, m: i64) -> i64 {
    [
        31,
        if leap(y) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ][(m - 1) as usize]
}
/// Days since 1970-01-01 (Hinnant).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        if m <= 2 {
            yoe + era * 400 + 1
        } else {
            yoe + era * 400
        },
        m,
        d,
    )
}
/// 0 = Monday … 6 = Sunday. 1970-01-01 was a Thursday (3).
fn weekday_of(z: i64) -> i64 {
    (z + 3).rem_euclid(7)
}
fn wd(i: i64) -> Weekday {
    Weekday::from_monday_zero_offset(i as i8).unwrap()
}
fn ymd(d: Date) -> (i64, i64, i64) {
    (d.year() as i64, d.month() as i64, d.day() as i64)
}

fn rand_date(r: &mut Rng, hard: bool) -> (i64, i64, i64) {
    let y = if hard && r.chance(20) {
        *[1900, 2000, 2100, 2024, 1, 9999]
            .get(r.range(0, 5) as usize)
            .unwrap()
    } else {
        r.range(1950, 2100)
    };
    let m = r.range(1, 12);
    let d = if hard && r.chance(40) {
        month_len(y, m)
    } else {
        r.range(1, month_len(y, m))
    };
    (y, m, d)
}

fn to_arabic(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_digit() {
                char::from_u32(0x0660 + (c as u32 - '0' as u32)).unwrap()
            } else {
                c
            }
        })
        .collect()
}

/// Write a date the way people type it.
fn write(r: &mut Rng, (y, m, d): (i64, i64, i64), hard: bool) -> String {
    let sep = ["-", "/", "."][r.range(0, 2) as usize];
    let pad = r.chance(50);
    let (ms, ds) = if pad {
        (format!("{m:02}"), format!("{d:02}"))
    } else {
        (m.to_string(), d.to_string())
    };
    let ys = format!("{y:04}");
    let mut s = if r.chance(50) {
        format!("{ys}{sep}{ms}{sep}{ds}")
    } else {
        format!("{ds}{sep}{ms}{sep}{ys}")
    };
    if hard {
        if r.chance(30) {
            s = to_arabic(&s);
        }
        if r.chance(20) {
            s = format!("\u{200F}{s}\u{200F}");
        }
        if r.chance(20) {
            s = format!("  {s} ");
        }
    }
    s
}

fn case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng(seed);
    let kind = r.range(0, if hard { 7 } else { 4 });
    let tag = |s: String| format!("seed {seed}: {s}");
    match kind {
        // read a date, then days between two dates
        0 => {
            let (a, b) = (rand_date(&mut r, hard), rand_date(&mut r, hard));
            let (ta, tb) = (write(&mut r, a, hard), write(&mut r, b, hard));
            let (da, db) = (
                parse_date(&ta).map_err(|e| tag(format!("'{ta}': {e:?}")))?,
                parse_date(&tb).map_err(|e| tag(format!("'{tb}': {e:?}")))?,
            );
            if ymd(da) != a || ymd(db) != b {
                return Err(tag(format!("read '{ta}'/'{tb}' as {da}/{db}")));
            }
            let want = days_from_civil(b.0, b.1, b.2) - days_from_civil(a.0, a.1, a.2);
            let got = days_between(da, db);
            if got != want {
                return Err(tag(format!("days {da}→{db}: {got} ≠ {want}")));
            }
            Ok(format!("between/{}/{}", want.signum(), ta.len().min(14)))
        }
        // add days
        1 => {
            let a = rand_date(&mut r, false);
            let n = if r.chance(20) {
                r.range(-40_000, 40_000)
            } else {
                r.range(-400, 400)
            };
            let want = civil_from_days(days_from_civil(a.0, a.1, a.2) + n);
            let da = Date::new(a.0 as i16, a.1 as i8, a.2 as i8).unwrap();
            match add_days(da, n) {
                Ok(d) if ymd(d) == want => Ok(format!("add_days/{}", n.signum())),
                Ok(d) => Err(tag(format!("{da} + {n} days = {d}, want {want:?}"))),
                Err(e) => {
                    if !(1..=9999).contains(&want.0) {
                        Ok("add_days/out".into())
                    } else {
                        Err(tag(format!("{da} + {n}: {e:?}")))
                    }
                }
            }
        }
        // add months (month-end rule)
        2 => {
            let a = rand_date(&mut r, true);
            let n = r.range(-150, 150);
            let total = a.0 * 12 + (a.1 - 1) + n;
            let (y, m) = (total.div_euclid(12), total.rem_euclid(12) + 1);
            let da = Date::new(a.0 as i16, a.1 as i8, a.2 as i8).unwrap();
            let got = add_months(da, n);
            if !(1..=9999).contains(&y) {
                return if got.is_err() {
                    Ok("months/out".into())
                } else {
                    Err(tag(format!("{da} + {n} months should be out of range")))
                };
            }
            let want = (y, m, a.2.min(month_len(y, m)));
            match got {
                Ok(d) if ymd(d) == want => Ok(format!("months/{}/{}", a.2 > 28, n.signum())),
                other => Err(tag(format!("{da} + {n} months = {other:?}, want {want:?}"))),
            }
        }
        // working days between, and adding working days
        3 | 4 => {
            let a = rand_date(&mut r, false);
            let span = r.range(-60, 400);
            let za = days_from_civil(a.0, a.1, a.2);
            let zb = za + span;
            let weekend: Vec<Weekday> = if r.chance(60) {
                EGYPT_WEEKEND.to_vec()
            } else {
                (0..r.range(0, 3)).map(|_| wd(r.range(0, 6))).collect()
            };
            let wk: HashSet<i64> = weekend
                .iter()
                .map(|w| w.to_monday_zero_offset() as i64)
                .collect();
            let hol_z: Vec<i64> = (0..r.range(0, 6))
                .map(|_| za + r.range(-10, span.abs() + 10))
                .collect();
            let mut hol_z = hol_z;
            if !hol_z.is_empty() && r.chance(30) {
                hol_z.push(hol_z[0]);
            } // a holiday listed twice
            let to_date = |z: i64| {
                let (y, m, d) = civil_from_days(z);
                Date::new(y as i16, m as i8, d as i8).unwrap()
            };
            let holidays: Vec<Date> = hol_z.iter().map(|z| to_date(*z)).collect();
            let hs: HashSet<i64> = hol_z.iter().copied().collect();
            let working = |z: i64| !wk.contains(&weekday_of(z)) && !hs.contains(&z);
            let (lo, hi) = (za.min(zb), za.max(zb));
            let count =
                (lo..=hi).filter(|z| working(*z)).count() as i64 * if zb < za { -1 } else { 1 };
            let got = working_days_between(to_date(za), to_date(zb), &weekend, &holidays);
            if got != count {
                return Err(tag(format!(
                    "working days {}→{} weekend {weekend:?} holidays {holidays:?}: {got} ≠ {count}",
                    to_date(za),
                    to_date(zb)
                )));
            }
            // add n working days
            let n = r.range(-30, 60);
            if wk.len() == 7 {
                return Ok("work/all-weekend".into());
            }
            let mut z = za;
            if n == 0 {
                while !working(z) {
                    z += 1;
                }
            } else {
                let mut left = n.abs();
                while left > 0 {
                    z += n.signum();
                    if working(z) {
                        left -= 1;
                    }
                }
            }
            match add_working_days(to_date(za), n, &weekend, &holidays) {
                Ok(d) if ymd(d) == civil_from_days(z) => Ok(format!(
                    "work/{}/{}/{}",
                    wk.len(),
                    holidays.len().min(3),
                    n.signum()
                )),
                other => Err(tag(format!(
                    "{} + {n} working days = {other:?}, want {:?}",
                    to_date(za),
                    civil_from_days(z)
                ))),
            }
        }
        // weekday names
        5 => {
            let a = rand_date(&mut r, true);
            let da = Date::new(a.0 as i16, a.1 as i8, a.2 as i8).unwrap();
            let names = [
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
                "Sunday",
            ];
            let want = names[weekday_of(days_from_civil(a.0, a.1, a.2)) as usize];
            if weekday_names(da).0 == want {
                Ok(format!("weekday/{want}"))
            } else {
                Err(tag(format!("{da} is {want}, got {:?}", weekday_names(da))))
            }
        }
        // impossible dates → refused, never "corrected"
        6 => {
            let y = r.range(1950, 2100);
            let m = r.range(1, 12);
            let (mm, dd) = match r.range(0, 3) {
                0 => (m, month_len(y, m) + r.range(1, 3)),
                1 => (r.range(13, 19), r.range(1, 28)),
                2 => (m, 0),
                _ => (0, r.range(1, 28)),
            };
            let s = if r.chance(50) {
                format!("{y}-{mm:02}-{dd:02}")
            } else {
                format!("{dd}/{mm}/{y}")
            };
            match parse_date(&s) {
                Err(DateError::Impossible(_)) => Ok(format!("impossible/{}", mm > 12)),
                other => Err(tag(format!("'{s}' should be impossible, got {other:?}"))),
            }
        }
        // unreadable or ambiguous → refused
        _ => {
            let s = [
                "3/12/26",
                "12-3-26",
                "2026/12",
                "2026-12-03-01",
                "tomorrow",
                "",
                "2026-1x-03",
                "03/12/20266",
                "١٢/٣/٢٦",
                "2026 12 03",
                "-2026-12-03",
                "2026-012-03",
            ][r.range(0, 11) as usize];
            match parse_date(s) {
                Err(DateError::TwoDigitYear(_)) | Err(DateError::Unreadable(_)) => {
                    Ok(format!("refused/{s}"))
                }
                other => Err(tag(format!("'{s}' should be refused, got {other:?}"))),
            }
        }
    }
}

fn run(name: &str, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize, f64) {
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
                if fails.len() < 6 {
                    fails.push(e)
                }
            }
        }
    }
    println!(
        "{name}: {pass}/{total} passed ({:.2} %), {} shapes",
        pass as f64 * 100.0 / total as f64,
        shapes.len()
    );
    for f in &fails {
        println!("  FAIL {f}");
    }
    (pass, total, shapes.len() as f64)
}

#[test]
fn dates_main_10k() {
    let (p, t, _) = run("dates main", 1..=10_000);
    assert_eq!(p, t);
}
#[test]
fn dates_held_out_10k() {
    let (p, t, _) = run("dates held-out", 900_001..=910_000);
    assert_eq!(p, t);
}
#[test]
fn dates_sample_2500_every_run() {
    let seed = 7_000_000
        + (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            % 1_000)
            * 2_500;
    let (p, t, _) = run("dates sample", seed..=seed + 2_499);
    assert_eq!(p, t, "seeds {seed}..");
}

#[test]
fn dates_known_cases() {
    let d = |s: &str| parse_date(s).unwrap();
    assert_eq!(days_between(d("2026-12-01"), d("2026-12-03")), 2);
    assert_eq!(
        d("3/12/2026"),
        d("2026-12-03"),
        "Egyptian order: day/month/year"
    );
    assert_eq!(d("٣/١٢/٢٠٢٦"), d("2026-12-03"));
    assert_eq!(add_months(d("2026-01-31"), 1).unwrap(), d("2026-02-28"));
    assert_eq!(
        add_months(d("2028-01-31"), 1).unwrap(),
        d("2028-02-29"),
        "leap year"
    );
    // Sunday 6 Dec 2026 → Thursday 10 Dec 2026: one Egyptian working week = 5.
    assert_eq!(
        working_days_between(d("2026-12-06"), d("2026-12-10"), &EGYPT_WEEKEND, &[]),
        5
    );
    // Thursday + 1 working day = Sunday (Friday and Saturday skipped).
    assert_eq!(
        add_working_days(d("2026-12-10"), 1, &EGYPT_WEEKEND, &[]).unwrap(),
        d("2026-12-13")
    );
    assert_eq!(weekday_names(d("2026-12-03")), ("Thursday", "الخميس"));
    assert!(matches!(
        parse_date("3/12/26"),
        Err(DateError::TwoDigitYear(_))
    ));
    assert!(matches!(
        parse_date("29/2/2026"),
        Err(DateError::Impossible(_))
    ));
}
