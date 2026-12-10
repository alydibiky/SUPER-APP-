//! The Attune link, laptop side (Ali's W3 + H1 + P1 + A3, OK'd lines AT-U1…AT-U6, 2026-12-09). The one place that
//! decides what may go to Attune and when:
//! - AT-U1 W3: tasks, budgets and receipts (amount read by the OCR from a phone photo). The photo stays on the laptop
//!   unless Ali ticks "send the photo too" on that receipt's card.
//! - AT-U3 A3: tasks go by themselves (if Ali's rule says so); every budget change and receipt asks Ali, with its
//!   numbers. Code checks the sums before the card is shown and again before it goes:
//!   spent before + receipts = spent now; total − spent now = left. Amounts are whole piastres, never floating point.
//!   Ali can change each rule (tasks: by themselves · ask · off; money: ask · off, never by itself) and stop the link.
//! - AT-U2/AT-U5: the phone pulls what is ready over the Attune channel; each item is marked delivered once; items
//!   from Attune (questions for the laptop's model, tasks) are taken once by id.
//! - AT-U4 P1: only Ali's paired devices (the phone link decides); nothing for other users.
//!
//! The format: `superapp_phonelink::attune::Msg` (v1), spec in docs/ATTUNE_LINK.md.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use superapp_phonelink::attune::{self, ApprovedBy, Kind, Msg, Seen};

// ------------------------------------------------------------------------------------------------ money, exactly
/// An amount as written (OCR or typed: "١٬٢٥٠٫٠٠ ج.م", "EGP 1,250", "1250 LE") → whole piastres. Err when it isn't a
/// clear amount ("1.250": 1.25 or 1250?), is negative, or has more than 2 decimals: then Ali types it.
pub fn piastres(text: &str) -> Result<i64, &'static str> {
    use superapp_tools::money::{parse_decimal, CURRENCIES};
    let mut t: String = text.chars().filter(|c| !matches!(*c, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}' | '\u{0640}')).collect::<String>().to_lowercase();
    if t.contains('-') || t.contains('−') { return Err("negative"); }
    // the currency's words, longest first ("جنيه مصري" before "جنيه"), only EGP here: Attune's money is in pounds
    let mut words: Vec<&str> = CURRENCIES.iter().find(|c| c.code == "EGP").map(|c| c.words.to_vec()).unwrap_or_default();
    words.push("ج م");
    words.push("ج");
    words.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
    for w in words {
        let alnum = w.chars().all(|c| c.is_alphanumeric() || c == ' ');
        if alnum {
            // whole words only ("le" inside another word is not the currency)
            let mut out = String::new();
            for part in t.split(' ') {
                if !out.is_empty() { out.push(' '); }
                if part != w { out.push_str(part); }
            }
            t = if w.contains(' ') { t.replace(w, " ") } else { out };
        } else { t = t.replace(w, " "); }
    }
    let t = t.trim().trim_end_matches(['.', ':']).trim();
    if t.is_empty() { return Err("no_amount"); }
    let f = parse_decimal(t)?;
    // n/d × 100, exact (d is a power of ten)
    let n: i128 = f.n.to_string().parse().map_err(|_| "too_big")?;
    let d: i128 = f.d.to_string().parse().map_err(|_| "too_big")?;
    let p = n.checked_mul(100).ok_or("too_big")?;
    if d == 0 || p % d != 0 { return Err("more_than_2_decimals"); }
    i64::try_from(p / d).map_err(|_| "too_big")
}

/// 125000 → "1,250.00"
pub fn show(p: i64) -> String {
    let neg = p < 0;
    let a = p.unsigned_abs();
    let int = (a / 100).to_string();
    let mut g = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 { g.push(','); }
        g.push(c);
    }
    format!("{}{g}.{:02}", if neg { "-" } else { "" }, a % 100)
}

/// A budget change as the card shows it; every number is checked against the others.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    pub name: String,
    pub total: i64,
    pub spent_before: i64,
    pub receipts: Vec<(String, i64)>,
    pub spent_now: i64,
    pub left: i64,
}

/// What the sums should be, when they aren't (told to the model, which fixes them before Ali sees the card).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Mismatch { pub spent_now: i64, pub left: i64 }

/// AT-U3: spent before + receipts = spent now; total − spent now = left.
pub fn check_budget(b: &Budget) -> Result<(), Mismatch> {
    let now = b.receipts.iter().try_fold(b.spent_before, |s, r| s.checked_add(r.1)).unwrap_or(i64::MAX);
    let left = b.total.saturating_sub(now);
    if now == b.spent_now && left == b.left && b.receipts.iter().all(|r| r.1 > 0) && b.total >= 0 && b.spent_before >= 0 { Ok(()) } else { Err(Mismatch { spent_now: now, left }) }
}

fn budget_body(b: &Budget) -> Value {
    json!({ "name": b.name, "currency": "EGP", "total": show(b.total), "spent_before": show(b.spent_before),
        "receipts": b.receipts.iter().map(|(l, a)| json!({ "label": l, "amount": show(*a) })).collect::<Vec<_>>(),
        "spent_now": show(b.spent_now), "left": show(b.left) })
}

/// The numbers back from a body (the last check before an item goes).
pub fn budget_of(body: &Value) -> Option<Budget> {
    let p = |k: &str| body.get(k).and_then(|v| v.as_str()).and_then(|s| piastres(s).ok());
    Some(Budget {
        name: body.get("name")?.as_str()?.to_string(), total: p("total")?, spent_before: p("spent_before")?,
        receipts: body.get("receipts")?.as_array()?.iter().map(|r| Some((r.get("label")?.as_str()?.to_string(), piastres(r.get("amount")?.as_str()?).ok()?))).collect::<Option<Vec<_>>>()?,
        spent_now: p("spent_now")?,
        // over budget: "left" is below zero ("-300.00"), found by the generator
        left: body.get("left").and_then(|v| v.as_str()).and_then(|s| match s.trim().strip_prefix('-') { Some(x) => piastres(x).ok().map(|v| -v), None => piastres(s).ok() })?,
    })
}

// ------------------------------------------------------------------------------------------------ rules and the outbox
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskRule { ByThemselves, Ask, Off }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoneyRule { Ask, Off }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rules { pub on: bool, pub tasks: TaskRule, pub budgets: MoneyRule, pub receipts: MoneyRule }
impl Default for Rules { fn default() -> Self { Rules { on: true, tasks: TaskRule::ByThemselves, budgets: MoneyRule::Ask, receipts: MoneyRule::Ask } } }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutState { Asking, Ready, Delivered, NotSent }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Out {
    pub msg: Msg,
    pub state: OutState,
    /// the receipt's photo on the laptop (it goes only if Ali ticks "send the photo too")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    #[serde(default)]
    pub send_photo: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Link {
    pub rules: Rules,
    pub out: Vec<Out>,
    /// from Attune: questions for the laptop's model and tasks, each once
    pub got: Vec<Msg>,
    pub seen: Seen,
    pub n: u64,
}

impl Link {
    fn new_id(&mut self, kind: Kind) -> String {
        self.n += 1;
        format!("{}-{}", match kind { Kind::Task => "t", Kind::Budget => "b", Kind::Receipt => "r", Kind::AskModel => "q" }, self.n)
    }

    /// A task (from the chat, the Organizer, a voice note). Goes by itself under the rule "by themselves".
    pub fn add_task(&mut self, title: &str, now: u64) -> Result<&Out, &'static str> {
        if !self.rules.on { return Err("link_off"); }
        let title = title.trim();
        if title.is_empty() { return Err("no_title"); }
        let (state, by) = match self.rules.tasks { TaskRule::Off => return Err("rule_off"), TaskRule::Ask => (OutState::Asking, None), TaskRule::ByThemselves => (OutState::Ready, Some(ApprovedBy::Rule)) };
        let id = self.new_id(Kind::Task);
        self.out.push(Out { msg: Msg { v: 1, kind: Kind::Task, id, made: now, body: json!({ "title": title }), approved_by: by }, state, photo: None, send_photo: false });
        Ok(self.out.last().unwrap())
    }

    /// A receipt from a phone photo: the amount as the OCR read it. Always asks (A3).
    pub fn add_receipt(&mut self, label: &str, amount_text: &str, budget: &str, photo: Option<String>, now: u64) -> Result<&Out, &'static str> {
        if !self.rules.on { return Err("link_off"); }
        if self.rules.receipts == MoneyRule::Off { return Err("rule_off"); }
        let p = piastres(amount_text)?;
        if p <= 0 { return Err("no_amount"); }
        if label.trim().is_empty() || budget.trim().is_empty() { return Err("bad_receipt"); }
        let id = self.new_id(Kind::Receipt);
        let body = json!({ "label": label.trim(), "amount": show(p), "currency": "EGP", "budget": budget.trim(), "photo": false });
        self.out.push(Out { msg: Msg { v: 1, kind: Kind::Receipt, id, made: now, body, approved_by: None }, state: OutState::Asking, photo, send_photo: false });
        Ok(self.out.last().unwrap())
    }

    /// A budget change. `b` may come from the model: its sums are checked first; a wrong one is refused with the
    /// right numbers (the model fixes it before Ali sees anything). Always asks (A3).
    pub fn add_budget(&mut self, b: &Budget, now: u64) -> Result<&Out, Result<Mismatch, &'static str>> {
        if !self.rules.on { return Err(Err("link_off")); }
        if self.rules.budgets == MoneyRule::Off { return Err(Err("rule_off")); }
        if b.name.trim().is_empty() { return Err(Err("bad_budget")); }
        check_budget(b).map_err(Ok)?;
        let id = self.new_id(Kind::Budget);
        self.out.push(Out { msg: Msg { v: 1, kind: Kind::Budget, id, made: now, body: budget_body(b), approved_by: None }, state: OutState::Asking, photo: None, send_photo: false });
        Ok(self.out.last().unwrap())
    }

    /// Ali's Send / Not now on an ask card. `photo` = "send the photo too" (receipts only).
    pub fn answer(&mut self, id: &str, yes: bool, photo: bool) -> Result<(), &'static str> {
        let on = self.rules.on;
        let o = self.out.iter_mut().find(|o| o.msg.id == id).ok_or("no_item")?;
        if o.state != OutState::Asking { return Err("already_answered"); }
        if !yes { o.state = OutState::NotSent; return Ok(()); }
        if !on { return Err("link_off"); }
        if o.msg.kind == Kind::Budget && budget_of(&o.msg.body).map(|b| check_budget(&b).is_err()).unwrap_or(true) { return Err("sums_wrong"); }
        o.send_photo = photo && o.msg.kind == Kind::Receipt && o.photo.is_some();
        if o.msg.kind == Kind::Receipt { o.msg.body["photo"] = json!(o.send_photo); }
        o.msg.approved_by = Some(ApprovedBy::Ali);
        o.state = OutState::Ready;
        Ok(())
    }

    /// The cards waiting for Ali, oldest first.
    pub fn asks(&self) -> Vec<&Out> { self.out.iter().filter(|o| o.state == OutState::Asking).collect() }

    /// What the phone may take now: ready items, oldest first, each checked again (format, money by Ali, sums).
    /// Nothing while the link is stopped.
    pub fn ready(&self) -> Vec<&Msg> {
        if !self.rules.on { return vec![]; }
        let mut v: Vec<(usize, &Out)> = self.out.iter().enumerate().filter(|(_, o)| o.state == OutState::Ready && attune::check(&o.msg).is_ok()
            && (o.msg.kind != Kind::Budget || budget_of(&o.msg.body).is_some_and(|b| check_budget(&b).is_ok()))).collect();
        v.sort_by_key(|(k, o)| (o.msg.made, *k));
        v.into_iter().map(|(_, o)| &o.msg).collect()
    }

    /// The phone says Attune has it: delivered, never offered again.
    pub fn delivered(&mut self, id: &str) -> bool {
        match self.out.iter_mut().find(|o| o.msg.id == id && o.state == OutState::Ready) { Some(o) => { o.state = OutState::Delivered; true } None => false }
    }

    /// One item from Attune (a question for the laptop's model, or a task Ali made there): taken once by id.
    pub fn from_attune(&mut self, m: Msg) -> Result<bool, &'static str> {
        if !self.rules.on { return Err("link_off"); }
        attune::check_from_attune(&m)?;
        if !self.seen.take(&m.id) { return Ok(false); }
        self.got.push(m);
        Ok(true)
    }

    /// The Attune channel's requests (from the phone link): pull · got · send.
    pub fn handle(&mut self, body: &Value) -> Value {
        if !self.rules.on { return json!({ "refused": "link_off" }); }
        match body.get("op").and_then(|v| v.as_str()) {
            Some("pull") => json!({ "items": self.ready().into_iter().take(20).cloned().collect::<Vec<_>>() }),
            Some("got") => {
                let ids: Vec<String> = body.get("ids").and_then(|v| v.as_array()).into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
                json!({ "delivered": ids.iter().filter(|i| self.delivered(i)).count() })
            }
            Some("send") => match serde_json::from_value::<Msg>(body.get("msg").cloned().unwrap_or(Value::Null)) {
                Ok(m) => { let id = m.id.clone(); match self.from_attune(m) { Ok(first) => json!({ "got": id, "again": !first }), Err(e) => json!({ "refused": e }) } }
                Err(_) => json!({ "refused": "bad_message" }),
            },
            _ => json!({ "refused": "bad_op" }),
        }
    }
}

// ------------------------------------------------------------------------------------------------ the app's desk
pub struct AttuneDesk { pub file: Option<PathBuf>, pub link: std::sync::Mutex<Link> }
impl AttuneDesk {
    pub fn open(file: Option<PathBuf>) -> Self {
        let link = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        AttuneDesk { file, link: std::sync::Mutex::new(link) }
    }
    pub fn with<T>(&self, f: impl FnOnce(&mut Link) -> T) -> T {
        let mut l = self.link.lock().unwrap_or_else(|e| e.into_inner());
        let out = f(&mut l);
        if let Some(p) = &self.file { if let Ok(b) = serde_json::to_vec_pretty(&*l) { let _ = crate::phone_app::write_atomic(p, &b); } }
        out
    }
    pub fn view(&self) -> Value {
        self.with(|l| json!({ "rules": l.rules, "asks": l.asks(), "ready": l.ready().len(), "delivered": l.out.iter().filter(|o| o.state == OutState::Delivered).count(),
            "counts": { "tasks": l.out.iter().filter(|o| o.msg.kind == Kind::Task && o.state != OutState::NotSent).count(),
                        "budgets": l.out.iter().filter(|o| o.msg.kind == Kind::Budget && o.state != OutState::NotSent).count(),
                        "receipts": l.out.iter().filter(|o| o.msg.kind == Kind::Receipt && o.state != OutState::NotSent).count() } }))
    }
}

#[tauri::command]
pub fn attune_view(desk: tauri::State<'_, AttuneDesk>) -> Value { desk.view() }
#[tauri::command]
pub fn attune_rules(desk: tauri::State<'_, AttuneDesk>, rules: Rules) -> Value { desk.with(|l| l.rules = rules); desk.view() }
#[tauri::command]
pub fn attune_answer(desk: tauri::State<'_, AttuneDesk>, id: String, yes: bool, photo: bool) -> Result<Value, String> {
    desk.with(|l| l.answer(&id, yes, photo)).map_err(String::from)?;
    Ok(desk.view())
}
