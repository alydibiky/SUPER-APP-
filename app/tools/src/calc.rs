//! Calculator: exact maths with units, for money, measurements and loads.
//!
//! The maths is done by fend-core (MIT): exact fractions, so 0.1 + 0.2 = 0.3 and 1/3 × 3 = 1.
//! This file adds the safety rules a business calculator needs (found by trying fend on hard cases):
//! 1. Arabic digits (٣٤٫٥) are turned into normal digits first.
//! 2. A comma is accepted ONLY as a thousands separator (1,000 / 12,345,678). fend reads "1,5" as 15,
//!    while in Egypt it often means 1.5, so anything else is refused with a question, never guessed.
//! 3. "2400 + 14%" is refused: fend says 2400.14, a person usually means 2736. The answer would be
//!    silently wrong, so we ask instead.
//! 4. Other "N%" become "(N/100)", so "2400 * 14%" says 336 (fend alone says "33600%").
//! 5. Brackets must match: fend accepts "(2+3" quietly, but a missing bracket may hide a typo.
//! 6. Imaginary results (sqrt(-1)) are refused; a time limit stops huge sums (10^10^10).
//! 7. Rounded answers: fend gives the exact fraction and WE round it to 15 significant digits,
//!    because fend's own rounding can be wrong (32739.00000000009 → 32740).

use std::time::{Duration, Instant};

/// Longest input accepted (a formula, not a document).
pub const MAX_INPUT_CHARS: usize = 1_000;
/// Significant digits shown for a rounded answer (enough for 9,999,999,999,999.99).
pub const SIG_DIGITS: u32 = 15;
/// Time limit for one calculation in the app.
pub const TIME_LIMIT: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalcResult {
    pub ok: bool,
    /// The answer as text, with its unit if any (e.g. "5000 kg"). Empty on error.
    pub value: String,
    /// false when the answer is rounded (1/3 → 0.3333333333). Money answers should be exact.
    pub exact: bool,
    /// "" | "empty" | "too_long_input" | "ambiguous_comma" | "ambiguous_percent" | "unbalanced"
    /// | "divide_by_zero" | "units_mismatch" | "no_rates" | "complex" | "too_slow" | "too_big"
    /// | "unsure_display" | "invalid"
    pub error: &'static str,
    /// Extra facts for the error message (the part that was refused, or fend's own message).
    pub detail: String,
}

fn fail(error: &'static str, detail: impl Into<String>) -> CalcResult {
    CalcResult {
        ok: false,
        value: String::new(),
        exact: false,
        error,
        detail: detail.into(),
    }
}

struct Deadline(Instant);
impl fend_core::Interrupt for Deadline {
    fn should_interrupt(&self) -> bool {
        Instant::now() >= self.0
    }
}

/// Calculate with the app's time limit.
pub fn calculate(input: &str) -> CalcResult {
    calculate_with_limit(input, TIME_LIMIT)
}

/// Units we add to fend, in ONE place. Feddan = 4200 m² (24 qirat × 175 m², as Egyptian land sales use
/// today; some older texts give 4200.83 m² or 4083 m²; Ali left the choice to us, 2026-12-03). Short/long ton are the exact
/// international definitions. The ardeb is left out: sources disagree and we never invent data.
pub const CUSTOM_UNITS: &[(&str, &str, &str)] = &[
    ("feddan", "feddans", "4200 m^2"),
    ("qirat", "qirats", "175 m^2"),
    ("sahm", "sahms", "175/24 m^2"),
    ("short_ton", "short_tons", "2000 lb"),
    ("long_ton", "long_tons", "2240 lb"),
];

fn new_context() -> fend_core::Context {
    let mut ctx = fend_core::Context::new();
    for (one, many, def) in CUSTOM_UNITS {
        ctx.define_custom_unit_v1(one, many, def, &fend_core::CustomUnitAttribute::None);
    }
    ctx
}

/// Arabic unit words (after `arabic_key`) → fend's unit names.
const ARABIC_UNITS: &[(&str, &str)] = &[
    ("طن", "tonne"),
    ("اطنان", "tonne"),
    ("كيلوجرام", "kg"),
    ("كيلوغرام", "kg"),
    ("كيلوجرامات", "kg"),
    ("كجم", "kg"),
    ("كغ", "kg"),
    ("جرام", "g"),
    ("غرام", "g"),
    ("جرامات", "g"),
    ("جم", "g"),
    ("ملليجرام", "mg"),
    ("مجم", "mg"),
    ("متر", "m"),
    ("م", "m"),
    ("امتار", "m"),
    ("مترات", "m"),
    ("سم", "cm"),
    ("سنتيمتر", "cm"),
    ("سنتي", "cm"),
    ("سنتيمترات", "cm"),
    ("مم", "mm"),
    ("ملليمتر", "mm"),
    ("ملليمترات", "mm"),
    ("كيلومتر", "km"),
    ("كيلومترات", "km"),
    ("لتر", "L"),
    ("لترات", "L"),
    ("مل", "mL"),
    ("ملليلتر", "mL"),
    ("فدان", "feddan"),
    ("فدادين", "feddan"),
    ("افدنه", "feddan"),
    ("قيراط", "qirat"),
    ("قراريط", "qirat"),
    ("سهم", "sahm"),
    ("اسهم", "sahm"),
    ("هكتار", "hectare"),
    ("ساعه", "hours"),
    ("ساعات", "hours"),
    ("دقيقه", "minutes"),
    ("دقايق", "minutes"),
    ("دقائق", "minutes"),
    ("ثانيه", "seconds"),
    ("ثواني", "seconds"),
    ("يوم", "days"),
    ("ايام", "days"),
    ("اسبوع", "weeks"),
    ("اسابيع", "weeks"),
    ("مربع", "^2"),
    ("مربعه", "^2"),
    ("مكعب", "^3"),
    ("مكعبه", "^3"), // "أمتار مربعة" (found by the generator)
];

fn is_invisible(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{061C}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}' | '\u{0640}')
}
fn is_arabic_letter(c: char) -> bool {
    matches!(c, '\u{0621}'..='\u{064A}' | '\u{064B}'..='\u{0652}' | '\u{0670}'..='\u{06D3}')
}
/// Spelling variants become one form: no short vowels, أ إ آ ٱ → ا, ى → ي, ة → ه.
fn arabic_key(word: &str) -> String {
    word.chars()
        .filter(|c| !matches!(c, '\u{064B}'..='\u{0652}' | '\u{0670}'))
        .map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            _ => c,
        })
        .collect()
}
fn arabic_unit(key: &str) -> Option<&'static str> {
    ARABIC_UNITS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
}
/// One Arabic word → fend text. "بالكيلوجرام" = "to kg", "الى" = "to", "الطن" = "tonne".
fn arabic_word(word: &str) -> Result<String, CalcResult> {
    let key = arabic_key(word);
    if key == "كيلو" || key == "بالكيلو" || key == "الكيلو" {
        // Egyptians say "كيلو" for both kilograms and kilometres: ask, don't guess.
        return Err(fail("ambiguous_kilo", "كيلوجرام (kg) / كيلومتر (km)"));
    }
    if key == "الي" || key == "لي" {
        return Ok("to".into());
    }
    if let Some(u) = arabic_unit(&key) {
        return Ok(u.into());
    }
    for (prefix, to) in [
        ("بال", true),
        ("لل", true),
        ("ال", false),
        ("ب", true),
        ("ل", true),
    ] {
        if let Some(u) = key.strip_prefix(prefix).and_then(arabic_unit) {
            return Ok(if to { format!("to {u}") } else { u.into() });
        }
    }
    Err(fail("unknown_word", word))
}

/// Before the maths: Arabic unit words → fend units, invisible direction marks out, and the English
/// word "ton" refused unless it says which ton (US 907 kg, UK 1016 kg and metric 1000 kg all exist).
fn translate_words(input: &str) -> Result<String, CalcResult> {
    let chars: Vec<char> = input.chars().filter(|c| !is_invisible(*c)).collect();
    let mut out = String::with_capacity(chars.len() + 16);
    let mut i = 0;
    while i < chars.len() {
        if is_arabic_letter(chars[i]) {
            let start = i;
            while i < chars.len() && is_arabic_letter(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let text = arabic_word(&word)?;
            out.push(' ');
            out.push_str(&text);
            // "م٢" / "م2" written together = square metres (only one digit, so "م٢٠" is not touched).
            let power = chars.get(i).and_then(|c| match c {
                '٢' | '2' => Some('2'),
                '٣' | '3' => Some('3'),
                _ => None,
            });
            let next_is_digit = chars
                .get(i + 1)
                .is_some_and(|c| c.is_ascii_digit() || matches!(c, '\u{0660}'..='\u{0669}'));
            if let (Some(p), false, false) = (power, next_is_digit, text.starts_with('^')) {
                out.push('^');
                out.push(p);
                i += 1;
            }
            out.push(' ');
        } else if chars[i] == '²' || chars[i] == '³' {
            out.push_str(if chars[i] == '²' { "^2" } else { "^3" });
            i += 1;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    // English tons: split into words and separators, then look at each word and the one before it.
    let mut parts: Vec<String> = Vec::new();
    // A word starts with a letter, so "55688.0long ton" is "55688.0" + "long" (found by the generator).
    for c in out.chars() {
        let w = c.is_ascii_alphanumeric() || c == '_';
        match parts.last_mut() {
            Some(p)
                if w && p
                    .chars()
                    .next()
                    .is_some_and(|f| f.is_ascii_alphabetic() || f == '_') =>
            {
                p.push(c)
            }
            _ => parts.push(c.to_string()),
        }
    }
    let mut result: Vec<String> = Vec::new();
    for p in parts {
        let lower = p.to_ascii_lowercase();
        if lower == "ton" || lower == "tons" {
            // the word before, skipping spaces
            let prev = result.iter().rposition(|x| !x.trim().is_empty());
            let prev_word = prev.map(|k| result[k].to_ascii_lowercase());
            let unit =
                match prev_word.as_deref() {
                    Some("metric") => "tonne",
                    Some("short") => "short_ton",
                    Some("long") => "long_ton",
                    _ => return Err(fail(
                        "ambiguous_ton",
                        "tonne (1000 kg) / short ton (907.18474 kg) / long ton (1016.0469088 kg)",
                    )),
                };
            result.truncate(prev.unwrap());
            result.push(unit.to_string());
            continue;
        }
        result.push(p);
    }
    Ok(result.concat())
}

pub fn calculate_with_limit(input: &str, limit: Duration) -> CalcResult {
    if input.chars().count() > MAX_INPUT_CHARS {
        return fail(
            "too_long_input",
            format!(
                "{} characters (max {MAX_INPUT_CHARS})",
                input.chars().count()
            ),
        );
    }
    let words = match translate_words(input) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let clean = match prepare(&words) {
        Ok(s) => s,
        Err(e) => return e,
    };
    if clean.trim().is_empty() {
        return fail("empty", "");
    }
    let deadline = Deadline(Instant::now() + limit);
    let mut ctx = new_context();
    let mut out = match fend_core::evaluate_with_interrupt(&clean, &mut ctx, &deadline) {
        Ok(r) => r.get_main_result().trim().to_string(),
        Err(msg) => {
            let error = if msg == "interrupted" {
                "too_slow"
            } else if msg.contains("exponent too large") {
                "too_big"
            } else if msg.contains("division by zero") {
                "divide_by_zero"
            } else if msg.contains("incompatible") {
                "units_mismatch"
            } else if msg.contains("exchange rates") {
                "no_rates"
            } else {
                "invalid"
            };
            return fail(error, msg);
        }
    };
    if out.is_empty() {
        return fail("empty", "");
    }
    // Checked BEFORE rounding: the rounding step once mistook "- 4708i/…" for a unit (e^(i*pi)).
    if is_complex(&out) {
        return fail("complex", out);
    }
    // Rule 7: fend's own rounding can be wrong (found by the generator: "32739.00000000009 to 15 sf"
    // gives 32740, and the default display showed "approx. 1" for -0.0000000000738). So for a rounded
    // answer we ask fend for the EXACT fraction and round it ourselves, with big whole numbers.
    // If that is not possible, refuse rather than show a doubtful number.
    if out.starts_with("approx. ") {
        let mut ctx = new_context();
        let frac = match fend_core::evaluate_with_interrupt(
            &format!("({clean}) to fraction"),
            &mut ctx,
            &deadline,
        ) {
            Ok(r) => r.get_main_result().trim().to_string(),
            Err(msg) => {
                return fail(
                    if msg == "interrupted" {
                        "too_slow"
                    } else {
                        "unsure_display"
                    },
                    msg,
                )
            }
        };
        // "N/D unit" (exact) or "approx. N/D" (irrational, like sqrt(2): fend's best fraction).
        let body = frac.strip_prefix("approx. ").unwrap_or(&frac);
        let (num, unit) = body.split_once(' ').map_or((body, ""), |(n, u)| (n, u));
        // A unit is a word like "ft" or "m^2", never more maths ("+ 3/4", "- 2i").
        if is_complex(&frac) || unit.starts_with(['+', '-', '*', '/', '(']) {
            return fail("unsure_display", frac);
        }
        match round_fraction(num, SIG_DIGITS) {
            Some(v) if unit.is_empty() => out = format!("approx. {v}"),
            Some(v) => out = format!("approx. {v} {unit}"),
            None => return fail("unsure_display", frac),
        }
    }
    let (exact, value) = match out.strip_prefix("approx. ") {
        Some(v) => (false, v.to_string()),
        None => (true, out),
    };
    if is_complex(&value) {
        return fail("complex", value);
    }
    CalcResult {
        ok: true,
        value,
        exact,
        error: "",
        detail: String::new(),
    }
}

/// An answer with an imaginary part: "0 + i", "-i", "3i", "4708i/6148914691236517205".
fn is_complex(v: &str) -> bool {
    v.split_whitespace().any(|t| {
        let t = t.trim_start_matches(['+', '-']);
        let after_digits = t.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        t == "i"
            || (after_digits.len() < t.len()
                && (after_digits == "i" || after_digits.starts_with("i/")))
    })
}

/// Arabic and typographic characters → the plain ones fend knows.
fn normalize_char(c: char) -> char {
    match c {
        '\u{0660}'..='\u{0669}' => char::from(b'0' + (c as u32 - 0x0660) as u8), // ٠–٩
        '\u{06F0}'..='\u{06F9}' => char::from(b'0' + (c as u32 - 0x06F0) as u8), // ۰–۹ (Persian forms)
        '\u{066B}' => '.',              // ٫ Arabic decimal point
        '\u{066C}' | '\u{060C}' => ',', // ٬ ، Arabic commas
        '\u{066A}' => '%',              // ٪
        '×' => '*',
        '÷' => '/',
        '−' | '–' => '-',
        _ => c,
    }
}

/// A comma-number is only OK as 1,000 / 12,345,678(.5): groups of exactly 3 digits after the first.
fn valid_thousands(int_part: &str) -> bool {
    let groups: Vec<&str> = int_part.split(',').collect();
    let first = groups[0];
    !first.is_empty() && first.len() <= 3 && groups[1..].iter().all(|g| g.len() == 3)
}

/// Check and rewrite the input (rules 1–5). Returns the text fend will read.
fn prepare(input: &str) -> Result<String, CalcResult> {
    let chars: Vec<char> = input.chars().map(normalize_char).collect();

    // Rule 5: brackets must match.
    let mut depth: i64 = 0;
    for &c in &chars {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return Err(fail("unbalanced", "a ')' without its '('"));
                }
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(fail("unbalanced", format!("{depth} '(' not closed")));
    }

    let mut out = String::with_capacity(chars.len() + 16);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        // A number starts with a digit that is not part of a word (log10, m2 stay as they are).
        let in_word = i > 0 && (chars[i - 1].is_alphabetic() || chars[i - 1] == '_');
        if !(c.is_ascii_digit() && !in_word) {
            if c == ',' {
                // Rule 2: a comma that is not inside a thousands number.
                return Err(fail("ambiguous_comma", context(&chars, i)));
            }
            out.push(c);
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == ',') {
            i += 1;
        }
        let int_part: String = chars[start..i].iter().collect();
        let mut frac = String::new();
        if i < chars.len() && chars[i] == '.' {
            frac.push('.');
            i += 1;
            while i < chars.len() && chars[i].is_ascii_digit() {
                frac.push(chars[i]);
                i += 1;
            }
            if i < chars.len() && chars[i] == ',' {
                return Err(fail("ambiguous_comma", context(&chars, i))); // like 1.000,5
            }
        }
        if int_part.contains(',') && !valid_thousands(&int_part) {
            return Err(fail("ambiguous_comma", format!("{int_part}{frac}")));
        }
        let number = format!("{}{frac}", int_part.replace(',', ""));

        // Percent right after the number (spaces allowed)?
        let mut j = i;
        while j < chars.len() && chars[j] == ' ' {
            j += 1;
        }
        if j < chars.len() && chars[j] == '%' {
            // Rule 3: "X + N%" / "X - N%" is ambiguous when + or - joins two values.
            if let Some(op) = joining_sign_before(&chars, start) {
                return Err(fail("ambiguous_percent", format!("{op} {number}%")));
            }
            j += 1;
            // "N% of X" → "(N/100) * X"
            let rest: String = chars[j..].iter().collect();
            let trimmed = rest.trim_start();
            if let Some(after) = trimmed
                .strip_prefix("of")
                .filter(|a| a.starts_with(' ') || a.starts_with('('))
            {
                out.push_str(&format!("({number}/100) * "));
                let skip = rest.len() - after.len();
                let consumed = rest[..skip].chars().count();
                i = j + consumed;
            } else {
                out.push_str(&format!("({number}/100)"));
                i = j;
            }
            continue;
        }
        out.push_str(&number);
    }
    Ok(out)
}

/// The '+' or '-' just before position `start`, if it joins two values ("5 + 3"), not a sign ("-3", "(-3").
fn joining_sign_before(chars: &[char], start: usize) -> Option<char> {
    let mut k = start;
    while k > 0 && chars[k - 1] == ' ' {
        k -= 1;
    }
    if k == 0 || !(chars[k - 1] == '+' || chars[k - 1] == '-') {
        return None;
    }
    let op = chars[k - 1];
    let mut m = k - 1;
    while m > 0 && chars[m - 1] == ' ' {
        m -= 1;
    }
    // Something that ends a value comes before the sign: a digit, ')', '%', or a letter (a unit).
    (m > 0
        && (chars[m - 1].is_alphanumeric()
            || chars[m - 1] == ')'
            || chars[m - 1] == '%'
            || chars[m - 1] == '.'))
        .then_some(op)
}

/// A few characters around position i, to show the user which comma was refused.
fn context(chars: &[char], i: usize) -> String {
    let a = i.saturating_sub(6);
    let b = (i + 6).min(chars.len());
    chars[a..b].iter().collect::<String>().trim().to_string()
}

/// Round an exact fraction "N/D" (or a whole "N") to `sig` significant digits, half away from zero,
/// without trailing zeros: "98218/3" → "32739.3333333333". None if the text is not a fraction.
pub fn round_fraction(text: &str, sig: u32) -> Option<String> {
    use num_bigint::BigInt;
    let (n, d) = text.split_once('/').unwrap_or((text, "1"));
    let ok = |s: &str| {
        !s.is_empty()
            && s.trim_start_matches('-')
                .chars()
                .all(|c| c.is_ascii_digit())
            && !s.trim_start_matches('-').is_empty()
    };
    if !ok(n) || !ok(d) || d.starts_with('-') {
        return None;
    }
    let n: BigInt = n.parse().ok()?;
    let d: BigInt = d.parse().ok()?;
    if d == BigInt::from(0) {
        return None;
    }
    let neg = n < BigInt::from(0);
    let a = if neg { -n } else { n };
    if a == BigInt::from(0) {
        return Some("0".into());
    }
    let ten = BigInt::from(10);
    // e = position of the first significant digit (10^e <= a/d < 10^(e+1)).
    let mut e: i64 = 0;
    if a >= d {
        while a >= &d * ten.pow((e + 1) as u32) {
            e += 1;
        }
    } else {
        while &a * ten.pow((-e) as u32) < d {
            e -= 1;
        }
    }
    let s = sig as i64 - 1 - e; // decimal places to keep (can be negative for huge numbers)
    let two = BigInt::from(2);
    let q: BigInt = if s >= 0 {
        (&a * ten.pow(s as u32) * &two + &d) / (&d * &two)
    } else {
        let p = ten.pow((-s) as u32);
        ((&a * &two + &d * &p) / (&d * &p * &two)) * p
    };
    let mut digits = q.to_string();
    let places = s.max(0) as usize;
    if digits.len() <= places {
        digits = format!("{}{digits}", "0".repeat(places + 1 - digits.len()));
    }
    let (int_part, frac_part) = digits.split_at(digits.len() - places);
    let frac_part = frac_part.trim_end_matches('0');
    let mut out = if neg { "-".to_string() } else { String::new() };
    out.push_str(int_part);
    if !frac_part.is_empty() {
        out.push('.');
        out.push_str(frac_part);
    }
    Some(out)
}
