//! Tests start Python helpers with `code_tool::python_for_tests()` (the Python packed with every library, tzdata
//! included), never the app's `python()` — on the Windows build machine that is the runner's own Python, which has no
//! time-zone data ("No time zone found with key Africa/Cairo", run 48770358401).
#[test]
fn no_test_uses_the_apps_python() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut bad = vec![];
    for e in std::fs::read_dir(&dir).unwrap().flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "rs") && p.file_name().is_some_and(|n| n != "tests_use_packed_python.rs") {
            if std::fs::read_to_string(&p).unwrap_or_default().contains("code_tool::python()") { bad.push(p.display().to_string()); }
        }
    }
    assert!(bad.is_empty(), "use code_tool::python_for_tests() in: {bad:?}");
}
