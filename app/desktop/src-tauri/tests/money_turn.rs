//! The money step (Ali's U1–U6, OK 2026-12-05), with a fake internet (no test goes online):
//! - Exact cases: Ali's own example ("1.500 يورو"), unsure → ask, a wrong or made-up reading → ask or
//!   code's own reading, "دينار" from the chat, Ali's buttons, direct → opposite → via USD → none,
//!   ✓✓ only for a second site with the same rate.
//! - A generator of 10,000 questions × model behaviours × broken rate pages, checked against an
//!   independent reference (whole numbers, not the app's maths): the right result to the last
//!   decimal, the right rate route, never a made-up amount, only currency codes sent online.
//!   Held-out seeds + a 2,500 sample on every run; HARD mode (Eastern digits, marks, spaces).

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use superapp_desktop_lib::money_turn::{self, MoneyFix, Reading};
use superapp_engine::freesearch::{self, Got, Web};
use superapp_engine::research::MoneyRead;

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

/// 1 USD = this many, in millionths (a fixed day's table).
const TABLE: &[(&str, i128)] = &[
    ("USD", 1_000_000),
    ("EGP", 48_502_100),
    ("EUR", 921_300),
    ("SAR", 3_750_000),
    ("AED", 3_672_500),
    ("GBP", 789_400),
    ("KWD", 307_100),
    ("JOD", 709_000),
    ("BHD", 376_000),
    ("JPY", 151_200_000),
    ("TRY", 34_120_000),
    ("CNY", 7_245_000),
];
fn usd(c: &str) -> i128 {
    TABLE.iter().find(|t| t.0 == c).unwrap().1
}
/// 1 base = ? want, rounded to 6 decimals, in millionths (how the fake rate site writes it).
fn cross(base: &str, want: &str) -> i128 {
    let (n, d) = (usd(want) * 1_000_000, usd(base));
    (2 * n + d) / (2 * d)
}
fn six(x: i128) -> String {
    format!("{}.{:06}", x / 1_000_000, x % 1_000_000)
}

struct RateWeb {
    down: HashSet<String>,
    offline: bool,
    second: Option<i128>,
    sent: Mutex<Vec<String>>,
}
impl RateWeb {
    fn new() -> Self {
        Self {
            down: HashSet::new(),
            offline: false,
            second: None,
            sent: Mutex::new(vec![]),
        }
    }
    fn sent(&self) -> Vec<String> {
        self.sent.lock().unwrap().clone()
    }
}
impl Web for RateWeb {
    fn get(&self, url: &str) -> Result<Got, String> {
        self.sent.lock().unwrap().push(url.to_string());
        if self.offline {
            return Err("dns".into());
        }
        let ok = |b: String| {
            Ok(Got {
                status: 200,
                content_type: "application/json".into(),
                body: b,
            })
        };
        if let Some(base) = url.strip_prefix("https://open.er-api.com/v6/latest/") {
            if self.down.contains(base) {
                return Ok(Got {
                    status: 503,
                    content_type: String::new(),
                    body: String::new(),
                });
            }
            let rates: Vec<String> = TABLE
                .iter()
                .map(|(c, _)| format!("\"{c}\":{}", six(cross(base, c))))
                .collect();
            return ok(format!(
                r#"{{"result":"success","base_code":"{base}","time_last_update_utc":"Fri, 05 Dec 2026 00:02:31 +0000","rates":{{{}}}}}"#,
                rates.join(",")
            ));
        }
        if url.starts_with("https://html.duckduckgo.com") {
            let q = freesearch::percent_decode(
                url.split("q=").nth(1).unwrap().split('&').next().unwrap(),
            );
            let w: Vec<&str> = q.split(' ').collect();
            let body = match self.second {
                Some(r) => format!("<div class=\"result results_links web-result \"><h2><a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg={}\">{} to {} rate</a></h2><a class=\"result__snippet\">1 {} = {} {} mid-market rate</a></div>",
                    superapp_engine::websearch::encode("https://www.xe.com/currencyconverter"), w[1], w[3], w[1], six(r), w[3]),
                None => "<p>No results.</p>".into(),
            };
            return ok(body);
        }
        Ok(Got {
            status: 404,
            content_type: String::new(),
            body: String::new(),
        })
    }
}

fn mr(text: &str, amount: &str, sure: bool) -> MoneyRead {
    MoneyRead {
        amount_text: text.into(),
        amount: amount.into(),
        read: String::new(),
        sure,
    }
}

fn sure(
    r: Option<Reading>,
) -> (
    String,
    String,
    String,
    &'static str,
    Vec<money_turn::MoneyChoice>,
) {
    match r {
        Some(Reading::Sure {
            amount,
            from,
            to,
            by,
            others,
            ..
        }) => (money_turn::plain(&amount, 2), from, to, by, others),
        other => panic!("not sure: {other:?}"),
    }
}
fn ask(r: Option<Reading>) -> money_turn::MoneyAsk {
    match r {
        Some(Reading::Ask(a)) => a,
        other => panic!("not an ask: {other:?}"),
    }
}

#[test]
fn alis_example_reads_1500_and_offers_1_5() {
    let text = "قطعة الغيار بـ 1.500 يورو، يعني كام جنيه؟";
    let (a, f, t, by, others) = sure(money_turn::read(
        text,
        "",
        Some(&mr("1.500", "1500", true)),
        Some("EUR"),
        Some("EGP"),
        None,
    ));
    assert_eq!(
        (a.as_str(), f.as_str(), t.as_str(), by),
        ("1500", "EUR", "EGP", "model")
    );
    assert_eq!(
        others
            .iter()
            .map(|c| (c.kind.as_str(), c.fix.amount.as_str()))
            .collect::<Vec<_>>(),
        vec![("amount", "1.5")],
        "Change offers the other reading"
    );
    // the card: 1,500 × 52.645010 (1 EUR in EGP, the rate site's own 6 decimals)
    let web = RateWeb::new();
    let (rates, route, updated) = money_turn::fetch(&web, "EUR", "EGP").unwrap();
    assert_eq!(route, "direct");
    let amount = superapp_tools::money::plain_number("1500").unwrap();
    let c = money_turn::card(&amount, "1.500", "EUR", "EGP", &rates, route, &updated).unwrap();
    assert_eq!(six(cross("EUR", "EGP")), "52.645284");
    assert_eq!(
        (c.amount.as_str(), c.value.as_str(), c.rate.as_str()),
        ("1,500.00", "78,967.93", "52.6453")
    );
    assert_eq!(
        web.sent(),
        vec!["https://open.er-api.com/v6/latest/EUR".to_string()],
        "only the currency goes online, never 1,500"
    );
    assert!(money_turn::answer(&c, true).contains("78,967.93 EGP"));
}

#[test]
fn unsure_or_wrong_readings_ask_with_buttons() {
    let text = "قطعة الغيار بـ 1.500 يورو، يعني كام جنيه؟";
    let a = ask(money_turn::read(
        text,
        "",
        Some(&mr("1.500", "1500", false)),
        Some("EUR"),
        Some("EGP"),
        None,
    ));
    assert_eq!(a.why, "unsure");
    assert_eq!(
        a.choices
            .iter()
            .map(|c| c.fix.amount.as_str())
            .collect::<Vec<_>>(),
        vec!["1500", "1.5"],
        "the model's reading first, then the other"
    );
    let a = ask(money_turn::read(
        text,
        "",
        Some(&mr("1.500", "15", true)),
        Some("EUR"),
        Some("EGP"),
        None,
    ));
    assert_eq!(
        (a.why.as_str(), a.choices.len()),
        ("amount", 2),
        "15 is not a way to read 1.500: Ali picks"
    );
    // a made-up amount: code's own reading takes over (1.500 is two-way → ask), never 900
    let a = ask(money_turn::read(
        text,
        "",
        Some(&mr("900", "900", true)),
        Some("EUR"),
        Some("EGP"),
        None,
    ));
    assert!(a.choices.iter().all(|c| c.fix.amount != "900"));
    // a currency not named anywhere: the model's EUR is refused, code reads the dollars
    let (a, f, t, by, _) = sure(money_turn::read(
        "حول 200 دولار لجنيه",
        "",
        Some(&mr("200", "200", true)),
        Some("EUR"),
        Some("EGP"),
        None,
    ));
    assert_eq!(
        (a.as_str(), f.as_str(), t.as_str(), by),
        ("200", "USD", "EGP", "code")
    );
}

#[test]
fn zero_and_long_sentences() {
    // found by mutation checks: a zero amount must never be "converted"; a wrong reading in a long
    // sentence (too long for code's own quick reader) is still asked, not dropped
    for m in [Some(mr("0", "0", true)), None] {
        assert!(!matches!(
            money_turn::read(
                "حول 0 دولار لجنيه",
                "",
                m.as_ref(),
                Some("USD"),
                Some("EGP"),
                None
            ),
            Some(Reading::Sure { .. })
        ));
    }
    let long = "انا كنت بكلم المورد امبارح وقالي ان قطعة الغيار الجديدة للونش هتتكلف 1.500 يورو من المانيا يعني كام جنيه مصري تقريبا النهارده لو حولت";
    let a = ask(money_turn::read(
        long,
        "",
        Some(&mr("1.500", "15", true)),
        Some("EUR"),
        Some("EGP"),
        None,
    ));
    assert_eq!(
        (
            a.why.as_str(),
            a.choices
                .iter()
                .map(|c| c.fix.amount.as_str())
                .collect::<Vec<_>>()
        ),
        ("amount", vec!["1.5", "1500"])
    );
    let (a, ..) = sure(money_turn::read(
        long,
        "",
        Some(&mr("1.500", "1500", true)),
        Some("EUR"),
        Some("EGP"),
        None,
    ));
    assert_eq!(a, "1500", "the model understands long messages too (M6)");
}

#[test]
fn dinar_from_the_chat_and_its_family() {
    let chat = "عندي عرض شغل في الكويت بمرتب بالدينار الكويتي";
    let (a, f, _, by, others) = sure(money_turn::read(
        "طب 900 دينار يعني كام جنيه؟",
        chat,
        Some(&mr("900", "900", true)),
        Some("KWD"),
        Some("EGP"),
        None,
    ));
    assert_eq!((a.as_str(), f.as_str(), by), ("900", "KWD", "model"));
    assert!(
        others.is_empty(),
        "named in the chat as Kuwaiti: nothing to doubt"
    );
    // with no chat: "دينار" alone → KWD is allowed, Jordanian and Bahraini offered in Change
    let (_, f, _, _, others) = sure(money_turn::read(
        "900 دينار يعني كام جنيه؟",
        "",
        Some(&mr("900", "900", true)),
        Some("KWD"),
        Some("EGP"),
        None,
    ));
    assert_eq!(f, "KWD");
    assert_eq!(
        others
            .iter()
            .map(|c| (c.kind.as_str(), c.fix.from.as_str()))
            .collect::<Vec<_>>(),
        vec![("from", "JOD"), ("from", "BHD")]
    );
    // no model reading at all: code asks which dinar
    let a = ask(money_turn::read(
        "900 دينار يعني كام جنيه؟",
        "",
        None,
        None,
        None,
        None,
    ));
    assert_eq!(a.why, "currency");
    assert_eq!(
        a.choices
            .iter()
            .map(|c| c.fix.from.as_str())
            .collect::<Vec<_>>(),
        vec!["KWD", "JOD", "BHD"]
    );
}

#[test]
fn alis_buttons_win_and_bad_ones_are_refused() {
    let fix = |a: &str, f: &str, t: &str| MoneyFix {
        amount: a.into(),
        from: f.into(),
        to: t.into(),
    };
    let (a, f, t, by, _) = sure(money_turn::read(
        "anything",
        "",
        Some(&mr("1", "1", true)),
        Some("USD"),
        Some("EGP"),
        Some(&fix("1.5", "EUR", "SAR")),
    ));
    assert_eq!(
        (a.as_str(), f.as_str(), t.as_str(), by),
        ("1.5", "EUR", "SAR", "ali")
    );
    assert!(
        money_turn::read("x", "", None, None, None, Some(&fix("1.5", "EUR", "EUR"))).is_none(),
        "same currency"
    );
    assert!(
        money_turn::read("x", "", None, None, None, Some(&fix("0", "EUR", "EGP"))).is_none(),
        "zero"
    );
    assert!(
        money_turn::read("x", "", None, None, None, Some(&fix("1.5", "XYZ", "EGP"))).is_none(),
        "unknown code"
    );
    assert!(
        money_turn::read("x", "", None, None, None, Some(&fix("1,5", "EUR", "EGP")))
            .is_some_and(|r| matches!(r, Reading::Sure { .. })),
        "commas ignored: 15"
    );
}

#[test]
fn direct_then_opposite_then_via_usd_then_nothing() {
    let mut web = RateWeb::new();
    assert_eq!(money_turn::fetch(&web, "EUR", "SAR").unwrap().1, "direct");
    web.down.insert("EUR".into());
    let (rates, route, _) = money_turn::fetch(&web, "EUR", "SAR").unwrap();
    assert_eq!((route, rates[0].from.as_str()), ("opposite", "SAR"));
    web.down.insert("SAR".into());
    let (rates, route, _) = money_turn::fetch(&web, "EUR", "SAR").unwrap();
    assert_eq!((route, rates.len()), ("via_usd", 2));
    let c = money_turn::card(
        &superapp_tools::money::plain_number("100").unwrap(),
        "100",
        "EUR",
        "SAR",
        &rates,
        route,
        "",
    )
    .unwrap();
    assert_eq!(
        c.hops
            .iter()
            .map(|h| (h.from.as_str(), h.to.as_str(), h.back))
            .collect::<Vec<_>>(),
        vec![("USD", "EUR", true), ("USD", "SAR", false)],
        "÷ then ×, shown as steps"
    );
    web.down.insert("USD".into());
    assert!(
        money_turn::fetch(&web, "EUR", "SAR").is_none(),
        "nothing works: no rate, never a guess"
    );
    web.offline = true;
    assert!(money_turn::fetch(&web, "EUR", "SAR").is_none());
    assert!(money_turn::cant_line("EUR", "SAR", true).contains("مش هخمّن"));
}

#[test]
fn second_site_only_when_it_really_agrees() {
    let one = superapp_tools::money::plain_number(&six(cross("EUR", "EGP"))).unwrap();
    let mut web = RateWeb::new();
    web.second = Some(cross("EUR", "EGP") + 100_000); // +0.1 EGP on 52.6 (0.19 %): the same rate
    assert_eq!(
        money_turn::second_site(&web, "EUR", "EGP", &one).as_deref(),
        Some("xe.com")
    );
    web.second = Some(cross("EUR", "EGP") * 102 / 100); // 2 % off: not the same
    assert_eq!(money_turn::second_site(&web, "EUR", "EGP", &one), None);
    web.second = Some(cross("EGP", "EUR")); // the opposite rate (1 EGP = 0.019 EUR) counts too
    assert_eq!(
        money_turn::second_site(&web, "EUR", "EGP", &one).as_deref(),
        Some("xe.com")
    );
    let q: Vec<String> = web
        .sent()
        .iter()
        .filter(|u| u.contains("duckduckgo"))
        .map(|u| {
            freesearch::percent_decode(u.split("q=").nth(1).unwrap().split('&').next().unwrap())
        })
        .collect();
    assert!(
        q.iter().all(|q| q == "1 EUR to EGP"),
        "only the two codes are searched: {q:?}"
    );
}

#[test]
fn rates_with_three_decimals_work() {
    // found by the generator: the site writes 1 USD = 7.245 CNY; read as "7,245?" it failed
    let web = RateWeb::new();
    for (f, t) in [
        ("USD", "CNY"),
        ("USD", "JOD"),
        ("USD", "BHD"),
        ("SAR", "CNY"),
    ] {
        let (rates, route, _) = money_turn::fetch(&web, f, t).unwrap();
        let c = money_turn::card(
            &superapp_tools::money::plain_number("1000").unwrap(),
            "1000",
            f,
            t,
            &rates,
            route,
            "",
        )
        .unwrap();
        let want = round_half_away(1000 * cross(f, t), 1_000_000, places(t));
        assert_eq!(c.value, want, "{f}->{t}");
    }
    assert_eq!(
        superapp_tools::money::parse_decimal("0.709").map(|x| x.n.to_string()),
        Ok("709".to_string()),
        "0.709 has one reading"
    );
}

#[test]
fn plain_numbers_for_buttons() {
    let p =
        |s: &str, k: u32| money_turn::plain(&superapp_tools::money::plain_number(s).unwrap(), k);
    assert_eq!(
        (
            p("1500", 2),
            p("1.5", 2),
            p("1.25", 3),
            p("0.5", 0),
            p("5000", 0)
        ),
        (
            "1500".into(),
            "1.5".into(),
            "1.25".into(),
            "0.5".into(),
            "5000".into()
        )
    );
}

// ---------- the generator ----------

const FROM_WORDS: &[(&str, &[&str])] = &[
    ("USD", &["دولار", "dollars", "USD", "$"]),
    ("EUR", &["يورو", "euro", "EUR"]),
    ("SAR", &["ريال سعودي", "SAR", "saudi riyal"]),
    ("AED", &["درهم", "AED", "dirham"]),
    ("GBP", &["استرليني", "GBP"]),
    ("KWD", &["دينار كويتي", "KWD", "kuwaiti dinar"]),
    ("JOD", &["دينار اردني", "JOD"]),
    ("BHD", &["دينار بحريني", "BHD"]),
    ("JPY", &["ين", "yen", "JPY"]),
    ("TRY", &["ليرة تركية", "TL"]),
    ("CNY", &["يوان", "yuan", "CNY"]),
    ("EGP", &["جنيه", "EGP", "pounds"]),
];

fn east(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_digit() {
                char::from_u32('٠' as u32 + (c as u32 - '0' as u32)).unwrap()
            } else if c == ',' {
                '٬'
            } else {
                c
            }
        })
        .collect()
}

/// One written amount: (as written, the words after it, its value in thousandths, a style name).
fn amount(r: &mut R, hard: bool) -> (String, String, i128, &'static str) {
    let (w, after, milli, style) = match r.below(6) {
        0 => {
            let v = 1 + r.below(999) as i128;
            (v.to_string(), String::new(), v * 1000, "plain")
        }
        1 => {
            let v = 1000 + r.below(98_000) as i128;
            (
                format!("{},{:03}", v / 1000, v % 1000),
                String::new(),
                v * 1000,
                "grouped",
            )
        }
        2 => {
            let (i, f) = (r.below(500) as i128, 1 + r.below(99) as i128);
            (
                format!("{i}.{f:02}"),
                String::new(),
                i * 1000 + f * 10,
                "decimal",
            )
        }
        3 => {
            let v = 1 + r.below(20) as i128;
            (
                v.to_string(),
                r.pick(&[" آلاف", " الف", "k", " thousand"]).to_string(),
                v * 1_000_000,
                "multiplier",
            )
        }
        4 => {
            let v = 1 + r.below(9) as i128;
            (
                format!("{v}.500"),
                String::new(),
                v * 1_000_000 + 500_000,
                "european",
            )
        } // means v,500 (Ali's 1.500 case)
        _ => {
            let v = 100 + r.below(9000) as i128;
            (v.to_string(), String::new(), v * 1000, "big")
        }
    };
    if hard && r.chance(40) {
        return (east(&w), after, milli, style);
    }
    (w, after, milli, style)
}

fn round_half_away(num: i128, den: i128, places: u32) -> String {
    let ten = 10i128.pow(places);
    let q = (num * ten * 2 + den) / (den * 2);
    let s = q.to_string();
    let s = if s.len() <= places as usize {
        format!("{}{s}", "0".repeat(places as usize + 1 - s.len()))
    } else {
        s
    };
    let (i, f) = s.split_at(s.len() - places as usize);
    let mut g = String::new();
    for (k, c) in i.chars().enumerate() {
        if k > 0 && (i.len() - k) % 3 == 0 {
            g.push(',');
        }
        g.push(c);
    }
    if places == 0 {
        g
    } else {
        format!("{g}.{f}")
    }
}
fn places(c: &str) -> u32 {
    superapp_tools::money::currency(c).unwrap().places
}

fn check(s: u64, hard: bool) -> Result<String, String> {
    let mut r = seed(s);
    let (fi, ti) = {
        let a = r.below(FROM_WORDS.len());
        let mut b = r.below(FROM_WORDS.len());
        if b == a {
            b = (b + 1) % FROM_WORDS.len();
        }
        (a, b)
    };
    let (from, to) = (FROM_WORDS[fi].0, FROM_WORDS[ti].0);
    let (fw, tw) = (r.pick(FROM_WORDS[fi].1), r.pick(FROM_WORDS[ti].1));
    let (w, after, milli, style) = amount(&mut r, hard);
    let t = r.below(5);
    let mut text = match t {
        0 => format!("{w}{after} {fw} يعني كام {tw}؟"),
        1 => format!("convert {w}{after} {fw} to {tw}"),
        2 => format!("حول {w}{after} {fw} ل{tw}"),
        3 => format!("القطعة بـ {w}{after} {fw}، تبقى كام {tw}؟"),
        _ => format!("how much is {w}{after} {fw} in {tw}"),
    };
    if hard && r.chance(50) {
        text = text.replace(' ', r.pick(&["  ", " \u{200F}", "\u{00A0}"]));
    }
    // the model: right, unsure, a wrong number, a made-up amount, or no reading
    let kind = r.pick(&["right", "right", "unsure", "wrong", "made_up", "none"]);
    let true_plain = {
        let (i, f) = (milli / 1000, milli % 1000);
        if f == 0 {
            i.to_string()
        } else {
            format!("{i}.{:03}", f).trim_end_matches('0').to_string()
        }
    };
    let m = match kind {
        "right" => Some(mr(&w, &true_plain, true)),
        "unsure" => Some(mr(&w, &true_plain, false)),
        "wrong" => Some(mr(&w, &format!("{}", milli / 1000 * 10 + 7), true)),
        // a number Ali never wrote (no amount style makes 4321.9; 777 collided with a real 777: fixed openly)
        "made_up" => Some(mr("4321.9", "4321.9", true)),
        _ => None,
    };
    let got = money_turn::read(&text, "", m.as_ref(), Some(from), Some(to), None);
    let shape = format!("{t}|{style}|{kind}|{fw}>{tw}|{}|{hard}", w.chars().count());
    // the web: some rate pages down, or offline
    let mut web = RateWeb::new();
    for c in [from, to, "USD"] {
        if r.chance(25) {
            web.down.insert(c.to_string());
        }
    }
    web.offline = r.chance(5);
    let shape = format!(
        "{shape}|{}{}{}{}",
        web.down.contains(from) as u8,
        web.down.contains(to) as u8,
        web.down.contains("USD") as u8,
        web.offline as u8
    );
    let want_route = if web.offline {
        None
    } else if !web.down.contains(from) {
        Some("direct")
    } else if !web.down.contains(to) {
        Some("opposite")
    } else if from != "USD" && to != "USD" && !web.down.contains("USD") {
        Some("via_usd")
    } else {
        None
    };
    match got {
        None => {
            if matches!(kind, "right") && !hard {
                return Err(format!(
                    "seed {s}: a right, sure reading was dropped: {text}"
                ));
            }
            Ok(format!("{shape}|none"))
        }
        Some(Reading::Ask(a)) => {
            if kind == "right" {
                return Err(format!(
                    "seed {s}: asked although the model was right and sure: {text} {a:?}"
                ));
            }
            if a.choices.is_empty() {
                return Err(format!("seed {s}: a question with no buttons"));
            }
            if a.choices.iter().any(|c| c.fix.amount == "4321.9") {
                return Err(format!("seed {s}: a made-up amount offered: {text} {a:?}"));
            }
            if kind == "unsure" && a.choices[0].fix.amount != true_plain {
                return Err(format!("seed {s}: the model's reading is not first: {a:?}"));
            }
            if a.why == "amount"
                && !a.choices.iter().any(|c| c.fix.amount == true_plain)
                && kind != "made_up"
            {
                return Err(format!(
                    "seed {s}: the real amount is not a choice: {text} {a:?}"
                ));
            }
            Ok(format!("{shape}|ask_{}", a.why))
        }
        Some(Reading::Sure {
            amount,
            from: f,
            to: tt,
            by,
            ..
        }) => {
            if kind == "unsure" {
                return Err(format!(
                    "seed {s}: did the maths although the model was unsure"
                ));
            }
            let got_plain = money_turn::plain(&amount, 3);
            if by == "model" && (kind != "right" || got_plain != true_plain) {
                return Err(format!(
                    "seed {s}: model reading kept wrongly: {got_plain} for {text}"
                ));
            }
            if got_plain == "4321.9" {
                return Err(format!("seed {s}: made-up amount used"));
            }
            // code's own reading must be one way to read Ali's words
            let readings: Vec<String> = superapp_tools::money::readings(&w, &after)
                .iter()
                .map(|x| money_turn::plain(x, 3))
                .collect();
            if !readings.contains(&got_plain) {
                return Err(format!(
                    "seed {s}: {got_plain} is not a reading of {w}{after}: {readings:?}"
                ));
            }
            // the maths, checked against the reference in whole numbers
            let fetched = money_turn::fetch(&web, &f, &tt);
            if fetched.as_ref().map(|x| x.1) != want_route {
                return Err(format!(
                    "seed {s}: route {:?} want {want_route:?} (down {:?})",
                    fetched.as_ref().map(|x| x.1),
                    web.down
                ));
            }
            let mut out = format!("{shape}|{}|{}", by, want_route.unwrap_or("none"));
            if let Some((rates, route, upd)) = fetched {
                let c = money_turn::card(&amount, &w, &f, &tt, &rates, route, &upd)
                    .map_err(|e| format!("seed {s}: {e:?}"))?;
                let am: i128 = {
                    let p = superapp_tools::money::plain_number(&got_plain).unwrap();
                    p.n.to_string().parse::<i128>().unwrap() * 1000
                        / p.d.to_string().parse::<i128>().unwrap()
                };
                // value = am/1000 × rate (millionths): direct ×c(f,t); opposite ÷c(t,f); via ÷c(USD,f) ×c(USD,t)
                let (num, den) = match route {
                    "direct" => (am * cross(&f, &tt), 1000 * 1_000_000),
                    "opposite" => (am * 1_000_000, 1000 * cross(&tt, &f)),
                    _ => (am * cross("USD", &tt), 1000 * cross("USD", &f)),
                };
                let want = round_half_away(num, den, places(&tt));
                if c.value != want {
                    return Err(format!(
                        "seed {s}: {} {f} → {} {tt}, want {want} ({route})",
                        c.amount, c.value
                    ));
                }
                if route == "via_usd" && c.hops.len() != 2 {
                    return Err(format!("seed {s}: via USD without its two steps"));
                }
                out.push_str(&format!("|p{}", places(&tt)));
            }
            // privacy: only rate pages of the two codes (or USD) were asked for
            for u in web.sent() {
                let base = u
                    .strip_prefix("https://open.er-api.com/v6/latest/")
                    .ok_or(format!("seed {s}: sent {u}"))?;
                if ![f.as_str(), tt.as_str(), "USD"].contains(&base) {
                    return Err(format!("seed {s}: asked for {base}"));
                }
            }
            Ok(out)
        }
    }
}

fn run(from: u64, n: u64, hard: bool) -> (Vec<String>, f64, HashMap<String, usize>) {
    let mut bad = vec![];
    let mut shapes = HashSet::new();
    let mut ends: HashMap<String, usize> = HashMap::new();
    for s in from..from + n {
        match check(s, hard) {
            Ok(sh) => {
                *ends
                    .entry(sh.split('|').nth(7).unwrap_or("").to_string())
                    .or_default() += 1;
                shapes.insert(sh);
            }
            Err(e) => bad.push(e),
        }
    }
    bad.truncate(5);
    (bad, shapes.len() as f64 / n as f64, ends)
}

#[test]
fn money_2500() {
    let (b, _, _) = run(313, 2_500, false);
    assert_eq!(b, Vec::<String>::new());
    let (b, _, _) = run(9_313, 2_500, true);
    assert_eq!(b, Vec::<String>::new());
}

#[test]
#[ignore = "full 10k + HARD + held-out: run with --ignored"]
fn money_10k_hard_held_out() {
    for (name, from, hard) in [
        ("normal", 1, false),
        ("hard", 1, true),
        ("held-out", 7_700_001, false),
        ("held-out hard", 8_800_001, true),
    ] {
        let (b, v, ends) = run(from, 10_000, hard);
        println!("{name}: shapes {:.0} %, ends {ends:?}", v * 100.0);
        assert_eq!(b, Vec::<String>::new(), "{name}");
        assert!(
            v >= 0.6 || name.contains("held"),
            "{name}: shape variety {v:.2}"
        );
    }
}

// ---------- the whole turn (Ali's "Change" button: no model needed) ----------

struct NoDownloads;
impl superapp_engine::download::Fetch for NoDownloads {
    fn open(&self, _: &str, _: u64) -> Result<superapp_engine::download::Opened, String> {
        Err("no downloads in this test".into())
    }
}

#[test]
fn a_money_button_turn_end_to_end() {
    use std::sync::Arc;
    use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
    use superapp_desktop_lib::chats::ChatStore;
    use superapp_desktop_lib::web_turn::{SettingsStore, WebDesk};
    let dir = std::env::temp_dir().join(format!("money_turn_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let host = superapp_desktop_lib::host::EngineHost::new(None, vec![], 1024); // no engine: the button needs none
    let desk = superapp_desktop_lib::models::ModelsDesk::new(
        vec![],
        dir.clone(),
        dir.clone(),
        Arc::new(NoDownloads),
    );
    let cache = Arc::new(superapp_engine::webcache::Cache::open(dir.join("saved")));
    let mk = |web: Arc<RateWeb>, cache: Option<Arc<superapp_engine::webcache::Cache>>| {
        let st = SettingsStore::open(dir.join("internet.json"));
        ChatDesk::with_store(ChatStore::new(dir.join("chats"))).with_web(WebDesk {
            settings: st,
            web,
            names: vec![],
            cache,
        })
    };
    let fix = MoneyFix {
        amount: "1500".into(),
        from: "EUR".into(),
        to: "EGP".into(),
    };
    // 1) online: the rate, ✓✓ from a second site, code's result, saved in the chat
    let mut w = RateWeb::new();
    w.second = Some(cross("EUR", "EGP"));
    let web = Arc::new(w);
    let chat = mk(web.clone(), Some(cache.clone()));
    chat.set_money_fix(Some(fix.clone()));
    let mut evs = vec![];
    chat.send(
        &host,
        &desk,
        "قطعة الغيار بـ 1.500 يورو، يعني كام جنيه؟",
        false,
        None,
        &mut |e| evs.push(e),
    );
    let card = evs
        .iter()
        .find_map(|e| {
            if let ChatEvent::Money { card } = e {
                Some(card.clone())
            } else {
                None
            }
        })
        .expect("a money card");
    assert_eq!(
        (
            card.value.as_str(),
            card.by.as_str(),
            card.second.as_deref(),
            card.old
        ),
        ("78,967.93", "ali", Some("xe.com"), false)
    );
    assert!(
        matches!(evs.last(), Some(ChatEvent::Done { model, .. }) if model == "money"),
        "{evs:?}"
    );
    let saved = chat.open(&chat.current_id().unwrap()).unwrap();
    assert_eq!(
        saved.turns[0].money.as_ref().map(|c| c.value.as_str()),
        Some("78,967.93"),
        "the card is saved with the chat"
    );
    assert!(
        chat.history()[1].content.contains("78,967.93 EGP"),
        "the result is in the model's memory for follow-ups"
    );
    // 2) offline with a saved copy, Search again pressed: the saved rate, marked "may be old"
    let mut w = RateWeb::new();
    w.offline = true;
    let chat = mk(Arc::new(w), Some(cache.clone()));
    chat.search_again();
    chat.set_money_fix(Some(fix.clone()));
    let mut evs = vec![];
    chat.send(&host, &desk, "x", false, None, &mut |e| evs.push(e));
    let card = evs
        .iter()
        .find_map(|e| {
            if let ChatEvent::Money { card } = e {
                Some(card.clone())
            } else {
                None
            }
        })
        .expect("the saved rate");
    assert!(card.old && card.second.is_none(), "{card:?}");
    // 3) offline and nothing saved: says so, never a made-up rate
    let mut w = RateWeb::new();
    w.offline = true;
    let chat = mk(Arc::new(w), None);
    chat.set_money_fix(Some(fix));
    let mut evs = vec![];
    chat.send(&host, &desk, "1500 euro to EGP", false, None, &mut |e| {
        evs.push(e)
    });
    assert!(
        evs.iter().any(|e| matches!(e, ChatEvent::WebFailed { .. }))
            && !evs.iter().any(|e| matches!(e, ChatEvent::Money { .. })),
        "{evs:?}"
    );
    assert!(evs
        .iter()
        .any(|e| matches!(e, ChatEvent::Token { text } if text.contains("won't guess"))));
    // 4) the button counts once: the next message is a normal turn again
    let mut evs = vec![];
    chat.send(&host, &desk, "15000 * 1.14", false, None, &mut |e| {
        evs.push(e)
    });
    assert_eq!(
        evs[1],
        ChatEvent::Token {
            text: "17100".into()
        }
    );
    let _ = std::fs::remove_dir_all(dir);
}
