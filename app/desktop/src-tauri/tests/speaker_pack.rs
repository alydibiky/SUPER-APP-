//! Speaker pack (TR-U6): the catalog's files and the ask's rows (sizes add up to the real total), download through
//! the checked downloader with a stand-in server, unpack via speakers.py, a wrong file is refused and nothing is
//! "installed", pause keeps what came, Remove takes only the pack's folder, naming refuses to run without the pack.
//! With SPK_SITE + SPK_MODELS + SPK_WAV set: a real recording is named end to end.
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::atomic::Ordering;
use std::time::Duration;
use superapp_desktop_lib::speaker_pack::{self, PackFile, SpeakerPack};
use superapp_desktop_lib::transcriber_desk::Line;
use superapp_engine::download::{Fetch, Opened};

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("spk-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn sha(b: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

struct Stand(HashMap<String, Vec<u8>>, std::sync::atomic::AtomicUsize);
impl Fetch for Stand {
    fn open(&self, url: &str, from: u64) -> Result<Opened, String> {
        self.1.fetch_add(1, Ordering::SeqCst);
        let b = self.0.get(url).ok_or("404")?.clone();
        Ok(Opened { total: b.len() as u64, resumed: from > 0, body: Box::new(Cursor::new(b[from as usize..].to_vec())) })
    }
}

fn script() -> std::path::PathBuf { std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sidecar/transcribe/speakers.py") }

/// A tiny "wheel": a zip with sherpa_onnx/__init__.py (made by Python's zipfile).
fn wheel(d: &std::path::Path, name: &str, extra: &str) -> Vec<u8> {
    let p = d.join(name);
    let py = format!("import zipfile,sys\nwith zipfile.ZipFile(sys.argv[1],'w') as z:\n z.writestr('sherpa_onnx/__init__.py','# stand-in')\n z.writestr({extra:?},'x')\n");
    assert!(std::process::Command::new(superapp_desktop_lib::code_tool::python_for_tests()).arg("-c").arg(py).arg(&p).status().unwrap().success());
    std::fs::read(p).unwrap()
}

fn stand_pack(d: &std::path::Path) -> (SpeakerPack, Stand) {
    let blobs: Vec<(String, String, Vec<u8>)> = vec![
        ("https://x/seg".into(), "segmentation.onnx".into(), vec![1u8; 5000]),
        ("https://x/emb".into(), "embedding.onnx".into(), vec![2u8; 9000]),
        ("https://x/a.whl".into(), "wheels/a.whl".into(), wheel(d, "a.whl", "sherpa_onnx/lib/x.so")),
        ("https://x/b.whl".into(), "wheels/b.whl".into(), wheel(d, "b.whl", "../evil.txt")),
    ];
    let files = blobs.iter().map(|(u, s, b)| PackFile { url: u.clone(), save_as: s.clone(), size: b.len() as u64, sha256: sha(b) }).collect();
    let stand = Stand(blobs.into_iter().map(|(u, _, b)| (u, b)).collect(), Default::default());
    (SpeakerPack::new(d.join("packs/speakers"), files, vec![], superapp_desktop_lib::code_tool::python_for_tests(), script()), stand)
}

#[test]
fn catalog_rows_add_up_to_the_real_download() {
    let (files, parts) = speaker_pack::from_catalog(speaker_pack::CATALOG).unwrap();
    assert_eq!(files.len(), 5);
    let total: u64 = files.iter().map(|f| f.size).sum();
    assert_eq!(total, 53_966_322, "the size the ask shows is the real total");
    assert_eq!(parts.iter().map(|p| p.size).sum::<u64>(), total, "the ask's rows add up");
    assert_eq!(parts.iter().map(|p| p.licence.as_str()).collect::<Vec<_>>(), ["Apache-2.0", "MIT", "Apache-2.0"]);
    for f in &files {
        assert_eq!(f.sha256.len(), 64, "{} has a checksum", f.save_as);
        assert!(f.url.starts_with("https://huggingface.co/") || f.url.starts_with("https://files.pythonhosted.org/"), "{}", f.url);
        assert!(!f.url.contains("/main/"), "pinned, never 'main': {}", f.url);
    }
    assert!(files.iter().any(|f| f.save_as == "segmentation.onnx") && files.iter().any(|f| f.save_as == "embedding.onnx"));
    assert_eq!(files.iter().filter(|f| f.save_as.starts_with("wheels/") && f.save_as.ends_with("win_amd64.whl")).count(), 2);
}

#[test]
fn downloads_checks_unpacks_then_marks_installed() {
    let d = tmp("ok");
    let (p, stand) = stand_pack(&d);
    assert_eq!(p.view().state, "missing");
    assert!(p.name(&d.join("x.wav"), &[]).unwrap_err() == "no_pack");
    p.get(&stand, None, Duration::ZERO).unwrap();
    assert!(p.installed());
    assert_eq!(p.view().state, "installed");
    assert_eq!(p.view().have, p.total());
    assert!(p.site().join("sherpa_onnx/lib/x.so").is_file());
    assert!(!p.dir.join("evil.txt").exists() && !p.site().parent().unwrap().join("evil.txt").exists(), "a name climbing out of the zip is skipped");
    // again: nothing downloaded twice
    let n = stand.1.load(Ordering::SeqCst);
    p.get(&stand, None, Duration::ZERO).unwrap();
    assert_eq!(stand.1.load(Ordering::SeqCst), n);
    // a fresh start sees it installed
    let (files, parts) = (p.files.clone(), p.parts.clone());
    let again = SpeakerPack::new(p.dir.clone(), files, parts, superapp_desktop_lib::code_tool::python_for_tests(), script());
    assert_eq!(again.view().state, "installed");
    // Remove: only the pack's folder
    std::fs::write(d.join("keep.txt"), "Ali's").unwrap();
    again.remove().unwrap();
    assert!(!again.installed() && !again.dir.exists() && d.join("keep.txt").is_file());
}

#[test]
fn a_wrong_file_is_refused_and_nothing_counts_as_installed() {
    let d = tmp("bad");
    let (p, mut stand) = stand_pack(&d);
    stand.0.insert("https://x/emb".into(), vec![3u8; 9000]); // same size, other bytes
    assert_eq!(p.get(&stand, None, Duration::ZERO).unwrap_err(), "checksum");
    assert_eq!(p.view().state, "failed");
    assert!(!p.installed() && !p.dir.join("embedding.onnx").exists() && !p.dir.join("installed.json").exists());
    // too little disk: says so before downloading
    let (p2, stand2) = stand_pack(&tmp("space"));
    assert_eq!(p2.get(&stand2, Some(1000), Duration::ZERO).unwrap_err(), "no_space");
    // paused: what came stays, the next start goes on
    // (Pause pressed while the second file is coming, as on the screen)
    let (p3, stand3) = stand_pack(&tmp("pause"));
    struct PauseOnSecond<'a>(&'a Stand, &'a std::sync::atomic::AtomicBool);
    impl Fetch for PauseOnSecond<'_> {
        fn open(&self, url: &str, from: u64) -> Result<Opened, String> {
            if url.ends_with("/emb") { self.1.store(true, Ordering::SeqCst); }
            self.0.open(url, from)
        }
    }
    assert_eq!(p3.get(&PauseOnSecond(&stand3, &p3.cancel), None, Duration::ZERO).unwrap_err(), "cancelled");
    assert!(p3.dir.join("segmentation.onnx").is_file(), "the first file is kept");
    assert_eq!(p3.view().state, "paused");
    p3.get(&stand3, None, Duration::ZERO).unwrap();
    assert!(p3.installed());
}

#[test]
fn a_real_recording_gets_its_speakers() {
    let (Ok(site), Ok(models), Ok(wav)) = (std::env::var("SPK_SITE"), std::env::var("SPK_MODELS"), std::env::var("SPK_WAV")) else { return };
    let d = tmp("real");
    let (files, parts) = speaker_pack::from_catalog(speaker_pack::CATALOG).unwrap();
    let dir = d.join("pack");
    std::fs::create_dir_all(&dir).unwrap();
    for f in ["segmentation.onnx", "embedding.onnx"] { std::fs::copy(std::path::Path::new(&models).join(f), dir.join(f)).unwrap(); }
    std::fs::write(dir.join("LICENSE-segmentation"), vec![0u8; 1061]).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&site, dir.join("site")).unwrap();
    std::fs::write(dir.join("installed.json"), "{}").unwrap();
    let p = SpeakerPack::new(dir, files, parts, superapp_desktop_lib::code_tool::python_for_tests(), script());
    assert!(p.installed());
    // the test recording: man, woman, man, woman (each a quarter)
    let secs: f64 = std::env::var("SPK_PARTS").unwrap().split(',').map(|x| x.parse::<f64>().unwrap()).sum();
    let cuts: Vec<f64> = std::env::var("SPK_PARTS").unwrap().split(',').map(|x| x.parse().unwrap()).collect();
    let mut t = 0.0;
    let lines: Vec<Line> = cuts.iter().enumerate().map(|(k, c)| { let l = Line { start: t, end: t + c, text: format!("part {k} نص"), sure: true, ..Default::default() }; t += c + 0.5; l }).collect();
    let got = p.name(std::path::Path::new(&wav), &lines).unwrap();
    assert!(secs > 0.0);
    let names: Vec<&str> = got.iter().map(|l| l.speaker.as_str()).collect();
    assert_eq!(names, ["Speaker 1", "Speaker 2", "Speaker 1", "Speaker 2"]);
    assert!(got.iter().zip(&lines).all(|(a, b)| a.text == b.text && a.start == b.start));
}
