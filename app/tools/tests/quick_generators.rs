//! Instant answers: 10,000 calculations wrapped in Ali-style words (English, Egyptian, Franco), half in
//! HARD mode, must give exactly the calculator's own answer; and normal sentences, even full of
//! numbers, must NEVER be caught (they go to the model). Held-out seeds + the 2,500 sample too.

use superapp_tools::calc::calculate;
use superapp_tools::quick::{quick, Quick};

struct R(u64);
impl R {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len())]
    }
}

const CORES: &[&str] = &[
    "15000 * 1.14",
    "15% of 87500",
    "3 feddan to m^2",
    "3 فدان الى متر مربع",
    "100 km in miles",
    "2+2",
    "١٥٠٠٠ × ١٫١٤",
    "87,500 * 2",
    "10 kg in lb",
    "(250 + 750) / 4",
    "2^10",
    "1000 / 3",
    "12.5 * 8",
    "45000 ÷ 12",
    "7 * 24 * 60",
    "3 قيراط الى متر مربع",
    "50 tonne to kg",
    "60 mph to km/h",
    "500 m^2 to feddan",
    "1 mile to m",
    "120 - 35.5",
    "3 * (4 + 5)",
    "0.14 * 250000",
];
const PRE: &[&str] = &[
    "",
    "",
    "what is ",
    "What's ",
    "how much is ",
    "calculate ",
    "احسب ",
    "احسبلي ",
    "كام ",
    "حوّل ",
    "لو سمحت ",
    "please ",
    "e7seb ",
];
const POST: &[&str] = &[
    "",
    "",
    "?",
    "؟",
    " =",
    " = ?",
    " please",
    " يساوي كام",
    " كام",
    "!",
    " لو سمحت",
];

fn hard(r: &mut R, s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match r.below(40) {
            0 if ch == ' ' => out.push_str("   "),
            1 => {
                out.push('\u{200F}');
                out.push(ch)
            }
            _ => out.push(ch),
        }
    }
    if r.below(4) == 0 {
        out = format!("\u{202B}{out}")
    }
    out
}

fn check(seed: u64) -> Result<(), String> {
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let core = r.pick(CORES);
    let wrapped = format!("{}{}{}", r.pick(PRE), core, r.pick(POST));
    let text = if r.below(2) == 0 {
        hard(&mut r, &wrapped)
    } else {
        wrapped
    };
    let want = calculate(core);
    match quick(&text) {
        Some(Quick::Answer { value, exact, .. })
            if want.ok && value == want.value && exact == want.exact =>
        {
            Ok(())
        }
        other => Err(format!(
            "seed {seed}: {text:?} → {other:?}, wanted {:?}",
            want.value
        )),
    }
}

fn run(from: u64, n: u64) -> Vec<String> {
    (from..from + n)
        .filter_map(|s| check(s).err())
        .take(5)
        .collect()
}

#[test]
fn ten_thousand_wrapped_calculations() {
    assert_eq!(run(1, 10_000), Vec::<String>::new());
}
#[test]
fn held_out() {
    assert_eq!(run(8_000_001, 10_000), Vec::<String>::new());
}
#[test]
fn sample_2500() {
    assert_eq!(run(4242, 2_500), Vec::<String>::new());
}

#[test]
fn normal_sentences_are_never_caught() {
    for t in [
        "2026-12-03",
        "010-1234-5678",
        "٣/١٢/٢٠٢٦",
        "I need a 50 ton crane for 3 days",
        "call me at 010-1234-5678",
        "the meeting is on 2026-12-03",
        "meeting on 3/12/2026",
        "Make an invoice for Hassan Allam, 3 days, 50 ton",
        "احنا محتاجين ونش ٥٠ طن بكره الصبح",
        "How many tons can a 100-ton crane lift at 20 m radius",
        "What's 15% of the market in Egypt",
        "Plan a trip to Istanbul for 4 days",
        "دورلي على فاتورة شهر ٣",
        "Write a SQL query that lists late invoices from 2025",
        "I have 2 cranes in Cairo and 3 in Alex",
        "send the quote to Ahmed in 2 hours",
        "Gemma 4 31B or Qwen3.8 27B?",
        "Is 5 years too old for a crane?",
        "error[E0499]: cannot borrow as mutable more than once",
        "رتبلي ٣ مهام للنهارده",
        "Summarize chapter 4 in 5 points",
    ] {
        assert_eq!(quick(t), None, "{t}");
    }
}

#[test]
fn asks_instead_of_guessing() {
    assert!(matches!(
        quick("5 tons to kg"),
        Some(Quick::Ask {
            error: "ambiguous_ton",
            ..
        })
    ));
    assert!(matches!(
        quick("احسب 2 كيلو + 3 كيلو"),
        Some(Quick::Ask {
            error: "ambiguous_kilo",
            ..
        })
    ));
}
