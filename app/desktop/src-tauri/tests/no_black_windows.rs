//! Ali's PX13 (2026-12-10): an empty black "C:\Users\…\Super App\python…" window opened during chats, because the
//! Python helpers were started without CREATE_NO_WINDOW. This reads the app's own source: every place that starts a
//! program must hide its window (`quiet(…)`, `creation_flags(…)`, or `py_cmd`, which calls `quiet`). A new
//! `Command::new` without one fails here, on Linux too, before it reaches Ali's laptop.

use std::path::{Path, PathBuf};

/// Starts that are fine with no flag: they never run on Windows, or open a window on purpose.
const ALLOWED: [(&str, &str); 4] = [
    ("self_desk.rs", "installer's own window"), // "Install the new app": the installer IS meant to be seen
    ("file_tool.rs", "explorer.exe"), // "Show in folder": opening Explorer IS the point
    ("file_tool.rs", "xdg-open"),     // Linux only
    ("linux.rs", "Command::new"),     // the Linux code box
];

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() { rs_files(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
    }
}

#[test]
fn no_black_windows() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let mut files = Vec::new();
    for d in ["desktop/src-tauri/src", "engine/src", "codebox/src", "phonelink/src"] {
        let d = root.join(d);
        if d.is_dir() { rs_files(&d, &mut files) }
    }
    assert!(files.len() > 50, "found the app's source ({} files)", files.len());
    let mut bad = Vec::new();
    let mut seen = 0;
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            if !l.contains("Command::new(") || l.trim_start().starts_with("//") { continue; }
            seen += 1;
            if ALLOWED.iter().any(|(file, what)| name == *file && l.contains(what)) { continue; }
            // py_cmd itself is the shared place; anything else needs the flag within the next 20 lines
            let near = lines[i..lines.len().min(i + 20)].join("\n");
            if near.contains("quiet(") || near.contains("creation_flags(") { continue; }
            bad.push(format!("{}:{}: {}", f.strip_prefix(&root).unwrap_or(f).display(), i + 1, l.trim()));
        }
    }
    assert!(seen >= 8, "the scan found the program starts ({seen})");
    assert!(bad.is_empty(), "programs started without hiding their window (use code_tool::quiet):\n{}", bad.join("\n"));
}
