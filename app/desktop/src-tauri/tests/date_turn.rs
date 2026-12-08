//! Hijri dates in the chat (Ali's OK 2026-12-05), with a fake internet (no test goes online):
//! - U1 today's date from the web: a generator of search pages (good, old, wrong, disagreeing, without
//!   today's date, the same site twice), judged by its own rules: only two different sites that name
//!   today and give the same Hijri date within a day are trusted; any disagreement → the laptop answers.
//! - "Use Egypt's date for this month": the fix it offers makes the laptop give Egypt's date.
//! - The chat turn: asks first when Internet is Off, "no" → laptop, offline → laptop, only the fixed
//!   search line is sent; H5 working-days card; U6 Hijri line only when switched on; settings saved.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::date_turn::{self, DateStore};
use superapp_desktop_lib::host::EngineHost;
use superapp_desktop_lib::models::ModelsDesk;
use superapp_desktop_lib::web_turn::{SettingsStore, WebChoice, WebDesk};
use superapp_engine::download::{Fetch, Opened};
use superapp_engine::freesearch::{self, Got, Web};
use superapp_tools::hijri::{self, Calc, Fixes, HijriDate};
use superapp_tools::jiff::civil::Date;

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
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.below((hi - lo + 1) as usize) as i64
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len())]
    }
    fn chance(&mut self, p: usize) -> bool {
        self.below(100) < p
    }
}
fn seed(s: u64) -> R {
    R(s.wrapping_mul(0x9E3779B97F4A7C15) | 1)
}
fn add(d: Date, n: i64) -> Date {
    d.checked_add(superapp_tools::jiff::Span::new().days(n))
        .unwrap()
}

/// A search page with these hits (title, snippet, url). Yahoo answers with nothing.
struct PageWeb {
    hits: Vec<(String, String, String)>,
    offline: bool,
    sent: Mutex<Vec<String>>,
}
impl Web for PageWeb {
    fn get(&self, url: &str) -> Result<Got, String> {
        self.sent.lock().unwrap().push(url.to_string());
        if self.offline {
            return Err("dns".into());
        }
        let ok = |b: String| {
            Ok(Got {
                status: 200,
                content_type: "text/html".into(),
                body: b,
            })
        };
        if url.starts_with("https://html.duckduckgo.com") {
            if self.hits.is_empty() {
                return ok("<p>No results.</p>".into());
            }
            let body: String = self.hits.iter().map(|(t, s, u)| format!(
                "<div class=\"result results_links web-result \"><h2><a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg={}\">{}</a></h2><a class=\"result__snippet\">{}</a></div>",
                superapp_engine::websearch::encode(u), t, s)).collect();
            return ok(body);
        }
        Ok(Got {
            status: 404,
            content_type: String::new(),
            body: String::new(),
        })
    }
}

const SITES: &[&str] = &[
    "https://www.dar-alifta.org/ar/hijri",
    "https://www.ahram.org.eg/News/1",
    "https://www.youm7.com/story/2",
    "https://www.masrawy.com/news/3",
    "https://www.elwatannews.com/news/4",
    "https://gate.ahram.org.eg/News/5",
    "https://www.almasryalyoum.com/news/6",
];
const AR_M: [&str; 12] = [
    "يناير",
    "فبراير",
    "مارس",
    "أبريل",
    "مايو",
    "يونيو",
    "يوليو",
    "أغسطس",
    "سبتمبر",
    "أكتوبر",
    "نوفمبر",
    "ديسمبر",
];
const EN_M: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn greg_text(r: &mut R, d: Date) -> String {
    let (dd, m, y) = (d.day(), d.month() as usize, d.year());
    match r.below(6) {
        0 => format!("{dd} {} {y}", AR_M[m - 1]),
        1 => format!("{dd} {} {y}م", AR_M[m - 1]),
        2 => format!("{} {dd}, {y}", EN_M[m - 1]),
        3 => format!("{dd} {} {y}", EN_M[m - 1]),
        4 => format!("{:02}/{:02}/{y}", dd, m),
        _ => d.to_string(),
    }
}
fn hijri_text(r: &mut R, h: HijriDate) -> String {
    let (en, ar) = hijri::show(h);
    match r.below(4) {
        0 => ar,
        1 => ar.replace(" هـ", "هـ"),
        2 => en,
        _ => ar.replace(" هـ", ""),
    }
}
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
fn page(r: &mut R, g: &str, h: &str, hard: bool) -> (String, String) {
    let (t, s) = match r.below(5) {
        0 => (
            "التاريخ الهجري اليوم".to_string(),
            format!("التاريخ الهجري اليوم في مصر {h} الموافق {g}"),
        ),
        1 => ("تاريخ اليوم هجري وميلادي".to_string(), format!("{g} - {h}")),
        2 => (
            "Hijri date today".to_string(),
            format!("Today's Hijri date in Egypt: {h} ({g})"),
        ),
        3 => (
            "اعرف تاريخ اليوم".to_string(),
            format!("اليوم {h} | {g} حسب دار الإفتاء"),
        ),
        _ => (
            "Islamic date".to_string(),
            format!("{g} corresponds to {h}"),
        ),
    };
    let mut s = s;
    if hard {
        if r.chance(30) {
            s = eastern(&s);
        }
        if r.chance(20) {
            s = format!("\u{200F}{s}");
        }
        if r.chance(20) {
            s = s.replace(' ', "  ");
        }
    }
    (t, s)
}

/// One case: pages of several kinds. The judge works out what must happen from how each page was made.
fn case(sd: u64, hard: bool) -> Result<String, String> {
    let mut r = seed(sd);
    let tag = |s: String| format!("seed {sd}: {s}");
    let today = add(Date::new(2001, 1, 1).unwrap(), r.range(0, 365 * 60));
    let laptop = hijri::to_hijri(today, Calc::UmmAlQura).unwrap();
    let shift = r.range(-1, 1); // Egypt's day vs the Saudi table
    let egypt = hijri::to_hijri(add(today, -shift), Calc::UmmAlQura).unwrap();
    let other = hijri::to_hijri(
        add(today, -shift + if r.chance(50) { 1 } else { -1 }),
        Calc::UmmAlQura,
    )
    .unwrap();
    let offline = r.chance(4);
    let n = r.range(0, 6) as usize;
    let mut hits = Vec::new();
    let near = |h: HijriDate| {
        hijri::from_hijri(h, Calc::UmmAlQura)
            .map(|d| (d - today).get_days().abs() <= 1)
            .unwrap_or(false)
    };
    let (mut good, mut against): (HashSet<String>, HashSet<String>) =
        (HashSet::new(), HashSet::new());
    let mut kinds = Vec::new();
    for i in 0..n {
        // each page its own address (two results with one address are one page)
        let url = format!("{}/p{i}", r.pick(SITES));
        let site = url
            .split('/')
            .nth(2)
            .unwrap()
            .trim_start_matches("www.")
            .to_string();
        let k = r.below(10);
        let (g, h) = match k {
            0..=4 => {
                good.insert(site.clone());
                (greg_text(&mut r, today), hijri_text(&mut r, egypt))
            } // good
            5 => {
                // an old page: another day, that day's Hijri date
                let old = add(today, -r.range(2, 400));
                let h = hijri::to_hijri(old, Calc::UmmAlQura).unwrap();
                (greg_text(&mut r, old), hijri_text(&mut r, h))
            }
            6 => {
                // names today but a Hijri date far off: ignored
                let h = hijri::to_hijri(add(today, r.range(3, 60)), Calc::UmmAlQura).unwrap();
                (greg_text(&mut r, today), hijri_text(&mut r, h))
            }
            7 => (String::new(), hijri_text(&mut r, egypt)), // no Gregorian day: ignored
            // disagrees: counts against only when it is within a day of the laptop (else it is ignored as far off)
            8 => {
                if near(other) {
                    against.insert(site.clone());
                }
                (greg_text(&mut r, today), hijri_text(&mut r, other))
            }
            // one page, two dates: unclear → ignored; unless the second is far off, then the page gives Egypt's date
            _ => {
                if !near(other) {
                    good.insert(site.clone());
                }
                (
                    greg_text(&mut r, today),
                    format!(
                        "{} {}",
                        hijri_text(&mut r, egypt),
                        hijri_text(&mut r, other)
                    ),
                )
            }
        };
        kinds.push(k.min(9));
        let (t, s) = page(&mut r, &g, &h, hard);
        hits.push((t, s, url));
    }
    let web = PageWeb {
        hits,
        offline,
        sent: Mutex::new(vec![]),
    };
    let got = date_turn::from_web(&web, today, Calc::UmmAlQura);
    // privacy: only the fixed search line went out
    for u in web.sent.lock().unwrap().iter() {
        if let Some(q) = u.split("q=").nth(1) {
            let q = freesearch::percent_decode(q.split('&').next().unwrap_or(""));
            if q.replace('+', " ") != date_turn::QUERY {
                return Err(tag(format!("sent '{q}'")));
            }
        }
    }
    // the judge: offline → error; pages for two different dates → not sure; else one date needs 2+ different sites
    let want: Result<Option<HijriDate>, ()> = if offline {
        Err(())
    } else if !good.is_empty() && !against.is_empty() {
        Ok(None)
    } else if good.len() >= 2 {
        Ok(Some(egypt))
    } else if against.len() >= 2 {
        Ok(Some(other))
    } else {
        Ok(None)
    };
    let got_h = got.clone().map(|o| o.map(|w| w.hijri));
    if got_h != want {
        let pages: Vec<String> = web
            .hits
            .iter()
            .map(|(_, s, u)| format!("{} :: {s}", u.split('/').nth(2).unwrap()))
            .collect();
        return Err(tag(format!("today {today} egypt {egypt:?} other {other:?} near(other)={} pages {kinds:?}: got {got_h:?}, want {want:?}\n    {}", near(other), pages.join("\n    "))));
    }
    if let Ok(Some(w)) = &got {
        if w.sites.iter().any(|s| s.contains("dar-alifta")) && !w.sites[0].contains("dar-alifta") {
            return Err(tag("Dar al-Ifta not first".into()));
        }
        // the card and its fix
        let s = date_turn::DateSettings::default();
        let card = date_turn::today_card(today, &s, got.clone(), true);
        let wh = [w.hijri.year, w.hijri.month as i32, w.hijri.day as i32];
        if card.hijri != Some(wh) || card.source != "web" {
            return Err(tag(format!("card {:?}", card.hijri)));
        }
        let lap = [laptop.year, laptop.month as i32, laptop.day as i32];
        if lap == wh && !card.fix.is_empty() {
            return Err(tag("a fix offered when nothing differs".into()));
        }
        if lap != wh {
            // no button only when no ±1 choice of month starts can give Egypt's date
            if card.fix.is_empty() {
                if Fixes::default()
                    .align(today, w.hijri, Calc::UmmAlQura)
                    .is_ok()
                {
                    return Err(tag("Egypt differs but no fix offered".into()));
                }
            } else {
                // the button's changes, saved as rows, make the laptop say Egypt's date, marked "Egypt announced"
                let fx = Fixes(
                    card.fix
                        .iter()
                        .filter_map(|c| c.offset.map(|o| ((c.year, c.month), o)))
                        .collect(),
                );
                if fx.check(Calc::UmmAlQura).is_err() {
                    return Err(tag(format!(
                        "the button's changes {:?} break a month",
                        card.fix
                    )));
                }
                let (h, ann) = hijri::to_hijri_with(today, Calc::UmmAlQura, &fx).unwrap();
                if h != w.hijri || !ann {
                    return Err(tag(format!(
                        "after the fix the laptop says {h:?}, Egypt {:?}",
                        w.hijri
                    )));
                }
            }
        }
    }
    Ok(format!(
        "{:?}-{}-{}",
        got_h.map(|o| o.is_some()),
        good.len().min(3),
        against.len().min(2)
    ))
}

fn run(name: &str, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize) {
    let (mut pass, mut total, mut fails) = (0, 0, vec![]);
    let mut shapes = HashSet::new();
    for s in seeds {
        total += 1;
        match case(s, s % 2 == 0) {
            Ok(x) => {
                pass += 1;
                shapes.insert(x);
            }
            Err(e) => {
                if fails.len() < 8 {
                    fails.push(e)
                }
            }
        }
    }
    println!(
        "{name}: {pass}/{total} ({:.2} %), {} outcomes",
        pass as f64 * 100.0 / total as f64,
        shapes.len()
    );
    for f in &fails {
        println!("  FAIL {f}");
    }
    (pass, total)
}

#[test]
#[ignore = "full run: cargo test --test date_turn -- --ignored"]
fn web_today_main_10k() {
    let (p, t) = run("web today main", 1..=10_000);
    assert_eq!(p, t);
}
#[test]
#[ignore = "full run, after fixes only"]
fn web_today_held_out_10k() {
    let (p, t) = run("web today held-out", 900_001..=910_000);
    assert_eq!(p, t);
}
#[test]
fn web_today_sample_2500_every_run() {
    let s = 7_000_000
        + (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            % 1_000)
            * 2_500;
    let (p, t) = run("web today sample", s..=s + 2_499);
    assert_eq!(p, t, "seeds {s}..");
}

// ---------- the chat turn ----------

struct NoFetch;
impl Fetch for NoFetch {
    fn open(&self, _: &str, _: u64) -> Result<Opened, String> {
        Err("no downloads in this test".into())
    }
}

fn desk_with(web: Arc<dyn Web>, auto: bool, dir: &std::path::Path) -> ChatDesk {
    let settings = SettingsStore::default();
    settings.set_auto(auto).unwrap();
    let chat = ChatDesk::default()
        .with_web(WebDesk {
            settings,
            web,
            names: vec![],
            cache: None,
        })
        .with_dates(DateStore::open(dir.join("dates.json")));
    chat.set_today(Some("2026-12-05".into()));
    chat
}
fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("superapp_dates_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn egypt_pages() -> Vec<(String, String, String)> {
    vec![
        (
            "التاريخ الهجري اليوم".into(),
            "التاريخ الهجري اليوم في مصر 24 جمادى الآخرة 1448 هـ الموافق 5 ديسمبر 2026".into(),
            "https://www.dar-alifta.org/ar/x".into(),
        ),
        (
            "Hijri date today".into(),
            "Today's Hijri date in Egypt: 24 Jumada al-Akhirah 1448 AH (December 5, 2026)".into(),
            "https://www.ahram.org.eg/News/1".into(),
        ),
    ]
}
fn card_of(evs: &[ChatEvent]) -> date_turn::DateCard {
    evs.iter()
        .find_map(|e| {
            if let ChatEvent::Date { card } = e {
                Some((**card).clone())
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("no card: {evs:?}"))
}

#[test]
fn todays_hijri_date_follows_the_internet_setting() {
    let host = EngineHost::new(None, vec![], 1024); // no engine: code answers
    let desk = ModelsDesk::new(
        vec![],
        std::env::temp_dir(),
        std::env::temp_dir(),
        Arc::new(NoFetch),
    );
    let dir = tmp("setting");
    let web = Arc::new(PageWeb {
        hits: egypt_pages(),
        offline: false,
        sent: Mutex::new(vec![]),
    });
    // Internet Off: asks first, with the exact line it would send; nothing went out
    let chat = desk_with(web.clone(), false, &dir);
    let mut evs = vec![];
    chat.send_with(
        &host,
        &desk,
        "النهارده كام هجري؟",
        false,
        None,
        None,
        &mut |e| evs.push(e),
    );
    assert!(
        matches!(&evs[0], ChatEvent::WebAsk { reason, queries, .. } if reason == "hijri_today" && queries == &vec![date_turn::QUERY.to_string()]),
        "{evs:?}"
    );
    assert!(web.sent.lock().unwrap().is_empty());
    // "Answer without internet": the laptop's Umm al-Qura date, saying why
    let mut evs = vec![];
    chat.send_with(
        &host,
        &desk,
        "النهارده كام هجري؟",
        false,
        None,
        Some(WebChoice::NoWeb),
        &mut |e| evs.push(e),
    );
    let c = card_of(&evs);
    assert_eq!(
        (c.source.as_str(), c.why.as_str(), c.hijri),
        ("laptop", "no_web", Some([1448, 6, 25]))
    );
    // Ali said yes: Egypt's date from two sites, Dar al-Ifta first, the Saudi table's 25 shown, the fix offered
    let mut evs = vec![];
    chat.send_with(
        &host,
        &desk,
        "النهارده كام هجري؟",
        false,
        None,
        Some(WebChoice::Search {
            query: String::new(),
            queries: vec![date_turn::QUERY.into()],
        }),
        &mut |e| evs.push(e),
    );
    let c = card_of(&evs);
    assert_eq!(
        (c.source.as_str(), c.hijri, c.laptop),
        ("web", Some([1448, 6, 24]), Some([1448, 6, 25]))
    );
    // Jumada al-Akhirah starts a day later; Jumada al-Ula would then be 31 days, so it moves too (shown to Ali)
    // (and Rabi al-Akhir before it; Rajab after it, else Jumada al-Akhirah would be 28 days)
    let fc = |m: u8| date_turn::FixChange {
        year: 1448,
        month: m,
        offset: Some(1),
    };
    assert_eq!(c.fix, vec![fc(6), fc(5), fc(4), fc(7)]);
    let shown = c.fix.clone();
    assert_eq!(
        c.sites,
        vec!["dar-alifta.org".to_string(), "ahram.org.eg".to_string()]
    );
    assert!(matches!(evs.last(), Some(ChatEvent::Done { model, .. }) if model == "calendar"));
    // the button: Jumada al-Akhirah 1448 started 1 day later in Egypt → the laptop now says 24, "Egypt announced"
    let (_, done) = chat
        .dates
        .use_egypt(Date::new(2026, 12, 5).unwrap(), [1448, 6, 24])
        .unwrap();
    assert_eq!(done, shown, "the button does what the card showed");
    let mut evs = vec![];
    chat.send_with(
        &host,
        &desk,
        "What's the Hijri date today?",
        false,
        None,
        Some(WebChoice::NoWeb),
        &mut |e| evs.push(e),
    );
    let c = card_of(&evs);
    assert_eq!((c.hijri, c.announced), (Some([1448, 6, 24]), true));
    // saved on the laptop, read back by a new store
    let saved = DateStore::open(dir.join("dates.json")).get().fixes;
    assert_eq!(
        saved,
        (4..=7)
            .map(|m| date_turn::FixRow {
                year: 1448,
                month: m,
                offset: 1
            })
            .collect::<Vec<_>>()
    );
    // Internet On + offline → the laptop answers, saying it's offline; Internet On + no clear pages → "not sure"
    let off = Arc::new(PageWeb {
        hits: vec![],
        offline: true,
        sent: Mutex::new(vec![]),
    });
    let chat = desk_with(off, true, &tmp("offline"));
    let mut evs = vec![];
    chat.send_with(
        &host,
        &desk,
        "hijri date today",
        false,
        None,
        None,
        &mut |e| evs.push(e),
    );
    assert_eq!(card_of(&evs).why, "offline");
    let one = Arc::new(PageWeb {
        hits: egypt_pages()[..1].to_vec(),
        offline: false,
        sent: Mutex::new(vec![]),
    });
    let chat = desk_with(one, true, &tmp("one"));
    let mut evs = vec![];
    chat.send_with(
        &host,
        &desk,
        "hijri date today",
        false,
        None,
        None,
        &mut |e| evs.push(e),
    );
    assert_eq!(
        (card_of(&evs).source.as_str(), card_of(&evs).why.as_str()),
        ("laptop", "not_sure"),
        "one site is not enough"
    );
}

#[test]
fn other_questions_holidays_working_days_and_the_hijri_line() {
    let host = EngineHost::new(None, vec![], 1024);
    let desk = ModelsDesk::new(
        vec![],
        std::env::temp_dir(),
        std::env::temp_dir(),
        Arc::new(NoFetch),
    );
    let web = Arc::new(PageWeb {
        hits: vec![],
        offline: true,
        sent: Mutex::new(vec![]),
    });
    let dir = tmp("other");
    let chat = desk_with(web.clone(), false, &dir);
    let ask = |t: &str| {
        let mut evs = vec![];
        chat.send_with(&host, &desk, t, false, None, None, &mut |e| evs.push(e));
        evs
    };
    // H2 and H4 never need the internet
    let c = card_of(&ask("أول رمضان ١٤٤٨ إمتى؟"));
    assert_eq!(
        (
            c.kind.as_str(),
            c.greg.as_deref(),
            c.days_from_today,
            c.expected
        ),
        ("to_greg", Some("2027-02-08"), Some(65), true)
    );
    let c = card_of(&ask("إجازات مصر ٢٠٢٧"));
    assert_eq!((c.kind.as_str(), c.holidays.len()), ("holidays", 17));
    assert!(c
        .holidays
        .iter()
        .any(|h| h.code == "sham" && h.date == "2027-05-03" && h.kind == "easter"));
    assert!(web.sent.lock().unwrap().is_empty(), "nothing went online");
    // H5: working days skip Eid al-Fitr; the number without holidays is kept for the button
    let evs = ask("كام يوم شغل بين 1/3/2027 و 31/3/2027؟");
    let c = card_of(&evs);
    assert_eq!(
        (c.kind.as_str(), c.count, c.without, c.holidays.len()),
        ("working", Some(20), Some(23), 3)
    );
    assert!(
        matches!(evs.iter().find(|e| matches!(e, ChatEvent::Token { .. })), Some(ChatEvent::Token { text }) if text.starts_with("20 يوم شغل"))
    );
    // Ali's own example from the approved page: a whole month by name
    let c = card_of(&ask("كام يوم شغل في مارس ٢٠٢٧؟"));
    assert_eq!((c.kind.as_str(), c.count, c.without, c.from.as_deref(), c.to.as_deref()), ("working", Some(20), Some(23), Some("2027-03-01"), Some("2027-03-31")));
    // U6: no Hijri line until Ali turns it on
    let line = |evs: &[ChatEvent]| {
        evs.iter()
            .find_map(|e| {
                if let ChatEvent::Token { text } = e {
                    Some(text.clone())
                } else {
                    None
                }
            })
            .unwrap()
    };
    assert_eq!(
        line(&ask("what day is 10 days after 2027-01-01")),
        "2027-01-11 (Monday) = 2027-01-01 + 10 days"
    );
    chat.dates.set_line(true).unwrap();
    assert_eq!(
        line(&ask("what day is 10 days after 2027-01-01")),
        "2027-01-11 (Monday) = 2027-01-01 + 10 days\nHijri: 3 Shaban 1448 AH (Umm al-Qura)"
    );
    // impossible Hijri day: asked, not guessed
    assert!(ask("31 رمضان 1447 امتى")
        .iter()
        .any(|e| matches!(e, ChatEvent::Ask { code, .. } if code == "impossible_hijri")));
}

#[test]
fn settings_store_rules() {
    let dir = tmp("store");
    // a broken file → the safe start
    std::fs::write(dir.join("dates.json"), "{not json").unwrap();
    let st = DateStore::open(dir.join("dates.json"));
    assert_eq!(st.get(), date_turn::DateSettings::default());
    assert!(!st.get().hijri_line, "the Hijri line starts off (U6)");
    // Ramadan 1448 a day later makes Shaban 31 days, so Shaban moves too: Settings shows the plan before saving
    let fc = |m: u8| date_turn::FixChange {
        year: 1448,
        month: m,
        offset: Some(1),
    };
    assert_eq!(
        st.plan_fix(1448, 9, Some(1)),
        Ok(vec![fc(9), fc(8), fc(7), fc(10)])
    );
    assert!(st.get().fixes.is_empty(), "a plan saves nothing");
    // a forced move that would change a month Ali fixed himself is refused and changes nothing
    st.set_fix(1448, 8, Some(0)).unwrap();
    assert_eq!(
        st.set_fix(1448, 9, Some(1)).map(|x| x.1),
        Err("length:1448:8:31".into())
    );
    assert_eq!(
        st.get().fixes,
        vec![date_turn::FixRow {
            year: 1448,
            month: 8,
            offset: 0
        }]
    );
    st.set_fix(1448, 8, None).unwrap();
    assert_eq!(st.set_fix(1448, 9, Some(5)), Err("offset".into()));
    st.set_fix(1448, 9, Some(-1)).unwrap();
    // switching calendar keeps the fixes that still fit, names the ones dropped
    let (s, dropped) = st.set_calc("tab").unwrap();
    assert_eq!(s.calc, "tab");
    assert_eq!(s.fixes.len() + dropped.len(), 1);
    assert_eq!(st.set_calc("other").err(), Some("calc".to_string()));
    // clearing
    st.set_calc("uq").unwrap();
    st.set_fix(1448, 9, Some(-1)).ok();
    st.set_fix(1448, 9, None).unwrap();
    assert!(DateStore::open(dir.join("dates.json"))
        .get()
        .fixes
        .is_empty());
    // a hand-edited file with an impossible fix can't make an impossible month
    std::fs::write(
        dir.join("dates.json"),
        r#"{"calc":"uq","fixes":[{"year":1448,"month":9,"offset":1}]}"#,
    )
    .unwrap();
    assert!(DateStore::open(dir.join("dates.json"))
        .get()
        .fixes()
        .0
        .is_empty());
    let v = date_turn::view(&st.get(), Date::new(2026, 12, 5).ok());
    assert_eq!(
        (v.today_uq, v.today_tab, v.months.len()),
        (Some([1448, 6, 25]), Some([1448, 6, 24]), 3)
    );
    assert_eq!((v.today_mine, v.today_announced), (Some([1448, 6, 25]), false));
    // with a fix, Settings shows its effect on today: Jumada al-Akhirah a day earlier → the 26th, "Egypt announced"
    let (s, _) = st.set_fix(1448, 6, Some(-1)).unwrap();
    let v = date_turn::view(&s, Date::new(2026, 12, 5).ok());
    assert_eq!((v.today_uq, v.today_mine, v.today_announced), (Some([1448, 6, 25]), Some([1448, 6, 26]), true));
}
