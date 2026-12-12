//! What the assistant notices, by code where it must be exact (Ali's DU-U2, DU-U9 and the rule "code checks money,
//! dates and lookups in Ali's data"):
//! - **late invoices** in the Excel folder (DS2): a sheet with invoice / client / amount / due date columns, in
//!   English or Arabic; unpaid and past its due date → "Delta Steel hasn't paid", with the days late counted by code
//!   and the money checked (net + VAT = total, or the notice says the sums don't add up).
//! - **papers ending** (DS3): files whose name says what they are (insurance, licence, inspection, certificate…) and
//!   until when ("Insurance LTM 1100 until 18-12-2026.pdf"); 30 days before the end, or already ended.
//! Every notice says exactly where it came from (file · sheet · cell, or the file), so Ali can open it.

use crate::duet::New;
use serde_json::Value;

const EASTERN: [(char, char); 20] = [('٠', '0'), ('١', '1'), ('٢', '2'), ('٣', '3'), ('٤', '4'), ('٥', '5'), ('٦', '6'), ('٧', '7'), ('٨', '8'), ('٩', '9'),
    ('۰', '0'), ('۱', '1'), ('۲', '2'), ('۳', '3'), ('۴', '4'), ('۵', '5'), ('۶', '6'), ('۷', '7'), ('۸', '8'), ('۹', '9')];

/// Arabic and Persian digits → 0-9, Arabic comma/decimal marks → , and ., invisible marks gone, lower case.
pub fn norm(s: &str) -> String {
    crate::action_gate::clean(s).chars().map(|c| {
        if let Some((_, d)) = EASTERN.iter().find(|(a, _)| *a == c) { return *d; }
        match c { '٬' | '،' => ',', '٫' => '.', '\u{a0}' => ' ', _ => c }
    }).collect::<String>().to_lowercase()
}

/// Money as written in a cell: "48,450", "EGP 48,450.00", "٤٨٬٤٥٠ ج.م", "48450". In piastres (1/100), exact.
pub fn money(s: &str) -> Option<i64> {
    let t = norm(s);
    // the number itself: from its first digit to its last ("ج.م 48,450.00" → "48,450.00"); a minus just before it
    let a = t.find(|c: char| c.is_ascii_digit())?;
    let b = t.rfind(|c: char| c.is_ascii_digit())?;
    let neg = t[..a].trim_end().ends_with('-');
    let t: String = t[a..=b].chars().filter(|c| !c.is_whitespace()).collect();
    if t.chars().any(|c| !(c.is_ascii_digit() || c == '.' || c == ',')) { return None; }
    let t = t.as_str();
    let (int, frac) = match t.rfind('.') {
        Some(i) if t.len() - i - 1 <= 2 && !t[i + 1..].contains(',') => (&t[..i], &t[i + 1..]),
        _ => (t, ""),
    };
    if int.contains('.') || int.contains('-') { return None; }
    // groups of three after a comma only
    let groups: Vec<&str> = int.split(',').collect();
    if groups.len() > 1 && (groups[0].is_empty() || groups[0].len() > 3 || groups[1..].iter().any(|g| g.len() != 3)) { return None; }
    let whole: i64 = groups.concat().parse().ok()?;
    let f: i64 = if frac.is_empty() { 0 } else { format!("{frac:0<2}").parse().ok()? };
    let v = whole.checked_mul(100)?.checked_add(f)?;
    Some(if neg { -v } else { v })
}

/// 4845000 → "48,450"; 123450 → "1,234.50".
pub fn money_text(p: i64) -> String {
    let neg = p < 0;
    let p = p.abs();
    let w = (p / 100).to_string();
    let mut g = String::new();
    for (i, c) in w.chars().enumerate() { if i > 0 && (w.len() - i) % 3 == 0 { g.push(','); } g.push(c); }
    let f = p % 100;
    format!("{}{g}{}", if neg { "-" } else { "" }, if f == 0 { String::new() } else { format!(".{f:02}") })
}

const MONTHS: [(&str, i8); 34] = [("january", 1), ("jan", 1), ("february", 2), ("feb", 2), ("march", 3), ("mar", 3), ("april", 4), ("apr", 4), ("may", 5),
    ("june", 6), ("jun", 6), ("july", 7), ("jul", 7), ("august", 8), ("aug", 8), ("september", 9), ("sept", 9), ("sep", 9), ("october", 10), ("oct", 10),
    ("november", 11), ("nov", 11), ("december", 12), ("dec", 12), ("يناير", 1), ("فبراير", 2), ("مارس", 3), ("أبريل", 4), ("ابريل", 4), ("مايو", 5),
    ("يونيو", 6), ("يوليو", 7), ("أغسطس", 8), ("اغسطس", 8)];
const MONTHS2: [(&str, i8); 4] = [("سبتمبر", 9), ("أكتوبر", 10), ("نوفمبر", 11), ("ديسمبر", 12)];

fn month_word(w: &str) -> Option<i8> {
    MONTHS.iter().chain(MONTHS2.iter()).find(|(n, _)| *n == w).map(|(_, m)| *m).or_else(|| if w == "اكتوبر" { Some(10) } else { None })
}

fn mk(y: i64, m: i64, d: i64) -> Option<jiff::civil::Date> {
    let y = if y < 100 { 2000 + y } else { y };
    if !(2000..=2100).contains(&y) { return None; }
    jiff::civil::Date::new(y as i16, m as i8, d as i8).ok()
}

/// A date as Egyptians write it: "2026-12-02", "2/12/2026" (day first), "02-12-26", "2.12.2026", "2 Dec 2026",
/// "Dec 2, 2026", "٢ ديسمبر ٢٠٢٦", or Excel's "2026-12-02 00:00:00". The first date in the text.
pub fn date(s: &str) -> Option<jiff::civil::Date> {
    let t = norm(s);
    // 1) numbers joined by one mark: 2026-12-02 · 2/12/2026 · 02-12-26 · 2.12.2026 (a stray number next to it,
    //    like "truck 7 01-11-2027", is not part of the date)
    let c: Vec<char> = t.chars().collect();
    let digits = |i: usize| -> (String, usize) { let mut j = i; let mut x = String::new(); while j < c.len() && c[j].is_ascii_digit() { x.push(c[j]); j += 1; } (x, j) };
    let mut i = 0;
    while i < c.len() {
        if c[i].is_ascii_digit() && (i == 0 || !c[i - 1].is_ascii_digit()) {
            let (a, j) = digits(i);
            if j < c.len() && "-./".contains(c[j]) {
                let sep = c[j];
                let (b, k) = digits(j + 1);
                if !b.is_empty() && k < c.len() && c[k] == sep {
                    let (cc, l) = digits(k + 1);
                    let end_ok = l >= c.len() || !c[l].is_ascii_digit();
                    if !cc.is_empty() && end_ok && b.len() <= 2 {
                        let (x, y, z) = (a.parse::<i64>().unwrap_or(0), b.parse::<i64>().unwrap_or(0), cc.parse::<i64>().unwrap_or(0));
                        let d = if a.len() == 4 && cc.len() <= 2 { mk(x, y, z) } else if a.len() <= 2 && (cc.len() == 4 || cc.len() == 2) { mk(z, y, x) } else { None };
                        if d.is_some() { return d; }
                    }
                }
            }
            i = j;
        } else { i += 1; }
    }
    // 2) a month's name: 2 Dec 2026 · Dec 2, 2026 · ٢ ديسمبر ٢٠٢٦
    let toks: Vec<String> = t.split(|c: char| !(c.is_alphanumeric())).filter(|x| !x.is_empty()).map(String::from).collect();
    let n = |j: usize| toks.get(j).and_then(|x| if x.chars().all(|c| c.is_ascii_digit()) && x.len() <= 4 { x.parse::<i64>().ok() } else { None });
    for i in 0..toks.len() {
        if let Some(m) = month_word(&toks[i]) {
            if let (Some(d), Some(y)) = (i.checked_sub(1).and_then(n), n(i + 1)) { if toks[i + 1].len() == 4 { if let Some(x) = mk(y, m as i64, d) { return Some(x); } } }
            if let (Some(d), Some(y)) = (n(i + 1), n(i + 2)) { if toks[i + 2].len() == 4 { if let Some(x) = mk(y, m as i64, d) { return Some(x); } } }
        }
    }
    None
}

fn days(a: jiff::civil::Date, b: jiff::civil::Date) -> i64 { (b - a).get_days() as i64 }

fn date_words(d: jiff::civil::Date) -> String {
    const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{} {}", d.day(), M[(d.month() - 1) as usize])
}

// ---------- late invoices ----------

const H_INVOICE: [&str; 8] = ["invoice no", "invoice number", "invoice #", "invoice", "inv no", "inv", "رقم الفاتورة", "الفاتورة"];
const H_CLIENT: [&str; 6] = ["client", "customer", "company", "العميل", "عميل", "الشركة"];
const H_TOTAL: [&str; 9] = ["total with vat", "total incl. vat", "grand total", "total", "amount", "الإجمالي", "الاجمالي", "المبلغ", "القيمة"];
const H_NET: [&str; 7] = ["net", "before vat", "total before vat", "subtotal", "الصافي", "قبل الضريبة", "الإجمالي قبل الضريبة"];
const H_VAT: [&str; 4] = ["vat", "tax", "الضريبة", "ضريبة"];
const H_DUE: [&str; 6] = ["due date", "due", "pay by", "تاريخ الاستحقاق", "الاستحقاق", "موعد السداد"];
const H_PAID: [&str; 7] = ["paid", "status", "payment", "مدفوع", "الحالة", "السداد", "مسدد"];
const PAID_WORDS: [&str; 11] = ["paid", "yes", "done", "received", "✓", "✔", "نعم", "تم", "مدفوع", "مسدد", "خالص"];
const UNPAID_WORDS: [&str; 8] = ["unpaid", "not paid", "no", "pending", "open", "لا", "غير مدفوع", "لم يسدد"];

fn which(h: &str, list: &[&str]) -> bool {
    let h = norm(h).split_whitespace().collect::<Vec<_>>().join(" ");
    let h = h.trim_end_matches(':').trim();
    list.iter().any(|w| h == *w || h.starts_with(&format!("{w} ")) || h.starts_with(&format!("{w}(")) || h.starts_with(&format!("{w}:")))
}
fn is_date_head(h: &str) -> bool { let h = norm(h); h.contains("date") || h.contains("تاريخ") }

#[derive(Debug, Default, Clone, Copy)]
struct Cols { inv: Option<usize>, client: Option<usize>, total: Option<usize>, net: Option<usize>, vat: Option<usize>, due: Option<usize>, paid: Option<usize> }

/// A row of the sheet as Excel folder reads it: [[cell ref, value], …] → (column letter → value).
fn cells(row: &Value) -> Vec<(String, String)> {
    row.as_array().into_iter().flatten().filter_map(|c| {
        let r = c.get(0)?.as_str()?;
        let col: String = r.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
        Some((col, c.get(1)?.as_str().unwrap_or("").to_string()))
    }).collect()
}

/// The late invoices in one sheet (`sheet` as `excel_folder::read` returns it). `today` is Egypt's date.
pub fn late_invoices(sheet: &Value, today: jiff::civil::Date) -> Vec<New> {
    let file = sheet["file"].as_str().unwrap_or("");
    let name = sheet["sheet"].as_str().unwrap_or("");
    let rows: Vec<Vec<(String, String)>> = sheet["rows"].as_array().into_iter().flatten().map(cells).collect();
    let mut out = vec![];
    // the header: the first row (of the first 10) with an invoice or client column, a money column and a due date
    let mut head: Option<(usize, Vec<String>, Cols)> = None;
    for (i, r) in rows.iter().enumerate().take(10) {
        let mut c = Cols::default();
        for (j, (_, v)) in r.iter().enumerate() {
            // most specific first: "total with VAT" before "VAT", "due date" before "date"
            if c.due.is_none() && which(v, &H_DUE) { c.due = Some(j); }
            // "Invoice date", "Payment date": other dates, not the invoice number or the paid mark
            else if is_date_head(v) { continue; }
            else if c.inv.is_none() && which(v, &H_INVOICE) { c.inv = Some(j); }
            else if c.client.is_none() && which(v, &H_CLIENT) { c.client = Some(j); }
            else if c.net.is_none() && which(v, &H_NET) { c.net = Some(j); }
            else if c.vat.is_none() && which(v, &H_VAT) { c.vat = Some(j); }
            else if c.total.is_none() && which(v, &H_TOTAL) { c.total = Some(j); }
            else if c.paid.is_none() && which(v, &H_PAID) { c.paid = Some(j); }
        }
        if (c.inv.is_some() || c.client.is_some()) && (c.total.is_some() || c.net.is_some()) && c.due.is_some() {
            head = Some((i, r.iter().map(|(col, _)| col.clone()).collect(), c));
            break;
        }
    }
    let Some((hi, hcols, c)) = head else { return out };
    let col = |k: Option<usize>| k.and_then(|j| hcols.get(j).cloned());
    let (inv_c, client_c, total_c, net_c, vat_c, due_c, paid_c) = (col(c.inv), col(c.client), col(c.total), col(c.net), col(c.vat), col(c.due), col(c.paid));
    for (ri, r) in rows.iter().enumerate().skip(hi + 1) {
        let get = |cc: &Option<String>| cc.as_ref().and_then(|cc| r.iter().find(|(c, _)| c == cc)).map(|(_, v)| v.clone());
        let Some(due) = get(&due_c).as_deref().and_then(date) else { continue };
        let late = days(due, today);
        if late <= 0 { continue; }
        if let Some(p) = get(&paid_c) {
            let p = norm(&p);
            let p = p.trim();
            let unpaid = UNPAID_WORDS.iter().any(|w| p == *w);
            if !unpaid && (PAID_WORDS.iter().any(|w| p == *w || p.starts_with(&format!("{w} "))) || date(p).is_some()) { continue; }
        }
        let net = get(&net_c).as_deref().and_then(money);
        let vat = get(&vat_c).as_deref().and_then(money);
        let total = get(&total_c).as_deref().and_then(money).or(match (net, vat) { (Some(n), Some(v)) => Some(n + v), (Some(n), None) => Some(n), _ => None });
        let Some(total) = total else { continue };
        if total <= 0 { continue; }
        let inv = crate::action_gate::clean(&get(&inv_c).unwrap_or_default()).trim().to_string();
        let client = crate::action_gate::clean(&get(&client_c).unwrap_or_default()).trim().to_string();
        let cell = due_c.clone().unwrap_or_default();
        let excel_row = sheet["rows"][ri].get(0).and_then(|c| c.get(0)).and_then(Value::as_str).unwrap_or("").chars().skip_while(|c| c.is_ascii_alphabetic()).collect::<String>();
        let money_line = match (net, vat) {
            (Some(n), Some(v)) if n + v == total => format!("{} EGP ({} + VAT {})", money_text(total), money_text(n), money_text(v)),
            (Some(n), Some(v)) => format!("{} EGP — the sums don't add up: {} + VAT {} = {}", money_text(total), money_text(n), money_text(v), money_text(n + v)),
            _ => format!("{} EGP", money_text(total)),
        };
        let who = if client.is_empty() { "A client".to_string() } else { client.clone() };
        let what = if inv.is_empty() { "Invoice".to_string() } else { format!("Invoice {inv}") };
        let day_s = if late == 1 { "day" } else { "days" };
        out.push(New {
            source: "excel".into(),
            key: format!("excel:{file}:{}:late", if inv.is_empty() { format!("row{excel_row}") } else { inv.to_lowercase() }),
            kind: "late_invoice".into(),
            who: client,
            title: format!("{who} hasn't paid"),
            detail: format!("{what} · {money_line} · {late} {day_s} late (due {})", date_words(due)),
            open: format!("{file} · {name} · {cell}{excel_row}"),
            days: Some(late),
            urgent: false,
            prepared: None,
        });
    }
    out
}

// ---------- papers ending ----------

const PAPERS: [(&str, &str); 18] = [("insurance", "Insurance"), ("تأمين", "Insurance"), ("تامين", "Insurance"), ("licence", "Licence"), ("license", "Licence"),
    ("رخصة", "Licence"), ("inspection", "Inspection"), ("فحص", "Inspection"), ("certificate", "Certificate"), ("cert", "Certificate"), ("شهادة", "Certificate"),
    ("permit", "Permit"), ("تصريح", "Permit"), ("contract", "Contract"), ("عقد", "Contract"), ("registration", "Registration"), ("ترخيص", "Licence"),
    ("passport", "Passport")];
const END_WORDS: [&str; 10] = ["until", "till", "expires", "expiry", "exp", "ends", "valid to", "حتى", "تنتهي", "ينتهي"];
pub const PAPER_DAYS: i64 = 30;

/// A paper ending soon from its file name (a path inside a watched folder). None: not a paper, no end date, or far.
pub fn paper(path: &str, today: jiff::civil::Date) -> Option<New> {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    let t = norm(stem);
    let words: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let (_, what) = PAPERS.iter().find(|(k, _)| words.iter().any(|w| w == k || (k.len() > 4 && w.starts_with(k))))?;
    // the end date: after an "until" word if there is one, else the only date in the name
    let after = END_WORDS.iter().filter_map(|w| t.find(&format!("{w} ")).map(|i| i + w.len())).min();
    let end = match after { Some(i) => date(&t[i..])?, None => date(&t)? };
    let left = days(today, end);
    if left > PAPER_DAYS || left < -PAPER_DAYS { return None; }
    let title = if left < 0 { format!("{what} ended {} days ago", -left) } else if left == 0 { format!("{what} ends today") }
        else if left == 1 { format!("{what} ends tomorrow") } else { format!("{what} ends in {left} days") };
    Some(New {
        source: "files".into(),
        key: format!("files:{}:{}", norm(path), end),
        kind: "paper_ending".into(),
        who: String::new(),
        title,
        detail: format!("{} · ends {} {}", crate::action_gate::clean(name).trim(), date_words(end), end.year()),
        open: path.to_string(),
        days: Some(left),
        urgent: left <= 0,
        prepared: None,
    })
}
