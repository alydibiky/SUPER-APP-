//! Sites the agent may use (LC1 + the assistant's websites, DU-U3): exact cases, then generators that check the exact
//! address, the exact check time (Egypt time, summer time, a sleeping laptop), the exact new lines on a page, the
//! notice's numbers, and the two browser scripts run for real in Node with a small stand-in page.
//! SITES_FULL=1 runs 10,000 + 10,000 held-out per generator; the normal run keeps a 2,500 sample at 100 %.

use superapp_desktop_lib::action_gate::Gate;
use superapp_desktop_lib::sites_store::*;

fn cairo(y: i16, m: i8, d: i8, h: i8, mi: i8) -> u64 {
    let tz = jiff::tz::TimeZone::get("Africa/Cairo").unwrap();
    tz.to_timestamp(jiff::civil::date(y, m, d).at(h, mi, 0, 0)).unwrap().as_millisecond() as u64
}

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn n(&mut self, k: u64) -> u64 { self.next() % k.max(1) }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.n(v.len() as u64) as usize] }
    fn yes(&mut self, pct: u64) -> bool { self.n(100) < pct }
}
fn rng(seed: u64) -> R { let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1); for _ in 0..4 { r.next(); } r }

fn site(host: &str, watch: Option<u32>, last: u64) -> Site {
    Site { id: "s1".into(), host: host.into(), url: format!("https://{host}/"), name: "Supplier portal".into(), added_ms: 0, signed_in_ms: None,
        password_ms: None, watch, last_check_ms: last, last_status: String::new(), lines: vec![] }
}

// ---------------------------------------------------------------------------------------------------------------
// exact cases

#[test]
fn addresses_exact() {
    assert_eq!(page_url("parts.example.com").unwrap(), ("parts.example.com".into(), "https://parts.example.com/".into()));
    assert_eq!(page_url("  HTTPS://Parts.Example.com:443/orders?id=5531#top ").unwrap().1, "https://parts.example.com/orders?id=5531");
    assert_eq!(page_url("http://parts.example.com"), Err("not_encrypted"));
    assert_eq!(page_url("ftp://parts.example.com"), Err("not_a_safe_https_address"));
    assert_eq!(page_url("https://ali@parts.example.com"), Err("not_a_safe_https_address"));
    assert_eq!(page_url("https://parts.example.com:8443"), Err("not_a_safe_https_address"));
    assert_eq!(page_url("https://parts.еxample.com"), Err("not_a_safe_https_address")); // Cyrillic е
    assert_eq!(page_url("localhost"), Err("not_a_safe_https_address"));
    assert_eq!(page_url(""), Err("empty"));
    assert_eq!(page_url("\u{200f}tenders.gov.eg\u{feff}").unwrap().0, "tenders.gov.eg");
}

#[test]
fn list_add_update_remove_and_keep() {
    let dir = std::env::temp_dir().join(format!("sites_{}", std::process::id()));
    let f = dir.join("sites.json");
    let s = Sites::open(Some(f.clone()));
    let a = s.add("parts.example.com/orders", "Supplier portal", Some(9 * 60), 1).unwrap();
    assert_eq!((a.name.as_str(), a.watch), ("Supplier portal", Some(540)));
    // the same host again: the same site, new page → looks again from fresh
    let b = s.add("https://PARTS.example.com/track", "", None, 2).unwrap();
    assert_eq!(b.id, a.id);
    assert_eq!((b.url.as_str(), b.watch, b.name.as_str()), ("https://parts.example.com/track", Some(540), "Supplier portal"));
    assert_eq!(s.add("tenders.gov.eg", "", None, 3).unwrap().name, "tenders.gov.eg");
    assert_eq!(s.add("x.example.com", "", Some(24 * 60), 3), Err("bad_time"));
    // kept on disk; the screen's view has no page text
    let again = Sites::open(Some(f.clone()));
    assert_eq!(again.list().len(), 2);
    assert!(again.view().iter().all(|v| v.get("lines").is_none()));
    assert!(again.remove(&a.id).is_some());
    assert_eq!(Sites::open(Some(f)).list().len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn check_times_exact() {
    let nine = 9 * 60;
    // never looked at: a quiet first look now
    assert_eq!(due(&site("a.example.com", Some(nine), 0), cairo(2026, 12, 12, 3, 0)), Some(false));
    // not watched
    assert_eq!(due(&site("a.example.com", None, 5), cairo(2026, 12, 12, 10, 0)), None);
    let yesterday = cairo(2026, 12, 11, 9, 1);
    assert_eq!(due(&site("a.example.com", Some(nine), yesterday), cairo(2026, 12, 12, 8, 59)), None);
    assert_eq!(due(&site("a.example.com", Some(nine), yesterday), cairo(2026, 12, 12, 9, 0)), Some(false));
    assert_eq!(due(&site("a.example.com", Some(nine), yesterday), cairo(2026, 12, 12, 9, 30)), Some(false));
    // asleep through 09:00, woke at 11:20 → once, "ran late"
    assert_eq!(due(&site("a.example.com", Some(nine), yesterday), cairo(2026, 12, 12, 11, 20)), Some(true));
    assert_eq!(due(&site("a.example.com", Some(nine), cairo(2026, 12, 12, 11, 20)), cairo(2026, 12, 12, 15, 0)), None);
    // summer time (UTC+3): 09:00 Cairo on 10 Jul = 06:00 UTC
    let j = jiff::Timestamp::from_millisecond(slot_today(nine, cairo(2026, 7, 10, 12, 0)) as i64).unwrap();
    assert_eq!(j.to_string(), "2026-07-10T06:00:00Z");
}

#[test]
fn page_changes_exact() {
    let mut s = site("parts.example.com", Some(540), 0);
    let p = |t: &str| Page { url: "https://parts.example.com/orders".into(), text: t.into(), login_form: false, ..Default::default() };
    assert_eq!(s.look(&p("Orders\nOrder #5530 · Delivered\nLast updated 09:14:22"), 1), Look::First);
    assert_eq!(s.look(&p("Orders\nOrder #5530 · Delivered\nLast updated 09:15:40"), 2), Look::Same);
    assert_eq!(s.look(&p("Orders\n  Order #5531 · Shipped · arrives Sunday 13 Dec\nOrder #5530 · Delivered\n5 minutes ago"), 3),
        Look::Changed(vec!["Order #5531 · Shipped · arrives Sunday 13 Dec".into()]));
    // Eastern digits / spaces / invisible marks are the same line; a lone balance number is NOT a ticking clock
    assert_eq!(s.look(&p("Orders\nOrder #٥٥٣١ · Shipped  · arrives Sunday 13 Dec\u{200f}\nOrder #5530 · Delivered\nBalance\n48,450"), 4),
        Look::Changed(vec!["Balance".into(), "48,450".into()]));
    assert_eq!(s.look(&p("Orders\nOrder #5531 · Shipped · arrives Sunday 13 Dec\nOrder #5530 · Delivered\nBalance\n48,950"), 5),
        Look::Changed(vec!["48,950".into()]));
    // a sign-in form → signed out; a redirect to another site → nothing read
    assert_eq!(s.look(&Page { login_form: true, ..p("Sign in") }, 6), Look::SignedOut);
    assert_eq!(s.look(&Page { url: "https://login.other.com/".into(), ..p("x") }, 7), Look::OtherSite("login.other.com".into()));
    assert!(ticking("12/12/2026 09:15") && ticking("Updated 3 hours ago") && ticking("منذ ٥ دقائق") && !ticking("48,450") && !ticking("Today"));
}

#[test]
fn notice_numbers_checked() {
    let s = site("parts.example.com", None, 0);
    let ch = vec!["Order #5531 · Shipped · arrives Sunday 13 Dec".to_string()];
    let n = notice(&s, &ch, Some("Spare-parts order #5531 shipped; arrives Sunday 13 Dec.")).unwrap();
    assert_eq!((n.source.as_str(), n.kind.as_str(), n.detail.as_str()), ("web", "web_change", "Spare-parts order #5531 shipped; arrives Sunday 13 Dec."));
    assert_eq!(n.open, "https://parts.example.com/");
    // a number not on the page → the page's own line instead
    assert_eq!(notice(&s, &ch, Some("Order #5532 shipped; arrives 14 Dec")).unwrap().detail, ch[0]);
    assert!(notice(&s, &ch, Some("nothing")).is_none());
    assert_eq!(notice(&s, &ch, None).unwrap().detail, ch[0]);
    // told once: the same change has the same key
    assert_eq!(notice(&s, &ch, None).unwrap().key, n.key);
}

#[test]
fn the_gate_lets_code_type_a_password_only_on_its_own_site() {
    let mut g = Gate::new();
    g.servers.insert("browser".into(), superapp_desktop_lib::action_gate::Server { mode: superapp_desktop_lib::action_gate::Mode::AskForChanges, database: false });
    g.save_password_site("https://parts.example.com/").unwrap();
    assert!(g.fill_saved_password("https://parts.example.com/login").is_ok());
    assert!(g.fill_saved_password("https://login.parts.example.com/").is_err());
    assert!(g.fill_saved_password("http://parts.example.com/").is_err());
    assert!(g.fill_saved_password("https://parts.example.com.evil.com/").is_err());
}

// ---------------------------------------------------------------------------------------------------------------
// generators

const WORDS: &[&str] = &["parts", "tenders", "portal", "my-co", "deltasteel", "cranes", "sokhna", "orders", "b2b", "suez"];
const TLDS: &[&str] = &["com", "com.eg", "net", "gov.eg", "org", "eg", "io"];
const NOISE: &[&str] = &["\u{200f}", "\u{200e}", "\u{feff}", "\u{200b}", "\u{2066}"];

fn gen_address(seed: u64, hard: bool) -> (String, Result<(String, String), &'static str>, String) {
    let mut r = rng(seed);
    let labels = 1 + r.n(3) as usize;
    let mut host: Vec<String> = (0..labels).map(|_| r.pick(WORDS).to_string()).collect();
    host.push(r.pick(TLDS).to_string());
    let host = host.join(".");
    let mut want_err: Option<&'static str> = None;
    let scheme = *r.pick(&["", "", "https://", "HTTPS://", "Https://", "http://", "HTTP://", "ftp://"]);
    if scheme.to_ascii_lowercase() == "http://" { want_err = Some("not_encrypted"); }
    if scheme == "ftp://" { want_err = Some("not_a_safe_https_address"); }
    let mut shown: String = host.chars().map(|c| if r.yes(20) { c.to_ascii_uppercase() } else { c }).collect();
    let look = r.yes(6);
    if look && shown.contains('e') { shown = shown.replacen('e', "е", 1); want_err = want_err.or(Some("not_a_safe_https_address")); }
    let dot = r.yes(10);
    if dot { shown.push('.'); }
    let port = *r.pick(&["", "", "", ":443", ":8443", ":80"]);
    if port == ":8443" || port == ":80" { want_err = want_err.or(Some("not_a_safe_https_address")); }
    let user = r.yes(5);
    let path = *r.pick(&["", "/", "/orders", "/orders?id=5531", "/ar/tenders/list", "?q=crane", "/track/5531/"]);
    let frag = *r.pick(&["", "", "#top", "#/home"]);
    let space_in_path = r.yes(4) && !path.is_empty() && path != "/";
    let mut path_s = path.to_string();
    if space_in_path { path_s.push_str(" x"); }
    // a scheme-less "user@host" or "host:8443": the scheme is added first, so the same refusals apply
    let mut input = format!("{scheme}{}{shown}{port}{path_s}{frag}", if user { "ali@" } else { "" });
    if user || space_in_path { want_err = want_err.or(Some("not_a_safe_https_address")); }
    let mut pre = String::new();
    if hard {
        let k = r.n(4);
        pre = format!("{}{}", " ".repeat(r.n(3) as usize), if k > 0 { *r.pick(NOISE) } else { "" });
        input = format!("{pre}{input}{}{}", if r.yes(50) { *r.pick(NOISE) } else { "" }, if r.yes(50) { "  " } else { "" });
        if r.yes(30) && input.len() > 12 {
            // an invisible mark in the middle of the host
            let at = pre.len() + scheme.len() + if user { 5 } else { 0 } + 1;
            if input.is_char_boundary(at) { input.insert_str(at, r.pick(NOISE)); }
        }
    }
    let want_path = { let p = path.split('#').next().unwrap(); if p.is_empty() { "/".to_string() } else { p.to_string() } };
    let want = match want_err { Some(e) => Err(e), None => Ok((host.clone(), format!("https://{host}{want_path}"))) };
    let shape = format!("{host}{}{look}{dot}{port}{user}{path}{frag}{space_in_path}{}", scheme, pre.len());
    (input, want, shape)
}

fn check_address(seed: u64, hard: bool, broken: bool) -> Result<String, String> {
    let (input, want, shape) = gen_address(seed, hard);
    let mut got = page_url(&input);
    if broken { if let Ok((h, u)) = &got { got = Ok((h.clone(), u.replacen("https://", "https://www.", 1))); } }
    if got.as_ref().map_err(|e| *e) == want.as_ref().map_err(|e| *e) { Ok(shape) } else { Err(format!("seed {seed}: {input:?} → {got:?}, expected {want:?}")) }
}

fn gen_due(seed: u64) -> (Site, u64, Option<bool>, String) {
    let mut r = rng(seed);
    let watch = r.n(24 * 60) as u32;
    let day = jiff::civil::date(2026, 1, 1).checked_add(jiff::Span::new().days(r.n(365) as i64)).unwrap();
    let tz = jiff::tz::TimeZone::get("Africa/Cairo").unwrap();
    let at = |d: jiff::civil::Date, m: i64| -> u64 {
        // minute m of day d (may be negative / past midnight), Cairo
        let d = d.checked_add(jiff::Span::new().days(m.div_euclid(1440))).unwrap();
        let m = m.rem_euclid(1440);
        tz.to_timestamp(d.at((m / 60) as i8, (m % 60) as i8, 0, 0)).unwrap().as_millisecond() as u64
    };
    let slot = at(day, watch as i64);
    let case = r.n(6);
    let last = match case {
        0 => 0,
        1 => at(day, watch as i64 - 1440 + r.n(1440) as i64), // since yesterday's slot, before today's
        2 => slot + r.n(600_000),                              // already done today
        _ => at(day, watch as i64 - 1440 - r.n(5 * 1440) as i64), // days ago
    };
    let now_off = match r.n(5) { 0 => -(1 + r.n(600) as i64), 1 => 0, 2 => r.n(30) as i64, 3 => 31 + r.n(600) as i64, _ => r.n(2000) as i64 };
    let now_m = watch as i64 + now_off;
    // stay on the same Cairo day so "today's slot" is the generated one
    let now_m = now_m.clamp(0, 1439);
    let now = at(day, now_m).max(last.saturating_add(1)).max(if case == 2 { slot } else { 0 });
    let s = site("a.example.com", Some(watch), last);
    let want = if last == 0 { Some(false) }
        else if now < slot || last >= slot { None }
        else { Some(now - slot > 30 * 60 * 1000) };
    let shape = format!("{case}{}{}{:?}", now_off.signum(), watch / 180, want);
    (s, now, want, shape)
}

fn check_due(seed: u64, _hard: bool, broken: bool) -> Result<String, String> {
    let (s, now, want, shape) = gen_due(seed);
    // broken: the laptop's UTC clock instead of Egypt time (2–3 hours off)
    let now_b = if broken { now + 2 * 3600 * 1000 } else { now };
    let got = due(&s, now_b);
    if got == want { Ok(shape) } else { Err(format!("seed {seed}: watch {:?} last {} now {now}: {got:?}, expected {want:?}", s.watch, s.last_check_ms)) }
}

const LINES: &[&str] = &["Order #{n} · Delivered", "Order #{n} · Processing", "Invoice INV-2026-{n} · {m} EGP", "Tender {n}/2026 · Port Said crane hire",
    "مناقصة رقم {n} لسنة 2026", "Balance", "{m}", "Spare part SKU-{n} · in stock", "Quote request from Delta Steel Co.", "Your messages ({k})",
    "عرض سعر رقم {n} · {m} جنيه", "Shipment {n} · arrives {d} Dec", "Contact us", "Terms and conditions", "Ali Dibiky · Account"];

fn fill(r: &mut R, t: &str, used: &mut std::collections::HashSet<String>) -> String {
    loop {
        let l = t.replace("{n}", &(1000 + r.n(9000)).to_string()).replace("{m}", &format!("{},{:03}", 1 + r.n(900), r.n(1000)))
            .replace("{k}", &(1 + r.n(30)).to_string()).replace("{d}", &(1 + r.n(28)).to_string());
        if used.insert(norm_line(&l)) || !t.contains('{') { return l; }
    }
}

fn east(s: &str) -> String { s.chars().map(|c| if c.is_ascii_digit() { char::from_u32(0x660 + c.to_digit(10).unwrap()).unwrap() } else { c }).collect() }

fn gen_page(seed: u64, hard: bool) -> (Vec<String>, String, Vec<String>, String) {
    let mut r = rng(seed);
    let mut used = std::collections::HashSet::new();
    let n = 5 + r.n(40) as usize;
    let base: Vec<String> = (0..n).map(|_| { let t = *r.pick(LINES); fill(&mut r, t, &mut used) }).collect();
    let clock = |r: &mut R| -> String { match r.n(4) { 0 => format!("Last updated {:02}:{:02}:{:02}", r.n(24), r.n(60), r.n(60)), 1 => format!("{} minutes ago", 1 + r.n(59)),
        2 => format!("{}/12/2026 {:02}:{:02}", 1 + r.n(28), r.n(24), r.n(60)), _ => format!("آخر تحديث منذ {} دقيقة", 1 + r.n(59)) } };
    let mut old = base.clone();
    let mut kinds = String::new();
    if r.yes(70) { old.insert(r.n(old.len() as u64 + 1) as usize, clock(&mut r)); kinds.push('c'); }
    let blank = r.yes(30);
    let old_text = old.join(if blank { "\n\n" } else { "\n" });
    if blank { kinds.push('b'); }
    let old_lines = lines_of(&old_text);
    // the new page: some removed, some moved, some added, the clock moved on
    let mut new: Vec<String> = base.iter().filter(|_| !r.yes(10)).cloned().collect();
    let moves = r.n(3);
    for _ in 0..moves { if new.len() > 1 { let a = r.n(new.len() as u64) as usize; let x = new.remove(a); let b = r.n(new.len() as u64 + 1) as usize; new.insert(b, x); } }
    let adds = r.n(5) as usize;
    let mut added = vec![];
    for _ in 0..adds {
        // a second copy of a line that stays (one that no removed copy can cancel out)
        let cnt = |v: &[String], x: &String| v.iter().filter(|y| norm_line(y) == norm_line(x)).count();
        let l = if r.yes(15) && !new.is_empty() { let x = new[r.n(new.len() as u64) as usize].clone(); if cnt(&new, &x) < cnt(&base, &x) { continue; } kinds.push('d'); x }
            else { let i = r.n(LINES.len() as u64) as usize; let t = LINES[i]; let l = fill(&mut r, t, &mut used); if !t.contains('{') { continue; } kinds.push((b'a' + i as u8) as char); l };
        let at = r.n(new.len() as u64 + 1) as usize;
        new.insert(at, l.clone());
        added.push((at, l));
    }
    if r.yes(70) { new.insert(r.n(new.len() as u64 + 1) as usize, clock(&mut r)); kinds.push('C'); }
    // the expected new lines in page order
    let mut marked: Vec<(String, bool)> = new.iter().map(|l| (l.clone(), false)).collect();
    // expected = the multiset difference new − old (by normal form), in new's order, clocks left out
    let mut have: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for l in &base { *have.entry(norm_line(l)).or_default() += 1; }
    let mut want = vec![];
    for (l, m) in marked.iter_mut() {
        if ticking(l) { continue; }
        let k = norm_line(l);
        match have.get_mut(&k) { Some(c) if *c > 0 => *c -= 1, _ => { *m = true; want.push(l.clone()); } }
    }
    assert_eq!(want.len(), added.len(), "generator: seed {seed}");
    // HARD: the same lines written differently (Eastern digits, extra spaces, invisible marks, tabs)
    let mut shown = new.clone();
    let mut hard_kind = 0;
    if hard {
        hard_kind = 1 + r.n(4);
        for l in shown.iter_mut() {
            if r.yes(40) {
                *l = match hard_kind { 1 => east(l), 2 => format!("  {}\t ", l.replace(' ', "  ")), 3 => format!("{}{l}{}", r.pick(NOISE), r.pick(NOISE)), _ => l.to_lowercase() };
            }
        }
    }
    let new_text = shown.join("\n");
    let shape = format!("{kinds}{}{}{moves}{adds}{hard_kind}{}", n / 10, base.len().saturating_sub(new.len()).min(3), want.len());
    (old_lines, new_text, want, shape)
}

fn check_page(seed: u64, hard: bool, broken: bool) -> Result<String, String> {
    let (old, new_text, want, shape) = gen_page(seed, hard);
    let mut s = site("parts.example.com", Some(540), 1);
    s.lines = old;
    let p = Page { url: "https://parts.example.com/orders".into(), text: new_text.clone(), login_form: false, ..Default::default() };
    let got = if broken {
        // broken: compares the exact text (no cleaning)
        let o: std::collections::HashSet<_> = s.lines.iter().cloned().collect();
        let v: Vec<String> = lines_of(&new_text).into_iter().filter(|l| !o.contains(l)).collect();
        if v.is_empty() { Look::Same } else { Look::Changed(v) }
    } else { s.look(&p, 2) };
    let got_lines: Vec<String> = match &got { Look::Changed(v) => v.iter().map(|l| norm_line(l)).collect(), Look::Same => vec![], _ => return Err(format!("seed {seed}: {got:?}")) };
    let want_n: Vec<String> = want.iter().map(|l| norm_line(l)).collect();
    if got_lines == want_n { Ok(shape) } else { Err(format!("seed {seed}: got {got_lines:?}\nexpected {want_n:?}")) }
}

fn check_notice(seed: u64, hard: bool, broken: bool) -> Result<String, String> {
    let (_, new_text, want, shape) = gen_page(seed, hard);
    let _ = new_text;
    let s = site("parts.example.com", None, 0);
    if want.is_empty() { return if notice(&s, &want, Some("x")).is_none() { Ok(shape) } else { Err(format!("seed {seed}: notice for nothing")) }; }
    let mut r = rng(seed ^ 77);
    let good = format!("{} (on the portal)", want[0]);
    // a made-up number: one digit more than any number on the page
    let bad = format!("{} · {}9", want[0], r.n(10));
    let pick_bad = r.yes(40);
    let ai = if pick_bad { bad.clone() } else { good.clone() };
    let got = notice(&s, &want, Some(&ai)).unwrap();
    let page_nums: String = want.join(" ");
    let bad_off_page = pick_bad && !superapp_desktop_lib::duet_watch::norm(&page_nums).replace(',', "").contains(&superapp_desktop_lib::duet_watch::norm(&bad).replace(',', "").split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).last().unwrap_or("").to_string());
    let expect: String = if pick_bad && bad_off_page { want.iter().take(3).cloned().collect::<Vec<_>>().join(" · ") } else { ai.clone() }.chars().take(160).collect();
    let got_d = if broken { ai.chars().take(160).collect() } else { got.detail.clone() };
    if got_d == expect && got.source == "web" && got.open == s.url { Ok(format!("{shape}{pick_bad}{bad_off_page}")) }
    else { Err(format!("seed {seed}: ai {ai:?} → {got_d:?}, expected {expect:?}")) }
}

fn run(from: u64, n: u64, f: &dyn Fn(u64, bool, bool) -> Result<String, String>) -> (u64, f64, Vec<String>) {
    let mut ok = 0;
    let mut shapes = std::collections::HashSet::new();
    let mut bad = vec![];
    for s in from..from + n {
        match f(s, s % 3 == 0, false) { Ok(sh) => { ok += 1; shapes.insert(sh); } Err(e) => if bad.len() < 5 { bad.push(e) } }
    }
    (ok, shapes.len() as f64 / n as f64, bad)
}

#[test]
fn generators_sample_and_full() {
    let full = std::env::var("SITES_FULL").is_ok();
    let (n, held) = if full { (10_000, 10_000) } else { (2_500, 0) };
    type F = dyn Fn(u64, bool, bool) -> Result<String, String>;
    // shapes: an address and a page have many parts; a check time has only ~150 kinds of moment (the share is reported)
    for (name, f, min_share) in [("addresses", &check_address as &F, 0.6), ("pages", &check_page, 0.6), ("notices", &check_notice, 0.6), ("check times", &check_due, 0.0)] {
        let (ok, share, bad) = run(1, n, f);
        println!("{name}: {ok}/{n} right ({:.2} %), {:.1} % different shapes", ok as f64 * 100.0 / n as f64, share * 100.0);
        assert!(bad.is_empty(), "{name}: {}", bad.join("\n---\n"));
        assert!(share >= min_share, "{name}: only {:.1} % different shapes", share * 100.0);
        if held > 0 {
            let (ok, _, bad) = run(7_000_000_000, held, f);
            println!("{name} held-out: {ok}/{held}");
            assert!(bad.is_empty(), "{name} held-out: {}", bad.join("\n---\n"));
        }
        let caught = (1..500u64).filter(|s| f(*s, *s % 3 == 0, true).is_err()).count();
        println!("{name}: broken version caught in {caught}/499");
        assert!(caught > 50, "{name}: the generator doesn't notice a broken version");
    }
}

// ---------------------------------------------------------------------------------------------------------------
// the browser scripts, run for real in Node with a small stand-in page

const STAND_IN: &str = r#"
const cases = JSON.parse(require('fs').readFileSync(process.argv[2], 'utf8'));
const out = [];
for (const c of cases) {
  const proto = {};
  let clicks = 0, href = null;
  class Input { constructor(type, w) { this.type = type; this._w = w; this._v = ''; this.form = null; }
    getBoundingClientRect() { return { width: this._w, height: this._w ? 20 : 0 }; }
    dispatchEvent(e) { this._events = (this._events || 0) + 1; } }
  Object.defineProperty(Input.prototype, 'value', { get() { return this._v; }, set(v) { this._v = v; }, configurable: true });
  const inputs = c.layout.map(([t, w]) => new Input(t, w));
  const form = { querySelector: () => ({ click: () => clicks++ }), requestSubmit: () => clicks++ };
  inputs.forEach(i => i.form = form);
  const g = { HTMLInputElement: Input, Event: class { constructor(n) { this.n = n; } }, getComputedStyle: () => ({ visibility: 'visible' }),
    document: { querySelectorAll: (q) => q === 'input' ? inputs : inputs.filter(i => i.type === 'password'), body: { innerText: c.text || '' } },
    location: { get href() { return c.page || 'https://parts.example.com/x'; }, set href(v) { href = v; } } };
  const fn = new Function(...Object.keys(g), c.script);
  try { fn(...Object.values(g)); } catch (e) { out.push({ err: String(e) }); continue; }
  out.push({ values: inputs.map(i => i._v), clicks, href });
}
console.log(JSON.stringify(out));
"#;

fn node(cases: &serde_json::Value) -> Option<Vec<serde_json::Value>> {
    let dir = std::env::temp_dir().join(format!("sites_node_{}_{}", std::process::id(), cases.as_array().map(|a| a.len()).unwrap_or(0)));
    std::fs::create_dir_all(&dir).ok()?;
    std::fs::write(dir.join("run.cjs"), STAND_IN).ok()?;
    std::fs::write(dir.join("cases.json"), cases.to_string()).ok()?;
    let o = std::process::Command::new("node").arg(dir.join("run.cjs")).arg(dir.join("cases.json")).output().ok()?;
    let _ = std::fs::remove_dir_all(&dir);
    assert!(o.status.success(), "node: {}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).ok()
}

fn nasty(r: &mut R) -> String {
    const P: &[&str] = &["a", "Z", "9", "\"", "'", "\\", "`", "${x}", "</script>", "\n", "\u{2028}", "\u{2029}", "ب", "😀", " ", "%", "&amp;", "});alert(1);//", "\u{0}"];
    (0..1 + r.n(24)).map(|_| *r.pick(P)).collect()
}

#[test]
fn fill_script_types_exactly_the_saved_values() {
    let full = std::env::var("SITES_FULL").is_ok();
    let n = if full { 10_000 } else { 2_500 };
    let mut cases = vec![];
    let mut want = vec![];
    for seed in 1..=n as u64 {
        let mut r = rng(seed);
        let user = if r.yes(15) { String::new() } else { nasty(&mut r) };
        let pass = nasty(&mut r);
        let press = r.yes(50);
        // the page: maybe a hidden password field first, maybe an email box, maybe no user box, maybe a checkbox between
        let mut layout: Vec<(String, u32)> = vec![];
        if r.yes(30) { layout.push(("text".into(), 100)); } // a search box far before
        if r.yes(20) { layout.push(("password".into(), 0)); } // hidden
        let ut = r.pick(&["text", "email", "tel", "none"]).to_string();
        let user_at = if ut != "none" { layout.push((ut.clone(), 100)); Some(layout.len() - 1) } else { None };
        if r.yes(20) { layout.push(("checkbox".into(), 20)); }
        if r.yes(15) { layout.push(("hidden".into(), 0)); }
        layout.push(("password".into(), 100));
        let pw_at = layout.len() - 1;
        let mut values = vec![String::new(); layout.len()];
        values[pw_at] = pass.clone();
        // the user box is the nearest visible text/email/tel before the password; else the search box (if any)
        let near = user_at.or_else(|| layout[..pw_at].iter().rposition(|(t, w)| *w > 0 && ["text", "email", "tel"].contains(&t.as_str())));
        if let Some(u) = near { if !user.is_empty() { values[u] = user.clone(); } }
        cases.push(serde_json::json!({ "script": fill_script(&user, &pass, press), "layout": layout }));
        want.push(serde_json::json!({ "values": values, "clicks": if press { 1 } else { 0 }, "href": null }));
    }
    let Some(got) = node(&serde_json::Value::Array(cases)) else { panic!("node is needed for this test") };
    let bad: Vec<String> = got.iter().zip(&want).enumerate().filter(|(_, (g, w))| g != w).take(3).map(|(i, (g, w))| format!("case {}: got {g} expected {w}", i + 1)).collect();
    println!("fill script: {}/{n} exact", n - got.iter().zip(&want).filter(|(g, w)| g != w).count());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn read_script_returns_the_page_exactly_once_for_this_check() {
    let n = 600;
    let mut cases = vec![];
    let mut texts = vec![];
    for seed in 1..=n as u64 {
        let mut r = rng(seed);
        let mut text: String = (0..r.n(40)).map(|_| format!("{}\n", nasty(&mut r))).collect();
        if seed % 50 == 0 { text = format!("a{}", "😀".repeat(MAX_TEXT)); } // cut in the middle of an emoji
        let pw = r.yes(30);
        let nonce = format!("{:016x}{:016x}", r.next(), r.next());
        let layout = if pw { vec![("password", 100)] } else { vec![("text", 100)] };
        cases.push(serde_json::json!({ "script": read_script(&nonce), "layout": layout, "text": text, "page": "https://parts.example.com/orders?x=1" }));
        texts.push((text, pw, nonce));
    }
    let got = node(&serde_json::Value::Array(cases)).expect("node is needed for this test");
    for (i, (g, (text, pw, nonce))) in got.iter().zip(&texts).enumerate() {
        let href = g["href"].as_str().unwrap_or_else(|| panic!("case {}: nothing came back: {g}", i + 1));
        let p = read_return(href, nonce).unwrap_or_else(|| panic!("case {}: unreadable", i + 1));
        // what JS kept: the first 60,000 UTF-16 units, a cut emoji shown as �
        let units: Vec<u16> = text.encode_utf16().take(MAX_TEXT).collect();
        let expect = String::from_utf16_lossy(&units);
        assert_eq!(p.text, expect.chars().take(MAX_TEXT).collect::<String>(), "case {}", i + 1);
        assert_eq!(p.login_form, *pw);
        assert_eq!(p.url, "https://parts.example.com/orders?x=1");
        // another check's nonce, or a page faking the address without it, is ignored
        assert!(read_return(href, "0000000000000000ffff").is_none());
    }
    assert!(read_return("https://superapp-return.invalid/short#%7B%7D", "short").is_none());
}

// ---------------------------------------------------------------------------------------------------------------
// the desk: saved passwords go to the secret store only, and come out only for exactly their own https site

#[test]
fn desk_saves_and_forgets_passwords_only_for_their_site() {
    use std::sync::Arc;
    use superapp_desktop_lib::gmail_desk::{MemSecrets, Secrets};
    use superapp_desktop_lib::sites_desk::SitesDesk;
    let dir = std::env::temp_dir().join(format!("sites_desk_{}", std::process::id()));
    let file = dir.join("sites.json");
    let mem = Arc::new(MemSecrets::default());
    let d = SitesDesk::open(Some(file.clone()), mem.clone());
    let a = d.sites.add("parts.example.com/orders", "Supplier portal", Some(540), 1).unwrap();
    let b = d.sites.add("tenders.gov.eg", "Tenders", None, 1).unwrap();
    // nothing saved yet → refused
    assert!(d.password_for("https://parts.example.com/login").is_err());
    d.save_password(&a.id, " ali@co.example ", "pa\"ss</script>word", 5).unwrap();
    assert_eq!(d.password_for("https://parts.example.com/login").unwrap(), ("ali@co.example".into(), "pa\"ss</script>word".into()));
    for wrong in ["https://tenders.gov.eg/", "http://parts.example.com/", "https://parts.example.com.evil.com/", "https://login.parts.example.com/", "https://ali@parts.example.com/"] {
        assert!(d.password_for(wrong).is_err(), "{wrong}");
    }
    // the password is never in the list file
    let on_disk = std::fs::read_to_string(&file).unwrap();
    assert!(!on_disk.contains("pa\\\"ss") && !on_disk.contains("script"), "{on_disk}");
    assert!(d.sites.get(&a.id).unwrap().password_ms == Some(5));
    // reopened (the app restarted): the gate knows the site again from the list
    let d2 = SitesDesk::open(Some(file.clone()), mem.clone());
    assert!(d2.password_for("https://parts.example.com/").is_ok());
    // forget → gone from the store and the gate; removing a site forgets too
    d2.forget_password(&a.id).unwrap();
    assert!(d2.password_for("https://parts.example.com/").is_err());
    assert!(mem.get("SuperApp/site/parts.example.com").is_none());
    d2.save_password(&b.id, "", "x", 6).unwrap();
    d2.remove(&b.id).unwrap();
    assert!(mem.get("SuperApp/site/tenders.gov.eg").is_none());
    assert!(d2.save_password(&a.id, "u", "", 7).is_err());
    // the text coming back is caught only at the return address
    assert!(!d2.caught("https://parts.example.com/"));
    assert!(d2.caught("https://superapp-return.invalid/abc#x"));
    let _ = std::fs::remove_dir_all(dir);
}
