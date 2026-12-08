//! U1 bank line (Ali's OK on the money page, 2026-12-05), with no internet:
//! - Exact cases: English and Arabic snippets, Eastern digits, a table row, the traps.
//! - A generator of bank snippets × traps (buy/sell swapped, another currency's prices, an old price
//!   far from today's rate, a date or a percentage next to the word, a missing sell, a non-bank site),
//!   checked against an independent reference written with whole numbers (thousandths of a pound).
//!   Main 10,000 + held-out 10,000 (ignored; run with `--ignored`) + 2,500 on every run.

use superapp_desktop_lib::money_turn::{bank_line, bank_quote, bank_site};
use superapp_tools::money::{parse_decimal, Frac};

fn f(s: &str) -> Frac { parse_decimal(s).unwrap() }

#[test]
fn english_snippet() {
    let t = "National Bank of Egypt exchange rates. US Dollar Buy 48.45 Sell 48.55 Euro Buy 52.10 Sell 52.30";
    let (b, s) = bank_quote(t, "USD", &f("48.50")).unwrap();
    assert_eq!((b, s), (f("48.45"), f("48.55")));
    let (b, s) = bank_quote(t, "EUR", &f("52.20")).unwrap();
    assert_eq!((b, s), (f("52.10"), f("52.30")));
}

#[test]
fn arabic_snippet_eastern_digits() {
    let t = "أسعار العملات اليوم: الدولار الأمريكي سعر الشراء ٤٨٫٤٥ سعر البيع ٤٨٫٥٥ جنيه";
    assert_eq!(bank_quote(t, "USD", &f("48.50")), Some((f("48.45"), f("48.55"))));
}

#[test]
fn traps_give_nothing() {
    let mid = f("48.50");
    // swapped (buy above sell)
    assert_eq!(bank_quote("USD Buy 48.55 Sell 48.45", "USD", &mid), None);
    // only the euro's prices are there
    assert_eq!(bank_quote("USD rates below. Euro Buy 52.10 Sell 52.30", "USD", &mid), None);
    // an old price from last year
    assert_eq!(bank_quote("US Dollar Buy 30.85 Sell 30.95", "USD", &mid), None);
    // a date and a percentage instead of prices
    assert_eq!(bank_quote("US Dollar buy 05/12/2026 sell 0.25%", "USD", &mid), None);
    // no sell
    assert_eq!(bank_quote("US Dollar buy 48.45", "USD", &mid), None);
    // "53,10": thousands or decimal comma? skipped, never guessed
    assert_eq!(bank_quote("US Dollar buy 48,45 sell 48,55", "USD", &mid), None);
}

#[test]
fn only_bank_sites() {
    assert_eq!(bank_site("https://www.nbe.com.eg/NBE/E/#/EN/ExchangeRates"), Some("nbe.com.eg"));
    assert_eq!(bank_site("https://banquemisr.com/en/rates"), Some("banquemisr.com"));
    assert_eq!(bank_site("https://www.cbe.org.eg/en/economic-research"), Some("cbe.org.eg"));
    assert_eq!(bank_site("https://fakenbe.com.eg/rates"), None);
    assert_eq!(bank_site("https://nbe.com.eg.evil.com/rates"), None);
    assert_eq!(bank_site("https://www.xe.com/currencyconverter"), None);
}

#[test]
fn line_maths() {
    // 5,000 EUR → EGP at the bank: 5,000 × 53.00 … 5,000 × 53.20 (Ali's U1 example)
    let l = bank_line(&f("5000"), "EUR", "EGP", "nbe.com.eg", &f("53.00"), &f("53.20")).unwrap();
    assert_eq!((l.buy.as_str(), l.sell.as_str(), l.low.as_str(), l.high.as_str()), ("53.00", "53.20", "265,000.00", "266,000.00"));
    // 10,000 EGP → USD: 10,000 ÷ 48.55 … 10,000 ÷ 48.45
    let l = bank_line(&f("10000"), "EGP", "USD", "cbe.org.eg", &f("48.45"), &f("48.55")).unwrap();
    assert_eq!((l.low.as_str(), l.high.as_str()), ("205.97", "206.40"));
    // neither side is EGP: no bank line
    assert_eq!(bank_line(&f("100"), "EUR", "SAR", "nbe.com.eg", &f("53"), &f("54")), None);
}

// ---------- generator ----------

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str { xs[self.below(xs.len() as u64) as usize] }
    fn chance(&mut self, p: u64) -> bool { self.below(100) < p }
}
fn seed(s: u64) -> R { R(s.wrapping_mul(0x9E3779B97F4A7C15) | 1) }

/// (code, English names, Arabic names, mid in thousandths of a pound)
const CUR: &[(&str, &[&str], &[&str], i64)] = &[
    ("USD", &["US Dollar", "USD", "dollar"], &["الدولار الأمريكي", "دولار", "USD"], 48_502),
    ("EUR", &["Euro", "EUR"], &["اليورو", "يورو", "EUR"], 53_110),
    ("SAR", &["Saudi Riyal", "SAR"], &["الريال السعودي", "ريال سعودي", "SAR"], 12_934),
    ("AED", &["UAE Dirham", "AED"], &["الدرهم الإماراتي", "درهم", "AED"], 13_207),
    ("GBP", &["British Pound", "GBP", "sterling"], &["الجنيه الإسترليني", "استرليني", "GBP"], 61_442),
    ("KWD", &["Kuwaiti Dinar", "KWD"], &["الدينار الكويتي", "KWD"], 157_930),
];

fn th(x: i64) -> String { format!("{}.{:02}", x / 1000, (x % 1000) / 10) } // shown with 2 decimals (whole hundredths)
fn eastern(s: &str) -> String { s.chars().map(|c| if c.is_ascii_digit() { char::from_u32(0x0660 + (c as u32 - '0' as u32)).unwrap() } else if c == '.' { '\u{066B}' } else { c }).collect() }

#[derive(Debug, Clone, Copy, PartialEq)]
enum Trap { None, Swapped, OtherOnly, Old, DateWord, NoSell, Comma }

/// One snippet and the reference answer (buy, sell in hundredths), or None when it must be refused.
fn case(r: &mut R, hard: bool) -> (String, &'static str, i64, Option<(i64, i64)>, Trap) {
    let i = r.below(CUR.len() as u64) as usize;
    let (code, en, ar, mid) = CUR[i];
    let ar_side = r.chance(50);
    // the bank's buy: up to 1.5 % under mid, rounded to hundredths; spread 0–1 %
    let buy = (mid - (mid * r.below(150) as i64) / 10_000) / 10 * 10;
    let sell = (buy + (buy * r.below(100) as i64) / 10_000) / 10 * 10;
    let trap = match r.below(10) { 0 => Trap::Swapped, 1 => Trap::OtherOnly, 2 => Trap::Old, 3 => Trap::DateWord, 4 => Trap::NoSell, 5 if hard => Trap::Comma, _ => Trap::None };
    let (b_txt, s_txt) = match trap { Trap::Swapped if sell != buy => (th(sell), th(buy)), Trap::Old => (th(buy * 64 / 100), th(sell * 64 / 100)), Trap::Comma => (th(buy).replace('.', ","), th(sell).replace('.', ",")), _ => (th(buy), th(sell)) };
    let (b_txt, s_txt) = if ar_side && hard && r.chance(50) { (eastern(&b_txt), eastern(&s_txt)) } else { (b_txt, s_txt) };
    let name = if ar_side { r.pick(ar) } else { r.pick(en) };
    let (bw, sw) = if ar_side { (r.pick(&["سعر الشراء", "شراء", "الشراء:"]), r.pick(&["سعر البيع", "بيع", "البيع:"])) } else { (r.pick(&["Buy", "buy:", "Buying", "Purchase"]), r.pick(&["Sell", "sell:", "Selling", "Sale"])) };
    let sell_part = match trap { Trap::NoSell => String::new(), Trap::DateWord => format!(" {sw} 0.25%"), _ => format!(" {sw} {s_txt}") };
    let buy_part = match trap { Trap::DateWord => format!("{bw} 05/12/2026"), _ => format!("{bw} {b_txt}") };
    let mine = format!("{name} {buy_part}{sell_part}");
    // another currency's prices, before or after (its own names and own prices)
    let j = (i + 1 + r.below(CUR.len() as u64 - 1) as usize) % CUR.len();
    let (_, en2, ar2, mid2) = CUR[j];
    let other = format!("{} {} {} {} {}", if ar_side { ar2[0] } else { en2[0] }, if ar_side { "شراء" } else { "Buy" }, th(mid2 - 30), if ar_side { "بيع" } else { "Sell" }, th(mid2 + 30));
    let head = if ar_side { r.pick(&["أسعار العملات في البنك الأهلي المصري اليوم", "سعر الصرف", ""]) } else { r.pick(&["Exchange rates today at the bank", "Foreign currency rates", ""]) };
    let text = match trap {
        Trap::OtherOnly => format!("{head} {code} rates updated. {other}"),
        _ if r.chance(50) => format!("{head} {mine} {other}"),
        _ => format!("{head} {other} {mine}"),
    };
    let ok = matches!(trap, Trap::None) || (trap == Trap::Swapped && sell == buy);
    // "OtherOnly" still names our code first; its window then holds the other currency's name → refused
    (text, code, mid, ok.then_some((buy / 10, sell / 10)), trap)
}

fn hundredths(x: &Frac) -> i64 {
    let v = x.mul(&Frac { n: 100.into(), d: 1.into() });
    (v.n / v.d).try_into().unwrap()
}

fn run(from: u64, n: u64, hard: bool) -> (u64, Vec<String>) {
    let mut pass = 0;
    let mut bad = vec![];
    for s in from..from + n {
        let mut r = seed(s);
        let (text, code, mid, want, trap) = case(&mut r, hard);
        let midf = Frac { n: mid.into(), d: 1000.into() };
        let got = bank_quote(&text, code, &midf).map(|(b, s)| (hundredths(&b), hundredths(&s)));
        if got == want { pass += 1 } else if bad.len() < 5 { bad.push(format!("seed {s} {trap:?} {code}: {text} → got {got:?} want {want:?}")); }
    }
    (pass, bad)
}

#[test]
fn generator_sample() {
    for hard in [false, true] {
        let (p, bad) = run(1, 2_500, hard);
        println!("bank sample hard={hard}: {p}/2500");
        assert!(bad.is_empty(), "{bad:#?}");
    }
}

#[test]
#[ignore]
fn generator_main_and_held_out() {
    for (from, label) in [(10_000, "main"), (900_000, "held-out")] {
        for hard in [false, true] {
            let (p, bad) = run(from, 10_000, hard);
            println!("bank {label} hard={hard}: {p}/10000");
            assert!(bad.is_empty(), "{bad:#?}");
        }
    }
}

/// The line's maths against whole-number arithmetic (hundredths, half-up), 10,000 amounts.
#[test]
fn line_maths_generator() {
    let mut r = seed(77);
    for _ in 0..10_000 {
        let amt = 1 + r.below(2_000_000) as i64; // whole units
        let buy = 1000 + r.below(20_000) as i64; // hundredths
        let sell = buy + r.below(50) as i64;
        let (b, s) = (Frac { n: buy.into(), d: 100.into() }, Frac { n: sell.into(), d: 100.into() });
        let to_egp = r.chance(50);
        let l = if to_egp { bank_line(&f(&amt.to_string()), "USD", "EGP", "nbe.com.eg", &b, &s) } else { bank_line(&f(&amt.to_string()), "EGP", "USD", "nbe.com.eg", &b, &s) }.unwrap();
        let half_up = |num: i128, den: i128| (2 * num + den) / (2 * den); // hundredths
        let (lo, hi) = if to_egp { (amt as i128 * buy as i128, amt as i128 * sell as i128) } else { (half_up(amt as i128 * 10_000, sell as i128), half_up(amt as i128 * 10_000, buy as i128)) };
        let show = |h: i128| { let w = (h / 100).to_string(); let mut g = String::new(); for (k, c) in w.chars().enumerate() { if k > 0 && (w.len() - k).is_multiple_of(3) { g.push(','); } g.push(c); } format!("{g}.{:02}", h % 100) };
        assert_eq!((l.low.clone(), l.high.clone()), (show(lo), show(hi)), "amt {amt} buy {buy} sell {sell} to_egp {to_egp}");
    }
}

// ---------- the whole search, with a fake internet ----------

use std::sync::Mutex;
use superapp_desktop_lib::money_turn::find_bank;
use superapp_engine::freesearch::{Got, Web};

struct FakeWeb { hits: Vec<(&'static str, &'static str)>, pages: Vec<(&'static str, &'static str)>, sent: Mutex<Vec<String>> }
impl Web for FakeWeb {
    fn get(&self, url: &str) -> Result<Got, String> {
        self.sent.lock().unwrap().push(url.to_string());
        let ok = |b: String| Ok(Got { status: 200, content_type: "text/html".into(), body: b });
        if url.starts_with("https://html.duckduckgo.com") {
            let body: String = self.hits.iter().map(|(u, snip)| format!("<div class=\"result results_links web-result \"><h2><a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg={}\">Exchange rates</a></h2><a class=\"result__snippet\">{snip}</a></div>", superapp_engine::websearch::encode(u))).collect();
            return ok(if body.is_empty() { "<p>No results.</p>".into() } else { body });
        }
        if let Some((_, p)) = self.pages.iter().find(|(u, _)| *u == url) { return ok(format!("<html><body>{p}</body></html>")); }
        Ok(Got { status: 404, content_type: String::new(), body: String::new() })
    }
}

#[test]
fn search_uses_only_banks_and_sends_only_codes() {
    let web = FakeWeb {
        hits: vec![
            ("https://www.some-forum.com/usd", "US Dollar Buy 48.40 Sell 48.60"), // not a bank: ignored
            ("https://www.nbe.com.eg/NBE/E/rates", "National Bank of Egypt US Dollar Buy 48.45 Sell 48.55"),
        ],
        pages: vec![], sent: Mutex::new(vec![]),
    };
    let got = find_bank(&web, "USD", &f("48.50")).unwrap();
    assert_eq!(got, ("nbe.com.eg".to_string(), f("48.45"), f("48.55")));
    for u in web.sent.lock().unwrap().iter() { assert!(!u.contains("5000") && !u.contains("1500"), "amount sent: {u}"); }
}

#[test]
fn search_opens_bank_page_when_snippet_has_no_prices() {
    let web = FakeWeb {
        hits: vec![("https://www.banquemisr.com/en/rates", "Banque Misr foreign exchange rates")],
        pages: vec![("https://www.banquemisr.com/en/rates", "<table><tr><td>Euro</td><td>Buy 53.05</td><td>Sell 53.25</td></tr></table>")],
        sent: Mutex::new(vec![]),
    };
    assert_eq!(find_bank(&web, "EUR", &f("53.11")), Some(("banquemisr.com".to_string(), f("53.05"), f("53.25"))));
    // only a forum → nothing, never its numbers
    let web = FakeWeb { hits: vec![("https://forum.example.com/x", "Euro Buy 53.05 Sell 53.25")], pages: vec![], sent: Mutex::new(vec![]) };
    assert_eq!(find_bank(&web, "EUR", &f("53.11")), None);
}
