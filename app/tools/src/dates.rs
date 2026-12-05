//! Date maths: exact calendar sums the AI must not guess (rentals, quotes, deadlines).
//!
//! The calendar is done by jiff (Unlicense OR MIT). This file adds the business rules:
//! - Dates are read as ISO (2026-12-03) or the Egyptian order day/month/year (3/12/2026, 03-12-2026),
//!   with Arabic digits allowed. Two-digit years ("3/12/26") are refused: 1926 or 2026?
//! - Impossible dates (31/2/2026) are refused, never "corrected".
//! - Adding months keeps the day when it exists, else the month's last day (31 Jan + 1 month = 28/29 Feb).
//! - Working days: the weekend is Friday + Saturday (Egypt) unless told otherwise; holidays are skipped.

use jiff::civil::{Date, Weekday};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DateError {
    /// The text is not a date in a form we accept.
    Unreadable(String),
    /// "3/12/26": the century is unknown.
    TwoDigitYear(String),
    /// A real form but an impossible day, like 31/2/2026.
    Impossible(String),
    /// The answer would be outside the years 1–9999.
    OutOfRange,
}

/// Egypt's weekend.
pub const EGYPT_WEEKEND: [Weekday; 2] = [Weekday::Friday, Weekday::Saturday];

pub(crate) fn digits_to_ascii(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{0660}'..='\u{0669}' => char::from(b'0' + (c as u32 - 0x0660) as u8),
            '\u{06F0}'..='\u{06F9}' => char::from(b'0' + (c as u32 - 0x06F0) as u8),
            _ => c,
        })
        // invisible direction marks (often pasted with Arabic text) are dropped
        .filter(|c| !matches!(c, '\u{200E}' | '\u{200F}' | '\u{061C}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'))
        .collect()
}

/// Read a date: "2026-12-03", "3/12/2026", "03-12-2026", "3.12.2026", "٣/١٢/٢٠٢٦".
pub fn parse_date(text: &str) -> Result<Date, DateError> {
    let t = digits_to_ascii(text);
    let t = t.trim();
    let parts: Vec<&str> = t.split(['-', '/', '.']).collect();
    let bad = || DateError::Unreadable(text.to_string());
    if parts.len() != 3
        || parts
            .iter()
            .any(|p| p.is_empty() || p.len() > 4 || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(bad());
    }
    let n: Vec<i64> = parts.iter().map(|p| p.parse::<i64>().unwrap()).collect();
    let (y, m, d) = if parts[0].len() == 4 {
        (n[0], n[1], n[2]) // ISO: year first
    } else if parts[2].len() == 4 {
        (n[2], n[1], n[0]) // Egyptian order: day / month / year
    } else if parts[2].len() <= 2 && parts[0].len() <= 2 {
        return Err(DateError::TwoDigitYear(text.to_string()));
    } else {
        return Err(bad());
    };
    if parts[1].len() > 2 || !(1..=9999).contains(&y) {
        return Err(bad());
    }
    Date::new(y as i16, m.clamp(0, 127) as i8, d.clamp(0, 127) as i8)
        .map_err(|_| DateError::Impossible(text.to_string()))
}

/// Days from `a` to `b` (negative when b is earlier). 2026-12-01 → 2026-12-03 = 2.
pub fn days_between(a: Date, b: Date) -> i64 {
    (b.to_jiff_epoch_days() - a.to_jiff_epoch_days()) as i64
}

trait EpochDays {
    fn to_jiff_epoch_days(&self) -> i32;
}
impl EpochDays for Date {
    fn to_jiff_epoch_days(&self) -> i32 {
        // Days since 0001-01-01; jiff does the calendar.
        self.since(Date::constant(1, 1, 1))
            .map(|s| s.get_days())
            .unwrap_or(0)
    }
}

pub fn add_days(d: Date, n: i64) -> Result<Date, DateError> {
    let n = i32::try_from(n).map_err(|_| DateError::OutOfRange)?;
    d.checked_add(
        jiff::Span::new()
            .try_days(n)
            .map_err(|_| DateError::OutOfRange)?,
    )
    .map_err(|_| DateError::OutOfRange)
}

/// Add months; a missing day becomes the month's last day (31 Jan + 1 month = 28 or 29 Feb).
pub fn add_months(d: Date, n: i64) -> Result<Date, DateError> {
    let total = d.year() as i64 * 12 + (d.month() as i64 - 1) + n;
    let (y, m) = (total.div_euclid(12), total.rem_euclid(12) + 1);
    if !(1..=9999).contains(&y) {
        return Err(DateError::OutOfRange);
    }
    let first = Date::new(y as i16, m as i8, 1).map_err(|_| DateError::OutOfRange)?;
    let last_day = first.days_in_month();
    Date::new(y as i16, m as i8, d.day().min(last_day)).map_err(|_| DateError::OutOfRange)
}

fn is_working(d: Date, weekend: &[Weekday], holidays: &[Date]) -> bool {
    !weekend.contains(&d.weekday()) && !holidays.contains(&d)
}

/// Working days from `a` to `b`, BOTH days counted (Sunday → Thursday of one week = 5).
/// If b is before a, the answer is negative (the same days, counted backwards).
pub fn working_days_between(a: Date, b: Date, weekend: &[Weekday], holidays: &[Date]) -> i64 {
    let (lo, hi, sign) = if a <= b { (a, b, 1) } else { (b, a, -1) };
    let total = days_between(lo, hi) + 1;
    let (weeks, rest) = (total / 7, total % 7);
    // Every full week has the same number of working days; count the rest one by one.
    let per_week = 7 - weekend
        .iter()
        .collect::<std::collections::HashSet<_>>()
        .len() as i64;
    let mut n = weeks * per_week;
    let mut d = add_days(lo, weeks * 7).unwrap_or(hi);
    for _ in 0..rest {
        if !weekend.contains(&d.weekday()) {
            n += 1;
        }
        d = d.tomorrow().unwrap_or(d);
    }
    let mut seen = Vec::new();
    for h in holidays {
        if *h >= lo && *h <= hi && !weekend.contains(&h.weekday()) && !seen.contains(h) {
            n -= 1;
            seen.push(*h);
        }
    }
    sign * n
}

/// The date `n` working days after `d` (d itself not counted). n = 0 → d if it is a working day,
/// else the next working day. Negative n goes back. Refuses a week with no working days.
pub fn add_working_days(
    d: Date,
    n: i64,
    weekend: &[Weekday],
    holidays: &[Date],
) -> Result<Date, DateError> {
    if (0..7).all(|i| weekend.contains(&Weekday::from_monday_zero_offset(i).unwrap())) {
        return Err(DateError::OutOfRange);
    }
    let step = |x: Date, back: bool| if back { x.yesterday() } else { x.tomorrow() };
    let mut cur = d;
    if n == 0 {
        while !is_working(cur, weekend, holidays) {
            cur = step(cur, false).map_err(|_| DateError::OutOfRange)?;
        }
        return Ok(cur);
    }
    let back = n < 0;
    let mut left = n.unsigned_abs();
    if left > 3_000_000 {
        return Err(DateError::OutOfRange);
    }
    while left > 0 {
        cur = step(cur, back).map_err(|_| DateError::OutOfRange)?;
        if is_working(cur, weekend, holidays) {
            left -= 1;
        }
    }
    Ok(cur)
}

/// Weekday name in English and Egyptian Arabic.
pub fn weekday_names(d: Date) -> (&'static str, &'static str) {
    match d.weekday() {
        Weekday::Saturday => ("Saturday", "السبت"),
        Weekday::Sunday => ("Sunday", "الأحد"),
        Weekday::Monday => ("Monday", "الاتنين"),
        Weekday::Tuesday => ("Tuesday", "التلات"),
        Weekday::Wednesday => ("Wednesday", "الأربع"),
        Weekday::Thursday => ("Thursday", "الخميس"),
        Weekday::Friday => ("Friday", "الجمعة"),
    }
}
