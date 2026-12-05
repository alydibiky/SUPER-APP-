//! T1 tester build: the parts that touch the outside (Windows' safe store for the GitHub key, the
//! internet, the window). The checks themselves are in `tester.rs`, tested on their own.
//!
//! Only an installer built with `--features tester` turns this on. In the normal installer every
//! tester command answers "not_tester" and no screens are ever loaded from outside.

use crate::tester::{self, FetchError, Net, Reply};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Is this the tester build?
pub const ENABLED: bool = cfg!(feature = "tester");

/// The public half of the build server's signing key (hex). "none" until Ali OKs making the key;
/// then the tester section says "not set up yet" and nothing can be accepted.
const PUBLIC_KEY_HEX: &str = include_str!("../tester_public_key.txt");

pub fn public_key() -> Option<[u8; 32]> {
    let t = PUBLIC_KEY_HEX.trim();
    if t.len() != 64 {
        return None;
    }
    let mut k = [0u8; 32];
    for (i, b) in k.iter_mut().enumerate() {
        *b = u8::from_str_radix(t.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(k)
}

// ---------- the GitHub key, in Windows' own safe store ----------

pub trait KeyStore: Send + Sync {
    fn get(&self) -> Option<String>;
    fn set(&self, key: &str) -> Result<(), String>;
    fn remove(&self) -> Result<(), String>;
}

/// The name the key has in Windows Credential Manager.
pub const KEY_NAME: &str = "SuperApp/tester-github-read-key";

#[cfg(windows)]
pub struct WinStore;

#[cfg(windows)]
impl WinStore {
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
}

#[cfg(windows)]
impl KeyStore for WinStore {
    fn get(&self) -> Option<String> {
        use windows_sys::Win32::Security::Credentials::{
            CredFree, CredReadW, CREDENTIALW, CRED_TYPE_GENERIC,
        };
        let name = Self::wide(KEY_NAME);
        let mut p: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY: `name` is a NUL-terminated UTF-16 string that lives for the call; on success Windows
        // gives us a buffer we only read and then free with CredFree.
        unsafe {
            if CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut p) == 0 || p.is_null() {
                return None;
            }
            let c = &*p;
            let blob = std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize)
                .to_vec();
            CredFree(p as *const core::ffi::c_void);
            String::from_utf8(blob).ok()
        }
    }
    fn set(&self, key: &str) -> Result<(), String> {
        use windows_sys::Win32::Security::Credentials::{
            CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
        };
        let mut name = Self::wide(KEY_NAME);
        let mut user = Self::wide("github");
        let mut blob = key.as_bytes().to_vec();
        let c = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: name.as_mut_ptr(),
            CredentialBlobSize: blob.len() as u32,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            UserName: user.as_mut_ptr(),
            ..Default::default()
        };
        // SAFETY: every pointer in `c` points into a buffer that lives until the call returns.
        let ok = unsafe { CredWriteW(&c, 0) } != 0;
        blob.iter_mut().for_each(|b| *b = 0);
        if ok {
            Ok(())
        } else {
            Err("store_failed".into())
        }
    }
    fn remove(&self) -> Result<(), String> {
        use windows_sys::Win32::Security::Credentials::{CredDeleteW, CRED_TYPE_GENERIC};
        let name = Self::wide(KEY_NAME);
        // SAFETY: NUL-terminated UTF-16 name, alive for the call.
        unsafe { CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) };
        Ok(())
    }
}

/// Elsewhere (the Linux build server) there is no safe store, so a key is never kept.
#[cfg(not(windows))]
pub struct WinStore;

#[cfg(not(windows))]
impl KeyStore for WinStore {
    fn get(&self) -> Option<String> {
        None
    }
    fn set(&self, _: &str) -> Result<(), String> {
        Err("no_safe_store".into())
    }
    fn remove(&self) -> Result<(), String> {
        Ok(())
    }
}

/// A key in memory, for tests.
#[derive(Default)]
pub struct MemStore(pub Mutex<Option<String>>);
impl KeyStore for MemStore {
    fn get(&self) -> Option<String> {
        self.0.lock().unwrap().clone()
    }
    fn set(&self, k: &str) -> Result<(), String> {
        *self.0.lock().unwrap() = Some(k.to_string());
        Ok(())
    }
    fn remove(&self) -> Result<(), String> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

// ---------- the internet ----------

/// 20 s per request, no redirects followed by themselves (`tester::fetch_newest` decides who gets the key).
pub struct RealNet;
impl Net for RealNet {
    fn get(&self, url: &str, token: Option<&str>) -> Result<Reply, String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(std::time::Duration::from_secs(60)))
            .build()
            .into();
        let mut req = agent
            .get(url)
            .header("User-Agent", "SuperApp-tester")
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(t) = token {
            req = req.header("Authorization", &format!("Bearer {t}"));
        }
        let mut r = req.call().map_err(|e| e.to_string())?;
        let status = r.status().as_u16();
        let location = r
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        let body = r
            .body_mut()
            .with_config()
            .limit(tester::MAX_TOTAL + 1)
            .read_to_vec()
            .map_err(|e| e.to_string())?;
        Ok(Reply {
            status,
            location,
            body,
        })
    }
}

// ---------- the desk the screen talks to ----------

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct InfoOut {
    /// This is the tester build.
    pub enabled: bool,
    /// The build server's public key is in the app (made with Ali's OK).
    pub set_up: bool,
    pub has_key: bool,
    /// Screens in use: None = the ones inside the installer.
    pub active: Option<String>,
    /// Downloaded and checked, ready to use (newest first is not promised).
    pub ready: Vec<String>,
    pub api: u32,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct CheckOut {
    pub commit: String,
    pub built: String,
    pub files: usize,
}

pub struct TesterDesk {
    pub root: PathBuf,
    pub keys: Box<dyn KeyStore>,
    pub net: Arc<dyn Net>,
    pub public_key: Option<[u8; 32]>,
    pub enabled: bool,
    busy: Mutex<()>,
}

impl TesterDesk {
    pub fn new(
        root: PathBuf,
        keys: Box<dyn KeyStore>,
        net: Arc<dyn Net>,
        public_key: Option<[u8; 32]>,
        enabled: bool,
    ) -> Self {
        Self {
            root,
            keys,
            net,
            public_key,
            enabled,
            busy: Mutex::new(()),
        }
    }

    pub fn info(&self) -> InfoOut {
        let mut ready: Vec<String> = std::fs::read_dir(self.root.join("screens"))
            .map(|d| {
                d.filter_map(|e| e.ok())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| {
                        tester::safe_commit(n)
                            && self
                                .root
                                .join("screens")
                                .join(n)
                                .join("index.html")
                                .is_file()
                    })
                    .collect()
            })
            .unwrap_or_default();
        ready.sort();
        InfoOut {
            enabled: self.enabled,
            set_up: self.public_key.is_some(),
            has_key: self.enabled && self.keys.get().is_some(),
            active: if self.enabled {
                tester::active(&self.root).map(|a| a.0)
            } else {
                None
            },
            ready,
            api: tester::SCREENS_API,
        }
    }

    fn on(&self) -> Result<[u8; 32], String> {
        if !self.enabled {
            return Err("not_tester".into());
        }
        self.public_key.ok_or_else(|| "not_set_up".into())
    }

    /// A GitHub key: kept only in Windows' safe store; spaces around it are dropped.
    pub fn set_key(&self, key: &str) -> Result<(), String> {
        if !self.enabled {
            return Err("not_tester".into());
        }
        let k = key.trim();
        if k.len() < 20 || k.len() > 400 || k.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err("bad_key".into());
        }
        self.keys.set(k)
    }

    pub fn remove_key(&self) -> Result<(), String> {
        if !self.enabled {
            return Err("not_tester".into());
        }
        self.keys.remove()
    }

    /// Download, check and unpack the newest screens. Nothing is used until Ali presses "Use them".
    pub fn check(&self) -> Result<CheckOut, String> {
        let pk = self.on()?;
        let _one_at_a_time = self.busy.try_lock().map_err(|_| "busy".to_string())?;
        let token = self.keys.get();
        let v = tester::fetch_newest(
            self.net.as_ref(),
            token.as_deref(),
            &pk,
            tester::SCREENS_API,
        )
        .map_err(|e: FetchError| e.code())?;
        tester::install(&v, &self.root.join("screens")).map_err(|_| "disk".to_string())?;
        Ok(CheckOut {
            commit: v.manifest.commit.clone(),
            built: v.manifest.built.clone(),
            files: v.files.len(),
        })
    }

    pub fn use_screens(&self, commit: &str) -> Result<(), String> {
        self.on()?;
        tester::set_active(&self.root, commit).map_err(|_| "not_ready".to_string())
    }

    pub fn back(&self) -> Result<(), String> {
        if !self.enabled {
            return Err("not_tester".into());
        }
        tester::clear_active(&self.root).map_err(|_| "disk".to_string())
    }
}

/// The address the window opens for downloaded screens, and for the installer's own ones.
pub fn screens_url(tester: bool) -> &'static str {
    match (tester, cfg!(windows)) {
        (true, true) => "http://tester.localhost/",
        (true, false) => "tester://localhost/",
        (false, true) => "http://tauri.localhost/",
        (false, false) => "tauri://localhost/",
    }
}

/// The security rule sent with every downloaded page: the same as the installer's own screens
/// (tauri.conf.json, checked equal by a test): only its own files, and the app's own IPC.
pub const CSP: &str = "default-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:; connect-src ipc: http://ipc.localhost";
