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
use icu_calendar::cal::hijri::{TabularAlgorithm, TabularAlgorithmEpoch, TabularAlgorithmLeapYears};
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
    Hijri::new_tabular(TabularAlgorithmLeapYears::TypeII, TabularAlgorithmEpoch::Friday)
}

/// A Gregorian date → Hijri.
pub fn to_hijri(d: Date, calc: Calc) -> Result<HijriDate, HijriError> {
    let iso = IcuDate::try_new_iso(d.year() as i32, d.month() as u8, d.day() as u8).map_err(|_| HijriError::OutOfRange)?;
    let (year, month, day) = match calc {
        Calc::UmmAlQura => {
            let h = iso.to_calendar(Hijri::new_umm_al_qura());
            (h.year().extended_year(), h.month().ordinal, h.day_of_month().0)
        }
        Calc::Tabular => {
            let h = iso.to_calendar(tabular());
            (h.year().extended_year(), h.month().ordinal, h.day_of_month().0)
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
        Calc::UmmAlQura => IcuDate::try_new_hijri_with_calendar(h.year, h.month, h.day, Hijri::new_umm_al_qura()).map(|x| x.to_calendar(Iso)),
        Calc::Tabular => IcuDate::try_new_hijri_with_calendar(h.year, h.month, h.day, tabular()).map(|x| x.to_calendar(Iso)),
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
    Date::new(y as i16, iso.month().ordinal as i8, iso.day_of_month().0 as i8).map_err(|_| HijriError::OutOfRange)
}

fn to_hijri_iso(iso: &IcuDate<Iso>, calc: Calc) -> (i32, u8, u8) {
    match calc {
        Calc::UmmAlQura => {
            let h = iso.to_calendar(Hijri::new_umm_al_qura());
            (h.year().extended_year(), h.month().ordinal, h.day_of_month().0)
        }
        Calc::Tabular => {
            let h = iso.to_calendar(tabular());
            (h.year().extended_year(), h.month().ordinal, h.day_of_month().0)
        }
    }
}

/// Days in a Hijri month (29 or 30).
pub fn month_days(year: i32, month: u8, calc: Calc) -> Result<u8, HijriError> {
    from_hijri(HijriDate { year, month, day: 1 }, calc)?;
    Ok(if from_hijri(HijriDate { year, month, day: 30 }, calc).is_ok() { 30 } else { 29 })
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
    (format!("{} {} {} AH", h.day, en, h.year), format!("{} {} {} هـ", h.day, ar, h.year))
}

// ---------- reading a Hijri date that Ali typed ----------

fn norm_ar_word(w: &str) -> String {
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
        "ثاني" | "ثانيه" | "تاني" | "تانيه" | "اخر" | "اخره" | "اخير" | "اخيره" | "2" => "2".into(),
        "ذي" | "ذوال" | "ذول" => "ذو".into(),
        "جماد" | "جمادي" | "جمادا" => "جمادي".into(),
        "قعده" | "قعد" => "قعده".into(),
        "حجه" | "حج" => "حجه".into(),
        _ => s,
    }
}

fn norm_en_word(w: &str) -> String {
    let s: String = w.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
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
    let s = ["al", "el", "ul", "il"].iter().find_map(|p| s.strip_prefix(p).filter(|r| r.len() >= 3).map(str::to_string)).unwrap_or(s);
    let t = s.replace("dh", "d").replace("th", "t").replace("kh", "k").replace('q', "k").replace("ou", "u").replace("oo", "u").replace('o', "u").replace("ee", "i").replace('e', "i");
    let mut d = String::new();
    for c in t.chars() {
        if !d.ends_with(c) {
            d.push(c);
        }
    }
    let t = d.trim_end_matches('h').to_string();
    match t.as_str() {
        "i" | "1" | "first" | "awal" | "ula" | "ulaa" | "awla" | "uula" => "1".into(),
        "ii" | "2" | "sicund" | "tani" | "sani" | "akir" | "akirah" | "akira" | "akar" | "akr" | "tanya" | "tania" | "tanyia" | "akira2" => "2".into(),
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

const ERA: &[&str] = &["ah", "h", "hijri", "هـ", "ه", "هجري", "هجريه", "هجرية", "سنه", "سنة", "عام", "of", "يوم", "day", "the", "th", "st", "nd", "rd", "لعام", "من", "في"];
const BASES: &[&str] = &["rabi", "jumada", "ربيع", "جمادي"];

fn month_key(words: &[String]) -> Option<u8> {
    let key: String = words.concat();
    KEYS.iter().position(|ks| ks.contains(&key.as_str())).map(|i| i as u8 + 1)
}

fn is_arabic(w: &str) -> bool {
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
        let c = if matches!(c, ',' | '،' | '-' | '_' | '(' | ')' | '\n' | '\r' | '\t') { ' ' } else { c };
        if let Some(p) = prev {
            if (p.is_ascii_digit() && c.is_alphabetic()) || (p.is_alphabetic() && c.is_ascii_digit()) {
                s.push(' ');
            }
        }
        s.push(c);
        prev = Some(c);
    }
    let raw: Vec<&str> = s.split_whitespace().filter(|w| w.chars().any(|c| c.is_alphanumeric() || c == '/')).collect();
    // numeric form with a Hijri mark: 15/9/1447 هـ
    if let Some(num) = raw.iter().find(|w| w.contains('/')) {
        let others: Vec<&&str> = raw.iter().filter(|w| !w.contains('/')).collect();
        let marked = others.iter().any(|w| matches!(norm_ar_word(w).as_str(), "ه" | "هـ" | "هجري" | "هجريه") || matches!(w.to_lowercase().as_str(), "ah" | "h" | "hijri"));
        if !marked || others.iter().any(|w| !ERA.contains(&norm_ar_word(w).as_str()) && !ERA.contains(&w.to_lowercase().as_str())) {
            return Err(bad());
        }
        let p: Vec<&str> = num.split('/').collect();
        if p.len() != 3 || p[2].len() < 3 || p[0].len() > 2 || p[1].len() > 2 || p.iter().any(|x| x.is_empty() || !x.bytes().all(|b| b.is_ascii_digit())) {
            return Err(bad());
        }
        let (d, m, y) = (p[0].parse::<u8>().map_err(|_| bad())?, p[1].parse::<u8>().map_err(|_| bad())?, p[2].parse::<i32>().map_err(|_| bad())?);
        return check(HijriDate { year: y, month: m, day: d }, text);
    }
    // Hijri marks and filler words are dropped first (checked on the word as typed), then articles
    let words: Vec<String> = raw
        .iter()
        .filter(|w| !ERA.contains(&w.to_lowercase().as_str()))
        .map(|w| if is_arabic(w) { norm_ar_word(w) } else { norm_en_word(w) })
        .filter(|w| !w.is_empty() && w != "ال")
        .collect();
    let mut year: Option<i32> = None;
    let mut day: Option<u8> = None;
    let mut month_words: Vec<String> = Vec::new();
    for (i, w) in words.iter().enumerate() {
        if w.bytes().all(|b| b.is_ascii_digit()) {
            let after_base = i > 0 && BASES.contains(&words[i - 1].as_str()) && w.len() == 1 && matches!(w.as_str(), "1" | "2");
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holiday {
    pub date: Date,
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
    Date::new(year, month as i8, day as i8).ok()?.checked_add(jiff::Span::new().days(julian_to_gregorian as i64)).ok()
}

const FIXED: [(i8, i8, &str, &str); 7] = [
    (1, 7, "Coptic Christmas", "عيد الميلاد المجيد"),
    (1, 25, "January 25 Revolution and Police Day", "ثورة 25 يناير وعيد الشرطة"),
    (4, 25, "Sinai Liberation Day", "عيد تحرير سيناء"),
    (5, 1, "Labour Day", "عيد العمال"),
    (6, 30, "June 30 Revolution", "ثورة 30 يونيو"),
    (7, 23, "July 23 Revolution", "ثورة 23 يوليو"),
    (10, 6, "Armed Forces Day", "عيد القوات المسلحة"),
];

/// (month, day, how many days, English, Arabic)
const MOON: [(u8, u8, u8, &str, &str); 5] = [
    (1, 1, 1, "Islamic New Year", "رأس السنة الهجرية"),
    (3, 12, 1, "Prophet's Birthday", "المولد النبوي الشريف"),
    (10, 1, 3, "Eid al-Fitr", "عيد الفطر"),
    (12, 9, 1, "Arafat Day", "وقفة عرفات"),
    (12, 10, 3, "Eid al-Adha", "عيد الأضحى"),
];

/// Egypt's usual public holidays in a Gregorian year, in date order. Moon days use `calc`.
/// A Hijri holiday can fall twice in one year (Eid al-Fitr in 2000): both are listed.
pub fn egypt_holidays(year: i16, calc: Calc) -> Vec<Holiday> {
    let mut out = Vec::new();
    for (m, d, en, ar) in FIXED {
        if let Ok(date) = Date::new(year, m, d) {
            out.push(Holiday { date, en, ar, kind: Kind::Fixed });
        }
    }
    if let Some(easter) = orthodox_easter(year) {
        if let Ok(date) = easter.checked_add(jiff::Span::new().days(1)) {
            out.push(Holiday { date, en: "Sham el-Nessim", ar: "شم النسيم", kind: Kind::Easter });
        }
    }
    let (Ok(jan1), Ok(dec31)) = (Date::new(year, 1, 1), Date::new(year, 12, 31)) else { return out };
    let (Ok(h1), Ok(h2)) = (to_hijri(jan1, calc), to_hijri(dec31, calc)) else { return out };
    for hy in h1.year..=h2.year {
        for (m, d, n, en, ar) in MOON {
            let Ok(start) = from_hijri(HijriDate { year: hy, month: m, day: d }, calc) else { continue };
            for k in 0..n as i64 {
                let Ok(date) = start.checked_add(jiff::Span::new().days(k)) else { continue };
                if date.year() == year {
                    out.push(Holiday { date, en, ar, kind: Kind::Moon });
                }
            }
        }
    }
    out.sort_by_key(|h| h.date);
    out
}

/// Just the dates, for `dates::working_days_between` / `add_working_days`.
pub fn egypt_holiday_dates(year: i16, calc: Calc) -> Vec<Date> {
    let mut v: Vec<Date> = egypt_holidays(year, calc).into_iter().map(|h| h.date).collect();
    v.dedup();
    v
}
