//! Files organizer, the laptop side: which folders may be organized (only Ali's own, never system or the app's own),
//! log names the screen may use, and the real organizer.py end to end: plan → apply → undo, a plan with a path outside
//! the folder refused before Python, exact copies listed. 10,000 random folder paths (+ held-out) against a separate model.
use serde_json::json;
use std::path::{Path, PathBuf};
use superapp_desktop_lib::code_tool;
use superapp_desktop_lib::organize_desk::{find_script, folder_problem, log_ok, OrganizeDesk};

#[test]
fn which_folders() {
    // real full paths on this computer (Windows: C:\…, elsewhere /…)
    let root = std::env::temp_dir().join(format!("sa_org_which_{}", std::process::id()));
    let home = root.join("home").join("ali");
    let data = home.join("AppData").join("Roaming").join("SuperApp");
    std::fs::create_dir_all(home.join("Downloads")).unwrap();
    let drive = PathBuf::from(if cfg!(windows) { "C:\\" } else { "/" });
    for (p, want) in [
        (PathBuf::from("relative/path"), Some("not_a_full_path")),
        (drive, Some("a_whole_drive")),
        (home.join("..").join("root"), Some("not_a_full_path")),
        (data.join("organizer"), Some("the_apps_own_folder")),
        (home.join("AppData").join("Local").join("Temp"), Some("a_system_folder")),
        (home.join(".cache"), Some("a_system_folder")),
        (home.clone(), Some("outside_your_folders")),
        (root.join("home").join("bob").join("Downloads"), Some("outside_your_folders")),
        (home.join("Downloads").join("nope-not-here"), Some("no_such_folder")),
        (home.join("Downloads"), None),
    ] { assert_eq!(folder_problem(&p, &home, &data), want, "{}", p.display()); }
    assert!(log_ok("org-1765000000000.json") && log_ok("del-1.json") && !log_ok("../x.json") && !log_ok("org-.json") && !log_ok("org-1.json.exe"));
    let _ = std::fs::remove_dir_all(root);
}

/// The model: a folder is fine iff it is strictly inside home, not inside app data, and no part is a system folder.
fn model(p: &str, home: &str, data: &str) -> bool {
    let (p, home, data) = (p.replace('\\', "/").to_lowercase(), home.replace('\\', "/").to_lowercase(), data.replace('\\', "/").to_lowercase());
    let parts: Vec<&str> = p.split('/').filter(|x| !x.is_empty()).collect();
    let hs: Vec<&str> = home.split('/').filter(|x| !x.is_empty()).collect();
    let ds: Vec<&str> = data.split('/').filter(|x| !x.is_empty()).collect();
    if parts.iter().any(|x| *x == "..") || parts.len() <= hs.len() || parts[..hs.len()] != hs[..] { return false; }
    if parts.len() >= ds.len() && parts[..ds.len()] == ds[..] { return false; }
    let first = parts[hs.len()].to_lowercase();
    first != "appdata" && !first.starts_with('.')
}

#[test]
fn ten_thousand_folders_and_held_out() {
    let root = std::env::temp_dir().join(format!("sa_org_{}", std::process::id()));
    let home = root.join("home").join("ali");
    let data = home.join("AppData").join("Roaming").join("SuperApp");
    let words = ["Downloads", "Documents", "Desktop", "AppData", "Windows", "Program Files", "ProgramData", "..", "Sokhna site", "2026", "$Recycle.Bin", "SuperApp", "Roaming", ".config"];
    for (name, seed) in [("folders", 1u64), ("held-out", 777_777u64)] {
        let mut x = seed;
        let mut n = 0;
        for _ in 0..10_000 {
            x ^= x << 13; x ^= x >> 7; x ^= x << 17;
            let k = 1 + (x % 4) as usize;
            let mut p = if x % 7 == 0 { root.join("home").join("bob") } else { home.clone() };
            let mut y = x;
            for _ in 0..k { y = y.rotate_left(11) ^ 0x9E37_79B9; p = p.join(words[(y % words.len() as u64) as usize]); }
            std::fs::create_dir_all(&p).ok();
            let got = folder_problem(&p, &home, &data).is_none();
            let want = model(&p.to_string_lossy(), &home.to_string_lossy(), &data.to_string_lossy()) && p.is_dir();
            assert_eq!(got, want, "{name}: {}", p.display());
            n += 1;
        }
        println!("{name}: {n}/10000");
    }
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn end_to_end_with_the_real_helper() {
    let root = std::env::temp_dir().join(format!("sa_org_e2e_{}", std::process::id()));
    let home: PathBuf = root.join("home");
    let dl = home.join("Downloads");
    std::fs::create_dir_all(&dl).unwrap();
    for (n, c) in [("Invoice 1.pdf", "A"), ("Invoice 1 copy.pdf", "A"), ("IMG_4471.jpg", "B"), ("lesson-1.mp3", "C")] { std::fs::write(dl.join(n), c).unwrap(); }
    let d = OrganizeDesk { python: code_tool::python_for_tests(), script: find_script(None).unwrap(), logs: root.join("data").join("organizer"), home: home.clone(), app_data: root.join("data") };
    let plan = d.call(json!({ "cmd": "plan", "folder": dl.to_string_lossy(), "rule": { "by": "groups", "groups": { "Invoice 1.pdf": "Invoices", "lesson-1.mp3": "../Lessons" } } }), 1).unwrap();
    assert_eq!(plan["moves"].as_array().unwrap().len(), 2);
    // a plan edited to move a file outside the folder is refused here, before Python
    let mut bad = plan.clone();
    bad["moves"][0]["to"] = json!(home.join("stolen.pdf").to_string_lossy());
    assert_eq!(d.call(json!({ "cmd": "apply", "plan": bad }), 2).unwrap_err(), "outside_the_folder");
    let done = d.call(json!({ "cmd": "apply", "plan": plan }), 3).unwrap();
    assert_eq!(done["log_id"], "org-3.json");
    assert!(dl.join("Invoices").join("Invoice 1.pdf").is_file() && dl.join("Lessons").join("lesson-1.mp3").is_file(), "'../Lessons' stays inside as Lessons");
    let back = d.call(json!({ "cmd": "undo", "log_id": "org-3.json" }), 4).unwrap();
    assert_eq!(back["back"], 2);
    assert!(dl.join("Invoice 1.pdf").is_file() && !dl.join("Invoices").exists());
    let dups = d.call(json!({ "cmd": "dups", "folder": dl.to_string_lossy() }), 5).unwrap();
    assert_eq!(dups["groups"].as_array().unwrap().len(), 1);
    assert_eq!(dups["total_bytes"], 1);
    assert_eq!(d.call(json!({ "cmd": "undo", "log_id": "../../etc/passwd" }), 6).unwrap_err(), "bad_log");
    assert_eq!(d.call(json!({ "cmd": "plan", "folder": home.to_string_lossy() }), 7).unwrap_err(), "outside_your_folders");
    assert_eq!(d.call(json!({ "cmd": "rm" }), 8).unwrap_err(), "bad_cmd");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn files_like_notion_rows_and_props() {
    use superapp_desktop_lib::organize_desk::{clean_props, kind_of, Props};
    let root = std::env::temp_dir().join(format!("sa_org_props_{}", std::process::id()));
    let dl = root.join("home").join("Documents").join("Sokhna");
    std::fs::create_dir_all(dl.join("photos")).unwrap();
    for n in ["Invoice 1021.pdf", "photos/IMG_1.JPG", "plan.dwg", "notes"] { std::fs::write(dl.join(n), "x").unwrap(); }
    let d = OrganizeDesk { python: code_tool::python_for_tests(), script: find_script(None).unwrap(), logs: root.join("data").join("organizer"), home: root.join("home"), app_data: root.join("data") };
    let f = dl.to_string_lossy().to_string();
    let rows = d.rows(&f).unwrap();
    let kinds: std::collections::BTreeMap<String, String> = rows.iter().map(|r| (r.name.clone(), r.kind.clone())).collect();
    assert_eq!(kinds["Invoice 1021.pdf"], "PDF");
    assert_eq!(kinds["IMG_1.JPG"], "Image", "sub-folders and capital endings");
    assert_eq!(kinds["plan.dwg"], "Drawing");
    assert_eq!(kinds["notes"], "Other");
    let inv = dl.join("Invoice 1021.pdf").to_string_lossy().to_string();
    let outside = root.join("home").join("x.pdf").to_string_lossy().to_string();
    let p = Props { project: " Sokhna\u{200f} port ".into(), crane: "Terex AC 100".into(), tags: vec!["#invoice".into(), "Invoice".into(), "".into()], by: "ai".into() };
    assert_eq!(d.set_props(&f, &[(inv.clone(), p), (outside, Props::default())]).unwrap(), 1, "only files inside the folder");
    let got = d.rows(&f).unwrap().into_iter().find(|r| r.path == inv).unwrap().props;
    assert_eq!((got.project.as_str(), got.tags.clone(), got.by.as_str()), ("Sokhna port", vec!["invoice".to_string()], "ai"));
    assert_eq!(std::fs::read_to_string(&inv).unwrap(), "x", "the file itself is never touched");
    assert_eq!(d.rows(&root.join("home").to_string_lossy()).unwrap_err(), "outside_your_folders");
    // 10,000 random props: clean_props keeps the rules (lengths, ≤ 8 tags, each once, no control marks)
    let mut x = 7u64;
    for _ in 0..10_000 {
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        let w = |k: u64| ["Sokhna", "  ", "\u{200f}", "Terex", "#tag", "TAG", "a\u{0007}b", &"long".repeat(30), "قيمة"][(k % 9) as usize].to_string();
        let p = Props { project: w(x) + &w(x >> 8), crane: w(x >> 16), tags: (0..(x % 14)).map(|i| w(x >> i)).collect(), by: if x % 2 == 0 { "ai".into() } else { "x".into() } };
        let c = clean_props(&p);
        assert!(c.project.chars().count() <= 60 && c.crane.chars().count() <= 60 && c.tags.len() <= 8);
        assert!(c.tags.iter().all(|t| !t.is_empty() && t.chars().count() <= 30 && !t.chars().any(char::is_control)));
        assert!(![&c.project, &c.crane].iter().chain(c.tags.iter().collect::<Vec<_>>().iter()).any(|s| s.contains('\u{200f}')), "no invisible marks");
        let low: std::collections::HashSet<String> = c.tags.iter().map(|t| t.to_lowercase()).collect();
        assert_eq!(low.len(), c.tags.len());
        assert!(c.by == "ai" || c.by == "ali");
        assert_eq!(kind_of("A.PDF"), "PDF");
    }
    let _ = std::fs::remove_dir_all(root);
}
