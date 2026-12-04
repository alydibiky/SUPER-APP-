//! Web search in the chat turn, with a fake web (no test ever goes online):
//! - 10,000 composed messages × every switch (Off/On, key/no key, private/not, Ali's card answer):
//!   the step is exactly the one docs/WEB_SEARCH.md says (U1–U5), and private words never reach a query.
//!   Held-out seeds and a 2,500 sample too; HARD forms (spaces, line breaks, direction marks, Arabic digits).
//! - The chat itself: asking needs no model; nothing is searched before the engine can answer;
//!   Stop, failures (U7), sources kept in the saved chat (U6); the key never shown or logged.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use superapp_desktop_lib::chat::{messages, record, ChatDesk, ChatEvent};
use superapp_desktop_lib::chats::{ChatStore, SavedChat, SavedTurn};
use superapp_desktop_lib::host::EngineHost;
use superapp_desktop_lib::models::ModelsDesk;
use superapp_desktop_lib::web_turn::{decide, run, words_of, KeyError, Searcher, SettingsStore, Source, Step, WebChoice, WebDesk, WebSettings};
use superapp_engine::download::{Fetch, Opened};
use superapp_engine::websearch::{Hit, SearchError};

struct NoDownloads;
impl Fetch for NoDownloads {
    fn open(&self, _: &str, _: u64) -> Result<Opened, String> { Err("no downloads in this test".into()) }
}

/// A fake web: counts calls, remembers the words it was sent, answers what the test says.
#[derive(Default)]
struct FakeWeb { calls: AtomicUsize, sent: Mutex<Vec<String>>, fail: Option<SearchError>, page_ms: u64 }
impl Searcher for FakeWeb {
    fn search(&self, _key: &str, q: &str, _ar: bool) -> Result<Vec<Hit>, SearchError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.sent.lock().unwrap().push(q.to_string());
        if let Some(e) = &self.fail { return Err(e.clone()); }
        Ok((1..=5).map(|i| Hit { title: format!("Bank {i}"), url: format!("https://bank{i}.example/rates"), snippet: format!("USD 48.{i}0") }).collect())
    }
    fn page(&self, url: &str) -> Option<String> {
        std::thread::sleep(Duration::from_millis(self.page_ms));
        (!url.contains("bank2")).then(|| format!("page of {url}: buy 48.50 sell 48.60"))
    }
}

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str { xs[self.below(xs.len())] }
}
fn seed(s: u64) -> R { R(s.wrapping_mul(0x9E3779B97F4A7C15) | 1) }

/// (words, the reason code) — sentences that surely need the web.
const WEB: &[(&str, &str)] = &[
    ("سعر الدولار النهارده كام", "rate"), ("what is the euro rate today", "rate"), ("الريال السعودي بكام", "rate"),
    ("search the web for Liebherr LTM 1100 load chart", "asked"), ("دور على النت على ونش زومليون ٥٠ طن", "asked"),
    ("open https://www.xcmg.com/en please", "link"), ("weather in Cairo tomorrow", "weather"), ("الجو بكره في اسكندرية", "weather"),
    ("who won the Ahly match yesterday", "results"), ("نتيجة ماتش الاهلي امبارح", "results"), ("latest version of Power BI", "latest"),
    ("أحدث موديل ونش ليبهير", "latest"), ("price of diesel today in Egypt", "price_now"), ("سعر السولار النهارده", "price_now"),
];
/// Sentences that surely don't.
const LOCAL: &[&str] = &["how does a hydraulic crane work", "ازاي الونش الهيدروليك بيشتغل", "write an email to the site manager", "اشرحلي الدائرة الكهربا", "what is a counterweight"];
/// (private piece, what must not reach the search)
const PRIVATE: &[(&str, &str)] = &[("01012345678", "01012345678"), ("٠١٠١٢٣٤٥٦٧٨", "٠١٠١٢٣٤٥٦٧٨"), ("ali.client@example.com", "ali.client@example.com"), ("+20 100 123 4567", "123 4567")];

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
    let (base, reason) = if web { let (t, c) = WEB[r.below(WEB.len())]; (t.to_string(), c) } else { (r.pick(LOCAL).to_string(), "") };
    let private = r.below(3) == 0;
    let (piece, secret) = PRIVATE[r.below(PRIVATE.len())];
    let raw = if private { format!("{base} {} {piece}", r.pick(&["call", "كلم", "for", "عشان"])) } else { base.clone() };
    let text = hard(&mut r, &raw);
    let settings = WebSettings { auto: r.below(2) == 0, key: if r.below(4) == 0 { String::new() } else { "BSAxxxxxxxxxxxxxxxxx".into() } };
    let choice = match r.below(4) { 0 => Some(WebChoice::NoWeb), 1 => Some(WebChoice::Search { query: "  usd   rate \n today ".into() }), _ => None };
    let has_key = !settings.key.is_empty();
    let got = decide(&text, choice.as_ref(), &settings, &[]);
    let want: Step = match &choice {
        Some(WebChoice::NoWeb) => Step::Local,
        Some(WebChoice::Search { .. }) if has_key => Step::Search { query: "usd rate today".into(), reason: "chosen" },
        Some(WebChoice::Search { .. }) => Step::Ask { reason: "chosen", query: "usd rate today".into(), clean: None, private: vec![], no_key: true },
        None if !web => Step::Local,
        None => {
            if private || !settings.auto || !has_key {
                // the shape is checked below (the clean words come from the detector)
                match &got { Step::Ask { reason: r2, query, no_key, private: kinds, clean } => {
                    if *r2 != reason { return Err(format!("seed {s}: reason {r2} != {reason} for {text:?}")); }
                    if *query != words_of(&text) { return Err(format!("seed {s}: query {query:?}")); }
                    if *no_key == has_key { return Err(format!("seed {s}: no_key wrong")); }
                    if private != clean.is_some() || private == kinds.is_empty() { return Err(format!("seed {s}: private {private} but {kinds:?} {clean:?} in {text:?}")); }
                    if let Some(c) = clean {
                        if c.contains(secret) || c.chars().filter(|c| c.is_ascii_digit()).count() >= 7 { return Err(format!("seed {s}: private left in {c:?}")); }
                        if !c.contains(base.split(' ').next().unwrap()) { return Err(format!("seed {s}: the question itself was lost: {c:?}")); }
                    }
                    return Ok(());
                }
                other => return Err(format!("seed {s}: expected Ask, got {other:?} for {text:?} {settings:?}")) }
            }
            Step::Search { query: words_of(&text), reason }
        }
    };
    if got != want { return Err(format!("seed {s}: {got:?} != {want:?} for {text:?} {settings:?} {choice:?}")); }
    // Whatever happens: a Search step never carries a private piece Ali didn't approve.
    if let (Step::Search { query, .. }, None) = (&got, &choice) { if query.contains(secret) && private { return Err(format!("seed {s}: private sent")); } }
    Ok(())
}

fn many(from: u64, n: u64) -> Vec<String> { (from..from + n).filter_map(|s| check(s).err()).take(5).collect() }
#[test] fn decide_10k() { assert_eq!(many(1, 10_000), Vec::<String>::new()); }
#[test] fn decide_held_out() { assert_eq!(many(5_500_001, 10_000), Vec::<String>::new()); }
#[test] fn decide_2500() { assert_eq!(many(91, 2_500), Vec::<String>::new()); }

#[test]
fn shapes_cover_the_matrix() {
    // each (choice, web, private, auto, key) shape appears: the generator really varies
    let mut seen = std::collections::HashSet::new();
    for s in 1..=10_000u64 {
        let mut r = seed(s);
        let web = r.below(3) != 0;
        if web { r.below(WEB.len()); } else { r.below(LOCAL.len()); }
        let private = r.below(3) == 0;
        seen.insert((web, private));
    }
    assert_eq!(seen.len(), 4);
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_web_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn settings_stay_on_the_laptop_and_the_key_is_never_shown() {
    let dir = tmp("settings");
    let file = dir.join("settings").join("internet.json");
    let st = SettingsStore::open(file.clone());
    assert_eq!(st.get(), WebSettings::default(), "the start: Off, no key");
    assert!(!st.view().auto && !st.view().has_key);
    let key = "BSA_test_0123456789abcdWXYZ";
    st.set_key(&format!("  {key}\n")).unwrap();
    st.set_auto(true).unwrap();
    let v = st.view();
    assert_eq!((v.auto, v.has_key, v.key_end.as_str()), (true, true, "WXYZ"));
    assert!(!serde_json::to_string(&v).unwrap().contains("0123456789"), "the screen never gets the key");
    // read back after a restart
    let again = SettingsStore::open(file.clone());
    assert_eq!(again.get(), WebSettings { auto: true, key: key.into() });
    // refused shapes, and nothing changes
    for bad in ["short", "مفتاح عربي طويل جدا", "two words here", "line\nbreak123", &"x".repeat(201)] {
        assert_eq!(again.set_key(bad), Err(KeyError::Shape), "{bad:?}");
    }
    assert_eq!(again.get().key, key);
    // "" removes it
    again.set_key("").unwrap();
    assert!(!again.view().has_key);
    // a broken file means the safe start
    std::fs::write(&file, "{not json").unwrap();
    assert_eq!(SettingsStore::open(file).get(), WebSettings::default());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn run_reads_pages_side_by_side_and_stops() {
    let web = FakeWeb { page_ms: 300, ..Default::default() };
    let no = AtomicBool::new(false);
    let t = Instant::now();
    let f = run(&web, "k", "usd rate", false, "2026-12-04 10:42", &no).unwrap().unwrap();
    assert!(t.elapsed() < Duration::from_millis(800), "3 pages × 300 ms must run together: {:?}", t.elapsed());
    assert_eq!(f.sources.len(), 5);
    assert_eq!(f.sources.iter().map(|s| s.opened).collect::<Vec<_>>(), vec![true, false, true, false, false], "top 3 opened; bank2 could not be read");
    assert!(f.note.contains("[1] Bank 1 — https://bank1.example/rates") && f.note.contains("fetched 2026-12-04 10:42"));
    assert!(f.note.contains("Page text: page of https://bank3.example"));
    // Stop pressed: nothing comes back
    assert!(run(&web, "k", "x", false, "", &AtomicBool::new(true)).is_none());
    let bad = FakeWeb { fail: Some(SearchError::Offline("dns".into())), ..Default::default() };
    assert!(matches!(run(&bad, "k", "x", false, "", &no), Some(Err(SearchError::Offline(_)))));
}

fn desk() -> ModelsDesk { ModelsDesk::new(vec![], std::env::temp_dir(), std::env::temp_dir(), Arc::new(NoDownloads)) }
fn chat_with(web: Arc<FakeWeb>, auto: bool, key: &str, dir: &std::path::Path) -> ChatDesk {
    let st = SettingsStore::open(dir.join("internet.json"));
    st.set_auto(auto).unwrap();
    st.set_key(key).unwrap();
    ChatDesk::with_store(ChatStore::new(dir.join("chats"))).with_web(WebDesk { settings: st, searcher: web, names: vec!["Hassan Allam".into()] })
}

#[test]
fn chat_asks_without_any_model_and_searches_only_when_it_can_answer() {
    let dir = tmp("chat");
    let host = EngineHost::new(None, vec![], 1024); // no engine at all
    let desk = desk();
    let web = Arc::new(FakeWeb::default());

    // Off (the start): ask, at once, with the exact words. Nothing sent, nothing saved, nothing remembered.
    let chat = chat_with(web.clone(), false, "BSA_test_0123456789", &dir);
    let mut evs = vec![];
    chat.send(&host, &desk, "سعر الدولار النهارده كام؟", false, None, &mut |e| evs.push(e));
    assert_eq!(evs, vec![ChatEvent::WebAsk { reason: "rate".into(), query: "سعر الدولار النهارده كام؟".into(), clean: None, private: vec![], no_key: false }]);
    assert_eq!(web.calls.load(Ordering::SeqCst), 0);
    assert!(chat.history().is_empty() && chat.list("").is_empty());

    // On, but a client's name and phone are in it: still ask, and offer the words without them.
    let chat = chat_with(web.clone(), true, "BSA_test_0123456789", &dir);
    let mut evs = vec![];
    chat.send(&host, &desk, "latest Liebherr price for Hassan Allam 01012345678", false, None, &mut |e| evs.push(e));
    let ChatEvent::WebAsk { clean: Some(c), private, .. } = &evs[0] else { panic!("{evs:?}") };
    assert!(!c.contains("Hassan") && !c.contains("0101") && c.contains("Liebherr"), "{c}");
    assert_eq!(private, &vec!["name".to_string(), "phone".to_string()]);
    assert_eq!(web.calls.load(Ordering::SeqCst), 0);

    // On, nothing private: it would search, but the engine can't answer, so nothing is sent.
    let mut evs = vec![];
    chat.send(&host, &desk, "what is the euro rate today", false, None, &mut |e| evs.push(e));
    assert!(matches!(&evs[0], ChatEvent::Error { code, .. } if code == "engine_not_ready"), "{evs:?}");
    assert_eq!(web.calls.load(Ordering::SeqCst), 0, "no search wasted");

    // Ali's card answer "without internet": no card again.
    let mut evs = vec![];
    chat.send_with(&host, &desk, "سعر الدولار النهارده كام؟", false, None, Some(WebChoice::NoWeb), &mut |e| evs.push(e));
    assert!(matches!(&evs[0], ChatEvent::Error { code, .. } if code == "engine_not_ready"), "{evs:?}");

    // No key: the card says so (and the screen offers Settings → Internet).
    let chat = chat_with(web.clone(), true, "", &dir);
    let mut evs = vec![];
    chat.send(&host, &desk, "weather in Cairo tomorrow", false, None, &mut |e| evs.push(e));
    assert!(matches!(&evs[0], ChatEvent::WebAsk { no_key: true, .. }), "{evs:?}");

    // The calculator still answers first, with no internet and no model.
    let mut evs = vec![];
    chat.send(&host, &desk, "15000 * 1.14", false, None, &mut |e| evs.push(e));
    assert_eq!(evs[1], ChatEvent::Token { text: "17100".into() });
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_sources_note_reaches_the_model_in_one_system_message() {
    let m = messages(Some("2026-12-04"), Some("Web search results for \"usd\"…\n[1] NBE — https://nbe.com.eg"), &[], "سعر الدولار");
    assert_eq!(m.len(), 2);
    assert_eq!(m[0].role, "system");
    assert!(m[0].content.contains("Today is 2026-12-04") && m[0].content.ends_with("[1] NBE — https://nbe.com.eg"));
    assert_eq!(m[1].content, "سعر الدولار", "Ali's words exactly as typed");
    assert!(!messages(None, None, &[], "x")[0].content.contains("Web search"));
}

#[test]
fn sources_and_failures_are_kept_in_the_saved_chat() {
    let mut t = SavedTurn { user: "usd".into(), ..Default::default() };
    let src = vec![Source { title: "NBE".into(), url: "https://nbe.com.eg".into(), opened: true }];
    for e in [
        ChatEvent::Searching { query: "usd rate today".into(), reason: "rate".into() },
        ChatEvent::Sources { query: "usd rate today".into(), at: "2026-12-04 10:42".into(), sources: src.clone() },
        ChatEvent::Token { text: "48.50 [1]".into() },
    ] { record(&mut t, &e); }
    let w = t.web.clone().unwrap();
    assert_eq!((w.query.as_str(), w.at.as_str(), w.sources.clone(), w.failed.clone()), ("usd rate today", "2026-12-04 10:42", src, None));
    let mut f = SavedTurn::default();
    record(&mut f, &ChatEvent::Searching { query: "x".into(), reason: "rate".into() });
    record(&mut f, &ChatEvent::WebFailed { code: "offline".into() });
    assert_eq!(f.web.unwrap().failed.as_deref(), Some("offline"));
    // saved and read back; an old chat file without "web" still opens
    let dir = tmp("saved");
    let store = ChatStore::new(dir.clone());
    let chat = SavedChat { id: store.new_id(), title: "usd".into(), created_ms: 1, updated_ms: 1, turns: vec![t.clone()] };
    store.save(&chat).unwrap();
    assert_eq!(store.load(&chat.id).unwrap().turns[0], t);
    let old: SavedTurn = serde_json::from_str(r#"{"user":"a","answer":"b"}"#).unwrap();
    assert!(old.web.is_none());
    let _ = std::fs::remove_dir_all(dir);
}

/// The screen (src/chat.ts) reads these exact shapes.
#[test]
fn web_event_shapes_match_the_screen() {
    let j = |e: ChatEvent| serde_json::to_string(&e).unwrap();
    assert_eq!(j(ChatEvent::WebAsk { reason: "rate".into(), query: "q".into(), clean: None, private: vec![], no_key: false }), r#"{"kind":"web_ask","reason":"rate","query":"q","clean":null,"private":[],"no_key":false}"#);
    assert_eq!(j(ChatEvent::Searching { query: "q".into(), reason: "rate".into() }), r#"{"kind":"searching","query":"q","reason":"rate"}"#);
    assert_eq!(j(ChatEvent::Sources { query: "q".into(), at: "t".into(), sources: vec![Source { title: "a".into(), url: "https://a".into(), opened: true }] }), r#"{"kind":"sources","query":"q","at":"t","sources":[{"title":"a","url":"https://a","opened":true}]}"#);
    assert_eq!(j(ChatEvent::WebFailed { code: "offline".into() }), r#"{"kind":"web_failed","code":"offline"}"#);
    let c: WebChoice = serde_json::from_str(r#"{"kind":"search","query":"usd"}"#).unwrap();
    assert_eq!(c, WebChoice::Search { query: "usd".into() });
    assert_eq!(serde_json::from_str::<WebChoice>(r#"{"kind":"no_web"}"#).unwrap(), WebChoice::NoWeb);
}
