//! Hijri dates and Egypt's holidays in the chat (Ali's OK 2026-12-05: U1–U5, U7; U6 "in settings if I want").
//! - U1 today's Hijri date: internet first (Egypt's date from two sites that both name today's date,
//!   Dar al-Ifta first), on the laptop when there is no internet or the sites don't agree.
//! - U2 Hijri ↔ Gregorian, U4 holiday list, U5 working days: always on the laptop, by code.
//! - U3 Settings → Dates: calendar (Umm al-Qura / tabular), Ali's "Egypt announced" month fixes.
//! - U6 Settings → Dates: "Hijri line under date answers", off until Ali turns it on.
//!
//! Everything Ali sets is kept in one small file on this laptop (settings/dates.json).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use superapp_engine::freesearch::{self, Web};
use superapp_tools::hijri::{self, Calc, FixError, Fixes, HijriDate, Holiday, Kind};
use superapp_tools::hijri_quick::{self, Answer};
use superapp_tools::jiff;
use superapp_tools::quick::Working;

// ---------- settings on this laptop ----------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct FixRow {
    pub year: i32,
    pub month: u8,
    /// -1 = Egypt started 1 day earlier, 0 = same day, +1 = 1 day later.
    pub offset: i8,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct DateSettings {
    /// "uq" (Umm al-Qura, default) or "tab" (tabular).
    #[serde(default = "uq")]
    pub calc: String,
    /// U6: a Hijri line under date answers. Off until Ali turns it on.
    #[serde(default)]
    pub hijri_line: bool,
    #[serde(default)]
    pub fixes: Vec<FixRow>,
}
fn uq() -> String {
    "uq".into()
}
impl Default for DateSettings {
    fn default() -> Self {
        Self {
            calc: uq(),
            hijri_line: false,
            fixes: vec![],
        }
    }
}
impl DateSettings {
    pub fn calc(&self) -> Calc {
        if self.calc == "tab" {
            Calc::Tabular
        } else {
            Calc::UmmAlQura
        }
    }
    /// Ali's fixes, checked again on reading (a hand-edited or broken file can't make an impossible month).
    pub fn fixes(&self) -> Fixes {
        fixes_from(&self.fixes, self.calc()).0
    }
}

/// The saved rows as one set: whole if it is sound (fixes made together can need each other), else one by one,
/// keeping those that fit. The second value: the rows dropped.
fn fixes_from(rows: &[FixRow], calc: Calc) -> (Fixes, Vec<FixRow>) {
    let whole = Fixes(rows.iter().map(|r| ((r.year, r.month), r.offset)).collect());
    if whole.check(calc).is_ok() {
        return (whole, vec![]);
    }
    let mut f = Fixes::default();
    let mut dropped = vec![];
    for r in rows {
        if f.set(r.year, r.month, Some(r.offset), calc).is_err() {
            dropped.push(r.clone());
        }
    }
    (f, dropped)
}
fn fix_rows(f: &Fixes) -> Vec<FixRow> {
    f.0.iter()
        .map(|((y, m), o)| FixRow {
            year: *y,
            month: *m,
            offset: *o,
        })
        .collect()
}
fn err_code(e: FixError) -> String {
    match e {
        FixError::Offset => "offset".to_string(),
        FixError::Month => "month".to_string(),
        FixError::Length { year, month, days } => format!("length:{year}:{month}:{days}"),
    }
}
/// One change: a month and its new offset (None = cleared).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct FixChange {
    pub year: i32,
    pub month: u8,
    pub offset: Option<i8>,
}
fn changes(v: Vec<(i32, u8, Option<i8>)>) -> Vec<FixChange> {
    v.into_iter()
        .map(|(year, month, offset)| FixChange {
            year,
            month,
            offset,
        })
        .collect()
}

#[derive(Default)]
pub struct DateStore {
    path: Option<PathBuf>,
    now: Mutex<DateSettings>,
}

impl DateStore {
    /// A missing or broken file means the safe start: Umm al-Qura, no fixes, Hijri line off.
    pub fn open(path: PathBuf) -> Self {
        let now = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Self {
            path: Some(path),
            now: Mutex::new(now),
        }
    }
    pub fn get(&self) -> DateSettings {
        self.now.lock().unwrap().clone()
    }
    fn save(&self, s: DateSettings) -> Result<DateSettings, String> {
        if let Some(p) = &self.path {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d).map_err(|_| "disk".to_string())?;
            }
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, serde_json::to_string_pretty(&s).unwrap())
                .map_err(|_| "disk".to_string())?;
            std::fs::rename(&tmp, p).map_err(|_| "disk".to_string())?;
        }
        *self.now.lock().unwrap() = s.clone();
        Ok(s)
    }
    /// "uq" or "tab". Fixes are kept: each was made against a calendar, so the ones that no longer fit are dropped
    /// and named in the answer (code decides, nothing silently moves).
    pub fn set_calc(&self, calc: &str) -> Result<(DateSettings, Vec<FixRow>), String> {
        if calc != "uq" && calc != "tab" {
            return Err("calc".into());
        }
        let mut s = self.get();
        s.calc = calc.into();
        let (f, dropped) = fixes_from(&s.fixes, s.calc());
        s.fixes = fix_rows(&f);
        Ok((self.save(s)?, dropped))
    }
    pub fn set_line(&self, on: bool) -> Result<DateSettings, String> {
        let mut s = self.get();
        s.hijri_line = on;
        self.save(s)
    }
    /// What setting one month's fix would change, without saving: the asked month first, then any neighbour
    /// month it forces (Settings asks Ali before moving those). Err codes: "offset", "month", "length:Y:M:DAYS".
    pub fn plan_fix(
        &self,
        year: i32,
        month: u8,
        offset: Option<i8>,
    ) -> Result<Vec<FixChange>, String> {
        let s = self.get();
        let mut f = s.fixes();
        f.set_deduced(year, month, offset, s.calc())
            .map(changes)
            .map_err(err_code)
    }
    /// Set (Some) or clear (None) one month's fix, with the neighbour months it forces. Returns every change.
    pub fn set_fix(
        &self,
        year: i32,
        month: u8,
        offset: Option<i8>,
    ) -> Result<(DateSettings, Vec<FixChange>), String> {
        let mut s = self.get();
        let mut f = s.fixes();
        let ch = f
            .set_deduced(year, month, offset, s.calc())
            .map_err(err_code)?;
        s.fixes = fix_rows(&f);
        Ok((self.save(s)?, changes(ch)))
    }
    /// "Use Egypt's date": make the laptop say Egypt's date `h` [year, month, day] today. Returns every change.
    pub fn use_egypt(
        &self,
        today: jiff::civil::Date,
        h: [i32; 3],
    ) -> Result<(DateSettings, Vec<FixChange>), String> {
        let hd = HijriDate {
            year: h[0],
            month: u8::try_from(h[1]).map_err(|_| "month")?,
            day: u8::try_from(h[2]).map_err(|_| "month")?,
        };
        let mut s = self.get();
        let mut f = s.fixes();
        let ch = f.align(today, hd, s.calc()).map_err(err_code)?;
        s.fixes = fix_rows(&f);
        Ok((self.save(s)?, changes(ch)))
    }
}

/// What Settings → Dates shows: the settings plus today's date in both calendars, so Ali sees the effect.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct DatesView {
    pub settings: DateSettings,
    pub today_uq: Option<[i32; 3]>,
    pub today_tab: Option<[i32; 3]>,
    /// Today by the chosen calendar with Ali's fixes, and whether a fix ("Egypt announced") decided it.
    pub today_mine: Option<[i32; 3]>,
    #[serde(default)]
    pub today_announced: bool,
    /// The current Hijri month and the next one (the months Ali is most likely to fix), with the calendar's start.
    pub months: Vec<MonthRow>,
}
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct MonthRow {
    pub year: i32,
    pub month: u8,
    /// First day by the chosen calendar, before any fix (ISO).
    pub start: String,
    pub offset: Option<i8>,
}

pub fn view(s: &DateSettings, today: Option<jiff::civil::Date>) -> DatesView {
    let arr = |h: HijriDate| [h.year, h.month as i32, h.day as i32];
    let Some(t) = today else {
        return DatesView {
            settings: s.clone(),
            today_uq: None,
            today_tab: None,
            today_mine: None,
            today_announced: false,
            months: vec![],
        };
    };
    let (uq, tab) = (
        hijri::to_hijri(t, Calc::UmmAlQura).ok(),
        hijri::to_hijri(t, Calc::Tabular).ok(),
    );
    let fx = s.fixes();
    let mine = hijri::to_hijri_with(t, s.calc(), &fx).ok();
    let mut months = vec![];
    if let Ok(h) = hijri::to_hijri(t, s.calc()) {
        let mut ym = (h.year, h.month);
        for _ in 0..3 {
            if let Ok(st) = hijri::from_hijri(
                HijriDate {
                    year: ym.0,
                    month: ym.1,
                    day: 1,
                },
                s.calc(),
            ) {
                months.push(MonthRow {
                    year: ym.0,
                    month: ym.1,
                    start: st.to_string(),
                    offset: fx.get(ym.0, ym.1),
                });
            }
            ym = if ym.1 == 12 {
                (ym.0 + 1, 1)
            } else {
                (ym.0, ym.1 + 1)
            };
        }
    }
    DatesView {
        settings: s.clone(),
        today_uq: uq.map(arr),
        today_tab: tab.map(arr),
        today_mine: mine.map(|(h, _)| arr(h)),
        today_announced: mine.is_some_and(|(_, a)| a),
        months,
    }
}

// ---------- the card the chat shows ----------

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct HolidayRow {
    pub date: String,
    /// see `hijri::Holiday::code`
    pub code: String,
    /// "fixed" | "easter" | "moon" | "announced"
    pub kind: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct DateCard {
    /// "today" | "to_greg" | "to_hijri" | "when" | "holidays" | "working"
    pub kind: String,
    /// The main Gregorian date (ISO) and, for a holiday of several days, its last day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub greg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// [year, month, day]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hijri: Option<[i32; 3]>,
    /// "uq" | "tab"
    pub calc: String,
    #[serde(default)]
    pub announced: bool,
    #[serde(default)]
    pub expected: bool,
    #[serde(default = "yes")]
    pub in_table: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_from_today: Option<i64>,
    /// "month:9" or a holiday code ("fitr")
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub event: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i16>,
    /// The holiday list (H4) or the holidays skipped (H5).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holidays: Vec<HolidayRow>,
    /// H5: working days with holidays skipped / without holidays, and the range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub without: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// H1: "web" (Egypt's date from two sites) or "laptop".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
    /// H1 on the laptop: why — "offline" (no internet), "not_sure" (sites missing or disagreeing), "no_web" (Ali said no).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    /// H1 from the web: the sites that agreed (Dar al-Ifta first).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sites: Vec<String>,
    /// H1 from the web: what the laptop's calendar says for today, to show when Egypt differs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub laptop: Option<[i32; 3]>,
    /// H1/H3: what the "Use Egypt's date" button would change (the month, plus any neighbour it forces).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fix: Vec<FixChange>,
}
fn yes() -> bool {
    true
}

fn kind_code(k: Kind) -> &'static str {
    match k {
        Kind::Fixed => "fixed",
        Kind::Easter => "easter",
        Kind::Moon => "moon",
        Kind::Announced => "announced",
    }
}
fn rows(h: &[Holiday]) -> Vec<HolidayRow> {
    h.iter()
        .map(|x| HolidayRow {
            date: x.date.to_string(),
            code: x.code.into(),
            kind: kind_code(x.kind).into(),
        })
        .collect()
}
fn arr(h: HijriDate) -> [i32; 3] {
    [h.year, h.month as i32, h.day as i32]
}

pub fn card(a: &Answer, calc: &str) -> DateCard {
    DateCard {
        kind: a.kind.into(),
        greg: a.greg.map(|d| d.to_string()),
        last: a.last.map(|d| d.to_string()),
        hijri: a.hijri.map(arr),
        calc: calc.into(),
        announced: a.announced,
        expected: a.expected,
        in_table: a.in_table,
        days_from_today: a.days_from_today,
        event: match a.event {
            Some(hijri_quick::Event::Month(m)) => format!("month:{m}"),
            Some(hijri_quick::Event::Holiday(c)) => c.into(),
            None => String::new(),
        },
        year: a.year,
        holidays: rows(&a.holidays),
        ..Default::default()
    }
}

pub fn working_card(w: &Working, calc: &str) -> DateCard {
    DateCard {
        kind: "working".into(),
        calc: calc.into(),
        in_table: true,
        holidays: rows(&w.skipped),
        count: Some(w.with_holidays),
        without: Some(w.without_holidays),
        from: Some(w.from.to_string()),
        to: Some(w.to.to_string()),
        expected: w.skipped.iter().any(|h| h.kind == Kind::Moon),
        ..Default::default()
    }
}

/// U6: the extra line under a date answer.
pub fn hijri_line(d: jiff::civil::Date, s: &DateSettings, arabic: bool) -> Option<String> {
    let (h, ann) = hijri::to_hijri_with(d, s.calc(), &s.fixes()).ok()?;
    let (en, ar) = hijri::show(h);
    let cal = match (s.calc(), ann, arabic) {
        (_, true, false) => "Egypt announced",
        (_, true, true) => "مصر أعلنت",
        (Calc::UmmAlQura, _, false) => "Umm al-Qura",
        (Calc::UmmAlQura, _, true) => "أم القرى",
        (Calc::Tabular, _, false) => "tabular",
        (Calc::Tabular, _, true) => "الحسابي",
    };
    Some(if arabic {
        format!("هجري: {ar} ({cal})")
    } else {
        format!("Hijri: {en} ({cal})")
    })
}

// ---------- U1: today's Hijri date from the internet ----------

/// The one line searched. It holds nothing about Ali (fixed words only).
pub const QUERY: &str = "التاريخ الهجري اليوم في مصر";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebHijri {
    pub hijri: HijriDate,
    pub sites: Vec<String>,
}

fn site_of(url: &str) -> String {
    url.split('/')
        .nth(2)
        .unwrap_or(url)
        .trim_start_matches("www.")
        .to_string()
}

/// Egypt's Hijri date for `today` from the web, or None (offline, or not sure).
/// Rules (accuracy first): a page counts only if it names today's Gregorian date AND a Hijri date within
/// one day of the laptop's calendar; two different sites must give the same Hijri date; when sites give
/// two different dates, nothing is trusted. Dar al-Ifta is listed first when it is one of them.
#[allow(clippy::result_unit_err)] // Err(()) means only "no internet"; nothing more to say
pub fn from_web(
    web: &dyn Web,
    today: jiff::civil::Date,
    calc: Calc,
) -> Result<Option<WebHijri>, ()> {
    let m = freesearch::search(web, QUERY, true).map_err(|_| ())?;
    let near = |h: &HijriDate| match hijri::from_hijri(*h, calc) {
        Ok(d) => (d - today).get_days().abs() <= 1,
        // day 30 the laptop's calendar doesn't have: compare day 29 + 1
        Err(_) => hijri::from_hijri(
            HijriDate {
                day: h.day - 1,
                ..*h
            },
            calc,
        )
        .map(|d| ((d - today).get_days() + 1).abs() <= 1)
        .unwrap_or(false),
    };
    let mut votes: Vec<(HijriDate, Vec<String>)> = Vec::new();
    for hit in &m.hits {
        let text = format!("{} {}", hit.title, hit.snippet);
        if !hijri_quick::mentions_day(&text, today) {
            continue;
        }
        let found: Vec<HijriDate> = hijri_quick::find_hijri_dates(&text)
            .into_iter()
            .filter(near)
            .collect();
        // one page giving two different near dates isn't clear: skip it
        let [h] = found.as_slice() else { continue };
        let site = site_of(&hit.url);
        match votes.iter_mut().find(|(d, _)| d == h) {
            Some((_, s)) => {
                if !s.contains(&site) {
                    s.push(site)
                }
            }
            None => votes.push((*h, vec![site])),
        }
    }
    // strict: exactly one date, said by two or more different sites, and no site saying another date
    let [(h, sites)] = votes.as_slice() else {
        return Ok(None);
    };
    if sites.len() < 2 {
        return Ok(None);
    }
    let (h, mut sites) = (*h, sites.clone());
    sites.sort_by_key(|s| (!s.contains("dar-alifta"), s.clone()));
    Ok(Some(WebHijri { hijri: h, sites }))
}

/// The card for today: from the web when sure, else from the laptop. `fix` offers Egypt's date for the month
/// when the web differs from the laptop's calendar (with Ali's fixes).
pub fn today_card(
    today: jiff::civil::Date,
    s: &DateSettings,
    got: Result<Option<WebHijri>, ()>,
    asked_web: bool,
) -> DateCard {
    let calc = s.calc();
    let fx = s.fixes();
    let ctx = hijri_quick::Ctx {
        today,
        calc,
        fixes: &fx,
    };
    let laptop = hijri_quick::answer(&hijri_quick::Question::Today, &ctx).ok();
    let mut c = laptop
        .as_ref()
        .map(|a| card(a, &s.calc))
        .unwrap_or_else(|| DateCard {
            kind: "today".into(),
            calc: s.calc.clone(),
            greg: Some(today.to_string()),
            in_table: false,
            ..Default::default()
        });
    match got {
        Ok(Some(w)) => {
            c.source = "web".into();
            c.sites = w.sites;
            let mine = c.hijri;
            c.hijri = Some(arr(w.hijri));
            c.in_table = hijri::in_table(w.hijri.year);
            if mine != Some(arr(w.hijri)) {
                c.laptop = mine;
                // the months to move so the laptop says Egypt's date (worked out on a copy; nothing saved here)
                let mut f = fx.clone();
                if let Ok(ch) = f.align(today, w.hijri, calc) {
                    c.fix = changes(ch);
                }
            }
        }
        Ok(None) => {
            c.source = "laptop".into();
            c.why = "not_sure".into();
        }
        Err(()) => {
            c.source = "laptop".into();
            c.why = if asked_web {
                "offline".into()
            } else {
                "no_web".into()
            };
        }
    }
    c
}

/// The plain line kept in the chat history (the card shows the rest).
pub fn line(c: &DateCard, a_en: &str, a_ar: &str, arabic: bool) -> String {
    if c.kind == "today" && c.source == "web" {
        if let Some([y, m, d]) = c.hijri {
            let (en, ar) = hijri::show(HijriDate {
                year: y,
                month: m as u8,
                day: d as u8,
            });
            return if arabic {
                format!("النهارده {ar} في مصر (من {})", c.sites.join(" و "))
            } else {
                format!("Today is {en} in Egypt (from {})", c.sites.join(" and "))
            };
        }
    }
    (if arabic { a_ar } else { a_en }).to_string()
}
