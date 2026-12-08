//! The Models desk: downloads (ask-first happens on the screen), pause/resume, refusals, the chooser
//! preview and the decision log — with a stand-in web, so no real bytes leave the machine.

use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use superapp_desktop_lib::models::{eta, item_state, Arrived, Dl, ModelsDesk};
use superapp_engine::catalog;
use superapp_engine::download::{sha256_file, Fetch, Opened};

/// Serves files by URL. `slow`: each read waits, so a test can press Pause mid-way.
struct FakeWeb { files: HashMap<String, Vec<u8>>, slow: Option<Duration>, opens: AtomicUsize }
struct SlowBody { data: Vec<u8>, pos: usize, slow: Option<Duration> }
impl Read for SlowBody {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if let Some(d) = self.slow { std::thread::sleep(d); }
        let n = buf.len().min(self.data.len() - self.pos).min(4096);
        buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}
impl Fetch for FakeWeb {
    fn open(&self, url: &str, from: u64) -> Result<Opened, String> {
        self.opens.fetch_add(1, Ordering::SeqCst);
        let data = self.files.get(url).ok_or("404")?;
        Ok(Opened { total: data.len() as u64, resumed: true, body: Box::new(SlowBody { data: data[from as usize..].to_vec(), pos: 0, slow: self.slow }) })
    }
}

fn tmp(name: &str) -> PathBuf {
    // Plain letters and digits only: Windows refuses some characters in folder names (the CI caught
    // an earlier version that used the clock's debug text here).
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!("desk-{name}-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn bytes(seed: u8, n: usize) -> Vec<u8> {
    (0..n).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)).collect()
}

fn sha(data: &[u8], dir: &std::path::Path) -> String {
    let p = dir.join("sha.tmp");
    std::fs::write(&p, data).unwrap();
    let s = sha256_file(&p).unwrap();
    std::fs::remove_file(&p).unwrap();
    s
}

/// A small list: "brain" (2 parts + vision, pinned, General+Photos) and "coder" (Coding).
/// `bad_sha`: coder's checksum is wrong. Returns (desk, web data, root).
fn setup(name: &str, slow: Option<Duration>, bad_sha: bool) -> (ModelsDesk, PathBuf) {
    let root = tmp(name);
    let commit = "a".repeat(40);
    let files = [
        ("brain", "Q2/brain-00001-of-00002.gguf", bytes(1, 300_000)),
        ("brain", "Q2/brain-00002-of-00002.gguf", bytes(2, 200_000)),
        ("brain", "mmproj-brain.gguf", bytes(3, 50_000)),
        ("coder", "coder.gguf", bytes(4, 400_000)),
    ];
    let mut web = HashMap::new();
    let mut entries: HashMap<&str, Vec<String>> = HashMap::new();
    for (id, path, data) in &files {
        let mut s = sha(data, &root);
        if bad_sha && *id == "coder" { s = "0".repeat(64); }
        web.insert(format!("https://huggingface.co/o/{id}/resolve/{commit}/{path}"), data.clone());
        entries.entry(id).or_default().push(format!(r#"{{"path":"{path}","size":{},"sha256":"{s}"}}"#, data.len()));
    }
    let model = |id: &str, jobs: &str, pinned: bool| format!(
        r#"{{"id":"{id}","name":"{id} name","jobs":[{jobs}],"pinned":{pinned},"repo":"o/{id}","commit":"{commit}","licence":"Apache-2.0","licence_note":["ok","تمام"],"files":[{}]}}"#,
        entries[id].join(","));
    let text = format!(r#"{{"models":[{},{}]}}"#, model("brain", r#""General","Photos""#, true), model("coder", r#""Coding""#, false));
    let list = catalog::parse(&text).unwrap();
    let fake = FakeWeb { files: web, slow, opens: AtomicUsize::new(0) };
    let mut desk = ModelsDesk::new(list, root.join("downloads"), root.join("models"), Arc::new(fake));
    desk.pause = Duration::ZERO;
    desk.free = Arc::new(|_| Some(u64::MAX / 2));
    (desk, root)
}

fn wait(desk: &ModelsDesk, id: &str) -> Dl {
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        let d = desk.download_state(id).unwrap();
        if !d.running { return d; }
        assert!(Instant::now() < end, "download never finished: {d:?} {:?}", desk.view(&[], 96 * 1024, 4096).log);
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn kinds(desk: &ModelsDesk) -> Vec<&'static str> {
    desk.view(&[], 96 * 1024, 4096).log.iter().map(|l| l.kind).collect()
}

fn arrived_counter() -> (Arc<Mutex<Vec<String>>>, Arrived) {
    let got = Arc::new(Mutex::new(Vec::new()));
    let g = got.clone();
    (got, Arc::new(move |id: &str| g.lock().unwrap().push(id.to_string())))
}

#[test]
fn download_moves_in_and_restarts_engine() {
    let (desk, root) = setup("ok", None, false);
    let v = desk.view(&[], 96 * 1024, 4096);
    assert_eq!(v.items.iter().map(|i| i.state).collect::<Vec<_>>(), vec!["missing", "missing"]);
    let general = v.plans.iter().find(|p| p.job == "General").unwrap();
    assert_eq!((general.model.clone(), general.error, general.suggest.clone()), (None, "nothing_downloaded", None));
    let (got, arrived) = arrived_counter();
    desk.start_download("brain", arrived).unwrap();
    let d = wait(&desk, "brain");
    assert_eq!(d.error, None);
    assert_eq!(*got.lock().unwrap(), vec!["brain".to_string()]);
    // In place, all three files, nothing left in downloads.
    assert!(catalog::is_installed(&desk.catalog[0], &root.join("models")));
    assert!(!root.join("downloads/brain").exists());
    let v = desk.view(&[], 96 * 1024, 4096);
    assert_eq!(v.items[0].state, "installed");
    assert_eq!(v.items[1].state, "missing");
    // Coding now falls back to the Brain and suggests the coder (asked first on the screen).
    let coding = v.plans.iter().find(|p| p.job == "Coding").unwrap();
    assert_eq!((coding.model.as_deref(), coding.why, coding.suggest.as_deref()), (Some("brain"), "fallback", Some("coder")));
    assert_eq!(kinds(&desk), vec!["download_started", "arrived", "engine_restarted"]);
    // A second start is refused: it is already there.
    let (_, again) = arrived_counter();
    assert_eq!(desk.start_download("brain", again), Err("already_installed"));
    // The engine's word wins for the state.
    let v = desk.view(&[("brain".into(), "loaded", Some(1))], 96 * 1024, 4096);
    assert_eq!(v.items[0].state, "loaded");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn no_space_is_refused_before_any_byte() {
    let (mut desk, root) = setup("space", None, false);
    desk.free = Arc::new(|_| Some(1024)); // far less than the file + the 2 GB margin
    let (got, arrived) = arrived_counter();
    assert_eq!(desk.start_download("coder", arrived), Err("no_space"));
    assert!(got.lock().unwrap().is_empty());
    assert!(!root.join("downloads/coder").exists());
    let v = desk.view(&[], 96 * 1024, 4096);
    assert_eq!((v.items[1].state, v.items[1].error.as_str()), ("failed", "no_space"));
    assert_eq!(kinds(&desk), vec!["download_failed"]);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn wrong_checksum_fails_and_nothing_moves_in() {
    let (desk, root) = setup("sha", None, true);
    let (got, arrived) = arrived_counter();
    desk.start_download("coder", arrived).unwrap();
    let d = wait(&desk, "coder");
    assert_eq!(d.error.as_deref(), Some("checksum"));
    assert!(got.lock().unwrap().is_empty());
    assert!(!root.join("models/coder").exists());
    assert_eq!(desk.view(&[], 96 * 1024, 4096).items[1].state, "failed");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn pause_keeps_the_part_and_resume_finishes() {
    let (desk, root) = setup("pause", Some(Duration::from_millis(2)), false);
    let (got, arrived) = arrived_counter();
    desk.start_download("coder", arrived.clone()).unwrap();
    assert_eq!(desk.start_download("coder", arrived.clone()), Err("already_running"));
    // wait for some bytes, then pause
    let end = Instant::now() + Duration::from_secs(10);
    while desk.download_state("coder").unwrap().have < 40_000 { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(2)); }
    assert!(desk.pause_download("coder"));
    let d = wait(&desk, "coder");
    assert_eq!(d.error, None);
    let part = desk.partial_bytes("coder");
    assert!((40_000..400_000).contains(&part), "{part}");
    let v = desk.view(&[], 96 * 1024, 4096);
    assert_eq!(v.items[1].state, "paused");
    assert!(got.lock().unwrap().is_empty());
    // resume: it starts from the .part, not from zero
    desk.start_download("coder", arrived).unwrap();
    let d = wait(&desk, "coder");
    assert_eq!(d.error, None);
    assert_eq!(*got.lock().unwrap(), vec!["coder".to_string()]);
    assert_eq!(desk.view(&[], 96 * 1024, 4096).items[1].state, "installed");
    let log = desk.view(&[], 96 * 1024, 4096).log;
    assert_eq!(log.iter().map(|l| l.kind).collect::<Vec<_>>(), vec!["download_started", "download_paused", "download_started", "arrived", "engine_restarted"]);
    assert!(log[2].detail.starts_with("resume:"), "{:?}", log[2]);
    assert!(!desk.pause_download("brain")); // nothing running for it
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn manual_pick_wins_and_is_logged() {
    let (desk, root) = setup("pick", None, false);
    assert_eq!(desk.pick(Some("nope".into())), Err("unknown_model"));
    let (_, arrived) = arrived_counter();
    desk.start_download("coder", arrived).unwrap();
    wait(&desk, "coder");
    desk.pick(Some("coder".into())).unwrap();
    desk.pick(Some("coder".into())).unwrap(); // same pick twice: logged once
    let v = desk.view(&[], 96 * 1024, 4096);
    assert_eq!(v.manual.as_deref(), Some("coder"));
    assert!(v.plans.iter().all(|p| p.model.as_deref() == Some("coder") && p.why == "manual"), "{:?}", v.plans);
    // Too small a budget: his pick is NOT swapped for another, the screen says why.
    let v = desk.view(&[], 0, 0); // the stand-in coder is 1 MB, so only 0 MB is too small
    assert!(v.plans.iter().all(|p| p.error == "manual_too_big"), "{:?}", v.plans);
    desk.pick(None).unwrap();
    let v = desk.view(&[], 96 * 1024, 4096);
    assert_eq!(v.manual, None);
    let coding = v.plans.iter().find(|p| p.job == "Coding").unwrap();
    assert_eq!((coding.model.as_deref(), coding.why), (Some("coder"), "best"));
    assert_eq!(kinds(&desk), vec!["download_started", "arrived", "engine_restarted", "picked", "automatic"]);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn log_keeps_the_last_200() {
    let (desk, root) = setup("log", None, false);
    for i in 0..450 { desk.pick(if i % 2 == 0 { Some("brain".into()) } else { None }).unwrap(); }
    let log = desk.view(&[], 96 * 1024, 4096).log;
    assert_eq!(log.len(), 200);
    assert_eq!(log.last().unwrap().kind, "automatic"); // the last pick (449, odd) went back to Automatic
    std::fs::remove_dir_all(root).unwrap();
}

/// Every combination of inputs to the one place that decides a model's state.
#[test]
fn state_rules_every_combination() {
    let dls = [None, Some(Dl { running: true, ..Default::default() }), Some(Dl { error: Some("network".into()), ..Default::default() }), Some(Dl::default())];
    for eng in [None, Some("loaded"), Some("loading"), Some("unloaded"), Some("failed")] {
        for inst in [false, true] {
            for d in &dls {
                for partial in [0u64, 5] {
                    let s = item_state(eng, inst, d.as_ref(), partial);
                    let want = match (eng, d) {
                        (Some("loaded"), _) => "loaded",
                        (Some("loading"), _) => "loading",
                        (_, Some(x)) if x.running => "downloading",
                        (_, Some(x)) if x.error.is_some() && !inst => "failed",
                        _ if inst => "installed",
                        _ if partial > 0 => "paused",
                        _ => "missing",
                    };
                    assert_eq!(s, want, "{eng:?} {inst} {d:?} {partial}");
                }
            }
        }
    }
    assert_eq!(eta(0, 100, 10), Some(10));
    assert_eq!(eta(95, 100, 10), Some(1));
    assert_eq!(eta(100, 100, 10), None);
    assert_eq!(eta(0, 100, 0), None);
}

/// Found by the Windows build: a download said "finished" before its model had arrived and the engine
/// had restarted. With a slow engine restart (300 ms) this failed every time before the fix.
#[test]
fn finished_means_arrived_and_engine_restarted() {
    let (desk, root) = setup("order", None, false);
    let arrived: Arrived = Arc::new(|_id: &str| std::thread::sleep(Duration::from_millis(300)));
    desk.start_download("coder", arrived).unwrap();
    let d = wait(&desk, "coder");
    assert_eq!(d.error, None);
    assert_eq!(kinds(&desk), vec!["download_started", "arrived", "engine_restarted"]);
    assert_eq!(desk.view(&[], 96 * 1024, 4096).items[1].state, "installed");
    std::fs::remove_dir_all(root).unwrap();
}

/// R-U3: "Answer with the big brain instead" picks the brain for ONE question; the chat's own pick
/// and the automatic choice come back after it. No brain installed = no offer.
#[test]
fn brain_and_one_question_pick() {
    let (desk, root) = setup("once", None, false);
    let (_, arrived) = arrived_counter();
    desk.start_download("coder", arrived.clone()).unwrap();
    wait(&desk, "coder");
    assert_eq!(desk.brain(), None, "the brain is not downloaded yet, so nothing to offer");
    desk.start_download("brain", arrived).unwrap();
    wait(&desk, "brain");
    assert_eq!(desk.brain().as_deref(), Some("brain"));
    let coding = |v: superapp_desktop_lib::models::ViewOut| { let p = v.plans.into_iter().find(|p| p.job == "Coding").unwrap(); (p.model, p.why) };
    assert_eq!(coding(desk.view(&[], 96 * 1024, 4096)), (Some("coder".into()), "best"));
    assert_eq!(coding(desk.view_for(&[], 96 * 1024, 4096, Some("brain"))), (Some("brain".into()), "manual"));
    // the one-question pick beats the chat's pick, and leaves it as it was
    desk.pick(Some("coder".into())).unwrap();
    assert_eq!(coding(desk.view_for(&[], 96 * 1024, 4096, Some("brain"))).0.as_deref(), Some("brain"));
    assert_eq!(desk.view(&[], 96 * 1024, 4096).manual.as_deref(), Some("coder"));
    std::fs::remove_dir_all(root).unwrap();
}

/// W-U4: the wizard's queue fetches one model after the other through the same desk (resume + checks),
/// in the order given, and stops at the first failure (nothing after it starts).
#[test]
fn wizard_queue_one_after_the_other() {
    use superapp_desktop_lib::wizard::run_queue;
    let (desk, root) = setup("wq", None, false);
    let (got, arrived) = arrived_counter();
    let ids = vec!["coder".to_string(), "brain".to_string()];
    let never = || false;
    let r = run_queue(&ids, &mut |id| desk.start_download(id, arrived.clone()).map_err(String::from),
        &mut |id| desk.download_state(id).map_or((false, None), |d| (d.running, d.error)), &never, Duration::from_millis(5));
    assert_eq!(r, Ok(ids.clone()));
    assert_eq!(*got.lock().unwrap(), ids, "the first one arrived before the second started");
    // Again: both already there, nothing downloads.
    let r = run_queue(&ids, &mut |id| desk.start_download(id, arrived.clone()).map_err(String::from),
        &mut |id| desk.download_state(id).map_or((false, None), |d| (d.running, d.error)), &never, Duration::from_millis(5));
    assert_eq!(r, Ok(ids.clone()));
    assert_eq!(got.lock().unwrap().len(), 2);
    std::fs::remove_dir_all(root).unwrap();

    // A wrong checksum on the first: the queue stops there and the brain never starts.
    let (desk, root) = setup("wqbad", None, true);
    let (got, arrived) = arrived_counter();
    let r = run_queue(&ids, &mut |id| desk.start_download(id, arrived.clone()).map_err(String::from),
        &mut |id| desk.download_state(id).map_or((false, None), |d| (d.running, d.error)), &never, Duration::from_millis(5));
    assert_eq!(r, Err(("coder".to_string(), "checksum".to_string())));
    assert!(got.lock().unwrap().is_empty());
    assert!(desk.download_state("brain").is_none(), "nothing after a failure starts");
    std::fs::remove_dir_all(root).unwrap();

    // Stop pressed: the queue ends and the slow download can be paused (it resumes later).
    let (desk, root) = setup("wqstop", Some(Duration::from_millis(2)), false);
    let (_, arrived) = arrived_counter();
    let stop = std::sync::atomic::AtomicBool::new(false);
    let mut polls = 0;
    let r = run_queue(&ids, &mut |id| desk.start_download(id, arrived.clone()).map_err(String::from),
        &mut |id| { polls += 1; if polls == 3 { stop.store(true, Ordering::SeqCst); } desk.download_state(id).map_or((false, None), |d| (d.running, d.error)) },
        &|| stop.load(Ordering::SeqCst), Duration::from_millis(5));
    assert_eq!(r, Ok(vec![]));
    assert!(desk.pause_download("coder"));
    let d = wait(&desk, "coder");
    assert!(d.error.is_none() && d.have < d.total, "paused part-way, the part kept");
    assert!(desk.download_state("brain").is_none());
    std::fs::remove_dir_all(root).unwrap();
}

/// B3 on the PX13 (2026-12-07): the list changed the brain's files (2-bit → 3.5-bit). An older brain in
/// the models folder and a half download of its old files must not block the new one: both are moved to
/// `old_models/`, never deleted, and "What the app decided" says so with their size.
#[test]
fn older_version_is_kept_aside_not_deleted() {
    let (desk, root) = setup("old", None, false);
    let (md, dl) = (root.join("models"), root.join("downloads"));
    std::fs::create_dir_all(md.join("brain")).unwrap();
    std::fs::write(md.join("brain/brain-Q2_0-00001-of-00002.gguf"), bytes(9, 3 * 1024 * 1024)).unwrap();
    std::fs::create_dir_all(dl.join("brain")).unwrap();
    std::fs::write(dl.join("brain/brain-Q2_0-00002-of-00002.gguf.part"), bytes(8, 2 * 1024 * 1024)).unwrap();
    // the old brain is not counted as installed, nor its half file as progress
    let v = desk.view(&[], 96 * 1024, 4096);
    assert_eq!(v.items[0].state, "missing");
    let (got, arrived) = arrived_counter();
    desk.start_download("brain", arrived).unwrap();
    let d = wait(&desk, "brain");
    assert_eq!(d.error, None, "{:?}", desk.view(&[], 96 * 1024, 4096).log);
    assert_eq!(*got.lock().unwrap(), vec!["brain".to_string()]);
    assert!(catalog::is_installed(&desk.catalog[0], &md));
    let log = desk.view(&[], 96 * 1024, 4096).log;
    assert_eq!(log.iter().map(|l| l.kind).collect::<Vec<_>>(), vec!["old_kept", "download_started", "old_kept", "arrived", "engine_restarted"]);
    assert_eq!((log[0].detail.as_str(), log[2].detail.as_str()), ("2", "3"));
    // both old files still exist, each in its own kept folder, byte for byte
    let old = root.join("old_models");
    let mut kept: Vec<(String, u64)> = vec![];
    for f in std::fs::read_dir(&old).unwrap().flatten() {
        for e in walk(&f.path()) { kept.push((e.file_name().unwrap().to_string_lossy().to_string(), std::fs::metadata(&e).unwrap().len())); }
    }
    kept.sort();
    assert_eq!(kept, vec![("brain-Q2_0-00001-of-00002.gguf".into(), 3 * 1024 * 1024), ("brain-Q2_0-00002-of-00002.gguf.part".into(), 2 * 1024 * 1024)]);
    // the engine never sees them: they are beside the models folder, not in it
    assert!(!old.starts_with(&md));
    std::fs::remove_dir_all(root).unwrap();
}

fn walk(p: &std::path::Path) -> Vec<PathBuf> {
    if p.is_dir() { std::fs::read_dir(p).unwrap().flatten().flat_map(|e| walk(&e.path())).collect() } else { vec![p.to_path_buf()] }
}
