//! Spreadsheet reader generator tests: each case writes a real file with contents it knows
//! (Excel through rust_xlsxwriter, CSV written by hand), reads it back, and checks every cell.

use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use superapp_tools::sheets::*;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % ((hi - lo + 1) as u64)) as i64
    }
    fn chance(&mut self, pct: u64) -> bool {
        self.next() % 100 < pct
    }
    fn pick<'a>(&mut self, v: &[&'a str]) -> &'a str {
        v[(self.next() % v.len() as u64) as usize]
    }
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_sheets_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A decimal with at most 15 significant digits, as text, plus its canonical form (what the reader must show).
fn number(r: &mut Rng, hard: bool) -> (String, String) {
    let sig = r.range(1, if hard { 15 } else { 9 }) as usize;
    let mut digits: String = (0..sig)
        .map(|_| char::from(b'0' + r.range(0, 9) as u8))
        .collect();
    if digits.starts_with('0') {
        digits.replace_range(0..1, "7");
    }
    let point = r.range(-6, sig as i64 + 3); // where the decimal point goes
    let body = if point <= 0 {
        format!("0.{}{digits}", "0".repeat((-point) as usize))
    } else if point as usize >= sig {
        format!("{digits}{}", "0".repeat(point as usize - sig))
    } else {
        format!(
            "{}.{}",
            &digits[..point as usize],
            &digits[point as usize..]
        )
    };
    let canon = if body.contains('.') {
        body.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        body.clone()
    };
    let neg = r.chance(30);
    (
        if neg { format!("-{body}") } else { body },
        if neg { format!("-{canon}") } else { canon },
    )
}

const TEXTS: &[&str] = &[
    "ونش ٥٠ طن",
    "Liebherr LTM 1100",
    "  leading spaces",
    "line one\nline two",
    "عربي, with comma",
    "quote \"inside\"",
    "🚧 site",
    "=not a formula",
    "12,500",
    "1.5e3x",
    "مُحمّد",
    "\u{200F}RTL mark",
    "TRUE text",
    "2026-12-03 as text",
    "x",
];
const SHEETS: &[&str] = &[
    "Sheet1",
    "الأسعار",
    "Fleet 2026",
    "ونش",
    "Q4 (draft)",
    "Data",
];

fn case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng(seed);
    let kind = r.range(0, if hard { 5 } else { 2 });
    let tag = |s: String| format!("seed {seed}: {s}");
    let d = dir();
    match kind {
        // Excel workbook with random cells
        0 | 1 => {
            let path = d.join(format!("{seed}.xlsx"));
            let mut wb = Workbook::new();
            let date_fmt = Format::new().set_num_format("yyyy-mm-dd");
            let n_sheets = r.range(1, 3) as usize;
            let mut names: Vec<String> = Vec::new();
            while names.len() < n_sheets {
                let n = r.pick(SHEETS).to_string();
                if !names.contains(&n) {
                    names.push(n);
                }
            }
            let mut want: Vec<HashMap<(u32, u16), Value>> = Vec::new();
            for name in &names {
                let ws = wb.add_worksheet();
                ws.set_name(name)
                    .map_err(|e| tag(format!("set_name: {e}")))?;
                let mut cells = HashMap::new();
                for _ in 0..r.range(0, if hard { 40 } else { 12 }) {
                    let (row, col) = (
                        r.range(0, 30) as u32,
                        r.range(0, if hard { 30 } else { 6 }) as u16,
                    );
                    let v = match r.range(0, 4) {
                        0 | 1 => {
                            let (t, c) = number(&mut r, hard);
                            ws.write_number(row, col, t.parse::<f64>().unwrap())
                                .unwrap();
                            Value::Number(c)
                        }
                        2 => {
                            let t = r.pick(TEXTS);
                            ws.write_string(row, col, t).unwrap();
                            Value::Text(t.to_string())
                        }
                        3 => {
                            let b = r.chance(50);
                            ws.write_boolean(row, col, b).unwrap();
                            Value::Bool(b)
                        }
                        _ => {
                            let (y, m) = (r.range(1901, 2200) as u16, r.range(1, 12) as u8);
                            let dd = r.range(1, 28) as u8;
                            ws.write_datetime_with_format(
                                row,
                                col,
                                ExcelDateTime::from_ymd(y, m, dd).unwrap(),
                                &date_fmt,
                            )
                            .unwrap();
                            Value::Date(format!("{y:04}-{m:02}-{dd:02}"))
                        }
                    };
                    cells.insert((row, col), v);
                }
                want.push(cells);
            }
            wb.save(&path).map_err(|e| tag(format!("save: {e}")))?;
            if sheet_names(&path).map_err(|e| tag(format!("{e:?}")))? != names {
                return Err(tag("sheet names differ".into()));
            }
            for (i, name) in names.iter().enumerate() {
                let sh = read_sheet(&path, Some(name))
                    .map_err(|e| tag(format!("read {name}: {e:?}")))?;
                for row in 0..32u32 {
                    for col in 0..32u16 {
                        let reference = format!("{}{}", col_name(col as usize), row + 1);
                        let exp = want[i].get(&(row, col)).cloned().unwrap_or(Value::Empty);
                        let got = sh.cell(&reference).cloned();
                        if got.as_ref() != Some(&exp) {
                            return Err(tag(format!(
                                "{name}!{reference}: got {got:?}, want {exp:?}"
                            )));
                        }
                    }
                }
            }
            let _ = std::fs::remove_file(&path);
            // shape: per sheet, how many numbers / texts / booleans / dates it holds
            let kinds = |c: &HashMap<(u32, u16), Value>| {
                let n = |f: fn(&Value) -> bool| c.values().filter(|v| f(v)).count();
                format!(
                    "N{}T{}B{}D{}",
                    n(|v| matches!(v, Value::Number(_))),
                    n(|v| matches!(v, Value::Text(_))),
                    n(|v| matches!(v, Value::Bool(_))),
                    n(|v| matches!(v, Value::Date(_)))
                )
            };
            Ok(format!(
                "xlsx/{}",
                want.iter().map(kinds).collect::<Vec<_>>().join("|")
            ))
        }
        // CSV written by hand
        2 => {
            let sep = [",", ";", "\t"][r.range(0, 2) as usize];
            let (rows, cols) = (r.range(1, 12) as usize, r.range(1, 7) as usize);
            let mut grid = vec![vec![Value::Empty; cols]; rows];
            let mut text = if r.chance(40) {
                "\u{FEFF}".to_string()
            } else {
                String::new()
            };
            let nl = if r.chance(50) { "\r\n" } else { "\n" };
            let mut pattern = String::new(); // shape: which kind of field sits where
            for (ri, row) in grid.iter_mut().enumerate() {
                let mut fields = Vec::new();
                for (ci, cell) in row.iter_mut().enumerate() {
                    // the first row's first field is always present, so the separator is detectable
                    let k = if ri == 0 && ci < 2 && cols > 1 {
                        1
                    } else {
                        r.range(0, 3)
                    };
                    let f = match k {
                        0 => String::new(),
                        1 => {
                            let (t, _) = number(&mut r, hard);
                            *cell = Value::Number(t.clone());
                            t
                        }
                        _ => {
                            let t = r.pick(TEXTS).to_string();
                            *cell = Value::Text(t.clone());
                            t
                        }
                    };
                    pattern.push(['_', 'n', 't'][(k as usize).min(2)]);
                    // A 1-column file has no separator to detect: unquoted "a, b" is byte-for-byte a
                    // 2-column comma file. Real writers (Excel, LibreOffice) quote such text, so we do
                    // too (generator fixed openly, 2026-12-03; see docs/TOOLS.md).
                    let one_col_sep =
                        cols == 1 && (f.contains(',') || f.contains(';') || f.contains('\t'));
                    let needs_quotes = one_col_sep
                        || f.contains(sep)
                        || f.contains('"')
                        || f.contains('\n')
                        || f.contains('\r');
                    fields.push(if needs_quotes {
                        format!("\"{}\"", f.replace('"', "\"\""))
                    } else {
                        f
                    });
                }
                text.push_str(&fields.join(sep));
                text.push_str(nl);
                pattern.push('/');
            }
            let path = d.join(format!("{seed}.csv"));
            std::fs::write(&path, &text).unwrap();
            let sh = read_sheet(&path, None).map_err(|e| tag(format!("{e:?}")))?;
            for (ri, row) in grid.iter().enumerate() {
                for (ci, exp) in row.iter().enumerate() {
                    let reference = format!("{}{}", col_name(ci), ri + 1);
                    if sh.cell(&reference) != Some(exp) {
                        return Err(tag(format!(
                            "csv sep {sep:?} cols {cols} {reference}: got {:?}, want {exp:?}",
                            sh.cell(&reference)
                        )));
                    }
                }
            }
            let _ = std::fs::remove_file(&path);
            Ok(format!(
                "csv/{sep:?}/{}/{}/{pattern}",
                text.starts_with('\u{FEFF}'),
                nl.len()
            ))
        }
        // cell references
        3 => {
            let (row, col) = (r.range(0, 1_048_575) as usize, r.range(0, 16_383) as usize);
            // oracle: bijective base 26
            let mut name = String::new();
            let mut c = col + 1;
            while c > 0 {
                let m = (c - 1) % 26;
                name.insert(0, char::from(b'A' + m as u8));
                c = (c - 1) / 26;
            }
            if col_name(col) != name {
                return Err(tag(format!("col {col}: {} ≠ {name}", col_name(col))));
            }
            let mut reference = format!("{name}{}", row + 1);
            if r.chance(30) {
                reference = reference.to_lowercase();
            }
            if r.chance(30) {
                reference = format!("${name}${}", row + 1);
            }
            if parse_ref(&reference) != Some((row, col)) {
                return Err(tag(format!(
                    "parse {reference}: {:?}",
                    parse_ref(&reference)
                )));
            }
            let bad = r.pick(&[
                "A0", "XFE1", "1A", "A1048577", "AAAA1", "", "B07", "A-1", "A1.5", "ع1", "A 1",
            ]);
            if parse_ref(bad).is_some() {
                return Err(tag(format!("'{bad}' should be refused")));
            }
            Ok(format!("ref/{}", name.len()))
        }
        // Excel-style number display
        4 => {
            let (t, c) = number(&mut r, true);
            let got = excel_number(t.parse::<f64>().unwrap());
            if got != c {
                return Err(tag(format!("{t} shown as {got}, want {c}")));
            }
            Ok(format!("num/{}", c.len().min(18)))
        }
        // files that must be refused clearly
        _ => {
            let which = r.range(0, 4);
            let path = match which {
                0 => d.join("does_not_exist.xlsx"),
                1 => {
                    let p = d.join(format!("{seed}.docx"));
                    std::fs::write(&p, b"PK fake").unwrap();
                    p
                }
                2 => {
                    let p = d.join(format!("{seed}.xlsx"));
                    let junk: Vec<u8> = (0..r.range(0, 4000)).map(|_| r.next() as u8).collect();
                    std::fs::write(&p, junk).unwrap();
                    p
                }
                3 => {
                    let p = d.join(format!("{seed}.csv"));
                    std::fs::write(&p, [b'a', b',', 0xE3, 0xD1, 0xC7, b'\n']).unwrap();
                    p
                } // Windows-1256 Arabic bytes
                _ => {
                    let p = d.join(format!("{seed}.xlsx"));
                    let mut wb = Workbook::new();
                    wb.add_worksheet().set_name("Data").unwrap();
                    wb.save(&p).unwrap();
                    match read_sheet(&p, Some("Prices")) {
                        Err(SheetError::NoSuchSheet { available, .. })
                            if available == vec!["Data".to_string()] =>
                        {
                            let _ = std::fs::remove_file(&p);
                            return Ok("refused/no-sheet".into());
                        }
                        other => return Err(tag(format!("wrong sheet name: {other:?}"))),
                    }
                }
            };
            let got = read_sheet(&path, None);
            let _ = std::fs::remove_file(&path);
            let ok = matches!(
                (which, &got),
                (0, Err(SheetError::NotFound(_)))
                    | (1, Err(SheetError::Unsupported(_)))
                    | (2, Err(SheetError::Unreadable(_)))
                    | (3, Err(SheetError::Encoding(_)))
            );
            if ok {
                Ok(format!("refused/{which}"))
            } else {
                Err(tag(format!("case {which}: {got:?}")))
            }
        }
    }
}

fn run(name: &str, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize) {
    let (mut pass, mut total) = (0, 0);
    let mut shapes = HashSet::new();
    let mut fails = Vec::new();
    for s in seeds {
        total += 1;
        match case(s, s % 2 == 0) {
            Ok(sig) => {
                pass += 1;
                shapes.insert(sig);
            }
            Err(e) => {
                if fails.len() < 6 || std::env::var("SHOW_ALL").is_ok() {
                    fails.push(e)
                }
            }
        }
    }
    println!(
        "{name}: {pass}/{total} passed ({:.2} %), {} shapes ({:.0} %)",
        pass as f64 * 100.0 / total as f64,
        shapes.len(),
        shapes.len() as f64 * 100.0 / total as f64
    );
    for f in &fails {
        println!("  FAIL {f}");
    }
    (pass, total)
}

#[test]
fn sheets_main_10k() {
    let (p, t) = run("sheets main", 1..=10_000);
    assert_eq!(p, t);
}
#[test]
fn sheets_held_out_10k() {
    let (p, t) = run("sheets held-out", 900_001..=910_000);
    assert_eq!(p, t);
}
#[test]
fn sheets_sample_2500_every_run() {
    let seed = 7_000_000
        + (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            % 1_000)
            * 2_500;
    let (p, t) = run("sheets sample", seed..=seed + 2_499);
    assert_eq!(p, t, "seeds {seed}..");
}

#[test]
fn sheets_known_cases() {
    assert_eq!(
        excel_number(0.1 + 0.2),
        "0.3",
        "shown like Excel, not 0.30000000000000004"
    );
    assert_eq!(excel_number(1250000.0), "1250000");
    assert_eq!(excel_number(-0.000123), "-0.000123");
    assert_eq!(col_name(0), "A");
    assert_eq!(col_name(16_383), "XFD");
    assert_eq!(parse_ref("$b$7"), Some((6, 1)));
}

/// Big sweep, run by hand: SWEEP=1000000 cargo test --release --test sheets_generators sweep -- --ignored --nocapture
#[test]
#[ignore]
fn sheets_sweep() {
    let n: u64 = std::env::var("SWEEP")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100_000);
    let (p, t) = run("sheets sweep", 20_000_001..=20_000_000 + n);
    assert_eq!(p, t);
}
