//! Money with Ali's own exchange rates (PLAN "Tools": "money with Ali's exchange rates").
//! Code decides: exact fractions (never floating point), rates only from the list Ali keeps (never
//! invented), and every answer says which rate it used, from which day and source. No rate → it
//! says so instead of guessing.
//!
//! - `parse_ask`: "5,000 EUR to EGP", "٥ آلاف يورو بكام جنيه", "$1,250.50 in EGP", "حول 300 ريال لجنيه".
//! - `convert`: direct rate, else the opposite rate (1 ÷ it), else through EGP or USD; the newest
//!   day wins on each step. Rounded half away from zero to the currency's own minor units.

use num_bigint::BigInt;

/// A currency: its code, how many decimals its money has, and the words people use for it
/// (lower case; Arabic in cleaned spelling: أ/إ/آ → ا, ى → ي, ة → ه).
pub struct Currency {
    pub code: &'static str,
    pub places: u32,
    pub words: &'static [&'static str],
}

pub const CURRENCIES: &[Currency] = &[
    Currency {
        code: "EGP",
        places: 2,
        words: &[
            "egp",
            "le",
            "l.e",
            "l.e.",
            "ج.م",
            "جنيه",
            "جنيها",
            "جنيهات",
            "جنيه مصري",
            "جنيه المصري",
            "egyptian pound",
            "egyptian pounds",
            "pound",
            "pounds",
            "ginih",
            "geneh",
            "gneh",
        ],
    },
    Currency {
        code: "USD",
        places: 2,
        words: &[
            "usd",
            "$",
            "us$",
            "dollar",
            "dollars",
            "us dollar",
            "us dollars",
            "دولار",
            "دولارات",
            "دولار امريكي",
            "دولار أمريكي",
            "دولار الامريكي",
            "dolar",
        ],
    },
    Currency {
        code: "EUR",
        places: 2,
        words: &["eur", "€", "euro", "euros", "يورو", "uro"],
    },
    Currency {
        code: "SAR",
        places: 2,
        words: &[
            "sar",
            "riyal",
            "riyals",
            "saudi riyal",
            "ريال",
            "ريالات",
            "ريال سعودي",
            "ريال سعودى",
            "ريال السعودي",
        ],
    },
    Currency {
        code: "AED",
        places: 2,
        words: &[
            "aed",
            "dirham",
            "dirhams",
            "درهم",
            "دراهم",
            "درهم اماراتي",
            "درهم الاماراتي",
        ],
    },
    Currency {
        code: "GBP",
        places: 2,
        words: &[
            "gbp",
            "£",
            "sterling",
            "pound sterling",
            "british pound",
            "british pounds",
            "استرليني",
            "جنيه استرليني",
            "جنيه الاسترليني",
        ],
    },
    Currency {
        code: "KWD",
        places: 3,
        words: &["kwd", "kuwaiti dinar", "دينار كويتي", "دينار الكويتي"],
    },
    Currency {
        code: "TRY",
        places: 2,
        words: &[
            "tl",
            "turkish lira",
            "turkish liras",
            "ليره تركي",
            "ليره تركيه",
            "ليرة تركية",
            "ليره التركيه",
        ],
    },
    Currency {
        code: "CNY",
        places: 2,
        words: &["cny", "rmb", "yuan", "يوان"],
    },
    // added for the web rate (Ali's M2 note, 2026-12-05): every currency the rate site gives
    Currency {
        code: "JOD",
        places: 3,
        words: &["jod", "jordanian dinar", "دينار اردني", "دينار الاردني"],
    },
    Currency {
        code: "BHD",
        places: 3,
        words: &["bhd", "bahraini dinar", "دينار بحريني", "دينار البحريني"],
    },
    Currency {
        code: "OMR",
        places: 3,
        words: &["omr", "omani rial", "ريال عماني", "ريال العماني"],
    },
    Currency {
        code: "QAR",
        places: 2,
        words: &["qar", "qatari riyal", "ريال قطري", "ريال القطري"],
    },
    Currency {
        code: "JPY",
        places: 0,
        words: &["jpy", "yen", "ين", "ين ياباني"],
    },
    Currency {
        code: "CHF",
        places: 2,
        words: &["chf", "swiss franc", "فرنك سويسري"],
    },
    Currency {
        code: "CAD",
        places: 2,
        words: &["cad", "canadian dollar", "دولار كندي"],
    },
    Currency {
        code: "AUD",
        places: 2,
        words: &["aud", "australian dollar", "دولار استرالي"],
    },
    Currency {
        code: "INR",
        places: 2,
        words: &["inr", "rupee", "rupees", "روبيه"],
    },
    Currency {
        code: "RUB",
        places: 2,
        words: &["rub", "ruble", "rouble", "روبل"],
    },
];

/// The currencies a word that names no country can mean (M6: the AI model picks one from the chat,
/// code checks its pick is one of these). "ريال" alone is Saudi in Egypt; "pound" alone is Egyptian.
pub const FAMILIES: &[(&str, &[&str])] = &[
    ("دينار", &["KWD", "JOD", "BHD"]),
    ("dinar", &["KWD", "JOD", "BHD"]),
    ("dinars", &["KWD", "JOD", "BHD"]),
    ("ليره", &["TRY"]),
    ("lira", &["TRY"]),
    ("ريال", &["SAR", "QAR", "OMR"]),
    ("riyal", &["SAR", "QAR", "OMR"]),
    ("dollar", &["USD", "CAD", "AUD"]),
    ("دولار", &["USD", "CAD", "AUD"]),
];

/// Words that would be a guess: "دينار" alone (Kuwaiti? Jordanian?) and "ليره" / "lira" alone (Turkish?
/// Lebanese?) are asked back; "ليره تركي" is read as Turkish.
const AMBIGUOUS: &[&str] = &["دينار", "dinar", "dinars", "ليره", "lira"];

pub fn currency(code: &str) -> Option<&'static Currency> {
    CURRENCIES
        .iter()
        .find(|c| c.code.eq_ignore_ascii_case(code))
}

/// An exact amount: n / d.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frac {
    pub n: BigInt,
    pub d: BigInt,
}

impl Frac {
    pub fn mul(&self, o: &Frac) -> Frac {
        Frac {
            n: &self.n * &o.n,
            d: &self.d * &o.d,
        }
    }
    pub fn inv(&self) -> Frac {
        Frac {
            n: self.d.clone(),
            d: self.n.clone(),
        }
    }
    /// Rounded half away from zero to `places` decimals, with thousands commas: "1,234,567.89".
    pub fn show(&self, places: u32) -> String {
        let ten = BigInt::from(10).pow(places);
        let neg = (self.n < BigInt::from(0)) != (self.d < BigInt::from(0));
        let (n, d) = (abs(&self.n), abs(&self.d));
        let two = BigInt::from(2);
        let q: BigInt = (&n * &ten * &two + &d) / (&d * &two);
        let digits = q.to_string();
        let digits = if digits.len() <= places as usize {
            format!("{}{digits}", "0".repeat(places as usize + 1 - digits.len()))
        } else {
            digits
        };
        let (int, frac) = digits.split_at(digits.len() - places as usize);
        let mut grouped = String::new();
        for (i, c) in int.chars().enumerate() {
            if i > 0 && (int.len() - i) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(c);
        }
        let sign = if neg && q != BigInt::from(0) { "-" } else { "" };
        if places == 0 {
            format!("{sign}{grouped}")
        } else {
            format!("{sign}{grouped}.{frac}")
        }
    }
}

fn abs(x: &BigInt) -> BigInt {
    if x < &BigInt::from(0) {
        -x
    } else {
        x.clone()
    }
}

fn digit(c: char) -> Option<u32> {
    match c {
        '0'..='9' => Some(c as u32 - '0' as u32),
        '٠'..='٩' => Some(c as u32 - '٠' as u32),
        '۰'..='۹' => Some(c as u32 - '۰' as u32),
        _ => None,
    }
}

/// A plain decimal ("48.55", "٤٨٫٥٥", "1,500.50", "1.500,50", "1500") to an exact fraction. Err when
/// it can be read two ways ("1.500", "1,5": thousands or decimals?).
pub fn parse_decimal(text: &str) -> Result<Frac, &'static str> {
    let t: String = text
        .trim()
        .chars()
        .filter(|c| !matches!(c, ' ' | '\u{00A0}' | '\u{202F}' | '\''))
        .map(|c| match c {
            '٬' => ',',
            '٫' => '.',
            _ => c,
        })
        .collect();
    if t.is_empty()
        || !t
            .chars()
            .all(|c| digit(c).is_some() || c == ',' || c == '.')
        || !t.chars().any(|c| digit(c).is_some())
    {
        return Err("not_a_number");
    }
    // thousands groups never start with 0 ("0.709" is a decimal, never 709: found by the money generator)
    let groups_of_3 = |s: &str, sep: char| {
        let p: Vec<&str> = s.split(sep).collect();
        p.len() > 1
            && !p[0].is_empty()
            && !p[0].chars().all(|c| digit(c) == Some(0))
            && p[0].chars().count() <= 3
            && p[1..].iter().all(|g| g.chars().count() == 3)
    };
    let (int, frac): (String, String) = match (t.rfind(','), t.rfind('.')) {
        (Some(c), Some(p)) if p > c => (t[..p].replace(',', ""), t[p + 1..].to_string()), // 1,500.50
        (Some(c), Some(_)) => (t[..c].replace('.', ""), t[c + 1..].to_string()), // 1.500,50
        (Some(_), None) if groups_of_3(&t, ',') => {
            // "1,500" is thousands; but "1,500" could be 1.5 in Europe only when written with 3 decimals — money never has 3
            (t.replace(',', ""), String::new())
        }
        (None, Some(_)) if groups_of_3(&t, '.') && t.matches('.').count() >= 2 => {
            (t.replace('.', ""), String::new())
        } // 1.500.000
        (None, Some(_)) if groups_of_3(&t, '.') => return Err("ambiguous_number"), // 1.500: 1.5 or 1500?
        (None, Some(p)) => (t[..p].to_string(), t[p + 1..].to_string()),
        (Some(_), None) if t.matches(',').count() == 1 => return Err("ambiguous_number"), // 1,5
        (Some(_), None) => return Err("not_a_number"),
        (None, None) => (t.clone(), String::new()),
    };
    if int.contains([',', '.']) || frac.contains([',', '.']) {
        return Err("not_a_number");
    }
    let all: String = format!("{int}{frac}")
        .chars()
        .map(|c| char::from_digit(digit(c).unwrap(), 10).unwrap())
        .collect();
    let n: BigInt = all.parse().map_err(|_| "not_a_number")?;
    Ok(Frac {
        n,
        d: BigInt::from(10).pow(frac.chars().count() as u32),
    })
}

/// One rate from Ali's list: 1 `from` = `rate` `to`, on `day`, from `source` (his words: "NBE", "صراف").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rate {
    pub from: String,
    pub to: String,
    pub rate: String,
    pub day: String,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MoneyError {
    /// No rate in Ali's list connects these two (directly, the other way, or through EGP/USD).
    NoRate {
        from: String,
        to: String,
    },
    /// A rate in the list is broken (zero, negative, unreadable): which one.
    BadRate(usize),
    SameCurrency,
    UnknownCurrency(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converted {
    /// Rounded to the target's minor units, with thousands commas.
    pub value: String,
    pub exact: Frac,
    /// The rates used, as indexes into the list, in order, and whether each was used the other way (÷).
    pub used: Vec<(usize, bool)>,
}

fn rate_frac(r: &Rate, i: usize) -> Result<Frac, MoneyError> {
    let f = parse_decimal(&r.rate).map_err(|_| MoneyError::BadRate(i))?;
    if f.n == BigInt::from(0) {
        return Err(MoneyError::BadRate(i));
    }
    Ok(f)
}

/// The best single step from `a` to `b`: the newest direct rate, else the newest opposite one.
fn step(a: &str, b: &str, rates: &[Rate]) -> Result<Option<(usize, bool)>, MoneyError> {
    let newest = |want: &dyn Fn(&Rate) -> bool| {
        rates
            .iter()
            .enumerate()
            .filter(|(_, r)| want(r))
            .max_by(|x, y| x.1.day.cmp(&y.1.day).then(x.0.cmp(&y.0)))
            .map(|(i, _)| i)
    };
    if let Some(i) =
        newest(&|r: &Rate| r.from.eq_ignore_ascii_case(a) && r.to.eq_ignore_ascii_case(b))
    {
        rate_frac(&rates[i], i)?;
        return Ok(Some((i, false)));
    }
    if let Some(i) =
        newest(&|r: &Rate| r.from.eq_ignore_ascii_case(b) && r.to.eq_ignore_ascii_case(a))
    {
        rate_frac(&rates[i], i)?;
        return Ok(Some((i, true)));
    }
    Ok(None)
}

/// Convert exactly with Ali's rates.
pub fn convert(
    amount: &Frac,
    from: &str,
    to: &str,
    rates: &[Rate],
) -> Result<Converted, MoneyError> {
    let target = currency(to).ok_or_else(|| MoneyError::UnknownCurrency(to.into()))?;
    currency(from).ok_or_else(|| MoneyError::UnknownCurrency(from.into()))?;
    if from.eq_ignore_ascii_case(to) {
        return Err(MoneyError::SameCurrency);
    }
    let mut path: Option<Vec<(usize, bool)>> = step(from, to, rates)?.map(|s| vec![s]);
    if path.is_none() {
        for via in ["EGP", "USD"] {
            if via.eq_ignore_ascii_case(from) || via.eq_ignore_ascii_case(to) {
                continue;
            }
            if let (Some(a), Some(b)) = (step(from, via, rates)?, step(via, to, rates)?) {
                path = Some(vec![a, b]);
                break;
            }
        }
    }
    let used = path.ok_or_else(|| MoneyError::NoRate {
        from: from.to_ascii_uppercase(),
        to: to.to_ascii_uppercase(),
    })?;
    let mut x = amount.clone();
    for (i, back) in &used {
        let r = rate_frac(&rates[*i], *i)?;
        x = x.mul(&if *back { r.inv() } else { r });
    }
    Ok(Converted {
        value: x.show(target.places),
        exact: x,
        used,
    })
}

// ---------- reading the question ----------

fn clean(s: &str) -> String {
    s.chars().filter(|c| !matches!(*c, '\u{064B}'..='\u{065F}' | '\u{0640}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}' | '\u{061C}'))
        .map(|c| match c { 'أ' | 'إ' | 'آ' => 'ا', 'ى' => 'ي', 'ة' => 'ه', '\u{00A0}' | '\u{202F}' | '\t' | '\n' => ' ', _ => c }).flat_map(char::to_lowercase)
        .collect::<String>().split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// A money question read by code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub amount: Frac,
    pub from: &'static str,
    pub to: &'static str,
    pub amount_text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AskError {
    /// "1.500 euro": 1.5 or 1,500? Asked, not guessed.
    AmbiguousNumber(String),
    /// "دينار" or "lira" alone: which country?
    AmbiguousCurrency(String),
    /// Only one currency named ("500 دولار بكام?"): to what?
    NoTarget(&'static str),
}

const MULT: &[(&str, u64)] = &[
    ("الف", 1_000),
    ("الاف", 1_000),
    ("ألف", 1_000),
    ("k", 1_000),
    ("thousand", 1_000),
    ("مليون", 1_000_000),
    ("ملايين", 1_000_000),
    ("million", 1_000_000),
    ("m", 1_000_000),
    ("mn", 1_000_000),
];
const INTENT: &[&str] = &[
    " to ",
    " in ",
    " into ",
    " الي ",
    " لل",
    " ل",
    " بال",
    " ب",
    "كام",
    "بكام",
    "convert",
    "حول",
    "يعني",
    " = ",
    "how much",
    "worth",
    "قد ايه",
    "يساوي",
    "in ",
];

/// Currency words found in a cleaned text: (start, end, code) by char position; longest word first.
fn currencies_in(c: &[char]) -> Vec<(usize, usize, Result<&'static str, String>)> {
    let mut words: Vec<(&str, Result<&'static str, String>)> = Vec::new();
    for cur in CURRENCIES {
        for w in cur.words {
            words.push((w, Ok(cur.code)));
        }
    }
    for w in AMBIGUOUS {
        words.push((w, Err(w.to_string())));
    }
    words.sort_by_key(|w| std::cmp::Reverse(w.0.chars().count()));
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let mut hit = None;
        for (w, code) in &words {
            let wc: Vec<char> = clean(w).chars().collect();
            if i + wc.len() > c.len() || c[i..i + wc.len()] != wc[..] {
                continue;
            }
            let sym = wc.len() == 1 && !wc[0].is_alphanumeric();
            // a word must stand alone (an Arabic "ب" / "ال" / "لل" may be glued in front); a sign may touch the number
            let before_ok =
                sym || i == 0 || !c[i - 1].is_alphanumeric() || ends_with_prefix(&c[..i]);
            let after_ok = sym
                || i + wc.len() == c.len()
                || !c[i + wc.len()].is_alphanumeric()
                || (c[i + wc.len()] == 'ا' && w.starts_with('ج'));
            if before_ok && after_ok {
                hit = Some((i, i + wc.len(), code.clone()));
                break;
            }
        }
        if let Some(h) = hit {
            i = h.1;
            out.push(h);
        } else {
            i += 1;
        }
    }
    out
}

fn ends_with_prefix(before: &[char]) -> bool {
    let s: String = before
        .iter()
        .rev()
        .take(3)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let word_start =
        |n: usize| before.len() == n || !before[before.len() - n - 1].is_alphanumeric();
    (s.ends_with("بال") && word_start(3))
        || (s.ends_with("لل") && word_start(2))
        || (s.ends_with("ال") && word_start(2))
        || (s.ends_with('ب') && word_start(1))
        || (s.ends_with('ل') && word_start(1))
}

/// Read "5,000 EUR to EGP" and its many forms. None = not a money conversion question (the model or
/// another tool reads it). Some(Err) = a money question that must be asked back, never guessed.
pub fn parse_ask(text: &str) -> Option<Result<Ask, AskError>> {
    let low = clean(text);
    let c: Vec<char> = low.chars().collect();
    if c.iter().filter(|ch| ch.is_whitespace()).count() > 14 {
        return None;
    } // a long sentence is not a quick question
    let padded = format!(" {low} ");
    if !INTENT.iter().any(|w| padded.contains(w)) {
        return None;
    }
    let cur = currencies_in(&c);
    if cur.is_empty() {
        return None;
    }
    // the amount: the first number (with its separators) not inside a currency word
    let mut i = 0;
    let mut amount: Option<(usize, usize)> = None;
    while i < c.len() {
        if digit(c[i]).is_some() {
            let s = i;
            while i < c.len()
                && (digit(c[i]).is_some()
                    || (matches!(c[i], ',' | '.' | '٬' | '٫' | ' ')
                        && c.get(i + 1).is_some_and(|n| digit(*n).is_some())
                        && !(c[i] == ' ' && !three_after(&c, i + 1))))
            {
                i += 1;
            }
            amount = Some((s, i));
            break;
        }
        i += 1;
    }
    let (s, e) = amount?;
    // another number in the question (a second amount, a date): not a simple conversion
    if c[e..].iter().any(|ch| digit(*ch).is_some()) {
        return None;
    }
    let raw: String = c[s..e].iter().collect();
    let mut amt = match parse_decimal(&raw) {
        Ok(f) => f,
        Err("ambiguous_number") => return Some(Err(AskError::AmbiguousNumber(raw))),
        Err(_) => return None,
    };
    // "5 آلاف", "1.5 million", "20k"
    let after: String = c[e..].iter().collect::<String>();
    let next = after
        .trim_start()
        .split(|ch: char| !ch.is_alphanumeric())
        .next()
        .unwrap_or("");
    if let Some((_, m)) = MULT.iter().find(|(w, _)| clean(w) == next) {
        amt = Frac {
            n: amt.n * BigInt::from(*m),
            d: amt.d,
        };
    }
    // the source currency touches the amount (before it, or right after it and its multiplier); the target is another one
    let near = |p: &(usize, usize, Result<&'static str, String>)| {
        (p.1 <= s && c[p.1..s].iter().all(|ch| ch.is_whitespace()))
            || (p.0 >= e
                && c[e..p.0]
                    .iter()
                    .collect::<String>()
                    .split_whitespace()
                    .count()
                    <= 1)
    };
    let src = cur.iter().find(|p| near(p))?;
    let from = match &src.2 {
        Ok(code) => *code,
        Err(w) => return Some(Err(AskError::AmbiguousCurrency(w.clone()))),
    };
    let others: Vec<&(usize, usize, Result<&'static str, String>)> =
        cur.iter().filter(|p| p.0 != src.0).collect();
    let mut target: Option<&'static str> = None;
    for o in others {
        match &o.2 {
            Ok(code) if *code != from => {
                if target.is_none() {
                    target = Some(code);
                }
            }
            Ok(_) => {}
            Err(w) => return Some(Err(AskError::AmbiguousCurrency(w.clone()))),
        }
    }
    let to = match target {
        Some(t) => t,
        None => return Some(Err(AskError::NoTarget(from))),
    };
    Some(Ok(Ask {
        amount: amt,
        from,
        to,
        amount_text: raw.trim().to_string(),
    }))
}

fn three_after(c: &[char], i: usize) -> bool {
    c.len() >= i + 3
        && c[i..i + 3].iter().all(|ch| digit(*ch).is_some())
        && c.get(i + 3).is_none_or(|ch| digit(*ch).is_none())
}

// ---------- checking the AI model's reading (Ali's M6 note: the model understands; code checks) ----------

/// Every way a written amount can be read, smallest first: "1.500" → 1.5 and 1,500; "١٬٥٠٠" → 1,500;
/// "1,5" → 1.5. `after`: the words right after it ("5 آلاف" → ×1,000). Empty = not a number.
pub fn readings(amount_text: &str, after: &str) -> Vec<Frac> {
    let t: String = amount_text
        .trim()
        .chars()
        .filter(|c| !matches!(c, ' ' | '\u{00A0}' | '\u{202F}' | '\''))
        .map(|c| match c {
            '٬' => ',',
            '٫' => '.',
            _ => c,
        })
        .collect();
    if t.is_empty()
        || !t
            .chars()
            .all(|c| digit(c).is_some() || c == ',' || c == '.')
        || !t.chars().next().is_some_and(|c| digit(c).is_some())
        || !t.chars().last().is_some_and(|c| digit(c).is_some())
    {
        return vec![];
    }
    let mut out: Vec<Frac> = Vec::new();
    // dec: the decimal mark; the other mark may only group thousands (groups of 3 after the first)
    for (dec, grp) in [('.', ','), (',', '.')] {
        let parts: Vec<&str> = t.split(dec).collect();
        if parts.len() > 2 {
            continue;
        }
        let int = parts[0];
        let g: Vec<&str> = int.split(grp).collect();
        if g.len() > 1
            && (g[0].is_empty()
                || g[0].chars().count() > 3
                || g[1..].iter().any(|x| x.chars().count() != 3))
        {
            continue;
        }
        let frac = parts.get(1).copied().unwrap_or("");
        if frac.contains(grp) {
            continue;
        }
        // "1,500" is thousands only (as `parse_decimal` reads it): a comma before exactly 3 digits is
        // never a decimal mark in practice; "1.500" stays two-way (1.5 or 1,500: the M6 example)
        if dec == ',' && frac.chars().count() == 3 && !int.contains('.') {
            continue;
        }
        let all: String = format!("{}{frac}", int.replace(grp, ""))
            .chars()
            .map(|c| char::from_digit(digit(c).unwrap(), 10).unwrap())
            .collect();
        let Ok(n) = all.parse::<BigInt>() else {
            continue;
        };
        let f = Frac {
            n,
            d: BigInt::from(10).pow(frac.chars().count() as u32),
        };
        if !out.iter().any(|o| same(o, &f)) {
            out.push(f);
        }
    }
    let next = clean(after)
        .trim_start()
        .split(|ch: char| !ch.is_alphanumeric())
        .next()
        .unwrap_or("")
        .to_string();
    if let Some((_, m)) = MULT.iter().find(|(w, _)| clean(w) == next) {
        for f in &mut out {
            f.n = &f.n * BigInt::from(*m);
        }
    }
    out.sort_by(|a, b| (&a.n * &b.d).cmp(&(&b.n * &a.d)));
    out
}

/// Two fractions are the same amount.
pub fn same(a: &Frac, b: &Frac) -> bool {
    &a.n * &b.d == &b.n * &a.d
}

/// Digits of any kind as ASCII, Arabic separators as "," and ".", cleaned like the rest.
fn plain(s: &str) -> String {
    clean(s)
        .chars()
        .map(|c| match digit(c) {
            Some(d) => char::from_digit(d, 10).unwrap(),
            None => match c {
                '٬' => ',',
                '٫' => '.',
                _ => c,
            },
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The amount the model quotes is not in Ali's message (it made it up or changed it).
    NotInText,
    /// The model's number is not a possible reading of what Ali wrote ("1.500" read as 15).
    WrongValue,
    /// Not a number.
    Bad,
}

/// The model says Ali wrote `amount_text` and means `amount` (plain digits, "." for decimals). Code
/// checks both: the words are really in his message, and the number is one way to read them. Ok:
/// the amount, and the other readings (for "Change").
pub fn check_read(
    text: &str,
    amount_text: &str,
    amount: &str,
) -> Result<(Frac, Vec<Frac>), ReadError> {
    let (t, a) = (plain(text), plain(amount_text));
    if a.is_empty() || !a.chars().any(|c| c.is_ascii_digit()) {
        return Err(ReadError::Bad);
    }
    // the amount must stand alone in his words (not part of a longer number)
    let mut at = None;
    let mut from = 0;
    while let Some(p) = t[from..].find(&a) {
        let s = from + p;
        let e = s + a.len();
        let (pre, post) = (&t[..s], &t[e..]);
        // not part of a longer number: no digit touching it, and no "," or "." joining it to digits
        let mut back = pre.chars().rev();
        let mut fwd = post.chars();
        let (b1, b2, f1, f2) = (back.next(), back.next(), fwd.next(), fwd.next());
        let num_side = |x: Option<char>, y: Option<char>| {
            x.is_some_and(|c| c.is_ascii_digit())
                || (matches!(x, Some(',') | Some('.')) && y.is_some_and(|c| c.is_ascii_digit()))
        };
        if !num_side(b1, b2) && !num_side(f1, f2) {
            at = Some(e);
            break;
        }
        from = s + a.chars().next().map_or(1, char::len_utf8);
    }
    let Some(end) = at else {
        return Err(ReadError::NotInText);
    };
    let all = readings(&a, &t[end..]);
    if all.is_empty() {
        return Err(ReadError::Bad);
    }
    // the model writes plain numbers with "." for decimals (its rules say so): read it only that way
    // (found by the generator: "19.975" was refused as two-way by the general reader)
    let got = plain_number(amount).ok_or(ReadError::Bad)?;
    let Some(i) = all.iter().position(|r| same(r, &got)) else {
        return Err(ReadError::WrongValue);
    };
    let mut others = all.clone();
    let chosen = others.remove(i);
    Ok((chosen, others))
}

/// A plain number as the model (or a "Change" button) writes it: digits, "." for decimals, any
/// commas ignored. None = not that.
pub fn plain_number(said: &str) -> Option<Frac> {
    let said = plain(said).replace([',', ' '], "");
    let (int, frac) = said.split_once('.').unwrap_or((&said, ""));
    if int.is_empty()
        || !int.chars().all(|c| c.is_ascii_digit())
        || !frac.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    Some(Frac {
        n: format!("{int}{frac}").parse().ok()?,
        d: BigInt::from(10).pow(frac.len() as u32),
    })
}

/// `a` is within `per_mille` thousandths of `b` (both positive): two rate sites agree when they
/// differ by less than this (they update at different minutes).
pub fn near(a: &Frac, b: &Frac, per_mille: u32) -> bool {
    let zero = BigInt::from(0);
    if a.n <= zero || a.d <= zero || b.n <= zero || b.d <= zero {
        return false;
    }
    let diff = abs(&(&a.n * &b.d - &b.n * &a.d));
    diff * BigInt::from(1000) <= &b.n * &a.d * BigInt::from(per_mille)
}

/// The amount is above zero.
pub fn positive(a: &Frac) -> bool {
    (a.n > BigInt::from(0)) == (a.d > BigInt::from(0)) && a.n != BigInt::from(0)
}

/// a ÷ b.
pub fn div(a: &Frac, b: &Frac) -> Frac {
    a.mul(&b.inv())
}

/// The model's currency pick, checked: `code` is known and named in Ali's message or the recent chat
/// (`chat`), by its own words or by a family word ("دينار" → KWD, JOD or BHD). `target`: EGP may be
/// meant without being named ("بكام؟" in Egypt). Ok: the other currencies the same word could mean.
pub fn check_currency(
    text: &str,
    chat: &str,
    code: &str,
    target: bool,
) -> Option<Vec<&'static str>> {
    let cur = currency(code)?;
    let words = |hay: &str| currencies_in(&clean(hay).chars().collect::<Vec<_>>());
    for hay in [text, chat] {
        if words(hay)
            .iter()
            .any(|w| w.2.as_ref().is_ok_and(|c| *c == cur.code))
        {
            return Some(vec![]);
        }
    }
    for hay in [text, chat] {
        let c = clean(hay);
        for (w, fam) in FAMILIES {
            if fam.contains(&cur.code) && has_word(&c, w) {
                return Some(fam.iter().copied().filter(|x| *x != cur.code).collect());
            }
        }
    }
    (target && cur.code == "EGP").then(Vec::new)
}

/// `w` stands as a word in cleaned `c` (an Arabic ب / ال / لل / بال / ل may be glued in front).
fn has_word(c: &str, w: &str) -> bool {
    let cs: Vec<char> = c.chars().collect();
    let wc: Vec<char> = clean(w).chars().collect();
    (0..cs.len()).any(|i| {
        i + wc.len() <= cs.len()
            && cs[i..i + wc.len()] == wc[..]
            && (i == 0 || !cs[i - 1].is_alphanumeric() || ends_with_prefix(&cs[..i]))
            && (i + wc.len() == cs.len() || !cs[i + wc.len()].is_alphanumeric())
    })
}
