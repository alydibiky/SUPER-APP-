//! Hijri + Egypt holiday generator tests. Expected answers come from our own separate maths:
//! - the tabular calendar from the textbook formula (Reingold & Dershowitz, "fixed-from-islamic"),
//! - Easter from Gauss's Julian formula and our own Julian → day-number conversion,
//! - Umm al-Qura from published anchor dates plus checks that must always hold (29/30-day months,
//!   one day after another, round trip), and never from icu_calendar itself.

use jiff::civil::{Date, Weekday};
use std::collections::HashSet;
use superapp_tools::hijri::*;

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
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.range(0, v.len() as i64 - 1) as usize]
    }
}

// ---------- our own calendar maths (oracle) ----------
/// Days since 1970-01-01 (Hinnant, Gregorian).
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
/// Julian calendar date → days since 1970-01-01 (via the Julian Day Number).
fn days_from_julian(y: i64, m: i64, d: i64) -> i64 {
    let a = (14 - m) / 12;
    let yy = y + 4800 - a;
    let mm = m + 12 * a - 3;
    let jdn = d + (153 * mm + 2) / 5 + 365 * yy + yy / 4 - 32083;
    jdn - 2440588
}
/// Islamic epoch (Friday, 16 July 622 Julian) as days since 1970.
fn epoch() -> i64 {
    days_from_julian(622, 7, 16)
}
fn tab_leap(y: i64) -> bool {
    (14 + 11 * y).rem_euclid(30) < 11
}
fn tab_month_len(y: i64, m: i64) -> i64 {
    if m % 2 == 1 || (m == 12 && tab_leap(y)) {
        30
    } else {
        29
    }
}
/// Reingold & Dershowitz fixed-from-islamic, as days since 1970.
fn tab_days(y: i64, m: i64, d: i64) -> i64 {
    epoch() - 1 + (y - 1) * 354 + (3 + 11 * y).div_euclid(30) + 29 * (m - 1) + m / 2 + d
}
fn tab_from_days(z: i64) -> (i64, i64, i64) {
    let mut y = (30 * (z - epoch()) + 10646).div_euclid(10631);
    while tab_days(y + 1, 1, 1) <= z {
        y += 1;
    }
    while tab_days(y, 1, 1) > z {
        y -= 1;
    }
    let mut m = 1;
    while m < 12 && tab_days(y, m + 1, 1) <= z {
        m += 1;
    }
    (y, m, z - tab_days(y, m, 1) + 1)
}
fn gregorian_easter_orthodox(y: i64) -> (i64, i64, i64) {
    // Gauss for the Julian calendar: Easter = 22 March + d + e (Julian)
    let (a, b, c) = (y % 19, y % 4, y % 7);
    let d = (19 * a + 15) % 30;
    let e = (2 * b + 4 * c + 6 * d + 6) % 7;
    let z = days_from_julian(y, 3, 22) + d + e;
    civil_from_days(z)
}
fn days(d: Date) -> i64 {
    days_from_civil(d.year() as i64, d.month() as i64, d.day() as i64)
}
fn date_of(z: i64) -> Date {
    let (y, m, d) = civil_from_days(z);
    Date::new(y as i16, m as i8, d as i8).unwrap()
}

// ---------- how people type a Hijri date ----------
const EN: [&[&str]; 12] = [
    &["Muharram", "Moharram", "muharram", "MUHARRAM", "Muharam"],
    &["Safar", "safar", "Saffar"],
    &[
        "Rabi al-Awwal",
        "Rabi' al-Awwal",
        "Rabi I",
        "Rabi ul Awal",
        "Rabee al awwal",
        "rabi 1",
        "Rabi-ul-Awwal",
    ],
    &[
        "Rabi al-Akhir",
        "Rabi al-Thani",
        "Rabi II",
        "Rabi us Sani",
        "Rabee al Thani",
        "rabi 2",
        "Rabi' al-Akhir",
    ],
    &[
        "Jumada al-Ula",
        "Jumada I",
        "Jumada al-Awwal",
        "Jamadi ul Awal",
        "jumada 1",
        "Jumada al-Oula",
    ],
    &[
        "Jumada al-Akhirah",
        "Jumada II",
        "Jumada al-Thani",
        "Jamadi us Sani",
        "jumada 2",
        "Jumada al-Akhira",
    ],
    &["Rajab", "rajab", "RAJAB"],
    &["Shaban", "Sha'ban", "Shaaban", "sha’ban"],
    &["Ramadan", "Ramadhan", "Ramazan", "ramadan", "RAMADAN"],
    &["Shawwal", "Shawal", "shawwal", "Shawaal"],
    &[
        "Dhu al-Qadah",
        "Dhul Qadah",
        "Dhu al-Qi'dah",
        "Zul Qada",
        "Dhu'l-Qa'dah",
        "dhul qidah",
    ],
    &[
        "Dhu al-Hijjah",
        "Dhul Hijjah",
        "Dhu al-Hijja",
        "Zul Hijja",
        "Dhu'l-Hijjah",
        "dhul hijja",
    ],
];
const AR: [&[&str]; 12] = [
    &["محرم", "المحرم", "مُحَرَّم"],
    &["صفر", "صَفَر"],
    &["ربيع الأول", "ربيع الاول", "ربيع أول", "ربيع 1", "ربيع الأوَّل"],
    &[
        "ربيع الآخر",
        "ربيع الثاني",
        "ربيع الاخر",
        "ربيع تاني",
        "ربيع ثاني",
    ],
    &[
        "جمادى الأولى",
        "جمادى الاولى",
        "جمادي الأول",
        "جماد أول",
        "جمادى 1",
    ],
    &[
        "جمادى الآخرة",
        "جمادى الاخرة",
        "جمادي الثاني",
        "جمادى الثانية",
        "جمادى 2",
    ],
    &["رجب", "رَجَب"],
    &["شعبان", "شَعْبان"],
    &["رمضان", "رمـضـان", "رَمَضان"],
    &["شوال", "شوّال", "شَوَّال"],
    &["ذو القعدة", "ذي القعدة", "ذو القعده", "ذوالقعدة"],
    &["ذو الحجة", "ذي الحجة", "ذو الحجه", "ذوالحجة"],
];

fn eastern(s: &str, persian: bool) -> String {
    let base = if persian { 0x06F0 } else { 0x0660 };
    s.chars()
        .map(|c| {
            if c.is_ascii_digit() {
                char::from_u32(base + (c as u32 - '0' as u32)).unwrap()
            } else {
                c
            }
        })
        .collect()
}

/// Returns (text, shape label).
fn write(r: &mut Rng, h: HijriDate, hard: bool) -> (String, String) {
    let ar = r.chance(50);
    let names = if ar {
        AR[(h.month - 1) as usize]
    } else {
        EN[(h.month - 1) as usize]
    };
    let vi = r.range(0, names.len() as i64 - 1) as usize;
    let name = names[vi].to_string();
    let style = r.range(0, 4);
    let mark = if ar {
        *r.pick(&["", " هـ", "هـ", " ه", " هجري", " هجرية"])
    } else {
        *r.pick(&["", " AH", " H", " hijri", " A.H."])
    };
    let (d, y) = (h.day.to_string(), h.year.to_string());
    let mut s = match style {
        0 => format!("{d} {name} {y}{mark}"),
        1 => format!("{d} {name}, {y}{mark}"),
        2 if !ar => format!("{name} {d}, {y}{mark}"),
        2 => format!("يوم {d} {name} سنة {y}{mark}"),
        3 if !ar => format!(
            "the {d}{} of {name} {y}{mark}",
            match h.day {
                1 | 21 => "st",
                2 | 22 => "nd",
                3 | 23 => "rd",
                _ => "th",
            }
        ),
        3 => format!("{d} من {name} لعام {y}{mark}"),
        _ => {
            let m = h.month.to_string();
            let mk = if ar {
                *r.pick(&[" هـ", "هـ", " هجري"])
            } else {
                *r.pick(&[" AH", " hijri", " H"])
            };
            format!("{d}/{m}/{y}{mk}")
        }
    };
    let mut noise = Vec::new();
    if hard {
        if r.chance(35) {
            s = eastern(&s, r.chance(30));
            noise.push("digits");
        }
        if r.chance(20) {
            s = format!("\u{200F}{s}\u{200E}");
            noise.push("marks");
        }
        if r.chance(25) {
            s = s.replace(' ', "   ");
            noise.push("spaces");
        }
        if r.chance(15) {
            s = s.replacen(' ', "\n", 1);
            noise.push("newline");
        }
        if r.chance(15) {
            s = format!("{s} 🌙");
            noise.push("emoji");
        }
        if r.chance(10) {
            s = format!("  {s}  ");
            noise.push("pad");
        }
    }
    (
        s,
        format!(
            "{}-{}-{}-{}-{}",
            if ar { "ar" } else { "en" },
            h.month,
            vi,
            style,
            noise.join("+")
        ),
    )
}

fn case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng(seed);
    let kind = r.range(0, 5);
    let tag = |s: String| format!("seed {seed}: {s}");
    match kind {
        // 0: tabular both ways against the textbook formula
        0 => {
            let z = if hard && r.chance(30) {
                days_from_civil(
                    *r.pick(&[623, 700, 1000, 1500, 2500, 5000, 9000]),
                    r.range(1, 12),
                    r.range(1, 28),
                )
            } else {
                days_from_civil(r.range(1800, 2200), 1, 1) + r.range(0, 365)
            };
            let d = date_of(z);
            let want = tab_from_days(z);
            let got = to_hijri(d, Calc::Tabular).map_err(|e| tag(format!("{d}: {e:?}")))?;
            if (got.year as i64, got.month as i64, got.day as i64) != want {
                return Err(tag(format!("tabular {d}: got {got:?}, want {want:?}")));
            }
            let back =
                from_hijri(got, Calc::Tabular).map_err(|e| tag(format!("{got:?}: {e:?}")))?;
            if back != d {
                return Err(tag(format!("tabular back {got:?} → {back}, want {d}")));
            }
            // the day after a month's end is refused, never moved
            let (y, m) = (want.0, want.1);
            if tab_month_len(y, m) == 29
                && from_hijri(
                    HijriDate {
                        year: y as i32,
                        month: m as u8,
                        day: 30,
                    },
                    Calc::Tabular,
                )
                .is_ok()
            {
                return Err(tag(format!("30/{m}/{y} accepted in a 29-day month")));
            }
            Ok(format!("tab-{}", if hard { "edge" } else { "mid" }))
        }
        // 1: Umm al-Qura: round trip, next day, close to tabular
        1 => {
            let z = days_from_civil(1883, 1, 1) + r.range(0, 106_000); // inside the 1300–1600 AH table
            let d = date_of(z);
            let h = to_hijri(d, Calc::UmmAlQura).map_err(|e| tag(format!("{d}: {e:?}")))?;
            if !in_table(h.year) {
                return Err(tag(format!("{d} → {h:?} outside the table")));
            }
            let back = from_hijri(h, Calc::UmmAlQura).map_err(|e| tag(format!("{h:?}: {e:?}")))?;
            if back != d {
                return Err(tag(format!("UQ back {h:?} → {back}, want {d}")));
            }
            let n = to_hijri(date_of(z + 1), Calc::UmmAlQura).unwrap();
            let len = month_days(h.year, h.month, Calc::UmmAlQura).unwrap();
            let ok_next = if h.day < len {
                n == HijriDate {
                    day: h.day + 1,
                    ..h
                }
            } else {
                let (ny, nm) = if h.month == 12 {
                    (h.year + 1, 1)
                } else {
                    (h.year, h.month + 1)
                };
                n == HijriDate {
                    year: ny,
                    month: nm,
                    day: 1,
                }
            };
            if !ok_next || !(29..=30).contains(&len) {
                return Err(tag(format!("UQ next day after {h:?} (len {len}) is {n:?}")));
            }
            let t = tab_days(h.year as i64, h.month as i64, h.day.min(29) as i64);
            let gap = (t - days(
                from_hijri(
                    HijriDate {
                        day: h.day.min(29),
                        ..h
                    },
                    Calc::UmmAlQura,
                )
                .unwrap(),
            ))
            .abs();
            if gap > 3 {
                return Err(tag(format!("UQ {h:?} is {gap} days from tabular")));
            }
            Ok(format!("uq-{}", h.month))
        }
        // 2: reading a typed Hijri date
        2 | 3 => {
            let h = HijriDate {
                year: r.range(1300, 1600) as i32,
                month: r.range(1, 12) as u8,
                day: r.range(1, 30) as u8,
            };
            let (s, shape) = write(&mut r, h, hard);
            let got = parse_hijri(&s).map_err(|e| tag(format!("'{s}': {e:?}")))?;
            if got != h {
                return Err(tag(format!("'{s}' read as {got:?}, want {h:?}")));
            }
            Ok(format!("read-{shape}"))
        }
        // 4: cut-off or unclear text is refused, never guessed
        4 => {
            let h = HijriDate {
                year: r.range(1300, 1600) as i32,
                month: r.range(1, 12) as u8,
                day: r.range(1, 29) as u8,
            };
            let (s, shape) = write(&mut r, h, hard);
            let words: Vec<&str> = s.split_whitespace().collect();
            let how = r.range(0, 3);
            let bad = match how {
                0 => s
                    .replace(&h.year.to_string(), "")
                    .replace(&eastern(&h.year.to_string(), false), "")
                    .replace(&eastern(&h.year.to_string(), true), ""), // no year
                1 => format!("{} {}", h.day, h.year), // no month
                2 => format!("{}/{}/{}", h.day, h.month, h.year), // numbers with no Hijri mark: could be Gregorian
                _ => format!("{} {}", words.first().unwrap_or(&""), h.year)
                    .replace(&h.day.to_string(), "31"), // day 31
            };
            match parse_hijri(&bad) {
                Err(_) => Ok(format!("refuse-{how}-{shape}")),
                Ok(x) => Err(tag(format!("'{bad}' should be refused, got {x:?}"))),
            }
        }
        // 5: Egypt's holidays for a year
        _ => {
            let year = if hard && r.chance(30) {
                *r.pick(&[1900i64, 2000, 2008, 2033, 2099, 2100, 2199])
            } else {
                r.range(1950, 2150)
            };
            let calc = if r.chance(50) {
                Calc::UmmAlQura
            } else {
                Calc::Tabular
            };
            let list = egypt_holidays(year as i16, calc);
            for w in list.windows(2) {
                if w[0].date > w[1].date {
                    return Err(tag(format!("{year}: not in order")));
                }
            }
            for (m, d) in [(1, 7), (1, 25), (4, 25), (5, 1), (6, 30), (7, 23), (10, 6)] {
                if !list
                    .iter()
                    .any(|h| h.kind == Kind::Fixed && (h.date.month(), h.date.day()) == (m, d))
                {
                    return Err(tag(format!("{year}: fixed {d}/{m} missing")));
                }
            }
            let e = gregorian_easter_orthodox(year);
            let sham = date_of(days_from_civil(e.0, e.1, e.2) + 1);
            let shams: Vec<_> = list.iter().filter(|h| h.kind == Kind::Easter).collect();
            if shams.len() != 1 || shams[0].date != sham || sham.weekday() != Weekday::Monday {
                return Err(tag(format!(
                    "{year}: Sham el-Nessim {:?}, want {sham}",
                    shams.first().map(|h| h.date)
                )));
            }
            // every day of the year: is it a moon holiday by its own Hijri date? It must be listed exactly then.
            let moon: [(u8, &[u8]); 5] = [
                (1, &[1]),
                (3, &[12]),
                (10, &[1, 2, 3]),
                (12, &[9]),
                (12, &[10, 11, 12]),
            ];
            let z0 = days_from_civil(year, 1, 1);
            let mut want = Vec::new();
            for z in z0..days_from_civil(year + 1, 1, 1) {
                let hd = match calc {
                    Calc::Tabular => {
                        let t = tab_from_days(z);
                        (t.1 as u8, t.2 as u8)
                    }
                    _ => {
                        let t = to_hijri(date_of(z), calc).unwrap();
                        (t.month, t.day)
                    }
                };
                if moon.iter().any(|(m, ds)| *m == hd.0 && ds.contains(&hd.1)) {
                    want.push(date_of(z));
                }
            }
            let got: Vec<Date> = list
                .iter()
                .filter(|h| h.kind == Kind::Moon)
                .map(|h| h.date)
                .collect();
            if got != want {
                return Err(tag(format!(
                    "{year} {calc:?}: moon days {got:?}, want {want:?}"
                )));
            }
            Ok(format!(
                "hol-{}-{}",
                got.len(),
                if calc == Calc::Tabular { "tab" } else { "uq" }
            ))
        }
    }
}

fn run(name: &str, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize, usize) {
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
                if fails.len() < 8 {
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
    (pass, total, shapes.len())
}

#[test]
#[ignore = "full run: cargo test --release --test hijri_generators -- --ignored"]
fn hijri_main_10k() {
    let (p, t, _) = run("hijri main", 1..=10_000);
    assert_eq!(p, t);
}
#[test]
#[ignore = "full run, after fixes only"]
fn hijri_held_out_10k() {
    let (p, t, _) = run("hijri held-out", 900_001..=910_000);
    assert_eq!(p, t);
}
#[test]
fn hijri_sample_2500_every_run() {
    let seed = 7_000_000
        + (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            % 1_000)
            * 2_500;
    let (p, t, _) = run("hijri sample", seed..=seed + 2_499);
    assert_eq!(p, t, "seeds {seed}..");
}

/// Reading cases alone, to measure how varied the typed shapes are (aim ≥ 60 %).
#[test]
fn hijri_reading_variety() {
    let mut shapes = HashSet::new();
    let n = 2_000;
    for s in 0..n {
        let mut r = Rng(5_000_000 + s);
        let h = HijriDate {
            year: r.range(1300, 1600) as i32,
            month: r.range(1, 12) as u8,
            day: r.range(1, 30) as u8,
        };
        let (_, shape) = write(&mut r, h, true);
        shapes.insert(shape);
    }
    let pct = shapes.len() * 100 / n as usize;
    println!("reading shapes: {} of {n} ({pct} %)", shapes.len());
    assert!(pct >= 60, "only {pct} % different shapes");
}

#[test]
fn hijri_known_dates() {
    let g = |y, m, d| Date::new(y, m, d).unwrap();
    let h = |year, month, day| HijriDate { year, month, day };
    // Umm al-Qura, as published by KACST / Saudi official calendars
    for (hd, gd) in [
        (h(1445, 1, 1), g(2023, 7, 19)),
        (h(1445, 9, 1), g(2024, 3, 11)),
        (h(1445, 10, 1), g(2024, 4, 10)),
        (h(1445, 12, 10), g(2024, 6, 16)),
        (h(1446, 1, 1), g(2024, 7, 7)),
        (h(1446, 9, 1), g(2025, 3, 1)),
        (h(1446, 10, 1), g(2025, 3, 30)),
        (h(1446, 12, 10), g(2025, 6, 6)),
        (h(1447, 1, 1), g(2025, 6, 26)),
        (h(1447, 9, 1), g(2026, 2, 18)),
    ] {
        assert_eq!(from_hijri(hd, Calc::UmmAlQura), Ok(gd), "{hd:?}");
        assert_eq!(to_hijri(gd, Calc::UmmAlQura), Ok(hd), "{gd}");
    }
    // Coptic Orthodox Easter Sundays
    for (y, m, d) in [
        (2020, 4, 19),
        (2021, 5, 2),
        (2022, 4, 24),
        (2023, 4, 16),
        (2024, 5, 5),
        (2025, 4, 20),
        (2026, 4, 12),
        (2027, 5, 2),
        (2028, 4, 16),
        (2029, 4, 8),
        (2030, 4, 28),
    ] {
        assert_eq!(orthodox_easter(y), Some(g(y, m, d)), "{y}");
    }
    assert_eq!(orthodox_easter(1899), None);
    // Eid al-Fitr fell twice in 2000
    let fitr: Vec<_> = egypt_holidays(2000, Calc::UmmAlQura)
        .into_iter()
        .filter(|x| x.en == "Eid al-Fitr")
        .collect();
    assert_eq!(fitr.len(), 6);
    // impossible days are refused, never moved
    assert!(
        matches!(
            from_hijri(h(1447, 8, 30), Calc::UmmAlQura),
            Err(HijriError::Impossible(_))
        ),
        "Shaban 1447 has 29 days"
    );
    assert!(matches!(
        from_hijri(h(1447, 13, 1), Calc::UmmAlQura),
        Err(HijriError::Impossible(_))
    ));
    assert!(matches!(
        from_hijri(h(1447, 1, 0), Calc::UmmAlQura),
        Err(HijriError::Impossible(_))
    ));
    assert_eq!(
        from_hijri(h(0, 1, 1), Calc::Tabular),
        Err(HijriError::OutOfRange)
    );
    assert!(!in_table(1601) && in_table(1447));
    // reading
    assert_eq!(parse_hijri("٩ رمضان ١٤٤٧ هـ"), Ok(h(1447, 9, 9)));
    assert_eq!(parse_hijri("1 Rabi al-Awwal 1447 AH"), Ok(h(1447, 3, 1)));
    assert_eq!(parse_hijri("3 Jumada II 1447"), Ok(h(1447, 6, 3)));
    assert_eq!(parse_hijri("15/9/1447 هـ"), Ok(h(1447, 9, 15)));
    assert!(
        parse_hijri("15/9/1447").is_err(),
        "no Hijri mark: could be a Gregorian date"
    );
    assert!(parse_hijri("Ramadan 1447").is_err(), "no day");
    assert!(parse_hijri("9 Ramadan").is_err(), "no year");
    assert!(parse_hijri("9 Ramadan 1447 1448").is_err(), "two years");
    assert!(parse_hijri("9 Ramadan Shawwal 1447").is_err(), "two months");
    assert!(matches!(
        parse_hijri("31 Ramadan 1447"),
        Err(HijriError::Impossible(_))
    ));
    assert_eq!(
        show(h(1447, 9, 9)),
        (
            "9 Ramadan 1447 AH".to_string(),
            "9 رمضان 1447 هـ".to_string()
        )
    );
}
