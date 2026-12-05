//! Smart free web search in the chat turn, with a fake web and a scripted model (no test goes online):
//! - `decide` (code alone, engine not ready): 10,000 composed messages × every switch; HARD forms.
//! - `research`: 10,000 random research jobs × random web behaviour (blocked, offline, empty, broken
//!   pages) × a random model (enough / more lines / private lines / garbage): nothing private is ever
//!   sent, rounds never pass the limit, sources are numbered the same everywhere, every opened page's
//!   text is kept for the number check. Held-out + 2,500 sample.
//! - Exact cases: known sources first (weather, rates), DuckDuckGo blocked → Wikipedia, pages read
//!   side by side, Stop, deep research reads more.
//! - The chat: the card shows at once when the engine isn't ready; event shapes the screen reads.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use superapp_desktop_lib::chat::{messages, record, ChatDesk, ChatEvent};
use superapp_desktop_lib::chats::{ChatStore, CheckedNum, SavedChat, SavedTurn};
use superapp_desktop_lib::host::EngineHost;
use superapp_desktop_lib::models::ModelsDesk;
use superapp_desktop_lib::web_turn::{
    decide, meaning_fits, research, words_of, Found, Job, SettingsStore, Source, Step, WebChoice,
    WebDesk, WebSettings,
};
use superapp_engine::download::{Fetch, Opened};
use superapp_engine::freesearch::{self, Got, Web};
use superapp_engine::research::{Depth, Route};
use superapp_engine::stream::Msg;
use superapp_engine::websearch::SearchError;

struct NoDownloads;
impl Fetch for NoDownloads {
    fn open(&self, _: &str, _: u64) -> Result<Opened, String> {
        Err("no downloads in this test".into())
    }
}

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

// ---------- a fake web that behaves like the real sites ----------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mood {
    Fine,
    Blocked,
    Offline,
    Empty,
}

struct FakeWeb {
    mood: Mood,
    page_ms: u64,
    sent: Mutex<Vec<String>>,
    broken_pages: bool,
}
impl FakeWeb {
    fn new(mood: Mood) -> Self {
        Self {
            mood,
            page_ms: 0,
            sent: Mutex::new(vec![]),
            broken_pages: false,
        }
    }
    fn sent(&self) -> Vec<String> {
        self.sent.lock().unwrap().clone()
    }
}
/// Yahoo's page for the same line: 4 results, the first 3 the same pages as DuckDuckGo's (so they merge).
fn yahoo_page(q: &str) -> String {
    let h = q.chars().map(|c| c as u32).sum::<u32>() % 5;
    (0..4).map(|i| { let target = if i < 3 { format!("https://bank{}.example/rates", (h as usize + i) % 9) } else { format!("https://news{h}.example/usd") };
        format!("<div class=\"dd algo algo-sr relsrch\"><h3 class=\"title\"><a href=\"https://r.search.yahoo.com/_ylt=x/RV=2/RU={}/RK=2/RS=y-\">Bank {i} rates</a></h3><div class=\"compText\"><p>USD buy 48.{i}0 sell 48.{i}5 today</p></div></div>", superapp_engine::websearch::encode(&target)) }).collect()
}

fn ddg_page(q: &str) -> String {
    // 6 results per line; the host comes from the words so different lines find partly different pages
    let h = q.chars().map(|c| c as u32).sum::<u32>() % 5;
    (0..6).map(|i| format!("<div class=\"result results_links web-result \"><h2><a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg={}\">Bank {i} rates</a></h2><a class=\"result__snippet\">USD buy 48.{i}0 sell 48.{i}5</a></div>",
        superapp_engine::websearch::encode(&format!("https://bank{}.example/rates", (h as usize + i) % 9)))).collect()
}
impl Web for FakeWeb {
    fn get(&self, url: &str) -> Result<Got, String> {
        self.sent.lock().unwrap().push(url.to_string());
        let ok = |b: String| {
            Ok(Got {
                status: 200,
                content_type: "text/html".into(),
                body: b,
            })
        };
        if self.mood == Mood::Offline {
            return Err("dns".into());
        }
        if url.starts_with("https://html.duckduckgo.com") {
            return match self.mood {
                Mood::Blocked => {
                    ok("<div class=\"anomaly-modal\">bots use DuckDuckGo too</div>".into())
                }
                Mood::Empty => ok("<p>No results.</p>".into()),
                _ => {
                    let q = url.split("q=").nth(1).unwrap().split('&').next().unwrap();
                    ok(ddg_page(&freesearch::percent_decode(q)))
                }
            };
        }
        if url.starts_with("https://search.yahoo.com") {
            return match self.mood {
                Mood::Blocked => Ok(Got {
                    status: 999,
                    content_type: String::new(),
                    body: String::new(),
                }),
                Mood::Empty => ok("<html></html>".into()),
                _ => {
                    let q = url.split("p=").nth(1).unwrap().split('&').next().unwrap();
                    ok(yahoo_page(&freesearch::percent_decode(q)))
                }
            };
        }
        if url.starts_with("https://www.mojeek.com") {
            return if self.mood == Mood::Blocked {
                Ok(Got {
                    status: 403,
                    content_type: String::new(),
                    body: String::new(),
                })
            } else {
                ok("<ul class=\"results-standard\"></ul>".into())
            };
        }
        if url.contains("wikipedia.org/w/api.php") {
            return ok(if self.mood == Mood::Empty {
                r#"{"query":{"search":[]}}"#.into()
            } else {
                r#"{"query":{"search":[{"title":"Egyptian pound","snippet":"currency of Egypt"}]}}"#
                    .into()
            });
        }
        if url.starts_with("https://geocoding-api.open-meteo.com") {
            return ok(r#"{"results":[{"name":"Cairo","latitude":30.06,"longitude":31.25,"country":"Egypt"}]}"#.into());
        }
        if url.starts_with("https://api.open-meteo.com") {
            return ok(r#"{"current":{"time":"2026-12-04T10:45","temperature_2m":21.4,"relative_humidity_2m":55,"wind_speed_10m":12.2,"weather_code":1},"daily":{"time":["2026-12-04","2026-12-05"],"weather_code":[61,0],"temperature_2m_max":[23.1,24.0],"temperature_2m_min":[13.0,12.5],"precipitation_probability_max":[40,5]}}"#.into());
        }
        if url.starts_with("https://open.er-api.com") {
            return ok(r#"{"result":"success","base_code":"USD","time_last_update_utc":"Fri, 04 Dec 2026 00:02:31 +0000","rates":{"USD":1,"EGP":48.5021}}"#.into());
        }
        std::thread::sleep(Duration::from_millis(self.page_ms));
        if self.broken_pages && url.contains("bank3") {
            return Ok(Got {
                status: 500,
                content_type: String::new(),
                body: String::new(),
            });
        }
        ok(format!("<html><script>var x=1</script><p>Page {url}: US Dollar buy 48.50 sell 48.60.</p><p>Updated today.</p></html>"))
    }
}

fn job(text: &str, queries: &[&str], route: Route, deep: bool) -> Job {
    Job {
        text: text.into(),
        understood: "u".into(),
        route,
        queries: queries.iter().map(|s| s.to_string()).collect(),
        place: Some("Cairo".into()),
        from: Some("USD".into()),
        to: Some("EGP".into()),
        depth: if deep { Depth::Deep } else { Depth::Balanced },
        names: vec![],
        arabic: false,
        rounds: if deep { 5 } else { 3 },
        meaning_off: "",
        today: Some((2026, 12, 5)),
    }
}
type Out = (
    Option<Result<Found, SearchError>>,
    Vec<(String, String)>,
    usize,
);
fn run(web: &dyn Web, j: &Job, answers: &[&str]) -> Out {
    let mut steps = vec![];
    let mut asked = 0;
    let mut ask = |_: Vec<Msg>, _: u32| {
        asked += 1;
        answers.get(asked - 1).map(|s| s.to_string())
    };
    let r = research(
        web,
        j,
        "2026-12-04 10:42",
        &AtomicBool::new(false),
        &mut ask,
        &mut |k: &str, d: &str| steps.push((k.to_string(), d.to_string())),
        None,
    );
    (r, steps, asked)
}

#[test]
fn one_round_when_the_model_says_enough() {
    let web = FakeWeb::new(Mood::Fine);
    let (r, steps, asked) = run(
        &web,
        &job(
            "dollar rate today",
            &["dollar rate egypt today", "سعر الدولار اليوم"],
            Route::Search,
            false,
        ),
        &[r#"{"enough": true}"#],
    );
    let f = r.unwrap().unwrap();
    assert_eq!(
        asked, 0,
        "4 pages read: code calls it enough, no extra model call"
    );
    assert_eq!(f.rounds, 1);
    assert_eq!(
        f.asked,
        vec![
            "dollar rate egypt today".to_string(),
            "سعر الدولار اليوم".into()
        ]
    );
    assert_eq!(
        f.sources.iter().filter(|s| s.opened).count(),
        4,
        "4 pages read in a normal round"
    );
    assert!(
        steps.iter().filter(|(k, _)| k == "search").count() == 2
            && steps.iter().filter(|(k, _)| k == "read").count() == 4,
        "{steps:?}"
    );
    assert!(f.note.contains("[1] Bank 0 rates") && f.note.contains("fetched 2026-12-04 10:42"));
    for (i, s) in f.sources.iter().enumerate() {
        let t = &f.texts.iter().find(|(n, _)| *n == i + 1).unwrap().1;
        assert_eq!(
            t.contains("Page https://"),
            s.opened,
            "source {} text matches whether it was opened",
            i + 1
        );
    }
}

#[test]
fn more_rounds_up_to_the_limit_and_private_lines_are_cut() {
    let web = FakeWeb::new(Mood::Fine);
    let mut j = job(
        "price for Hassan Allam 01012345678 crane",
        &["crane rent price"],
        Route::Search,
        false,
    );
    j.names = vec!["Hassan Allam".into()];
    let more = r#"{"enough": false, "more": ["crane rent Hassan Allam 01012345678"]}"#;
    j.depth = Depth::Deep; // balanced may stop once 4 sites are read; deep research keeps asking the model
    j.rounds = 3;
    let (r, steps, asked) = run(
        &web,
        &j,
        &[
            more,
            r#"{"enough": false, "more": ["LTM 1100 rent 2026"]}"#,
            more,
            more,
        ],
    );
    let f = r.unwrap().unwrap();
    assert_eq!(f.rounds, 3, "never more than 3 rounds");
    assert_eq!(asked, 2, "no 'enough?' after the last round");
    assert!(
        steps
            .iter()
            .any(|(k, d)| k == "cleaned" && d.contains("name") && d.contains("phone")),
        "{steps:?}"
    );
    for u in web.sent() {
        assert!(
            !u.contains("Hassan") && !u.contains("01012345678") && !u.contains("Allam"),
            "private sent: {u}"
        );
    }
    assert!(
        f.asked.contains(&"crane rent".to_string())
            && f.asked.contains(&"LTM 1100 rent 2026".to_string()),
        "{:?}",
        f.asked
    );
    // deep research: up to 5 rounds and 8 pages a round
    let web = FakeWeb::new(Mood::Fine);
    let lines = [
        r#"{"enough":false,"more":["a b 1"]}"#,
        r#"{"enough":false,"more":["a b 2"]}"#,
        r#"{"enough":false,"more":["a b 3"]}"#,
        r#"{"enough":false,"more":["a b 4"]}"#,
        r#"{"enough":false,"more":["a b 5"]}"#,
    ];
    let (r, _, _) = run(
        &web,
        &job(
            "deep research crane prices",
            &["crane prices egypt"],
            Route::Search,
            true,
        ),
        &lines,
    );
    let f = r.unwrap().unwrap();
    assert_eq!(f.rounds, 5);
    assert!(f.sources.iter().filter(|s| s.opened).count() > 4);
}

#[test]
fn normal_questions_ask_the_model_only_when_pages_failed() {
    let web = FakeWeb {
        broken_pages: true,
        ..FakeWeb::new(Mood::Fine)
    };
    // every page broken except the summaries: fewer than 2 pages read → the model is asked
    struct AllBroken(FakeWeb);
    impl Web for AllBroken {
        fn get(&self, url: &str) -> Result<Got, String> {
            if url.contains("bank") {
                self.0.sent.lock().unwrap().push(url.into());
                return Ok(Got {
                    status: 500,
                    content_type: String::new(),
                    body: String::new(),
                });
            }
            self.0.get(url)
        }
    }
    let w = AllBroken(web);
    let mut asked = 0;
    let mut ask = |_: Vec<Msg>, _: u32| {
        asked += 1;
        Some(r#"{"enough": false, "more": ["usd egp cbe"]}"#.to_string())
    };
    let f = research(
        &w,
        &job("x", &["dollar rate"], Route::Search, false),
        "",
        &AtomicBool::new(false),
        &mut ask,
        &mut |_: &str, _: &str| {},
        None,
    )
    .unwrap()
    .unwrap();
    assert!(
        asked >= 1 && f.rounds >= 2,
        "pages failed: the model was asked and searched again ({asked}, {})",
        f.rounds
    );
}

#[test]
fn known_sources_first() {
    let web = FakeWeb::new(Mood::Fine);
    let (r, steps, asked) = run(
        &web,
        &job(
            "الجو بكره في القاهرة",
            &["طقس القاهرة"],
            Route::Weather,
            false,
        ),
        &[],
    );
    let f = r.unwrap().unwrap();
    assert_eq!(
        steps,
        vec![("known".to_string(), "open-meteo.com".to_string())]
    );
    assert_eq!(asked, 0);
    assert!(
        !web.sent().iter().any(|u| u.contains("duckduckgo")),
        "weather needs no search"
    );
    assert!(
        f.sources[0].title.contains("Open-Meteo")
            && f.texts[0].1.contains("now 21.4 °C")
            && f.texts[0].1.contains("chance of rain 40 %")
    );
    let web = FakeWeb::new(Mood::Fine);
    let (r, _, _) = run(
        &web,
        &job(
            "dollar rate",
            &["سعر الدولار البنك الأهلي"],
            Route::Rate,
            false,
        ),
        &[r#"{"enough":true}"#],
    );
    let f = r.unwrap().unwrap();
    assert!(
        f.texts[0].1.contains("1 USD = 48.5021 EGP"),
        "the known rate is source [1]"
    );
    assert!(f.sources.len() > 1, "rates also look at the banks");
}

#[test]
fn blocked_offline_empty_and_stop() {
    let web = FakeWeb::new(Mood::Blocked);
    let (r, steps, _) = run(
        &web,
        &job("pound", &["egyptian pound"], Route::Search, false),
        &[r#"{"enough":true}"#],
    );
    assert_eq!(
        r.unwrap().unwrap().sources[0].title,
        "Egyptian pound — Wikipedia"
    );
    assert!(steps.contains(&("blocked".to_string(), "duckduckgo.com".to_string())));
    let web = FakeWeb::new(Mood::Offline);
    let (r, _, _) = run(
        &web,
        &job("pound", &["egyptian pound"], Route::Search, false),
        &[],
    );
    assert!(matches!(r, Some(Err(SearchError::Offline(_)))));
    let web = FakeWeb::new(Mood::Empty);
    let (r, _, _) = run(
        &web,
        &job("pound", &["egyptian pound"], Route::Search, false),
        &[],
    );
    assert!(
        matches!(r, Some(Err(_))),
        "nothing at all found: said plainly"
    );
    let web = FakeWeb::new(Mood::Fine);
    let mut ask = |_: Vec<Msg>, _: u32| None;
    assert!(
        research(
            &web,
            &job("x", &["x y"], Route::Search, false),
            "",
            &AtomicBool::new(true),
            &mut ask,
            &mut |_: &str, _: &str| {},
            None
        )
        .is_none(),
        "Stop"
    );
}

#[test]
fn pages_are_read_side_by_side() {
    let web = FakeWeb {
        page_ms: 300,
        ..FakeWeb::new(Mood::Fine)
    };
    let t = Instant::now();
    let (r, _, _) = run(
        &web,
        &job("x", &["dollar rate"], Route::Search, false),
        &[r#"{"enough":true}"#],
    );
    assert!(
        t.elapsed() < Duration::from_millis(900),
        "4 pages × 300 ms must run together: {:?}",
        t.elapsed()
    );
    assert_eq!(
        r.unwrap()
            .unwrap()
            .sources
            .iter()
            .filter(|s| s.opened)
            .count(),
        4
    );
}

// ---------- 10,000 random research jobs ----------

const PHONES: &[&str] = &[
    "01012345678",
    "٠١٠١٢٣٤٥٦٧٨",
    "010 1234 5678",
    "+201012345678",
];

fn check_research(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let mood = [
        Mood::Fine,
        Mood::Fine,
        Mood::Fine,
        Mood::Blocked,
        Mood::Offline,
        Mood::Empty,
    ][r.below(6)];
    let web = FakeWeb {
        broken_pages: r.chance(30),
        ..FakeWeb::new(mood)
    };
    let phone = r.pick(PHONES);
    let name = r.pick(&["Hassan Allam", "شركة النيل", "Orascom"]);
    let private = r.chance(50);
    let text = if private {
        format!(
            "{} {name} {phone}",
            r.pick(&["سعر ايجار ونش ل", "crane rent for", "عايز اسعار"])
        )
    } else {
        r.pick(&[
            "dollar rate today",
            "سعر الدولار النهارده",
            "latest LTM 1100",
        ])
        .to_string()
    };
    let route = [Route::Search, Route::Search, Route::Weather, Route::Rate][r.below(4)];
    let deep = r.chance(20);
    let qs: Vec<String> = (0..1 + r.below(3))
        .map(|i| {
            format!(
                "{} {i}",
                r.pick(&["crane rent egypt", "سعر الونش", "usd egp"])
            )
        })
        .collect();
    let mut j = job(&text, &[], route, deep);
    j.queries = qs;
    j.names = if private { vec![name.into()] } else { vec![] };
    if r.chance(20) {
        j.place = None;
    }
    let replies: Vec<String> = (0..6)
        .map(|i| match r.below(5) {
            0 => r#"{"enough": true}"#.to_string(),
            1 => format!(
                r#"{{"enough": false, "more": ["{} {name} {phone}"]}}"#,
                r.pick(&["crane price", "سعر"])
            ),
            2 => format!(r#"{{"enough": false, "more": ["more {i} {s}", "other {i}"]}}"#),
            3 => "I think it's enough".to_string(),
            _ => format!(r#"```json {{"enough": false, "more": ["{phone}"]}} ```"#),
        })
        .collect();
    let refs: Vec<&str> = replies.iter().map(|x| x.as_str()).collect();
    let (res, steps, asked) = run(&web, &j, &refs);
    let only_digits = |t: &str| {
        superapp_engine::jobs::clean(t)
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
    }; // Eastern digits too
    let digits = only_digits(phone);
    for u in web.sent() {
        let dec = freesearch::percent_decode(&u);
        let ud = only_digits(&dec);
        if ud.contains(&digits[digits.len() - 8..]) {
            return Err(format!("seed {s}: phone sent in {dec}"));
        }
        if private && dec.to_lowercase().contains(&name.to_lowercase()) {
            return Err(format!("seed {s}: name sent in {dec}"));
        }
    }
    let rounds_seen = 1 + steps.iter().filter(|(k, _)| k == "round").count();
    if rounds_seen > j.rounds {
        return Err(format!("seed {s}: {rounds_seen} rounds"));
    }
    if asked > j.rounds {
        return Err(format!("seed {s}: asked the model {asked} times"));
    }
    match res {
        None => return Err(format!("seed {s}: stopped without Stop")),
        Some(Err(e)) => {
            let known = route == Route::Rate || route == Route::Weather && j.place.is_some();
            if mood == Mood::Fine || known && mood != Mood::Offline {
                return Err(format!(
                    "seed {s}: failed {e:?} though something was there ({route:?}, {mood:?})"
                ));
            }
        }
        Some(Ok(f)) => {
            let max = if deep { 24 } else { 12 };
            if f.sources.len() > max || f.sources.is_empty() {
                return Err(format!("seed {s}: {} sources", f.sources.len()));
            }
            if f.texts.len() != f.sources.len()
                || f.texts.iter().enumerate().any(|(i, (n, _))| *n != i + 1)
            {
                return Err(format!("seed {s}: numbering"));
            }
            for (i, src) in f.sources.iter().enumerate() {
                if !f
                    .note
                    .contains(&format!("[{}] {} — {}", i + 1, src.title, src.url))
                {
                    return Err(format!("seed {s}: note misses source {}", i + 1));
                }
                if src.opened && f.texts[i].1.len() <= src.title.len() + 1 {
                    return Err(format!("seed {s}: opened page {} has no text", i + 1));
                }
            }
            let mut urls: Vec<&String> = f.sources.iter().map(|s| &s.url).collect();
            urls.sort();
            urls.dedup();
            if urls.len() != f.sources.len() {
                return Err(format!("seed {s}: a source twice"));
            }
        }
    }
    Ok(())
}
fn many(f: fn(u64) -> Result<(), String>, from: u64, n: u64) -> Vec<String> {
    (from..from + n)
        .filter_map(|s| f(s).err())
        .take(5)
        .collect()
}
#[test]
fn research_10k() {
    assert_eq!(many(check_research, 1, 10_000), Vec::<String>::new());
}
#[test]
fn research_held_out() {
    assert_eq!(
        many(check_research, 6_600_001, 10_000),
        Vec::<String>::new()
    );
}
#[test]
fn research_2500() {
    assert_eq!(many(check_research, 77, 2_500), Vec::<String>::new());
}

// ---------- decide (code alone, used before the engine is ready) ----------

const WEB: &[(&str, &str)] = &[
    ("سعر الدولار النهارده كام", "rate"),
    ("what is the euro rate today", "rate"),
    ("الريال السعودي بكام", "rate"),
    ("search the web for Liebherr LTM 1100 load chart", "asked"),
    ("دور على النت على ونش زومليون ٥٠ طن", "asked"),
    ("open https://www.xcmg.com/en please", "link"),
    ("weather in Cairo tomorrow", "weather"),
    ("الجو بكره في اسكندرية", "weather"),
    ("who won the Ahly match yesterday", "results"),
    ("نتيجة ماتش الاهلي امبارح", "results"),
    ("latest version of Power BI", "latest"),
    ("أحدث موديل ونش ليبهير", "latest"),
    ("price of diesel today in Egypt", "price_now"),
    ("سعر السولار النهارده", "price_now"),
];
const LOCAL: &[&str] = &[
    "how does a hydraulic crane work",
    "ازاي الونش الهيدروليك بيشتغل",
    "write an email to the site manager",
    "اشرحلي الدائرة الكهربا",
    "what is a counterweight",
];
const PRIVATE: &[(&str, &str)] = &[
    ("01012345678", "01012345678"),
    ("٠١٠١٢٣٤٥٦٧٨", "٠١٠١٢٣٤٥٦٧٨"),
    ("ali.client@example.com", "ali.client@example.com"),
    ("+20 100 123 4567", "123 4567"),
];

fn hard(r: &mut R, s: &str) -> String {
    match r.below(4) {
        0 => s.replace(' ', "  "),
        1 => format!("\u{200F}{s}\n"),
        2 => format!("  {s}  "),
        _ => s.to_string(),
    }
}

fn check(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let web = r.below(3) != 0;
    let (base, reason) = if web {
        let (t, c) = WEB[r.below(WEB.len())];
        (t.to_string(), c)
    } else {
        (r.pick(LOCAL).to_string(), "")
    };
    let private = r.below(3) == 0;
    let (piece, secret) = PRIVATE[r.below(PRIVATE.len())];
    let raw = if private {
        format!("{base} {} {piece}", r.pick(&["call", "كلم", "for", "عشان"]))
    } else {
        base.clone()
    };
    let text = hard(&mut r, &raw);
    let settings = WebSettings {
        auto: r.below(2) == 0,
    };
    let choice = match r.below(4) {
        0 => Some(WebChoice::NoWeb),
        1 => Some(WebChoice::Search {
            query: "  usd   rate \n today ".into(),
            queries: vec![],
        }),
        _ => None,
    };
    let got = decide(&text, choice.as_ref(), &settings, &[]);
    let want: Step = match &choice {
        Some(WebChoice::NoWeb) => Step::Local,
        Some(WebChoice::Search { .. }) => Step::Search {
            queries: vec!["usd rate today".into()],
            reason: "chosen",
        },
        None if !web => Step::Local,
        None => {
            if private || !settings.auto {
                match &got {
                    Step::Ask {
                        reason: r2,
                        queries,
                        private: kinds,
                        clean,
                    } => {
                        if *r2 != reason {
                            return Err(format!("seed {s}: reason {r2} != {reason} for {text:?}"));
                        }
                        if *queries != vec![words_of(&text)] {
                            return Err(format!("seed {s}: query {queries:?}"));
                        }
                        if private == clean.is_empty() || private == kinds.is_empty() {
                            return Err(format!(
                                "seed {s}: private {private} but {kinds:?} {clean:?} in {text:?}"
                            ));
                        }
                        for c in clean {
                            if c.contains(secret)
                                || c.chars().filter(|c| c.is_ascii_digit()).count() >= 7
                            {
                                return Err(format!("seed {s}: private left in {c:?}"));
                            }
                            if !c.contains(base.split(' ').next().unwrap()) {
                                return Err(format!(
                                    "seed {s}: the question itself was lost: {c:?}"
                                ));
                            }
                        }
                        return Ok(());
                    }
                    other => {
                        return Err(format!(
                            "seed {s}: expected Ask, got {other:?} for {text:?} {settings:?}"
                        ))
                    }
                }
            }
            Step::Search {
                queries: vec![words_of(&text)],
                reason,
            }
        }
    };
    if got != want {
        return Err(format!(
            "seed {s}: {got:?} != {want:?} for {text:?} {settings:?} {choice:?}"
        ));
    }
    Ok(())
}
#[test]
fn decide_10k() {
    assert_eq!(many(check, 1, 10_000), Vec::<String>::new());
}
#[test]
fn decide_held_out() {
    assert_eq!(many(check, 5_500_001, 10_000), Vec::<String>::new());
}
#[test]
fn decide_2500() {
    assert_eq!(many(check, 91, 2_500), Vec::<String>::new());
}

#[test]
fn approved_lines_are_tidied_and_limited() {
    let c = WebChoice::Search {
        query: "old".into(),
        queries: vec![
            "  a   b ".into(),
            "".into(),
            "c\nd".into(),
            "e".into(),
            "f".into(),
            "g".into(),
            "h".into(),
            "i".into(),
        ],
    };
    // U2 (R4): Ali may add questions on the Deep plan card, so up to 6 lines (was 4 before U2)
    assert_eq!(c.lines(), vec!["a b", "c d", "e", "f", "g", "h"]);
    assert_eq!(
        WebChoice::Search {
            query: " x  y ".into(),
            queries: vec![]
        }
        .lines(),
        vec!["x y"],
        "the older one-line form still works"
    );
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_web_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn settings_stay_on_the_laptop_and_old_key_files_still_open() {
    let dir = tmp("settings");
    let file = dir.join("settings").join("internet.json");
    let st = SettingsStore::open(file.clone());
    assert_eq!(st.get(), WebSettings::default(), "the start: Off");
    st.set_auto(true).unwrap();
    assert!(
        SettingsStore::open(file.clone()).view().auto,
        "kept after a restart"
    );
    std::fs::write(&file, r#"{"auto":true,"key":"BSA_old_key_0123456789"}"#).unwrap();
    let old = SettingsStore::open(file.clone());
    assert!(old.get().auto, "an old file with a Brave key still opens");
    old.set_auto(false).unwrap();
    assert!(
        !std::fs::read_to_string(&file).unwrap().contains("BSA_old"),
        "the unused key is left out when saved"
    );
    std::fs::write(&file, "{not json").unwrap();
    assert_eq!(
        SettingsStore::open(file).get(),
        WebSettings::default(),
        "a broken file means the safe start"
    );
    let _ = std::fs::remove_dir_all(dir);
}

fn desk() -> ModelsDesk {
    ModelsDesk::new(
        vec![],
        std::env::temp_dir(),
        std::env::temp_dir(),
        Arc::new(NoDownloads),
    )
}

#[test]
fn chat_card_shows_at_once_when_the_engine_is_not_ready() {
    let dir = tmp("chat");
    let host = EngineHost::new(None, vec![], 1024); // no engine at all
    let desk = desk();
    let web = Arc::new(FakeWeb::new(Mood::Fine));
    let mk = |auto: bool| {
        let st = SettingsStore::open(dir.join(format!("internet_{auto}.json")));
        st.set_auto(auto).unwrap();
        ChatDesk::with_store(ChatStore::new(dir.join("chats"))).with_web(WebDesk {
            settings: st,
            web: web.clone(),
            names: vec!["Hassan Allam".into()],
            cache: None,
        })
    };
    let chat = mk(false);
    let mut evs = vec![];
    chat.send(
        &host,
        &desk,
        "سعر الدولار النهارده كام؟",
        false,
        None,
        &mut |e| evs.push(e),
    );
    assert_eq!(
        evs,
        vec![ChatEvent::WebAsk {
            reason: "rate".into(),
            understood: String::new(),
            queries: vec!["سعر الدولار النهارده كام؟".into()],
            clean: vec![],
            private: vec![]
        }]
    );
    assert!(web.sent().is_empty() && chat.history().is_empty() && chat.list("").is_empty());

    let chat = mk(true);
    let mut evs = vec![];
    chat.send(
        &host,
        &desk,
        "latest Liebherr price for Hassan Allam 01012345678",
        false,
        None,
        &mut |e| evs.push(e),
    );
    let ChatEvent::WebAsk { clean, private, .. } = &evs[0] else {
        panic!("{evs:?}")
    };
    assert!(
        !clean[0].contains("Hassan") && !clean[0].contains("0101") && clean[0].contains("Liebherr"),
        "{clean:?}"
    );
    assert_eq!(private, &vec!["name".to_string(), "phone".to_string()]);

    let mut evs = vec![];
    chat.send(
        &host,
        &desk,
        "what is the euro rate today",
        false,
        None,
        &mut |e| evs.push(e),
    );
    assert!(
        matches!(&evs[0], ChatEvent::Error { code, .. } if code == "engine_not_ready"),
        "{evs:?}"
    );
    assert!(
        web.sent().is_empty(),
        "nothing is searched before the engine can answer"
    );

    let mut evs = vec![];
    chat.send(&host, &desk, "15000 * 1.14", false, None, &mut |e| {
        evs.push(e)
    });
    assert_eq!(
        evs[1],
        ChatEvent::Token {
            text: "17100".into()
        },
        "the calculator still answers first"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_sources_note_reaches_the_model_in_one_system_message() {
    let m = messages(
        Some("2026-12-04"),
        Some("Web research for Ali…\n[1] NBE — https://nbe.com.eg"),
        &[],
        "سعر الدولار",
    );
    assert_eq!(m.len(), 2);
    assert!(
        m[0].content.contains("Today is 2026-12-04")
            && m[0].content.ends_with("[1] NBE — https://nbe.com.eg")
    );
    assert_eq!(m[1].content, "سعر الدولار", "Ali's words exactly as typed");
}

#[test]
fn research_is_kept_in_the_saved_chat() {
    let mut t = SavedTurn {
        user: "usd".into(),
        ..Default::default()
    };
    let src = vec![Source {
        title: "NBE".into(),
        url: "https://nbe.com.eg".into(),
        opened: true,
        ..Default::default()
    }];
    let nums = vec![
        CheckedNum {
            shown: "48.50".into(),
            sources: vec![1],
            sites: 1,
        },
        CheckedNum {
            shown: "12.27".into(),
            sources: vec![],
            sites: 0,
        },
    ];
    for e in [
        ChatEvent::Understood {
            text: "عايز سعر الدولار".into(),
            route: "rate".into(),
            deep: false,
            depth: "balanced".into(),
        },
        ChatEvent::Searching {
            query: "usd rate today".into(),
            reason: "rate".into(),
            depth: "balanced".into(),
            picked: false,
            rounds: 3,
        },
        ChatEvent::WebStep {
            step: "search".into(),
            detail: "usd rate today".into(),
        },
        ChatEvent::Sources {
            query: "usd rate today".into(),
            at: "2026-12-04 10:42".into(),
            sources: src.clone(),
        },
        ChatEvent::Token {
            text: "48.50 [1]".into(),
        },
        ChatEvent::Checked {
            numbers: nums.clone(),
            cites: vec![],
            copies: vec![(3, 2)],
        },
    ] {
        record(&mut t, &e);
    }
    let w = t.web.clone().unwrap();
    assert_eq!(
        (
            w.query.as_str(),
            w.understood.as_str(),
            w.sources.clone(),
            w.checked.clone()
        ),
        ("usd rate today", "عايز سعر الدولار", src, nums)
    );
    assert_eq!(
        w.steps,
        vec![("search".to_string(), "usd rate today".to_string())]
    );
    assert_eq!(
        w.copies,
        vec![(3, 2)],
        "U9: which page copies which is kept with the chat"
    );
    assert_eq!(
        w.depth, "balanced",
        "U1: the depth is kept, so a reopened Deep answer is still a report"
    );
    let mut l = SavedTurn::default();
    record(
        &mut l,
        &ChatEvent::Understood {
            text: "explain".into(),
            route: "local".into(),
            deep: false,
            depth: String::new(),
        },
    );
    assert!(l.web.is_none(), "a laptop answer is not a web turn");
    let dir = tmp("saved");
    let store = ChatStore::new(dir.clone());
    let chat = SavedChat {
        id: store.new_id(),
        title: "usd".into(),
        created_ms: 1,
        updated_ms: 1,
        turns: vec![t.clone()],
    };
    store.save(&chat).unwrap();
    assert_eq!(store.load(&chat.id).unwrap().turns[0], t);
    let old: SavedTurn = serde_json::from_str(
        r#"{"user":"a","answer":"b","web":{"query":"q","at":"t","sources":[],"failed":null}}"#,
    )
    .unwrap();
    assert_eq!(
        old.web.unwrap().checked,
        vec![],
        "older saved web turns still open"
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// The screen (src/chat.ts) reads these exact shapes.
#[test]
fn web_event_shapes_match_the_screen() {
    let j = |e: ChatEvent| serde_json::to_string(&e).unwrap();
    assert_eq!(
        j(ChatEvent::WebAsk {
            reason: "rate".into(),
            understood: "u".into(),
            queries: vec!["q".into()],
            clean: vec![],
            private: vec![]
        }),
        r#"{"kind":"web_ask","reason":"rate","understood":"u","queries":["q"],"clean":[],"private":[]}"#
    );
    assert_eq!(
        j(ChatEvent::Understood {
            text: "u".into(),
            route: "search".into(),
            deep: true,
            depth: "deep".into()
        }),
        r#"{"kind":"understood","text":"u","route":"search","deep":true,"depth":"deep"}"#
    );
    assert_eq!(
        j(ChatEvent::WebStep {
            step: "read".into(),
            detail: "nbe.com.eg".into()
        }),
        r#"{"kind":"web_step","step":"read","detail":"nbe.com.eg"}"#
    );
    assert_eq!(
        j(ChatEvent::Checked {
            numbers: vec![CheckedNum {
                shown: "48.50".into(),
                sources: vec![1, 2],
                sites: 2
            }],
            cites: vec![],
            copies: vec![]
        }),
        r#"{"kind":"checked","numbers":[{"shown":"48.50","sources":[1,2],"sites":2}]}"#
    );
    assert_eq!(
        j(ChatEvent::Checked {
            numbers: vec![],
            cites: vec![],
            copies: vec![(3, 2)]
        }),
        r#"{"kind":"checked","numbers":[],"copies":[[3,2]]}"#,
        "U9: [copy, original] pairs"
    );
    assert_eq!(
        j(ChatEvent::Searching {
            query: "q".into(),
            reason: "rate".into(),
            depth: "deep".into(),
            picked: true,
            rounds: 5
        }),
        r#"{"kind":"searching","query":"q","reason":"rate","depth":"deep","picked":true,"rounds":5}"#
    );
    assert_eq!(
        j(ChatEvent::WebFailed {
            code: "blocked".into()
        }),
        r#"{"kind":"web_failed","code":"blocked"}"#
    );
    assert_eq!(
        serde_json::from_str::<WebChoice>(r#"{"kind":"search","queries":["a","b"]}"#).unwrap(),
        WebChoice::Search {
            query: String::new(),
            queries: vec!["a".into(), "b".into()]
        }
    );
    assert_eq!(
        serde_json::from_str::<WebChoice>(r#"{"kind":"no_web"}"#).unwrap(),
        WebChoice::NoWeb
    );
}

// ---------- R1 + R6: two sites merged; saved searches ----------

#[test]
fn two_sites_merge_and_say_what_each_did() {
    let web = FakeWeb::new(Mood::Fine);
    let (r, steps, _) = run(
        &web,
        &job("x", &["dollar rate"], Route::Search, false),
        &[r#"{"enough":true}"#],
    );
    let f = r.unwrap().unwrap();
    let eng: Vec<&(String, String)> = steps.iter().filter(|(k, _)| k == "engines").collect();
    assert_eq!(eng.len(), 1, "{steps:?}");
    assert_eq!(eng[0].1, "duckduckgo:6,yahoo:4|both:3|merged:7");
    assert_eq!(f.sources.len(), 7, "6 + 4 − 3 found by both");
    assert!(
        f.sources.iter().any(|s| s.url.starts_with("https://news")),
        "Yahoo's own page is in"
    );
    // blocked everywhere: both refusals are shown, Wikipedia answers
    let web = FakeWeb::new(Mood::Blocked);
    let (_, steps, _) = run(
        &web,
        &job("pound", &["egyptian pound"], Route::Search, false),
        &[r#"{"enough":true}"#],
    );
    for h in ["duckduckgo.com", "search.yahoo.com", "mojeek.com"] {
        assert!(
            steps.contains(&("blocked".to_string(), h.to_string())),
            "{h} {steps:?}"
        );
    }
}

#[test]
fn saved_searches_answer_again_without_the_internet() {
    use superapp_engine::webcache::{Cache, Session};
    let dir = std::env::temp_dir().join(format!("superapp-webturn-saved-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let cache = Cache::open(dir.clone());
    let now = 1_800_000_000;
    let j = job("x", &["dollar rate"], Route::Search, false);
    let live = FakeWeb::new(Mood::Fine);
    let s1 = Session::new(&cache, &live, now, false);
    let (a, _, _) = run(&s1, &j, &[r#"{"enough":true}"#]);
    let a = a.unwrap().unwrap();
    assert_eq!(s1.used().from_saved, 0);
    // 2 hours later, same question: everything from the saved copies, nothing sent
    let again = FakeWeb::new(Mood::Fine);
    let s2 = Session::new(&cache, &again, now + 7_200, false);
    let (b, _, _) = run(&s2, &j, &[r#"{"enough":true}"#]);
    assert_eq!(b.unwrap().unwrap().sources, a.sources, "the same answer");
    assert!(
        again.sent().is_empty(),
        "nothing went online: {:?}",
        again.sent()
    );
    let u = s2.used();
    assert!(u.from_saved > 0 && u.fetched == 0 && !u.stale && u.oldest == Some(now));
    assert_eq!(superapp_desktop_lib::web_turn::saved_note(&u, now + 7_200).unwrap(), "Some sources are copies saved on this laptop about 2 hours ago (still fresh for their kind).");
    // 3 days later with no internet: the old copies, marked stale ("may be old")
    let off = FakeWeb::new(Mood::Offline);
    let s3 = Session::new(&cache, &off, now + 3 * 86_400, false);
    let (c, _, _) = run(&s3, &j, &[r#"{"enough":true}"#]);
    assert_eq!(c.unwrap().unwrap().sources, a.sources);
    assert!(s3.used().stale);
    assert!(superapp_desktop_lib::web_turn::saved_note(&s3.used(), now + 3 * 86_400).unwrap().contains("about 3 days ago, because the internet failed now. Say clearly at the start that the information may be old."));
    // "Search again now": goes online even though the copies are fresh
    let fresh = FakeWeb::new(Mood::Fine);
    let s4 = Session::new(&cache, &fresh, now + 60, true);
    let _ = run(&s4, &j, &[r#"{"enough":true}"#]);
    assert!(!fresh.sent().is_empty() && s4.used().from_saved == 0);
    let _ = std::fs::remove_dir_all(dir);
}

// ---------- R2: depth ----------

#[test]
fn depth_sets_rounds_pages_and_when_to_stop() {
    // Speed: one round, 3 pages, never asks the model "enough?"
    let web = FakeWeb::new(Mood::Fine);
    let mut j = job("x", &["dollar rate", "usd egp"], Route::Search, false);
    j.depth = Depth::Speed;
    j.rounds = Depth::Speed.rounds();
    let (r, steps, asked) = run(&web, &j, &[r#"{"enough":false,"more":["more"]}"#]);
    let f = r.unwrap().unwrap();
    assert_eq!((f.rounds, asked), (1, 0));
    assert_eq!(steps.iter().filter(|(k, _)| k == "read").count(), 3);
    // Balanced: 4 pages from 4 different sites read → enough without the model
    let web = FakeWeb::new(Mood::Fine);
    let (r, _, asked) = run(
        &web,
        &job("x", &["dollar rate"], Route::Search, false),
        &[r#"{"enough":false,"more":["more"]}"#],
    );
    assert_eq!(
        (r.unwrap().unwrap().rounds, asked),
        (1, 0),
        "4 different sites read: no model call"
    );
    // Balanced: pages from too few sites → the model is asked and may search again
    struct OneSite(FakeWeb);
    impl Web for OneSite {
        fn get(&self, url: &str) -> Result<Got, String> {
            if url.contains("bank")
                && !url.contains("bank1.")
                && !url.contains("search")
                && !url.contains("duckduckgo")
            {
                return Ok(Got {
                    status: 500,
                    content_type: String::new(),
                    body: String::new(),
                });
            }
            self.0.get(url)
        }
    }
    let w = OneSite(FakeWeb::new(Mood::Fine));
    let (r, _, asked) = run(
        &w,
        &job("x", &["dollar rate"], Route::Search, false),
        &[
            r#"{"enough":false,"more":["usd egp cbe"]}"#,
            r#"{"enough":true}"#,
        ],
    );
    let f = r.unwrap().unwrap();
    assert!(
        asked >= 1 && f.rounds >= 2,
        "too few sites: model asked ({asked}), searched again ({})",
        f.rounds
    );
}

#[test]
fn meaning_model_never_pushes_the_chat_model_out() {
    let m = |id: &str, st: &'static str, mb: Option<u64>| (id.to_string(), st, mb);
    // not downloaded → words
    assert!(!meaning_fits(
        &[m("brain", "loaded", Some(60_000))],
        100_000,
        4_000
    ));
    // downloaded, fits next to the chat model → yes
    assert!(meaning_fits(
        &[
            m("brain", "loaded", Some(60_000)),
            m("meaning", "unloaded", Some(127))
        ],
        100_000,
        4_000
    ));
    // would need to push something out → no (words instead)
    assert!(!meaning_fits(
        &[
            m("brain", "loaded", Some(95_900)),
            m("meaning", "unloaded", Some(127))
        ],
        100_000,
        4_000
    ));
    // exactly fits → yes; one MB over → no
    assert!(meaning_fits(
        &[
            m("brain", "loaded", Some(95_873)),
            m("meaning", "unloaded", Some(127))
        ],
        100_000,
        4_000
    ));
    assert!(!meaning_fits(
        &[
            m("brain", "loaded", Some(95_874)),
            m("meaning", "unloaded", Some(127))
        ],
        100_000,
        4_000
    ));
    // a model still loading counts as used; an unknown size counts as too big
    assert!(!meaning_fits(
        &[
            m("coder", "loading", None),
            m("meaning", "unloaded", Some(127))
        ],
        100_000,
        4_000
    ));
    // already loaded → yes; broken → no; size unknown → no
    assert!(meaning_fits(&[m("meaning", "loaded", Some(127))], 0, 0));
    assert!(!meaning_fits(
        &[m("meaning", "failed", Some(127))],
        100_000,
        0
    ));
    assert!(!meaning_fits(&[m("meaning", "unloaded", None)], 100_000, 0));
}

#[test]
fn meaning_on_and_falls_back_to_words_when_it_fails() {
    let web = FakeWeb::new(Mood::Fine);
    let j = job(
        "dollar rate today",
        &["dollar rate egypt today"],
        Route::Search,
        false,
    );
    let go = |f: &superapp_desktop_lib::web_turn::MeaningFn| {
        let mut steps = vec![];
        let mut ask = |_: Vec<Msg>, _: u32| Some(r#"{"enough": true}"#.to_string());
        let r = research(
            &web,
            &j,
            "",
            &AtomicBool::new(false),
            &mut ask,
            &mut |k: &str, d: &str| steps.push((k.to_string(), d.to_string())),
            Some(f),
        );
        (r.unwrap().unwrap(), steps)
    };
    let ok = |t: &[String]| -> Result<Vec<Vec<f32>>, String> {
        Ok(t.iter()
            .map(|x| vec![1.0, x.len() as f32 / 1000.0])
            .collect())
    };
    let (f, steps) = go(&ok);
    assert!(
        steps
            .iter()
            .any(|s| s.0 == "meaning" && s.1.starts_with("on:")),
        "{steps:?}"
    );
    assert!(
        f.note.contains("48.50"),
        "the paragraphs still reach the model"
    );
    let broken = |_: &[String]| -> Result<Vec<Vec<f32>>, String> { Err("engine stopped".into()) };
    let (g, steps) = go(&broken);
    assert!(
        steps.contains(&("meaning".to_string(), "off:engine stopped".to_string())),
        "{steps:?}"
    );
    assert!(g.note.contains("48.50"), "words were used instead");
}

/// R4 (B3/B4 + Ali's "accurate from the first time"): from the search results the most reliable
/// sites are read first; each page's own date is kept; the model is told each source's reliability.
struct TrustWeb;
impl Web for TrustWeb {
    fn get(&self, url: &str) -> Result<Got, String> {
        let ok = |b: String| {
            Ok(Got {
                status: 200,
                content_type: "text/html".into(),
                body: b,
            })
        };
        let hit = |u: &str, t: &str| {
            format!("<div class=\"result results_links web-result \"><h2><a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg={}\">{t}</a></h2><a class=\"result__snippet\">LTM 1100-4.2 price</a></div>", superapp_engine::websearch::encode(u))
        };
        if url.starts_with("https://html.duckduckgo.com") {
            // search order: forum first, then an unknown blog, a marketplace, the maker
            return ok([
                ("https://www.reddit.com/r/cranes/comments/1", "reddit"),
                ("https://craneblog.example/post", "blog"),
                ("https://www.mascus.de/ltm-1100", "mascus"),
                ("https://www.liebherr.com/en/ltm-1100-4.2", "liebherr"),
            ]
            .iter()
            .map(|(u, t)| hit(u, t))
            .collect());
        }
        if url.starts_with("https://search.yahoo.com") || url.starts_with("https://www.mojeek.com")
        {
            return ok("<html></html>".into());
        }
        let body = if url.contains("liebherr") {
            r#"<html><head><meta property="article:published_time" content="2026-10-01T09:00:00Z"></head><body><p>LTM 1100-4.2 main boom 60 m.</p></body></html>"#
        } else if url.contains("mascus") {
            r#"<html><head><meta name="date" content="2023-01-10"></head><body><p>LTM 1100-4.2, 2016, price EUR 410,000.</p></body></html>"#
        } else {
            "<html><body><p>I heard it is 52 m and costs 300,000.</p></body></html>"
        };
        ok(body.into())
    }
}

#[test]
fn reliable_sites_are_read_first_and_the_model_is_told_why() {
    let mut j = job(
        "used Liebherr LTM 1100-4.2 price",
        &["ltm 1100-4.2 price"],
        Route::Search,
        false,
    );
    j.depth = Depth::Speed; // reads 3 pages: the 3 most reliable of the 4 results
    j.rounds = 1;
    let (r, _, _) = run(&TrustWeb, &j, &[]);
    let f = r.unwrap().unwrap();
    let by = |k: &str| {
        f.sources
            .iter()
            .find(|s| s.url.contains(k))
            .unwrap()
            .clone()
    };
    assert!(
        by("liebherr").opened && by("mascus").opened && by("craneblog").opened,
        "{:?}",
        f.sources
    );
    assert!(
        !by("reddit").opened,
        "the forum was first in the search but is read last"
    );
    let l = by("liebherr");
    assert_eq!(
        (l.kind.as_str(), l.level.as_str(), l.date.as_deref(), l.old),
        ("maker", "high", Some("2026-10-01"), false)
    );
    let m = by("mascus");
    assert_eq!(
        (m.kind.as_str(), m.date.as_deref(), m.old, m.level.as_str()),
        ("market", Some("2023-01-10"), true, "low"),
        "an old price page loses a point"
    );
    assert_eq!(by("reddit").level, "low");
    assert!(
        f.note
            .contains("maker's or own site · dated 2026-10-01 · reliability high"),
        "{}",
        f.note
    );
    assert!(
        f.note
            .contains("marketplace · dated 2023-01-10, old · reliability low"),
        "{}",
        f.note
    );
    assert!(
        f.note
            .contains("forum or social media · summary only · reliability low"),
        "{}",
        f.note
    );
    assert!(
        f.note
            .contains("give the value of the more reliable source"),
        "{}",
        f.note
    );
}
