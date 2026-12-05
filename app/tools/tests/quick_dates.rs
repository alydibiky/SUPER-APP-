//! Date questions in the chat: 10,000 composed questions (English, Egyptian, mixed; every date form;
//! Arabic digits; half in HARD mode) must give exactly the right date or count; held-out seeds and the
//! 2,500 sample too. The expected answer is worked out here with jiff directly (not with quick.rs),
//! and sentences that only MENTION a date must never be caught.

use jiff::civil::Date;
use superapp_tools::quick::quick_date;

struct R(u64);
impl R {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn ar_digits(s: &str) -> String {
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

/// A date written the way people write it.
fn write(r: &mut R, d: Date) -> String {
    let (y, m, dd) = (d.year(), d.month(), d.day());
    let s = match r.below(5) {
        0 => format!("{y:04}-{m:02}-{dd:02}"),
        1 => format!("{dd}/{m}/{y}"),
        2 => format!("{dd:02}-{m:02}-{y}"),
        3 => format!("{dd}.{m}.{y}"),
        _ => format!("{dd:02}/{m:02}/{y}"),
    };
    if r.below(4) == 0 {
        ar_digits(&s)
    } else {
        s
    }
}

fn date(r: &mut R) -> Date {
    let y = 1990 + r.below(60) as i16;
    let m = 1 + r.below(12) as i8;
    let first = Date::new(y, m, 1).unwrap();
    Date::new(y, m, 1 + r.below(first.days_in_month() as usize) as i8).unwrap()
}

fn num(r: &mut R, n: i64) -> String {
    if r.below(4) == 0 {
        ar_digits(&n.to_string())
    } else {
        n.to_string()
    }
}

/// Working days counted one by one (the slow, obvious way), weekend Friday + Saturday.
fn slow_working(a: Date, b: Date) -> i64 {
    let (lo, hi, s) = if a <= b { (a, b, 1) } else { (b, a, -1) };
    let mut n = 0;
    let mut d = lo;
    loop {
        if !matches!(
            d.weekday(),
            jiff::civil::Weekday::Friday | jiff::civil::Weekday::Saturday
        ) {
            n += 1;
        }
        if d == hi {
            break;
        }
        d = d.tomorrow().unwrap();
    }
    s * n
}

fn slow_add_working(d: Date, n: i64) -> Date {
    let mut cur = d;
    let mut left = n.abs();
    while left > 0 {
        cur = if n < 0 {
            cur.yesterday().unwrap()
        } else {
            cur.tomorrow().unwrap()
        };
        if !matches!(
            cur.weekday(),
            jiff::civil::Weekday::Friday | jiff::civil::Weekday::Saturday
        ) {
            left -= 1;
        }
    }
    cur
}

fn add_months_slow(d: Date, n: i64) -> Date {
    let total = d.year() as i64 * 12 + d.month() as i64 - 1 + n;
    let (y, m) = (
        total.div_euclid(12) as i16,
        (total.rem_euclid(12) + 1) as i8,
    );
    let last = Date::new(y, m, 1).unwrap().days_in_month();
    Date::new(y, m, d.day().min(last)).unwrap()
}

fn hard(r: &mut R, s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match r.below(30) {
            0 if ch == ' ' => out.push_str("   "),
            1 if ch == ' ' => out.push('\n'),
            2 => {
                out.push('\u{200F}');
                out.push(ch)
            }
            3 => {
                out.push('\u{200E}');
                out.push(ch)
            }
            _ => out.push(ch),
        }
    }
    if r.below(4) == 0 {
        out = format!("\u{202B}{out}")
    }
    if r.below(5) == 0 {
        out.push_str(" 🙏")
    }
    out
}

/// One composed question, and what the answer must contain: (text, shape name, expected substring).
fn compose(r: &mut R) -> (String, &'static str, String) {
    let a = date(r);
    let (aw, a_s) = (write(r, a), a.to_string());
    match r.below(7) {
        0 => {
            let b = date(r);
            let bw = write(r, b);
            let n = b.since(a).unwrap().get_days() as i64;
            let t = match r.below(6) {
                0 => format!("how many days between {aw} and {bw}"),
                1 => format!("How many days from {aw} to {bw}?"),
                2 => format!("كام يوم بين {aw} و {bw}"),
                3 => format!("كام يوم من {aw} ل {bw}؟"),
                4 => format!("الفرق بين {aw} و {bw} كام يوم"),
                _ => format!("days between {aw} and {bw} please"),
            };
            (t, "span", format!("{n} days from {a_s}"))
        }
        1 => {
            let b = date(r);
            let bw = write(r, b);
            let n = slow_working(a, b);
            let t = match r.below(4) {
                0 => format!("how many working days between {aw} and {bw}"),
                1 => format!("كام يوم شغل بين {aw} و {bw}"),
                2 => format!("business days from {aw} to {bw}?"),
                _ => format!("عدد ايام العمل بين {aw} و {bw} كام"),
            };
            (t, "working_span", format!("{n} working days from {a_s}"))
        }
        2 => {
            let n = r.below(2000) as i64;
            let ns = num(r, n);
            let back = r.below(3) == 0;
            let want = if back {
                a.checked_sub(jiff::Span::new().days(n))
            } else {
                a.checked_add(jiff::Span::new().days(n))
            };
            let Ok(want) = want else { return compose(r) };
            let t = match (back, r.below(4)) {
                (false, 0) => format!("add {ns} days to {aw}"),
                (false, 1) => format!("what date is {ns} days after {aw}?"),
                (false, 2) => format!("ضيف {ns} يوم على {aw}"),
                (false, _) => format!("{aw} بعد {ns} يوم يبقى كام"),
                (true, 0) => format!("{ns} days before {aw}"),
                (true, 1) => format!("what was the date {ns} days before {aw}"),
                (true, 2) => format!("قبل {aw} ب {ns} يوم"),
                (true, _) => format!("{aw} ناقص {ns} يوم"),
            };
            (
                t,
                if back { "days_back" } else { "days_add" },
                format!(
                    "{want} ({}) = {a_s} ",
                    superapp_tools::dates::weekday_names(want).0
                ),
            )
        }
        3 => {
            // From 1: "0 working days after a Saturday" is not a real question (the library then gives the
            // next working day, by design; tested in dates_generators). Generator fixed openly.
            let n = 1 + r.below(300) as i64;
            let ns = num(r, n);
            let back = r.below(4) == 0;
            let want = slow_add_working(a, if back { -n } else { n });
            let t = match (back, r.below(3)) {
                (false, 0) => format!("{ns} working days after {aw}"),
                (false, 1) => format!("ضيف {ns} يوم شغل على {aw}"),
                (false, _) => format!("add {ns} business days to {aw}"),
                (true, _) => format!("{ns} working days before {aw}"),
            };
            (
                t,
                "working_add",
                format!(
                    "{want} ({}) = {a_s} ",
                    superapp_tools::dates::weekday_names(want).0
                ),
            )
        }
        4 => {
            let n = r.below(60) as i64;
            let ns = num(r, n);
            let want = add_months_slow(a, n);
            let t = match r.below(3) {
                0 => format!("add {ns} months to {aw}"),
                1 => format!("{aw} بعد {ns} شهور"),
                _ => format!("ضيف {ns} شهر على {aw}"),
            };
            (
                t,
                "months_add",
                format!(
                    "{want} ({}) = {a_s} ",
                    superapp_tools::dates::weekday_names(want).0
                ),
            )
        }
        5 => {
            let n = r.below(100) as i64;
            let ns = num(r, n);
            let (t, want) = match r.below(2) {
                0 => (
                    if r.below(2) == 0 {
                        format!("add {ns} weeks to {aw}")
                    } else {
                        format!("{aw} بعد {ns} اسابيع")
                    },
                    a.checked_add(jiff::Span::new().days(n * 7)).unwrap(),
                ),
                _ => (
                    if r.below(2) == 0 {
                        format!("add {ns} years to {aw}")
                    } else {
                        format!("ضيف {ns} سنين على {aw}")
                    },
                    add_months_slow(a, n * 12),
                ),
            };
            (
                t,
                "weeks_years",
                format!(
                    "{want} ({}) = {a_s} ",
                    superapp_tools::dates::weekday_names(want).0
                ),
            )
        }
        _ => {
            let t = match r.below(4) {
                0 => format!("what day is {aw}?"),
                1 => format!("{aw} يوم ايه؟"),
                2 => format!("Which day of the week is {aw}"),
                _ => format!("اي يوم {aw}"),
            };
            (
                t,
                "weekday",
                format!("{a_s} ({})", superapp_tools::dates::weekday_names(a).0),
            )
        }
    }
}

fn check(seed: u64) -> Result<&'static str, String> {
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let (plain, shape, want) = compose(&mut r);
    let text = if r.below(2) == 0 {
        hard(&mut r, &plain)
    } else {
        plain
    };
    match quick_date(&text) {
        Some(Ok(a)) if a.en.starts_with(&want) => Ok(shape),
        other => Err(format!(
            "seed {seed} [{shape}]: {text:?} → {other:?}, wanted {want:?}"
        )),
    }
}

fn run(from: u64, n: u64) -> (Vec<String>, std::collections::BTreeMap<&'static str, usize>) {
    let mut bad = Vec::new();
    let mut shapes = std::collections::BTreeMap::new();
    for s in from..from + n {
        match check(s) {
            Ok(sh) => *shapes.entry(sh).or_insert(0) += 1,
            Err(e) => {
                if bad.len() < 5 {
                    bad.push(e)
                }
            }
        }
    }
    (bad, shapes)
}

#[test]
fn ten_thousand_date_questions() {
    let (bad, shapes) = run(1, 10_000);
    println!("shapes: {shapes:?}");
    assert_eq!(bad, Vec::<String>::new());
    assert!(shapes.len() >= 8, "every kind of question is tested");
}
#[test]
fn held_out() {
    assert_eq!(run(9_100_001, 10_000).0, Vec::<String>::new());
}
#[test]
fn sample_2500() {
    assert_eq!(run(777, 2_500).0, Vec::<String>::new());
}

#[test]
fn weekday_is_the_real_one() {
    // 2026-12-03 is a Thursday; 2026-12-04 a Friday (Egypt's weekend starts).
    assert_eq!(
        quick_date("what day is 3/12/2026?").unwrap().unwrap().en,
        "2026-12-03 (Thursday)"
    );
    assert_eq!(
        quick_date("٤/١٢/٢٠٢٦ يوم ايه").unwrap().unwrap().ar,
        "2026-12-04 (الجمعة)"
    );
    // Sunday → Thursday of one week = 5 working days, both counted.
    assert!(quick_date("working days between 2026-12-06 and 2026-12-10")
        .unwrap()
        .unwrap()
        .en
        .starts_with("5 working days"));
    // 31 Jan + 1 month = the last day of February
    assert!(quick_date("add 1 month to 31/1/2026")
        .unwrap()
        .unwrap()
        .en
        .starts_with("2026-02-28"));
}

#[test]
fn asks_instead_of_guessing() {
    assert_eq!(
        quick_date("how many days between 3/12/26 and 1/1/27"),
        Some(Err(("two_digit_year", "3/12/26".into())))
    );
    assert_eq!(
        quick_date("add 10 days to 31/2/2026"),
        Some(Err(("impossible_date", "31/2/2026".into())))
    );
}

#[test]
fn mentions_are_never_caught() {
    for t in [
        "2026-12-03", "the meeting is on 2026-12-03", "meeting on 3/12/2026", "call me at 010-1234-5678", "update to version 1.2.3 after lunch",
        "الاجتماع يوم ٣/١٢/٢٠٢٦ الساعة ٥", "الاجتماع الأسبوع المقبل 3/12/2026", "Invoice 2026-12-03 for Hassan Allam, 3 days, 50 ton crane",
        "Send the contract dated 1/1/2026 to Ahmed", "كان عندنا شغل من 1/1/2026 لحد 5/1/2026 في العاصمة الإدارية وبعدين رحنا اسكندرية بالونش الكبير وكان الشغل كويس جدا والحمد لله",
        "I was born on 5/5/2005", "the crane arrived after 3/12/2026", "بعد 3/12/2026 الساعة 5 كلمني", "version 2.10.4 is out",
        "write a story that starts on 1/1/2026", "Translate: the deadline is 15/3/2026",
    ] {
        assert_eq!(quick_date(t), None, "{t:?} must go to the model");
    }
}
