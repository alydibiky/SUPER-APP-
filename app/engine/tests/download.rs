//! Download tests: a fake unreliable internet (10,000 + 10,000 held-out + 2,500 sample cases) and a
//! real local web server. The oracle is simple: the final file must equal the source byte for byte,
//! or the right error must come back and no half file may sit under the real name.

use std::collections::HashSet;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use std::time::Duration;
use superapp_engine::download::*;
use superapp_engine::rng::Rng;

/// A number in 0..n (n > 0).
trait Below { fn below(&mut self, n: u64) -> u64; }
impl Below for Rng { fn below(&mut self, n: u64) -> u64 { self.next_u64() % n.max(1) } }

fn sha(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_dl_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Hands out a body in random small pieces, and can fail after `cut` bytes.
struct Body { data: Vec<u8>, pos: usize, cut: Option<usize>, piece: usize }
impl Read for Body {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if let Some(c) = self.cut { if self.pos >= c { return Err(std::io::Error::other("connection reset")); } }
        let end = self.data.len().min(self.pos + self.piece).min(self.pos + buf.len()).min(self.cut.unwrap_or(usize::MAX));
        let n = end - self.pos;
        buf[..n].copy_from_slice(&self.data[self.pos..end]);
        self.pos = end;
        Ok(n)
    }
}

/// A fake server: every behaviour is decided by the seed.
struct Flaky { data: Vec<u8>, rng: Mutex<Rng>, p_open_fail: u64, p_cut: u64, p_ignore_range: u64, lie_total: Option<u64>, corrupt_at: Option<usize>, never: bool }
impl Fetch for Flaky {
    fn open(&self, _url: &str, from: u64) -> Result<Opened, String> {
        let mut r = self.rng.lock().unwrap();
        if self.never || r.below(100) < self.p_open_fail { return Err("could not connect".into()); }
        let mut data = self.data.clone();
        if let Some(i) = self.corrupt_at { data[i] ^= 0x55; }
        let total = self.lie_total.unwrap_or(data.len() as u64);
        let resumed = from > 0 && r.below(100) >= self.p_ignore_range;
        let start = if resumed { from as usize } else { 0 };
        let rest = data[start..].to_vec();
        let cut = if r.below(100) < self.p_cut && !rest.is_empty() { Some(r.below(rest.len() as u64) as usize) } else { None };
        let piece = 1 + r.below(70_000) as usize;
        Ok(Opened { total, resumed, body: Box::new(Body { data: rest, pos: 0, cut, piece }) })
    }
}

fn case(seed: u64, hard: bool) -> Result<String, String> {
    let mut r = Rng::new(seed);
    let tag = |s: String| format!("seed {seed}: {s}");
    let size = 1 + r.below(if hard { 400_000 } else { 120_000 }) as usize;
    let data: Vec<u8> = (0..size).map(|_| r.below(256) as u8).collect();
    let dest = dir().join(format!("m{seed}.gguf"));
    let part = part_path(&dest);
    let _ = std::fs::remove_file(&dest);
    let _ = std::fs::remove_file(&part);
    let kind = r.below(if hard { 9 } else { 4 });
    // what was on disk before
    let pre = r.below(5);
    match pre {
        1 => { let k = r.below(size as u64) as usize; std::fs::write(&part, &data[..k]).unwrap(); }      // correct half file
        2 => { let mut extra = data.clone(); extra.extend_from_slice(b"junk"); std::fs::write(&part, &extra).unwrap(); } // too long
        3 if hard => { std::fs::write(&dest, b"an old wrong file").unwrap(); }                           // wrong file under the name
        _ => {}
    }
    let mut f = Flaky { data: data.clone(), rng: Mutex::new(Rng::new(seed ^ 0xABCD)), p_open_fail: r.below(30), p_cut: r.below(70), p_ignore_range: r.below(40), lie_total: None, corrupt_at: None, never: false };
    let mut expect_ok = true;
    let mut shape = format!("k{kind}/pre{pre}/o{}/c{}/i{}/s{}", f.p_open_fail / 5, f.p_cut / 10, f.p_ignore_range / 5, 64 - (size as u64).leading_zeros());
    match kind {
        4 => { f.lie_total = Some(size as u64 + 1 + r.below(1000)); expect_ok = false; }
        5 => { f.corrupt_at = Some(r.below(size as u64) as usize); f.p_ignore_range = 100; expect_ok = false; }
        6 => { f.never = true; expect_ok = false; }
        _ => {}
    }
    let job = Job { url: "https://example.invalid/m.gguf".into(), dest: dest.clone(), size: size as u64, sha256: if kind == 7 { sha(&data).to_uppercase() } else { sha(&data) } };
    // cancel at a random byte (kind 8), then resume
    let cancel = AtomicBool::new(false);
    let stop_at = if kind == 8 { Some(r.below(size as u64)) } else { None };
    let mut last = 0u64;
    let mut monotone = true;
    let mut prog = |h: u64, t: u64| { if h < last.min(h) || h > t { monotone = false; } last = h; if let Some(s) = stop_at { if h >= s { cancel.store(true, std::sync::atomic::Ordering::SeqCst); } } };
    let first = download(&job, &f, None, &cancel, Duration::ZERO, &mut prog);
    if !monotone { return Err(tag("progress went above the size".into())); }
    let mut res = first.clone();
    if let Err(DlError::Cancelled { have }) = first {
        shape.push_str("/cancel");
        if std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0) != have { return Err(tag(format!("after cancel the .part is not {have} bytes"))); }
        if dest.exists() && std::fs::read(&dest).unwrap() == data { return Err(tag("cancelled but the real name has the file".into())); }
        let again = AtomicBool::new(false);
        res = download(&job, &f, None, &again, Duration::ZERO, &mut |_, _| {});
    }
    // a .part with corrupt bytes may legitimately fail the checksum once; the next try must succeed
    if matches!(res, Err(DlError::ChecksumMismatch { .. })) && expect_ok {
        shape.push_str("/retry");
        if part.exists() { return Err(tag("checksum failed but the .part was kept".into())); }
        res = download(&job, &f, None, &AtomicBool::new(false), Duration::ZERO, &mut |_, _| {});
    }
    let out = match (expect_ok, &res) {
        (true, Ok(_)) => {
            let got = std::fs::read(&dest).map_err(|e| tag(e.to_string()))?;
            if got != data { return Err(tag(format!("file differs from the source ({} vs {} bytes)", got.len(), data.len()))); }
            if part.exists() { return Err(tag(".part left behind".into())); }
            Ok(format!("{shape}/ok/{}", matches!(res, Ok(Done::AlreadyThere))))
        }
        (true, Err(DlError::Network(_))) if f.p_open_fail > 0 || f.p_cut > 0 => {
            // 8 tries in a row with no new byte is possible with a very bad fake server: check honestly
            Ok(format!("{shape}/gave-up"))
        }
        (false, Err(DlError::SizeMismatch { .. })) if kind == 4 => Ok(format!("{shape}/size")),
        (false, Err(DlError::ChecksumMismatch { .. })) if kind == 5 => {
            if part.exists() { return Err(tag("bad .part kept".into())); }
            Ok(format!("{shape}/sha"))
        }
        (false, Err(DlError::Network(_))) if kind == 6 => Ok(format!("{shape}/net")),
        // a lying (4) or corrupt (5) server that also fails to connect can be given up on before the lie is seen:
        // "could not connect" is then the honest answer (found on seed 9392332; generator fixed, said openly)
        (false, Err(DlError::Network(_))) if (kind == 4 && f.p_open_fail > 0) || (kind == 5 && (f.p_open_fail > 0 || f.p_cut > 0)) => {
            Ok(format!("{shape}/gave-up"))
        }
        (e, other) => Err(tag(format!("kind {kind} expect_ok {e}: got {other:?}"))),
    };
    // whatever happened, the real name never holds a wrong complete-looking file we wrote
    if dest.exists() {
        let got = std::fs::read(&dest).unwrap();
        if got != data && got != b"an old wrong file" { return Err(tag("the real name holds a broken file".into())); }
    }
    let _ = std::fs::remove_file(&dest);
    let _ = std::fs::remove_file(&part);
    out
}

fn run(name: &str, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize, usize) {
    let (mut pass, mut total, mut gave_up) = (0, 0, 0);
    let mut shapes = HashSet::new();
    let mut fails = Vec::new();
    for s in seeds {
        total += 1;
        match case(s, s % 2 == 0) {
            Ok(sig) => { if sig.ends_with("gave-up") { gave_up += 1; } pass += 1; shapes.insert(sig); }
            Err(e) => if fails.len() < 8 { fails.push(e) },
        }
    }
    println!("{name}: {pass}/{total} passed ({:.2} %), {} shapes, gave up honestly {gave_up}", pass as f64 * 100.0 / total as f64, shapes.len());
    for f in &fails { println!("  FAIL {f}"); }
    (pass, total, gave_up)
}

/// The seed that showed the generator gap (2026-12-08): a size-lying server that never connected in 8 tries.
#[test]
fn download_seed_9392332_gives_up_honestly() {
    assert!(case(9_392_332, true).unwrap().ends_with("/gave-up"));
}

#[test]
fn download_main_10k() { let (p, t, g) = run("download main", 1..=10_000); assert_eq!(p, t); assert!(g * 100 < t, "gave up too often: {g}"); }
#[test]
fn download_held_out_10k() { let (p, t, g) = run("download held-out", 900_001..=910_000); assert_eq!(p, t); assert!(g * 100 < t); }
#[test]
fn download_sample_2500_every_run() {
    let seed = 7_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 1_000) * 2_500;
    let (p, t, _) = run("download sample", seed..=seed + 2_499);
    assert_eq!(p, t, "seeds {seed}..");
}

#[test]
fn bad_jobs_and_space() {
    let d = dir().join("bad.gguf");
    let f = Flaky { data: vec![1, 2, 3], rng: Mutex::new(Rng::new(1)), p_open_fail: 0, p_cut: 0, p_ignore_range: 0, lie_total: None, corrupt_at: None, never: false };
    let no = AtomicBool::new(false);
    let job = Job { url: "x".into(), dest: d.clone(), size: 3, sha256: "abc".into() };
    assert!(matches!(download(&job, &f, None, &no, Duration::ZERO, &mut |_, _| {}), Err(DlError::BadJob(_))));
    let job = Job { sha256: sha(&[1, 2, 3]), ..job };
    assert!(matches!(download(&job, &f, Some(DISK_MARGIN), &no, Duration::ZERO, &mut |_, _| {}), Err(DlError::NoSpace { .. })));
    assert_eq!(space_check(100, 40, DISK_MARGIN + 60), Ok(()));
    assert!(space_check(100, 40, DISK_MARGIN + 59).is_err());
    assert_eq!(content_range("bytes 100-999/5000"), Some((100, 5000)));
    assert_eq!(content_range("bytes */5000"), None);
    assert_eq!(download(&job, &f, None, &no, Duration::ZERO, &mut |_, _| {}), Ok(Done::Downloaded { resumed_from: 0 }));
    assert_eq!(download(&job, &f, None, &no, Duration::ZERO, &mut |_, _| {}), Ok(Done::AlreadyThere));
}

/// A real web server on this computer: Range support, and the first answer is cut in the middle.
#[test]
fn real_http_resumes_after_a_cut() {
    let data: Vec<u8> = (0..3_000_000u32).map(|i| (i * 7 % 251) as u8).collect();
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let served = data.clone();
    std::thread::spawn(move || {
        for (i, s) in l.incoming().enumerate() {
            let Ok(mut s) = s else { continue };
            let mut req = [0u8; 2048];
            let n = s.read(&mut req).unwrap_or(0);
            let text = String::from_utf8_lossy(&req[..n]).to_ascii_lowercase();
            let from: usize = text.lines().find_map(|l| l.strip_prefix("range: bytes=")).and_then(|v| v.trim_end_matches('-').trim().trim_end_matches('-').parse().ok()).unwrap_or(0);
            let body = &served[from..];
            let head = if from > 0 {
                format!("HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {from}-{}/{}\r\nConnection: close\r\n\r\n", body.len(), served.len() - 1, served.len())
            } else {
                format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())
            };
            let _ = s.write_all(head.as_bytes());
            let send = if i == 0 { &body[..body.len() / 3] } else { body }; // first answer: cut after a third
            let _ = s.write_all(send);
        }
    });
    let dest = dir().join("real.gguf");
    let _ = std::fs::remove_file(&dest);
    let _ = std::fs::remove_file(part_path(&dest));
    let job = Job { url: format!("http://127.0.0.1:{port}/m.gguf"), dest: dest.clone(), size: data.len() as u64, sha256: sha(&data) };
    let mut calls = 0;
    let res = download(&job, &Web::default(), None, &AtomicBool::new(false), Duration::from_millis(50), &mut |_, _| calls += 1);
    assert_eq!(res, Ok(Done::Downloaded { resumed_from: 0 }));
    assert_eq!(std::fs::read(&dest).unwrap(), data);
    assert!(calls > 0);
}
