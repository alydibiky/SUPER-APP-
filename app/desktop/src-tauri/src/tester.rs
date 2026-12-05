//! T1 tester build (Ali 2026-12-05): newer *screens* (the web part) without reinstalling.
//!
//! The build server makes a bundle: a zip with `manifest.json`, `manifest.sig` and the built screens
//! under `dist/`. The manifest lists every file with its size and SHA-256, the commit, and the
//! screens' API level. The build server signs the manifest's exact bytes with a key kept in GitHub's
//! secret store; the app holds only the public half.
//!
//! This file is the safety core, pure and tested: a bundle is accepted only if
//! 1. the signature over the manifest is valid for our public key,
//! 2. every file is exactly as the manifest says (same bytes), none missing, none extra,
//! 3. every path is a plain relative path inside the bundle (no "..", no drive, no backslash),
//! 4. the screens' API level is the one this installed app speaks (else "needs a new installer"),
//! 5. sizes stay under limits.
//!
//! Installing writes to a temporary folder and renames it into place, so a half-written copy is
//! never used. The normal (non-tester) installer never calls any of this.

use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The level of the Rust commands the screens may call. Raised whenever a screen change needs a new
/// or changed command, so old installers refuse screens they can't run.
pub const SCREENS_API: u32 = 1;

/// Limits: a bundle bigger than this is refused before anything is unpacked.
pub const MAX_TOTAL: u64 = 60 * 1024 * 1024;
pub const MAX_FILES: usize = 3_000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub path: String,
    pub size: u64,
    /// Lower-case hex.
    pub sha256: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub commit: String,
    /// When the build server made it, "2026-12-05T14:05:00Z".
    pub built: String,
    pub api: u32,
    pub files: Vec<FileEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BundleError {
    NotZip,
    TooBig,
    NoManifest,
    BadManifest,
    BadSignature,
    /// The screens need a newer installer (their API level, ours).
    NeedsNewInstaller {
        needs: u32,
        have: u32,
    },
    BadPath(String),
    FileMissing(String),
    FileChanged(String),
    ExtraFile(String),
}

impl BundleError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotZip => "not_zip",
            Self::TooBig => "too_big",
            Self::NoManifest => "no_manifest",
            Self::BadManifest => "bad_manifest",
            Self::BadSignature => "bad_signature",
            Self::NeedsNewInstaller { .. } => "needs_new_installer",
            Self::BadPath(_) => "bad_path",
            Self::FileMissing(_) => "file_missing",
            Self::FileChanged(_) => "file_changed",
            Self::ExtraFile(_) => "extra_file",
        }
    }
}

/// A checked bundle: the manifest and every file's bytes (path → bytes).
#[derive(Debug)]
pub struct Verified {
    pub manifest: Manifest,
    pub files: BTreeMap<String, Vec<u8>>,
}

pub fn sha256_hex(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}

/// A plain relative path made of normal parts: "assets/index-3f2a.js". No "..", ".", empty parts,
/// drive letters, backslashes, control characters or leading "/".
pub fn safe_path(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 240
        && !p.starts_with('/')
        && !p.contains('\\')
        && !p.contains(':')
        && !p.chars().any(|c| c.is_control())
        && p.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.ends_with('.')
                && !part.ends_with(' ')
        })
}

/// Checks a bundle (the zip's bytes) against our public key and API level. Nothing is written.
pub fn verify(zip_bytes: &[u8], public_key: &[u8; 32], api: u32) -> Result<Verified, BundleError> {
    if zip_bytes.len() as u64 > MAX_TOTAL {
        return Err(BundleError::TooBig);
    }
    let mut z =
        zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).map_err(|_| BundleError::NotZip)?;
    if z.len() > MAX_FILES + 2 {
        return Err(BundleError::TooBig);
    }
    let mut raw: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut total: u64 = 0;
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|_| BundleError::NotZip)?;
        let name = f.name().map_err(|_| BundleError::NotZip)?.to_string();
        if f.is_dir() {
            if safe_path(name.trim_end_matches('/')) {
                continue;
            }
            return Err(BundleError::BadPath(name));
        }
        if f.is_symlink() || !safe_path(&name) {
            return Err(BundleError::BadPath(name));
        }
        // read at most what is left of the limit + 1, so a "zip bomb" stops early
        let left = MAX_TOTAL - total;
        let mut buf = Vec::new();
        (&mut f)
            .take(left + 1)
            .read_to_end(&mut buf)
            .map_err(|_| BundleError::NotZip)?;
        total += buf.len() as u64;
        if total > MAX_TOTAL {
            return Err(BundleError::TooBig);
        }
        if raw.insert(name.clone(), buf).is_some() {
            return Err(BundleError::BadPath(name));
        }
    }
    let man_bytes = raw.remove("manifest.json").ok_or(BundleError::NoManifest)?;
    let sig_bytes = raw.remove("manifest.sig").ok_or(BundleError::NoManifest)?;
    // 1. signature over the exact manifest bytes (the signature file may be raw 64 bytes or hex)
    let sig = parse_sig(&sig_bytes).ok_or(BundleError::BadSignature)?;
    let key = VerifyingKey::from_bytes(public_key).map_err(|_| BundleError::BadSignature)?;
    key.verify_strict(&man_bytes, &sig)
        .map_err(|_| BundleError::BadSignature)?;
    // only now is the manifest trusted enough to read
    let m: Manifest = serde_json::from_slice(&man_bytes).map_err(|_| BundleError::BadManifest)?;
    // 4. the API level
    if m.api != api {
        return Err(BundleError::NeedsNewInstaller {
            needs: m.api,
            have: api,
        });
    }
    // 2 + 3. every listed file present and unchanged; nothing extra
    let mut files = BTreeMap::new();
    let mut listed = std::collections::HashSet::new();
    for e in &m.files {
        let p = e.path.strip_prefix("dist/").unwrap_or(&e.path).to_string();
        if !safe_path(&e.path)
            || !e.path.starts_with("dist/")
            || p.is_empty()
            || !listed.insert(e.path.clone())
        {
            return Err(BundleError::BadPath(e.path.clone()));
        }
        let b = raw
            .remove(&e.path)
            .ok_or_else(|| BundleError::FileMissing(e.path.clone()))?;
        if b.len() as u64 != e.size || sha256_hex(&b) != e.sha256.to_lowercase() {
            return Err(BundleError::FileChanged(e.path.clone()));
        }
        files.insert(p, b);
    }
    if let Some((extra, _)) = raw.into_iter().next() {
        return Err(BundleError::ExtraFile(extra));
    }
    if !files.contains_key("index.html") {
        return Err(BundleError::FileMissing("dist/index.html".into()));
    }
    Ok(Verified { manifest: m, files })
}

fn parse_sig(b: &[u8]) -> Option<Signature> {
    if b.len() == 64 {
        return Some(Signature::from_bytes(b.try_into().ok()?));
    }
    let t = std::str::from_utf8(b).ok()?.trim();
    if t.len() != 128 {
        return None;
    }
    let mut out = [0u8; 64];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(t.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(Signature::from_bytes(&out))
}

/// A commit id as a folder name: hex only, 7–40 characters.
pub fn safe_commit(c: &str) -> bool {
    (7..=40).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Writes checked screens under `root/<commit>/` (through a temporary folder renamed at the end)
/// and returns that folder. An existing copy of the same commit is replaced only after the new one
/// is complete.
pub fn install(v: &Verified, root: &Path) -> std::io::Result<PathBuf> {
    if !safe_commit(&v.manifest.commit) {
        return Err(std::io::Error::other("bad commit id"));
    }
    std::fs::create_dir_all(root)?;
    let dest = root.join(&v.manifest.commit);
    let tmp = root.join(format!("{}.part", v.manifest.commit));
    let _ = std::fs::remove_dir_all(&tmp);
    for (p, b) in &v.files {
        if !safe_path(p) {
            return Err(std::io::Error::other("bad path"));
        }
        let f = tmp.join(p);
        if let Some(d) = f.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(&f, b)?;
    }
    if dest.exists() {
        let old = root.join(format!("{}.old", v.manifest.commit));
        let _ = std::fs::remove_dir_all(&old);
        std::fs::rename(&dest, &old)?;
        std::fs::rename(&tmp, &dest)?;
        let _ = std::fs::remove_dir_all(&old);
    } else {
        std::fs::rename(&tmp, &dest)?;
    }
    Ok(dest)
}

/// Which file to serve for an address inside the screens folder ("/" → index.html). None when the
/// address leaves the folder or the file isn't there.
pub fn file_for(dir: &Path, url_path: &str) -> Option<PathBuf> {
    let p = url_path.split(['?', '#']).next().unwrap_or("");
    let p = superapp_engine::freesearch::percent_decode(p.trim_start_matches('/'));
    let p = if p.is_empty() {
        "index.html".to_string()
    } else {
        p
    };
    if !safe_path(&p) {
        return None;
    }
    let f = dir.join(&p);
    f.is_file().then_some(f)
}

/// The content type to serve a file with.
pub fn mime(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "ico" => "image/x-icon",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

// ---------- getting the newest screens from GitHub ----------

/// Ali's repository (private, so a read-only key is needed).
pub const REPO: &str = "alydibiky/SUPER-APP-";
/// The work branch the tester build follows.
pub const BRANCH: &str = "claude/determined-fermi-a2pehf";
/// The name the build server gives the screens package.
pub const ARTIFACT: &str = "screens";

/// One answer from the internet: status, the "Location" header (for redirects), body.
pub struct Reply {
    pub status: u16,
    pub location: Option<String>,
    pub body: Vec<u8>,
}

/// The internet as the tester part sees it. `token` is sent only when given.
pub trait Net: Send + Sync {
    fn get(&self, url: &str, token: Option<&str>) -> Result<Reply, String>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchError {
    /// No GitHub key saved yet.
    NoKey,
    /// GitHub refused the key (wrong, expired, or not allowed to read this repo).
    KeyRefused,
    /// No screens package from this branch yet (or all expired).
    NothingYet,
    Offline(String),
    BadReply(String),
    Bundle(BundleError),
}

impl FetchError {
    pub fn code(&self) -> String {
        match self {
            Self::NoKey => "no_key".into(),
            Self::KeyRefused => "key_refused".into(),
            Self::NothingYet => "nothing_yet".into(),
            Self::Offline(_) => "offline".into(),
            Self::BadReply(_) => "bad_reply".into(),
            Self::Bundle(b) => b.code().into(),
        }
    }
}

pub fn artifacts_url() -> String {
    format!("https://api.github.com/repos/{REPO}/actions/artifacts?name={ARTIFACT}&per_page=30")
}

/// The newest unexpired screens package built from `branch`: (id, download address, commit).
pub fn newest_artifact(json: &[u8], branch: &str) -> Option<(u64, String, String)> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    let mut best: Option<(String, u64, String, String)> = None;
    for a in v.get("artifacts")?.as_array()? {
        if a.get("name").and_then(|x| x.as_str()) != Some(ARTIFACT)
            || a.get("expired").and_then(|x| x.as_bool()) != Some(false)
        {
            continue;
        }
        let run = a.get("workflow_run");
        if run
            .and_then(|r| r.get("head_branch"))
            .and_then(|x| x.as_str())
            != Some(branch)
        {
            continue;
        }
        let (Some(id), Some(url), Some(at)) = (
            a.get("id").and_then(|x| x.as_u64()),
            a.get("archive_download_url").and_then(|x| x.as_str()),
            a.get("created_at").and_then(|x| x.as_str()),
        ) else {
            continue;
        };
        // only GitHub's own API address may receive the key
        if !url.starts_with("https://api.github.com/") {
            continue;
        }
        let sha = run
            .and_then(|r| r.get("head_sha"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if best.as_ref().is_none_or(|b| at > b.0.as_str()) {
            best = Some((at.to_string(), id, url.to_string(), sha));
        }
    }
    best.map(|b| (b.1, b.2, b.3))
}

/// GitHub's package is a zip around our bundle (`screens.zip`): the bundle's bytes.
pub fn inner_bundle(outer: &[u8]) -> Result<Vec<u8>, BundleError> {
    let mut z =
        zip::ZipArchive::new(std::io::Cursor::new(outer)).map_err(|_| BundleError::NotZip)?;
    let mut f = z
        .by_name("screens.zip")
        .map_err(|_| BundleError::NoManifest)?;
    let mut b = Vec::new();
    (&mut f)
        .take(MAX_TOTAL + 1)
        .read_to_end(&mut b)
        .map_err(|_| BundleError::NotZip)?;
    if b.len() as u64 > MAX_TOTAL {
        return Err(BundleError::TooBig);
    }
    Ok(b)
}

/// Finds, downloads and checks the newest screens. The key goes only to api.github.com; GitHub then
/// sends us on to its storage address, which gets no key (the address itself is a short-lived pass).
pub fn fetch_newest(
    net: &dyn Net,
    token: Option<&str>,
    public_key: &[u8; 32],
    api: u32,
) -> Result<Verified, FetchError> {
    let token = token
        .filter(|t| !t.trim().is_empty())
        .ok_or(FetchError::NoKey)?
        .trim();
    let r = net
        .get(&artifacts_url(), Some(token))
        .map_err(FetchError::Offline)?;
    match r.status {
        200 => {}
        401 | 403 => return Err(FetchError::KeyRefused),
        404 => return Err(FetchError::KeyRefused),
        s => return Err(FetchError::BadReply(format!("list {s}"))),
    }
    let (_, url, _) = newest_artifact(&r.body, BRANCH).ok_or(FetchError::NothingYet)?;
    let d = net.get(&url, Some(token)).map_err(FetchError::Offline)?;
    let body = match d.status {
        200 => d.body,
        301 | 302 | 303 | 307 | 308 => {
            let loc = d
                .location
                .filter(|l| l.starts_with("https://"))
                .ok_or_else(|| FetchError::BadReply("redirect".into()))?;
            let s = net.get(&loc, None).map_err(FetchError::Offline)?;
            if s.status != 200 {
                return Err(FetchError::BadReply(format!("storage {}", s.status)));
            }
            s.body
        }
        401 | 403 | 404 => return Err(FetchError::KeyRefused),
        s => return Err(FetchError::BadReply(format!("download {s}"))),
    };
    let inner = inner_bundle(&body).map_err(FetchError::Bundle)?;
    verify(&inner, public_key, api).map_err(FetchError::Bundle)
}

// ---------- which screens are in use ----------

/// The tester folder: `<data>/tester/` with `screens/<commit>/` and `active.txt`.
pub fn active(root: &Path) -> Option<(String, PathBuf)> {
    let c = std::fs::read_to_string(root.join("active.txt")).ok()?;
    let c = c.trim();
    if !safe_commit(c) {
        return None;
    }
    let d = root.join("screens").join(c);
    d.join("index.html").is_file().then(|| (c.to_string(), d))
}

/// Use these screens from the next window load on.
pub fn set_active(root: &Path, commit: &str) -> std::io::Result<()> {
    if !safe_commit(commit)
        || !root
            .join("screens")
            .join(commit)
            .join("index.html")
            .is_file()
    {
        return Err(std::io::Error::other("not installed"));
    }
    let tmp = root.join("active.txt.part");
    std::fs::write(&tmp, commit)?;
    std::fs::rename(tmp, root.join("active.txt"))
}

/// Back to the screens inside the installer (the downloaded copies stay until removed).
pub fn clear_active(root: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(root.join("active.txt")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}
