//! Saved searches (R6), with no network and a made-up clock:
//! - 10,000 generated sequences of questions over time (internet up/down, "Search again now",
//!   robot pages, errors), compared step by step with a simple model of the rules;
//! - held-out seeds and a 2,500 sample; exact cases for the fresh times, the size limit and the trash.

use std::collections::HashMap;
use std::sync::Mutex;
use superapp_engine::freesearch::{Got, Web};
use superapp_engine::webcache::*;

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
    fn chance(&mut self, pct: u64) -> bool { self.below(100) < pct }
}
fn seed(s: u64) -> R { R(s.wrapping_mul(0x9E3779B97F4A7C15) | 1) }
fn run(f: fn(u64) -> Result<(), String>, from: u64, n: u64) -> Vec<String> { (from..from + n).filter_map(|s| f(s).err()).take(5).collect() }

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("superapp-webcache-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

/// The internet, as the test wants it right now.
struct Net { up: Mutex<bool>, answer: Mutex<HashMap<String, Got>>, calls: Mutex<usize> }
impl Web for Net {
    fn get(&self, url: &str) -> Result<Got, String> {
        *self.calls.lock().unwrap() += 1;
        if !*self.up.lock().unwrap() { return Err("offline".into()); }
        Ok(self.answer.lock().unwrap().get(url).cloned().unwrap_or(Got { status: 404, content_type: String::new(), body: String::new() }))
    }
}

const URLS: &[&str] = &[
    "https://open.er-api.com/v6/latest/USD",
    "https://api.open-meteo.com/v1/forecast?latitude=30&longitude=31",
    "https://html.duckduckgo.com/html/?q=LTM%201100&kl=wt-wt",
    "https://search.yahoo.com/search?p=%D8%B3%D8%B9%D8%B1&ei=UTF-8",
    "https://www.mojeek.com/search?q=crane",
    "https://ar.wikipedia.org/w/api.php?action=query&list=search&srsearch=x",
    "https://en.wikipedia.org/wiki/Crane_(machine)",
    "https://geocoding-api.open-meteo.com/v1/search?name=Cairo",
    "https://www.liebherr.com/en/ltm-1100",
    "https://site.com.eg/ar/أسعار?a=1&b=2",
];

fn check(s: u64) -> Result<(), String> {
    let mut r = seed(s);
    let dir = tmp(&format!("gen{s}"));
    let cache = Cache::open(dir.clone());
    let net = Net { up: Mutex::new(true), answer: Mutex::new(HashMap::new()), calls: Mutex::new(0) };
    // the model: url → (saved time, body)
    let mut model: HashMap<&str, (u64, String)> = HashMap::new();
    let mut now: u64 = 1_800_000_000 + r.below(1_000_000);
    for step in 0..1 + r.below(12) {
        now += match r.below(5) { 0 => 0, 1 => r.below(HOUR), 2 => HOUR + r.below(DAY), 3 => DAY + r.below(7 * DAY), _ => 7 * DAY + r.below(30 * DAY) };
        let url = URLS[r.below(URLS.len() as u64) as usize];
        let up = r.chance(75);
        *net.up.lock().unwrap() = up;
        let kind = r.below(10);
        let body = match kind { 0 => "<div class=\"anomaly-modal\">bots use DuckDuckGo too</div>".to_string(), _ => format!("answer {s}/{step} سعر ٤٨٫٥٠") };
        let status = if kind == 1 { 500 } else { 200 };
        net.answer.lock().unwrap().insert(url.to_string(), Got { status, content_type: "text/html".into(), body: body.clone() });
        let refresh = r.chance(15);
        let calls_before = *net.calls.lock().unwrap();
        let sess = Session::new(&cache, &net, now, refresh);
        let got = sess.get(url);
        let used = sess.used();
        let called = *net.calls.lock().unwrap() > calls_before;
        // what the rules say
        let fresh = model.get(url).filter(|(t, _)| *t <= now && now - t < fresh_for(url));
        let tag = format!("seed {s} step {step} url {url} up {up} refresh {refresh} kind {kind}");
        if let (Some((t, b)), false) = (fresh, refresh) {
            if called { return Err(format!("{tag}: a fresh saved copy should not go online")); }
            if got.as_ref().map(|g| &g.body) != Ok(b) { return Err(format!("{tag}: wrong saved copy")); }
            if used != (Used { from_saved: 1, fetched: 0, oldest: Some(*t), stale: false }) { return Err(format!("{tag}: used {used:?}")); }
            continue;
        }
        if !called { return Err(format!("{tag}: should have gone online")); }
        if up {
            if got.as_ref().map(|g| (&g.body, g.status)) != Ok((&body, status)) { return Err(format!("{tag}: not the live answer")); }
            if used != (Used { from_saved: 0, fetched: 1, oldest: None, stale: false }) { return Err(format!("{tag}: used {used:?}")); }
            if status == 200 && kind != 0 { model.insert(url, (now, body)); } // robot pages and errors are never saved
        } else {
            match model.get(url) {
                Some((t, b)) => {
                    if got.as_ref().map(|g| &g.body) != Ok(b) { return Err(format!("{tag}: offline should give the old copy")); }
                    if used != (Used { from_saved: 1, fetched: 0, oldest: Some(*t), stale: true }) { return Err(format!("{tag}: used {used:?}")); }
                }
                None => if got.is_ok() { return Err(format!("{tag}: offline with nothing saved must fail")); },
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test] fn cache_10k() { assert_eq!(run(check, 1, 10_000), Vec::<String>::new()); }
#[test] fn cache_held_out() { assert_eq!(run(check, 8_800_001, 10_000), Vec::<String>::new()); }
#[test] fn cache_2500() { assert_eq!(run(check, 909, 2_500), Vec::<String>::new()); }

#[test]
fn fresh_times_by_kind() {
    assert_eq!(fresh_for("https://open.er-api.com/v6/latest/USD"), HOUR);
    assert_eq!(fresh_for("https://api.open-meteo.com/v1/forecast?x"), HOUR);
    assert_eq!(fresh_for("https://html.duckduckgo.com/html/?q=x"), DAY);
    assert_eq!(fresh_for("https://search.yahoo.com/search?p=x"), DAY);
    assert_eq!(fresh_for("https://www.mojeek.com/search?q=x"), DAY);
    assert_eq!(fresh_for("https://en.wikipedia.org/w/api.php?action=query"), DAY);
    assert_eq!(fresh_for("https://en.wikipedia.org/wiki/Crane"), 7 * DAY, "an article is a page");
    assert_eq!(fresh_for("https://geocoding-api.open-meteo.com/v1/search?name=x"), 7 * DAY, "a place doesn't move");
    assert_eq!(fresh_for("https://evil.com/open.er-api.com"), 7 * DAY, "only the real host counts");
}

#[test]
fn a_clock_moved_back_is_not_trusted() {
    let dir = tmp("clock");
    let cache = Cache::open(dir.clone());
    let net = Net { up: Mutex::new(true), answer: Mutex::new(HashMap::new()), calls: Mutex::new(0) };
    let u = "https://www.liebherr.com/x";
    net.answer.lock().unwrap().insert(u.into(), Got { status: 200, content_type: "text/html".into(), body: "new".into() });
    Session::new(&cache, &net, 2_000_000_000, false).get(u).unwrap();
    let s = Session::new(&cache, &net, 1_000_000_000, false);
    s.get(u).unwrap();
    assert_eq!(s.used().fetched, 1, "a copy saved 'in the future' is fetched again");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn size_limit_and_trash_keep_a_backup() {
    let dir = tmp("size");
    let cache = Cache::open(dir.join("web"));
    for i in 0..20 {
        cache.store(&format!("https://s.com/{i}"), &Got { status: 200, content_type: "text/html".into(), body: "x".repeat(1000) }, 1_800_000_000 + i);
        std::thread::sleep(std::time::Duration::from_millis(5)); // distinct file times, oldest first out
    }
    assert_eq!(cache.size().0, 20);
    cache.trim(10_000);
    let (n, b) = cache.size();
    assert!(b <= 10_000 && n >= 5, "{n} {b}");
    assert!(cache.load("https://s.com/19").is_some(), "the newest stays");
    assert!(cache.load("https://s.com/0").is_none(), "the oldest went first");
    assert_eq!(cache.load("https://s.com/18").unwrap().url, "https://s.com/18");
    let moved = cache.move_to_trash(&dir.join("trash"), "2026-12-05 10:42").unwrap();
    assert_eq!(moved, n);
    assert_eq!(cache.size(), (0, 0));
    let kept = std::fs::read_dir(dir.join("trash/saved-searches-2026-12-05-10-42")).unwrap().count();
    assert_eq!(kept, n, "every saved answer is in the trash as a backup");
    assert_eq!(cache.move_to_trash(&dir.join("trash"), "x").unwrap(), 0, "nothing to move: nothing happens");
    let _ = std::fs::remove_dir_all(dir);
}
