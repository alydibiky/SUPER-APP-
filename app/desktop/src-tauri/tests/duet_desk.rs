//! The assistant on the laptop (DU-U1…U9): a real .xlsx (real date cells, numbers) read end to end; papers found in
//! real folders; the support board's cards; the AI's mail answers checked by code (no invented number); Do it with a
//! prepared step waits for Ali's Yes, without one it opens the chat with the facts.

use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};
use serde_json::json;
use std::sync::Arc;
use superapp_desktop_lib::duet::{Duet, New, Prepared};
use superapp_desktop_lib::duet_desk::{chat_line, check_judged, DuetDesk};
use superapp_desktop_lib::google::Mail;

fn cairo(y: i16, m: i8, d: i8, h: i8) -> u64 {
    jiff::tz::TimeZone::get("Africa/Cairo").unwrap().to_timestamp(jiff::civil::date(y, m, d).at(h, 0, 0, 0)).unwrap().as_millisecond() as u64
}
fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_duet_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn real_xlsx_and_real_folders() {
    let od = tmp("od");
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Dec").unwrap();
    for (c, h) in ["Invoice No", "Client", "Net", "VAT 14%", "Total", "Due date", "Status"].iter().enumerate() { ws.write_string(0, c as u16, *h).unwrap(); }
    let rows: [(&str, &str, f64, f64, f64, (u16, u8, u8), &str); 3] = [
        ("INV-2026-0212", "Delta Steel Co.", 42500.0, 5950.0, 48450.0, (2026, 12, 2), "Unpaid"),
        ("INV-2026-0213", "Nile Build", 10000.0, 1400.0, 11400.0, (2026, 12, 1), "Paid"),
        ("INV-2026-0215", "Later Co", 10000.0, 1400.0, 11400.0, (2026, 12, 20), ""),
    ];
    for (i, (no, cl, n, v, t, (y, m, d), st)) in rows.iter().enumerate() {
        let r = i as u32 + 1;
        ws.write_string(r, 0, *no).unwrap();
        ws.write_string(r, 1, *cl).unwrap();
        ws.write_number(r, 2, *n).unwrap();
        ws.write_number(r, 3, *v).unwrap();
        ws.write_number(r, 4, *t).unwrap();
        ws.write_datetime_with_format(r, 5, &ExcelDateTime::from_ymd(*y, *m, *d).unwrap(), &Format::new().set_num_format("dd/mm/yyyy")).unwrap();
        if !st.is_empty() { ws.write_string(r, 6, *st).unwrap(); }
    }
    wb.save(od.join("Invoices 2026.xlsx")).unwrap();
    let papers = tmp("papers");
    std::fs::create_dir_all(papers.join("Insurance")).unwrap();
    std::fs::write(papers.join("Insurance").join("Insurance LTM 1100 until 18-12-2026.pdf"), b"x").unwrap();
    std::fs::write(papers.join("holiday 18-12-2026.jpg"), b"x").unwrap();
    let desk = DuetDesk::new(Arc::new(Duet::open(None)), vec![papers.clone()]);
    let now = cairo(2026, 12, 11, 9);
    assert_eq!(desk.scan_excel(Some(&od), now), 1);
    // the same file unchanged is not read again
    assert_eq!(desk.scan_excel(Some(&od), now + 60_000), 0);
    assert_eq!(desk.scan_files(now), 1);
    let v = desk.view();
    let needs = v["needs"].as_array().unwrap();
    assert_eq!(needs.len(), 2);
    let inv = needs.iter().find(|n| n["source"] == "excel").unwrap();
    assert_eq!(inv["detail"], "Invoice INV-2026-0212 · 48,450 EGP (42,500 + VAT 5,950) · 9 days late (due 2 Dec)");
    assert_eq!(inv["open"], "Invoices 2026.xlsx · Dec · F2");
    let pap = needs.iter().find(|n| n["source"] == "files").unwrap();
    assert_eq!(pap["title"], "Insurance ends in 7 days");
    // Do it with nothing prepared: the chat opens with the facts and asks before sending
    let pending = superapp_desktop_lib::pending_actions::PendingActions::open(None);
    let r = desk.answer(inv["id"].as_str().unwrap(), "do", Some(&pending), now + 120_000).unwrap();
    let chat = r["chat"].as_str().unwrap();
    assert!(chat.starts_with("Delta Steel Co. hasn't paid: Invoice INV-2026-0212 · 48,450 EGP"), "{chat}");
    assert!(chat.contains("Don't send it; show it to me first."));
    assert!(pending.waiting().is_empty());
    // a source switched off is not read at all
    desk.duet.set(None, Some(("excel", false)), None).unwrap();
    let od2 = tmp("od2");
    std::fs::copy(od.join("Invoices 2026.xlsx"), od2.join("Other.xlsx")).unwrap();
    assert_eq!(desk.scan_excel(Some(&od2), now), 0);
    let _ = (std::fs::remove_dir_all(od), std::fs::remove_dir_all(od2), std::fs::remove_dir_all(papers));
}

#[test]
fn prepared_step_waits_for_yes() {
    let desk = DuetDesk::new(Arc::new(Duet::open(None)), vec![]);
    let now = cairo(2026, 12, 12, 10);
    let n = New { source: "gmail".into(), key: "gmail:1".into(), kind: "rfq".into(), who: "Nile Build".into(), title: "Nile Build asked for a price".into(),
        detail: "100 t crawler, 4 days".into(), open: "gmail:1".into(), days: None, urgent: false,
        prepared: Some(Prepared { kind: "mcp".into(), title: "Send the quote".into(), detail: "To: nile@example.com".into(), payload: json!({ "server": "x", "tool": "send", "args": {} }) }) };
    desk.duet.offer(n, now);
    let id = desk.view()["needs"][0]["id"].as_str().unwrap().to_string();
    let pending = superapp_desktop_lib::pending_actions::PendingActions::open(None);
    let r = desk.answer(&id, "do", Some(&pending), now).unwrap();
    assert!(r["waiting"].is_string());
    assert_eq!(pending.waiting().len(), 1);
    assert_eq!(pending.waiting()[0].title, "Send the quote");
    assert!(desk.answer(&id, "do", Some(&pending), now).is_err(), "once only");
}

#[test]
fn support_board_cards() {
    let desk = DuetDesk::new(Arc::new(Duet::open(None)), vec![]);
    let board = json!({ "cards": [
        { "id": "m1", "from": "Hana (Attune)", "subject": "Can't log in", "column": "needs_you" },
        { "id": "m2", "from": "Omar", "subject": "Refund?", "column": "drafts", "draft": "Hello Omar, …" },
        { "id": "m3", "from": "Zed", "subject": "Thanks", "column": "answered", "sent_by": "rule" },
        { "id": "m4", "from": "Queued", "subject": "x", "column": "drafts", "draft": "" },
    ]});
    assert_eq!(desk.scan_support(&board, cairo(2026, 12, 12, 10)), 2);
    let t: Vec<String> = desk.view()["needs"].as_array().unwrap().iter().map(|n| n["title"].as_str().unwrap().to_string()).collect();
    assert!(t.contains(&"Hana (Attune) needs your answer".to_string()) && t.contains(&"A reply to Omar is ready to check".to_string()), "{t:?}");
    assert_eq!(desk.scan_support(&board, cairo(2026, 12, 12, 11)), 0, "told once");
}

#[test]
fn mail_answers_checked_by_code() {
    let m = Mail { id: "abc".into(), from: "Nile Build <rfq@nilebuild.example>".into(), subject: "RFQ 100 t crawler".into(),
        body: "Dear Ali, please quote a 100 t crawler for 4 days at Sokhna from 14 Dec. Budget 160,000 EGP.".into(), at: String::new() };
    let ok = r#"{"needs_you": true, "kind": "rfq", "who": "Nile Build", "title": "Nile Build asked for a price", "detail": "100 t crawler, 4 days, Sokhna, from 14 Dec, budget 160,000 EGP", "urgent": false}"#;
    let n = check_judged(&format!("Here: {ok}"), &m).unwrap();
    assert_eq!((n.kind.as_str(), n.key.as_str(), n.source.as_str()), ("rfq", "gmail:abc", "gmail"));
    // an invented number (5 days, 180,000) is refused
    let bad = ok.replace("4 days", "5 days");
    assert!(check_judged(&bad, &m).is_none());
    assert!(check_judged(&ok.replace("160,000", "180,000"), &m).is_none());
    // not needed / not JSON / unknown kind
    assert!(check_judged(&ok.replace("\"needs_you\": true", "\"needs_you\": false"), &m).is_none());
    assert!(check_judged("I think yes", &m).is_none());
    assert_eq!(check_judged(&ok.replace("\"rfq\"", "\"spam\""), &m).unwrap().kind, "mail");
    // Arabic digits the AI wrote are checked too
    assert!(check_judged(&ok.replace("4 days", "٤ days"), &m).is_some());
    assert!(check_judged(&ok.replace("4 days", "٥ days"), &m).is_none());
    assert!(chat_line(&n).contains("Draft the quote from my price list (check every sum)"));
}
