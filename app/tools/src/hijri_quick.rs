//! Hijri and holiday questions answered by code (Ali's picks H1–H5, 2026-12-05):
//! "النهارده كام هجري؟", "When is 1 Ramadan 1448?", "أول رمضان إمتى؟", "عيد الفطر امتى؟",
//! "3/12/2026 هجري كام؟", "إجازات مصر 2027". A normal sentence is never caught: each kind needs its own
//! clear words (a Hijri mark, a "when" word, a holidays word), and long messages go to the model.
//! Names that are also people's names or words (رجب، شعبان، صفر = "zero") need "month"/"شهر" or a Hijri mark.

use crate::dates::{days_between, digits_to_ascii, parse_date};
use crate::hijri::*;
use crate::quick::strip_marks;
use jiff::civil::Date;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The first day of a Hijri month (1–12).
    Month(u8),
    /// A holiday by its code (see `hijri::Holiday::code`).
    Holiday(&'static str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// Today's Hijri date (H1).
    Today,
    /// A Hijri date → Gregorian (H2).
    ToGregorian(HijriDate),
    /// A Gregorian date → Hijri (H2).
    ToHijri(Date),
    /// When is the next (or current) Ramadan / Eid … ; with a year: that year's (Hijri year 1300–1600
    /// or Gregorian year 1900–2199).
    When {
        event: Event,
        hijri_year: Option<i32>,
        greg_year: Option<i16>,
    },
    /// Egypt's holiday list for a Gregorian year (H4).
    Holidays(i16),
}

pub struct Ctx<'a> {
    pub today: Date,
    pub calc: Calc,
    pub fixes: &'a Fixes,
}

/// What code found. The screen builds the card from these fields; `en` / `ar` are the plain lines kept in
/// the chat history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// "today" | "to_greg" | "to_hijri" | "when" | "holidays"
    pub kind: &'static str,
    pub greg: Option<Date>,
    pub hijri: Option<HijriDate>,
    /// The month is "Egypt announced" (Ali's fix).
    pub announced: bool,
    /// From the moon, in the future, not announced: may move by a day.
    pub expected: bool,
    /// Umm al-Qura is exact here (1300–1600 AH); outside it, an estimate.
    pub in_table: bool,
    /// Days from today to `greg` (negative = in the past).
    pub days_from_today: Option<i64>,
    /// For "when": the event; for a holiday, how many days it lasts and its last day.
    pub event: Option<Event>,
    pub last: Option<Date>,
    pub year: Option<i16>,
    pub holidays: Vec<Holiday>,
    pub en: String,
    pub ar: String,
}

/// Lower case, no marks, Western digits, one Arabic spelling (أ/إ/آ → ا, ة → ه, ى → ي), punctuation → spaces
/// ('/' kept for dates, apostrophes dropped: "prophet's" → "prophets"), "وال…" → "ال…".
pub fn norm(text: &str) -> String {
    let t = digits_to_ascii(&strip_marks(text)).to_lowercase();
    let mut s = String::new();
    let mut prev_digit: Option<bool> = None;
    for c in t.chars() {
        // "2026م", "1448هـ", "9th": numbers and letters become separate words
        let digit = c.is_ascii_digit();
        if c.is_alphanumeric() {
            if prev_digit.is_some_and(|p| p != digit) {
                s.push(' ');
            }
            prev_digit = Some(digit);
        } else {
            prev_digit = None;
        }
        match c {
            '\'' | '’' | '‘' | '`' | 'ʿ' | 'ʾ' => {}
            'أ' | 'إ' | 'آ' | 'ٱ' => s.push('ا'),
            'ة' => s.push('ه'),
            'ى' => s.push('ي'),
            '/' => s.push('/'),
            c if c.is_alphanumeric() => s.push(c),
            _ => s.push(' '),
        }
    }
    s.split_whitespace()
        .map(|w| {
            if w.starts_with("وال") && w.chars().count() > 4 {
                w.chars().skip(1).collect()
            } else {
                w.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn has(padded: &str, phrases: &[&str]) -> bool {
    phrases.iter().any(|p| padded.contains(&format!(" {p} ")))
}

const HIJRI_MARK: &[&str] = &[
    "hijri",
    "hijra",
    "hijriah",
    "hijriya",
    "islamic date",
    "islamic calendar",
    "هجري",
    "الهجري",
    "هجريه",
    "بالهجري",
    "الهجريه",
    "هجرى",
    "هـ",
    "ه",
];
const TODAY: &[&str] = &[
    "today",
    "todays",
    "now",
    "النهارده",
    "النهاردة",
    "انهارده",
    "النهاردا",
    "اليوم",
    "دلوقتي",
    "دلوقت",
    "الحين",
];
const WHEN: &[&str] = &[
    "when",
    "when is",
    "what date",
    "which date",
    "date of",
    "what day",
    "how many days until",
    "how long until",
    "days until",
    "days left",
    "how many days to",
    "امتي",
    "امته",
    "متي",
    "ميعاد",
    "موعد",
    "تاريخ",
    "يوم كام",
    "فاضل كام يوم",
    "باقي كام يوم",
    "كام يوم علي",
    "هيبقي امتي",
    "هييجي امتي",
    "بيبدا امتي",
    "يبدا امتي",
];
const HOLIDAYS: &[&str] = &[
    "holidays",
    "public holidays",
    "official holidays",
    "holiday list",
    "days off",
    "bank holidays",
    "national holidays",
    "اجازات",
    "الاجازات",
    "اجازات رسميه",
    "الاجازات الرسميه",
    "العطلات",
    "عطلات",
    "العطلات الرسميه",
    "الاجازات الرسمية",
    "اجازات مصر",
    "الاجازات في مصر",
];
const GREG_MARK: &[&str] = &[
    "gregorian",
    "miladi",
    "ميلادي",
    "بالميلادي",
    "الميلادي",
    "افرنجي",
    "بالافرنجي",
    "م",
];
const MONTH_WORD: &[&str] = &["month", "شهر"];

/// (code, phrases after `norm`)
const HOLIDAY_NAMES: &[(&str, &[&str])] = &[
    (
        "fitr",
        &[
            "عيد الفطر",
            "العيد الصغير",
            "عيد فطر",
            "eid al fitr",
            "eid ul fitr",
            "eid el fitr",
            "eid alfitr",
            "eid fitr",
            "small eid",
            "eid al fiter",
            "id al fitr",
        ],
    ),
    (
        "adha",
        &[
            "عيد الاضحي",
            "العيد الكبير",
            "عيد اضحي",
            "عيد الضحيه",
            "eid al adha",
            "eid ul adha",
            "eid el adha",
            "eid aladha",
            "eid adha",
            "big eid",
            "bakra eid",
            "bakrid",
        ],
    ),
    (
        "arafat",
        &[
            "وقفه عرفات",
            "يوم عرفه",
            "يوم عرفات",
            "وقفه عرفه",
            "arafat day",
            "day of arafah",
            "day of arafat",
            "arafah day",
            "arafah",
            "arafat",
        ],
    ),
    (
        "new_year",
        &[
            "راس السنه الهجريه",
            "السنه الهجريه الجديده",
            "راس السنه الهجري",
            "islamic new year",
            "hijri new year",
            "new hijri year",
            "muharram new year",
        ],
    ),
    (
        "mawlid",
        &[
            "المولد النبوي",
            "مولد النبي",
            "المولد النبوي الشريف",
            "mawlid",
            "mawlid al nabi",
            "prophets birthday",
            "milad un nabi",
            "mawlid an nabi",
        ],
    ),
    (
        "sham",
        &[
            "شم النسيم",
            "شم نسيم",
            "sham el nessim",
            "sham el nesim",
            "sham al nassim",
            "sham el nasim",
            "sham ennessim",
            "sham elnessim",
            "sham el-nessim",
        ],
    ),
    (
        "coptic_christmas",
        &[
            "عيد الميلاد المجيد",
            "الكريسماس الشرقي",
            "عيد الميلاد",
            "coptic christmas",
            "orthodox christmas",
        ],
    ),
];

/// Month names to look for in free text: (month, normalized phrase, needs "month"/Hijri mark).
fn month_in(words: &[&str]) -> Option<(u8, usize, usize)> {
    for len in (1..=3).rev() {
        for i in 0..words.len().saturating_sub(len - 1) {
            let w: Vec<String> = words[i..i + len]
                .iter()
                .map(|w| {
                    if is_arabic(w) {
                        norm_ar_word(w)
                    } else {
                        norm_en_word(w)
                    }
                })
                .filter(|w| !w.is_empty() && w != "ال")
                .collect();
            if w.is_empty() || w.iter().all(|x| x.bytes().all(|b| b.is_ascii_digit())) {
                continue;
            }
            if let Some(m) = month_key(&w) {
                return Some((m, i, len));
            }
        }
    }
    None
}

/// Read a message. None = not a Hijri/holiday question (the next reader or the model gets it).
/// Err((code, detail)) = a Hijri date was written but can't be right (31 Ramadan): ask, don't guess.
pub fn read(text: &str, today: Date) -> Option<Result<Question, (&'static str, String)>> {
    let n = norm(text);
    let words: Vec<&str> = n.split_whitespace().collect();
    if words.is_empty() || words.len() > 16 {
        return None;
    }
    let p = format!(" {n} ");
    let mark = has(&p, HIJRI_MARK);
    let when = has(&p, WHEN) || (text.trim_end().ends_with(['?', '؟']) && words.len() <= 5);
    let years: Vec<i32> = words
        .iter()
        .filter(|w| w.len() == 4 && w.bytes().all(|b| b.is_ascii_digit()))
        .filter_map(|w| w.parse().ok())
        .collect();
    let greg_year = years
        .iter()
        .copied()
        .find(|y| (1900..=2199).contains(y))
        .map(|y| y as i16);
    let hijri_year = years.iter().copied().find(|y| (1300..=1600).contains(y));
    let holiday = HOLIDAY_NAMES
        .iter()
        .find(|(_, ps)| has(&p, ps))
        .map(|(c, _)| *c);

    // 1. Egypt's holiday list for a year
    if holiday.is_none() && has(&p, HOLIDAYS) {
        let mut y = greg_year.unwrap_or(today.year());
        if greg_year.is_none()
            && has(
                &p,
                &[
                    "next year",
                    "السنه الجايه",
                    "السنه الي جايه",
                    "السنه اللي جايه",
                    "العام القادم",
                    "العام الجاي",
                ],
            )
        {
            y += 1;
        }
        if greg_year.is_none()
            && has(
                &p,
                &[
                    "last year",
                    "السنه اللي فاتت",
                    "السنه الي فاتت",
                    "العام الماضي",
                ],
            )
        {
            y -= 1;
        }
        if !(1900..=2199).contains(&y) {
            return Some(Err(("out_of_range", y.to_string())));
        }
        return Some(Ok(Question::Holidays(y)));
    }

    // 2. a written Hijri date (longest piece of the message that reads as one)
    let stripped = strip_marks(text);
    let raw: Vec<&str> = stripped
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| matches!(c, '?' | '؟' | '!' | '،' | ',' | ':' | '(' | ')'))
        })
        .filter(|w| !w.is_empty())
        .collect();
    let mut bad: Option<String> = None;
    for len in (2..=raw.len().min(7)).rev() {
        for i in 0..=raw.len() - len {
            let piece = raw[i..i + len].join(" ");
            // "3/12/2026 هجري": a year after 1700 written in numbers is a Gregorian date to convert
            let greg_numbers = piece.split_whitespace().any(|w| {
                let w = digits_to_ascii(w);
                w.contains(['/', '-'])
                    && w.rsplit(['/', '-'])
                        .next()
                        .and_then(|y| y.parse::<i32>().ok())
                        .is_some_and(|y| y > 1700)
            });
            if greg_numbers {
                continue;
            }
            match parse_hijri(&piece) {
                Ok(h) => return Some(Ok(Question::ToGregorian(h))),
                Err(HijriError::Impossible(_)) if bad.is_none() => bad = Some(piece),
                _ => {}
            }
        }
    }
    if let Some(b) = bad {
        return Some(Err(("impossible_hijri", b)));
    }

    // 3. a Gregorian date + a Hijri mark → Hijri
    if mark {
        for w in &words {
            if w.matches('/').count() == 2 || (w.matches('-').count() == 2) {
                if let Ok(d) = parse_date(w) {
                    return Some(Ok(Question::ToHijri(d)));
                }
            }
        }
        // dashes became spaces in `norm`: look at the raw words too
        for w in &raw {
            if w.chars().filter(|c| matches!(c, '-' | '/' | '.')).count() == 2 {
                if let Ok(d) = parse_date(w) {
                    return Some(Ok(Question::ToHijri(d)));
                }
            }
        }
    }

    // 4. when is a holiday
    if let Some(code) = holiday {
        if when || words.len() <= 4 {
            return Some(Ok(Question::When {
                event: Event::Holiday(code),
                hijri_year,
                greg_year,
            }));
        }
        return None;
    }

    // 5. when does a Hijri month start
    if let Some((m, _, _)) = month_in(&words) {
        let risky = matches!(m, 2 | 7 | 8); // صفر = zero, رجب / شعبان = people's names
        let context = mark || has(&p, MONTH_WORD) || hijri_year.is_some();
        if when && (!risky || context) {
            return Some(Ok(Question::When {
                event: Event::Month(m),
                hijri_year,
                greg_year: None,
            }));
        }
        return None;
    }

    // 6. today's Hijri date
    if mark && !has(&p, GREG_MARK) {
        let digits = words.iter().any(|w| w.bytes().any(|b| b.is_ascii_digit()));
        if has(&p, TODAY) || (!digits && words.len() <= 6) {
            return Some(Ok(Question::Today));
        }
    }
    None
}

fn wd(d: Date) -> (&'static str, &'static str) {
    crate::dates::weekday_names(d)
}

fn event_name(e: Event) -> (String, String) {
    match e {
        Event::Month(m) => {
            let (en, ar) = MONTHS[(m - 1) as usize];
            (en.to_string(), ar.to_string())
        }
        Event::Holiday(c) => {
            let found = MOON
                .iter()
                .find(|x| x.3 == c)
                .map(|x| (x.4, x.5))
                .or_else(|| FIXED.iter().find(|x| x.2 == c).map(|x| (x.3, x.4)))
                .unwrap_or(("Sham el-Nessim", "شم النسيم"));
            (found.0.to_string(), found.1.to_string())
        }
    }
}

/// All occurrences of an event as (first day, last day), around a Hijri year.
fn occurrences(e: Event, hy: i32, ctx: &Ctx) -> Vec<(Date, Date)> {
    let mut v = Vec::new();
    match e {
        Event::Month(m) => {
            for y in hy - 1..=hy + 1 {
                if let (Ok(a), Ok(n)) = (
                    ctx.fixes.start(y, m, ctx.calc),
                    ctx.fixes.days_in(y, m, ctx.calc),
                ) {
                    v.push((a, a.checked_add(jiff::Span::new().days(n - 1)).unwrap_or(a)));
                }
            }
        }
        Event::Holiday(code) => {
            let gy = from_hijri(
                HijriDate {
                    year: hy.max(1),
                    month: 1,
                    day: 1,
                },
                ctx.calc,
            )
            .map(|d| d.year())
            .unwrap_or(ctx.today.year());
            for y in gy - 1..=gy + 2 {
                let list = egypt_holidays_with(y, ctx.calc, ctx.fixes);
                let days: Vec<Date> = list
                    .iter()
                    .filter(|h| h.code == code)
                    .map(|h| h.date)
                    .collect();
                // group consecutive days (Eid = 3 days)
                for d in days {
                    match v.last_mut() {
                        Some((_, last)) if (d - *last).get_days() == 1 => *last = d,
                        _ => v.push((d, d)),
                    }
                }
            }
            v.sort();
            v.dedup();
            // an Eid that crosses 31 Dec → 1 Jan was split by year: join it
            let mut joined: Vec<(Date, Date)> = Vec::new();
            for (a, b) in v {
                match joined.last_mut() {
                    Some((_, last)) if (a - *last).get_days() == 1 => *last = b,
                    _ => joined.push((a, b)),
                }
            }
            return joined;
        }
    }
    v
}

fn hijri_of(d: Date, ctx: &Ctx) -> Option<(HijriDate, bool)> {
    to_hijri_with(d, ctx.calc, ctx.fixes).ok()
}

/// Work the answer out. Err((code, detail)) = can't answer (outside the years we cover).
pub fn answer(q: &Question, ctx: &Ctx) -> Result<Answer, (&'static str, String)> {
    let range = |s: String| ("out_of_range", s);
    let base = Answer {
        kind: "",
        greg: None,
        hijri: None,
        announced: false,
        expected: false,
        in_table: true,
        days_from_today: None,
        event: None,
        last: None,
        year: None,
        holidays: vec![],
        en: String::new(),
        ar: String::new(),
    };
    let moonish = |d: Date, announced: bool| d > ctx.today && !announced;
    match q {
        Question::Today => {
            let (h, ann) = hijri_of(ctx.today, ctx).ok_or_else(|| range(ctx.today.to_string()))?;
            let (en, ar) = show(h);
            let (we, wa) = wd(ctx.today);
            Ok(Answer {
                kind: "today",
                greg: Some(ctx.today),
                hijri: Some(h),
                announced: ann,
                in_table: in_table(h.year),
                days_from_today: Some(0),
                en: format!("Today is {en} ({we} {})", ctx.today),
                ar: format!("النهارده {ar} ({wa} {})", ctx.today),
                ..base
            })
        }
        Question::ToGregorian(h) => {
            let d = from_hijri_with(*h, ctx.calc, ctx.fixes).map_err(|e| match e {
                HijriError::Impossible(s) => ("impossible_hijri", s),
                _ => range(format!("{}/{}/{}", h.day, h.month, h.year)),
            })?;
            let ann = ctx.fixes.get(h.year, h.month).is_some();
            let (en, ar) = show(*h);
            let (we, wa) = wd(d);
            Ok(Answer {
                kind: "to_greg",
                greg: Some(d),
                hijri: Some(*h),
                announced: ann,
                expected: moonish(d, ann),
                in_table: in_table(h.year),
                days_from_today: Some(days_between(ctx.today, d)),
                en: format!("{en} = {we} {d}"),
                ar: format!("{ar} = {wa} {d}"),
                ..base
            })
        }
        Question::ToHijri(d) => {
            let (h, ann) = hijri_of(*d, ctx).ok_or_else(|| range(d.to_string()))?;
            let (en, ar) = show(h);
            let (we, wa) = wd(*d);
            Ok(Answer {
                kind: "to_hijri",
                greg: Some(*d),
                hijri: Some(h),
                announced: ann,
                expected: moonish(*d, ann),
                in_table: in_table(h.year),
                days_from_today: Some(days_between(ctx.today, *d)),
                en: format!("{we} {d} = {en}"),
                ar: format!("{wa} {d} = {ar}"),
                ..base
            })
        }
        Question::When {
            event,
            hijri_year,
            greg_year,
        } => {
            let hy_now = hijri_of(ctx.today, ctx)
                .map(|x| x.0.year)
                .ok_or_else(|| range(ctx.today.to_string()))?;
            let hy = hijri_year.unwrap_or(hy_now);
            let occ = occurrences(*event, hy, ctx);
            let pick = match (hijri_year, greg_year) {
                (Some(y), _) => occ
                    .iter()
                    .find(|(a, _)| hijri_of(*a, ctx).map(|x| x.0.year) == Some(*y)),
                (None, Some(gy)) => occ.iter().find(|(a, _)| a.year() == *gy),
                (None, None) => occ.iter().find(|(_, b)| *b >= ctx.today),
            };
            let (a, b) = *pick.ok_or_else(|| range(format!("{event:?}")))?;
            let (h, ann) = hijri_of(a, ctx).ok_or_else(|| range(a.to_string()))?;
            let fixed = matches!(event, Event::Holiday("sham" | "coptic_christmas"));
            let (ne, na) = event_name(*event);
            let (we, wa) = wd(a);
            let (he, ha) = show(h);
            let span = (b - a).get_days() + 1;
            let (le, la) = if span > 1 {
                (
                    format!(" to {b} ({span} days)"),
                    format!(" لحد {b} ({span} أيام)"),
                )
            } else {
                (String::new(), String::new())
            };
            Ok(Answer {
                kind: "when",
                greg: Some(a),
                hijri: Some(h),
                announced: ann && !fixed,
                expected: !fixed && moonish(a, ann),
                in_table: in_table(h.year),
                days_from_today: Some(days_between(ctx.today, a)),
                event: Some(*event),
                last: (span > 1).then_some(b),
                en: format!("{ne}: {we} {a}{le} = {he}"),
                ar: format!("{na}: {wa} {a}{la} = {ha}"),
                ..base
            })
        }
        Question::Holidays(y) => {
            let list = egypt_holidays_with(*y, ctx.calc, ctx.fixes);
            let mut days = list.iter().map(|h| h.date).collect::<Vec<_>>();
            days.dedup();
            let en = list
                .iter()
                .map(|h| format!("{} {}", h.date, h.en))
                .collect::<Vec<_>>()
                .join("\n");
            let ar = list
                .iter()
                .map(|h| format!("{} {}", h.date, h.ar))
                .collect::<Vec<_>>()
                .join("\n");
            Ok(Answer {
                kind: "holidays",
                year: Some(*y),
                holidays: list,
                in_table: true,
                en: format!(
                    "Egypt's public holidays in {y} ({} days):\n{en}",
                    days.len()
                ),
                ar: format!("إجازات مصر الرسمية في {y} ({} يوم):\n{ar}", days.len()),
                ..base
            })
        }
    }
}

/// H5: working days between two dates, skipping the weekend and Egypt's holidays (with Ali's fixes).
/// Returns (count with holidays skipped, count without holidays, the holidays that were skipped on work days).
pub fn working_days(a: Date, b: Date, ctx: &Ctx) -> (i64, i64, Vec<Holiday>) {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    let mut hols: Vec<Holiday> = Vec::new();
    for y in lo.year()..=hi.year() {
        hols.extend(
            egypt_holidays_with(y, ctx.calc, ctx.fixes)
                .into_iter()
                .filter(|h| h.date >= lo && h.date <= hi),
        );
    }
    let dates: Vec<Date> = hols.iter().map(|h| h.date).collect();
    let with = crate::dates::working_days_between(a, b, &crate::dates::EGYPT_WEEKEND, &dates);
    let without = crate::dates::working_days_between(a, b, &crate::dates::EGYPT_WEEKEND, &[]);
    let mut skipped: Vec<Holiday> = hols
        .into_iter()
        .filter(|h| !crate::dates::EGYPT_WEEKEND.contains(&h.date.weekday()))
        .collect();
    skipped.dedup_by_key(|h| h.date);
    (with, without, skipped)
}

/// Every Hijri date written in a text (a web page's title + summary), longest readings first, no repeats.
/// Used for H1: what do Egyptian sites say today's Hijri date is?
pub fn find_hijri_dates(text: &str) -> Vec<HijriDate> {
    let stripped = strip_marks(text);
    let raw: Vec<&str> = stripped.split_whitespace().take(400).collect();
    let mut out: Vec<HijriDate> = Vec::new();
    let mut used = vec![false; raw.len()];
    let has_year = |w: &str| {
        crate::dates::digits_to_ascii(w)
            .split(|c: char| !c.is_ascii_digit())
            .any(|n| n.len() >= 3)
    };
    // pass 0: pieces that end with their year ("30 صفر 1464هـ") first, so "1464هـ 1 ربيع الأول" can't take
    // the year of the date before it; pass 1: the other orders ("1464 صفر 30")
    for pass in 0..2 {
        for len in (2..=raw.len().min(6)).rev() {
            for i in 0..=raw.len() - len {
                if pass == 0 && !has_year(raw[i + len - 1]) {
                    continue;
                }
                if used[i..i + len].iter().any(|u| *u) {
                    continue;
                }
                // a piece holding two years ("1464هـ 1 ربيع الأول 1464هـ") borrows from its neighbour: skip it
                let years = raw[i..i + len].iter().filter(|w| has_year(w)).count();
                if years > 1 {
                    continue;
                }
                let piece = raw[i..i + len].join(" ");
                if let Ok(h) = parse_hijri(&piece) {
                    if h.year >= 1300 && h.year <= 1700 {
                        used[i..i + len].iter_mut().for_each(|u| *u = true);
                        if !out.contains(&h) {
                            out.push(h);
                        }
                    }
                }
            }
        }
    }
    out
}

const MONTHS_EN: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];
const MONTHS_AR: [&[&str]; 12] = [
    &["يناير", "كانون الثاني"],
    &["فبراير", "شباط"],
    &["مارس", "اذار"],
    &["ابريل", "نيسان"],
    &["مايو", "ايار"],
    &["يونيو", "يونيه", "حزيران"],
    &["يوليو", "يوليه", "تموز"],
    &["اغسطس", "اب"],
    &["سبتمبر", "ايلول"],
    &["اكتوبر", "تشرين الاول"],
    &["نوفمبر", "تشرين الثاني"],
    &["ديسمبر", "كانون الاول"],
];

/// One Gregorian month named next to a year ("مارس ٢٠٢٧", "March 2027", "Mar 2027", "2027 مارس"), else None.
/// Two different months named: None (not clear which one).
pub fn month_year(text: &str) -> Option<(i16, i8)> {
    let n = norm(text);
    let w: Vec<&str> = n.split_whitespace().collect();
    let year = |s: &str| s.parse::<i16>().ok().filter(|y| (1900..=2200).contains(y));
    let mut found: Vec<(i16, i8)> = vec![];
    for m in 0..12 {
        let en = MONTHS_EN[m];
        let names: Vec<String> = [en.to_string(), en[..3].to_string()].into_iter().chain(MONTHS_AR[m].iter().map(|a| norm(a))).collect();
        for name in &names {
            let k = name.split_whitespace().count();
            for i in 0..w.len().saturating_sub(k - 1) {
                if w[i..i + k].join(" ") != *name {
                    continue;
                }
                // "مارس 2027", "مارس سنة 2027", "March of 2027"
                let skip = w.get(i + k).is_some_and(|s| ["سنه", "سنة", "عام", "year", "of"].contains(s)) as usize;
                let after = w.get(i + k + skip).and_then(|s| year(s));
                let before = if i > 0 { year(w[i - 1]) } else { None };
                // "15 مارس 2027" is a day, not a month: skip when a day number comes first
                let day_first = i > 0 && w[i - 1].parse::<u8>().is_ok_and(|d| (1..=31).contains(&d));
                if let (Some(y), false) = (after.or(before), day_first) {
                    if !found.contains(&(y, m as i8 + 1)) {
                        found.push((y, m as i8 + 1));
                    }
                }
            }
        }
    }
    if found.len() == 1 { Some(found[0]) } else { None }
}

/// Does a text name this exact Gregorian day ("5 ديسمبر 2026", "December 5, 2026", "05/12/2026", "2026-12-05")?
/// A web page about today's Hijri date must say which day it means, or it may be an old page.
pub fn mentions_day(text: &str, d: Date) -> bool {
    let n = norm(text);
    let p = format!(" {n} ");
    let (day, m, y) = (d.day(), d.month() as usize, d.year());
    let en = MONTHS_EN[m - 1];
    let short = &en[..3];
    let year_ok = p.contains(&format!(" {y} "));
    let named = [
        format!(" {day} {en} "),
        format!(" {en} {day} "),
        format!(" {day} {short} "),
        format!(" {short} {day} "),
    ]
    .iter()
    .any(|x| p.contains(x.as_str()))
        || MONTHS_AR[m - 1]
            .iter()
            .any(|a| p.contains(&format!(" {day} {a} ")) || p.contains(&format!(" {day} من {a} ")));
    if named && year_ok {
        return true;
    }
    let raw = digits_to_ascii(&strip_marks(text));
    raw.split(|c: char| c.is_whitespace() || matches!(c, ',' | '،' | '(' | ')' | '|'))
        .filter(|w| w.chars().filter(|c| matches!(c, '-' | '/' | '.')).count() == 2)
        .any(|w| parse_date(w.trim_end_matches('.')) == Ok(d))
}
