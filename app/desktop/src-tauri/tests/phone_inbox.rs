//! Photos and files from the phone, the laptop side (Ali's PF1–PF9, OK 2026-12-08).
//! Examples first, then a generator: PI_N random days (default 2,500; PI_N=10000 for the full run, PI_SEED for a
//! held-out set). Each day sends 1–3 batches of photos (1–6 each, any of the 4 choices) and 0–3 files, through
//! `PhoneChat::request` exactly as the phone sends them: smaller copies first or not, originals later, replies
//! lost (the same request again), a copy arriving after its original, broken pictures, messy site and file names
//! (Arabic, emoji, direction marks, path tricks, Windows device names). Rules checked:
//! - every photo is saved once, as "NN name" in Documents/Super App/Phone/<date> <site>/, and holds the original
//!   once it came (else the smaller copy); nothing is written outside Phone/;
//! - the answer is {"got": small|full} for what was sent; the same request again gets the same answer;
//! - the choice is done exactly when the last photo arrives; the PDF is made again only once, when the last
//!   original replaces a copy; Library adds it to "Sites" and takes the old copy out; Ask says no picture model;
//! - files are kept byte for byte under Phone/Files and never replace one another;
//! - "Arrived from the phone" lists each batch and file once, with how many photos are there.
//! B4 (files back with an answer) is checked in `files_go_back_with_the_answer`.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use base64::Engine;
use serde_json::{json, Value};
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::chats::{ChatStore, SavedTurn};
use superapp_desktop_lib::phone_app::{PhoneChat, PhoneExtras};
use superapp_desktop_lib::transcriber_desk::Item;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn p(&mut self, pct: u64) -> bool { self.u(100) < pct }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.u(v.len() as u64) as usize] }
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_phoneinbox_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The report printer and the library are stand-ins that remember what they were asked; the real printer is
/// tried in `a_real_report` and in photo_report.py's own tests.
#[derive(Default)]
struct Ex {
    docs: PathBuf,
    reports: Mutex<Vec<Value>>,
    libs: Mutex<Vec<(String, PathBuf, Option<i64>, i64)>>,
    fail_report: bool,
    picture: bool,
    real: Option<(PathBuf, PathBuf)>,
}

impl PhoneExtras for Ex {
    fn add_voice(&self, _: &Path) -> Result<String, String> { Err("not_here".into()) }
    fn voice(&self, _: &str) -> Option<Item> { None }
    fn voices(&self) -> Vec<Item> { vec![] }
    fn library_names(&self) -> Vec<String> { vec![] }
    fn library(&self, _: &str) -> Option<Result<Vec<superapp_phonelink::offline::Passage>, String>> { None }
    fn docs(&self) -> Option<PathBuf> { Some(self.docs.clone()) }
    fn photo_report(&self, spec: &Value) -> Result<Value, String> {
        self.reports.lock().unwrap().push(spec.clone());
        if let Some((python, browser)) = &self.real {
            let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sidecar/files/photo_report.py");
            let mut c = std::process::Command::new(python);
            c.arg("-X").arg("utf8").arg(script).arg(format!("--browser={}", browser.display()));
            return superapp_desktop_lib::file_tool::run_json(c, &spec.to_string(), std::time::Duration::from_secs(300));
        }
        if self.fail_report { return Ok(json!({ "ok": false, "refused": "pdf_engine" })); }
        // a stand-in PDF: the photos' bytes, so the test can see which ones went in
        let mut pdf = b"%PDF-stand-in\n".to_vec();
        for p in spec["photos"].as_array().unwrap() { pdf.extend(std::fs::read(p["path"].as_str().unwrap()).map_err(|e| e.to_string())?); }
        std::fs::write(spec["out"].as_str().unwrap(), pdf).map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true, "path": spec["out"], "pages": spec["photos"].as_array().unwrap().len() + 1 }))
    }
    fn to_library(&self, lib: &str, pdf: &Path, old: Option<i64>) -> Result<i64, String> {
        let mut l = self.libs.lock().unwrap();
        let book = l.len() as i64 + 1;
        l.push((lib.into(), pdf.into(), old, book));
        Ok(book)
    }
    fn picture_model(&self) -> bool { self.picture }
}

fn setup(d: &Path, ex: Ex) -> (PhoneChat, Arc<Ex>) {
    let chats = d.join("chats");
    let ex = Arc::new(Ex { docs: d.join("Documents").join("Super App"), ..ex });
    let p = PhoneChat::new(Arc::new(move || ChatDesk::with_store(ChatStore::new(chats.clone()))), None)
        .with_extras(ex.clone(), d.join("phone").join("voice"));
    (p, ex)
}

fn no_answer(_: &ChatDesk, _: &str, _: &mut dyn FnMut(ChatEvent)) {}
fn req(p: &PhoneChat, body: &Value) -> Value {
    let mut out = vec![];
    p.request(body, &no_answer, &mut |v| out.push(v));
    assert_eq!(out.len(), 1, "one answer");
    out.pop().unwrap()
}
fn b64(b: &[u8]) -> String { base64::engine::general_purpose::STANDARD.encode(b) }

fn jpeg(tag: &str) -> Vec<u8> { let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0]; v.extend(tag.as_bytes()); v }
fn png(tag: &str) -> Vec<u8> { let mut v = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]; v.extend(tag.as_bytes()); v }

fn photo(id: &str, name: &str, data: &[u8], small: bool, batch: &str, site: &str, choice: &str, n: u32, i: u32) -> Value {
    json!({ "t": "photo", "id": id, "name": name, "data": b64(data), "small": small, "batch": batch, "site": site,
        "choice": choice, "n": n, "i": i, "made_ms": 1_796_000_000_000u64 })
}

fn files_in(d: &Path) -> Vec<PathBuf> {
    let mut v = vec![];
    let Ok(rd) = std::fs::read_dir(d) else { return v };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() { v.extend(files_in(&p)); } else { v.push(p); }
    }
    v.sort();
    v
}

#[test]
fn examples() {
    let d = tmp("examples");
    let (p, ex) = setup(&d, Ex::default());
    // a report batch of 2, the smaller copies first (away), then the originals (home Wi-Fi)
    let r = req(&p, &photo("a", "IMG_1.jpg", &jpeg("small-1"), true, "b1", "Ain Sokhna  port", "report", 2, 1));
    assert_eq!(r, json!({ "got": "small", "note": "" }));
    assert_eq!(req(&p, &photo("a", "IMG_1.jpg", &jpeg("small-1"), true, "b1", "Ain Sokhna  port", "report", 2, 1)), r, "the same again: the same answer");
    let r = req(&p, &photo("b", "IMG_2.jpg", &jpeg("small-2"), true, "b1", "Ain Sokhna  port", "report", 2, 2));
    assert_eq!(r["got"], "small");
    let note = r["note"].as_str().unwrap().to_string();
    assert!(note.starts_with("report:") && note.ends_with("Ain Sokhna port report.pdf"), "{note}");
    assert_eq!(ex.reports.lock().unwrap().len(), 1, "made once, when the last photo came");
    req(&p, &photo("a", "IMG_1.jpg", &jpeg("FULL-1"), false, "b1", "Ain Sokhna  port", "report", 2, 1));
    assert_eq!(ex.reports.lock().unwrap().len(), 1, "one original is still a copy: not made again yet");
    let r = req(&p, &photo("b", "IMG_2.jpg", &jpeg("FULL-2"), false, "b1", "Ain Sokhna  port", "report", 2, 2));
    assert_eq!(r["got"], "full");
    assert_eq!(ex.reports.lock().unwrap().len(), 2, "made again once, from the originals");
    let folder = d.join("Documents/Super App/Phone").join(format!("{} Ain Sokhna port", superapp_desktop_lib::activity_store::local(1_796_000_000_000).0));
    assert_eq!(std::fs::read(folder.join("01 IMG_1.jpg")).unwrap(), jpeg("FULL-1"));
    assert_eq!(std::fs::read(folder.join("02 IMG_2.jpg")).unwrap(), jpeg("FULL-2"));
    let pdf = std::fs::read(folder.join(note.trim_start_matches("report:"))).unwrap();
    assert!(pdf.ends_with(&[jpeg("FULL-1"), jpeg("FULL-2")].concat()), "the report shows the originals");
    // a copy that comes after its original changes nothing
    assert_eq!(req(&p, &photo("b", "IMG_2.jpg", &jpeg("late"), true, "b1", "Ain Sokhna  port", "report", 2, 2))["got"], "small");
    assert_eq!(std::fs::read(folder.join("02 IMG_2.jpg")).unwrap(), jpeg("FULL-2"));

    // library: the same PDF into "Sites", the old copy out when made again
    req(&p, &photo("c", "x.png", &png("s"), true, "b2", "Zamalek", "library", 1, 1));
    let r = req(&p, &photo("c", "x.png", &png("F"), false, "b2", "Zamalek", "library", 1, 1));
    assert_eq!(r["note"], "library:Sites");
    let libs = ex.libs.lock().unwrap().clone();
    assert_eq!(libs.iter().map(|l| (l.0.as_str(), l.2)).collect::<Vec<_>>(), vec![("Sites", None), ("Sites", Some(1))]);

    // ask with no picture model; save; refusals
    assert_eq!(req(&p, &photo("e", "q.jpg", &jpeg("q"), false, "b3", "Giza", "ask", 1, 1))["note"], "no_picture_model");
    assert!(req(&p, &photo("f", "q.jpg", &jpeg("q"), false, "b4", "Giza", "save", 1, 1))["note"].as_str().unwrap().starts_with("saved:"));
    assert_eq!(req(&p, &photo("g", "q.heic", b"....ftypheic", false, "b5", "Giza", "save", 1, 1)), json!({ "error": "not_image" }));
    assert_eq!(req(&p, &photo("h", "q.jpg", b"", false, "b5", "Giza", "save", 1, 1)), json!({ "error": "empty" }));
    assert_eq!(req(&p, &photo("i", "q.jpg", &jpeg("q"), false, "b6", "Giza", "draw", 1, 1)), json!({ "error": "bad" }));
    assert_eq!(req(&p, &photo("j", "q.jpg", &jpeg("q"), false, "b6", "Giza", "save", 2, 3)), json!({ "error": "bad" }));
    assert_eq!(req(&p, &photo("k", "q.jpg", &jpeg("q"), false, "b6", "  ", "save", 1, 1)), json!({ "error": "bad" }));
    assert_eq!(req(&p, &photo("l", "q.jpg", &jpeg("q"), false, "b6", "Giza", "save", 61, 1)), json!({ "error": "bad" }));
    assert_eq!(req(&p, &json!({ "t": "photo", "id": "m", "data": "@@not base64@@" })), json!({ "error": "bad" }));
    let big = "A".repeat((superapp_desktop_lib::phone_inbox::MAX_FILE / 3 + 2) * 4);
    assert_eq!(req(&p, &json!({ "t": "file", "id": "big", "name": "x.bin", "data": big })), json!({ "error": "too_big" }));
    // a refused id may be sent again (fixed) later
    assert_eq!(req(&p, &photo("h", "q.jpg", &jpeg("ok now"), false, "b7", "Giza", "save", 1, 1))["got"], "full");

    // files: kept, never replacing one another; a device name is made safe
    let a = req(&p, &json!({ "t": "file", "id": "f1", "name": "Quote 12.pdf", "data": b64(b"%PDF one") }));
    let b = req(&p, &json!({ "t": "file", "id": "f2", "name": "../../Quote 12.pdf", "data": b64(b"%PDF two") }));
    let c = req(&p, &json!({ "t": "file", "id": "f3", "name": "CON.txt", "data": b64(b"hi") }));
    assert_eq!((a["note"].as_str(), b["note"].as_str(), c["note"].as_str()), (Some("saved:Quote 12.pdf"), Some("saved:Quote 12 (2).pdf"), Some("saved:_CON.txt")));
    let fd = d.join("Documents/Super App/Phone/Files");
    assert_eq!(std::fs::read(fd.join("Quote 12.pdf")).unwrap(), b"%PDF one");
    assert_eq!(std::fs::read(fd.join("Quote 12 (2).pdf")).unwrap(), b"%PDF two");
    assert_eq!(req(&p, &json!({ "t": "file", "id": "f1", "name": "Quote 12.pdf", "data": b64(b"%PDF one") })), a, "sent twice: kept once");
    assert_eq!(files_in(&fd).len(), 3);
    for f in files_in(&d) { assert!(f.starts_with(d.join("Documents/Super App/Phone")) || f.starts_with(d.join("phone")), "{f:?}"); }

    // Arrived from the phone
    let arr = p.arrived(50);
    assert_eq!(arr.iter().filter(|a| a.kind == "photos").count(), 5, "b1 b2 b3 b4 b7 (b5 and b6 were refused)");
    assert_eq!(arr.iter().filter(|a| a.kind == "file").count(), 3);
    let b1 = arr.iter().find(|a| a.id == "b1").unwrap();
    assert_eq!((b1.count, b1.n, b1.state.as_str()), (2, 2, "done"));
    assert!(b1.path.ends_with(".pdf"));
}

/// HARD names: what a phone and a person really give.
fn site(r: &mut R) -> String {
    let base = r.pick(&["Ain Sokhna port", "ميناء العين السخنة", "Zamalek tower 3", "موقع  ٦ أكتوبر", "New Capital – R7", "كوبري   روض الفرج",
        "Giza/plant", "Site: 12", "CON", "Alex 🏗️ yard", "\u{200F}مصنع العاشر\u{200F}", "   Maadi   ", "Nasr City.", "x".repeat(130).leak()]).to_string();
    match r.u(4) { 0 => base.to_uppercase(), 1 => format!(" {base}\n"), _ => base }
}
fn name(r: &mut R) -> String {
    r.pick(&["IMG_20261208_101530.jpg", "photo.jpg", "صورة الونش.jpg", "../../Windows/win.ini", "a:b*c?.png", "IMG 1.JPG",
        "NUL.jpg", "", "😀.webp", "COM1", "camera\u{202E}gpj.exe", "  .jpg", "very long name ".repeat(12).leak()]).to_string()
}
fn picture(r: &mut R, tag: &str) -> Vec<u8> {
    let mut v = match r.u(4) { 0 => jpeg(""), 1 => png(""), 2 => b"RIFF\0\0\0\0WEBPVP8 ".to_vec(), _ => b"GIF89a".to_vec() };
    v.extend(tag.as_bytes());
    v
}

#[derive(Clone, Default)]
struct Ph { full: Option<Vec<u8>>, small: Option<Vec<u8>> }

fn one(seed: u64, shapes: &mut std::collections::HashSet<String>) -> Result<(), String> {
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..3 { r.n(); }
    let d = tmp(&format!("g{seed}"));
    let fail_report = r.p(8);
    let picture_model = r.p(20);
    let (p, ex) = setup(&d, Ex { fail_report, picture: picture_model, ..Default::default() });
    let mut shape = format!("{}{}", fail_report as u8, picture_model as u8);

    // the plan: batches of photos, each photo as (copy?, original), and files
    struct B { id: String, site: String, choice: String, n: u32, names: Vec<String>, broken: Vec<bool> }
    let mut batches = vec![];
    let mut events: Vec<(usize, u32, bool, Vec<u8>)> = vec![]; // (batch, i, small, bytes)
    for b in 0..1 + r.u(3) as usize {
        let n = 1 + r.u(6) as u32;
        let choice = r.pick(&["ask", "report", "library", "save"]).to_string();
        let mut bb = B { id: format!("batch{b}"), site: site(&mut r), choice: choice.clone(), n, names: vec![], broken: vec![] };
        shape.push_str(&format!("|{n}{}", &choice[..1]));
        for i in 1..=n {
            bb.names.push(name(&mut r));
            let broken = r.p(3);
            bb.broken.push(broken);
            let bytes = |r: &mut R, t: &str| if broken { format!("not a picture {t}").into_bytes() } else { picture(r, &format!("{seed}-{b}-{i}-{t}")) };
            let order = r.u(10);
            match order {
                0..=5 => { events.push((b, i, true, bytes(&mut r, "s"))); if r.p(85) { events.push((b, i, false, bytes(&mut r, "F"))); } }
                6 => { events.push((b, i, false, bytes(&mut r, "F"))); events.push((b, i, true, bytes(&mut r, "s"))); }
                _ => events.push((b, i, false, bytes(&mut r, "F"))),
            }
            shape.push(char::from(b'a' + order as u8));
        }
        batches.push(bb);
    }
    // the waiting list sends copies first but in any order between batches; an original never before its own copy
    // unless planned so (order 6)
    for k in (1..events.len()).rev() {
        let j = r.u(k as u64 + 1) as usize;
        let (a, b) = (&events[k], &events[j]);
        let same = a.0 == b.0 && a.1 == b.1;
        if !same { events.swap(k, j); }
    }
    let mut want: Vec<Vec<Ph>> = batches.iter().map(|b| vec![Ph::default(); b.n as usize]).collect();
    let mut answers: std::collections::HashMap<String, Value> = Default::default();
    let mut made: Vec<usize> = vec![0; batches.len()];
    let mut made_full = vec![false; batches.len()];
    let mut snap: Vec<Vec<u8>> = vec![vec![]; batches.len()]; // the photos the last PDF was made from
    for (k, (b, i, small, bytes)) in events.iter().enumerate() {
        let bb = &batches[*b];
        let id = format!("p{b}-{i}");
        let body = photo(&id, &bb.names[*i as usize - 1], bytes, *small, &bb.id, &bb.site, &bb.choice, bb.n, *i);
        let key = format!("{id}:{small}");
        let ans = req(&p, &body);
        let broken = bb.broken[*i as usize - 1];
        if broken {
            if ans != json!({ "error": "not_image" }) { return Err(format!("event {k}: broken picture answered {ans}")); }
            continue;
        }
        if ans["got"] != if *small { "small" } else { "full" } { return Err(format!("event {k}: {ans}")); }
        let ph = &mut want[*b][*i as usize - 1];
        if *small { if ph.full.is_none() && ph.small.is_none() { ph.small = Some(bytes.clone()); } } else { ph.full = Some(bytes.clone()); }
        // the choice: once when all are there, again once when the last original replaces a copy
        let all_here = want[*b].iter().all(|x| x.full.is_some() || x.small.is_some());
        let all_full = want[*b].iter().all(|x| x.full.is_some());
        let pdf = matches!(bb.choice.as_str(), "report" | "library");
        if all_here && (made[*b] == 0 || (pdf && all_full && !made_full[*b])) {
            made[*b] += 1;
            made_full[*b] = all_full;
            snap[*b] = want[*b].iter().flat_map(|w| w.full.clone().or(w.small.clone()).unwrap()).collect();
        }
        // a lost reply: the same request again gets the same answer
        if r.p(15) {
            let again = req(&p, &body);
            if again != ans { return Err(format!("event {k}: sent again → {again}, first {ans}")); }
            shape.push('r');
        }
        answers.insert(key, ans);
    }
    // files
    let mut files: Vec<Vec<u8>> = vec![];
    for f in 0..r.u(4) {
        let data = if r.p(5) { vec![] } else { format!("file {seed} {f}").into_bytes() };
        let nm = r.pick(&["Quote 12.pdf", "Quote 12.pdf", "عرض سعر.docx", "../x.txt", "PRN", "notes"]).to_string();
        let a = req(&p, &json!({ "t": "file", "id": format!("f{f}"), "name": nm, "data": b64(&data) }));
        if data.is_empty() { if a != json!({ "error": "empty" }) { return Err(format!("empty file → {a}")); } continue; }
        if a["got"] != "full" || !a["note"].as_str().unwrap_or("").starts_with("saved:") { return Err(format!("file → {a}")); }
        files.push(data);
        shape.push('f');
    }

    // what is on the disk
    let phone = d.join("Documents/Super App/Phone");
    for f in files_in(&d.join("Documents")) {
        if !f.starts_with(&phone) { return Err(format!("written outside Phone/: {f:?}")); }
        if f.extension().is_some_and(|e| e == "part") { return Err(format!("half-written file left: {f:?}")); }
    }
    let kept = files_in(&phone.join("Files"));
    let mut got: Vec<Vec<u8>> = kept.iter().map(|f| std::fs::read(f).unwrap()).collect();
    let mut exp = files.clone();
    got.sort(); exp.sort();
    if got != exp { return Err(format!("files: {} kept, {} sent", got.len(), exp.len())); }

    let reports = ex.reports.lock().unwrap().clone();
    let libs = ex.libs.lock().unwrap().clone();
    let arrived = p.arrived(1000);
    let mut folders = std::collections::HashSet::new();
    for (b, bb) in batches.iter().enumerate() {
        let here: Vec<&Ph> = want[b].iter().filter(|x| x.full.is_some() || x.small.is_some()).collect();
        let row = arrived.iter().find(|a| a.id == bb.id && a.kind == "photos");
        if here.is_empty() { if row.is_some() { return Err("a batch with no photo is listed".into()); } continue; }
        let row = row.ok_or("batch not listed")?;
        if row.count as usize != here.len() || row.n != bb.n { return Err(format!("listed {} of {}", row.count, row.n)); }
        let mine: Vec<&Value> = reports.iter().filter(|s| s["photos"][0]["path"].as_str().is_some_and(|x| want_folder(x, &row.path))).collect();
        // the folder: in Phone/, named "<date> <site>", one per batch
        // the row opens the report, or else the first photo: both sit in the batch's folder
        let folder = Path::new(&row.path).parent().unwrap().to_path_buf();
        if folder.parent() != Some(phone.as_path()) { return Err(format!("folder {folder:?}")); }
        let fname = folder.file_name().unwrap().to_string_lossy().to_string();
        if !fname.starts_with(&superapp_desktop_lib::activity_store::local(1_796_000_000_000).0) || fname.chars().any(|c| "\\/:*?\"<>|\u{200F}\u{202E}".contains(c)) || fname.ends_with(['.', ' ']) {
            return Err(format!("folder name {fname:?}"));
        }
        // nothing Ali typed is lost: the site's letters and digits are all in the folder name (up to its length cap)
        let alnum = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).collect::<String>();
        let plain = match fname.rfind(" (") { Some(k) if fname.ends_with(')') && fname[k + 2..fname.len() - 1].parse::<u32>().is_ok() => &fname[..k], _ => fname.as_str() };
        let (a, e) = (alnum(plain), alnum(&format!("{} {}", superapp_desktop_lib::activity_store::local(1_796_000_000_000).0, superapp_phonelink::pairing::clean_text(&bb.site))));
        if !e.starts_with(&a) || a.chars().count() < e.chars().count().min(40) { return Err(format!("folder name {fname:?} lost part of {:?}", bb.site)); }
        if !folders.insert(folder.clone()) { return Err("two batches in one folder".into()); }
        // each photo: "NN name", holding the original once it came
        let mut photos: Vec<PathBuf> = files_in(&folder).into_iter().filter(|f| !f.extension().is_some_and(|e| e == "pdf")).collect();
        photos.sort();
        if photos.len() != here.len() { return Err(format!("{} photo files for {} photos", photos.len(), here.len())); }
        let mut k = 0;
        for (i, w) in want[b].iter().enumerate() {
            let Some(bytes) = w.full.as_ref().or(w.small.as_ref()) else { continue };
            let f = &photos[k];
            k += 1;
            let n = f.file_name().unwrap().to_string_lossy().to_string();
            if !n.starts_with(&format!("{:02} ", i + 1)) || n.chars().any(|c| "\\/:*?\"<>|\u{202E}".contains(c)) || n.len() > 300 {
                return Err(format!("photo name {n:?}"));
            }
            if &std::fs::read(f).unwrap() != bytes { return Err(format!("photo {} holds the wrong picture", i + 1)); }
        }
        // the choice, done the right number of times, with the right note
        let complete = here.len() as u32 == bb.n;
        let pdf = matches!(bb.choice.as_str(), "report" | "library");
        let times = if pdf { made[b] } else { 0 };
        if mine.len() != times { return Err(format!("{}: report made {} times, expected {times}", bb.choice, mine.len())); }
        if let Some(last) = mine.last() {
            let ps = last["photos"].as_array().unwrap();
            if ps.len() as u32 != bb.n { return Err("report without every photo".into()); }
            for (i, ph) in ps.iter().enumerate() {
                let w = &want[b][i];
                let exif_ok = ph["exif"].is_null();
                if !exif_ok { return Err("exif invented".into()); }
                let _ = w;
            }
        }
        let note = &row.note;
        let expect_note = if !complete { String::new() } else {
            match bb.choice.as_str() {
                "save" => format!("saved:{fname}"),
                "ask" => if picture_model { format!("saved:{fname}") } else { "no_picture_model".into() },
                _ if fail_report => "report_failed:pdf_engine".into(),
                "report" => format!("report:{}", Path::new(&row.path).file_name().unwrap().to_string_lossy()),
                _ => format!("library:{}", superapp_desktop_lib::phone_inbox::SITES),
            }
        };
        if note != &expect_note { return Err(format!("{}: note {note:?}, expected {expect_note:?}", bb.choice)); }
        if bb.choice == "report" && complete && !fail_report {
            let pdf = std::fs::read(&row.path).map_err(|_| "report missing")?;
            if !pdf.ends_with(&snap[b]) { return Err("the report does not show the photos it was made from".into()); }
        }
        if bb.choice == "library" && complete && !fail_report {
            let mine: Vec<_> = libs.iter().filter(|l| l.1.starts_with(&folder)).collect();
            if mine.len() != made[b] { return Err(format!("added to the library {} times, made {}", mine.len(), made[b])); }
            for (k, l) in mine.iter().enumerate() {
                if l.0 != "Sites" { return Err("not the Sites library".into()); }
                let old = if k == 0 { None } else { Some(mine[k - 1].3) };
                if l.2 != old { return Err("the old copy was not taken out".into()); }
            }
        }
        let state = if !complete { "arriving" } else if want[b].iter().all(|w| w.full.is_some()) { "done" } else { "copies" };
        if row.state != state { return Err(format!("state {} expected {state}", row.state)); }
    }
    if arrived.iter().filter(|a| a.kind == "file").count() != files.len() { return Err("files listed".into()); }
    shapes.insert(shape);
    let _ = std::fs::remove_dir_all(&d);
    Ok(())
}

fn want_folder(photo: &str, row_path: &str) -> bool {
    Path::new(photo).parent() == Path::new(row_path).parent()
}

#[test]
fn generator() {
    let n: u64 = std::env::var("PI_N").ok().and_then(|x| x.parse().ok()).unwrap_or(2_500);
    let seed: u64 = std::env::var("PI_SEED").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    let mut shapes = std::collections::HashSet::new();
    let mut bad = vec![];
    for s in seed..seed + n { if let Err(e) = one(s, &mut shapes) { bad.push((s, e)); } }
    let share = shapes.len() as f64 / n as f64;
    println!("phone photos and files: {}/{n} right, {:.1} % different shapes, first wrong: {:?}", n - bad.len() as u64, share * 100.0, bad.first());
    assert!(bad.is_empty(), "{:?}", &bad[..bad.len().min(3)]);
    assert!(share >= 0.6, "shapes {share}");
}

#[test]
fn files_go_back_with_the_answer() {
    use superapp_desktop_lib::file_tool::FileDetail;
    use superapp_desktop_lib::tool_box::ToolNote;
    let d = tmp("b4");
    let (p, _) = setup(&d, Ex::default());
    let made = d.join("Documents/Super App/Quote 7.xlsx");
    std::fs::create_dir_all(made.parent().unwrap()).unwrap();
    std::fs::write(&made, b"PK xlsx bytes").unwrap();
    let gone = d.join("Documents/Super App/gone.pdf");
    let (m, g) = (made.to_string_lossy().to_string(), gone.to_string_lossy().to_string());
    let answer = move |desk: &ChatDesk, text: &str, emit: &mut dyn FnMut(ChatEvent)| {
        desk.refresh();
        let note = |path: &str| ToolNote { tool: "make_file".into(), ok: true, file: Some(Box::new(FileDetail { path: path.into(), ..Default::default() })), ..Default::default() };
        desk.keep(SavedTurn { user: text.into(), answer: "Here is the quote.".into(), tools: vec![note(&m), note(&g), note(&m)], ..Default::default() });
        emit(ChatEvent::Done { model: "m".into(), finish: "stop".into(), first_ms: None, total_ms: 1, load_ms: 0 });
    };
    let ask = json!({ "t": "ask", "id": "q1", "text": "Make the quote" });
    let mut out = vec![];
    p.request(&ask, &answer, &mut |v| out.push(v));
    let done = out.last().unwrap().clone();
    assert_eq!(done["files"], json!([{ "name": "Quote 7.xlsx", "data": b64(b"PK xlsx bytes") }]), "once, with its bytes");
    assert_eq!(done["files_left"], json!(["gone.pdf"]), "a file no longer there is named, not sent");
    assert!(done.get("file_paths").is_none(), "the laptop's paths stay on the laptop");
    // the line dropped: asked again, the kept answer comes back with its file again
    let mut again = vec![];
    p.request(&ask, &answer, &mut |v| again.push(v));
    assert_eq!(again, vec![done.clone()]);

    // the phone keeps it with the chat (one copy, even when the answer comes twice)
    use superapp_phonelink::phone_side::{pump, PhoneCore};
    let core = Mutex::new(PhoneCore::open(&d.join("phone_app")));
    let send = |b: Value| { let mut o = vec![]; p.request(&b, &answer, &mut |v| o.push(v)); async move { Ok::<_, String>(o) } };
    let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let q = core.lock().unwrap().ask("Make the quote again", None, 1).unwrap();
    rt.block_on(pump(&core, 1_000, 60_000, send));
    let c = core.lock().unwrap();
    let chat = c.mine.asks.iter().find(|a| a.id == q).unwrap().chat.clone().unwrap();
    let backs = c.backs(&chat);
    assert_eq!(backs.len(), 1);
    assert_eq!(std::fs::read(&backs[0].file).unwrap(), b"PK xlsx bytes");
}

/// The phone's real waiting list and the laptop together: a batch of real photos (smaller copies made by the
/// phone) and a file, on the tunnel and then home Wi-Fi.
#[test]
fn the_phone_and_the_laptop_agree_on_photos() {
    use superapp_phonelink::phone_side::{pump, PhoneCore};
    let d = tmp("agree");
    let (p, ex) = setup(&d, Ex::default());
    let big = {
        let img = image::RgbImage::from_fn(3000, 2000, |x, y| image::Rgb([(x % 251) as u8, (y % 241) as u8, ((x * y) % 239) as u8]));
        let mut v = vec![];
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut v, 95).encode_image(&img).unwrap();
        v
    };
    let core = Mutex::new(PhoneCore::open(&d.join("phone_app")));
    let ids = core.lock().unwrap().add_photos(&[("IMG_1.jpg".into(), big.clone()), ("IMG_2.jpg".into(), big.clone())], "Ain Sokhna", "report", 1).unwrap();
    core.lock().unwrap().add_file("Quote.pdf", b"%PDF quote", 1).unwrap();
    let send = |b: Value| { let mut o = vec![]; p.request(&b, &no_answer, &mut |v| o.push(v)); async move { Ok::<_, String>(o) } };
    let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
    core.lock().unwrap().set_way("tunnel");
    for k in 0..6 { rt.block_on(pump(&core, 1_000 + k * 70_000, 60_000, send)); }
    {
        let c = core.lock().unwrap();
        for id in &ids { let o = c.mine.outs.iter().find(|o| &o.id == id).unwrap(); assert_eq!(o.state, "sent", "only the smaller copy went on the tunnel"); }
        assert!(c.mine.outs.iter().find(|o| o.kind == "file").unwrap().state == "done", "a small file goes on the tunnel");
        assert!(c.mine.outs.iter().all(|o| o.note.starts_with("report:") || o.kind == "file" || o.note.is_empty()));
    }
    assert_eq!(ex.reports.lock().unwrap().len(), 1, "made from the copies");
    core.lock().unwrap().set_way("wifi");
    for k in 0..6 { rt.block_on(pump(&core, 1_000_000 + k * 70_000, 60_000, send)); }
    let c = core.lock().unwrap();
    for id in &ids { assert_eq!(c.mine.outs.iter().find(|o| &o.id == id).unwrap().state, "done"); }
    assert_eq!(ex.reports.lock().unwrap().len(), 2, "made again from the originals, once");
    let row = p.arrived(10).into_iter().find(|a| a.kind == "photos").unwrap();
    assert_eq!((row.count, row.state.as_str()), (2, "done"));
    let folder = Path::new(&row.path).parent().unwrap().to_path_buf();
    assert_eq!(std::fs::read(folder.join("01 IMG_1.jpg")).unwrap(), big, "the original, byte for byte");
}

/// The real report printer (photo_report.py + the browser engine), when this machine has one.
/// With the app's own Python (the packed one on Windows): plain "python3" there had no pypdf, and the report
/// came back "failed" (Windows run 48345588260).
#[test]
fn a_real_report() {
    let browser = ["/opt/pw-browsers/chromium"].iter().map(PathBuf::from).find(|p| p.exists())
        .or_else(superapp_desktop_lib::file_tool::find_browser);
    let Some(browser) = browser else { eprintln!("no browser engine here: skipped"); return };
    let browser = if browser.is_dir() { find_chrome(&browser).unwrap_or(browser) } else { browser };
    let d = tmp("real");
    let (p, ex) = setup(&d, Ex { real: Some((superapp_desktop_lib::code_tool::python_for_tests(), browser)), ..Default::default() });
    let img = image::RgbImage::from_fn(800, 600, |x, y| image::Rgb([(x % 200) as u8, (y % 200) as u8, 90]));
    let mut jpg = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 85).encode_image(&img).unwrap();
    for i in 1..=3u32 {
        let r = req(&p, &photo(&format!("r{i}"), &format!("crane {i}.jpg"), &jpg, false, "rb", "ميناء العين السخنة", "report", 3, i));
        if i == 3 { assert!(r["note"].as_str().unwrap().starts_with("report:"), "{r}"); }
    }
    let spec = ex.reports.lock().unwrap()[0].clone();
    let pdf = std::fs::read(spec["out"].as_str().unwrap()).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    println!("a real report: {} bytes", pdf.len());
}

fn find_chrome(dir: &Path) -> Option<PathBuf> {
    files_in(dir).into_iter().find(|f| f.file_name().is_some_and(|n| n == "chrome" || n == "chromium" || n == "headless_shell"))
}
