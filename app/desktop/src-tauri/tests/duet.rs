//! The assistant that writes first (Ali's DU-U1…U9, 2026-12-12): exact cases, then generators of 10,000 sheets and
//! 10,000 file names (plus held-out seeds) that check the exact invoice, money, days late, paper and days left.
//! DUET_FULL=1 runs 10,000 + 10,000 held-out; the normal run keeps a 2,500 sample above its mark.

use serde_json::{json, Value};
use superapp_desktop_lib::duet::{egypt, Answered, Duet, New, Offer, Quiet, DAY_MS, HOUR_MS};
use superapp_desktop_lib::duet_watch::{date, late_invoices, money, money_text, paper};

fn cairo(y: i16, m: i8, d: i8, h: i8, mi: i8) -> u64 {
    let tz = jiff::tz::TimeZone::get("Africa/Cairo").unwrap();
    tz.to_timestamp(jiff::civil::date(y, m, d).at(h, mi, 0, 0)).unwrap().as_millisecond() as u64
}
fn d(y: i16, m: i8, dd: i8) -> jiff::civil::Date { jiff::civil::date(y, m, dd) }

fn new(key: &str, kind: &str, who: &str) -> New {
    New { source: "excel".into(), key: key.into(), kind: kind.into(), who: who.into(), title: "t".into(), detail: "x".into(), open: "f.xlsx".into(),
        days: Some(9), urgent: false, prepared: None }
}

#[test]
fn quiet_times_egypt() {
    let q = Quiet::default();
    // Friday 11 Dec 2026 (winter, UTC+2)
    assert!(!q.is_quiet(cairo(2026, 12, 11, 8, 2)));
    assert!(q.is_quiet(cairo(2026, 12, 11, 11, 30)));
    assert!(q.is_quiet(cairo(2026, 12, 11, 13, 29)));
    assert!(!q.is_quiet(cairo(2026, 12, 11, 13, 30)));
    assert!(q.is_quiet(cairo(2026, 12, 11, 23, 0)));
    assert!(q.is_quiet(cairo(2026, 12, 12, 6, 59)));
    assert!(!q.is_quiet(cairo(2026, 12, 12, 7, 0)));
    // Saturday at noon is not quiet
    assert!(!q.is_quiet(cairo(2026, 12, 12, 12, 0)));
    // summer time (UTC+3): Friday 10 Jul 2026 12:00 Cairo = 09:00 UTC
    assert!(q.is_quiet(cairo(2026, 7, 10, 12, 0)));
    assert_eq!(egypt(cairo(2026, 7, 10, 12, 0)).1, 12 * 60);
    // next open: from Friday 23:30 → Saturday 07:00; from Friday 12:00 → 13:30
    assert_eq!(q.next_open(cairo(2026, 12, 11, 23, 30)), cairo(2026, 12, 12, 7, 0));
    assert_eq!(q.next_open(cairo(2026, 12, 11, 12, 0)), cairo(2026, 12, 11, 13, 30));
    assert_eq!(q.next_open(cairo(2026, 12, 12, 3, 0)), cairo(2026, 12, 12, 7, 0));
    // the night that crosses into summer time (Fri 24 Apr 2026 00:00 → 01:00)
    assert_eq!(q.next_open(cairo(2026, 4, 23, 23, 30)), cairo(2026, 4, 24, 7, 0));
    let off = Quiet { on: false, ..Quiet::default() };
    assert!(!off.is_quiet(cairo(2026, 12, 11, 23, 30)));
}

#[test]
fn told_once_held_in_quiet_and_shown_together() {
    let du = Duet::open(None);
    let night = cairo(2026, 12, 11, 23, 30);
    let a = du.offer(new("k1", "late_invoice", "Delta Steel Co."), night);
    let b = du.offer(new("k2", "paper_ending", ""), night + 60_000);
    assert!(matches!(a, Offer::Held(_)) && matches!(b, Offer::Held(_)));
    assert_eq!(du.offer(new("k1", "late_invoice", "Delta Steel Co."), night + 120_000), Offer::Again);
    // an urgent one still comes in the quiet time
    let mut u = new("k3", "rfq", "Nile Build");
    u.urgent = true;
    assert!(matches!(du.offer(u, night), Offer::Told(_)));
    assert_eq!(du.needs_you().len(), 1);
    // at 06:59 nothing yet; at 07:00 the two held ones together
    assert!(du.tick(cairo(2026, 12, 12, 6, 59)).is_empty());
    let shown = du.tick(cairo(2026, 12, 12, 7, 0));
    assert_eq!(shown.len(), 2);
    assert_eq!(du.needs_you().len(), 3);
    assert!(du.needs_you()[0].new.urgent, "urgent first");
    // a source Ali didn't tick is not read; the whole assistant off
    du.set(None, Some(("files", false)), None).unwrap();
    let mut f = new("k4", "paper_ending", "");
    f.source = "files".into();
    assert_eq!(du.offer(f.clone(), cairo(2026, 12, 12, 9, 0)), Offer::SourceOff);
    du.set(Some(false), Some(("files", true)), None).unwrap();
    assert_eq!(du.offer(f, cairo(2026, 12, 12, 9, 0)), Offer::Off);
}

#[test]
fn answers_prepared_later_stop_and_rules() {
    let du = Duet::open(None);
    let t0 = cairo(2026, 12, 12, 9, 0);
    let mut n = new("inv1", "late_invoice", "Delta Steel Co.");
    n.prepared = Some(superapp_desktop_lib::duet::Prepared { kind: "mail".into(), title: "Reminder".into(), detail: "To: x".into(), payload: json!({"to": "x"}) });
    let Offer::Told(id) = du.offer(n, t0) else { panic!() };
    // Do it gives back the prepared step (it then waits for Ali's Yes elsewhere); a second answer changes nothing
    assert!(matches!(du.answer(&id, "do", t0 + 60_000).unwrap(), Answered::Prepared(_)));
    assert_eq!(du.answer(&id, "do", t0 + 120_000), Err("already_answered"));
    // Not now: back in 4 hours
    let Offer::Told(id2) = du.offer(new("inv2", "late_invoice", "Nile Build"), t0) else { panic!() };
    assert_eq!(du.answer(&id2, "later", t0).unwrap(), Answered::Later(t0 + 4 * HOUR_MS));
    assert!(du.needs_you().iter().all(|x| x.id != id2));
    assert_eq!(du.tick(t0 + 4 * HOUR_MS), vec![id2.clone()]);
    // Stop telling me this: Ali's rule, in plain words; the same kind from the same client is not told again
    let Answered::Stopped(r) = du.answer(&id2, "stop", t0 + 5 * HOUR_MS).unwrap() else { panic!() };
    assert_eq!(r.words, "Don't tell me about late invoices from Nile Build");
    assert!(matches!(du.offer(new("inv3", "late_invoice", "  nile\u{200f} BUILD "), t0 + 6 * HOUR_MS), Offer::Muted(_)));
    assert!(matches!(du.offer(new("inv4", "late_invoice", "Other Co"), t0 + 6 * HOUR_MS), Offer::Told(_)));
    // Ali's own day rule: late invoices only after 7 days
    du.add_rule("excel", "late_invoice", "", "min_days", 7, "Late invoices only after 7 days", t0).unwrap();
    let mut early = new("inv5", "late_invoice", "Third Co");
    early.days = Some(3);
    assert!(matches!(du.offer(early.clone(), t0 + 7 * HOUR_MS), Offer::Muted(_)));
    early.days = Some(7);
    assert!(matches!(du.offer(early, t0 + 8 * HOUR_MS), Offer::Told(_)), "offered again later with more days");
    assert_eq!(du.add_rule("excel", "", "", "explode", 0, "x", t0).unwrap_err(), "bad_effect");
}

#[test]
fn learns_visible_rules_and_forgets_on_remove() {
    let du = Duet::open(None);
    // quiet times off here: this test is about learning (49-hour steps land on Friday prayer time otherwise)
    du.set(None, None, Some(Quiet { on: false, ..Quiet::default() })).unwrap();
    let mut t = cairo(2026, 12, 12, 9, 0);
    // five supplier notices ignored (not opened for 48 h) → learned: once a day, with its reason
    for i in 0..5 {
        let mut n = new(&format!("s{i}"), "web_change", "Supplier portal");
        n.source = "web".into();
        let o = du.offer(n, t); assert!(matches!(o, Offer::Told(_)), "{i} {o:?} {:?}", du.state().rules);
        t += 49 * HOUR_MS;
        du.tick(t);
    }
    let st = du.state();
    let r = st.rules.iter().find(|r| r.by == "learned").expect("learned");
    assert_eq!((r.effect.as_str(), r.why.as_str()), ("daily", "you opened 0 of the last 5"));
    assert_eq!(r.words, "Tell me about website changes from supplier portal once a day");
    // the next one waits for the morning
    let mut n = new("s9", "web_change", "Supplier portal");
    n.source = "web".into();
    let at = cairo(2026, 12, 25, 15, 0);
    assert!(matches!(du.offer(n, at), Offer::Held(_)));
    assert_eq!(du.state().notices.last().unwrap().at_ms, cairo(2026, 12, 26, 7, 0));
    // Ali removes it: gone, and never learned again from the same ignoring
    du.rule(&r.id, false).unwrap();
    let mut t2 = cairo(2026, 12, 27, 9, 0);
    for i in 0..6 {
        let mut n = new(&format!("z{i}"), "web_change", "Supplier portal");
        n.source = "web".into();
        du.offer(n, t2);
        t2 += 49 * HOUR_MS;
        du.tick(t2);
    }
    assert!(du.state().rules.iter().all(|r| r.by != "learned"));
    // four answered within an hour → learned urgent
    let du = Duet::open(None);
    let mut t = cairo(2026, 12, 13, 9, 0);
    for i in 0..4 {
        let Offer::Told(id) = du.offer(new(&format!("q{i}"), "rfq", "Nile Build"), t) else { panic!() };
        du.answer(&id, "do", t + 20 * 60_000).unwrap();
        t += DAY_MS;
        du.tick(t);
    }
    let st = du.state();
    let r = st.rules.iter().find(|r| r.by == "learned").expect("urgent learned");
    assert_eq!((r.effect.as_str(), r.why.as_str(), r.words.as_str()), ("urgent", "you answered 4 of 4 within an hour", "Price requests from nile build: urgent"));
    // urgent now comes even at night
    assert!(matches!(du.offer(new("q9", "rfq", "Nile Build"), cairo(2026, 12, 20, 0, 30)), Offer::Told(_)));
    du.rule(&r.id, true).unwrap();
    assert!(du.state().rules[0].kept);
}

#[test]
fn kept_on_disk() {
    let dir = std::env::temp_dir().join(format!("duet_{}", std::process::id()));
    let f = dir.join("duet.json");
    let du = Duet::open(Some(f.clone()));
    du.offer(new("k1", "late_invoice", "A"), cairo(2026, 12, 12, 9, 0));
    du.add_rule("", "", "", "mute", 0, "Don't tell me about newsletters", 1).unwrap();
    let again = Duet::open(Some(f));
    assert_eq!(again.state().notices.len(), 1);
    assert_eq!(again.state().rules.len(), 1);
    assert_eq!(again.offer(new("k1", "late_invoice", "A"), cairo(2026, 12, 12, 10, 0)), Offer::Again);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn exact_money_dates_invoices_papers() {
    assert_eq!(money("48,450"), Some(4_845_000));
    assert_eq!(money("ج.م 48,450.00"), Some(4_845_000));
    assert_eq!(money("٤٨٬٤٥٠ ج.م"), Some(4_845_000));
    assert_eq!(money("EGP 1,234.5"), Some(123_450));
    assert_eq!(money("48,45"), None);
    assert_eq!(money("—"), None);
    assert_eq!(money_text(4_845_000), "48,450");
    assert_eq!(money_text(123_450), "1,234.50");
    assert_eq!(date("2/12/2026"), Some(d(2026, 12, 2)));
    assert_eq!(date("2026-12-02 00:00:00"), Some(d(2026, 12, 2)));
    assert_eq!(date("٢ ديسمبر ٢٠٢٦"), Some(d(2026, 12, 2)));
    assert_eq!(date("Dec 2, 2026"), Some(d(2026, 12, 2)));
    assert_eq!(date("31/2/2026"), None);
    let sheet = json!({ "file": "Invoices 2026.xlsx", "sheet": "Dec", "rows": [
        [["A1", "Invoices December"]],
        [["A3", "Invoice No"], ["B3", "Client"], ["C3", "Invoice date"], ["D3", "Net"], ["E3", "VAT 14%"], ["F3", "Total"], ["G3", "Due date"], ["H3", "Status"]],
        [["A4", "INV-2026-0212"], ["B4", "Delta Steel Co."], ["C4", "2026-11-02"], ["D4", "42,500"], ["E4", "5,950"], ["F4", "48,450"], ["G4", "2026-12-02"], ["H4", "Unpaid"]],
        [["A5", "INV-2026-0213"], ["B5", "Nile Build"], ["C4", "2026-11-03"], ["D5", "10,000"], ["E5", "1,400"], ["F5", "11,400"], ["G5", "2026-12-01"], ["H5", "Paid"]],
        [["A6", "INV-2026-0214"], ["B6", "Sokhna Port"], ["D6", "10,000"], ["E6", "1,400"], ["F6", "11,500"], ["G6", "5/12/2026"]],
        [["A7", "INV-2026-0215"], ["B7", "Later Co"], ["D7", "10,000"], ["E7", "1,400"], ["F7", "11,400"], ["G7", "2026-12-20"]],
    ]});
    let v = late_invoices(&sheet, d(2026, 12, 11));
    assert_eq!(v.len(), 2, "{v:#?}");
    assert_eq!(v[0].title, "Delta Steel Co. hasn't paid");
    assert_eq!(v[0].detail, "Invoice INV-2026-0212 · 48,450 EGP (42,500 + VAT 5,950) · 9 days late (due 2 Dec)");
    assert_eq!(v[0].open, "Invoices 2026.xlsx · Dec · G4");
    assert_eq!(v[1].detail, "Invoice INV-2026-0214 · 11,500 EGP — the sums don't add up: 10,000 + VAT 1,400 = 11,400 · 6 days late (due 5 Dec)");
    let arabic = json!({ "file": "فواتير.xlsx", "sheet": "Sheet1", "rows": [
        [["A1", "رقم الفاتورة"], ["B1", "العميل"], ["C1", "الإجمالي"], ["D1", "تاريخ الاستحقاق"], ["E1", "الحالة"]],
        [["A2", "٢١٢"], ["B2", "دلتا ستيل"], ["C2", "٤٨٬٤٥٠"], ["D2", "٢/١٢/٢٠٢٦"], ["E2", "غير مدفوع"]],
        [["A3", "٢١٣"], ["B3", "النيل"], ["C3", "١٠٠٠"], ["D3", "١/١٢/٢٠٢٦"], ["E3", "مدفوع"]],
    ]});
    let v = late_invoices(&arabic, d(2026, 12, 11));
    assert_eq!(v.len(), 1);
    assert_eq!((v[0].who.as_str(), v[0].days), ("دلتا ستيل", Some(9)));
    let p = paper("Papers/Insurance/Insurance LTM 1100 until 18-12-2026.pdf", d(2026, 12, 11)).unwrap();
    assert_eq!((p.title.as_str(), p.days, p.urgent), ("Insurance ends in 7 days", Some(7), false));
    assert_eq!(p.detail, "Insurance LTM 1100 until 18-12-2026.pdf · ends 18 Dec 2026");
    assert!(paper("Papers/رخصة الونش تنتهي ٢٠٢٦-١٢-٠٥.pdf", d(2026, 12, 11)).unwrap().urgent);
    assert!(paper("Photos/Sokhna 2026-12-18.jpg", d(2026, 12, 11)).is_none(), "not a paper");
    assert!(paper("Insurance until 2027-06-01.pdf", d(2026, 12, 11)).is_none(), "far");
}

// ---------- generators ----------

struct R(u64);
impl R {
    fn new(seed: u64) -> Self { let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03); for _ in 0..4 { r.n(2); } r }
    fn n(&mut self, k: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 % k as u64) as usize }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.n(v.len())] }
    fn yes(&mut self, pct: usize) -> bool { self.n(100) < pct }
}

const EAST: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];
fn east(s: &str) -> String { s.chars().map(|c| c.to_digit(10).map(|d| EAST[d as usize]).unwrap_or(c)).collect() }
const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTH: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MON_AR: [&str; 12] = ["يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس", "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر"];

fn write_date(r: &mut R, x: jiff::civil::Date, hard: bool) -> (String, usize) {
    let (y, m, dd) = (x.year(), x.month() as usize, x.day());
    let f = r.n(9);
    let s = match f {
        0 => format!("{y:04}-{m:02}-{dd:02}"),
        1 => format!("{y:04}-{m:02}-{dd:02} 00:00:00"),
        2 => format!("{dd}/{m}/{y}"),
        3 => format!("{dd:02}-{m:02}-{}", y % 100),
        4 => format!("{dd}.{m}.{y}"),
        5 => format!("{dd} {} {y}", MON[m - 1]),
        6 => format!("{} {dd}, {y}", MONTH[m - 1]),
        7 => format!("{dd} {} {y}", MON_AR[m - 1]),
        _ => format!("{dd:02}/{m:02}/{y}"),
    };
    let s = if hard && r.yes(40) { east(&s) } else { s };
    (s, f)
}
fn write_money(r: &mut R, p: i64, hard: bool) -> (String, usize) {
    let t = money_text(p);
    let f = r.n(6);
    let s = match f {
        0 => t.clone(),
        1 => t.replace(',', ""),
        2 => if p % 100 == 0 { format!("{t}.00") } else { t.clone() },
        3 => format!("EGP {t}"),
        4 => format!("{t} EGP"),
        _ => format!("{t} ج.م"),
    };
    let s = if hard && r.yes(35) { east(&s).replace(',', "٬") } else { s };
    (s, f)
}
fn mess(r: &mut R, s: &str, hard: bool) -> String {
    if !hard { return s.to_string(); }
    match r.n(5) { 0 => format!("  {s} "), 1 => format!("{s}\u{200f}"), 2 => format!("\u{200e}{s}"), 3 => s.replace(' ', "\u{a0}"), _ => s.to_string() }
}

struct Inv { no: String, client: String, total: i64, late: i64, adds_up: bool }

/// One generated sheet and the exact late invoices expected in it, plus its "shape" (for the share of different ones).
fn gen_sheet(seed: u64, hard: bool) -> (Value, jiff::civil::Date, Vec<Inv>, String) {
    let mut r = R::new(seed);
    let today = d(2026, 1, 1).checked_add(jiff::Span::new().days(r.n(900) as i64)).unwrap();
    let ar = r.yes(35);
    let heads_inv = if ar { ["رقم الفاتورة", "الفاتورة", "رقم الفاتورة:"] } else { ["Invoice No", "Invoice #", "INVOICE"] };
    let heads_client = if ar { ["العميل", "عميل", "الشركة"] } else { ["Client", "Customer", "Client name"] };
    let heads_total = if ar { ["الإجمالي", "المبلغ", "الإجمالي شامل الضريبة"] } else { ["Total", "Amount", "Total with VAT"] };
    let heads_net = if ar { ["الصافي", "قبل الضريبة", "الصافي"] } else { ["Net", "Before VAT", "Subtotal"] };
    let heads_vat = if ar { ["الضريبة", "ضريبة 14%", "الضريبة"] } else { ["VAT", "VAT 14%", "Tax"] };
    let heads_due = if ar { ["تاريخ الاستحقاق", "الاستحقاق", "موعد السداد"] } else { ["Due date", "Due", "Pay by"] };
    let heads_paid = if ar { ["الحالة", "السداد", "مدفوع"] } else { ["Status", "Paid", "Payment"] };
    let with_vat = r.yes(60);
    let with_paid = r.yes(75);
    let with_extra = r.yes(40);
    let mut cols: Vec<&str> = vec!["inv", "client", "total", "due"];
    if with_vat { cols.push("net"); cols.push("vat"); }
    if with_paid { cols.push("paid"); }
    if with_extra { cols.push("extra"); }
    // shuffle the columns
    for i in (1..cols.len()).rev() { let j = r.n(i + 1); cols.swap(i, j); }
    let letters = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];
    let title_rows = r.n(3);
    let mut rows: Vec<Value> = vec![];
    for t in 0..title_rows { if t == 0 { rows.push(json!([["A1", if ar { "فواتير ديسمبر" } else { "Invoices" }]])); } }
    let hr = title_rows + 1;
    let head: Vec<Value> = cols.iter().enumerate().map(|(i, c)| {
        let h = match *c {
            "inv" => *r.pick(&heads_inv), "client" => *r.pick(&heads_client), "total" => *r.pick(&heads_total), "due" => *r.pick(&heads_due),
            "net" => *r.pick(&heads_net), "vat" => *r.pick(&heads_vat), "paid" => *r.pick(&heads_paid), _ => if ar { "تاريخ الفاتورة" } else { "Invoice date" },
        };
        json!([format!("{}{hr}", letters[i]), mess(&mut r, h, hard)])
    }).collect();
    rows.push(json!(head));
    let clients = ["Delta Steel Co.", "Nile Build", "Sokhna Port Co.", "Elsewedy", "Orascom", "دلتا ستيل", "النيل للمقاولات", "Port Said Works"];
    let n = 1 + r.n(9);
    let mut want = vec![];
    let mut fmt_d = vec![];
    let mut fmt_m = vec![];
    for k in 0..n {
        let row = hr + 1 + k;
        let no = format!("INV-{}-{:04}", today.year(), 100 + k * 7 + r.n(5));
        let client = r.pick(&clients).to_string();
        let net = (1 + r.n(400) as i64) * 500 * 100;
        let vat = net * 14 / 100;
        let adds_up = !with_vat || !r.yes(12);
        let total = if adds_up { net + vat } else { net + vat + 100 * 100 };
        let due = today.checked_add(jiff::Span::new().days(r.n(70) as i64 - 40)).unwrap();
        let late = (today - due).get_days() as i64;
        let paid_state = if with_paid { r.n(4) } else { 9 }; // 0 paid word, 1 paid date, 2 unpaid word, 3 empty
        let paid = match paid_state { 0 | 1 => true, _ => false };
        let mut cells = vec![];
        for (i, c) in cols.iter().enumerate() {
            let at = format!("{}{row}", letters[i]);
            let v: Option<String> = match *c {
                "inv" => Some(no.clone()),
                "client" => Some(mess(&mut r, &client, hard)),
                "total" => { let (s, f) = write_money(&mut r, total, hard); fmt_m.push(f); Some(s) }
                "net" => Some(write_money(&mut r, net, hard).0),
                "vat" => Some(write_money(&mut r, vat, hard).0),
                "due" => { let (s, f) = write_date(&mut r, due, hard); fmt_d.push(f); Some(mess(&mut r, &s, hard)) }
                "paid" => match paid_state {
                    0 => { let w = r.pick(&["Paid", "PAID", "paid", "Yes", "✓", "مدفوع", "تم", "مسدد", "Paid on 3/1"]).to_string(); Some(mess(&mut r, &w, hard)) }
                    1 => Some(write_date(&mut r, due, false).0),
                    2 => { let w = r.pick(&["Unpaid", "Not paid", "Pending", "No", "غير مدفوع", "لا"]).to_string(); Some(mess(&mut r, &w, hard)) }
                    _ => None,
                },
                _ => Some(write_date(&mut r, due.checked_sub(jiff::Span::new().days(30)).unwrap(), false).0),
            };
            if let Some(v) = v { cells.push(json!([at, v])); }
        }
        rows.push(json!(cells));
        if late > 0 && !paid { want.push(Inv { no, client, total, late, adds_up }); }
    }
    let shape = format!("{ar}{with_vat}{with_paid}{with_extra}{title_rows}{:?}{:?}{}", fmt_d.first(), fmt_m.first(), cols.join(","));
    (json!({ "file": "Invoices.xlsx", "sheet": "S", "rows": rows }), today, want, shape)
}

fn check_sheet(seed: u64, hard: bool, broken: bool) -> Result<String, String> {
    let (sheet, today, want, shape) = gen_sheet(seed, hard);
    let today = if broken { today.checked_add(jiff::Span::new().days(1)).unwrap() } else { today };
    let got = late_invoices(&sheet, today);
    if got.len() != want.len() { return Err(format!("seed {seed}: {} late, expected {}\n{sheet}\n{got:#?}", got.len(), want.len())); }
    for (g, w) in got.iter().zip(&want) {
        if g.days != Some(w.late) { return Err(format!("seed {seed}: {} days {:?} ≠ {}", w.no, g.days, w.late)); }
        let total = format!("Invoice {} · {} EGP", w.no, money_text(w.total));
        if !g.detail.starts_with(&total) { return Err(format!("seed {seed}: detail {} (want {total})", g.detail)); }
        if g.detail.contains("don't add up") == w.adds_up { return Err(format!("seed {seed}: sums check wrong: {}", g.detail)); }
        if !superapp_desktop_lib::duet::same_who(&g.who, &w.client) { return Err(format!("seed {seed}: client {} ≠ {}", g.who, w.client)); }
    }
    Ok(shape)
}

fn gen_paper(seed: u64, hard: bool) -> (String, jiff::civil::Date, Option<(i64, &'static str)>, String) {
    let mut r = R::new(seed ^ 0x5151);
    let today = d(2026, 1, 1).checked_add(jiff::Span::new().days(r.n(900) as i64)).unwrap();
    let kinds: [(&str, &str); 12] = [("Insurance", "Insurance"), ("تأمين", "Insurance"), ("Licence", "Licence"), ("License", "Licence"), ("رخصة", "Licence"),
        ("Inspection cert", "Inspection"), ("فحص", "Inspection"), ("Certificate", "Certificate"), ("شهادة", "Certificate"), ("Permit", "Permit"),
        ("Site photos", ""), ("Quote", "")];
    let (k, what) = *r.pick(&kinds);
    let end = today.checked_add(jiff::Span::new().days(r.n(120) as i64 - 50)).unwrap();
    let (ds, f) = write_date(&mut r, end, hard);
    // generator fix (said openly): a file name can't contain "/" (Windows forbids it), so a d/m/y date in a name is
    // written with "-" as people do
    let ds = ds.replace('/', "-");
    let before = *r.pick(&["until ", "expires ", "ends ", "حتى ", "تنتهي ", "", "valid to "]);
    let subject = *r.pick(&["LTM 1100", "crane 50t", "الونش", "Sokhna site", "truck 7"]);
    let pos = r.n(3);
    let name = match pos { 0 => format!("{k} {subject} {before}{ds}"), 1 => format!("{before}{ds} {k} {subject}"), _ => format!("{k} - {subject} ({before}{ds})") };
    let name = if hard && r.yes(30) { name.replace(' ', "_") } else { name };
    let ext = *r.pick(&["pdf", "PDF", "jpg", "docx"]);
    let folder = *r.pick(&["Papers/", "Papers\\Insurance\\", "", "OneDrive/Cranes/"]);
    let path = format!("{folder}{name}.{ext}");
    let left = (end - today).get_days() as i64;
    let want = if what.is_empty() || left > 30 || left < -30 { None } else { Some((left, what)) };
    let shape = format!("{k}{f}{before}{}{subject}{ext}{pos}{folder}", name.contains('_'));
    (path, today, want, shape)
}

fn check_paper(seed: u64, hard: bool, broken: bool) -> Result<String, String> {
    let (path, today, want, shape) = gen_paper(seed, hard);
    let today = if broken { today.checked_add(jiff::Span::new().days(1)).unwrap() } else { today };
    let got = paper(&path, today);
    match (&got, want) {
        (None, None) => Ok(shape),
        (Some(g), Some((left, what))) if g.days == Some(left) && g.title.starts_with(what) && g.urgent == (left <= 0) => Ok(shape),
        _ => Err(format!("seed {seed}: {path} today {today}: got {got:?}, expected {want:?}")),
    }
}

fn run(from: u64, n: u64, hard_every: u64, f: &dyn Fn(u64, bool, bool) -> Result<String, String>) -> (u64, u64, f64, Vec<String>) {
    let mut ok = 0;
    let mut shapes = std::collections::HashSet::new();
    let mut bad = vec![];
    for s in from..from + n {
        match f(s, s % hard_every == 0, false) { Ok(sh) => { ok += 1; shapes.insert(sh); } Err(e) => if bad.len() < 5 { bad.push(e) } }
    }
    (ok, n, shapes.len() as f64 / n as f64, bad)
}

#[test]
fn generators_sample_and_full() {
    let full = std::env::var("DUET_FULL").is_ok();
    let (n, held) = if full { (10_000, 10_000) } else { (2_500, 0) };
    for (name, f) in [("invoices", &check_sheet as &dyn Fn(u64, bool, bool) -> Result<String, String>), ("papers", &check_paper)] {
        let (ok, total, share, bad) = run(1, n, 3, f);
        println!("{name}: {ok}/{total} right ({:.2} %), {:.1} % different shapes", ok as f64 * 100.0 / total as f64, share * 100.0);
        assert!(bad.is_empty(), "{name}: {}", bad.join("\n---\n"));
        assert!(share >= 0.6, "{name}: only {:.1} % different shapes", share * 100.0);
        if held > 0 {
            let (ok, total, _, bad) = run(9_000_000_000, held, 3, f);
            println!("{name} held-out: {ok}/{total}");
            assert!(bad.is_empty(), "{name} held-out: {}", bad.join("\n---\n"));
        }
        // a broken version (one day off) is caught
        let caught = (1..500u64).filter(|s| f(*s, false, true).is_err()).count();
        println!("{name}: broken version caught in {caught}/499");
        assert!(caught > 100, "{name}: the generator doesn't notice a day off");
    }
}
