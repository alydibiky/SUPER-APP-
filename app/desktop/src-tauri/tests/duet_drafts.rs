//! DA1 + DW1: the AI drafts a mail's reply before Ali presses (code checks every number and address against the mail;
//! one rewrite with the problem told; still wrong → no draft), Yes sends exactly that email; and the Windows
//! notification for new messages (titles only, each message once, off when Ali turns it off).
//! Full run: DRAFTS_FULL=1 cargo test --test duet_drafts -- --nocapture

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use superapp_desktop_lib::duet::{toast_text, Duet, New};
use superapp_desktop_lib::duet_desk::{check_draft, draft_reply, reply_card, sender_address, DuetDesk};
use superapp_desktop_lib::google::Mail;
use superapp_desktop_lib::local_model::Model;
use superapp_engine::stream::Msg;

fn mail(from: &str, subject: &str, body: &str) -> Mail { Mail { id: "m1".into(), from: from.into(), subject: subject.into(), body: body.into(), at: String::new() } }
fn rfq() -> Mail { mail("Nile Build <rfq@nilebuild.example>", "RFQ 100 t crawler", "Dear Ali, please quote a 100 t crawler for 4 days at Sokhna from 14 Dec. Budget 160,000 EGP. Call 01001234567.") }

struct Fake { answers: Mutex<Vec<String>>, asked: Mutex<Vec<Vec<Msg>>> }
impl Model for Fake {
    fn ask(&self, _: &str, msgs: &[Msg], _: u32, _: &AtomicBool) -> Result<String, String> {
        self.asked.lock().unwrap().push(msgs.to_vec());
        let mut a = self.answers.lock().unwrap();
        if a.is_empty() { Err("busy".into()) } else { Ok(a.remove(0)) }
    }
}
fn fake(a: &[&str]) -> Fake { Fake { answers: Mutex::new(a.iter().map(|s| s.to_string()).collect()), asked: Mutex::new(vec![]) } }
fn new_rfq() -> New { New { source: "gmail".into(), key: "gmail:m1".into(), kind: "rfq".into(), who: "Nile Build".into(), title: "Nile Build asked for a price".into(), detail: String::new(), open: "gmail:m1".into(), days: None, urgent: false, prepared: None } }

#[test]
fn drafts_exact() {
    let m = rfq();
    let good = "Dear Nile Build,\n\nThank you for your request for a 100 t crawler for 4 days at Sokhna from 14 Dec. Our price is [Ali: fill in].\n\nBest regards,\nAli";
    assert_eq!(check_draft(good, &m).unwrap(), good);
    assert!(check_draft("Price: 150,000 EGP", &m).unwrap_err().contains("150000"), "an invented price");
    assert!(check_draft("We can do it for 10 days", &m).is_err(), "10 is not hidden inside 100");
    assert!(check_draft("Budget ١٦٠٬٠٠٠ EGP noted", &m).is_ok(), "Eastern digits of a number in the mail");
    assert!(check_draft("Write to sales@other.example", &m).unwrap_err().contains("sales@other.example"));
    assert!(check_draft("Reply to rfq@nilebuild.example.", &m).is_ok());
    assert!(check_draft("   ", &m).is_err());
    assert!(check_draft(&"word ".repeat(500), &m).is_err());
    assert_eq!(sender_address("Nile Build <rfq@nilebuild.example>").as_deref(), Some("rfq@nilebuild.example"));
    assert_eq!(sender_address("rfq@nilebuild.example").as_deref(), Some("rfq@nilebuild.example"));
    assert_eq!(sender_address("Nile Build"), None);
    assert_eq!(sender_address("a@b"), None);
    assert_eq!(sender_address("x <a b@c.d>"), None);
    let c = reply_card(&m, good).unwrap();
    assert_eq!((c.to.clone(), c.subject.as_str(), c.app.as_str()), (vec!["rfq@nilebuild.example".to_string()], "Re: RFQ 100 t crawler", "gmail"));
    assert_eq!(reply_card(&mail("a@b.co", "RE: x", ""), "hi").unwrap().subject, "RE: x", "not Re: twice");

    // the AI: wrong first (an invented price), told the exact problem, right the second time
    let f = fake(&["Our price is 150,000 EGP.", good]);
    let p = draft_reply(&m, &new_rfq(), &f).unwrap();
    assert_eq!((p.kind.as_str(), p.title.as_str()), ("mail_send", "Gmail · send the reply to Nile Build"));
    assert!(p.detail.starts_with("To: rfq@nilebuild.example\nSubject: Re: RFQ 100 t crawler\n\nDear Nile Build"));
    assert_eq!(p.payload["to"][0], "rfq@nilebuild.example");
    let asked = f.asked.lock().unwrap();
    assert!(asked[1].last().unwrap().content.contains("these numbers are not in the mail: 150000"));
    drop(asked);
    // wrong twice → no draft (Do it opens the chat as before); engine busy → no draft
    assert!(draft_reply(&m, &new_rfq(), &fake(&["150,000", "160,001"])).is_none());
    assert!(draft_reply(&m, &new_rfq(), &fake(&[])).is_none());
    // no address to answer → no draft
    assert!(draft_reply(&mail("Nile Build", "x", "y"), &new_rfq(), &fake(&["Thanks"])).is_none());
}

#[test]
fn judge_then_draft_then_yes_sends_exactly_that() {
    let dir = std::env::temp_dir().join(format!("sa_drafts_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let duet = Arc::new(Duet::open(Some(dir.join("duet.json"))));
    duet.set(Some(true), Some(("gmail", true)), None).unwrap();
    let d = DuetDesk::new(duet.clone(), vec![]);
    let judged = r#"{"needs_you": true, "kind": "rfq", "who": "Nile Build", "title": "Nile Build asked for a price", "detail": "100 t crawler, 4 days, Sokhna", "urgent": true}"#;
    let draft = "Dear Nile Build,\nThanks for the request (100 t crawler, 4 days). We can do it from 14 Dec.\nAli";
    let now = 1_765_500_000_000;
    assert_eq!(d.judge_mails(&[rfq()], &fake(&[judged, draft]), now), 1);
    let n = duet.needs_you().pop().unwrap();
    let p = n.new.prepared.clone().expect("drafted before Ali presses");
    // Do it → waits for Yes; Yes → the send function gets exactly the card
    let pending = Arc::new(superapp_desktop_lib::pending_actions::PendingActions::open(Some(dir.join("w.json"))));
    let r = d.answer(&n.id, "do", Some(&pending), now + 1).unwrap();
    let wid = r["waiting"].as_str().unwrap().to_string();
    let sent = Arc::new(Mutex::new(vec![]));
    let s2 = sent.clone();
    let tb = superapp_desktop_lib::tool_box::ToolBox { send_mail: Some(Arc::new(move |c: &superapp_desktop_lib::connections::Card| { s2.lock().unwrap().push(c.clone()); Ok(()) })), ..Default::default() };
    let a = pending.answer(&wid, true, "laptop", &mut |a| tb.run_pending(a, now + 2)).unwrap();
    let sent = sent.lock().unwrap();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].text, draft);
    assert_eq!(serde_json::to_value(&sent[0]).unwrap(), p.payload);
    assert_eq!(a.state, "done");
    drop(sent);
    // a draft with a part only Ali knows (the price) opens in the chat with him; it is never put up for sending
    let m2 = Mail { id: "m2".into(), ..rfq() };
    let with_gap = "Dear Nile Build,\nOur price is [Ali: fill in].\nAli";
    assert_eq!(d.judge_mails(&[m2], &fake(&[judged, with_gap]), now + 10), 1);
    let n2 = duet.needs_you().into_iter().find(|x| x.new.key == "gmail:m2").unwrap();
    let r = d.answer(&n2.id, "do", Some(&pending), now + 11).unwrap();
    assert!(r["chat"].as_str().unwrap().contains("Help me fill in the parts marked [Ali: fill in]") && r.get("waiting").is_none());
    // and the send step itself refuses a placeholder, whatever path it came by
    let mut forged = pending.all()[0].clone();
    forged.payload["text"] = serde_json::json!(with_gap);
    assert!(tb.run_pending(&forged, now + 12).unwrap_err().contains("[Ali: fill in]"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn notifications_once_titles_only_and_off() {
    let dir = std::env::temp_dir().join(format!("sa_toast_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let duet = Arc::new(Duet::open(Some(dir.join("duet.json"))));
    duet.set(Some(true), Some(("excel", true)), None).unwrap();
    let mut q = duet.state().quiet; q.on = false; duet.set(None, None, Some(q)).unwrap();
    let n = |k: &str, t: &str, urgent: bool| New { source: "excel".into(), key: k.into(), kind: "late_invoice".into(), who: "Delta Steel".into(), title: t.into(), detail: "secret detail 42,500 EGP".into(), open: String::new(), days: Some(9), urgent, prepared: None };
    let old = 1_765_400_000_000;
    duet.offer(n("k0", "Old one", false), old);
    let d = DuetDesk::new(duet.clone(), vec![]);
    assert_eq!(d.to_toast(), None, "the ones there at start were already seen");
    duet.offer(n("k1", "Delta Steel: 9 days late", false), old + 1);
    let (title, body) = d.to_toast().unwrap();
    assert_eq!((title.as_str(), body.as_str()), ("Super App · Needs you", "Delta Steel: 9 days late"));
    assert!(!body.contains("secret detail"), "titles only");
    assert_eq!(d.to_toast(), None, "each message once");
    for i in 2..6 { duet.offer(n(&format!("k{i}"), &format!("Message {i}"), i == 4), old + i); }
    let (title, body) = d.to_toast().unwrap();
    assert_eq!(title, "Super App · 4 new in Needs you");
    assert!(body.starts_with("Message 4\n") && body.ends_with("+ 2 more"), "{body}");
    duet.set_toast(false);
    duet.offer(n("k9", "Quiet one", false), old + 9);
    assert_eq!(d.to_toast(), None, "off in Settings");
    duet.set_toast(true);
    assert_eq!(d.to_toast(), None, "switching on later doesn't bring a pile");
    assert!(Duet::open(Some(dir.join("duet.json"))).state().toast, "kept on disk");
    assert_eq!(toast_text(&[]), None);
    let _ = std::fs::remove_dir_all(dir);
}

// ---------- generator: drafts against a plain check ----------

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn n(&mut self, k: u64) -> u64 { self.next() % k.max(1) }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.n(v.len() as u64) as usize] }
}
fn east(s: &str) -> String { s.chars().map(|c| if c.is_ascii_digit() { char::from_u32(0x660 + c.to_digit(10).unwrap()).unwrap() } else { c }).collect() }
fn thousands(n: u64) -> String { let s = n.to_string(); let mut o = String::new(); for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { o.push(','); } o.push(c); } o }

const WHO: &[(&str, &str)] = &[("Nile Build", "rfq@nilebuild.example"), ("Delta Steel", "ap@deltasteel.example"), ("شركة النيل", "info@elnil.example"), ("Suez Ports", "tenders@suezports.example")];
const ASK_EN: &[&str] = &["please quote a {t} t crawler for {d} days at {p}", "we need a {t} t mobile crane on {date} Dec for {d} days", "can you send the price for {t} t, {d} days, budget {b} EGP"];
const ASK_AR: &[&str] = &["محتاجين ونش {t} طن لمدة {d} أيام في {p}", "عايزين سعر ونش {t} طن يوم {date} ديسمبر", "الميزانية {b} جنيه لونش {t} طن"];
const PLACES: &[&str] = &["Sokhna", "Port Said", "العين السخنة", "Damietta"];

/// (mail, draft, should pass, shape)
fn gen(seed: u64, broken: bool) -> Result<String, String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let (who, addr) = *r.pick(WHO);
    let (t, d, date, b) = (*r.pick(&[25u64, 50, 60, 100, 160, 220, 300]), 1 + r.n(14), 1 + r.n(28), (5 + r.n(200)) * 1000);
    let ar = r.n(2) == 0;
    let tmpl = *r.pick(if ar { ASK_AR } else { ASK_EN });
    let ask = tmpl.replace("{t}", &t.to_string()).replace("{d}", &d.to_string()).replace("{p}", r.pick(PLACES)).replace("{date}", &date.to_string()).replace("{b}", &thousands(b));
    let body = format!("{} {ask}.", if ar { "السلام عليكم،" } else { "Dear Ali," });
    let m = mail(&format!("{who} <{addr}>"), if ar { "طلب سعر" } else { "Price request" }, &body);
    // the draft: uses some of the mail's numbers (written as in the mail, or Eastern, or without commas), maybe an invented one
    let toks: Vec<String> = body.replace(',', "").split(|c: char| !c.is_ascii_digit()).filter(|w| !w.is_empty()).map(String::from).collect();
    let mut used = vec![];
    for (k, v) in [("t", t), ("d", d), ("date", date), ("b", b)] {
        if !toks.contains(&v.to_string()) { continue; }
        if r.n(2) == 0 { let w = match r.n(3) { 0 => thousands(v), 1 => east(&thousands(v)), _ => v.to_string() }; used.push((k, w)); }
    }
    let style = r.n(6);
    let invent = match style { 0 => Some(format!("{}", b + 1 + r.n(9000))), 1 => Some(format!("{}", t * 10 + 1)), 2 => Some(east(&(d + 30).to_string())), _ => None };
    let bad_addr = style == 3 && r.n(2) == 0;
    let mut text = format!("{} {who},\n", if ar { "أهلا" } else { "Dear" });
    for (k, w) in &used { text.push_str(&format!("{k}: {w}\n")); }
    if let Some(x) = &invent { text.push_str(&format!("Price {x}\n")); }
    if bad_addr { text.push_str("Write to sales@other.example\n"); }
    if r.n(3) == 0 { text.push_str(&format!("Reply to {addr}\n")); }
    text.push_str(if ar { "مع التحية، علي" } else { "Best regards,\nAli" });
    // "Price 0…" can't happen; a made-up number that happens to be in the mail is not invented (generator fix, said openly)
    let invented = invent.as_ref().is_some_and(|x| { let x = superapp_desktop_lib::duet_watch::norm(x); !toks.contains(&x) });
    let want_ok = !invented && !bad_addr;
    let got_ok = if broken { !text.contains("other.example") } else { check_draft(&text, &m).is_ok() };
    let forms: String = used.iter().map(|x| if x.1.chars().any(|c| ('٠'..='٩').contains(&c)) { "e" } else if x.1.contains(',') { "c" } else { "p" }).collect();
    let shape = format!("{who}|{tmpl}|{style}|{}|{forms}|{bad_addr}|{}|{t}", used.iter().map(|x| x.0).collect::<Vec<_>>().join(""), text.contains("Reply to"));
    if want_ok == got_ok { Ok(shape) } else { Err(format!("seed {seed}: want ok={want_ok} got ok={got_ok}\nmail: {body}\ndraft: {text}")) }
}

#[test]
fn drafts_generator() {
    let full = std::env::var("DRAFTS_FULL").is_ok();
    let (n, held) = if full { (10_000u64, 10_000u64) } else { (2_500, 0) };
    for (from, count, name) in [(1u64, n, "drafts"), (9_000_000_000, held, "drafts held-out")] {
        if count == 0 { continue; }
        let mut shapes = std::collections::HashSet::new();
        let mut bad = vec![];
        for s in from..from + count { match gen(s, false) { Ok(x) => { shapes.insert(x); } Err(e) => if bad.len() < 4 { bad.push(e) } } }
        println!("{name}: {}/{count} right, {:.1} % different shapes", count as usize - bad.len(), shapes.len() as f64 * 100.0 / count as f64);
        assert!(bad.is_empty(), "{}", bad.join("\n---\n"));
        assert!(shapes.len() as f64 / count as f64 >= 0.6);
    }
    let caught = (1..2000).filter(|s| gen(*s, true).is_err()).count();
    println!("drafts: broken check caught in {caught}/1999");
    assert!(caught > 100);
}
