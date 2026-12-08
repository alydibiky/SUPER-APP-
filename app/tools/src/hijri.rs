//! Hijri dates and Egypt's public holidays: exact calendar work the AI must not guess.
//!
//! The calendars come from icu_calendar (Unicode-3.0, the Unicode ICU4X project). Two ways to count:
//! - `Calc::UmmAlQura`: Saudi Arabia's published table (KACST), from 1300 AH (1882) to 1600 AH (2174).
//!   Outside that range it is only an estimate, and `in_table` says so.
//! - `Calc::Tabular`: the fixed 30-year cycle ("civil" / Kuwaiti algorithm), same every year, never sighted.
//!
//! Egypt decides each month by Dar al-Ifta's sighting, so a real Egyptian date can be one day away from
//! both. Holidays from the moon are therefore marked `Kind::Moon` ("expected"), and every holiday can
//! still be moved by a government decree (often to a Thursday).
//!
//! Easter (for Sham el-Nessim) is the Coptic Orthodox one: the Julian computus, shown in the Gregorian calendar.

use crate::dates::digits_to_ascii;
use icu_calendar::cal::hijri::{
    TabularAlgorithm, TabularAlgorithmEpoch, TabularAlgorithmLeapYears,
};
use icu_calendar::cal::{Hijri, Iso};
use icu_calendar::Date as IcuDate;
use jiff::civil::Date;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Calc {
    UmmAlQura,
    Tabular,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct HijriDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HijriError {
    /// Not a Hijri date in a form we accept.
    Unreadable(String),
    /// A real form but an impossible day, like 30 Shaban in a 29-day Shaban.
    Impossible(String),
    /// Outside the years we answer for (1–9999 AD, 1–9666 AH).
    OutOfRange,
}

/// The years of the Saudi Umm al-Qura table; outside it Umm al-Qura is only an estimate.
pub fn in_table(year: i32) -> bool {
    (1300..=1600).contains(&year)
}

fn tabular() -> Hijri<TabularAlgorithm> {
    Hijri::new_tabular(
        TabularAlgorithmLeapYears::TypeII,
        TabularAlgorithmEpoch::Friday,
    )
}

/// A Gregorian date → Hijri.
pub fn to_hijri(d: Date, calc: Calc) -> Result<HijriDate, HijriError> {
    let iso = IcuDate::try_new_iso(d.year() as i32, d.month() as u8, d.day() as u8)
        .map_err(|_| HijriError::OutOfRange)?;
    let (year, month, day) = match calc {
        Calc::UmmAlQura => {
            let h = iso.to_calendar(Hijri::new_umm_al_qura());
            (
                h.year().extended_year(),
                h.month().ordinal,
                h.day_of_month().0,
            )
        }
        Calc::Tabular => {
            let h = iso.to_calendar(tabular());
            (
                h.year().extended_year(),
                h.month().ordinal,
                h.day_of_month().0,
            )
        }
    };
    if year < 1 {
        return Err(HijriError::OutOfRange);
    }
    Ok(HijriDate { year, month, day })
}

/// A Hijri date → Gregorian. An impossible day (30 of a 29-day month) is refused, never moved.
pub fn from_hijri(h: HijriDate, calc: Calc) -> Result<Date, HijriError> {
    let bad = || HijriError::Impossible(format!("{}/{}/{}", h.day, h.month, h.year));
    if !(1..=9666).contains(&h.year) {
        return Err(HijriError::OutOfRange);
    }
    if !(1..=12).contains(&h.month) || !(1..=30).contains(&h.day) {
        return Err(bad());
    }
    let iso = match calc {
        Calc::UmmAlQura => {
            IcuDate::try_new_hijri_with_calendar(h.year, h.month, h.day, Hijri::new_umm_al_qura())
                .map(|x| x.to_calendar(Iso))
        }
        Calc::Tabular => IcuDate::try_new_hijri_with_calendar(h.year, h.month, h.day, tabular())
            .map(|x| x.to_calendar(Iso)),
    }
    .map_err(|_| bad())?;
    // icu may keep a day the month doesn't have; check the round trip so nothing is silently moved
    let back = to_hijri_iso(&iso, calc);
    if back != (h.year, h.month, h.day) {
        return Err(bad());
    }
    let y = iso.year().extended_year();
    if !(1..=9999).contains(&y) {
        return Err(HijriError::OutOfRange);
    }
    Date::new(
        y as i16,
        iso.month().ordinal as i8,
        iso.day_of_month().0 as i8,
    )
    .map_err(|_| HijriError::OutOfRange)
}

fn to_hijri_iso(iso: &IcuDate<Iso>, calc: Calc) -> (i32, u8, u8) {
    match calc {
        Calc::UmmAlQura => {
            let h = iso.to_calendar(Hijri::new_umm_al_qura());
            (
                h.year().extended_year(),
                h.month().ordinal,
                h.day_of_month().0,
            )
        }
        Calc::Tabular => {
            let h = iso.to_calendar(tabular());
            (
                h.year().extended_year(),
                h.month().ordinal,
                h.day_of_month().0,
            )
        }
    }
}

/// Days in a Hijri month (29 or 30).
pub fn month_days(year: i32, month: u8, calc: Calc) -> Result<u8, HijriError> {
    from_hijri(
        HijriDate {
            year,
            month,
            day: 1,
        },
        calc,
    )?;
    Ok(
        if from_hijri(
            HijriDate {
                year,
                month,
                day: 30,
            },
            calc,
        )
        .is_ok()
        {
            30
        } else {
            29
        },
    )
}

/// Month names: (English, Arabic).
pub const MONTHS: [(&str, &str); 12] = [
    ("Muharram", "محرم"),
    ("Safar", "صفر"),
    ("Rabi al-Awwal", "ربيع الأول"),
    ("Rabi al-Akhir", "ربيع الآخر"),
    ("Jumada al-Ula", "جمادى الأولى"),
    ("Jumada al-Akhirah", "جمادى الآخرة"),
    ("Rajab", "رجب"),
    ("Shaban", "شعبان"),
    ("Ramadan", "رمضان"),
    ("Shawwal", "شوال"),
    ("Dhu al-Qadah", "ذو القعدة"),
    ("Dhu al-Hijjah", "ذو الحجة"),
];

/// "9 Ramadan 1447 AH" / "٩ رمضان ١٤٤٧ هـ" (digits stay Western in Arabic, like the rest of the app's numbers).
pub fn show(h: HijriDate) -> (String, String) {
    let (en, ar) = MONTHS[(h.month - 1) as usize];
    (
        format!("{} {} {} AH", h.day, en, h.year),
        format!("{} {} {} هـ", h.day, ar, h.year),
    )
}

// ---------- reading a Hijri date that Ali typed ----------

pub(crate) fn norm_ar_word(w: &str) -> String {
    let mut s: String = w
        .chars()
        .filter(|c| !matches!(*c, '\u{064B}'..='\u{065F}' | '\u{0640}' | '\u{0670}'))
        .map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ة' => 'ه',
            'ى' => 'ي',
            _ => c,
        })
        .collect();
    // "ذوالحجة" / "ذيالقعدة" typed as one word
    for glued in ["ذوال", "ذيال", "ذو", "ذي"] {
        if let Some(rest) = s.strip_prefix(glued).filter(|r| r.chars().count() >= 2) {
            return format!("ذو{}", norm_ar_word(rest));
        }
    }
    if s.chars().count() > 3 && s.starts_with("ال") {
        s = s.chars().skip(2).collect();
    }
    match s.as_str() {
        "اول" | "اولي" | "1" => "1".into(),
        "ثاني" | "ثانيه" | "تاني" | "تانيه" | "اخر" | "اخره" | "اخير" | "اخيره" | "2" => {
            "2".into()
        }
        "ذي" | "ذوال" | "ذول" => "ذو".into(),
        "جماد" | "جمادي" | "جمادا" => "جمادي".into(),
        "قعده" | "قعد" => "قعده".into(),
        "حجه" | "حج" => "حجه".into(),
        _ => s,
    }
}

pub(crate) fn norm_en_word(w: &str) -> String {
    let s: String = w
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    // numbers and Roman numerals are kept as they are (never letter-cleaned: "1447" must stay 1447)
    if s.bytes().all(|b| b.is_ascii_digit()) {
        return s;
    }
    match s.as_str() {
        "i" => return "1".into(),
        "ii" => return "2".into(),
        "al" | "el" | "ul" | "il" | "ar" | "ad" | "as" | "an" | "us" => return "".into(),
        _ => {}
    }
    // strip a glued article: "alawwal", "ulawwal", "elhijja"
    let s = ["al", "el", "ul", "il"]
        .iter()
        .find_map(|p| {
            s.strip_prefix(p)
                .filter(|r| r.len() >= 3)
                .map(str::to_string)
        })
        .unwrap_or(s);
    let t = s
        .replace("dh", "d")
        .replace("th", "t")
        .replace("kh", "k")
        .replace('q', "k")
        .replace("ou", "u")
        .replace("oo", "u")
        .replace('o', "u")
        .replace("ee", "i")
        .replace('e', "i");
    let mut d = String::new();
    for c in t.chars() {
        if !d.ends_with(c) {
            d.push(c);
        }
    }
    let t = d.trim_end_matches('h').to_string();
    match t.as_str() {
        "i" | "1" | "first" | "awal" | "ula" | "ulaa" | "awla" | "uula" => "1".into(),
        "ii" | "2" | "sicund" | "tani" | "sani" | "akir" | "akirah" | "akira" | "akar" | "akr"
        | "tanya" | "tania" | "tanyia" | "akira2" => "2".into(),
        "du" | "dul" | "zu" | "zul" | "tu" | "tul" | "di" | "dil" | "zi" | "zil" => "du".into(),
        "jumada" | "jumadi" | "jamada" | "jamadi" | "jumad" => "jumada".into(),
        "rabi" | "rabia" | "rabiu" | "rabii" | "rabiul" | "rabiil" | "rabial" => "rabi".into(),
        "kada" | "kida" | "kaada" | "kiada" | "kada2" => "kada".into(),
        "hija" | "hijja" | "haj" | "haja" | "hijj" => "hija".into(),
        "muharam" | "muharum" => "muharam".into(),
        "sha" | "shaban" | "shaaban" => "shaban".into(),
        "ramadan" | "ramazan" => "ramadan".into(),
        _ => t,
    }
}

const KEYS: [&[&str]; 12] = [
    &["muharam", "محرم"],
    &["safar", "صفر"],
    &["rabi1", "ربيع1"],
    &["rabi2", "ربيع2"],
    &["jumada1", "جمادي1"],
    &["jumada2", "جمادي2"],
    &["rajab", "رجب"],
    &["shaban", "شعبان"],
    &["ramadan", "رمضان"],
    &["shawal", "شوال"],
    &["dukada", "ذوقعده"],
    &["duhija", "ذوحجه"],
];

const ERA: &[&str] = &[
    "ah",
    "h",
    "hijri",
    "هـ",
    "ه",
    "هجري",
    "هجريه",
    "هجرية",
    "سنه",
    "سنة",
    "عام",
    "of",
    "يوم",
    "day",
    "the",
    "th",
    "st",
    "nd",
    "rd",
    "لعام",
    "من",
    "في",
];
const BASES: &[&str] = &["rabi", "jumada", "ربيع", "جمادي"];

pub(crate) fn month_key(words: &[String]) -> Option<u8> {
    let key: String = words.concat();
    KEYS.iter()
        .position(|ks| ks.contains(&key.as_str()))
        .map(|i| i as u8 + 1)
}

pub(crate) fn is_arabic(w: &str) -> bool {
    w.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
}

/// Read a Hijri date Ali typed: "9 Ramadan 1447", "٩ رمضان ١٤٤٧ هـ", "1 Rabi al-Awwal 1447 AH",
/// "15/9/1447 هـ" (day/month/year with a Hijri mark). Anything unclear is refused, never guessed.
pub fn parse_hijri(text: &str) -> Result<HijriDate, HijriError> {
    let bad = || HijriError::Unreadable(text.to_string());
    let t = digits_to_ascii(text);
    // split digits from letters ("١٤٤٧هـ", "9th") and treat punctuation as spaces
    let mut s = String::new();
    let mut prev: Option<char> = None;
    for c in t.chars() {
        // apostrophes and dots join ("Sha'ban", "A.H."); other punctuation separates
        if matches!(c, '\'' | '’' | '‘' | '`' | 'ʿ' | 'ʾ' | '.') {
            continue;
        }
        let c = if matches!(c, ',' | '،' | '-' | '_' | '(' | ')' | '\n' | '\r' | '\t') {
            ' '
        } else {
            c
        };
        if let Some(p) = prev {
            if (p.is_ascii_digit() && c.is_alphabetic())
                || (p.is_alphabetic() && c.is_ascii_digit())
            {
                s.push(' ');
            }
        }
        s.push(c);
        prev = Some(c);
    }
    let raw: Vec<&str> = s
        .split_whitespace()
        .filter(|w| w.chars().any(|c| c.is_alphanumeric() || c == '/'))
        .collect();
    // numeric form with a Hijri mark: 15/9/1447 هـ
    if let Some(num) = raw.iter().find(|w| w.contains('/')) {
        let others: Vec<&&str> = raw.iter().filter(|w| !w.contains('/')).collect();
        let marked = others.iter().any(|w| {
            matches!(norm_ar_word(w).as_str(), "ه" | "هـ" | "هجري" | "هجريه")
                || matches!(w.to_lowercase().as_str(), "ah" | "h" | "hijri")
        });
        if !marked
            || others.iter().any(|w| {
                !ERA.contains(&norm_ar_word(w).as_str())
                    && !ERA.contains(&w.to_lowercase().as_str())
            })
        {
            return Err(bad());
        }
        let p: Vec<&str> = num.split('/').collect();
        if p.len() != 3
            || p[2].len() < 3
            || p[0].len() > 2
            || p[1].len() > 2
            || p.iter()
                .any(|x| x.is_empty() || !x.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(bad());
        }
        let (d, m, y) = (
            p[0].parse::<u8>().map_err(|_| bad())?,
            p[1].parse::<u8>().map_err(|_| bad())?,
            p[2].parse::<i32>().map_err(|_| bad())?,
        );
        return check(
            HijriDate {
                year: y,
                month: m,
                day: d,
            },
            text,
        );
    }
    // Hijri marks and filler words are dropped first (checked on the word as typed), then articles
    let words: Vec<String> = raw
        .iter()
        .filter(|w| !ERA.contains(&w.to_lowercase().as_str()))
        .map(|w| {
            if is_arabic(w) {
                norm_ar_word(w)
            } else {
                norm_en_word(w)
            }
        })
        .filter(|w| !w.is_empty() && w != "ال")
        .collect();
    let mut year: Option<i32> = None;
    let mut day: Option<u8> = None;
    let mut month_words: Vec<String> = Vec::new();
    for (i, w) in words.iter().enumerate() {
        if w.bytes().all(|b| b.is_ascii_digit()) {
            let after_base = i > 0
                && BASES.contains(&words[i - 1].as_str())
                && w.len() == 1
                && matches!(w.as_str(), "1" | "2");
            if after_base {
                month_words.push(w.clone());
            } else if (3..=4).contains(&w.len()) {
                if year.replace(w.parse().map_err(|_| bad())?).is_some() {
                    return Err(bad());
                }
            } else if w.len() <= 2 {
                if day.replace(w.parse().map_err(|_| bad())?).is_some() {
                    return Err(bad());
                }
            } else {
                return Err(bad());
            }
        } else if w.is_empty() || w == "ال" || ERA.contains(&w.as_str()) {
            continue;
        } else {
            month_words.push(w.clone());
        }
    }
    let (Some(year), Some(day), Some(month)) = (year, day, month_key(&month_words)) else {
        return Err(bad());
    };
    check(HijriDate { year, month, day }, text)
}

fn check(h: HijriDate, text: &str) -> Result<HijriDate, HijriError> {
    if !(1..=12).contains(&h.month) || !(1..=30).contains(&h.day) {
        return Err(HijriError::Impossible(text.to_string()));
    }
    if !(1..=9666).contains(&h.year) {
        return Err(HijriError::OutOfRange);
    }
    Ok(h)
}

// ---------- Egypt's public holidays ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Same Gregorian day every year.
    Fixed,
    /// From the Coptic Orthodox Easter (computed exactly).
    Easter,
    /// From the Hijri calendar: expected, Egypt's sighting can move it by a day.
    Moon,
    /// From the Hijri calendar, in a month Ali marked "Egypt announced" (Settings → Dates).
    Announced,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holiday {
    pub date: Date,
    /// Stable name for screens and tests: "coptic_christmas", "jan25", "sinai", "labour", "jun30",
    /// "jul23", "armed_forces", "sham", "new_year", "mawlid", "fitr", "arafat", "adha".
    pub code: &'static str,
    pub en: &'static str,
    pub ar: &'static str,
    pub kind: Kind,
}

/// Coptic Orthodox Easter Sunday (Gregorian date), years 1900–2199.
pub fn orthodox_easter(year: i16) -> Option<Date> {
    if !(1900..=2199).contains(&year) {
        return None;
    }
    let y = year as i32;
    let (a, b, c) = (y % 4, y % 7, y % 19);
    let d = (19 * c + 15) % 30;
    let e = (2 * a + 4 * b - d + 34) % 7;
    let month = (d + e + 114) / 31; // Julian month
    let day = (d + e + 114) % 31 + 1; // Julian day
    let julian_to_gregorian = y / 100 - y / 400 - 2; // 13 days in 1900–2099, 14 in 2100–2199
    Date::new(year, month as i8, day as i8)
        .ok()?
        .checked_add(jiff::Span::new().days(julian_to_gregorian as i64))
        .ok()
}

pub const FIXED: [(i8, i8, &str, &str, &str); 7] = [
    (
        1,
        7,
        "coptic_christmas",
        "Coptic Christmas",
        "عيد الميلاد المجيد",
    ),
    (
        1,
        25,
        "jan25",
        "January 25 Revolution and Police Day",
        "ثورة 25 يناير وعيد الشرطة",
    ),
    (4, 25, "sinai", "Sinai Liberation Day", "عيد تحرير سيناء"),
    (5, 1, "labour", "Labour Day", "عيد العمال"),
    (6, 30, "jun30", "June 30 Revolution", "ثورة 30 يونيو"),
    (7, 23, "jul23", "July 23 Revolution", "ثورة 23 يوليو"),
    (
        10,
        6,
        "armed_forces",
        "Armed Forces Day",
        "عيد القوات المسلحة",
    ),
];

/// (month, day, how many days, code, English, Arabic)
pub const MOON: [(u8, u8, u8, &str, &str, &str); 5] = [
    (1, 1, 1, "new_year", "Islamic New Year", "رأس السنة الهجرية"),
    (
        3,
        12,
        1,
        "mawlid",
        "Prophet's Birthday",
        "المولد النبوي الشريف",
    ),
    (10, 1, 3, "fitr", "Eid al-Fitr", "عيد الفطر"),
    (12, 9, 1, "arafat", "Arafat Day", "وقفة عرفات"),
    (12, 10, 3, "adha", "Eid al-Adha", "عيد الأضحى"),
];

/// Egypt's usual public holidays in a Gregorian year, in date order. Moon days use `calc`.
/// A Hijri holiday can fall twice in one year (Eid al-Fitr in 2000): both are listed.
pub fn egypt_holidays(year: i16, calc: Calc) -> Vec<Holiday> {
    egypt_holidays_with(year, calc, &Fixes::default())
}

/// The same, with Ali's "Egypt announced" fixes: a fixed month's holidays move with it and are `Announced`.
pub fn egypt_holidays_with(year: i16, calc: Calc, fixes: &Fixes) -> Vec<Holiday> {
    let mut out = Vec::new();
    for (m, d, code, en, ar) in FIXED {
        if let Ok(date) = Date::new(year, m, d) {
            out.push(Holiday {
                date,
                code,
                en,
                ar,
                kind: Kind::Fixed,
            });
        }
    }
    if let Some(easter) = orthodox_easter(year) {
        if let Ok(date) = easter.checked_add(jiff::Span::new().days(1)) {
            out.push(Holiday {
                date,
                code: "sham",
                en: "Sham el-Nessim",
                ar: "شم النسيم",
                kind: Kind::Easter,
            });
        }
    }
    let (Ok(jan1), Ok(dec31)) = (Date::new(year, 1, 1), Date::new(year, 12, 31)) else {
        return out;
    };
    let (Ok(h1), Ok(h2)) = (to_hijri(jan1, calc), to_hijri(dec31, calc)) else {
        return out;
    };
    for hy in h1.year - 1..=h2.year {
        for (m, d, n, code, en, ar) in MOON {
            let Ok(start) = from_hijri_with(
                HijriDate {
                    year: hy,
                    month: m,
                    day: d,
                },
                calc,
                fixes,
            ) else {
                continue;
            };
            let kind = if fixes.get(hy, m).is_some() {
                Kind::Announced
            } else {
                Kind::Moon
            };
            for k in 0..n as i64 {
                let Ok(date) = start.checked_add(jiff::Span::new().days(k)) else {
                    continue;
                };
                if date.year() == year {
                    out.push(Holiday {
                        date,
                        code,
                        en,
                        ar,
                        kind,
                    });
                }
            }
        }
    }
    out.sort_by_key(|h| h.date);
    out
}

// ---------- "Egypt announced": Ali's per-month fixes ----------

/// For some Hijri months, Egypt's first day is 1 day earlier (-1), the same (0) or 1 day later (+1)
/// than the chosen calendar. Kept on the laptop (Settings → Dates). 0 = "Egypt confirmed it".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fixes(pub std::collections::BTreeMap<(i32, u8), i8>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FixError {
    /// Only -1, 0 or +1.
    Offset,
    /// The month itself does not exist (month 13, year 0).
    Month,
    /// The fix would make this month or the one before it shorter than 29 or longer than 30 days.
    Length { year: i32, month: u8, days: i64 },
}

fn next_month(y: i32, m: u8) -> (i32, u8) {
    if m == 12 {
        (y + 1, 1)
    } else {
        (y, m + 1)
    }
}
fn prev_month(y: i32, m: u8) -> (i32, u8) {
    if m == 1 {
        (y - 1, 12)
    } else {
        (y, m - 1)
    }
}

impl Fixes {
    pub fn get(&self, year: i32, month: u8) -> Option<i8> {
        self.0.get(&(year, month)).copied()
    }

    /// First day of a Hijri month after the fix.
    pub fn start(&self, year: i32, month: u8, calc: Calc) -> Result<Date, HijriError> {
        let base = from_hijri(
            HijriDate {
                year,
                month,
                day: 1,
            },
            calc,
        )?;
        let off = self.get(year, month).unwrap_or(0) as i64;
        base.checked_add(jiff::Span::new().days(off))
            .map_err(|_| HijriError::OutOfRange)
    }

    /// Days in a month after the fixes (next month's first day − this month's first day).
    pub fn days_in(&self, year: i32, month: u8, calc: Calc) -> Result<i64, HijriError> {
        let (ny, nm) = next_month(year, month);
        let a = self.start(year, month, calc)?;
        let b = self.start(ny, nm, calc)?;
        Ok((b - a).get_days() as i64)
    }

    /// Set (Some) or clear (None) one month's fix. Refused, changing nothing, when a month would
    /// no longer have 29 or 30 days: Egypt never announces such a month.
    pub fn set(
        &mut self,
        year: i32,
        month: u8,
        offset: Option<i8>,
        calc: Calc,
    ) -> Result<(), FixError> {
        if !(1..=12).contains(&month) || !(1..=9665).contains(&year) {
            return Err(FixError::Month);
        }
        if offset.is_some_and(|o| !(-1..=1).contains(&o)) {
            return Err(FixError::Offset);
        }
        let mut next = self.clone();
        match offset {
            Some(o) => next.0.insert((year, month), o),
            None => next.0.remove(&(year, month)),
        };
        let (py, pm) = prev_month(year, month);
        for (y, m) in [(py, pm), (year, month)] {
            if y < 1 {
                continue;
            }
            let days = next.days_in(y, m, calc).map_err(|_| FixError::Month)?;
            if !(29..=30).contains(&days) {
                return Err(FixError::Length {
                    year: y,
                    month: m,
                    days,
                });
            }
        }
        *self = next;
        Ok(())
    }

    /// Check a whole set at once (as saved on disk): offsets ±1 and every fixed month and the one before it 29–30
    /// days. A set built with `set_deduced` passes even when one of its fixes alone would not.
    pub fn check(&self, calc: Calc) -> Result<(), FixError> {
        for (&(y, m), &o) in &self.0 {
            if !(1..=12).contains(&m) || !(1..=9665).contains(&y) {
                return Err(FixError::Month);
            }
            if !(-1..=1).contains(&o) {
                return Err(FixError::Offset);
            }
            for (cy, cm) in [prev_month(y, m), (y, m)] {
                if cy < 1 {
                    continue;
                }
                let days = self.days_in(cy, cm, calc).map_err(|_| FixError::Month)?;
                if !(29..=30).contains(&days) {
                    return Err(FixError::Length { year: cy, month: cm, days });
                }
            }
        }
        Ok(())
    }

    /// Like `set`, but when the fix forces a neighbour month to move too (else it would have 28 or 31 days),
    /// that month is moved by the one day that keeps it 29–30, and so on (up to 12 months each way).
    /// Returns every change made, the asked one first. Refused, changing nothing, when a forced move would
    /// go past ±1 or change a month Ali already fixed himself.
    pub fn set_deduced(
        &mut self,
        year: i32,
        month: u8,
        offset: Option<i8>,
        calc: Calc,
    ) -> Result<Vec<(i32, u8, Option<i8>)>, FixError> {
        if !(1..=12).contains(&month) || !(1..=9665).contains(&year) {
            return Err(FixError::Month);
        }
        if offset.is_some_and(|o| !(-1..=1).contains(&o)) {
            return Err(FixError::Offset);
        }
        let mut next = self.clone();
        match offset {
            Some(o) => next.0.insert((year, month), o),
            None => next.0.remove(&(year, month)),
        };
        let mut changes = vec![(year, month, offset)];
        // backward: the month before must end where this one starts
        for (dir_back, mut cur) in [(true, (year, month)), (false, (year, month))] {
            for _ in 0..12 {
                // the month whose length is checked, and the neighbour that would move
                let (chk, nb) = if dir_back {
                    let p = prev_month(cur.0, cur.1);
                    (p, p)
                } else {
                    (cur, next_month(cur.0, cur.1))
                };
                if chk.0 < 1 || nb.0 < 1 {
                    break;
                }
                let days = next.days_in(chk.0, chk.1, calc).map_err(|_| FixError::Month)?;
                if (29..=30).contains(&days) {
                    break;
                }
                // 31 days: the month before starts a day later / the month after starts a day earlier; 28: the opposite
                let step: i64 = match (days, dir_back) {
                    (31, true) | (28, false) => 1,
                    (28, true) | (31, false) => -1,
                    _ => return Err(FixError::Length { year: chk.0, month: chk.1, days }),
                };
                let old = next.get(nb.0, nb.1).unwrap_or(0) as i64;
                let new = old + step;
                if self.get(nb.0, nb.1).is_some() || !(-1..=1).contains(&new) {
                    return Err(FixError::Length { year: chk.0, month: chk.1, days });
                }
                next.0.insert(nb, new as i8);
                changes.push((nb.0, nb.1, Some(new as i8)));
                cur = nb;
            }
        }
        // every month touched, and the ones around them, must be 29–30 days
        for &(y, m, _) in &changes {
            for (cy, cm) in [prev_month(y, m), (y, m)] {
                if cy < 1 {
                    continue;
                }
                let days = next.days_in(cy, cm, calc).map_err(|_| FixError::Month)?;
                if !(29..=30).contains(&days) {
                    return Err(FixError::Length { year: cy, month: cm, days });
                }
            }
        }
        *self = next;
        Ok(changes)
    }

    /// Make the laptop say Egypt's date `h` on `today` (the "Use Egypt's date" button). Returns the changes.
    pub fn align(&mut self, today: Date, h: HijriDate, calc: Calc) -> Result<Vec<(i32, u8, Option<i8>)>, FixError> {
        if !(1..=30).contains(&h.day) {
            return Err(FixError::Month);
        }
        // already Egypt's date: nothing to change
        if to_hijri_with(today, calc, self).map(|x| x.0) == Ok(h) {
            return Ok(vec![]);
        }
        let base = from_hijri(HijriDate { day: 1, ..h }, calc).map_err(|_| FixError::Month)?;
        let start = today
            .checked_sub(jiff::Span::new().days(h.day as i64 - 1))
            .map_err(|_| FixError::Month)?;
        let off = (start - base).get_days();
        if !(-1..=1).contains(&off) {
            return Err(FixError::Offset);
        }
        let mut next = self.clone();
        let mut changes = Vec::new();
        if next.get(h.year, h.month) != Some(off as i8) {
            changes = next.set_deduced(h.year, h.month, Some(off as i8), calc)?;
        }
        // day 30 of a month the calendar ends at 29: the next month starts tomorrow, not today
        let (ny, nm) = next_month(h.year, h.month);
        if next.start(ny, nm, calc).map_err(|_| FixError::Month)? <= today {
            let o = next.get(ny, nm).unwrap_or(0) + 1;
            changes.extend(next.set_deduced(ny, nm, Some(o), calc)?);
        }
        if to_hijri_with(today, calc, &next).map(|x| x.0) != Ok(h) {
            return Err(FixError::Month);
        }
        *self = next;
        Ok(changes)
    }
}

/// Gregorian → Hijri with the fixes. The second value is true when the month is "Egypt announced".
pub fn to_hijri_with(d: Date, calc: Calc, fixes: &Fixes) -> Result<(HijriDate, bool), HijriError> {
    let h = to_hijri(d, calc)?;
    if fixes.0.is_empty() {
        return Ok((h, false));
    }
    let (py, pm) = prev_month(h.year, h.month);
    let (ny, nm) = next_month(h.year, h.month);
    for (y, m) in [(py, pm), (h.year, h.month), (ny, nm)] {
        if y < 1 {
            continue;
        }
        let start = fixes.start(y, m, calc)?;
        let (ay, am) = next_month(y, m);
        let end = fixes.start(ay, am, calc)?;
        if start <= d && d < end {
            let day = (d - start).get_days() + 1;
            return Ok((
                HijriDate {
                    year: y,
                    month: m,
                    day: day as u8,
                },
                fixes.get(y, m).is_some(),
            ));
        }
    }
    Err(HijriError::OutOfRange)
}

/// Hijri → Gregorian with the fixes. A day past the fixed month's end is refused.
pub fn from_hijri_with(h: HijriDate, calc: Calc, fixes: &Fixes) -> Result<Date, HijriError> {
    if fixes.get(h.year, h.month).is_none()
        && fixes
            .get(next_month(h.year, h.month).0, next_month(h.year, h.month).1)
            .is_none()
    {
        return from_hijri(h, calc);
    }
    if !(1..=12).contains(&h.month) || !(1..=30).contains(&h.day) {
        return Err(HijriError::Impossible(format!(
            "{}/{}/{}",
            h.day, h.month, h.year
        )));
    }
    if h.day as i64 > fixes.days_in(h.year, h.month, calc)? {
        return Err(HijriError::Impossible(format!(
            "{}/{}/{}",
            h.day, h.month, h.year
        )));
    }
    fixes
        .start(h.year, h.month, calc)?
        .checked_add(jiff::Span::new().days(h.day as i64 - 1))
        .map_err(|_| HijriError::OutOfRange)
}

/// Just the dates, for `dates::working_days_between` / `add_working_days`.
pub fn egypt_holiday_dates(year: i16, calc: Calc, fixes: &Fixes) -> Vec<Date> {
    let mut v: Vec<Date> = egypt_holidays_with(year, calc, fixes)
        .into_iter()
        .map(|h| h.date)
        .collect();
    v.dedup();
    v
}
