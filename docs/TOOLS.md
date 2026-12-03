# Exact tools (PLAN Phase 1 → Tools, FULL_PLAN §7)

Code: `app/tools/` (Rust). Tests: `cargo test --release` in that folder.
Rule: **code decides exact things** (money, measurements, loads). The AI calls these tools instead of guessing.

## Calculator (`src/calc.rs`), 2026-12-03
- **Maths:** `fend-core` 1.5.9 (MIT, github.com/printfn/fend). It uses exact fractions (0.1 + 0.2 = 0.3, 1/3 × 3 = 1), knows units (m, ft, kg, lb, t, bar, psi, °C…), and has no dependencies of its own. Pinned exactly.
- **Rounding:** `num-bigint` 0.5.1 (MIT OR Apache-2.0). We round exact fractions ourselves.
- **Not chosen:** `evalexpr` (AGPL, not safe for commercial use); `meval` and `numbat` (floating point: 0.1 + 0.2 = 0.30000000000000004, not OK for money).
- **API:** `calculate(text) -> CalcResult { ok, value, exact, error, detail }`. `exact = false` means the answer was rounded to 15 significant digits.

### Safety rules added on top of fend (each found by trying hard cases)
| # | Input | fend alone | Our rule |
|---|---|---|---|
| 1 | `٣ + ٤`, `١٬٥٠٠` | error | Arabic digits and separators → normal ones |
| 2 | `1,5 + 1` | **16** | Comma only as a thousands separator (`1,000`); otherwise refused (`ambiguous_comma`) |
| 3 | `2400 + 14%` | 2400.14 | Refused (`ambiguous_percent`): a person usually means 2,736 |
| 4 | `2400 * 14%` | "33600%" | `N%` → `(N/100)`, so it says **336**; `15% of 2400` → 360 |
| 5 | `(2+3` | 5 | Brackets must match (`unbalanced`) |
| 6 | `sqrt(-1)`, `10^10^10`, `46^82^52` | "0 + i", runs for ever, error | `complex`, `too_slow` (500 ms limit), `too_big` |
| 7 | `32739.00000000009 to 15 sf` | **32740** | fend gives the exact fraction; we round it (big whole numbers) |
| 7 | −0.0000000000738 (default display) | **"approx. 1"** | same as above |

Rule 7 is a real bug in fend's rounding, found by sweeping one million random cases. Worth reporting upstream (fend's GitHub issues) later; not done yet.

### Tests (generator: `tests/calc_generators.rs`)
- Each case comes from a seed. The expected answer comes from our own exact fractions (i128), never from fend.
- Half the cases are hard: Arabic digits, thousands commas, odd spacing, refused commas and percents, missing brackets, unit conversions with exact definitions, mixed units, divide by zero, huge powers, 1,201-character input.
- Results: main 4,953/4,953, held-out 4,946/4,946, random sample every run (~990/990), and **all 1,000,000 sample seeds: 990,626/990,626 (100 %)**.
- Skipped, openly: ~1 % of cases whose numbers are too big for the i128 oracle. They are counted, not judged.
- Oracle bugs found and fixed: a 39-digit answer was read as 0; two hand-written expected values in `rounding_known_cases` were rounded wrongly by me (the code was right).
- "Shapes" are coarse categories here (~4 %). The ≥ 60 % shape rule of the engine generators does not apply.

## Date maths (`src/dates.rs`), 2026-12-03
- **Calendar:** `jiff` 1.1.0 (Unlicense OR MIT, github.com/BurntSushi/jiff). Pinned exactly. Also considered: chrono, time (both MIT/Apache); jiff picked for its careful calendar rules.
- **Functions:** `parse_date`, `days_between`, `add_days`, `add_months`, `working_days_between`, `add_working_days`, `weekday_names` (English + Egyptian Arabic).
- **Rules:**
  - read ISO (2026-12-03) or the Egyptian order day/month/year (3/12/2026), with `-` `/` `.`, Arabic digits and invisible direction marks;
  - two-digit years (3/12/26) refused, since the century is unknown; impossible dates (29/2/2026) refused, never "corrected";
  - adding months keeps the day, or uses the month's last day (31 Jan + 1 month = 28/29 Feb);
  - working days: weekend Friday + Saturday by default; holidays skipped (a holiday listed twice or falling on the weekend counts once / not at all); both end days counted (Sunday → Thursday = 5).
- **Tests** (`tests/dates_generators.rs`): the oracle is our own calendar maths (Hinnant's public-domain days_from_civil) and day-by-day counting. Main 10,000/10,000, held-out 10,000/10,000, sample 2,500 every run, **all 2,500,000 sample seeds 100 %**.
- **Mutation check:** 4 deliberate bugs (month-end, off-by-one in working days, day/month swapped, last-day holiday) were each caught (68 to 2,397 failing cases).
- Shapes are coarse categories (~85); the ≥ 60 % shape rule is not met by this signature and is reported openly.

## Excel / CSV reader (`src/sheets.rs`), 2026-12-03
- **Library:** `calamine` 0.39.0 (MIT, github.com/tafia/calamine) reads .xlsx .xlsm .xlsb .xls .ods. Pinned exactly. Tests write workbooks with `rust_xlsxwriter` 0.105.0 (MIT OR Apache-2.0, test-only). Also considered: the `csv` crate (MIT/Unlicense), dropped because it silently skips blank lines, which shifts every row number after them.
- **CSV is our own small parser** (about 60 lines): keeps blank lines (row 7 in Excel stays row 7), quoted fields with commas and line breaks, `""` inside quotes, Windows and Unix line ends, Excel's UTF-8 mark (BOM).
- **Separator:** `.tsv` is always tab. Otherwise the reader tries tab, `;`, `,` on the first 50 lines and picks the one that (1) leaves no stray quotes and (2) gives the same column count (more than 1) on the most lines. Ties go to tab, then `;`, then `,`, because commas often appear inside text.
- **Values:** numbers keep exactly what the file says (`12.50` stays `12.50` in CSV; Excel numbers are shown with 15 significant digits like Excel), dates as `YYYY-MM-DD`, text, true/false, error cells. `Sheet::cell("B7")` accepts `$B$7` and lower case.
- **Refused clearly, never guessed:** missing file, unsupported type (.docx…), damaged workbook, a wrong sheet name (the answer lists the sheets that do exist), a CSV that is not UTF-8 (e.g. old Windows Arabic cp1256: save it as "CSV UTF-8"), files over 200 MB or 5,000,000 cells.
- **Tests** (`tests/sheets_generators.rs`): random workbooks (1–3 sheets with Arabic names, numbers, texts, booleans, dates) checked cell by cell over A1:AF32; hand-written CSV files (3 separators, BOM, CRLF, quoting, blank cells); cell references against our own base-26 maths; number display; refused files. Main 10,000/10,000, held-out 10,000/10,000, sample 2,500 every run, **sweep 300,000/300,000 (100 %)**. Shapes 66–72 % (sweep 55 %, because a large run repeats small files).
- **Found and fixed:** the `csv` crate dropped blank lines (rows shifted) → own parser. A `;` file whose text had a comma and a line break was read as comma-separated → the stray-quote rule.
- **Generator fixed openly:** a one-column CSV whose text contains an unquoted comma is byte-for-byte the same as a two-column comma file, so no reader can tell them apart. Excel and LibreOffice quote such text, so the generator now does too (177 of 10,000 cases had this shape).
- **Mutation check:** 4 deliberate bugs (stray-quote rule off, separator order flipped, BOM not removed, blank lines skipped) were each caught (1 to 1,057 failing cases).

### Still to do
- Unit converter extras (tons vs tonnes, Egyptian units like فدان and قيراط), money with exchange rates that Ali enters, Hijri dates and Egypt's official holiday list, code runner. Excel extras: formulas are read as their saved results only; writing Excel files comes with the documents work.
- Connect the calculator to the chat as a tool (needs the chat, Phase 1).
- A screen for it, if Ali wants one (mock-ups first).
