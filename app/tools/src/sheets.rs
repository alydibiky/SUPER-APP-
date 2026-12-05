//! Excel / LibreOffice / CSV reader: the AI reads Ali's real numbers instead of guessing.
//!
//! - .xlsx .xlsm .xls .xlsb .ods are read by calamine (MIT); .csv/.txt/.tsv by our own small reader
//!   (the csv library skipped blank lines, which moved every later row: wrong cell references).
//! - Read only. Nothing is ever written; macros are never run (calamine only reads stored values).
//! - Formulas: the value Excel saved the last time it calculated.
//! - Every value can be pointed at: file + sheet + cell (e.g. "B7"), so answers can say where they came from.
//! - Numbers are shown like Excel shows them: at most 15 significant digits, so 0.1+0.2 saved by Excel
//!   as 0.30000000000000004 reads as 0.3.
//! - Limits: files up to 200 MB and 5,000,000 cells, so a huge or broken file can't freeze the laptop.

use calamine::{open_workbook_auto, Data, Reader};
use std::path::Path;

pub const MAX_FILE_BYTES: u64 = 200 * 1024 * 1024;
pub const MAX_CELLS: usize = 5_000_000;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Empty,
    /// A number as text, exactly as shown (e.g. "1250000", "-0.75", "0.000123").
    Number(String),
    Text(String),
    Bool(bool),
    /// "2026-12-03", or "2026-12-03 14:30:00" when there is a time.
    Date(String),
    /// An Excel error such as "#DIV/0!".
    Error(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum SheetError {
    NotFound(String),
    TooBig(String),
    /// Not a spreadsheet type we read (e.g. .docx).
    Unsupported(String),
    /// The file is damaged or not really what its name says.
    Unreadable(String),
    /// Asked for a sheet that is not in the file; the real names are listed.
    NoSuchSheet {
        asked: String,
        available: Vec<String>,
    },
    /// A CSV that is not UTF-8 (e.g. old Arabic Windows-1256): refused rather than shown garbled.
    Encoding(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub file: String,
    pub name: String,
    /// rows[r][c] is the cell at row r+1, column c+1 ("A1" = rows[0][0]).
    pub rows: Vec<Vec<Value>>,
}

impl Sheet {
    /// The value at a reference like "B7" (Empty when outside the used area).
    pub fn cell(&self, reference: &str) -> Option<&Value> {
        let (r, c) = parse_ref(reference)?;
        Some(
            self.rows
                .get(r)
                .and_then(|row| row.get(c))
                .unwrap_or(&Value::Empty),
        )
    }
}

/// 0 → "A", 25 → "Z", 26 → "AA", 16383 → "XFD".
pub fn col_name(mut c: usize) -> String {
    let mut s = Vec::new();
    loop {
        s.push(b'A' + (c % 26) as u8);
        if c < 26 {
            break;
        }
        c = c / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap()
}

/// "B7" → (6, 1) as (row, column) from 0. Lower case and "$" are allowed ("$b$7"). Max XFD1048576.
pub fn parse_ref(reference: &str) -> Option<(usize, usize)> {
    let t: String = reference
        .trim()
        .chars()
        .filter(|c| *c != '$')
        .collect::<String>()
        .to_ascii_uppercase();
    let split = t.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = t.split_at(split);
    if letters.is_empty()
        || letters.len() > 3
        || !letters.bytes().all(|b| b.is_ascii_uppercase())
        || !digits.bytes().all(|b| b.is_ascii_digit())
        || digits.starts_with('0')
    {
        return None;
    }
    let col = letters
        .bytes()
        .fold(0usize, |a, b| a * 26 + (b - b'A' + 1) as usize)
        - 1;
    let row: usize = digits.parse().ok()?;
    (col <= 16_383 && (1..=1_048_576).contains(&row)).then_some((row - 1, col))
}

/// A number shown like Excel: at most 15 significant digits, no exponent, no trailing zeros.
pub fn excel_number(x: f64) -> String {
    if !x.is_finite() {
        return "#NUM!".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    let sci = format!("{:.14e}", x); // e.g. "-1.23450000000000e3", correctly rounded to 15 digits
    let (mant, exp) = sci.split_once('e').unwrap();
    let exp: i64 = exp.parse().unwrap();
    let neg = mant.starts_with('-');
    let digits: String = mant.chars().filter(|c| c.is_ascii_digit()).collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let point = exp + 1; // digits before the decimal point
    let body = if point <= 0 {
        format!("0.{}{digits}", "0".repeat((-point) as usize))
    } else if point as usize >= digits.len() {
        format!("{digits}{}", "0".repeat(point as usize - digits.len()))
    } else {
        format!(
            "{}.{}",
            &digits[..point as usize],
            &digits[point as usize..]
        )
    };
    if neg {
        format!("-{body}")
    } else {
        body
    }
}

fn check_file(path: &Path) -> Result<(), SheetError> {
    let shown = path.display().to_string();
    let meta = std::fs::metadata(path).map_err(|_| SheetError::NotFound(shown.clone()))?;
    if !meta.is_file() {
        return Err(SheetError::NotFound(shown));
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(SheetError::TooBig(format!(
            "{shown}: {} MB (max {} MB)",
            meta.len() / 1_048_576,
            MAX_FILE_BYTES / 1_048_576
        )));
    }
    Ok(())
}

fn ext(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

fn is_csv(path: &Path) -> bool {
    matches!(ext(path).as_str(), "csv" | "txt" | "tsv")
}

/// The names of the sheets in a file (a CSV has one sheet, named after the file).
pub fn sheet_names(path: &Path) -> Result<Vec<String>, SheetError> {
    check_file(path)?;
    if is_csv(path) {
        return Ok(vec![path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()]);
    }
    if !matches!(ext(path).as_str(), "xlsx" | "xlsm" | "xls" | "xlsb" | "ods") {
        return Err(SheetError::Unsupported(path.display().to_string()));
    }
    let wb = open_workbook_auto(path).map_err(|e| SheetError::Unreadable(e.to_string()))?;
    Ok(wb.sheet_names().to_vec())
}

/// Read one sheet (None = the first one).
pub fn read_sheet(path: &Path, sheet: Option<&str>) -> Result<Sheet, SheetError> {
    let names = sheet_names(path)?;
    let name = match sheet {
        None => names
            .first()
            .cloned()
            .ok_or_else(|| SheetError::Unreadable("no sheets".into()))?,
        Some(s) => names
            .iter()
            .find(|n| n.as_str() == s || n.trim().eq_ignore_ascii_case(s.trim()))
            .cloned()
            .ok_or_else(|| SheetError::NoSuchSheet {
                asked: s.into(),
                available: names.clone(),
            })?,
    };
    let file = path.display().to_string();
    if is_csv(path) {
        return Ok(Sheet {
            file,
            name,
            rows: read_csv(path)?,
        });
    }
    let mut wb = open_workbook_auto(path).map_err(|e| SheetError::Unreadable(e.to_string()))?;
    let range = wb
        .worksheet_range(&name)
        .map_err(|e| SheetError::Unreadable(e.to_string()))?;
    let (h, w) = range.get_size();
    if h.saturating_mul(w) > MAX_CELLS {
        return Err(SheetError::TooBig(format!("{h} rows × {w} columns")));
    }
    let (r0, c0) = range
        .start()
        .map(|(r, c)| (r as usize, c as usize))
        .unwrap_or((0, 0));
    let mut rows = vec![Vec::new(); r0];
    for row in range.rows() {
        let mut out = vec![Value::Empty; c0];
        out.extend(row.iter().map(convert));
        while out.last() == Some(&Value::Empty) {
            out.pop();
        }
        rows.push(out);
    }
    while rows.last().is_some_and(|r| r.is_empty()) {
        rows.pop();
    }
    Ok(Sheet { file, name, rows })
}

fn convert(d: &Data) -> Value {
    match d {
        Data::Empty => Value::Empty,
        Data::Int(i) => Value::Number(i.to_string()),
        Data::Float(f) => Value::Number(excel_number(*f)),
        Data::String(s) => Value::Text(s.clone()),
        Data::Bool(b) => Value::Bool(*b),
        Data::Error(e) => Value::Error(e.to_string()),
        Data::DateTimeIso(s) => Value::Date(s.replace('T', " ")),
        Data::DurationIso(s) => Value::Text(s.clone()),
        Data::DateTime(dt) if dt.is_duration() => Value::Number(excel_number(dt.as_f64())),
        Data::DateTime(dt) => {
            let (y, m, d, hh, mm, ss, _ms) = dt.to_ymd_hms_milli();
            if hh == 0 && mm == 0 && ss == 0 {
                Value::Date(format!("{y:04}-{m:02}-{d:02}"))
            } else {
                Value::Date(format!("{y:04}-{m:02}-{d:02} {hh:02}:{mm:02}:{ss:02}"))
            }
        }
    }
}

/// A plain decimal like "-12.50" or "7": shown as a number, with the user's own digits kept.
fn plain_number(s: &str) -> bool {
    let t = s.strip_prefix('-').unwrap_or(s);
    let (i, f) = t.split_once('.').unwrap_or((t, "0"));
    !i.is_empty()
        && !f.is_empty()
        && i.bytes().all(|b| b.is_ascii_digit())
        && f.bytes().all(|b| b.is_ascii_digit())
}

/// Split CSV text into records (RFC 4180: quotes, doubled quotes, line breaks inside quotes).
/// Blank lines are KEPT as empty rows, so row numbers match what Excel shows (found by the
/// generator: the csv library skipped them and every later row moved up by one).
fn split_csv(text: &str, sep: char, limit: usize) -> Vec<Vec<String>> {
    split_csv_checked(text, sep, limit).0
}

/// Like split_csv, and also counts "stray" quotes: a quote in the middle of a plain field, or text
/// right after a closing quote. A right separator gives none; a wrong one often does.
fn split_csv_checked(text: &str, sep: char, limit: usize) -> (Vec<Vec<String>>, usize) {
    let mut stray = 0usize;
    let mut just_closed = false;
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if just_closed && !quoted {
            just_closed = false;
            if c != sep && c != '\r' && c != '\n' && c != '"' {
                stray += 1;
            }
        }
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                    just_closed = true;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' && field.is_empty() {
            quoted = true;
        } else if c == '"' {
            stray += 1;
            field.push(c);
        } else if c == sep {
            row.push(std::mem::take(&mut field));
        } else if c == '\r' || c == '\n' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field));
            rows.push(std::mem::take(&mut row));
            if rows.len() >= limit {
                return (rows, stray);
            }
        } else {
            field.push(c);
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    (rows, stray)
}

/// The separator that leaves no stray quotes and gives the same number of columns (more than one)
/// on the most lines of the first 50. Ties: tab, then ";", then "," (tabs almost never appear
/// inside text; commas often do).
fn detect_separator(text: &str) -> char {
    let mut best = (',', (false, 0usize));
    for sep in ['\t', ';', ','] {
        let (rows, stray) = split_csv_checked(text, sep, 50);
        let mut counts: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
        for r in rows.iter().filter(|r| r.len() > 1) {
            *counts.entry(r.len()).or_default() += 1;
        }
        let score = (stray == 0, counts.values().copied().max().unwrap_or(0));
        if score > best.1 {
            best = (sep, score);
        }
    }
    best.0
}

fn read_csv(path: &Path) -> Result<Vec<Vec<Value>>, SheetError> {
    let bytes = std::fs::read(path).map_err(|e| SheetError::Unreadable(e.to_string()))?;
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes); // Excel's UTF-8 mark
    let text =
        std::str::from_utf8(bytes).map_err(|_| SheetError::Encoding(path.display().to_string()))?;
    let sep = if ext(path) == "tsv" {
        '\t'
    } else {
        detect_separator(text)
    };
    let records = split_csv(text, sep, usize::MAX);
    if records.iter().map(Vec::len).sum::<usize>() > MAX_CELLS {
        return Err(SheetError::TooBig(format!("more than {MAX_CELLS} cells")));
    }
    let mut rows: Vec<Vec<Value>> = records
        .into_iter()
        .map(|rec| {
            let mut row: Vec<Value> = rec
                .into_iter()
                .map(|f| {
                    if f.is_empty() {
                        Value::Empty
                    } else if plain_number(&f) {
                        Value::Number(f)
                    } else {
                        Value::Text(f)
                    }
                })
                .collect();
            while row.last() == Some(&Value::Empty) {
                row.pop();
            }
            row
        })
        .collect();
    while rows.last().is_some_and(|r| r.is_empty()) {
        rows.pop();
    }
    Ok(rows)
}
