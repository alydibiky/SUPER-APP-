//! Generator tests for Hijri/holiday questions (H1–H5) and Ali's "Egypt announced" fixes.
//! Oracles: month starts = the calendar's first day + Ali's offset, done here by plain arithmetic;
//! working days counted one day at a time; "next" events found by walking day by day.

use jiff::civil::{Date, Weekday};
use std::collections::HashSet;
use superapp_tools::hijri::*;
use superapp_tools::hijri_quick::*;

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

fn add(d: Date, n: i64) -> Date {
    d.checked_add(jiff::Span::new().days(n)).unwrap()
}
fn rand_day(r: &mut Rng) -> Date {
    add(Date::new(2000, 1, 1).unwrap(), r.range(0, 365 * 60))
}

// ---------- oracle for fixes ----------
fn o_start(y: i32, m: u8, calc: Calc, fx: &Fixes) -> Date {
    add(
        from_hijri(
            HijriDate {
                year: y,
                month: m,
                day: 1,
            },
            calc,
        )
        .unwrap(),
        fx.0.get(&(y, m)).copied().unwrap_or(0) as i64,
    )
}
fn nm(y: i32, m: u8) -> (i32, u8) {
    if m == 12 {
        (y + 1, 1)
    } else {
        (y, m + 1)
    }
}
fn pm(y: i32, m: u8) -> (i32, u8) {
    if m == 1 {
        (y - 1, 12)
    } else {
        (y, m - 1)
    }
}
fn o_len(y: i32, m: u8, calc: Calc, fx: &Fixes) -> i64 {
    let (a, b) = nm(y, m);
    (o_start(a, b, calc, fx) - o_start(y, m, calc, fx)).get_days() as i64
}
fn o_hijri(d: Date, calc: Calc, fx: &Fixes) -> HijriDate {
    let h = to_hijri(d, calc).unwrap();
    for (y, m) in [pm(h.year, h.month), (h.year, h.month), nm(h.year, h.month)] {
        let s = o_start(y, m, calc, fx);
        let (a, b) = nm(y, m);
        if s <= d && d < o_start(a, b, calc, fx) {
            return HijriDate {
                year: y,
                month: m,
                day: ((d - s).get_days() + 1) as u8,
            };
        }
    }
    panic!("oracle: {d} in no month")
}
/// Random fixes near a date: each accepted one is kept (refusals are checked in case 5).
fn rand_fixes(r: &mut Rng, around: Date, calc: Calc) -> Fixes {
    let mut fx = Fixes::default();
    let h = to_hijri(around, calc).unwrap();
    for _ in 0..r.range(0, 4) {
        let k = r.range(-3, 3) as i32;
        let total = h.year * 12 + h.month as i32 - 1 + k;
        let _ = fx.set(
            total / 12,
            (total % 12 + 1) as u8,
            Some(r.range(-1, 1) as i8),
            calc,
        );
    }
    fx
}

// ---------- how people ask ----------
fn eastern(s: &str) -> String {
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
fn noise(r: &mut Rng, s: String, hard: bool, tags: &mut Vec<&'static str>) -> String {
    let mut s = s;
    if !hard {
        return s;
    }
    if r.chance(30) {
        s = eastern(&s);
        tags.push("digits");
    }
    if r.chance(20) {
        s = format!("\u{200F}{s}");
        tags.push("mark");
    }
    if r.chance(20) {
        s = s.replace(' ', "  ");
        tags.push("spaces");
    }
    if r.chance(15) {
        s = format!("{s} 🙏");
        tags.push("emoji");
    }
    if r.chance(10) {
        s = s.replacen(' ', "\n", 1);
        tags.push("newline");
    }
    if r.chance(10) {
        s = s.to_uppercase();
        tags.push("upper");
    }
    s
}
const TODAY_Q: &[&str] = &[
    "النهارده كام هجري؟",
    "النهاردة كام هجري",
    "انهارده كام هجري",
    "التاريخ الهجري النهارده",
    "التاريخ الهجري اليوم",
    "التاريخ الهجري",
    "كام هجري النهارده؟",
    "احنا كام هجري دلوقتي",
    "تاريخ اليوم هجري",
    "What's the Hijri date today?",
    "hijri date today",
    "today in hijri",
    "what is today's hijri date",
    "Hijri date?",
    "today's date in the islamic calendar",
    "النهارده كام بالهجري",
    "هو النهارده كام هجري يا جماعة",
    "hijri date now please",
];
const TO_G: &[&str] = &[
    "When is {d}?",
    "{d} امتى؟",
    "{d} بالميلادي كام",
    "{d} يوافق كام ميلادي",
    "what is {d} in gregorian",
    "convert {d} to gregorian",
    "{d} = ?",
    "{d} ده يوم ايه",
    "{d} يبقى كام ميلادي؟",
    "date of {d}",
    "{d} هيوافق يوم ايه",
    "which day is {d}",
    "عايز اعرف {d} بالميلادي",
    "{d} in gregorian please",
    "تاريخ {d} ميلادي",
];
const TO_H: &[&str] = &[
    "{g} هجري كام؟",
    "{g} بالهجري",
    "what is {g} in hijri",
    "convert {g} to hijri",
    "{g} يوافق كام هجري",
    "hijri date of {g}",
    "{g} in the hijri calendar",
    "تاريخ {g} بالهجري",
    "يوم {g} هجري كام",
    "{g} hijri?",
    "convert {g} to the islamic calendar",
];
const HOL_Q: &[&str] = &[
    "Egypt holidays {y}",
    "public holidays {y}",
    "إجازات مصر {y}",
    "الاجازات الرسمية {y}",
    "اجازات {y} ايه",
    "what are the official holidays in {y}",
    "العطلات الرسمية سنة {y}",
    "list of holidays {y}",
    "اجازات سنة {y} في مصر",
    "show me the public holidays for {y}",
    "الاجازات في مصر {y}",
    "Egypt public holidays {y} please",
];
const WHEN_H: &[(&str, &[&str])] = &[
    (
        "fitr",
        &[
            "عيد الفطر",
            "العيد الصغير",
            "Eid al-Fitr",
            "eid ul fitr",
            "Eid el Fitr",
        ],
    ),
    (
        "adha",
        &[
            "عيد الأضحى",
            "العيد الكبير",
            "Eid al-Adha",
            "eid ul adha",
            "Eid el-Adha",
        ],
    ),
    (
        "arafat",
        &["وقفة عرفات", "يوم عرفة", "Arafat day", "day of Arafah"],
    ),
    (
        "new_year",
        &["رأس السنة الهجرية", "Islamic New Year", "hijri new year"],
    ),
    (
        "mawlid",
        &[
            "المولد النبوي",
            "مولد النبي",
            "Mawlid",
            "the Prophet's birthday",
        ],
    ),
    ("sham", &["شم النسيم", "Sham el-Nessim", "sham el nessim"]),
];
const WHEN_T: &[&str] = &[
    "{e} امتى؟",
    "{e} إمتى",
    "امتى {e}",
    "When is {e}?",
    "when is {e} this year",
    "{e} date",
    "فاضل كام يوم على {e}",
    "how many days until {e}",
    "{e} هيبقى امتى",
    "ميعاد {e}",
];
const MONTH_Q: &[(u8, &[&str])] = &[
    (9, &["رمضان", "Ramadan", "ramadhan"]),
    (10, &["شوال", "Shawwal"]),
    (12, &["ذو الحجة", "Dhul Hijjah"]),
    (1, &["محرم", "Muharram"]),
    (3, &["ربيع الأول", "Rabi al-Awwal"]),
    (8, &["شهر شعبان", "the month of Shaban"]),
    (7, &["شهر رجب", "the month of Rajab"]),
];
const NOT_Q: &[&str] = &[
    "I fasted Ramadan with my family last year and it was great", "Ramadan Kareem", "رمضان كريم", "Eid Mubarak!", "عيد سعيد", "عيد ميلاد ابني امتى", "رجب جه امتى؟",
    "شعبان قال هيجي امتى", "النتيجة صفر", "the score was zero صفر", "كام يوم بين 1/3/2027 و 31/3/2027", "how many days between 2026-12-01 and 2026-12-20",
    "5000 euro to EGP", "احسب 15000 × 1.14", "what is the capital of Egypt", "write me an email to the crane client", "بكرة الساعة كام", "اعمل جدول للونش 50 طن",
    "the Hijri calendar has 12 months and each month starts with the new moon sighting, can you explain how the sighting works in detail", "عايز اعرف ازاي بيحددوا رمضان بالتفصيل في مصر والسعودية وليه بيختلفوا",
];

fn case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng(seed);
    let tag = |s: String| format!("seed {seed}: {s}");
    let calc = if r.chance(70) {
        Calc::UmmAlQura
    } else {
        Calc::Tabular
    };
    let today = rand_day(&mut r);
    let fx = if r.chance(50) {
        rand_fixes(&mut r, today, calc)
    } else {
        Fixes::default()
    };
    let ctx = Ctx {
        today,
        calc,
        fixes: &fx,
    };
    let mut tags: Vec<&'static str> = Vec::new();
    let kind = r.range(0, 8);
    let ask = |t: &str| -> Result<Answer, String> {
        match read(t, today) {
            Some(Ok(q)) => answer(&q, &ctx).map_err(|e| tag(format!("'{t}': answer {e:?}"))),
            other => Err(tag(format!("'{t}' read as {other:?}"))),
        }
    };
    let sig = match kind {
        // 0: today's Hijri date
        0 => {
            let i = r.range(0, TODAY_Q.len() as i64 - 1) as usize;
            let t = noise(&mut r, TODAY_Q[i].to_string(), hard, &mut tags);
            let a = ask(&t)?;
            let want = o_hijri(today, calc, &fx);
            if a.kind != "today" || a.hijri != Some(want) {
                return Err(tag(format!(
                    "'{t}': {:?} {:?}, want {want:?}",
                    a.kind, a.hijri
                )));
            }
            if a.announced != fx.0.contains_key(&(want.year, want.month)) {
                return Err(tag(format!("'{t}': announced flag wrong")));
            }
            format!("today-{i}")
        }
        // 1: Hijri → Gregorian
        1 => {
            let h0 = to_hijri(add(today, r.range(-400, 800)), calc).unwrap();
            let len = o_len(h0.year, h0.month, calc, &fx);
            let day = r.range(1, len) as u8;
            let h = HijriDate { day, ..h0 };
            let ar = r.chance(50);
            let (en_s, ar_s) = show(h);
            let mut written = if ar { ar_s } else { en_s };
            if r.chance(30) {
                written = written.replace(" AH", "").replace(" هـ", "");
                tags.push("nomark");
            }
            // "أول رمضان 1448": people write "the first" instead of 1 (only at the start)
            if day == 1 && ar && r.chance(40) {
                written = format!("أول {}", &written[2..]);
                tags.push("awwal");
            }
            let i = r.range(0, TO_G.len() as i64 - 1) as usize;
            let t = noise(&mut r, TO_G[i].replace("{d}", &written), hard, &mut tags);
            let a = ask(&t)?;
            let want = add(o_start(h.year, h.month, calc, &fx), day as i64 - 1);
            if a.kind != "to_greg" || a.greg != Some(want) || a.hijri != Some(h) {
                return Err(tag(format!(
                    "'{t}': {:?} {:?}, want {want}",
                    a.kind, a.greg
                )));
            }
            if a.days_from_today != Some((want - today).get_days() as i64) {
                return Err(tag(format!("'{t}': days from today")));
            }
            let expected = want > today && !fx.0.contains_key(&(h.year, h.month));
            if a.expected != expected {
                return Err(tag(format!(
                    "'{t}': expected flag {} want {expected}",
                    a.expected
                )));
            }
            format!("tog-{i}-{}", if ar { "ar" } else { "en" })
        }
        // 2: Gregorian → Hijri
        2 => {
            let g = add(today, r.range(-400, 800));
            let gf = r.range(0, 2);
            let gs = match gf {
                0 => g.to_string(),
                1 => format!("{}/{}/{}", g.day(), g.month(), g.year()),
                _ => format!("{:02}-{:02}-{}", g.day(), g.month(), g.year()),
            };
            let i = r.range(0, TO_H.len() as i64 - 1) as usize;
            let t = noise(&mut r, TO_H[i].replace("{g}", &gs), hard, &mut tags);
            let a = ask(&t)?;
            let want = o_hijri(g, calc, &fx);
            if a.kind != "to_hijri" || a.hijri != Some(want) || a.greg != Some(g) {
                return Err(tag(format!(
                    "'{t}': {:?} {:?}, want {want:?}",
                    a.kind, a.hijri
                )));
            }
            format!("toh-{i}-{gf}")
        }
        // 3: when is a holiday (next one that hasn't ended)
        3 => {
            let (code, names) = *r.pick(WHEN_H);
            let ni = r.range(0, names.len() as i64 - 1) as usize;
            let name = names[ni];
            let i = r.range(0, WHEN_T.len() as i64 - 1) as usize;
            let t = noise(&mut r, WHEN_T[i].replace("{e}", name), hard, &mut tags);
            let a = ask(&t)?;
            // oracle: walk day by day from 40 days back, group this holiday's days, first group not over
            let mut groups: Vec<(Date, Date)> = Vec::new();
            for y in today.year() - 1..=today.year() + 2 {
                for hd in egypt_holidays_with(y, calc, &fx)
                    .into_iter()
                    .filter(|x| x.code == code)
                {
                    match groups.last_mut() {
                        Some((_, l)) if (hd.date - *l).get_days() == 1 => *l = hd.date,
                        _ => groups.push((hd.date, hd.date)),
                    }
                }
            }
            let want = groups
                .into_iter()
                .find(|(_, b)| *b >= today)
                .ok_or_else(|| tag("oracle found none".into()))?;
            if a.kind != "when" || a.greg != Some(want.0) || a.last.unwrap_or(want.0) != want.1 {
                return Err(tag(format!(
                    "'{t}': {:?} {:?}..{:?}, want {want:?}",
                    a.kind, a.greg, a.last
                )));
            }
            format!("whenh-{code}-{ni}-{i}")
        }
        // 4: when does a Hijri month start
        4 => {
            let (m, names) = *r.pick(MONTH_Q);
            let ni = r.range(0, names.len() as i64 - 1) as usize;
            let name = names[ni];
            let tpl = *r.pick(&[
                "{e} امتى؟",
                "امتى {e}",
                "When is {e}?",
                "when does {e} start",
                "فاضل كام يوم على {e}",
                "{e} هيبدأ امتى",
                "how many days until {e}",
            ]);
            let t = noise(&mut r, tpl.replace("{e}", name), hard, &mut tags);
            let a = ask(&t)?;
            let hy = to_hijri(today, calc).unwrap().year;
            let want = (hy - 1..=hy + 1)
                .map(|y| {
                    (
                        o_start(y, m, calc, &fx),
                        add(o_start(y, m, calc, &fx), o_len(y, m, calc, &fx) - 1),
                    )
                })
                .find(|(_, b)| *b >= today)
                .unwrap();
            if a.kind != "when" || a.greg != Some(want.0) {
                return Err(tag(format!(
                    "'{t}': {:?} {:?}, want {want:?}",
                    a.kind, a.greg
                )));
            }
            format!("whenm-{m}-{ni}-{tpl}")
        }
        // 5: setting a fix is refused exactly when a month would leave 29–30 days
        5 => {
            let h = to_hijri(today, calc).unwrap();
            let (y, m) = (h.year, h.month);
            let off = r.range(-2, 2) as i8;
            let mut fx2 = fx.clone();
            let got = fx2.set(y, m, Some(off), calc);
            let mut trial = fx.clone();
            trial.0.insert((y, m), off);
            let (py, pmm) = pm(y, m);
            let ok = (-1..=1).contains(&off)
                && (29..=30).contains(&o_len(py, pmm, calc, &trial))
                && (29..=30).contains(&o_len(y, m, calc, &trial));
            if got.is_ok() != ok {
                return Err(tag(format!(
                    "fix {y}/{m} {off}: got {got:?}, oracle ok={ok}"
                )));
            }
            if got.is_err() && fx2 != fx {
                return Err(tag("a refused fix changed something".into()));
            }
            if got.is_ok() {
                // round trip every day of the 3 months around it
                let s = o_start(py, pmm, calc, &fx2);
                for k in 0..90 {
                    let d = add(s, k);
                    let (hh, _) =
                        to_hijri_with(d, calc, &fx2).map_err(|e| tag(format!("{e:?}")))?;
                    if hh != o_hijri(d, calc, &fx2) {
                        return Err(tag(format!(
                            "{d}: {hh:?} vs oracle {:?}",
                            o_hijri(d, calc, &fx2)
                        )));
                    }
                    if from_hijri_with(hh, calc, &fx2) != Ok(d) {
                        return Err(tag(format!(
                            "{hh:?} back to {:?}, want {d}",
                            from_hijri_with(hh, calc, &fx2)
                        )));
                    }
                }
            }
            format!("fix-{off}-{}", got.is_ok())
        }
        // 6: holiday list for a year
        6 => {
            let y = r.range(1950, 2150) as i16;
            let i = r.range(0, HOL_Q.len() as i64 - 1) as usize;
            let t = noise(
                &mut r,
                HOL_Q[i].replace("{y}", &y.to_string()),
                hard,
                &mut tags,
            );
            let a = ask(&t)?;
            if a.kind != "holidays"
                || a.year != Some(y)
                || a.holidays != egypt_holidays_with(y, calc, &fx)
            {
                return Err(tag(format!("'{t}': {:?} {:?}", a.kind, a.year)));
            }
            format!("hol-{i}")
        }
        // 7: working days skip holidays (H5)
        7 => {
            let a0 = add(today, r.range(-200, 200));
            let b0 = add(a0, r.range(0, 120));
            let (with, without, skipped) = working_days(a0, b0, &ctx);
            let mut hol: Vec<Date> = Vec::new();
            for y in a0.year()..=b0.year() {
                hol.extend(
                    egypt_holidays_with(y, calc, &fx)
                        .into_iter()
                        .map(|h| h.date),
                );
            }
            let (mut w1, mut w2, mut sk) = (0, 0, 0);
            let mut d = a0;
            while d <= b0 {
                let weekend = matches!(d.weekday(), Weekday::Friday | Weekday::Saturday);
                if !weekend {
                    w2 += 1;
                    if hol.contains(&d) {
                        sk += 1
                    } else {
                        w1 += 1
                    }
                }
                d = add(d, 1);
            }
            if (with, without, skipped.len()) != (w1, w2, sk) {
                return Err(tag(format!(
                    "{a0}..{b0}: ({with},{without},{}) want ({w1},{w2},{sk})",
                    skipped.len()
                )));
            }
            // a whole month asked by name ("كام يوم شغل في مارس ٢٠٢٧؟"): oracle walks the month day by day
            {
                let (y, m) = (a0.year(), r.range(1, 12) as i8);
                const EN_M: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
                const AR_M: [&[&str]; 12] = [&["يناير", "كانون الثاني"], &["فبراير", "شباط"], &["مارس", "آذار"], &["أبريل", "ابريل", "إبريل", "نيسان"], &["مايو", "أيار"], &["يونيو", "يونيه"], &["يوليو", "يوليه"], &["أغسطس", "اغسطس", "آب"], &["سبتمبر", "أيلول"], &["أكتوبر", "اكتوبر"], &["نوفمبر"], &["ديسمبر"]];
                let mi = (m - 1) as usize;
                let en = if r.chance(30) { EN_M[mi][..3].to_string() } else { EN_M[mi].to_string() };
                let ar = *r.pick(AR_M[mi]);
                let line = match r.range(0, 6) {
                    0 => format!("كام يوم شغل في {ar} {y}؟"),
                    1 => format!("عدد أيام العمل في شهر {ar} {y}"),
                    2 => format!("كام يوم عمل في {ar} سنة {y}"),
                    3 => format!("How many working days in {en} {y}?"),
                    4 => format!("how many business days are there in {en} {y}"),
                    5 => format!("number of work days in {en} {y}"),
                    _ => format!("في {ar} {y} كام يوم شغل"),
                };
                let t = noise(&mut r, line, hard, &mut tags);
                let first = Date::new(y, m, 1).unwrap();
                let last = first.last_of_month();
                let mut hol: Vec<Date> = egypt_holidays_with(y, calc, &fx).into_iter().map(|h| h.date).collect();
                hol.dedup();
                let (mut w1, mut w2, mut d) = (0i64, 0i64, first);
                while d <= last {
                    if !matches!(d.weekday(), Weekday::Friday | Weekday::Saturday) {
                        w2 += 1;
                        if !hol.contains(&d) { w1 += 1 }
                    }
                    d = add(d, 1);
                }
                let got = superapp_tools::quick::quick_date_with(&t, Some(&ctx)).and_then(|x| x.ok()).and_then(|x| x.working);
                match got {
                    Some(w) if (w.from, w.to, w.with_holidays as i64, w.without_holidays as i64) == (first, last, w1, w2) => {}
                    other => return Err(tag(format!("'{t}': {:?}, want {first}..{last} {w1}/{w2}", other.map(|w| (w.from, w.to, w.with_holidays, w.without_holidays))))),
                }
            }
            // the chat sentence too: "add n working days to <date>" skips holidays (oracle: walk day by day)
            let n = r.range(1, 60);
            let ar = r.chance(50);
            let line = if ar {
                format!("زود {n} يوم شغل على {a0}")
            } else {
                format!("add {n} working days to {a0}")
            };
            let t = noise(&mut r, line, hard, &mut tags);
            let got = superapp_tools::quick::quick_date_with(&t, Some(&ctx))
                .and_then(|x| x.ok())
                .and_then(|x| x.result);
            let mut hol2: Vec<Date> = Vec::new();
            for y in a0.year()..=a0.year() + 1 {
                hol2.extend(
                    egypt_holidays_with(y, calc, &fx)
                        .into_iter()
                        .map(|h| h.date),
                );
            }
            let (mut d, mut left) = (a0, n);
            while left > 0 {
                d = add(d, 1);
                if !matches!(d.weekday(), Weekday::Friday | Weekday::Saturday) && !hol2.contains(&d)
                {
                    left -= 1;
                }
            }
            if got != Some(d) {
                return Err(tag(format!("'{t}': {got:?}, want {d}")));
            }
            format!("work-{}", sk.min(5))
        }
        // 8: normal sentences are never caught
        _ => {
            let i = r.range(0, NOT_Q.len() as i64 - 1) as usize;
            let t = noise(&mut r, NOT_Q[i].to_string(), hard, &mut tags);
            if let Some(x) = read(&t, today) {
                return Err(tag(format!("'{t}' should not be caught, got {x:?}")));
            }
            format!("not-{i}")
        }
    };
    Ok(format!(
        "{sig}-{}-{}",
        if calc == Calc::Tabular { "tab" } else { "uq" },
        tags.join("+")
    ))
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
                if fails.len() < 10 {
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
#[ignore = "full run: cargo test --release --test hijri_quick_generators -- --ignored"]
fn hq_main_10k() {
    let (p, t) = run("hijri questions main", 1..=10_000);
    assert_eq!(p, t);
}
#[test]
#[ignore = "full run, after fixes only"]
fn hq_held_out_10k() {
    let (p, t) = run("hijri questions held-out", 900_001..=910_000);
    assert_eq!(p, t);
}
#[test]
fn hq_sample_2500_every_run() {
    let seed = 7_000_000
        + (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            % 1_000)
            * 2_500;
    let (p, t) = run("hijri questions sample", seed..=seed + 2_499);
    assert_eq!(p, t, "seeds {seed}..");
}

#[test]
fn hq_known() {
    let today = Date::new(2026, 12, 5).unwrap();
    let fx = Fixes::default();
    let ctx = Ctx {
        today,
        calc: Calc::UmmAlQura,
        fixes: &fx,
    };
    let a = |t: &str| answer(&read(t, today).unwrap().unwrap(), &ctx).unwrap();
    assert_eq!(
        a("النهارده كام هجري؟").hijri,
        Some(HijriDate {
            year: 1448,
            month: 6,
            day: 25
        })
    );
    assert_eq!(
        a("When is 1 Ramadan 1448?").greg,
        Date::new(2027, 2, 8).ok()
    );
    assert_eq!(a("When is 1 Ramadan 1448?").days_from_today, Some(65));
    assert_eq!(
        a("3/12/2026 هجري كام؟").hijri,
        Some(HijriDate {
            year: 1448,
            month: 6,
            day: 23
        }),
        "a 4-digit year after 1700 in numbers is Gregorian"
    );
    let fitr = a("عيد الفطر امتى");
    assert_eq!(
        (fitr.greg, fitr.last, fitr.expected),
        (
            Date::new(2027, 3, 9).ok(),
            Date::new(2027, 3, 11).ok(),
            true
        )
    );
    assert_eq!(a("إجازات مصر ٢٠٢٧").holidays.len(), 17);
    let (w, wo, sk) = working_days(
        Date::new(2027, 3, 1).unwrap(),
        Date::new(2027, 3, 31).unwrap(),
        &ctx,
    );
    assert_eq!(
        (w, wo, sk.len()),
        (20, 23, 3),
        "Ali's example on the mock-up"
    );
    assert!(matches!(
        read("31 رمضان 1447", today),
        Some(Err(("impossible_hijri", _)))
    ));
    // H5 in the chat sentence: Monday 8 Mar 2027 + 3 working days skips Eid (9–11) and the weekend → Tue 16 Mar
    let w = superapp_tools::quick::quick_date_with("add 3 working days to 2027-03-08", Some(&ctx))
        .unwrap()
        .unwrap();
    assert_eq!(w.result, Date::new(2027, 3, 16).ok());
    let w =
        superapp_tools::quick::quick_date_with("كام يوم شغل بين 1/3/2027 و 31/3/2027", Some(&ctx))
            .unwrap()
            .unwrap()
            .working
            .unwrap();
    assert_eq!(
        (w.with_holidays, w.without_holidays, w.skipped.len()),
        (20, 23, 3)
    );
    // Egypt announced Ramadan 1448 one day earlier: everything moves with it
    let mut fx = Fixes::default();
    fx.set(1448, 9, Some(-1), Calc::UmmAlQura).unwrap();
    let ctx = Ctx {
        today,
        calc: Calc::UmmAlQura,
        fixes: &fx,
    };
    let r = answer(
        &read("When is 1 Ramadan 1448?", today).unwrap().unwrap(),
        &ctx,
    )
    .unwrap();
    assert_eq!(
        (r.greg, r.announced, r.expected),
        (Date::new(2027, 2, 7).ok(), true, false)
    );
    // Shaban 1448 has 30 days in Umm al-Qura, so "Ramadan one day later" would make it 31: refused, nothing changed
    let mut f2 = Fixes::default();
    assert_eq!(f2.days_in(1448, 8, Calc::UmmAlQura), Ok(30));
    assert_eq!(
        f2.set(1448, 9, Some(1), Calc::UmmAlQura),
        Err(FixError::Length {
            year: 1448,
            month: 8,
            days: 31
        })
    );
    assert_eq!(f2, Fixes::default());
    assert_eq!(
        f2.set(1448, 9, Some(2), Calc::UmmAlQura),
        Err(FixError::Offset)
    );
}

/// Typed questions only (kinds 0–4, 6, 8), to measure how varied the phrasings are (aim ≥ 60 %).
#[test]
fn hq_phrasing_variety() {
    let (mut shapes, mut n) = (HashSet::new(), 0);
    for s in 0..6_000u64 {
        let seed = 3_000_000 + s;
        if let Ok(sig) = case(seed, true) {
            if !(sig.starts_with("fix-") || sig.starts_with("work-")) {
                n += 1;
                shapes.insert(sig);
            }
        }
    }
    let pct = shapes.len() * 100 / n;
    println!(
        "question phrasings: {} different of {n} ({pct} %)",
        shapes.len()
    );
    assert!(pct >= 60, "only {pct} %");
}

/// Mistake found 2026-12-05: on a page giving two Hijri dates in a row, "1464هـ 1 ربيع الأول" took the year of
/// the date before it, so "30 صفر" was lost and the page looked like it said only 1 Rabi al-Awwal.
#[test]
fn hq_two_dates_in_a_row() {
    let h = |y, m, d| superapp_tools::hijri::HijriDate { year: y, month: m, day: d };
    let mut got = find_hijri_dates("Today's Hijri date in Egypt: 30 صفر 1464هـ 1 ربيع الأول 1464هـ (21 فبراير 2042)");
    got.sort_by_key(|x| (x.month, x.day));
    assert_eq!(got, vec![h(1464, 2, 30), h(1464, 3, 1)]);
    let mut got = find_hijri_dates("5 رجب 1447 هـ 6 رجب 1447 هـ");
    got.sort_by_key(|x| x.day);
    assert_eq!(got, vec![h(1447, 7, 5), h(1447, 7, 6)]);
    // year-first order still read
    assert_eq!(find_hijri_dates("1464 صفر 30"), vec![h(1464, 2, 30)]);
}

/// Ali's own example on the approved page (2026-12-05): "كام يوم شغل في مارس ٢٠٢٧؟" was not read at all.
#[test]
fn hq_working_days_in_a_month() {
    let today = Date::new(2026, 12, 5).unwrap();
    let fx = Fixes::default();
    let ctx = Ctx { today, calc: Calc::UmmAlQura, fixes: &fx };
    for q in ["كام يوم شغل في مارس ٢٠٢٧؟", "How many working days in March 2027?", "عدد أيام العمل في شهر مارس 2027", "how many business days in mar 2027", "كام يوم شغل في 2027 مارس"] {
        let a = superapp_tools::quick::quick_date_with(q, Some(&ctx)).unwrap_or_else(|| panic!("not read: {q}")).unwrap();
        let w = a.working.unwrap_or_else(|| panic!("no working days: {q}"));
        assert_eq!((w.from, w.to, w.with_holidays, w.without_holidays, w.skipped.len()), (Date::new(2027, 3, 1).unwrap(), Date::new(2027, 3, 31).unwrap(), 20, 23, 3), "{q}");
    }
    // not a month question: a day, two months, no count asked, or no year
    for q in ["كام يوم شغل لحد 15 مارس 2027", "كام يوم شغل في مارس وأبريل 2027", "working days in March 2027", "كام يوم شغل في مارس"] {
        assert!(superapp_tools::quick::quick_date_with(q, Some(&ctx)).is_none_or(|r| r.map(|a| a.working.map(|w| w.from)) != Ok(Some(Date::new(2027, 3, 1).unwrap()))), "{q}");
    }
}
