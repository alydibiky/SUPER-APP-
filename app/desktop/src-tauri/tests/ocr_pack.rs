//! OCR pack (OCR-U4/U5): the catalog's rows add up to the real download; download through the checked downloader with
//! a stand-in server; unpack in Rust; a wrong file or a wheel with a name that climbs out is refused and nothing is
//! "installed"; pause keeps what came and resumes; Remove takes only the pack's folder.
//! Plus 10,000 generated zip names (and a held-out seed): nothing is ever written outside the folder.
use std::collections::HashMap;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;
use superapp_desktop_lib::ocr_pack::{self, OcrPack, PackFile};
use superapp_engine::download::{Fetch, Opened};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ocr-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn sha(b: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// A zip made with the zip crate itself; names are written exactly as given (even unsafe ones).
fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut buf);
        for (n, b) in entries {
            z.start_file(*n, zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)).unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap();
    }
    buf.into_inner()
}

struct Stand(HashMap<String, Vec<u8>>, std::sync::atomic::AtomicUsize);
impl Fetch for Stand {
    fn open(&self, url: &str, from: u64) -> Result<Opened, String> {
        self.1.fetch_add(1, Ordering::SeqCst);
        let b = self.0.get(url).ok_or("404")?.clone();
        Ok(Opened { total: b.len() as u64, resumed: from > 0, body: Box::new(Cursor::new(b[from as usize..].to_vec())) })
    }
}

fn stand_pack(d: &Path, second_wheel: Vec<u8>) -> (OcrPack, Stand) {
    let blobs: Vec<(String, String, Vec<u8>)> = vec![
        ("https://x/r.whl".into(), "wheels/rapidocr.whl".into(), zip_of(&[("rapidocr/__init__.py", b"# stand-in"), ("rapidocr/models/x.onnx", &[7u8; 3000])])),
        ("https://x/h.whl".into(), "wheels/helper.whl".into(), second_wheel),
        ("https://x/m.onnx".into(), "models/arabic_PP-OCRv5_mobile_rec.onnx".into(), vec![1u8; 9000]),
        ("https://x/m.yml".into(), "models/inference.yml".into(), b"PostProcess: {character_dict: [a, b]}".to_vec()),
    ];
    let files = blobs.iter().map(|(u, s, b)| PackFile { url: u.clone(), save_as: s.clone(), size: b.len() as u64, sha256: sha(b) }).collect();
    let stand = Stand(blobs.into_iter().map(|(u, _, b)| (u, b)).collect(), Default::default());
    (OcrPack::new(d.join("packs/ocr"), files, vec![]), stand)
}

#[test]
fn catalog_rows_add_up_to_the_real_download() {
    let (files, parts) = ocr_pack::from_catalog(ocr_pack::CATALOG).unwrap();
    let total: u64 = files.iter().map(|f| f.size).sum();
    assert_eq!(total, 122_575_012, "the size the ask shows is the real total");
    assert_eq!(format!("{:.1}", total as f64 / 1e6), "122.6", "the combined page said 122.6 MB");
    assert_eq!(parts.iter().map(|p| p.size).sum::<u64>(), total, "the ask's rows add up");
    assert_eq!(parts.len(), 7);
    assert_eq!(parts.iter().map(|p| p.licence.as_str()).collect::<Vec<_>>(),
        ["Apache-2.0", "Apache-2.0", "MIT", "BSD-3-Clause", "MIT-CMU", "MIT / BSD / Apache-2.0", "Apache-2.0"]);
    assert_eq!(parts[5].what, "9 small helpers");
    assert_eq!(files.iter().filter(|f| f.save_as.starts_with("wheels/")).count(), 14);
    for f in &files {
        assert_eq!(f.sha256.len(), 64, "{} has a checksum", f.save_as);
        assert!(f.url.starts_with("https://huggingface.co/") || f.url.starts_with("https://files.pythonhosted.org/"), "{}", f.url);
        assert!(!f.url.contains("/main/"), "pinned, never 'main': {}", f.url);
        if f.save_as.starts_with("wheels/") {
            assert!(f.save_as.ends_with("win_amd64.whl") || f.save_as.ends_with("-none-any.whl"), "Windows or pure Python: {}", f.save_as);
            assert!(f.save_as.contains("cp313") || f.save_as.contains("abi3") || f.save_as.contains("none-any"), "fits Python 3.13: {}", f.save_as);
        }
        for bad in ["bidi", "certifi", "requests", "tqdm", "urllib3"] { assert!(!f.save_as.contains(bad), "{bad} is left out on purpose") }
    }
    assert!(files.iter().any(|f| f.save_as == "models/arabic_PP-OCRv5_mobile_rec.onnx") && files.iter().any(|f| f.save_as == "models/inference.yml"));
}

#[test]
fn downloads_checks_unpacks_then_marks_installed() {
    let d = tmp("ok");
    let (p, stand) = stand_pack(&d, zip_of(&[("yaml/__init__.py", b"#"), ("pkg-1.0.dist-info/METADATA", b"x")]));
    assert_eq!(p.view().state, "missing");
    p.get(&stand, None, Duration::ZERO).unwrap();
    assert!(p.installed());
    let v = p.view();
    assert_eq!(v.state, "installed");
    assert_eq!(v.have, p.total());
    assert!(v.on_disk > 9000, "on disk counted: {}", v.on_disk);
    assert!(p.lib().join("rapidocr/__init__.py").is_file() && p.lib().join("yaml/__init__.py").is_file());
    assert!(!p.dir.join("wheels").exists(), "the wheels are deleted once unpacked");
    assert!(!p.dir.join("lib.new").exists());
    // a second Download does nothing (no second download)
    let calls = stand.1.load(Ordering::SeqCst);
    p.get(&stand, None, Duration::ZERO).unwrap();
    assert_eq!(stand.1.load(Ordering::SeqCst), calls);
    // Remove…: only the pack's folder
    std::fs::write(d.join("keep.txt"), "Ali's").unwrap();
    p.remove().unwrap();
    assert!(!p.dir.exists() && d.join("keep.txt").is_file());
    assert_eq!(p.view().state, "missing");
    assert!(!p.installed());
}

#[test]
fn a_wheel_that_climbs_out_is_refused_and_nothing_is_installed() {
    for evil in ["../evil.txt", "..\\evil.txt", "/etc/evil", "C:/Windows/evil.dll", "a/../../evil.txt"] {
        let d = tmp("evil");
        let (p, stand) = stand_pack(&d, zip_of(&[("ok/__init__.py", b"#"), (evil, b"pwned")]));
        assert_eq!(p.get(&stand, None, Duration::ZERO).unwrap_err(), "unpack", "{evil}");
        assert!(!p.installed(), "{evil}");
        assert_eq!(p.view().state, "failed");
        assert!(!d.join("evil.txt").exists() && !d.join("packs/evil.txt").exists() && !d.join("packs/ocr/evil.txt").exists(), "{evil}");
        assert!(!p.dir.join("lib").exists() && !p.dir.join("lib.new").exists(), "{evil}: no half unpack left");
    }
}

#[test]
fn a_wrong_file_is_deleted_and_nothing_is_installed() {
    let d = tmp("bad");
    let (mut p, stand) = stand_pack(&d, zip_of(&[("ok/__init__.py", b"#")]));
    p.files[2].sha256 = "0".repeat(64); // the model's fingerprint is not the expected one
    let p = OcrPack::new(p.dir.clone(), p.files.clone(), vec![]);
    assert_eq!(p.get(&stand, None, Duration::ZERO).unwrap_err(), "checksum");
    assert!(!p.installed());
    assert_eq!(p.view().state, "failed");
    assert!(!p.dir.join("models/arabic_PP-OCRv5_mobile_rec.onnx").exists(), "a file that fails its check is deleted");
    assert!(!p.dir.join("installed.json").exists());
}

#[test]
fn not_enough_room_is_said_before_downloading() {
    let d = tmp("room");
    let (p, stand) = stand_pack(&d, zip_of(&[("ok/__init__.py", b"#")]));
    assert_eq!(p.get(&stand, Some(10), Duration::ZERO).unwrap_err(), "no_space");
    assert!(!p.installed());
}

#[test]
fn pause_keeps_what_came_and_resume_finishes() {
    let d = tmp("pause");
    let (p, stand) = stand_pack(&d, zip_of(&[("ok/__init__.py", b"#")]));
    p.cancel.store(true, Ordering::SeqCst);
    // get() clears the switch at the start, so pause from inside: a stand-in server that sets it after the first file
    struct PauseAfterFirst<'a>(&'a Stand, &'a OcrPack, std::sync::atomic::AtomicUsize);
    impl Fetch for PauseAfterFirst<'_> {
        fn open(&self, url: &str, from: u64) -> Result<Opened, String> {
            if self.2.fetch_add(1, Ordering::SeqCst) == 1 { self.1.cancel.store(true, Ordering::SeqCst); }
            self.0.open(url, from)
        }
    }
    let f = PauseAfterFirst(&stand, &p, Default::default());
    let r = p.get(&f, None, Duration::ZERO);
    assert_eq!(r.unwrap_err(), "cancelled");
    assert_eq!(p.view().state, "paused");
    assert!(p.dir.join("wheels/rapidocr.whl").is_file(), "the first file is kept");
    p.get(&stand, None, Duration::ZERO).unwrap();
    assert!(p.installed());
}

/// 10,000 generated zip names, many of them hostile: every file written lands inside the folder, and a wheel with
/// any name that would climb out is refused whole.
fn names_run(seed: u64, n: usize) -> (usize, usize) {
    let mut s = seed;
    let mut rnd = |k: u64| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s % k };
    let parts = ["a", "rapidocr", "..", ".", "", "C:", "c:", "\\", "/", "~", "...", "..a", "a..", "عربي", "cv2", "lib", "%2e%2e", "NUL", "\u{202e}x", " ", "..\\.."];
    let (mut ok, mut refused) = (0, 0);
    let out_root = tmp(&format!("names-{seed}"));
    for i in 0..n {
        let k = 1 + rnd(5) as usize;
        let mut name: String = (0..k).map(|_| parts[rnd(parts.len() as u64) as usize]).collect::<Vec<_>>().join(if rnd(3) == 0 { "\\" } else { "/" });
        if rnd(4) == 0 { name.push_str("/f.py"); }
        if rnd(7) == 0 { name.insert(0, '/'); }
        let out = out_root.join(format!("o{i}"));
        std::fs::create_dir_all(&out).unwrap();
        let whl = out_root.join(format!("w{i}.whl"));
        // names a zip can't hold (empty, a folder) are skipped by the writer's own check
        let bytes = std::panic::catch_unwind(|| zip_of(&[(name.as_str(), b"x")])).ok();
        let Some(bytes) = bytes else { continue };
        std::fs::write(&whl, bytes).unwrap();
        let mut budget = 1 << 20;
        match ocr_pack::unzip_into(&whl, &out, &mut budget) {
            Ok(0) => {} // only a folder entry: nothing written
            Ok(_) => {
                ok += 1;
                // everything written is inside `out`
                for e in walk(&out_root) {
                    assert!(e.starts_with(&out_root), "{name:?} wrote {e:?}");
                }
                let norm = name.replace('\\', "/");
                assert!(!norm.split('/').any(|c| c == ".."), "{name:?} was accepted");
                assert!(!norm.starts_with('/') && !norm.contains(':'), "{name:?} was accepted");
            }
            Err(e) => { assert_eq!(e, "unpack", "{name:?}"); refused += 1; }
        }
        let _ = std::fs::remove_dir_all(&out);
        let _ = std::fs::remove_file(&whl);
    }
    // nothing escaped next to the test folder either
    assert!(!out_root.parent().unwrap().join("f.py").exists());
    let _ = std::fs::remove_dir_all(&out_root);
    (ok, refused)
}

fn walk(d: &Path) -> Vec<PathBuf> {
    let mut v = vec![];
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() { v.extend(walk(&p)); } else { v.push(p); }
    }
    v
}

#[test]
fn ten_thousand_zip_names_never_escape() {
    let (ok, refused) = names_run(20261208, 10_000);
    println!("zip names: {ok} unpacked safely, {refused} refused");
    assert!(ok > 1000 && refused > 1000, "both kinds were tried: {ok} / {refused}");
}

#[test]
fn held_out_zip_names_never_escape() {
    let (ok, refused) = names_run(7_340_091, 2_500);
    println!("held-out zip names: {ok} unpacked safely, {refused} refused");
    assert!(ok > 100 && refused > 100);
}

#[test]
fn a_wheel_bigger_than_its_budget_is_refused() {
    let d = tmp("big");
    let whl = d.join("big.whl");
    std::fs::write(&whl, zip_of(&[("a/b.bin", &vec![0u8; 50_000])])).unwrap();
    let mut budget = 10_000;
    assert_eq!(ocr_pack::unzip_into(&whl, &d.join("out"), &mut budget).unwrap_err(), "unpack");
}

/// With OCR_WHEELS set to a folder of the real Windows wheels (from the catalog): each one unpacks with the same
/// safety rules (nothing real is refused), and the reader is there.
#[test]
fn the_real_wheels_unpack() {
    let Some(dir) = std::env::var_os("OCR_WHEELS") else { println!("SKIPPED: set OCR_WHEELS"); return };
    let out = tmp("real");
    let mut budget = 600 * 1024 * 1024;
    let (files, _) = ocr_pack::from_catalog(ocr_pack::CATALOG).unwrap();
    let mut n = 0;
    for f in files.iter().filter(|f| f.save_as.starts_with("wheels/")) {
        let p = Path::new(&dir).join(f.save_as.trim_start_matches("wheels/"));
        assert_eq!(sha(&std::fs::read(&p).unwrap()), f.sha256, "{}", f.save_as);
        n += ocr_pack::unzip_into(&p, &out, &mut budget).unwrap_or_else(|e| panic!("{}: {e}", f.save_as));
    }
    assert!(out.join("rapidocr/__init__.py").is_file() && out.join("cv2").is_dir() && out.join("onnxruntime").is_dir());
    println!("real wheels: {n} files, {} MB unpacked", (600 * 1024 * 1024 - budget) / 1_000_000);
}
