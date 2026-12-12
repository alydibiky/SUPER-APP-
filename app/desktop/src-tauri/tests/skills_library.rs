//! Ali's skill library (2026-12-11): the 13 collections from his list, in app/sidecar/skills-library. Every shipped
//! skill must pass the app's own importer (the same checks as a zip Ali adds); licences are there; nothing heavy or
//! odd slipped in; installing adds them once, switched off, never over Ali's own skill and never back after a remove.
use std::path::{Path, PathBuf};
use superapp_desktop_lib::skills_store::{unpack_path, SkillStore};

fn lib() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sidecar/skills-library") }

#[test]
fn every_shipped_skill_passes_the_apps_own_checks() {
    let idx: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(lib().join("library.json")).unwrap()).unwrap();
    let cols = idx.as_array().unwrap();
    assert_eq!(cols.len(), 13, "13 GitHub collections (frontend-design comes inside Anthropic's)");
    let mut n = 0;
    let mut names = std::collections::HashSet::new();
    for c in cols {
        let col = c["collection"].as_str().unwrap();
        assert!(lib().join(col).join("SOURCE.md").is_file());
        assert!(matches!(c["licence"].as_str().unwrap(), "MIT License" | "Apache License" | "per skill"), "{col}");
        assert_eq!(c["commit"].as_str().unwrap().len(), 40, "pinned to an exact commit");
        for sk in c["skills"].as_array().unwrap() {
            let name = sk["name"].as_str().unwrap();
            assert!(names.insert(name.to_string()), "{name} twice");
            unpack_path(&lib().join(col).join(name)).unwrap_or_else(|e| panic!("{col}/{name}: {e:?}"));
            n += 1;
        }
    }
    assert_eq!(n, 173, "177 found, 4 left out by the format rules (library.json says why)");
    assert!(names.contains("frontend-design") && names.contains("humanizer") && names.contains("security-audit"));
    // no pictures / video / archives, nothing over 1 MB, no links
    for e in walk(&lib()) {
        let m = std::fs::symlink_metadata(&e).unwrap();
        assert!(!m.file_type().is_symlink() && m.len() <= 1_000_000, "{}", e.display());
        let ext = e.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
        assert!(!["jpg", "png", "webp", "gif", "mp4", "mov", "zip", "exe", "dll"].contains(&ext.as_str()), "{}", e.display());
    }
}
fn walk(d: &Path) -> Vec<PathBuf> {
    let mut v = vec![];
    for e in std::fs::read_dir(d).unwrap().flatten() { let p = e.path(); if p.is_dir() { v.extend(walk(&p)); } else { v.push(p); } }
    v
}

#[test]
fn installing_adds_them_once_switched_off() {
    let d = std::env::temp_dir().join(format!("sa_skills_lib_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let store = SkillStore::new(d.clone());
    // Ali already has his own "humanizer": it stays his
    store.import_md("---\nname: humanizer\ndescription: Ali's own version\n---\nmine\n", false).unwrap();
    let (added, skipped) = store.install_library(&lib());
    assert_eq!(added, 172);
    assert_eq!(skipped.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(), ["humanizer"]);
    assert!(store.text("humanizer").unwrap().contains("Ali's own version"));
    let rows = store.list();
    // Ali's pick (2026-12-12, "do the library thing"): the recommended ones are on; his own humanizer is untouched
    let on: Vec<&str> = rows.iter().filter(|r| r.source.starts_with("library:") && r.on).map(|r| r.name.as_str()).collect();
    assert_eq!(on, ["diagram-design", "frontend-design", "security-audit"], "only the recommended library copies are on");
    assert!(rows.iter().filter(|r| r.source.starts_with("library:") && !["diagram-design", "frontend-design", "security-audit"].contains(&r.name.as_str())).all(|r| !r.on));
    // switched off by Ali: stays off after the next start
    store.set_on("security-audit", false).unwrap();
    // a second start adds nothing; a removed one stays removed
    assert_eq!(store.install_library(&lib()).0, 0);
    store.remove("caveman").unwrap();
    assert_eq!(store.install_library(&lib()).0, 0);
    assert!(store.row("caveman").is_none());
    assert!(!store.row("security-audit").unwrap().on, "Ali's off is kept");
    // Ali switches one on: it is used
    store.set_on("frontend-design", true).unwrap();
    assert!(store.enabled().iter().any(|r| r.name == "frontend-design"));
    let _ = std::fs::remove_dir_all(d);
}
