//! Instant answers by code, before any model: when a message is only a calculation or a unit
//! conversion ("how much is 15000 * 1.14", "احسب ١٥٠٠٠ × ١٫١٤", "حوّل 3 فدان الى متر مربع"),
//! the calculator answers exactly, in milliseconds, and says it was computed by code.
//! A normal sentence is never caught: the message must hold a number AND an operation (+ − × ÷ ^ %,
//! "of", or a conversion word), and nothing but the calculation once the polite words are taken off.

use crate::calc::{calculate, CalcResult};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quick {
    /// The exact (or clearly rounded) answer, and the calculation it came from.
    Answer {
        expr: String,
        value: String,
        exact: bool,
    },
    /// The calculation can be read two ways (ton, kilo, a comma, a percent): ask instead of guessing.
    Ask {
        expr: String,
        error: &'static str,
        detail: String,
    },
}

// Polite words around a calculation (lower-case; Arabic as typed, compared after removing marks).
const BEFORE: &[&str] = &[
    "what is",
    "what's",
    "whats",
    "how much is",
    "how many is",
    "calculate",
    "calc",
    "compute",
    "convert",
    "please",
    "pls",
    "solve",
    "evaluate",
    "احسب",
    "احسبلي",
    "احسب لي",
    "حول",
    "حوّل",
    "حولي",
    "حوللي",
    "كام",
    "قد ايه",
    "ناتج",
    "لو سمحت",
    "من فضلك",
    "يعني ايه",
    "عايز اعرف",
    "momken te7seb",
    "e7seb",
    "7awel",
];
const AFTER: &[&str] = &[
    "?",
    "؟",
    "=",
    "= ?",
    "=?",
    "please",
    "pls",
    "thanks",
    "يساوي كام",
    "بكام",
    "كام",
    "لو سمحت",
    "من فضلك",
    "!",
    ".",
    "يساوي",
];
const CONVERT: &[&str] = &[
    " to ", " in ", " into ", " الى ", " إلى ", " الي ", " لـ", " ل ", " بال",
];

pub(crate) fn strip_marks(s: &str) -> String {
    s.chars().filter(|c| !matches!(*c, '\u{064B}'..='\u{065F}' | '\u{0640}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}' | '\u{061C}')).collect()
}

/// Take the polite words off both ends (repeatedly), keeping the calculation itself as written.
pub fn core(text: &str) -> String {
    let mut s = strip_marks(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    loop {
        let before = s.clone();
        let low = s.to_lowercase();
        for w in BEFORE {
            if low.starts_with(w) && low[w.len()..].starts_with([' ', ':', ',', '،']) {
                s = s[w.len()..]
                    .trim_start_matches([' ', ':', ',', '،'])
                    .to_string();
                break;
            }
        }
        let low = s.to_lowercase();
        for w in AFTER {
            if low.ends_with(w) && s.len() > w.len() {
                s = s[..s.len() - w.len()].trim_end().to_string();
                break;
            }
        }
        if s == before {
            return s;
        }
    }
}

fn looks_like_maths(c: &str) -> bool {
    let digit = c
        .chars()
        .any(|ch| ch.is_ascii_digit() || ('٠'..='٩').contains(&ch) || ('۰'..='۹').contains(&ch));
    let op = c.chars().any(|ch| "+-*/^×÷%−".contains(ch))
        || c.to_lowercase().contains(" of ")
        || CONVERT.iter().any(|w| c.contains(w));
    // A calculation is short: at most 8 words of letters (units and conversion words).
    let letter_words = c
        .split_whitespace()
        .filter(|w| w.chars().any(char::is_alphabetic))
        .count();
    digit && op && letter_words <= 8 && !looks_like_date_or_phone(c)
}

/// "2026-12-03", "3/12/2026", "010-1234-5678": numbers joined by two or more - or / are dates or
/// phone numbers, never a subtraction (2026 − 12 − 3 would be a wrong "answer").
fn looks_like_date_or_phone(c: &str) -> bool {
    c.split_whitespace().any(|tok| {
        let seps = tok.chars().filter(|ch| *ch == '-' || *ch == '/').count();
        seps >= 2
            && tok.chars().all(|ch| {
                ch.is_ascii_digit() || ('٠'..='٩').contains(&ch) || ch == '-' || ch == '/'
            })
    })
}

/// The instant answer for `text`, or None if it is not only a calculation (then the model answers).
pub fn quick(text: &str) -> Option<Quick> {
    let c = core(text);
    if !looks_like_maths(&c) {
        return None;
    }
    let r: CalcResult = calculate(&c);
    if r.ok {
        return Some(Quick::Answer {
            expr: c,
            value: r.value,
            exact: r.exact,
        });
    }
    match r.error {
        "ambiguous_ton" | "ambiguous_kilo" | "ambiguous_comma" | "ambiguous_percent" => {
            Some(Quick::Ask {
                expr: c,
                error: r.error,
                detail: r.detail,
            })
        }
        _ => None, // not a clean calculation: the model reads it
    }
}

// ---------------------------------------------------------------------------------------------
// Dates: "how many days between 1/1/2026 and 15/3/2026", "add 30 days to 2026-12-03",
// "10 working days after 3/12/2026", "يوم ايه 3/12/2026". Calendar maths by `dates.rs` (exact).

use crate::dates::{
    add_days, add_months, add_working_days, days_between, parse_date, weekday_names,
    working_days_between, DateError, EGYPT_WEEKEND,
};

/// A date answer, written by code in both languages (the screen shows the one Ali reads).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateAnswer {
    pub en: String,
    pub ar: String,
    /// The date the answer lands on (for the optional Hijri line, H6).
    pub result: Option<jiff::civil::Date>,
    /// Working days with Egypt's holidays skipped (H5): set only by `quick_date_with`.
    pub working: Option<Working>,
}

/// H5: a working-day count where Egypt's holidays were skipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Working {
    pub from: jiff::civil::Date,
    pub to: jiff::civil::Date,
    pub with_holidays: i64,
    pub without_holidays: i64,
    /// Holidays that fell on work days (and were skipped).
    pub skipped: Vec<crate::hijri::Holiday>,
}

/// Whole-word (or whole-phrase) match: "قبل" must not match "المقبل", "day" must not match "today".
fn has_any(low: &str, words: &[&str]) -> bool {
    let padded: String = format!(
        " {} ",
        low.chars()
            .map(|c| if c.is_alphanumeric() { c } else { ' ' })
            .collect::<String>()
    );
    let padded = padded.split_whitespace().collect::<Vec<_>>().join(" ");
    let padded = format!(" {padded} ");
    words.iter().any(|w| padded.contains(&format!(" {w} ")))
}

/// Date-looking tokens in order: (the text as written, its parse result).
fn date_tokens(text: &str) -> Vec<(String, Result<jiff::civil::Date, DateError>)> {
    strip_marks(text)
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | '،' | '?' | '؟' | '(' | ')' | '!'))
        .map(|t| t.trim_end_matches('.'))
        .filter(|t| {
            t.chars().filter(|c| matches!(c, '-' | '/' | '.')).count() == 2
                && t.chars()
                    .any(|c| c.is_ascii_digit() || ('٠'..='٩').contains(&c))
        })
        .map(|t| (t.to_string(), parse_date(t)))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Days,
    WorkingDays,
    Months,
    Weeks,
    Years,
}

/// The count and its unit, read from the words right after the first number that is not part of a
/// date: "30 days", "10 working days", "٣ شهور", "5 ايام شغل", "2 weeks". None if the unit is unclear.
fn count_in(
    text: &str,
    dates: &[(String, Result<jiff::civil::Date, DateError>)],
) -> Option<(i64, Unit)> {
    let mut t = strip_marks(text);
    for (d, _) in dates {
        t = t.replace(d.as_str(), " ");
    }
    // Arabic digits to Western, and "30days" / "٣٠يوم" split into "30 days"
    let mut norm = String::new();
    let mut prev_digit = false;
    for c in t.chars() {
        let c = if ('٠'..='٩').contains(&c) {
            char::from(b'0' + (c as u32 - '٠' as u32) as u8)
        } else {
            c
        };
        if prev_digit && c.is_alphabetic() {
            norm.push(' ');
        }
        prev_digit = c.is_ascii_digit();
        norm.push(c);
    }
    let low = norm.to_lowercase();
    let words: Vec<&str> = low
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let i = words
        .iter()
        .position(|w| w.chars().all(|c| c.is_ascii_digit()))?;
    if words[i].len() > 7 {
        return None;
    }
    let n: i64 = words[i].parse().ok()?;
    let next = |k: usize| words.get(i + k).copied().unwrap_or("");
    let is = |w: &str, list: &[&str]| list.contains(&w);
    const DAY: &[&str] = &["day", "days", "يوم", "ايام", "أيام"];
    const WORK: &[&str] = &["working", "work", "business"];
    const WORK_AFTER: &[&str] = &["شغل", "عمل", "العمل"];
    let unit = if (is(next(1), WORK) && is(next(2), DAY))
        || (is(next(1), DAY) && is(next(2), WORK_AFTER))
    {
        Unit::WorkingDays
    } else if is(next(1), DAY) {
        Unit::Days
    } else if is(next(1), &["month", "months", "شهر", "شهور", "اشهر", "أشهر"]) {
        Unit::Months
    } else if is(
        next(1),
        &["week", "weeks", "اسبوع", "أسبوع", "اسابيع", "أسابيع"],
    ) {
        Unit::Weeks
    } else if is(next(1), &["year", "years", "سنه", "سنة", "سنين", "سنوات"]) {
        Unit::Years
    } else {
        return None;
    };
    Some((n, unit))
}

fn show(d: jiff::civil::Date) -> (String, String) {
    let (en, ar) = weekday_names(d);
    (format!("{} ({en})", d), format!("{} ({ar})", d))
}

/// Date sums by code. None = not a date question (the model reads it).
pub fn quick_date(text: &str) -> Option<Result<DateAnswer, (&'static str, String)>> {
    quick_date_with(text, None)
}

const WORKING_WORDS: &[&str] = &[
    "working day", "working days", "work day", "work days", "business day", "business days", "يوم شغل", "ايام شغل",
    "أيام شغل", "يوم عمل", "ايام عمل", "أيام عمل", "ايام العمل", "أيام العمل",
];

/// Working days from a to b, both counted: with `ctx` Egypt's holidays are skipped too (H5).
fn working_answer(a: jiff::civil::Date, b: jiff::civil::Date, ctx: Option<&crate::hijri_quick::Ctx>) -> DateAnswer {
    if let Some(c) = ctx {
        let (n, without, skipped) = crate::hijri_quick::working_days(a, b, c);
        let k = skipped.len();
        return DateAnswer {
            en: format!("{n} working days from {a} to {b}, both days counted (weekend Friday + Saturday; {k} of Egypt's holidays skipped; {without} without holidays)"),
            ar: format!("{n} يوم شغل من {a} لـ {b}، اليومين محسوبين (الإجازة جمعة وسبت؛ اتشال {k} من إجازات مصر؛ {without} من غير الإجازات)"),
            result: None,
            working: Some(Working { from: a, to: b, with_holidays: n, without_holidays: without, skipped }),
        };
    }
    let n = working_days_between(a, b, &EGYPT_WEEKEND, &[]);
    DateAnswer {
        en: format!("{n} working days from {a} to {b}, both days counted (weekend Friday + Saturday, no holidays added)"),
        ar: format!("{n} يوم شغل من {a} لـ {b}، اليومين محسوبين (الإجازة جمعة وسبت، من غير إجازات رسمية)"),
        result: None,
        working: None,
    }
}

/// "How many working days in March 2027?": a Gregorian month named with its year, and a count asked.
fn month_working(low: &str, text: &str, ctx: Option<&crate::hijri_quick::Ctx>) -> Option<Result<DateAnswer, (&'static str, String)>> {
    if !has_any(low, WORKING_WORDS) || !has_any(low, &["how many", "count", "number of", "كام", "عدد"]) {
        return None;
    }
    if low.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).count() > 16 {
        return None;
    }
    let (y, m) = crate::hijri_quick::month_year(text)?;
    let a = jiff::civil::Date::new(y, m, 1).ok()?;
    Some(Ok(working_answer(a, a.last_of_month(), ctx)))
}

/// The same, and with `ctx` working days also skip Egypt's holidays (with Ali's fixes), H5.
pub fn quick_date_with(
    text: &str,
    ctx: Option<&crate::hijri_quick::Ctx>,
) -> Option<Result<DateAnswer, (&'static str, String)>> {
    let dates = date_tokens(text);
    let low = strip_marks(text).to_lowercase();
    if dates.is_empty() {
        // H5: "كام يوم شغل في مارس ٢٠٢٧؟" / "working days in March 2027": the whole month
        return month_working(&low, text, ctx);
    }
    let words = low
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .count();
    if words > 16 {
        return None;
    } // a long message with a date in it is for the model, not a sum
      // What is asked (whole words only). No clear date question = the model reads it.
    let working = has_any(
        &low,
        &[
            "working day",
            "working days",
            "work day",
            "work days",
            "business day",
            "business days",
            "يوم شغل",
            "ايام شغل",
            "أيام شغل",
            "يوم عمل",
            "ايام عمل",
            "أيام عمل",
            "ايام العمل",
            "أيام العمل",
        ],
    );
    let days = working || has_any(&low, &["day", "days", "يوم", "ايام", "أيام"]);
    let months = has_any(
        &low,
        &[
            "month",
            "months",
            "شهر",
            "شهور",
            "اشهر",
            "أشهر",
            "week",
            "weeks",
            "اسبوع",
            "أسبوع",
            "اسابيع",
            "أسابيع",
            "year",
            "years",
            "سنه",
            "سنة",
            "سنين",
            "سنوات",
        ],
    );
    let span_q = has_any(
        &low,
        &[
            "between",
            "how many",
            "difference",
            "بين",
            "كام",
            "الفرق",
            "فرق",
        ],
    ) || (days && has_any(&low, &["from", "من"]));
    let back = has_any(
        &low,
        &["before", "ago", "minus", "subtract", "قبل", "اطرح", "ناقص"],
    );
    let sum_q = (days || months)
        && (back
            || low.contains('+')
            || has_any(
                &low,
                &["add", "plus", "after", "later", "زود", "ضيف", "بعد", "زائد"],
            ));
    let weekday_q = has_any(
        &low,
        &[
            "what day",
            "which day",
            "weekday",
            "day of the week",
            "يوم ايه",
            "يوم إيه",
            "ايه اليوم",
            "اي يوم",
            "أي يوم",
            "انهي يوم",
        ],
    );
    let asked = match dates.len() {
        2 => span_q,
        1 => sum_q || weekday_q,
        _ => false,
    };
    if !asked {
        return None;
    }
    if let Some((t, Err(e))) = dates.iter().find(|(_, r)| r.is_err()) {
        return match e {
            DateError::TwoDigitYear(_) => Some(Err(("two_digit_year", t.clone()))),
            DateError::Impossible(_) => Some(Err(("impossible_date", t.clone()))),
            _ => None, // "1.2.3", a phone number: not a date at all
        };
    }
    let ds: Vec<jiff::civil::Date> = dates.iter().map(|(_, r)| *r.as_ref().unwrap()).collect();
    if ds.len() == 2 {
        let (a, b) = (ds[0], ds[1]);
        if working {
            return Some(Ok(working_answer(a, b, ctx)));
        }
        let n = days_between(a, b);
        return Some(Ok(DateAnswer {
            en: format!("{n} days from {a} to {b}"),
            ar: format!("{n} يوم من {a} لـ {b}"),
            result: None,
            working: None,
        }));
    }
    let d = ds[0];
    if sum_q {
        if let Some((n, unit)) = count_in(text, &dates) {
            let n = if back { -n } else { n };
            let r = match unit {
                Unit::Days => add_days(d, n),
                Unit::Weeks => add_days(d, n * 7),
                Unit::WorkingDays => {
                    // with ctx: Egypt's holidays in the years the count can reach are skipped too
                    let hol: Vec<jiff::civil::Date> = match ctx {
                        Some(c) => {
                            let span = (n.abs() / 150 + 1) as i16;
                            let (lo, hi) = if n < 0 {
                                (d.year().saturating_sub(span), d.year())
                            } else {
                                (d.year(), d.year().saturating_add(span))
                            };
                            (lo.max(1)..=hi.min(9998))
                                .flat_map(|y| crate::hijri::egypt_holiday_dates(y, c.calc, c.fixes))
                                .collect()
                        }
                        None => vec![],
                    };
                    add_working_days(d, n, &EGYPT_WEEKEND, &hol)
                }
                Unit::Months => add_months(d, n),
                Unit::Years => add_months(d, n * 12),
            };
            let Ok(out) = r else {
                return Some(Err(("out_of_range", d.to_string())));
            };
            let (en, ar) = show(out);
            let (unit_en, unit_ar) = match unit {
                Unit::Days => ("days", "يوم"),
                Unit::Weeks => ("weeks", "أسبوع"),
                Unit::WorkingDays => ("working days", "يوم شغل"),
                Unit::Months => ("months", "شهر"),
                Unit::Years => ("years", "سنة"),
            };
            let sign = if n < 0 { "−" } else { "+" };
            let holi = if ctx.is_some() && unit == Unit::WorkingDays {
                (" (Egypt's holidays skipped)", " (من غير إجازات مصر)")
            } else {
                ("", "")
            };
            return Some(Ok(DateAnswer {
                en: format!("{en} = {d} {sign} {} {unit_en}{}", n.abs(), holi.0),
                ar: format!("{ar} = {d} {sign} {} {unit_ar}{}", n.abs(), holi.1),
                result: Some(out),
                working: None,
            }));
        }
    }
    if weekday_q {
        let (en, ar) = show(d);
        return Some(Ok(DateAnswer {
            en,
            ar,
            result: Some(d),
            working: None,
        }));
    }
    None
}
