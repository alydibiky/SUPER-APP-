//! Safe model downloads: resume after a dropped connection, refuse a wrong-size file, and use the
//! file only after its SHA-256 matches. Code decides; nothing is used half-downloaded.
//!
//! How it works (like a careful courier):
//! 1. Bytes go into `<name>.part`, never into the real file name.
//! 2. If the connection drops, the next try asks the server for the rest (an HTTP "Range"), so a
//!    60 GB model does not start again from zero.
//! 3. When every byte is there, the whole file is checked against its SHA-256. Only then is
//!    `<name>.part` renamed to `<name>` (one step, so the real name never points at a half file).
//! 4. A wrong checksum deletes the `.part` (it is broken) and reports it; a wrong size stops at once.

use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// What one request to the server gave back.
pub struct Opened {
    /// The full size of the file, as the server says.
    pub total: u64,
    /// True if the server sent the rest from the asked byte; false if it sent the whole file.
    pub resumed: bool,
    pub body: Box<dyn Read + Send>,
}

/// Something that can open a file from a byte offset: the real web (`Web`) or a test stand-in.
pub trait Fetch {
    fn open(&self, url: &str, from: u64) -> Result<Opened, String>;
}

#[derive(Debug, Clone)]
pub struct Job {
    pub url: String,
    pub dest: PathBuf,
    /// Expected size in bytes (from the model list; Hugging Face gives it).
    pub size: u64,
    /// Expected SHA-256, 64 hex characters (Hugging Face gives it for every model file).
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DlError {
    /// The server says the file has another size: probably another file. Nothing kept.
    SizeMismatch { expected: u64, server: u64 },
    /// All bytes arrived but the checksum is wrong: the `.part` is deleted.
    ChecksumMismatch { expected: String, got: String },
    /// Too many failed tries in a row without any progress.
    Network(String),
    /// Ali pressed Pause/Cancel. The `.part` is kept, so the next start resumes.
    Cancelled { have: u64 },
    /// Not enough free disk space for the rest of the file (plus a safety margin).
    NoSpace { need: u64, free: u64 },
    /// The job itself is wrong (bad checksum text, size 0).
    BadJob(String),
    Disk(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Done {
    /// Downloaded (or resumed) and checked.
    Downloaded { resumed_from: u64 },
    /// The file was already there and its checksum matched: nothing downloaded.
    AlreadyThere,
}

/// Keep at least this much disk free after the download (Windows needs room too).
pub const DISK_MARGIN: u64 = 2 * 1024 * 1024 * 1024;
/// Tries in a row without any new byte before giving up.
pub const MAX_FAILS_IN_A_ROW: u32 = 8;
const CHUNK: usize = 1 << 20;

pub fn part_path(dest: &Path) -> PathBuf {
    let mut p = dest.as_os_str().to_owned();
    p.push(".part");
    PathBuf::from(p)
}

/// How many bytes still to fetch, and whether they fit: free space must cover them plus the margin.
pub fn space_check(size: u64, have: u64, free: u64) -> Result<(), DlError> {
    let need = size.saturating_sub(have).saturating_add(DISK_MARGIN);
    if free < need { Err(DlError::NoSpace { need, free }) } else { Ok(()) }
}

pub fn sha256_file(path: &Path) -> Result<String, DlError> {
    let mut f = File::open(path).map_err(|e| DlError::Disk(e.to_string()))?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = f.read(&mut buf).map_err(|e| DlError::Disk(e.to_string()))?;
        if n == 0 { break; }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn valid_sha(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Download `job` with `fetch`. `free_space` is the disk's free bytes (None = don't check).
/// `progress(have, total)` is called as bytes arrive. `cancel` stops it, keeping the `.part`.
/// `pause` is how long to wait after a failed try (tests pass zero).
pub fn download(
    job: &Job,
    fetch: &dyn Fetch,
    free_space: Option<u64>,
    cancel: &AtomicBool,
    pause: Duration,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<Done, DlError> {
    let want = job.sha256.to_ascii_lowercase();
    if !valid_sha(&want) { return Err(DlError::BadJob(format!("checksum must be 64 hex characters: {:?}", job.sha256))); }
    if job.size == 0 { return Err(DlError::BadJob("size 0".into())); }
    // Already there and correct? Then nothing to do. (A wrong file there is never trusted or deleted:
    // it is downloaded again next to it and replaces it only once checked.)
    if job.dest.is_file() && fs::metadata(&job.dest).map(|m| m.len()).ok() == Some(job.size) && sha256_file(&job.dest)? == want {
        return Ok(Done::AlreadyThere);
    }
    let part = part_path(&job.dest);
    let mut have = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if have > job.size {
        // A .part longer than the file can't be right: start again.
        fs::remove_file(&part).map_err(|e| DlError::Disk(e.to_string()))?;
        have = 0;
    }
    let resumed_from = have;
    if let Some(free) = free_space { space_check(job.size, have, free)?; }
    let mut fails = 0u32;
    let mut last_err = String::new();
    while have < job.size {
        if cancel.load(Ordering::SeqCst) { return Err(DlError::Cancelled { have }); }
        if fails >= MAX_FAILS_IN_A_ROW { return Err(DlError::Network(last_err)); }
        let opened = match fetch.open(&job.url, have) {
            Ok(o) => o,
            Err(e) => { fails += 1; last_err = e; std::thread::sleep(pause); continue; }
        };
        if opened.total != job.size {
            return Err(DlError::SizeMismatch { expected: job.size, server: opened.total });
        }
        if have > 0 && !opened.resumed {
            have = 0; // the server sent the whole file again: overwrite from the start
        }
        let mut out = OpenOptions::new().create(true).write(true).truncate(false).open(&part).map_err(|e| DlError::Disk(e.to_string()))?;
        out.set_len(have).map_err(|e| DlError::Disk(e.to_string()))?; // drop anything after `have`
        use std::io::Seek;
        out.seek(std::io::SeekFrom::Start(have)).map_err(|e| DlError::Disk(e.to_string()))?;
        let mut body = opened.body;
        let mut buf = vec![0u8; CHUNK];
        let before = have;
        loop {
            if cancel.load(Ordering::SeqCst) {
                out.flush().map_err(|e| DlError::Disk(e.to_string()))?;
                return Err(DlError::Cancelled { have });
            }
            match body.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    // Never write past the expected size, even if a server sends more.
                    let n = n.min((job.size - have) as usize);
                    out.write_all(&buf[..n]).map_err(|e| DlError::Disk(e.to_string()))?;
                    have += n as u64;
                    progress(have, job.size);
                    if have == job.size { break; }
                }
                Err(e) => { last_err = e.to_string(); break; }
            }
        }
        out.flush().map_err(|e| DlError::Disk(e.to_string()))?;
        out.sync_all().map_err(|e| DlError::Disk(e.to_string()))?;
        if have < job.size {
            if have > before { fails = 0; } else { fails += 1; }
            if last_err.is_empty() { last_err = "connection closed early".into(); }
            std::thread::sleep(pause);
        }
    }
    let got = sha256_file(&part)?;
    if got != want {
        let _ = fs::remove_file(&part);
        return Err(DlError::ChecksumMismatch { expected: want, got });
    }
    fs::rename(&part, &job.dest).map_err(|e| DlError::Disk(e.to_string()))?;
    Ok(Done::Downloaded { resumed_from })
}

/// The real web: HTTPS with redirects (Hugging Face sends files from its download servers).
pub struct Web {
    agent: ureq::Agent,
}

impl Default for Web {
    fn default() -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_recv_body(Some(Duration::from_secs(60))) // per read: a stalled connection is retried
            .http_status_as_error(false)
            .user_agent("SuperApp-downloader")
            .build();
        Web { agent: config.into() }
    }
}

/// "bytes 100-999/5000" → (100, 5000)
pub fn content_range(v: &str) -> Option<(u64, u64)> {
    let (range, total) = v.trim().strip_prefix("bytes ")?.rsplit_once('/')?;
    Some((range.split_once('-')?.0.trim().parse().ok()?, total.trim().parse().ok()?))
}

impl Fetch for Web {
    fn open(&self, url: &str, from: u64) -> Result<Opened, String> {
        let mut req = self.agent.get(url).header("Accept-Encoding", "identity");
        if from > 0 { req = req.header("Range", &format!("bytes={from}-")); }
        let resp = req.call().map_err(|e| e.to_string())?;
        let status = resp.status().as_u16();
        let header = |k: &str| resp.headers().get(k).and_then(|v| v.to_str().ok()).map(str::to_string);
        let (total, resumed) = match status {
            206 => {
                let (start, total) = header("content-range").as_deref().and_then(content_range).ok_or("206 without a size")?;
                if start != from { return Err(format!("asked from byte {from}, server sent from {start}")); }
                (total, true)
            }
            200 => (header("content-length").and_then(|v| v.parse().ok()).ok_or("no Content-Length")?, false),
            s => return Err(format!("server answered {s}")),
        };
        Ok(Opened { total, resumed, body: Box::new(resp.into_body().into_reader()) })
    }
}

/// Free bytes on the disk that holds `path` (or its nearest existing parent). Windows: the system's
/// own number for this user (quotas included). Elsewhere: unknown (None), so no check is made.
#[cfg(windows)]
pub fn free_space(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let mut p = path;
    while !p.exists() {
        p = p.parent()?;
    }
    let wide: Vec<u16> = p.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut free: u64 = 0;
    // SAFETY: `wide` is a NUL-terminated UTF-16 path that lives for the call; the out pointer is valid.
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
    if ok != 0 { Some(free) } else { None }
}

#[cfg(not(windows))]
pub fn free_space(_path: &Path) -> Option<u64> {
    None
}

/// IN3 (wizard: "which drive holds the models?"): the laptop's own fixed drives (C:\, D:\ …) with their free bytes.
/// USB sticks, network and CD drives are left out: 114 GB of models must not sit on a drive that can be pulled out.
#[cfg(windows)]
pub fn fixed_drives() -> Vec<(std::path::PathBuf, Option<u64>)> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
    const DRIVE_FIXED: u32 = 3;
    (b'C'..=b'Z').filter_map(|c| {
        let root = std::path::PathBuf::from(format!("{}:\\", c as char));
        let wide: Vec<u16> = root.as_os_str().encode_wide().chain(Some(0)).collect();
        // SAFETY: `wide` is a NUL-terminated UTF-16 path that lives for the call.
        (unsafe { GetDriveTypeW(wide.as_ptr()) } == DRIVE_FIXED).then(|| { let f = free_space(&root); (root, f) })
    }).collect()
}

/// Elsewhere (Linux / tests): only the drive the app's folder is on, as one choice.
#[cfg(not(windows))]
pub fn fixed_drives() -> Vec<(std::path::PathBuf, Option<u64>)> {
    vec![(std::path::PathBuf::from("/"), None)]
}
