//! DOC-U4 (Ali's tick 2026-12-06): LibreOffice draws Word pages so the app can check them and show them
//! as pictures, like Claude does. LibreOffice is free (MPL-2.0), used unchanged as a separate program.
//!
//! Nothing is downloaded without Ali's tap ("Get it" → he sees the size and licence → "Download").
//! The steps, each checked by code:
//!  1. `offer`: read the size and SHA-256 that The Document Foundation publishes next to the installer
//!     (`<file>.meta4`, else `<file>.sha256`). A pinned checksum could not be read from the developer's
//!     machine, so it is read on Ali's laptop, from LibreOffice's own server, over HTTPS.
//!  2. `get`: the engine's downloader (resume, size check, SHA-256 check before use).
//!  3. Windows: the installer must carry a valid signature from The Document Foundation.
//!  4. It is unpacked (not installed) into the app's own folder (`<data>/tools/libreoffice`), so it doesn't
//!     change Windows; the old copy is replaced only after the new one is complete.
//!
//! Also used: a LibreOffice Ali already has (Program Files), so nothing needs downloading then.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use superapp_engine::download::{self, DlError, Fetch, Job};

pub const VERSION: &str = "26.8.3";
pub const LICENCE: &str = "MPL-2.0";
/// The most a metadata file may be (it is a few KB): nothing big is read before Ali says yes.
const META_MAX: usize = 256 * 1024;

pub fn msi_url() -> String {
    format!("https://download.documentfoundation.org/libreoffice/stable/{VERSION}/win/x86_64/LibreOffice_{VERSION}_Win_x86-64.msi")
}

fn exe_name() -> &'static str { if cfg!(windows) { "soffice.exe" } else { "soffice" } }

/// LibreOffice's program, if there is one: the app's own copy first, then one Ali already has.
/// → (path, "app" | "system")
pub fn find(tools_dir: &Path) -> Option<(PathBuf, &'static str)> {
    if let Some(p) = find_in(&tools_dir.join("libreoffice"), 4) { return Some((p, "app")); }
    let mut sys: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for v in ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"] {
            if let Some(b) = std::env::var_os(v) { sys.push(PathBuf::from(b).join("LibreOffice").join("program").join("soffice.exe")); }
        }
    } else {
        sys.extend(["/usr/bin/soffice", "/usr/lib/libreoffice/program/soffice", "/opt/libreoffice/program/soffice"].map(PathBuf::from));
    }
    sys.into_iter().find(|p| p.is_file()).map(|p| (p, "system"))
}

/// `program/soffice(.exe)` anywhere up to `depth` folders down (an unpacked installer nests it).
pub fn find_in(dir: &Path, depth: u32) -> Option<PathBuf> {
    let direct = dir.join("program").join(exe_name());
    if direct.is_file() { return Some(direct); }
    if depth == 0 { return None; }
    let mut subs: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.flatten()
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false)) // never follow a link
        .map(|e| e.path()).collect();
    subs.sort();
    subs.iter().find_map(|s| find_in(s, depth - 1))
}

/// What Ali is asked about: the version, the size, and where it comes from.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Offer {
    pub version: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
    pub licence: String,
}

/// Metalink (`.meta4`): `<size>N</size>` and `<hash type="sha-256">hex</hash>`.
pub fn parse_meta4(xml: &str) -> Option<(u64, String)> {
    let size = between(xml, "<size>", "</size>")?.trim().parse().ok()?;
    let at = xml.find("type=\"sha-256\"")?;
    let rest = &xml[at..];
    let hash = between(rest, ">", "</hash>")?.trim().to_ascii_lowercase();
    valid_sha(&hash).then_some((size, hash))
}

/// `<hex>  <file name>`: the first 64-hex word.
pub fn parse_sha256(text: &str) -> Option<String> {
    text.split_whitespace().map(|w| w.to_ascii_lowercase()).find(|w| valid_sha(w))
}

fn between<'a>(s: &'a str, a: &str, b: &str) -> Option<&'a str> {
    let i = s.find(a)? + a.len();
    let j = s[i..].find(b)? + i;
    Some(&s[i..j])
}

fn valid_sha(s: &str) -> bool { s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()) }

fn read_small(fetch: &dyn Fetch, url: &str) -> Result<String, String> {
    let o = fetch.open(url, 0)?;
    if o.total as usize > META_MAX { return Err("metadata too big".into()); }
    let mut s = String::new();
    std::io::Read::read_to_string(&mut std::io::Read::take(o.body, META_MAX as u64), &mut s).map_err(|e| e.to_string())?;
    Ok(s)
}

/// Step 1: the size and checksum, as LibreOffice's server publishes them.
pub fn offer(fetch: &dyn Fetch) -> Result<Offer, String> {
    let url = msi_url();
    let (size, sha256) = match read_small(fetch, &format!("{url}.meta4")).ok().and_then(|x| parse_meta4(&x)) {
        Some(v) => v,
        None => {
            let sha = read_small(fetch, &format!("{url}.sha256")).ok().and_then(|x| parse_sha256(&x)).ok_or("no_checksum")?;
            let total = fetch.open(&url, 0).map_err(|_| "no_size")?.total; // the size only: the body is dropped unread
            (total, sha)
        }
    };
    if !(50_000_000..=2_000_000_000).contains(&size) { return Err("odd_size".into()); } // an installer is ~350 MB
    Ok(Offer { version: VERSION.into(), url, size, sha256, licence: LICENCE.into() })
}

/// Steps 2–4. `verify` checks the installer's signature; `unpack(installer, into)` lays the files out.
#[allow(clippy::too_many_arguments)]
pub fn get(
    offer: &Offer,
    fetch: &dyn Fetch,
    tools_dir: &Path,
    free: Option<u64>,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
    verify: &dyn Fn(&Path) -> Result<(), String>,
    unpack: &dyn Fn(&Path, &Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let dl = tools_dir.join("_downloads");
    std::fs::create_dir_all(&dl).map_err(|e| format!("disk: {e}"))?;
    let msi = dl.join(format!("LibreOffice_{}_Win_x86-64.msi", offer.version));
    let job = Job { url: offer.url.clone(), dest: msi.clone(), size: offer.size, sha256: offer.sha256.clone() };
    // the unpacked files need about 2.5 × the installer: checked before anything is fetched
    if let Some(f) = free { if f < offer.size.saturating_mul(4) { return Err("no_space".into()); } }
    download::download(&job, fetch, free, cancel, Duration::from_secs(3), progress).map_err(|e| match e {
        DlError::Cancelled { .. } => "cancelled".to_string(),
        DlError::ChecksumMismatch { .. } => "checksum".to_string(),
        DlError::SizeMismatch { .. } => "size".to_string(),
        DlError::NoSpace { .. } => "no_space".to_string(),
        other => format!("network: {other:?}").chars().take(200).collect(),
    })?;
    verify(&msi)?;
    let new = tools_dir.join("libreoffice.new");
    let _ = std::fs::remove_dir_all(&new);
    unpack(&msi, &new)?;
    let exe = find_in(&new, 4).ok_or("unpack_incomplete")?;
    let rel = exe.strip_prefix(&new).map_err(|_| "unpack_incomplete")?.to_path_buf();
    let dest = tools_dir.join("libreoffice");
    let old = tools_dir.join("libreoffice.old");
    let _ = std::fs::remove_dir_all(&old);
    if dest.exists() { std::fs::rename(&dest, &old).map_err(|e| format!("disk: {e}"))?; }
    if let Err(e) = std::fs::rename(&new, &dest) {
        let _ = std::fs::rename(&old, &dest); // put the old copy back: never left with none
        return Err(format!("disk: {e}"));
    }
    let _ = std::fs::remove_dir_all(&old);
    let _ = std::fs::remove_file(&msi); // the installer isn't needed once unpacked
    Ok(dest.join(rel))
}

/// Windows: the installer's Authenticode signature must be valid and from The Document Foundation.
pub fn windows_signed(msi: &Path) -> Result<(), String> {
    if !cfg!(windows) { return Err("not_windows".into()); }
    let script = "$s = Get-AuthenticodeSignature -LiteralPath $env:SA_MSI; \"$($s.Status)|$($s.SignerCertificate.Subject)\"";
    let mut c = std::process::Command::new("powershell.exe");
    crate::code_tool::quiet(&mut c);
    let out = c.args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("SA_MSI", msi)
        .output().map_err(|e| format!("signature: {e}"))?;
    signature_ok(&String::from_utf8_lossy(&out.stdout))
}

/// "Valid|CN=The Document Foundation, O=…" → Ok.
pub fn signature_ok(line: &str) -> Result<(), String> {
    let (status, subject) = line.trim().split_once('|').ok_or("signature")?;
    if status.trim() != "Valid" { return Err("signature".into()); }
    if !subject.contains("The Document Foundation") { return Err("signature".into()); }
    Ok(())
}

/// Windows: unpack the installer into a folder (an "administrative install": files only, nothing
/// registered in Windows, no admin rights asked for).
pub fn windows_unpack(msi: &Path, into: &Path) -> Result<(), String> {
    if !cfg!(windows) { return Err("not_windows".into()); }
    std::fs::create_dir_all(into).map_err(|e| format!("disk: {e}"))?;
    let mut c = std::process::Command::new("msiexec.exe");
    crate::code_tool::quiet(&mut c);
    let status = c
        .arg("/a").arg(msi).arg("/qn").arg(format!("TARGETDIR={}", into.display()))
        .status().map_err(|e| format!("unpack: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("unpack: msiexec {status}")) }
}

/// What the screen hears while LibreOffice is fetched: downloading → checking → unpacking → ready | failed.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OfficeEvent {
    pub phase: String,
    pub have: u64,
    pub total: u64,
    /// failed: a short code (cancelled, checksum, size, no_space, signature, unpack…, network…)
    pub error: String,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OfficeStatus {
    /// "app" (the app's own copy), "system" (one Ali already has) or "" (none)
    pub found: String,
    pub busy: bool,
}

pub type Step = Arc<dyn Fn(&Path) -> Result<(), String> + Send + Sync>;
pub type Unpack = Arc<dyn Fn(&Path, &Path) -> Result<(), String> + Send + Sync>;
use std::sync::{atomic::Ordering, Arc, Mutex};

/// One per app: knows the tools folder, remembers the offer Ali saw, runs one download at a time.
pub struct OfficeDesk {
    pub tools: PathBuf,
    fetch: Arc<dyn Fetch + Send + Sync>,
    offer: Mutex<Option<Offer>>,
    cancel: Arc<AtomicBool>,
    busy: Arc<AtomicBool>,
    verify: Step,
    unpack: Unpack,
}

impl OfficeDesk {
    /// The real one: the web, Windows' signature check and unpacker.
    pub fn new(tools: PathBuf, fetch: Arc<dyn Fetch + Send + Sync>) -> Self {
        Self::with(tools, fetch, Arc::new(windows_signed), Arc::new(windows_unpack))
    }
    /// Tests pass stand-ins for the Windows-only steps.
    pub fn with(tools: PathBuf, fetch: Arc<dyn Fetch + Send + Sync>, verify: Step, unpack: Unpack) -> Self {
        OfficeDesk { tools, fetch, offer: Mutex::new(None), cancel: Arc::new(AtomicBool::new(false)), busy: Arc::new(AtomicBool::new(false)), verify, unpack }
    }

    pub fn status(&self) -> OfficeStatus {
        OfficeStatus { found: find(&self.tools).map(|(_, k)| k.to_string()).unwrap_or_default(), busy: self.busy.load(Ordering::SeqCst) }
    }

    /// "Get it": read the size and checksum (a few KB) so Ali can say yes or no to the real download.
    pub fn ask(&self) -> Result<Offer, String> {
        let o = offer(self.fetch.as_ref())?;
        *self.offer.lock().unwrap_or_else(|e| e.into_inner()) = Some(o.clone());
        Ok(o)
    }

    /// "Download": only the offer Ali was shown (same size and checksum), in the background.
    pub fn start(&self, seen: &Offer, emit: Box<dyn Fn(OfficeEvent) + Send>) -> Result<(), String> {
        let offer = self.offer.lock().unwrap_or_else(|e| e.into_inner()).clone().ok_or("not_asked")?;
        if &offer != seen { return Err("not_asked".into()); }
        if self.busy.swap(true, Ordering::SeqCst) { return Err("busy".into()); }
        self.cancel.store(false, Ordering::SeqCst);
        let (tools, fetch, cancel, busy, verify, unpack) = (self.tools.clone(), self.fetch.clone(), self.cancel.clone(), self.busy.clone(), self.verify.clone(), self.unpack.clone());
        std::thread::spawn(move || {
            let ev = |phase: &str, have: u64, error: &str| OfficeEvent { phase: phase.into(), have, total: offer.size, error: error.into() };
            let mut last = 0u64;
            let mut progress = |have: u64, _t: u64| {
                if have - last >= 4 * 1024 * 1024 || have == offer.size { last = have; emit(ev("downloading", have, "")); }
            };
            let checked = |p: &Path| { (verify)(p) };
            let unpacked = |m: &Path, d: &Path| { (unpack)(m, d) };
            let r = get(&offer, fetch.as_ref(), &tools, download::free_space(&tools), &cancel, &mut progress, &checked, &unpacked);
            busy.store(false, Ordering::SeqCst);
            match r {
                Ok(_) => emit(ev("ready", offer.size, "")),
                Err(e) => emit(ev("failed", 0, &e)),
            }
        });
        Ok(())
    }

    pub fn cancel(&self) { self.cancel.store(true, Ordering::SeqCst); }
}
