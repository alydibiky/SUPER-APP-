//! Backups (Phase 1 item 7): what goes in, never overwritten, damaged zips refused, restore backs up
//! now first and can be undone, unsafe paths refused, and which backups `prune` keeps.

use std::io::Write;
use std::path::PathBuf;
use superapp_desktop_lib::backup_store::{prune, BackupError, BackupInfo, Backups, Manifest};

fn setup(name: &str) -> (Backups, PathBuf) {
    let d = std::env::temp_dir().join(format!("sa_backup_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let data = d.join("data");
    for (p, t) in [("chats/c1.json", "{}"), ("chats/c2.json", "{}"), ("settings/internet.json", "{\"on\":true}"),
        ("memory/memory.json", "{\"version\":1,\"next_id\":3,\"facts\":[{\"id\":1},{\"id\":2}],\"trash\":[]}"),
        ("skills/crane-quotation/SKILL.md", "---\nname: crane-quotation\n---\n"), ("models/big.gguf", "MODEL"), ("web_saved/x.html", "cache"), ("logs/engine.log", "log")] {
        let f = data.join(p);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, t).unwrap();
    }
    let templates = d.join("docs").join("Templates");
    std::fs::create_dir_all(&templates).unwrap();
    std::fs::write(templates.join("Adrighem letter.docx"), "DOCX").unwrap();
    (Backups { data, templates, dir: d.join("docs").join("Backups") }, d)
}

#[test]
fn makes_a_backup_of_alis_data_only() {
    let (b, _) = setup("make");
    let i = b.make("daily", 1000, "2026-12-05 0915").unwrap();
    assert_eq!(i.name, "Super App backup 2026-12-05 0915.zip");
    let m = &i.manifest;
    assert_eq!((m.chats, m.facts, m.skills, m.templates), (2, 2, 1, 1));
    let paths: Vec<_> = m.files.iter().map(|f| f.path.as_str()).collect();
    assert!(paths.contains(&"templates/Adrighem letter.docx") && paths.contains(&"memory/memory.json"));
    assert!(!paths.iter().any(|p| p.starts_with("models/") || p.starts_with("web_saved/") || p.starts_with("logs/")), "{paths:?}");
    // never replaces another backup; no .tmp left behind
    let j = b.make("now", 2000, "2026-12-05 0915").unwrap();
    assert_eq!(j.name, "Super App backup 2026-12-05 0915 (2).zip");
    let names: Vec<_> = std::fs::read_dir(&b.dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names.len(), 2, "{names:?}");
    assert_eq!(b.list().iter().map(|x| x.manifest.made_ms).collect::<Vec<_>>(), vec![2000, 1000]);
}

#[test]
fn restore_backs_up_now_first_and_brings_the_old_data_back() {
    let (b, _) = setup("restore");
    let first = b.make("daily", 1000, "2026-12-04 0915").unwrap();
    // later: a new fact, a changed setting, a deleted chat, a new template
    std::fs::write(b.data.join("memory/memory.json"), "{\"facts\":[1,2,3]}").unwrap();
    std::fs::write(b.data.join("settings/internet.json"), "{\"on\":false}").unwrap();
    std::fs::remove_file(b.data.join("chats/c2.json")).unwrap();
    std::fs::write(b.templates.join("New.xlsx"), "X").unwrap();
    let before = b.restore(&first.name, 5000, "2026-12-05 1030").unwrap();
    assert_eq!(std::fs::read_to_string(b.data.join("settings/internet.json")).unwrap(), "{\"on\":true}");
    assert!(b.data.join("chats/c2.json").is_file());
    assert!(!b.templates.join("New.xlsx").exists());
    assert!(b.data.join("models/big.gguf").is_file(), "models are never touched");
    // …and the restore itself can be undone: the backup of now has the 3 facts and New.xlsx
    let now = b.list().into_iter().find(|x| x.name == before).unwrap();
    assert_eq!((now.manifest.why.as_str(), now.manifest.facts, now.manifest.templates), ("before_restore", 3, 2));
    b.restore(&before, 6000, "2026-12-05 1031").unwrap();
    assert_eq!(std::fs::read_to_string(b.data.join("settings/internet.json")).unwrap(), "{\"on\":false}");
    assert!(b.templates.join("New.xlsx").is_file());
}

#[test]
fn damaged_or_unsafe_backups_change_nothing() {
    let (b, _) = setup("bad");
    let i = b.make("daily", 1000, "2026-12-04 0915").unwrap();
    // flip bytes in the middle of the zip
    let p = b.dir.join(&i.name);
    let mut bytes = std::fs::read(&p).unwrap();
    let mid = bytes.len() / 3;
    for x in &mut bytes[mid..mid + 40] { *x ^= 0x5a; }
    std::fs::write(b.dir.join("Super App backup broken.zip"), &bytes).unwrap();
    std::fs::write(b.data.join("settings/internet.json"), "{\"on\":false}").unwrap();
    assert!(matches!(b.restore("Super App backup broken.zip", 2000, "x"), Err(BackupError::Damaged(_))));
    assert_eq!(std::fs::read_to_string(b.data.join("settings/internet.json")).unwrap(), "{\"on\":false}");
    // a zip with ../ in it
    let evil = b.dir.join("Super App backup evil.zip");
    let mut w = zip::ZipWriter::new(std::fs::File::create(&evil).unwrap());
    let o = zip::write::SimpleFileOptions::default();
    w.start_file("chats/../../escape.txt", o).unwrap();
    w.write_all(b"x").unwrap();
    w.start_file("manifest.json", o).unwrap();
    w.write_all(serde_json::to_string(&Manifest::default()).unwrap().as_bytes()).unwrap();
    w.finish().unwrap();
    assert!(matches!(b.restore("Super App backup evil.zip", 2000, "x"), Err(BackupError::Unsafe(_))));
    assert!(!b.data.parent().unwrap().join("escape.txt").exists());
    assert_eq!(b.restore("../secret.zip", 2000, "x"), Err(BackupError::NotFound));
    assert_eq!(b.restore("Super App backup missing.zip", 2000, "x"), Err(BackupError::NotFound));
}

fn info(name: &str, day: i64) -> BackupInfo { BackupInfo { name: name.into(), bytes: 1, manifest: Manifest { made_ms: (day * 86_400_000) as u64 + name.len() as u64, ..Default::default() } } }

#[test]
fn prune_keeps_14_days_and_8_weeks() {
    // two backups a day for 120 days (day 0 … 119)
    let list: Vec<BackupInfo> = (0..120).flat_map(|d| [info(&format!("d{d}a"), d), info(&format!("d{d}bb"), d)]).collect();
    let drop = prune(&list, 14, 8, &|ms| (ms / 86_400_000) as i64);
    let keep: Vec<&BackupInfo> = list.iter().filter(|b| !drop.contains(&b.name)).collect();
    let days: Vec<i64> = keep.iter().map(|b| (b.manifest.made_ms / 86_400_000) as i64).collect();
    // the newest of each of the last 14 days (the later one each day)
    for d in 106..120 { assert!(keep.iter().any(|b| b.name == format!("d{d}bb")), "day {d}"); }
    assert_eq!(days.iter().filter(|d| **d >= 106).count(), 14);
    // then one per week for 8 more weeks, nothing older
    let older: Vec<i64> = days.iter().copied().filter(|d| *d < 106).collect();
    assert_eq!(older.len(), 8, "{older:?}");
    let mut weeks: Vec<i64> = older.iter().map(|d| d.div_euclid(7)).collect();
    weeks.dedup();
    assert_eq!(weeks.len(), 8);
    assert_eq!(keep.len(), 22);
    // fewer than that: nothing is deleted
    assert!(prune(&list[..10], 14, 8, &|ms| (ms / 86_400_000) as i64).iter().all(|n| n.ends_with('a')));
}
