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

### Still to do
- Unit converter extras (tons vs tonnes, Egyptian units like فدان and قيراط), money with exchange rates that Ali enters, date math, Excel/CSV reader, code runner.
- Connect the calculator to the chat as a tool (needs the chat, Phase 1).
- A screen for it, if Ali wants one (mock-ups first).
