//! The automation engine (Python, `app/sidecar/automation/`) gets Egypt's holidays from HERE (one shared place):
//! the desktop passes `egypt_holiday_dates` to it. Its tests use a copy of the list for 2026–2032
//! (`app/sidecar/automation/egypt_holidays_2026_2032.json`). This test fails if the copy and this code ever differ.
//! To write the copy again: `HOLIDAYS_WRITE=1 cargo test --test holidays_for_python`.
use superapp_tools::hijri::{egypt_holiday_dates, Calc, Fixes};

#[test]
fn the_python_copy_is_the_same_list() {
    let mut out = String::from("{\n");
    for (i, y) in (2026..=2032).enumerate() {
        let days: Vec<String> = egypt_holiday_dates(y, Calc::UmmAlQura, &Fixes::default()).iter().map(|d| format!("\"{d}\"")).collect();
        out.push_str(&format!("  \"{y}\": [{}]{}\n", days.join(", "), if i < 6 { "," } else { "" }));
    }
    out.push_str("}\n");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../sidecar/automation/egypt_holidays_2026_2032.json");
    if std::env::var("HOLIDAYS_WRITE").is_ok() { std::fs::write(path, &out).unwrap(); }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n"), out, "the Python copy differs: write it again");
}
