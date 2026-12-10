//! IN3: which drive holds the models. 10,000 cases + held-out: never moves models already there, never a drive that
//! wasn't listed or has no room, never writes anything on a refusal, and what is saved is read back exactly.
use std::path::PathBuf;
use superapp_desktop_lib::models_place::{choose, dir_on, load, places, FILE};

fn tmp(name: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("sa_place_{name}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }

struct R(u64);
impl R { fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } fn n(&mut self, k: u64) -> u64 { self.next() % k } }

fn one(seed: u64, base: &std::path::Path) -> Vec<String> {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut bad = vec![];
    let need: u64 = [126_046_577, 1_000, 0, 500_000][r.n(4) as usize];
    let roots: Vec<(PathBuf, Option<u64>)> = (0..1 + r.n(4)).map(|i| {
        let free = match r.n(5) { 0 => None, 1 => Some(need), 2 => Some(need.saturating_sub(1)), _ => Some(r.n(400_000_000)) };
        (base.join(format!("drive{i}")), free)
    }).collect();
    let cur_i = r.n(roots.len() as u64 + 1) as usize; // == len: the folder is on no listed drive
    let current = if cur_i < roots.len() { roots[cur_i].0.join("Users/Ali/AppData/SuperApp/models") } else { base.join("elsewhere/models") };
    let has = r.n(3) == 0;
    let p = places(&current, need, &roots, has);
    if p.drives.len() != roots.len() { bad.push("drives lost".into()); }
    if p.drives.iter().filter(|d| d.current).count() != usize::from(cur_i < roots.len()) { bad.push("current drive wrong".into()); }
    for (d, (root, free)) in p.drives.iter().zip(&roots) {
        if d.room != free.is_some_and(|f| f >= need) { bad.push(format!("room wrong on {}", root.display())); }
    }
    let others = p.drives.iter().any(|d| !d.current && d.room);
    if p.can_change != (!has && others) { bad.push(format!("can_change {} has={has} others={others}", p.can_change)); }
    // Ali picks: a listed drive, or a made-up one ("../", another folder)
    let data = base.join(format!("data{seed}"));
    let pick = match r.n(6) { 0 => base.join("..").display().to_string(), 1 => "Z:\\".into(), _ => roots[r.n(roots.len() as u64) as usize].0.display().to_string() };
    let got = choose(&data, &pick, need, &roots, has);
    let listed = roots.iter().find(|(x, _)| x.display().to_string() == pick);
    let should = !has && listed.is_some_and(|(_, f)| f.is_some_and(|f| f >= need));
    match (&got, should) {
        (Ok(dir), true) => {
            let want = dir_on(&listed.unwrap().0);
            if dir != &want { bad.push("wrong folder".into()); }
            if load(&data).as_ref() != Some(&want) { bad.push("saved choice not read back".into()); }
            if !dir.starts_with(&listed.unwrap().0) { bad.push("folder outside the drive".into()); }
        }
        (Err(_), false) => { if data.join(FILE).exists() { bad.push("a refusal wrote the file".into()); } }
        (g, s) => bad.push(format!("choose {g:?} but should be ok={s} (has={has})")),
    }
    let _ = std::fs::remove_dir_all(&data);
    bad
}

fn run(from: u64, n: u64) -> (u64, Vec<(u64, Vec<String>)>) {
    let base = tmp(&from.to_string());
    let mut wrong = 0; let mut ex = vec![];
    for s in from..from + n { let b = one(s, &base); if !b.is_empty() { wrong += 1; if ex.len() < 3 { ex.push((s, b)); } } }
    let _ = std::fs::remove_dir_all(&base);
    (wrong, ex)
}

#[test]
fn ten_thousand_and_held_out() {
    for (a, n) in [(1, 10_000), (8_080_001, 10_000)] {
        let (w, ex) = run(a, n);
        assert_eq!(w, 0, "{ex:?}");
    }
}

#[test]
fn a_hand_edited_file_is_not_trusted() {
    let d = tmp("hand");
    for bad in [r#"{"dir":"relative/models"}"#, r#"{"dir":"/etc"}"#, "not json", r#"{"dir":"/x/SuperApp/models/../../etc"}"#] {
        std::fs::write(d.as_path().join(FILE), bad).unwrap();
        let got = load(d.as_path());
        assert!(got.is_none() || got.as_ref().is_some_and(|p| p.ends_with("SuperApp/models") && !p.to_string_lossy().contains("..")), "{bad} -> {got:?}");
    }
}
