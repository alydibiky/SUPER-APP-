//! W: the first-run wizard's file, its model order (W-U4) and the laptop check it shows (W-U1/W-U2).
use superapp_desktop_lib::wizard::{order, view, ModelOut, WizardStore};
use superapp_engine::catalog;
use superapp_engine::hardware::Hw;

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sa_wizard_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn the_arabic_model_comes_first_then_the_big_brain() {
    let list = catalog::parse(catalog::TEAM_P).unwrap();
    let ids = order(&list);
    assert_eq!(ids.len(), 2);
    let arabic = list.iter().find(|m| m.id == ids[0]).unwrap();
    let brain = list.iter().find(|m| m.id == ids[1]).unwrap();
    assert!(arabic.jobs.contains(&superapp_engine::choose::Job::EgyptianArabic));
    assert!(brain.jobs.contains(&superapp_engine::choose::Job::General));
    assert!(arabic.size_mb() < brain.size_mb(), "the small Arabic model first, so Ali can chat soon");
}

#[test]
fn store_keeps_the_name_and_survives_a_broken_file() {
    let d = tmp("store");
    let s = WizardStore::new(d.join("settings").join("wizard.json"));
    assert!(!s.load().done, "first run: the wizard shows");
    let f = s.save("  Ali\n Aldibiki  ", false, 5).unwrap();
    assert_eq!((f.name.as_str(), f.done, f.done_ms), ("Ali Aldibiki", false, 0));
    s.save("علي", true, 99).unwrap();
    assert_eq!(s.load().name, "علي");
    assert!(s.load().done);
    std::fs::write(d.join("settings").join("wizard.json"), "{broken").unwrap();
    assert_eq!(s.load().name, "Ali Aldibiki", "a broken file falls back to the last good copy");
    let long: String = "ع".repeat(100);
    assert_eq!(s.save(&long, false, 0).unwrap().name.chars().count(), 60);
    std::fs::remove_dir_all(d).unwrap();
}

fn m(id: &str, size: u64, state: &str, have: u64) -> ModelOut {
    ModelOut { id: id.into(), name: id.into(), job: String::new(), size_mb: size, licence: "Apache-2.0".into(), note_en: String::new(), note_ar: String::new(), state: state.into(), have_mb: have, eta_s: None, error: String::new() }
}

#[test]
fn the_disk_line_counts_only_what_is_still_to_come() {
    let hw = Hw { ram_mb: Some(131_072), gpu_name: Some("AMD Radeon(TM) 8060S Graphics".into()), gpu_mb: Some(4096), free_mb: Some(30_000) };
    let f = Default::default();
    // 22,000 + 65,000 MB to fetch: 30 GB free is too little
    let v = view(&f, &hw, vec![m("jais", 22_000, "missing", 0), m("brain", 65_000, "missing", 0)], false);
    assert_eq!(v.total_mb, 87_000);
    assert_eq!(v.rows.iter().map(|r| (r.key, r.state)).collect::<Vec<_>>(), vec![("ram", "ok"), ("gpu", "ok"), ("gpu_mem", "low"), ("disk", "low")]);
    // brain installed, jais half done: 11,000 left + 10 % fits in 30,000
    let v = view(&f, &hw, vec![m("jais", 22_000, "paused", 11_000), m("brain", 65_000, "installed", 65_000)], false);
    assert_eq!(v.rows[3].state, "ok");
    assert_eq!(v.rows[3].need_mb, Some(12_100), "11,000 MB still to come + 10 %");
    assert_eq!(v.rows[2].need_mb, Some(65_536));
    assert_eq!(v.gpu_target_gb, 64);
}
