//! "Share › Super App" inbox (helper Task 26): generated inboxes as the Android share activity leaves them, then
//! Ali's "Add" with a random choice of items, against this test's own simple model.
//! Each inbox: 1–8 items (sometimes 61 photos) with names from WhatsApp / Gallery / Files and hostile ones
//! ("../../x", "C:\Users\…", "CON.pdf", right-to-left tricks, 300 characters, empty), types (image/*, PDF, none,
//! octet-stream, text), sizes 0, 1, small, exactly 22 MB, 22 MB + 1 (sparse files), and defects: a missing .bin,
//! a broken .json, a "too_big" note, a .part left behind, a "more than 60" note. Ids sent by the screen are
//! sometimes bad ("../x", duplicates, unknown). Checked: what `list` shows; that `take` adds exactly the chosen
//! items to the SAME waiting list as mobile_photos / mobile_file (photos one batch with the site + choice), with
//! the core's clean names and the exact bytes; that a refusal adds nothing and removes nothing; that nothing outside
//! the inbox is ever touched.
//!   cargo test --test share_in                        (2,500 inboxes)
//!   cargo test --test share_in -- --ignored --nocapture   (10,000 + held-out)

use std::collections::HashSet;
use std::path::Path;
use superapp_mobile_lib::share_in::{self, Shared};
use superapp_phonelink::phone_side::{PhoneCore, CHOICES, MAX_FILE, MAX_PHOTOS};

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, k: u64) -> u64 { self.n() % k.max(1) }
    fn pct(&mut self, p: u64) -> bool { self.below(100) < p }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.below(v.len() as u64) as usize] }
}

const NAMES: &[&str] = &[
    "IMG-20261208-WA0007.jpg", "صورة الموقع.jpg", "Crane plate.HEIC", "Screenshot_2026-12-09.png", "عرض سعر Delta Steel.pdf",
    "Load chart LTM 1100.pdf", "../../shared_prefs/key.xml", "C:\\Users\\Ali\\Desktop\\quote.pdf", "CON.pdf", "", "   ", "..",
    "تقرير\u{202e}fdp.exe", "🏗️ site.png", "a:b*c?.pdf", "report.pdf.", "\u{0007}bell.jpg", "no extension",
];
const MIMES: &[&str] = &["image/jpeg", "image/png", "image/heic", "application/pdf", "", "application/octet-stream", "text/plain"];

/// The core's name rule (phone_side.rs `safe_file`), written again here.
fn clean(name: &str, or: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("");
    let n: String = base.chars().filter(|c| !c.is_control() && !"\\/:*?\"<>|".contains(*c)).collect();
    let n = n.trim().trim_matches('.').to_string();
    if n.is_empty() { or.into() } else { n.chars().take(120).collect() }
}

fn kind(mime: &str, name: &str) -> &'static str {
    let ext = name.trim().rsplit_once('.').map(|(a, e)| if a.is_empty() { "" } else { e }).unwrap_or("").to_ascii_lowercase();
    let ext = if name.trim().contains('.') { ext } else { String::new() };
    if mime.starts_with("image/") || (mime.is_empty() && ["jpg", "jpeg", "png", "heic", "heif", "webp", "gif"].contains(&ext.as_str())) { "photo" }
    else if mime == "application/pdf" || ((mime.is_empty() || mime == "application/octet-stream") && ext == "pdf") { "pdf" }
    else { "file" }
}

#[derive(Clone)]
struct Item { id: String, name: String, mime: String, bytes: u64, bin: bool, json_ok: bool, too_big: bool }

impl Item {
    fn problem(&self) -> Option<&'static str> {
        if !self.json_ok { return Some("unreadable"); }
        if self.too_big || self.bytes > MAX_FILE as u64 { return Some("too_big"); }
        if !self.bin { return Some("missing"); }
        if self.bytes == 0 { return Some("empty"); }
        None
    }
    fn kind(&self) -> &'static str { if self.json_ok { kind(&self.mime, &self.name) } else { "file" } }
}

fn content(id: &str, n: u64) -> Vec<u8> {
    // small files: their own bytes (so a mix-up is seen); big ones are sparse (zeros)
    if n > 4096 { return vec![]; }
    (0..n).map(|i| (i as u8).wrapping_mul(31).wrapping_add(id.len() as u8)).collect()
}

fn write(dir: &Path, it: &Item) {
    if it.bin {
        let p = dir.join(format!("{}.bin", it.id));
        if it.bytes > 4096 {
            std::fs::File::create(&p).unwrap().set_len(it.bytes).unwrap();
        } else {
            std::fs::write(&p, content(&it.id, it.bytes)).unwrap();
        }
    }
    let j = if it.json_ok {
        serde_json::json!({ "name": it.name, "mime": it.mime, "bytes": it.bytes, "too_big": it.too_big }).to_string()
    } else { "{\"name\": \"broken".to_string() };
    std::fs::write(dir.join(format!("{}.json", it.id)), j).unwrap();
}

/// -> (wrong, shape)
fn one(r: &mut R, case: usize, hard: bool) -> (Vec<String>, String) {
    let tmp = tempfile::tempdir().unwrap();
    let inbox = tmp.path().join("shared_in");
    let app = tmp.path().join("app");
    std::fs::create_dir_all(&inbox).unwrap();
    let guard = tmp.path().join("guard.txt"); // something outside the inbox that must never change
    std::fs::write(&guard, "keep").unwrap();
    let mut core = PhoneCore::open(&app);
    let stamp = 1_733_750_000_000u64 + case as u64;
    let many = r.pct(2);
    let n = if many { MAX_PHOTOS as usize + 1 } else { 1 + r.below(8) as usize };
    let mut items = vec![];
    for k in 0..n {
        let name = if many { format!("IMG_{k}.jpg") } else { r.pick(NAMES).to_string() };
        let mime = if many { "image/jpeg".into() } else { r.pick(MIMES).to_string() };
        let bytes = if r.pct(if hard { 6 } else { 1 }) { if r.pct(50) { MAX_FILE as u64 } else { MAX_FILE as u64 + 1 } }
            else if hard && r.pct(5) { r.below(2) } else { 1 + r.below(3000) };
        let it = Item { id: format!("{stamp}-{k}"), name: if hard && r.pct(5) { "x".repeat(300) } else { name }, mime, bytes,
            bin: !(hard && r.pct(5)), json_ok: !(hard && r.pct(4)), too_big: hard && r.pct(3) };
        write(&inbox, &it);
        items.push(it);
    }
    if hard && r.pct(10) { std::fs::write(inbox.join(format!("{stamp}-9.part")), b"half").unwrap(); }
    let more = if hard && r.pct(5) { let m = 1 + r.below(20); std::fs::write(inbox.join(format!("{stamp}-more.json")), format!("{{\"skipped\":{m}}}")).unwrap(); m } else { 0 };
    let mut bad = vec![];

    // 1. the list
    let (got, skipped) = share_in::list(&inbox);
    if skipped != more { bad.push(format!("#{case} skipped {skipped} != {more}")); }
    let want: Vec<(String, &str, Option<&str>)> = items.iter().map(|i| (i.id.clone(), i.kind(), i.problem())).collect();
    let have: Vec<(String, &str, Option<&str>)> = got.iter().map(|s: &Shared| (s.id.clone(), s.kind, s.problem)).collect();
    if want != have { bad.push(format!("#{case} list {have:?} != {want:?}")); }

    // 2. Ali's "Add" with some of them (or a bad choice of ids)
    let mut ids: Vec<String> = items.iter().filter(|_| r.pct(70)).map(|i| i.id.clone()).collect();
    let trick = hard && r.pct(15);
    if trick {
        match r.below(4) {
            0 => ids.push("../guard".into()),
            1 => ids.push(format!("{stamp}-0/../../guard")),
            2 => if let Some(f) = ids.first().cloned() { ids.push(f) } else { ids.push("x".into()) },
            _ => ids.push(format!("{stamp}-77")),
        }
    }
    let site = *r.pick(&["Port Said", "موقع العين السخنة", "", "   ", "Site 3"]);
    let choice = if r.pct(90) { *r.pick(&CHOICES) } else { "fly" };
    // the model
    let model: Result<(), &str> = (|| {
        if ids.is_empty() { return Err("empty"); }
        let mut seen = HashSet::new();
        for i in &ids {
            let ok = i.split_once('-').is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && a.len() <= 20 && b.len() <= 3 && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()));
            if !ok || !seen.insert(i) { return Err("bad_id"); }
        }
        for i in &ids {
            let it = items.iter().find(|x| &x.id == i).ok_or("not_found")?;
            if let Some(p) = it.problem() { return Err(p); }
        }
        let photos = ids.iter().filter(|i| items.iter().find(|x| &x.id == *i).unwrap().kind() == "photo").count();
        if photos > MAX_PHOTOS as usize { return Err("too_many"); }
        if photos > 0 && site.trim().is_empty() { return Err("no_site"); }
        if photos > 0 && !CHOICES.contains(&choice) { return Err("bad_choice"); }
        Ok(())
    })();
    let before_outs = core.mine.outs.len();
    let before_q = core.queue.items.len();
    let res = share_in::take(&inbox, &mut core, &ids, site, choice, 1_700_000_000_000 + case as u64);
    let shape;
    match (&res, model) {
        (Ok(new), Ok(())) => {
            let chosen: Vec<&Item> = ids.iter().map(|i| items.iter().find(|x| &x.id == i).unwrap()).collect();
            let photos: Vec<&&Item> = chosen.iter().filter(|i| i.kind() == "photo").collect();
            let files: Vec<&&Item> = chosen.iter().filter(|i| i.kind() != "photo").collect();
            let added = &core.mine.outs[before_outs..];
            if new.len() != chosen.len() || added.len() != chosen.len() || core.queue.items.len() != before_q + chosen.len() {
                bad.push(format!("#{case} added {} of {}", added.len(), chosen.len()));
            } else {
                for (o, it) in added.iter().zip(photos.iter().map(|x| **x).chain(files.iter().map(|x| **x))) {
                    let (k, or) = if it.kind() == "photo" { ("photo", "Photo.jpg") } else { ("file", "File") };
                    if o.kind != k || o.name != clean(&it.name, or) { bad.push(format!("#{case} {} {:?} != {k} {:?}", o.kind, o.name, clean(&it.name, or))); }
                    if k == "photo" && (o.site != pairing_clean(site) || o.choice != choice || o.n as usize != photos.len()) { bad.push(format!("#{case} photo batch {o:?}")); }
                    let on_disk = std::fs::metadata(&o.file).map(|m| m.len()).unwrap_or(u64::MAX);
                    if on_disk != it.bytes { bad.push(format!("#{case} bytes {on_disk} != {}", it.bytes)); }
                    if it.bytes <= 4096 && std::fs::read(&o.file).ok() != Some(content(&it.id, it.bytes)) { bad.push(format!("#{case} content mixed up")); }
                    if !Path::new(&o.file).starts_with(&app) { bad.push(format!("#{case} written outside the app folder")); }
                }
            }
            let left: HashSet<String> = share_in::list(&inbox).0.into_iter().map(|s| s.id).collect();
            for it in &items {
                if ids.contains(&it.id) == left.contains(&it.id) { bad.push(format!("#{case} inbox keeps/loses {} wrongly", it.id)); }
            }
            shape = format!("ok/{}p{}f/{hard}", photos.len().min(3), files.len().min(3));
        }
        (Err(e), Err(m)) => {
            if *e != m { bad.push(format!("#{case} refused {e}, model {m}")); }
            if core.mine.outs.len() != before_outs || core.queue.items.len() != before_q { bad.push(format!("#{case} a refusal added something")); }
            if share_in::list(&inbox).0.len() != items.len() { bad.push(format!("#{case} a refusal removed something")); }
            shape = format!("refused/{e}/{hard}");
        }
        (g, m) => { bad.push(format!("#{case} got {g:?}, model {m:?} (ids {ids:?}, site {site:?}, choice {choice})")); shape = "mismatch".into(); }
    }
    if std::fs::read_to_string(&guard).ok().as_deref() != Some("keep") { bad.push(format!("#{case} touched a file outside the inbox")); }
    (bad, shape)
}

fn pairing_clean(s: &str) -> String { superapp_phonelink::pairing::clean_text(s) }

fn run(seed: u64, n: usize, hard: bool) -> (Vec<String>, HashSet<String>) {
    let mut r = R(seed | 1);
    let (mut bad, mut shapes) = (vec![], HashSet::new());
    for i in 0..n {
        let (b, s) = one(&mut r, i, hard);
        bad.extend(b);
        shapes.insert(s);
    }
    (bad, shapes)
}

#[test]
fn sample_2500() {
    let (b1, s1) = run(7, 1_250, false);
    let (b2, s2) = run(8, 1_250, true);
    println!("share_in sample: 2,500 inboxes, {} wrong, {} shapes", b1.len() + b2.len(), s1.len() + s2.len());
    assert!(b1.is_empty() && b2.is_empty(), "{:?} {:?}", b1.first(), b2.first());
}

#[test]
fn ids_never_reach_outside() {
    for bad in ["", "-", "1-", "-1", "../1-1", "1-1/..", "1-1\\x", "1-1234", "a-1", "123456789012345678901-1", "1-1.bin"] {
        assert!(!share_in::valid_id(bad), "{bad}");
    }
    assert!(share_in::valid_id("1733750400000-59"));
}

#[test]
#[ignore = "full run: cargo test --test share_in -- --ignored --nocapture"]
fn full_10k_and_held_out() {
    for (name, seed, hard) in [("10k normal", 11, false), ("10k HARD", 12, true), ("held-out HARD", 0xA11_2026, true)] {
        let (b, s) = run(seed, 10_000, hard);
        println!("{name}: 10,000 inboxes, {} wrong, {} shapes", b.len(), s.len());
        for x in b.iter().take(8) { println!("  {x}"); }
        assert!(b.is_empty(), "{name}");
    }
}
