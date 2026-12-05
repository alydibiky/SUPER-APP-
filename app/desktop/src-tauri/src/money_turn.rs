//! A money question in the chat ("قطعة الغيار بـ 1.500 يورو، يعني كام جنيه؟"): Ali's picks M2, M5, M6
//! and the combined page U1–U6 (his OK, 2026-12-05).
//! - The AI model reads the amount and the currencies from the chat, like a person would (M6).
//! - Code checks that reading: the amount is really in Ali's words and is one way to read them; each
//!   currency is named in the message or the chat (`superapp_tools::money::check_read` / `check_currency`).
//!   Not sure, or the check fails → the app asks with choices (never a guess).
//! - The rate comes from the web (M2): open.er-api.com, 1 FROM = ? TO first (Ali's U4 note: "like
//!   Google: euro to SAR"); if that fails, the opposite rate; then through USD. ✓✓ when a second site
//!   shows the same rate (within 0.5 %).
//! - Code does the × and ÷ (`money::convert`), exact (U3: "if it's sure it can do the maths").
//! - Only the two currency codes go online, never Ali's amount.

use serde::{Deserialize, Serialize};
use superapp_engine::freesearch::{self, Web};
use superapp_engine::research::MoneyRead;
use superapp_tools::money::{self, Frac};

/// Ali's "Change" (or a choice he tapped): the amount as plain digits and the two codes.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct MoneyFix {
    pub amount: String,
    pub from: String,
    pub to: String,
}

/// One button: `kind` says what it changes (amount | from | to); `fix` is the whole question with it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct MoneyChoice {
    pub kind: String,
    pub fix: MoneyFix,
}

/// One rate used: 1 `from` = `rate` `to`; `back`: used the other way (÷).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct Hop {
    pub from: String,
    pub to: String,
    pub rate: String,
    pub back: bool,
}

/// The Money card (U1): result, rate, source and time, the computation, "I read … · Change".
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct MoneyCard {
    /// The amount exactly as Ali wrote it ("1.500"); empty when he picked it with a button.
    pub amount_text: String,
    /// The amount as code read it, in its currency's decimals ("1,500.00").
    pub amount: String,
    pub from: String,
    pub to: String,
    /// The result, rounded to the target's decimals ("80,505.00").
    pub value: String,
    /// 1 FROM = this TO (what the maths used, 6 decimals when below 1, else 4).
    pub rate: String,
    pub hops: Vec<Hop>,
    /// direct | opposite | via_usd
    pub route: String,
    /// The rate site, and when it updated its rates (its own words).
    pub source: String,
    pub updated: String,
    /// ✓✓: another site with the same rate (its address), if found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second: Option<String>,
    /// A saved copy was used because the internet failed: "may be old".
    #[serde(default)]
    pub old: bool,
    /// The model's one line on how it read anything unclear (empty if none).
    #[serde(default)]
    pub read: String,
    /// Who read the question: model | code | ali
    pub by: String,
    /// The other ways to read it, as buttons (U2 "Change").
    #[serde(default)]
    pub others: Vec<MoneyChoice>,
}

/// The app asks instead of guessing (U5): why, and the choices as buttons.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct MoneyAsk {
    /// amount (1.5 or 1,500?) | currency (which dinar?) | target (to what?) | unsure (the model said so) | not_in_text
    pub why: String,
    /// Ali's own words for the part asked about ("1.500", "دينار").
    pub word: String,
    pub choices: Vec<MoneyChoice>,
}

/// What code decided about the question.
#[derive(Clone, Debug, PartialEq)]
pub enum Reading {
    Sure {
        amount: Frac,
        amount_text: String,
        from: String,
        to: String,
        read: String,
        by: &'static str,
        others: Vec<MoneyChoice>,
    },
    Ask(MoneyAsk),
}

/// Plain digits for a button: "1500", "1.5" (no thousands commas, so the button sends it back exactly).
pub fn plain(f: &Frac, places: u32) -> String {
    let s = f.show(places + 3).replace(',', "");
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    };
    if s.is_empty() {
        "0".into()
    } else {
        s
    }
}

fn places(code: &str) -> u32 {
    money::currency(code).map_or(2, |c| c.places)
}

fn choice(kind: &str, amount: &Frac, from: &str, to: &str) -> MoneyChoice {
    MoneyChoice {
        kind: kind.into(),
        fix: MoneyFix {
            amount: plain(amount, places(from)),
            from: from.into(),
            to: to.into(),
        },
    }
}

/// The text right after the first standalone `amount_text` in Ali's message (for "5 آلاف").
fn after<'a>(text: &'a str, amount_text: &str) -> &'a str {
    text.find(amount_text)
        .map_or("", |p| &text[p + amount_text.len()..])
}

/// Read a money question. `m`, `from`, `to`: the model's plan (codes already known currencies);
/// `chat`: the recent chat as text; `fix`: Ali's button. None = not a money-amount question
/// (the plain rate turn answers it).
pub fn read(
    text: &str,
    chat: &str,
    m: Option<&MoneyRead>,
    from: Option<&str>,
    to: Option<&str>,
    fix: Option<&MoneyFix>,
) -> Option<Reading> {
    // 1) Ali's own button wins: his amount and codes, checked to be real
    if let Some(f) = fix {
        let (Some(a), Some(fc), Some(tc)) = (
            money::plain_number(&f.amount),
            money::currency(&f.from),
            money::currency(&f.to),
        ) else {
            return None;
        };
        if !money::positive(&a) || fc.code == tc.code {
            return None;
        }
        return Some(Reading::Sure {
            amount: a,
            amount_text: String::new(),
            from: fc.code.into(),
            to: tc.code.into(),
            read: String::new(),
            by: "ali",
            others: vec![],
        });
    }
    // 2) the model's reading, checked by code
    if let (Some(m), Some(f), Some(t)) = (m, from, to) {
        let amount = money::check_read(text, &m.amount_text, &m.amount);
        let cf = money::check_currency(text, chat, f, false);
        let ct = money::check_currency(text, chat, t, true);
        match (amount, cf, ct) {
            (Ok((a, other_amounts)), Some(of), Some(ot)) if money::positive(&a) && f != t => {
                let mut others: Vec<MoneyChoice> = other_amounts
                    .iter()
                    .filter(|x| money::positive(x))
                    .map(|x| choice("amount", x, f, t))
                    .collect();
                others.extend(
                    of.iter()
                        .filter(|c| **c != t)
                        .map(|c| choice("from", &a, c, t)),
                );
                others.extend(
                    ot.iter()
                        .filter(|c| **c != f)
                        .map(|c| choice("to", &a, f, c)),
                );
                if !m.sure {
                    // U3: the maths only when sure; else Ali picks (his reading first)
                    let mut choices = vec![choice("amount", &a, f, t)];
                    choices.extend(others);
                    return Some(Reading::Ask(MoneyAsk {
                        why: "unsure".into(),
                        word: m.amount_text.clone(),
                        choices,
                    }));
                }
                return Some(Reading::Sure {
                    amount: a,
                    amount_text: m.amount_text.clone(),
                    from: f.into(),
                    to: t.into(),
                    read: m.read.clone(),
                    by: "model",
                    others,
                });
            }
            // the model read a number that isn't one way to read Ali's words: ask with the real readings
            (Err(money::ReadError::WrongValue), Some(_), Some(_)) if f != t => {
                let all = money::readings(&m.amount_text, after(text, &m.amount_text));
                let choices: Vec<MoneyChoice> = all
                    .iter()
                    .filter(|x| money::positive(x))
                    .map(|x| choice("amount", x, f, t))
                    .collect();
                if !choices.is_empty() {
                    return Some(Reading::Ask(MoneyAsk {
                        why: "amount".into(),
                        word: m.amount_text.clone(),
                        choices,
                    }));
                }
            }
            _ => {}
        }
    }
    // 3) code's own reading (the model gave none, or its reading failed the check)
    match money::parse_ask(text)? {
        Ok(a) if !money::positive(&a.amount) => None, // "0 دولار": nothing to convert (found by a mutation check)
        Ok(a) => {
            let all = money::readings(&a.amount_text, after(text, &a.amount_text));
            let others = all
                .iter()
                .filter(|x| !money::same(x, &a.amount) && money::positive(x))
                .map(|x| choice("amount", x, a.from, a.to))
                .collect();
            Some(Reading::Sure {
                amount: a.amount,
                amount_text: a.amount_text,
                from: a.from.into(),
                to: a.to.into(),
                read: String::new(),
                by: "code",
                others,
            })
        }
        Err(money::AskError::AmbiguousNumber(raw)) => {
            // the currencies from the model's plan when it has them, else nothing to offer but asking
            let (f, t) = (from?, to?);
            let all = money::readings(&raw, after(text, &raw));
            let choices: Vec<MoneyChoice> = all
                .iter()
                .filter(|x| money::positive(x))
                .map(|x| choice("amount", x, f, t))
                .collect();
            (!choices.is_empty()).then(|| {
                Reading::Ask(MoneyAsk {
                    why: "amount".into(),
                    word: raw.trim().into(),
                    choices,
                })
            })
        }
        Err(money::AskError::AmbiguousCurrency(w)) => {
            let fam = money::FAMILIES
                .iter()
                .find(|(x, _)| *x == w)
                .map(|(_, f)| *f)
                .unwrap_or(&[]);
            let amount = digits_amount(text)?;
            let other = to.or(from).filter(|c| !fam.contains(c)).unwrap_or("EGP");
            let choices = fam
                .iter()
                .map(|c| choice("from", &amount, c, other))
                .collect();
            Some(Reading::Ask(MoneyAsk {
                why: "currency".into(),
                word: w,
                choices,
            }))
        }
        Err(money::AskError::NoTarget(f)) => {
            let amount = digits_amount(text)?;
            let choices = ["EGP", "USD", "EUR", "SAR"]
                .iter()
                .filter(|c| **c != f)
                .map(|c| choice("to", &amount, f, c))
                .collect();
            Some(Reading::Ask(MoneyAsk {
                why: "target".into(),
                word: f.into(),
                choices,
            }))
        }
    }
}

/// The first plain amount in the text that reads one way only (for buttons that change a currency).
fn digits_amount(text: &str) -> Option<Frac> {
    let t: String = text
        .chars()
        .map(|c| {
            if c.is_ascii_digit() || ('٠'..='٩').contains(&c) || matches!(c, ',' | '.' | '٬' | '٫')
            {
                c
            } else {
                ' '
            }
        })
        .collect();
    let w = t.split_whitespace().next()?;
    let r = money::readings(w, after(text, w));
    (r.len() == 1).then(|| r[0].clone())
}

/// One rate page from open.er-api.com: 1 base = ? want.
fn er(web: &dyn Web, base: &str, want: &str) -> Option<freesearch::Rate> {
    let url = freesearch::rate_url(base)?;
    let g = web.get(&url).ok().filter(|g| g.status == 200)?;
    freesearch::parse_rate(&g.body, base, want)
}

/// The site's rate is a machine number ("7.245" = seven point two four five, never 7,245): written
/// with at least 4 decimals so the money reader can't take it as thousands (found by the generator:
/// "7.245" and "0.709" were refused as two-way and the conversion failed).
fn as_rate(r: &freesearch::Rate) -> Option<money::Rate> {
    let f = money::plain_number(&r.value)?;
    let decimals = r.value.split_once('.').map_or(0, |x| x.1.len()) as u32;
    Some(money::Rate {
        from: r.from.clone(),
        to: r.to.clone(),
        rate: f.show(decimals.max(4)),
        day: r.updated.clone(),
        source: "open.er-api.com".into(),
    })
}

/// The rates from the web (U4): direct first, then the opposite one, then through USD.
/// None = no rate could be fetched (no internet and no saved copy).
pub fn fetch(
    web: &dyn Web,
    from: &str,
    to: &str,
) -> Option<(Vec<money::Rate>, &'static str, String)> {
    if let Some((r, m)) = er(web, from, to).and_then(|r| Some((as_rate(&r)?, r))) {
        return Some((vec![r], "direct", m.updated));
    }
    if let Some((r, m)) = er(web, to, from).and_then(|r| Some((as_rate(&r)?, r))) {
        return Some((vec![r], "opposite", m.updated));
    }
    if from != "USD" && to != "USD" {
        if let (Some(a), Some(b)) = (er(web, "USD", from), er(web, "USD", to)) {
            if let (Some(x), Some(y)) = (as_rate(&a), as_rate(&b)) {
                return Some((vec![x, y], "via_usd", a.updated));
            }
        }
    }
    None
}

/// Numbers in a line of text, read one way only ("4.07", "1,234.5").
fn numbers_in(s: &str) -> Vec<Frac> {
    s.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
        .map(|w| w.trim_matches(|c| c == '.' || c == ','))
        .filter(|w| w.chars().any(|c| c.is_ascii_digit()))
        .filter_map(|w| money::parse_decimal(w).ok())
        .collect()
}

/// ✓✓: another site in a search for "1 FROM to TO" shows the same rate (or its opposite) within
/// 0.5 %, on a result that names both codes. Only the two codes are searched.
pub fn second_site(web: &dyn Web, from: &str, to: &str, rate: &Frac) -> Option<String> {
    let m = freesearch::search(web, &format!("1 {from} to {to}"), false).ok()?;
    let inv = rate.inv();
    for h in m.hits {
        if h.url.contains("er-api.com") {
            continue;
        }
        let hay = format!("{} {}", h.title, h.snippet);
        let up = hay.to_ascii_uppercase();
        let named = |c: &str| {
            up.split(|ch: char| !ch.is_ascii_alphabetic())
                .any(|w| w == c)
        };
        if !(named(from) && named(to)) {
            continue;
        }
        if numbers_in(&hay)
            .iter()
            .any(|x| money::near(x, rate, 5) || money::near(x, &inv, 5))
        {
            return Some(
                h.url
                    .split('/')
                    .nth(2)
                    .unwrap_or(&h.url)
                    .trim_start_matches("www.")
                    .to_string(),
            );
        }
    }
    None
}

/// Code does the maths with the fetched rates and fills the card. Err: the rates don't connect.
pub fn card(
    amount: &Frac,
    amount_text: &str,
    from: &str,
    to: &str,
    rates: &[money::Rate],
    route: &str,
    updated: &str,
) -> Result<MoneyCard, money::MoneyError> {
    let c = money::convert(amount, from, to, rates)?;
    let one = money::div(&c.exact, amount);
    // small rates (1 EGP = 0.0203 USD) keep more decimals, so the line stays useful
    let rate = one.show(if one.n < one.d { 6 } else { 4 });
    let hops = c
        .used
        .iter()
        .map(|(i, back)| Hop {
            from: rates[*i].from.clone(),
            to: rates[*i].to.clone(),
            rate: rates[*i].rate.clone(),
            back: *back,
        })
        .collect();
    Ok(MoneyCard {
        amount_text: amount_text.into(),
        amount: amount.show(places(from)),
        from: from.into(),
        to: to.into(),
        value: c.value,
        rate,
        hops,
        route: route.into(),
        source: "open.er-api.com".into(),
        updated: updated.into(),
        second: None,
        old: false,
        read: String::new(),
        by: String::new(),
        others: vec![],
    })
}

/// The answer line code writes (kept in the chat history; the card shows the rest).
pub fn answer(c: &MoneyCard, arabic: bool) -> String {
    let old = if c.old {
        if arabic {
            " (سعر محفوظ، ممكن يكون قديم)"
        } else {
            " (a saved rate, may be old)"
        }
    } else {
        ""
    };
    if arabic {
        format!(
            "{} {} = {} {}\nالسعر: 1 {} = {} {} من {}{old}",
            c.amount, c.from, c.value, c.to, c.from, c.rate, c.to, c.source
        )
    } else {
        format!(
            "{} {} = {} {}\nRate: 1 {} = {} {} from {}{old}",
            c.amount, c.from, c.value, c.to, c.from, c.rate, c.to, c.source
        )
    }
}

/// The question code writes when it asks (the buttons do the rest).
pub fn ask_line(a: &MoneyAsk, arabic: bool) -> String {
    match (a.why.as_str(), arabic) {
        ("amount", true) => format!("تقصد كام بـ «{}»؟ اختار:", a.word),
        ("amount", false) => format!("Which amount do you mean by “{}”? Pick one:", a.word),
        ("currency", true) => format!("«{}» أنهي بلد؟ اختار:", a.word),
        ("currency", false) => format!("Which “{}” do you mean? Pick one:", a.word),
        ("target", true) => "أحوّل لأنهي عملة؟ اختار:".into(),
        ("target", false) => "Convert to which currency? Pick one:".into(),
        (_, true) => "مش متأكد فهمت المبلغ صح. اختار:".into(),
        (_, false) => "I'm not sure I read the amount right. Pick one:".into(),
    }
}

/// No rate at all (offline, nothing saved): say so, never invent one.
pub fn cant_line(from: &str, to: &str, arabic: bool) -> String {
    if arabic {
        format!("مش قادر أجيب سعر {from} ← {to} دلوقتي (مفيش نت ومفيش سعر محفوظ). مش هخمّن سعر.")
    } else {
        format!("I can't get the {from} → {to} rate right now (no internet and no saved rate). I won't guess one.")
    }
}
