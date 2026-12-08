//! Web search, decided by code before anything is sent:
//! - `needs_web`: does this question need the internet (today's prices/rates, news, weather, match
//!   results, a link, "latest", or Ali asked for it)? Sums, dates, his files and explanations never do.
//! - `private_parts`: what in the question is private (phone numbers, amounts of money, emails,
//!   national ID numbers, names Ali's data knows). Private questions always ask first.
//! - `without_private`: the same question with the private parts taken out, offered as the search.
//!
//! Nothing here touches the network: it only reads the text.

use crate::jobs::{clean, has_phrase, strip_prefixes};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebReason {
    /// Ali asked for it: "search the web", "دوّر على النت", "google it".
    Asked,
    /// A website address is in the message.
    Link,
    /// A currency rate (dollar, euro, riyal…), which changes every day.
    Rate,
    /// A price "today", "now", "this week", "currently".
    PriceNow,
    News,
    Weather,
    /// A match or game result.
    Results,
    /// "latest version", "newest", "أحدث".
    Latest,
}

const ASKED: &[&str] = &[
    "search the web", "search online", "search the internet", "look it up online", "look up online", "check online", "google it", "on google",
    "on the internet", "from the internet", "web search", "browse the web",
    "دور على النت", "دورلي على النت", "دور لي على النت", "ابحث على النت", "ابحث في النت", "ابحث على الانترنت", "ابحث في الانترنت", "من النت",
    "على النت", "على الانترنت", "من الانترنت", "على جوجل", "في جوجل", "اعمل سيرش", "شوف على النت",
    "dawar 3al net", "dawarly 3al net", "3al net", "mn el net",
];
const CURRENCY: &[&str] = &["dollar", "dollars", "usd", "euro", "euros", "eur", "riyal", "riyals", "sar", "dirham", "aed", "pound sterling", "gbp", "yuan", "lira", "دولار", "يورو", "ريال", "درهم", "استرليني", "يوان", "ليره", "العمله", "عمله"];
const RATE_WORDS: &[&str] = &["rate", "price", "exchange", "سعر", "بكام", "كام", "صرف", "تمن", "si3r", "b kam", "bkam"];
const PRICE: &[&str] = &["price", "prices", "cost", "how much", "سعر", "اسعار", "بكام", "تمن", "يتباع", "si3r", "as3ar", "bkam"];
const NOW: &[&str] = &[
    "today", "now", "right now", "currently", "current", "this week", "this month", "these days", "latest", "live",
    "النهارده", "النهاردة", "دلوقتي", "حاليا", "الحالي", "اليوم", "الايام دي", "الاسبوع ده", "الشهر ده", "النهارده كام", "اتغير", "اتغيرت", "زاد", "غلي", "نزل", "changed", "went up", "go up", "going up", "went down",
    "elnaharda", "el naharda", "delwa2ty", "dlw2ty",
];
const NEWS: &[&str] = &["اخر الاخبار", "عمل ايه امبارح", "عملوا ايه امبارح", "حصل امبارح", "last night", "traffic", "زحمه", "الطريق مفتوح", "road open", "road closed", "الطريق مقفول", "news", "headlines", "what happened", "breaking", "اخبار", "خبر", "ايه اللي حصل", "حصل ايه", "عاجل", "akhbar"];
const WEATHER: &[&str] = &["مطر", "بتمطر", "rain", "raining", "weather", "forecast", "temperature", "will it rain", "طقس", "الجو", "درجه الحراره", "هتمطر", "حراره الجو", "el gaw"];
const RESULTS: &[&str] = &["score", "who won", "match result", "final score", "نتيجه الماتش", "نتيجه ماتش", "مين كسب", "الماتش خلص", "مين فاز"];
const LATEST: &[&str] = &["latest version", "newest version", "latest update", "latest release", "most recent", "اخر اصدار", "احدث اصدار", "احدث نسخه", "اخر تحديث", "احدث"];
/// Questions about Ali's own files are answered from the laptop, never from the web.
const OWN_FILES: &[&str] = &["my files", "my documents", "my notes", "my pdf", "ملفاتي", "ملفاتى", "مستنداتي", "ملاحظاتي", "الملفات بتاعتي", "fel file"];

/// Every word in cleaned form with Arabic prefixes taken off (والدولار → دولار), joined back with spaces.
fn bare_text(c: &str) -> String {
    c.split(|ch: char| !(ch.is_alphanumeric() || ch == '_')).filter(|w| !w.is_empty()).map(strip_prefixes).collect::<Vec<_>>().join(" ")
}

/// A web address in the message. An email (has "@") is not one: "ali.client@example.com" was read as
/// a link and sent plain questions to the web (found by the chat's generator).
fn has_link(raw: &str) -> bool {
    raw.split_whitespace().any(|w| {
        let w = w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        w.starts_with("http://") || w.starts_with("https://") || w.starts_with("www.")
            || !w.contains('@') && [".com", ".eg", ".org", ".net", ".io", ".gov", ".edu", ".co"].iter().any(|t| w.ends_with(t) || w.contains(&format!("{t}/"))) && w.contains('.') && w.chars().next().is_some_and(|c| c.is_ascii_alphanumeric()) && !w.chars().any(|c| c.is_ascii_digit() && w.chars().all(|d| d.is_ascii_digit() || d == '.'))
    })
}

/// Why this question needs the internet, or None (then the laptop answers).
pub fn needs_web(text: &str) -> Option<WebReason> {
    // punctuation becomes spaces, so "اليوم؟" is still the word "اليوم"
    let c: String = clean(text).chars().map(|ch| if ch.is_alphanumeric() || ch == '_' || ch == ' ' || ch == '.' || ch == '\'' { ch } else { ' ' }).collect();
    let mut c = format!(" {} ", c.split_whitespace().collect::<Vec<_>>().join(" "));
    // "في اليوم" / "per day" is a rate per day, not "today" (found by the generator:
    // "احسبلي سعر الإيجار ب ٢٠٠٠ في اليوم" was sent to the web)
    for per_day in ["في اليوم الواحد", "في اليوم", "كل يوم", "per day", "a day", "each day", "every day"] {
        c = c.replace(&format!(" {} ", clean(per_day)), " ");
    }
    let c = c.trim().to_string();
    let bare = bare_text(&c);
    if has_phrase(&c, OWN_FILES).is_some() || has_phrase(&bare, OWN_FILES).is_some() { return None; }
    if has_phrase(&c, ASKED).is_some() || has_phrase(&bare, ASKED).is_some() { return Some(WebReason::Asked); }
    if has_link(&text.chars().filter(|c| !INVISIBLE(*c)).collect::<String>()) { return Some(WebReason::Link); }
    let word_in = |list: &[&str]| has_phrase(&c, list).is_some() || has_phrase(&bare, list).is_some();
    if word_in(CURRENCY) && (word_in(RATE_WORDS) || word_in(NOW)) { return Some(WebReason::Rate); }
    if word_in(PRICE) && word_in(NOW) { return Some(WebReason::PriceNow); }
    if word_in(WEATHER) { return Some(WebReason::Weather); }
    if word_in(RESULTS) { return Some(WebReason::Results); }
    if word_in(NEWS) { return Some(WebReason::News); }
    if word_in(LATEST) { return Some(WebReason::Latest); }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrivateKind { Phone, Money, Email, NationalId, Name }

/// One private thing, as Ali wrote it (`text`), and where it is (char offsets, end not included).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Private { pub kind: PrivateKind, pub text: String, pub start: usize, pub end: usize }

fn digit(c: char) -> Option<u32> {
    match c {
        '0'..='9' => Some(c as u32 - '0' as u32),
        '٠'..='٩' => Some(c as u32 - '٠' as u32),
        '۰'..='۹' => Some(c as u32 - '۰' as u32),
        _ => None,
    }
}
const INVISIBLE: fn(char) -> bool = |c| matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}' | '\u{061C}');

const MONEY_AFTER: &[&str] = &["جنيه", "جنيها", "جنيهات", "جنية", "ج", "ج.م", "egp", "le", "l.e", "pounds", "pound", "usd", "dollars", "dollar", "دولار", "eur", "euro", "euros", "يورو", "ريال", "sar", "aed", "درهم", "الف", "ألف", "k", "مليون", "million"];
const MONEY_BEFORE: &[&str] = &["$", "€", "£", "egp", "usd", "le", "l.e", "ج.م"];

/// One number (start..end in chars, `ds` its digits) as a phone, an ID or an amount, or None.
fn classify(ch: &[char], start: usize, end: usize, ds: &str, joined: bool) -> Option<Private> {
    let span = |s: usize, e: usize| ch[s..e].iter().collect::<String>();
    let plus = ch[start] == '+';
    let n = ds.len();
    let has_sep = ch[start..end].iter().any(|c| matches!(c, ' ' | '-'));
    let phone = (n == 11 && ds.starts_with("01") && matches!(ds.as_bytes()[2], b'0' | b'1' | b'2' | b'5'))
        || (n == 12 && ds.starts_with("201") && plus)
        || (n == 14 && ds.starts_with("00201"))
        || ((9..=10).contains(&n) && ds.starts_with('0') && matches!(ds.as_bytes()[1], b'2' | b'3' | b'4' | b'5' | b'6' | b'8' | b'9') && has_sep);
    if phone { return Some(Private { kind: PrivateKind::Phone, text: span(start, end), start, end }); }
    if joined { return None; } // only phones are written in spaced groups
    let glued: String = ch[end..].iter().take_while(|c| c.is_alphabetic()).collect();
    if !glued.is_empty() {
        // "5000جنيه" / "5000EGP" is money; "50ton", "3days" are not private
        let g = clean(&glued);
        if MONEY_AFTER.iter().any(|m| g == clean(m)) {
            let e = end + glued.chars().count();
            return Some(Private { kind: PrivateKind::Money, text: span(start, e), start, end: e });
        }
        return None;
    }
    if n == 14 && matches!(ds.as_bytes()[0], b'2' | b'3') && !ch[start..end].iter().any(|c| matches!(c, ',' | '.' | '،' | '٬' | '٫' | '-')) {
        return Some(Private { kind: PrivateKind::NationalId, text: span(start, end), start, end });
    }
    // money: a currency word right after (one space allowed) or a sign/code right before
    let after: String = ch[end..].iter().skip_while(|c| **c == ' ' || INVISIBLE(**c)).take_while(|c| c.is_alphabetic() || **c == '.').collect();
    let after_c = clean(&after);
    let after_c = after_c.trim_end_matches('.');
    let (bk, before): (usize, String) = { let mut j = start; while j > 0 && (ch[j - 1] == ' ' || INVISIBLE(ch[j - 1])) { j -= 1; } let mut k = j; while k > 0 && !ch[k - 1].is_whitespace() { k -= 1; } (k, ch[k..j].iter().collect()) };
    let before_c = clean(&before);
    // If the currency word already follows another number ("4674859 EGP ٣ ايام"), it belongs to that
    // one; the next number only shares it if it looks like an amount itself (4+ digits or commas).
    let prev_is_number = { let mut k = bk; while k > 0 && (ch[k - 1] == ' ' || INVISIBLE(ch[k - 1])) { k -= 1; } k > 0 && digit(ch[k - 1]).is_some() };
    let commas = ch[start..end].iter().any(|c| matches!(c, ',' | '٬' | '،'));
    let year = n == 4 && !commas && ds.parse::<u32>().is_ok_and(|y| (1900..=2100).contains(&y)); // "EGP 2026 contract": a year
    let amount_like = (n >= 4 && !year) || commas;
    let before_money = !before.is_empty() && MONEY_BEFORE.iter().any(|m| before_c == clean(m));
    // A currency right before it, not already used by an earlier number, wins ("EGP 2,032,338 EGP 608,516").
    if before_money && !prev_is_number {
        return Some(Private { kind: PrivateKind::Money, text: span(bk, end), start: bk, end });
    }
    if !after.is_empty() && MONEY_AFTER.iter().any(|m| after_c == clean(m).trim_end_matches('.')) {
        let mut e = end;
        while e < ch.len() && (ch[e] == ' ' || INVISIBLE(ch[e])) { e += 1; }
        let mut e2 = e + after.chars().count();
        while e2 > e && ch[e2 - 1] == '.' && !clean(&after).ends_with("l.e") && !clean(&after).ends_with("ج.م") { e2 -= 1; } // a full stop after "جنيه." is not part of it
        return Some(Private { kind: PrivateKind::Money, text: span(start, e2), start, end: e2 });
    }
    if before_money && amount_like {
        return Some(Private { kind: PrivateKind::Money, text: span(bk, end), start: bk, end });
    }
    None
}

/// Private things in the question. `names` are names Ali's own data knows (clients, people); the
/// app passes them in, nothing here invents a name.
pub fn private_parts(text: &str, names: &[String]) -> Vec<Private> {
    let ch: Vec<char> = text.chars().collect();
    let mut out: Vec<Private> = Vec::new();
    let span = |s: usize, e: usize| ch[s..e].iter().collect::<String>();
    // 1) numbers: each space-free group of digits (with - , . ، ٬ ٫ inside) is read on its own; then a
    //    few neighbouring groups (one space apart) are tried together, longest first, so "010 1234 5678"
    //    is one phone but "٣ ايام 2026 01012345678" is three numbers (found by the generator).
    let mut groups: Vec<(usize, usize)> = Vec::new(); // char start, end
    let mut i = 0;
    while i < ch.len() {
        let plus = ch[i] == '+' && ch.get(i + 1).and_then(|c| digit(*c)).is_some();
        if digit(ch[i]).is_none() && !plus { i += 1; continue; }
        // a digit glued to letters before it (LTM1200, far2, 3ayez) is part of a word
        if i > 0 && ch[i - 1].is_alphabetic() { while i < ch.len() && (digit(ch[i]).is_some() || ch[i].is_alphabetic()) { i += 1; } continue; }
        let start = i;
        if plus { i += 1; }
        let mut end = i;
        while i < ch.len() {
            if digit(ch[i]).is_some() { i += 1; end = i; continue; }
            if (matches!(ch[i], '-' | ',' | '.' | '،' | '٬' | '٫') || INVISIBLE(ch[i])) && ch.get(i + 1).is_some_and(|c| digit(*c).is_some() || INVISIBLE(*c)) { i += 1; continue; }
            break;
        }
        groups.push((start, end));
    }
    // One or two spaces (typed twice by mistake: "+20  100  123  4567" was missed and would have been
    // sent, found by the chat's generator), never a line break.
    let gap_ok = |a: usize, b: usize| a <= b && ch[a..b].iter().all(|c| *c == ' ' || INVISIBLE(*c)) && (1..=2).contains(&ch[a..b].iter().filter(|c| **c == ' ').count());
    let digits_of = |s: usize, e: usize| ch[s..e].iter().filter_map(|c| digit(*c)).map(|d| char::from_digit(d, 10).unwrap()).collect::<String>();
    let mut g = 0;
    while g < groups.len() {
        let mut took = None;
        let mut last = g;
        while last + 1 < groups.len() && last < g + 4 && gap_ok(groups[last].1, groups[last + 1].0) { last += 1; }
        for j in (g..=last).rev() {
            let (start, end) = (groups[g].0, groups[j].1);
            if let Some(p) = classify(&ch, start, end, &digits_of(start, end), j > g) { took = Some((p, j)); break; }
        }
        match took { Some((p, j)) => { out.push(p); g = j + 1; } None => g += 1 }
    }
    // 2) emails
    let mut from = 0;
    for w in text.split(char::is_whitespace) {
        let at = text[from..].find(w).map(|p| from + p).unwrap_or(from);
        from = at + w.len();
        let t = w.trim_matches(|c: char| matches!(c, ',' | '.' | '،' | '?' | '؟' | '!' | '(' | ')' | '"' | '\''));
        if let Some((a, d)) = t.split_once('@') {
            if !a.is_empty() && d.contains('.') && !d.starts_with('.') && !d.ends_with('.') {
                let off = w.find(t).unwrap_or(0);
                let s = text[..at + off].chars().count();
                out.push(Private { kind: PrivateKind::Email, text: t.to_string(), start: s, end: s + t.chars().count() });
            }
        }
    }
    // 3) names Ali's data knows, matched in any spelling (أ/ا, ة/ه, case), as whole words
    let lower: Vec<String> = ch.iter().map(|c| clean(&c.to_string())).collect();
    for name in names {
        let want: Vec<String> = name.chars().map(|c| clean(&c.to_string())).collect();
        let want: Vec<&String> = want.iter().filter(|s| !s.is_empty()).collect();
        if want.is_empty() { continue; }
        let mut s = 0;
        while s < ch.len() {
            // compare ignoring marks in the text
            let mut j = s;
            let mut k = 0;
            while j < ch.len() && k < want.len() {
                if lower[j].is_empty() { j += 1; continue; }
                if lower[j] != *want[k] { break; }
                j += 1; k += 1;
            }
            let word = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric());
            if k == want.len() && !word(if s == 0 { None } else { ch.get(s - 1) }) && !word(ch.get(j)) && !lower[s].is_empty() {
                out.push(Private { kind: PrivateKind::Name, text: span(s, j), start: s, end: j });
                s = j;
            } else { s += 1; }
        }
    }
    out.sort_by_key(|p| (p.start, p.end));
    // Overlapping finds ("50 EGP 1,000": is EGP after 50 or before 1,000?) are merged into one, so
    // nothing private is left behind when they are taken out.
    let mut merged: Vec<Private> = Vec::new();
    for p in out {
        match merged.last_mut() {
            Some(a) if p.start < a.end => { a.end = a.end.max(p.end); a.text = ch[a.start..a.end].iter().collect(); }
            _ => merged.push(p),
        }
    }
    merged
}

/// The question with the private parts taken out (and the spaces tidied), for "search without them".
pub fn without_private(text: &str, parts: &[Private]) -> String {
    let ch: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    for p in parts {
        if p.start < i { continue; }
        out.extend(&ch[i..p.start]);
        out.push(' ');
        i = p.end;
    }
    out.extend(&ch[i..]);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
