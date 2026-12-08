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

## Units: Egyptian units, Arabic unit words, "which ton?" (`src/calc.rs`), 2026-12-03
- **Added to fend in one place** (`CUSTOM_UNITS`): feddan = 4,200 m², qirat = 175 m² (feddan/24), sahm = 175/24 m² (qirat/24), short ton = 2,000 lb, long ton = 2,240 lb.
- **Sources disagree on the feddan:** 4,200 m² ([Wikipedia: Feddan](https://en.wikipedia.org/wiki/Feddan), Egyptian land sales today), 4,200.83 m² (older qasaba definition), 4,083.33 m² (a 1973 paper). We use 4,200: Ali left the choice to us (2026-12-03) and this is the value in use today. The **ardeb is left out**: sources give 91.7 L to 198 L ([Egyptian units of measurement](https://en.wikipedia.org/wiki/Egyptian_units_of_measurement)); we never invent data.
- **Arabic unit words:** طن/أطنان, كيلوجرام/كجم, جرام, متر/م/أمتار, سم, مم, كيلومتر, لتر, مل, فدان/فدادين/أفدنة, قيراط/قراريط, سهم, هكتار, ساعة, دقيقة, ثانية, يوم, أسبوع; "مربع/مربعة" = ², "مكعب/مكعبة" = ³; "م٢" = m². Joined forms: "بالطن", "للمتر", "الطن", "لـ", "إلى/الى" = "to". Spelling variants (أ/ا, ة/ه), short vowels and invisible direction marks are ignored.
- **Refused, never guessed:**
  - English "ton" alone, because three tons exist (metric 1,000 kg, US 907.18 kg, UK 1,016.05 kg). "metric ton", "short ton" and "long ton" are fine. Arabic "طن" is metric.
  - "كيلو" alone, because Egyptians say it for both kg and km.
  - An unknown Arabic word (`unknown_word`).
- **Tests** (`tests/units_generators.rs`): 5 kinds (area, mass, length, volume, time), sums of two amounts, English/Arabic on either side, HARD mode (Arabic digits, no space or extra spaces, short vowels, spelling variants, direction marks) and refusals. Main 10,000/10,000, held-out 10,000/10,000, sample 2,500, **sweep 500,000/500,000 (100 %)**. Shapes 67–80 % (sweep 29 %: a large run repeats the same spellings).
- **Found by the generator and fixed:** "أمتار مربعة" (feminine) unknown; "55688.0long ton" (no space) refused as plain "ton". **Test fixed openly:** asking for "t" correctly answers in "t".
- **Mutation check:** 4 deliberate bugs (feddan 4,200.83, "ton" not refused, "بال" ignored, short vowels kept) were each caught (137 to 891 failing cases).

### Money with Ali's rates (`src/money.rs`, built 2026-12-05)
- Exact fractions (num-bigint), never floating point. Rates come only from Ali's own list (from, to, rate, day, source); none → `NoRate`, never a guess.
- Path: the newest direct rate → else the newest opposite rate (÷) → else through EGP → else through USD. Every answer lists the rates used.
- Rounded half away from zero to the currency's own decimals (KWD 3, others 2).
- Reads EN/AR: "5,000 EUR to EGP", "٥ آلاف يورو بكام جنيه", "$1,250.50 in EGP", "حول 300 ريال لجنيه". Asks back instead of guessing: "1.500" (1.5 or 1,500?), "دينار" / "lira" alone, no target currency.
- Tests: generator (expected worked out with separate i128 maths) 10k normal + 10k HARD + 10k held-out = 100 %, variety 89–99 %; 5/5 mutations caught. Bug found: two-word currencies split by extra spaces were missed.
- Not yet: the screen where Ali keeps his rates, and the answer in the chat (mock-ups first).

### Still to do
- Code runner. (Hijri dates and Egypt's holidays: built, see below.) Excel extras: formulas are read as their saved results only; writing Excel files comes with the documents work.
- Connect the calculator to the chat as a tool (needs the chat, Phase 1).
- A screen for it, if Ali wants one (mock-ups first).

## Instant answers in the chat (`src/quick.rs`)
- A message that is **only** a calculation or unit conversion is answered by `calc::calculate` before any model, and the answer says so.
- Ambiguous units or numbers (ton, kilo, comma, percent) → the app asks which one is meant.
- **Rule for catching a message:**
  - it has a number and an operation (+ − × ÷ ^ %, "of", or a conversion word such as to / in / الى / لـ);
  - it has at most 8 words that contain letters;
  - it is not a date or phone number (two or more "-" or "/" between digits).
- **Tests** (`tests/quick_generators.rs`):
  - 10k wrapped calculations, 10k held-out and a 2.5k sample, all 100 %;
  - 21 normal sentences with numbers, none caught;
  - a mutation check of the date guard, caught.

## Hijri dates + Egypt holidays (`src/hijri.rs`), 2026-12-05
- **Library:** `icu_calendar` 2.4.0 (Unicode-3.0, permissive, github.com/unicode-org/icu4x). Pinned exactly; Cargo.lock keeps its checksum and crates.io never deletes a published version. Also considered: `hijri_date`, `hijridate` (smaller, but icu has the official KACST Umm al-Qura table 1300–1600 AH and is maintained by Unicode).
- **Functions:** `to_hijri`, `from_hijri`, `month_days`, `in_table`, `parse_hijri`, `show` (EN/AR), `orthodox_easter`, `egypt_holidays`, `egypt_holiday_dates` (feeds `dates::working_days_between`).
- **Rules:**
  - two calendars: Umm al-Qura (Saudi table; outside 1300–1600 AH only an estimate, `in_table` says so) and tabular (fixed 30-year cycle);
  - impossible days (30 Shaban 1447, a 29-day month) refused, never moved;
  - reading: Arabic/English month names with many spellings (Egyptian "ربيع تاني", "ذوالقعدة" joined, "Rabi us Sani", "Sha'ban", "A.H."), Arabic/Persian digits, direction marks; "15/9/1447" only with a Hijri mark (هـ / AH), else it could be a Gregorian date; no day / no year / two years / two months → refused;
  - holidays: 7 fixed days, Sham el-Nessim = Monday after Coptic Orthodox Easter (Julian computus), moon days (New Year, Mawlid, Eid al-Fitr 3 days, Arafat, Eid al-Adha 3 days) marked `Kind::Moon` = expected; a moon holiday can fall twice in one year (Eid al-Fitr 2000) and both are listed.
- **Tests** (`tests/hijri_generators.rs`): oracles are our own textbook maths (Reingold & Dershowitz tabular formula, Gauss Julian Easter + Julian Day Number) and published Umm al-Qura anchor dates (10 dates 1445–1447), plus checks that always hold (round trip, next day, 29/30-day months, ≤ 3 days from tabular); holidays checked by converting every day of the year independently. Main 10,000/10,000, held-out 10,000/10,000, sample 2,500 every run 100 %. Reading shapes 82 % different (aim ≥ 60 %); the whole-run signature is 31 % because calendar and holiday cases have few shapes (reported openly).
- **Bugs the generator found (fixed in `parse_hijri`):** "1447" read as 147 (letter cleaning hit digits); "Jumada II" read as month 5; "al-" articles, "Sha'ban" apostrophe, "A.H." dots, "Akhir" (kh), Egyptian "تاني", joined "ذوالحجة", "us" article.
- **Mutation check:** 9 of 10 deliberate breaks caught. The survivor is the extra round-trip guard in `from_hijri`: icu already refuses those days, so it can't be caught; kept as a safety net.
- **Egypt fixes (2026-12-05, Ali's U3):** `Fixes` = per-month offset −1/0/+1 from the calendar. `set` refuses a month that isn't 29–30 days; `set_deduced` also moves the neighbour months a change *forces* (up to 12 each way), never a month Ali set himself, and returns every change; `align(today, egypt_date)` = the chat's "Use Egypt's date" (handles day 30 of a 29-day month); `check` validates a whole saved set. Tests `tests/hijri_fix_generators.rs`: oracle = plain calendar + offsets; each forced move must be needed; every refusal checked by brute force over ±3 months. Main 10,000/10,000, held-out 10,000/10,000, sample 2,500 every run. Mutations: 5/5 caught.
- **Chat reading (`src/hijri_quick.rs`):** today / Hijri → Gregorian / Gregorian → Hijri / "when is <holiday>" / holiday list / working days. `find_hijri_dates` reads year-ending pieces first (bug: two dates in a row shared a year). `month_year` reads "مارس ٢٠٢٧", "مارس سنة 2027", "March 2027" for "working days in a month" (`quick.rs`). Tests `tests/hijri_quick_generators.rs`: 10k + held-out + 2.5k, 100 %.
- **Web check (`app/desktop/src-tauri/src/date_turn.rs`, `from_web`):** a page counts only if it names today's Gregorian date and has exactly one Hijri date within a day; two different sites must agree, and no site may say another date. Generator of fake search pages (`tests/date_turn.rs`): 10k + held-out + 2.5k, 100 %.
