//! Found by the Windows build (run 48160129825): on Windows, Python reads and writes pipes as cp1252, so every helper
//! that sends Arabic back (library, Transcriber, PDF, files, maths) failed ("charmap can't encode") or garbled it.
//! `code_tool::py_cmd` starts every helper in UTF-8 mode. Checked here:
//! - every Python the app starts goes through `py_cmd` (no helper is started the old way);
//! - Arabic and ✓ go in and come back exactly, also with a Windows-like (Latin-1) setting when this machine can
//!   make one, where the old way is shown to fail.

use std::io::Write;
use std::process::Stdio;
use superapp_desktop_lib::code_tool::py_cmd;

const SCRIPT: &str = "import sys, json\nq = json.loads(sys.stdin.read())\nprint(json.dumps({'n': len(q['text']), 'back': q['text'] + ' \u{2713}'}, ensure_ascii=False))\n";
const TEXT: &str = "الحمولة 12.5 طن والهوك بلوك 0.9، نسبة كام؟";

fn run(mut cmd: std::process::Command, latin: Option<&std::path::Path>) -> Result<serde_json::Value, String> {
    if let Some(d) = latin { cmd.env("LOCPATH", d).env("LC_ALL", "en_US.ISO-8859-1"); }
    let mut c = cmd.arg("-c").arg(SCRIPT).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    c.stdin.take().unwrap().write_all(serde_json::json!({ "text": TEXT }).to_string().as_bytes()).unwrap();
    let out = c.wait_with_output().unwrap();
    let s = String::from_utf8(out.stdout).map_err(|_| "not UTF-8".to_string())?;
    serde_json::from_str(s.trim()).map_err(|_| format!("bad answer {s:?} {}", String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("")))
}

fn good(v: &serde_json::Value) -> bool { v["n"] == TEXT.chars().count() && v["back"] == format!("{TEXT} \u{2713}") }

#[test]
fn arabic_goes_through_the_pipe_exactly() {
    let py = superapp_desktop_lib::code_tool::python_for_tests();
    let py = py.as_os_str();
    let v = run(py_cmd(py), None).expect("helper answered");
    assert!(good(&v), "{v}");
    // a Windows-like setting (Latin-1), made with this machine's own locale tool when it has one
    let d = std::env::temp_dir().join(format!("sa_latin_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&d);
    let made = !cfg!(windows) && std::process::Command::new("localedef").args(["-i", "en_US", "-f", "ISO-8859-1"]).arg(d.join("en_US.ISO-8859-1")).status().map(|s| s.success()).unwrap_or(false);
    if made {
        let v = run(py_cmd(py), Some(&d)).expect("helper answered");
        assert!(good(&v), "with py_cmd: {v}");
        // the old way (only -I) fails there, as it did on Windows: the test would catch it coming back
        let mut old = std::process::Command::new(py);
        old.arg("-I");
        assert!(!run(old, Some(&d)).map(|v| good(&v)).unwrap_or(false), "the old way should fail with Latin-1");
        eprintln!("python utf8: checked with a Latin-1 setting too");
    } else {
        eprintln!("python utf8: no Latin-1 setting on this machine; the Windows build checks the real thing");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn every_helper_is_started_through_py_cmd() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = vec![];
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("rs") { continue; }
        let t = std::fs::read_to_string(&p).unwrap();
        for (i, line) in t.lines().enumerate() {
            let starts_python = line.contains("\"-I\"") || line.contains("Command::new(&self.python)") || line.contains("Command::new(python)") || line.contains("Command::new(&python)");
            if starts_python && !line.contains("c.args([\"-X\", \"utf8\", \"-I\"])") && !line.contains("std::process::Command::new(python);") {
                found.push(format!("{}:{}: {}", p.file_name().unwrap().to_string_lossy(), i + 1, line.trim()));
            }
        }
    }
    assert!(found.is_empty(), "start Python with code_tool::py_cmd: {found:#?}");
}
