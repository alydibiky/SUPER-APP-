//! DOC-U4: getting LibreOffice only after Ali's yes, checked at every step (office.rs). A stand-in web
//! serves the files; stand-ins replace Windows' signature check and unpacker (tested on the PX13).
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use superapp_desktop_lib::office::{self, Offer, OfficeDesk, OfficeEvent};
use superapp_engine::download::{Fetch, Opened};

struct FakeWeb(Mutex<HashMap<String, Vec<u8>>>);
impl FakeWeb {
    fn new(files: Vec<(String, Vec<u8>)>) -> Arc<Self> { Arc::new(FakeWeb(Mutex::new(files.into_iter().collect()))) }
}
impl Fetch for FakeWeb {
    fn open(&self, url: &str, from: u64) -> Result<Opened, String> {
        let m = self.0.lock().unwrap();
        let b = m.get(url).ok_or("server answered 404")?.clone();
        let total = b.len() as u64;
        Ok(Opened { total, resumed: from > 0, body: Box::new(std::io::Cursor::new(b[from as usize..].to_vec())) })
    }
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_office_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn sha(b: &[u8]) -> String { Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect() }
fn exe() -> &'static str { if cfg!(windows) { "soffice.exe" } else { "soffice" } }
/// A stand-in "installer" (60 MB: a real one is ~350 MB; the app refuses anything under 50 MB).
fn msi() -> Vec<u8> { (0..60_000_000u32).map(|i| (i % 251) as u8).collect() }
fn meta4(size: usize, hash: &str) -> Vec<u8> {
    format!("<?xml version=\"1.0\"?><metalink xmlns=\"urn:ietf:params:xml:ns:metalink\"><file name=\"LibreOffice.msi\"><size>{size}</size><hash type=\"md5\">00</hash><hash type=\"sha-256\">{hash}</hash><url>https://mirror.example/x.msi</url></file></metalink>").into_bytes()
}
/// Unpacks like msiexec /a: files under a nested folder.
fn fake_unpack(ok: bool) -> office::Unpack {
    Arc::new(move |_m: &Path, into: &Path| {
        let p = into.join("LibreOffice").join("program");
        std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
        if ok { std::fs::write(p.join(exe()), b"x").map_err(|e| e.to_string())?; }
        Ok(())
    })
}
fn signed(ok: bool) -> office::Step {
    Arc::new(move |_p: &Path| if ok { Ok(()) } else { Err("signature".into()) })
}
fn run(desk: &OfficeDesk, seen: &Offer) -> Vec<OfficeEvent> {
    let (tx, rx) = std::sync::mpsc::channel();
    desk.start(seen, Box::new(move |e| { let _ = tx.send(e); })).unwrap();
    let mut out = Vec::new();
    while let Ok(e) = rx.recv_timeout(std::time::Duration::from_secs(60)) {
        let end = e.phase == "ready" || e.phase == "failed";
        out.push(e);
        if end { break; }
    }
    out
}

#[test]
fn nothing_is_fetched_before_the_offer_ali_saw() {
    let d = tmp("ask");
    let web = FakeWeb::new(vec![]);
    let desk = OfficeDesk::with(d.clone(), web, signed(true), fake_unpack(true));
    let made_up = Offer { version: "26.8.3".into(), url: office::msi_url(), size: 1, sha256: "a".repeat(64), licence: "MPL-2.0".into() };
    assert_eq!(desk.start(&made_up, Box::new(|_| {})), Err("not_asked".into()));
    assert!(!d.join("_downloads").exists(), "no folder, no byte before Ali's yes");
}

#[test]
fn ask_then_download_checks_and_unpacks_into_the_apps_folder() {
    let d = tmp("ok");
    let m = msi();
    let url = office::msi_url();
    let web = FakeWeb::new(vec![(format!("{url}.meta4"), meta4(m.len(), &sha(&m).to_uppercase())), (url.clone(), m.clone())]);
    let desk = OfficeDesk::with(d.clone(), web, signed(true), fake_unpack(true));
    assert_ne!(desk.status().found, "app", "no copy of the app's own yet (this machine may have a system one)");
    let offer = desk.ask().unwrap();
    assert_eq!((offer.size, offer.sha256.clone(), offer.licence.as_str()), (m.len() as u64, sha(&m), "MPL-2.0"));
    // a different offer than the one shown (e.g. a changed size) is refused
    assert_eq!(desk.start(&Offer { size: 5, ..offer.clone() }, Box::new(|_| {})), Err("not_asked".into()));
    let ev = run(&desk, &offer);
    assert_eq!(ev.last().unwrap().phase, "ready", "{ev:?}");
    assert!(ev.iter().any(|e| e.phase == "downloading" && e.have > 0 && e.total == m.len() as u64));
    assert_eq!((desk.status().found.as_str(), desk.status().busy), ("app", false));
    let (exe_path, kind) = office::find(&d).unwrap();
    assert_eq!(kind, "app");
    assert!(exe_path.starts_with(d.join("libreoffice")));
    assert!(!d.join("_downloads").join("LibreOffice_26.8.3_Win_x86-64.msi").exists(), "installer removed after unpacking");
    assert!(!d.join("libreoffice.new").exists() && !d.join("libreoffice.old").exists());
}

#[test]
fn a_wrong_checksum_keeps_nothing() {
    let d = tmp("sum");
    let m = msi();
    let url = office::msi_url();
    let web = FakeWeb::new(vec![(format!("{url}.meta4"), meta4(m.len(), &"0".repeat(64))), (url, m)]);
    let desk = OfficeDesk::with(d.clone(), web, signed(true), fake_unpack(true));
    let offer = desk.ask().unwrap();
    let ev = run(&desk, &offer);
    assert_eq!((ev.last().unwrap().phase.as_str(), ev.last().unwrap().error.as_str()), ("failed", "checksum"));
    assert!(office::find_in(&d.join("libreoffice"), 4).is_none());
    assert!(!d.join("_downloads").join("LibreOffice_26.8.3_Win_x86-64.msi").exists());
}

#[test]
fn an_unsigned_installer_is_never_unpacked() {
    let d = tmp("sig");
    let m = msi();
    let url = office::msi_url();
    let web = FakeWeb::new(vec![(format!("{url}.meta4"), meta4(m.len(), &sha(&m))), (url, m)]);
    let desk = OfficeDesk::with(d.clone(), web, signed(false), fake_unpack(true));
    let offer = desk.ask().unwrap();
    let ev = run(&desk, &offer);
    assert_eq!(ev.last().unwrap().error, "signature");
    assert!(!d.join("libreoffice.new").exists() && !d.join("libreoffice").exists());
}

#[test]
fn a_broken_unpack_keeps_the_old_copy() {
    let d = tmp("old");
    let old = d.join("libreoffice").join("program");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join(exe()), b"old").unwrap();
    let m = msi();
    let url = office::msi_url();
    let web = FakeWeb::new(vec![(format!("{url}.meta4"), meta4(m.len(), &sha(&m))), (url, m)]);
    let desk = OfficeDesk::with(d.clone(), web, signed(true), fake_unpack(false));
    let offer = desk.ask().unwrap();
    let ev = run(&desk, &offer);
    assert_eq!(ev.last().unwrap().error, "unpack_incomplete");
    assert_eq!(std::fs::read(old.join(exe())).unwrap(), b"old");
}

#[test]
fn the_checksum_file_is_used_when_there_is_no_metalink() {
    let m = msi();
    let url = office::msi_url();
    let web = FakeWeb::new(vec![(format!("{url}.sha256"), format!("{}  LibreOffice_26.8.3_Win_x86-64.msi\n", sha(&m)).into_bytes()), (url.clone(), m.clone())]);
    let o = office::offer(web.as_ref()).unwrap();
    assert_eq!((o.size, o.sha256), (m.len() as u64, sha(&m)));
    // no checksum at all → refused; an odd size (a web page instead of the installer) → refused
    assert_eq!(office::offer(FakeWeb::new(vec![(url.clone(), m)]).as_ref()), Err("no_checksum".into()));
    let page = b"<html>not found</html>".to_vec();
    assert_eq!(office::offer(FakeWeb::new(vec![(format!("{url}.meta4"), meta4(page.len(), &sha(&page)))]).as_ref()), Err("odd_size".into()));
}

#[test]
fn signature_and_metadata_are_read_strictly() {
    assert!(office::signature_ok("Valid|CN=The Document Foundation, O=The Document Foundation, L=Berlin, C=DE").is_ok());
    assert!(office::signature_ok("NotSigned|").is_err());
    assert!(office::signature_ok("HashMismatch|CN=The Document Foundation").is_err());
    assert!(office::signature_ok("Valid|CN=Someone Else").is_err());
    assert!(office::signature_ok("").is_err());
    assert_eq!(office::parse_sha256("nope"), None);
    assert_eq!(office::parse_meta4("<size>10</size><hash type=\"sha-256\">abc</hash>"), None, "a short hash is refused");
}

#[test]
fn libreoffice_is_found_nested_and_the_apps_copy_comes_first() {
    let d = tmp("find");
    assert!(office::find_in(&d.join("libreoffice"), 4).is_none());
    let deep = d.join("libreoffice").join("a").join("LibreOffice").join("program");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join(exe()), b"x").unwrap();
    assert_eq!(office::find(&d).unwrap(), (deep.join(exe()), "app"));
}
