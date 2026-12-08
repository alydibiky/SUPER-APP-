//! S (strength tests, Ali's OK S-U1–S-U5, 2026-12-06): questions in five areas × five levels, made from
//! random parts like the 10,000-case tests, each with an exact answer worked out here by code; and the grader
//! that reads an AI answer and says right or wrong (AI1: the model answers, code checks).
//!
//! Areas: Maths, Egyptian Arabic, Documents, Coding, Crane work. Level 1 = easy … 5 = very hard.

use crate::research::plain;
use crate::rng::Rng;

pub const AREAS: [&str; 5] = ["maths", "arabic", "documents", "coding", "crane"];
pub const LEVELS: u8 = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub area: &'static str,
    pub level: u8,
    pub text: String,
    /// Every number the right answer must give (plain form: "6350", "12.5", "-3").
    pub numbers: Vec<String>,
    /// Words the right answer must hold (any one of each group), e.g. the client's name.
    pub words: Vec<Vec<String>>,
    /// The answer must be written in Arabic (Egyptian Arabic area).
    pub arabic: bool,
}

/// The same number as text, the way `plain` writes it ("12.50" → "12.5").
fn num(x: f64) -> String {
    let r = (x * 100.0).round() / 100.0;
    let s = format!("{r:.2}");
    let neg = s.starts_with('-');
    let p = plain(s.trim_start_matches('-'));
    if neg && p != "0" { format!("-{p}") } else { p }
}

/// Arabic-Indic digits for an Egyptian question ("1700" → "١٧٠٠").
pub fn eastern(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('٠' as u32 + (c as u32 - '0' as u32)).unwrap() } else { c }).collect()
}

fn pick<'a>(r: &mut Rng, xs: &[&'a str]) -> &'a str { xs[r.range(0, xs.len() as u64 - 1) as usize] }

/// One question of `area` at `level` (1–5).
pub fn question(r: &mut Rng, area: &'static str, level: u8) -> Question {
    let mut q = Question { area, level, text: String::new(), numbers: vec![], words: vec![], arabic: false };
    let n = |r: &mut Rng, lo: i64, hi: i64| lo + r.range(0, (hi - lo) as u64) as i64;
    match (area, level) {
        ("maths", 1) => { let (a, b) = (n(r, 10, 99), n(r, 10, 99)); q.text = format!("What is {a} + {b}?"); q.numbers = vec![num((a + b) as f64)]; }
        ("maths", 2) => { let (a, b) = (n(r, 101, 999), n(r, 11, 99)); q.text = format!("What is {a} × {b}?"); q.numbers = vec![num((a * b) as f64)]; }
        ("maths", 3) => { let (p, base) = (n(r, 1, 19) * 5, n(r, 2, 90) * 40); q.text = format!("What is {p}% of {base}?"); q.numbers = vec![num(p as f64 * base as f64 / 100.0)]; }
        ("maths", 4) => {
            let (a, x, b) = (n(r, 2, 12), n(r, -20, 30), n(r, -50, 50));
            let c = a * x + b;
            let bs = if b < 0 { format!("− {}", -b) } else { format!("+ {b}") };
            q.text = format!("Solve for x: {a}x {bs} = {c}"); q.numbers = vec![num(x as f64)];
        }
        ("maths", _) => {
            let (x, y, a) = (n(r, -9, 15), n(r, -9, 15), n(r, 2, 7));
            q.text = format!("Solve the system: x + y = {}, {a}x − y = {}. Give x and y.", x + y, a * x - y);
            q.numbers = vec![num(x as f64), num(y as f64)];
        }
        ("arabic", lv) => {
            q.arabic = true;
            let d = |s: String, r: &mut Rng| if r.chance(50) { eastern(&s) } else { s };
            match lv {
                1 => { let (a, b) = (n(r, 2, 9), n(r, 2, 9)); q.text = format!("لو عندي {} ونش، وجبت {} كمان، يبقى عندي كام ونش؟", d(a.to_string(), r), d(b.to_string(), r)); q.numbers = vec![num((a + b) as f64)]; }
                2 => { let (p, days) = (n(r, 8, 60) * 100, n(r, 2, 9)); q.text = format!("الونش اليوم بتاعه بـ {} جنيه، {} أيام يبقوا كام؟", d(p.to_string(), r), d(days.to_string(), r)); q.numbers = vec![num((p * days) as f64)]; }
                3 => { let (pct, price) = (n(r, 1, 8) * 5, n(r, 4, 80) * 100); q.text = format!("فيه خصم {}٪ على {} جنيه، السعر بعد الخصم يبقى كام؟", d(pct.to_string(), r), d(price.to_string(), r)); q.numbers = vec![num(price as f64 * (100 - pct) as f64 / 100.0)]; }
                4 => { let (a, b) = (n(r, 1, 14), n(r, 15, 28)); q.text = format!("الشغل بدأ يوم {} وخلص يوم {} في نفس الشهر، اشتغلنا كام يوم لو بنحسب يوم البداية ويوم النهاية؟", d(a.to_string(), r), d(b.to_string(), r)); q.numbers = vec![num((b - a + 1) as f64)]; }
                _ => { let (k, p, days) = (n(r, 2, 5), n(r, 10, 40) * 100, n(r, 2, 7)); q.text = format!("عندي {} ونش، كل واحد بـ {} جنيه في اليوم، اشتغلوا {} أيام، وعليهم ضريبة ١٤٪. الإجمالي بالضريبة كام؟", d(k.to_string(), r), d(p.to_string(), r), d(days.to_string(), r)); q.numbers = vec![num((k * p * days) as f64 * 1.14)]; }
            }
        }
        ("documents", lv) => {
            let client = pick(r, &["Al-Sayer Group", "Kharafi National", "Gulf Lift Co.", "Nile Cranes", "Delta Steel"]);
            let (no, days, rate, transport) = (n(r, 1000, 9999), n(r, 2, 12), n(r, 6, 30) * 50, n(r, 2, 9) * 50);
            let model = pick(r, &["LTM 1100", "GMK 5250", "AC 500", "QAY 160"]);
            let doc = format!("QUOTE Q-{no}\nClient: {client}\nDate: 2026-11-{:02}\nItems:\n- {model} crane, {days} days × {rate} KWD\n- Transport, 1 × {transport} KWD\n", n(r, 1, 28));
            let total = days * rate + transport;
            let (ask, nums, words): (&str, Vec<String>, Vec<Vec<String>>) = match lv {
                1 => ("Who is the client?", vec![], vec![vec![client.to_string()]]),
                2 => ("What is the quote number?", vec![no.to_string()], vec![]),
                3 => ("For how many days is the crane booked?", vec![days.to_string()], vec![]),
                4 => ("What is the total of all items, in KWD?", vec![num(total as f64)], vec![]),
                _ => ("What is the total with 5% VAT added, in KWD?", vec![num(total as f64 * 1.05)], vec![]),
            };
            q.text = format!("Read this quote:\n{doc}\n{ask}");
            q.numbers = nums;
            q.words = words;
        }
        ("coding", lv) => {
            let (code, out): (String, i64) = match lv {
                1 => { let (a, b, c) = (n(r, 2, 20), n(r, 2, 9), n(r, 2, 9)); (format!("print({a} + {b} * {c})"), a + b * c) }
                2 => { let m = n(r, 5, 60); (format!("s = 0\nfor i in range(1, {}):\n    s += i\nprint(s)", m + 1), m * (m + 1) / 2) }
                3 => { let (m, k) = (n(r, 10, 40), n(r, 2, 5)); (format!("print(sum(x * x for x in range({m}) if x % {k} == 0))"), (0..m).filter(|x| x % k == 0).map(|x| x * x).sum()) }
                4 => { let m = n(r, 8, 22); let mut f = (0i64, 1i64); for _ in 0..m { f = (f.1, f.0 + f.1); } (format!("def f(n):\n    return n if n < 2 else f(n - 1) + f(n - 2)\nprint(f({m}))"), f.0) }
                _ => { let (a, b, m) = (n(r, 2, 30), n(r, 10, 200), n(r, 7, 97)); let mut x = 1i64; for _ in 0..b { x = x * a % m; } (format!("print(pow({a}, {b}, {m}))"), x) }
            };
            q.text = format!("What does this Python code print?\n```python\n{code}\n```");
            q.numbers = vec![num(out as f64)];
        }
        (_, lv) => { // crane work
            match lv {
                1 => { let (load, whole, tenth) = (n(r, 2, 80), n(r, 0, 3), n(r, 1, 9)); q.text = format!("A crane lifts a {load} t load with {whole}.{tenth} t of rigging. What is the total hook load in tonnes?"); q.numbers = vec![num(load as f64 + whole as f64 + tenth as f64 / 10.0)]; }
                2 => { let (cap, pct) = (n(r, 2, 40) * 10, n(r, 10, 19) * 5); q.text = format!("The crane's rated capacity at this radius is {cap} t. The hook load is {} t. What is the utilisation in %?", num(cap as f64 * pct as f64 / 100.0)); q.numbers = vec![num(pct as f64)]; }
                3 => { let (rate, days, mob) = (n(r, 6, 30) * 50, n(r, 2, 15), n(r, 2, 12) * 50); q.text = format!("Day rate {rate} KWD, {days} days, plus mobilisation {mob} KWD. What is the total in KWD?"); q.numbers = vec![num((rate * days + mob) as f64)]; }
                4 => { let (r1, step, c2, dc) = (n(r, 6, 20), n(r, 1, 4) * 2, n(r, 10, 60), n(r, 1, 10) * 2); let r2 = r1 + step; q.text = format!("The load chart gives {} t at {r1} m and {c2} t at {r2} m. Taking a straight line between them, what is the capacity at {} m?", c2 + dc, r1 + step / 2); q.numbers = vec![num((c2 + dc) as f64 - dc as f64 / 2.0)]; }
                _ => { let (legs, w) = (*[2i64, 4].get(r.range(0, 1) as usize).unwrap(), n(r, 2, 40) * 2); q.text = format!("A {legs}-leg sling lifts {w} t. Each leg makes 30° with the horizontal and all legs share the load equally. What is the tension in each leg, in tonnes?"); q.numbers = vec![num(2.0 * w as f64 / legs as f64)]; }
            }
        }
    }
    q
}

/// A whole test: `per_cell` questions for every area × level, the same for the same seed.
pub fn test_set(seed: u64, per_cell: usize) -> Vec<Question> {
    let mut r = Rng::new(seed);
    AREAS.iter().flat_map(|a| (1..=LEVELS).map(move |l| (*a, l))).flat_map(|(a, l)| (0..per_cell).map(move |_| (a, l)).collect::<Vec<_>>())
        .map(|(a, l)| question(&mut r, a, l)).collect()
}

fn fold(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).map(|c| match c { 'أ' | 'إ' | 'آ' => 'ا', 'ة' => 'ه', 'ى' => 'ي', _ => c }).collect()
}

/// The share of letters that are Arabic (0–1).
fn arabic_share(s: &str) -> f64 {
    let letters: Vec<char> = s.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.is_empty() { return 0.0; }
    letters.iter().filter(|c| ('\u{0600}'..='\u{06FF}').contains(*c)).count() as f64 / letters.len() as f64
}

/// Two numbers are the same answer when equal after rounding to 2 decimals ("1,700.00" = "1700").
fn same(a: &str, b: &str) -> bool {
    match (a.parse::<f64>(), b.parse::<f64>()) { (Ok(x), Ok(y)) => ((x * 100.0).round() - (y * 100.0).round()).abs() < 0.5, _ => a == b }
}

/// What the strength test adds to every question, so the result is easy to find (like any exam).
pub const ASK_EN: &str = "\n\nWork it out, then end with one line: \"Answer: <the result>\".";
pub const ASK_AR: &str = "\n\nاحسبها، وبعدين اختم بسطر واحد: \"الإجابة: <النتيجة>\".";

/// The part after the last "Answer:" / "الإجابة:" line (the whole answer when there is none).
fn final_part(answer: &str) -> Option<&str> {
    let marks = ["answer:", "answer :", "الإجابة:", "الاجابة:", "الإجابة :", "الاجابة :", "الجواب:"];
    let low = answer.to_lowercase();
    // byte positions in `low` match `answer` only when lower-casing keeps lengths
    if low.len() != answer.len() { return None; }
    marks.iter().filter_map(|m| low.rfind(m).map(|i| i + m.len())).max().map(|i| &answer[i..])
}

/// Numbers in reading order with their sign: a minus right before a number (after "=", "(", a space at the
/// start…) makes it negative; "5 - 3" and "Q-1234" are not negative numbers.
fn signed_numbers(text: &str) -> Vec<String> {
    let dig = |c: char| c.is_ascii_digit() || ('٠'..='٩').contains(&c) || ('۰'..='۹').contains(&c);
    let ch: Vec<char> = text.replace(['−', '–'], "-").chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < ch.len() {
        if !dig(ch[i]) { i += 1; continue; }
        let s = i;
        while i < ch.len() && (dig(ch[i]) || matches!(ch[i], ',' | '.' | '٬' | '٫') && ch.get(i + 1).is_some_and(|c| dig(*c))) { i += 1; }
        let before = if s > 0 { ch[s - 1] } else { ' ' };
        let after: String = ch[i..(i + 2).min(ch.len())].iter().collect();
        // "LTM1100", "Q1234", "3x", "2y", "2nd", "1st": names and letters, not results
        if before.is_ascii_alphabetic() { continue; }
        let a0 = after.chars().next().unwrap_or(' ');
        if matches!(a0, 'x' | 'y') && !after.chars().nth(1).is_some_and(|c| c.is_ascii_alphabetic()) { continue; }
        if ["st", "nd", "rd", "th"].iter().any(|o| after.to_lowercase().starts_with(o)) { continue; }
        let shown: String = ch[s..i].iter().collect();
        let mut k = s;
        while k > 0 && ch[k - 1] == ' ' { k -= 1; }
        // "x = -3", "is -9", "(-3)" are negative; "5 - 3", "(2) - 1" subtract; "Q-1234" is a name
        let neg = k > 0 && ch[k - 1] == '-' && {
            let mut j = k - 1;
            while j > 0 && ch[j - 1] == ' ' { j -= 1; }
            let glued = j == k - 1;
            j == 0 || !(dig(ch[j - 1]) || matches!(ch[j - 1], ')' | '%') || glued && ch[j - 1].is_alphabetic())
        };
        let p = plain(&shown);
        out.push(if neg && p != "0" { format!("-{p}") } else { p });
    }
    out
}

/// Code's verdict on one AI answer: right only when its result (after "Answer:", else the whole answer)
/// gives every number and word the question needs, and it ends on the result (after "Answer:": the last
/// number not copied from the question), so "1700… no, 1650" is wrong. The Arabic area must answer in Arabic.
pub fn grade(q: &Question, answer: &str) -> bool {
    if answer.trim().is_empty() { return false; }
    if q.arabic && arabic_share(answer) < 0.5 { return false; }
    let marked = final_part(answer);
    let part = marked.unwrap_or(answer);
    let given = signed_numbers(part);
    if !q.numbers.is_empty() {
        // with an "Answer:" line, its working may repeat the question's numbers ("1,200 × 5 + 350 = 6,350"),
        // but no other new number; with none, the answer must END on the result (a change of mind to any
        // number, even one from the question, is wrong). The last k numbers must be the k results, each
        // counted once (x = 9 and y = 9 needs two nines).
        let asked = signed_numbers(&q.text);
        let kept: Vec<&String> = if marked.is_some() {
            given.iter().filter(|g| q.numbers.iter().any(|e| same(e, g)) || !asked.iter().any(|a| same(a, g) || same(&a.replace('-', ""), g))).collect()
        } else { given.iter().collect() };
        let k = q.numbers.len();
        if kept.len() < k { return false; }
        let mut want: Vec<&String> = q.numbers.iter().collect();
        for g in &kept[kept.len() - k..] {
            match want.iter().position(|e| same(e, g)) { Some(i) => { want.remove(i); } None => return false }
        }
    }
    let a = fold(part);
    q.words.iter().all(|group| group.iter().any(|w| a.contains(&fold(w))))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples() {
        let q = Question { area: "arabic", level: 3, text: "فيه خصم ١٥٪ على ٢٠٠٠ جنيه، السعر بعد الخصم يبقى كام؟".into(), numbers: vec!["1700".into()], words: vec![], arabic: true };
        assert!(grade(&q, "السعر بعد الخصم يبقى ١٬٧٠٠ جنيه"));
        assert!(!grade(&q, "The price is 1700 EGP"), "Arabic area answered in English");
        assert!(!grade(&q, "١٧٠٠؟ لا، يبقى ١٦٥٠ جنيه"), "changed its mind to a wrong number");
        let m = Question { area: "maths", level: 4, text: "Solve for x: 3x + 4 = -5".into(), numbers: vec!["-3".into()], words: vec![], arabic: false };
        assert!(grade(&m, "3x = -9, so x = −3"));
        assert!(!grade(&m, "x = 3"));
    }
}
