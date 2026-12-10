//! Windows lock (Ali's PX13). The standard Windows way to run a program that may not touch the rest
//! of the computer, the same kind of box Windows Store apps live in:
//! - AppContainer "SuperApp.CodeBox": no network (the "internetClient" permission is added only when
//!   Ali allowed internet for this one run), no access to his documents, desktop or other apps' files.
//!   It can read Python's own folder and runner.py, and write only the run's folder (granted here).
//! - Job Object: one process only (no programs started from the code), a memory limit, killed when
//!   the time is up or when the app closes.
//! - Only the three pipe handles are passed in (nothing else of the app's leaks into the box).
//!
//! Ideas checked against OpenAI's Codex CLI Windows sandbox (Apache-2.0); this is our own, smaller
//! code, because the box only needs to run Python in one folder.

use crate::{read_capped, BoxError, CodeBox, Limits, Outcome};
use std::ffi::c_void;
use std::fs::File;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::FromRawHandle;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, LocalFree, SetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT, WAIT_TIMEOUT};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSidToSidW, GetNamedSecurityInfoW, SetEntriesInAclW, SetNamedSecurityInfoW, EXPLICIT_ACCESS_W, GRANT_ACCESS, NO_MULTIPLE_TRUSTEE,
    SE_FILE_OBJECT, TRUSTEE_IS_SID, TRUSTEE_IS_UNKNOWN, TRUSTEE_W,
};
use windows_sys::Win32::Security::Isolation::{CreateAppContainerProfile, DeriveAppContainerSidFromAppContainerName};
use windows_sys::Win32::Security::{
    FreeSid, ACL, DACL_SECURITY_INFORMATION, NO_INHERITANCE, PSECURITY_DESCRIPTOR, PSID, SECURITY_ATTRIBUTES, SECURITY_CAPABILITIES,
    SID_AND_ATTRIBUTES, SUB_CONTAINERS_AND_OBJECTS_INHERIT,
};
use windows_sys::Win32::Storage::FileSystem::{FILE_ALL_ACCESS, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_ACTIVE_PROCESS, JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_JOB_MEMORY,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::{
    CreateProcessW, DeleteProcThreadAttributeList, GetExitCodeProcess, InitializeProcThreadAttributeList, ResumeThread, UpdateProcThreadAttribute,
    WaitForSingleObject, CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, EXTENDED_STARTUPINFO_PRESENT, INFINITE,
    LPPROC_THREAD_ATTRIBUTE_LIST, PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, STARTF_USESTDHANDLES,
    STARTUPINFOEXW,
};

/// SE_GROUP_ENABLED (winnt.h): the permission is switched on.
const SE_GROUP_ENABLED: u32 = 0x0000_0004;
const CONTAINER: &str = "SuperApp.CodeBox";
/// Windows' own "internetClient" permission.
const INTERNET_CLIENT: &str = "S-1-15-3-1";

fn w(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> { s.as_ref().encode_wide().chain(Some(0)).collect() }
fn last(what: &str) -> BoxError { BoxError::NoLock(format!("{what} failed ({})", unsafe { GetLastError() })) }

/// Closes a handle when it goes out of scope.
struct H(HANDLE);
impl Drop for H { fn drop(&mut self) { if !self.0.is_null() { unsafe { CloseHandle(self.0) }; } } }

/// The box's identity (made once, found again on later runs).
fn container_sid() -> Result<PSID, BoxError> {
    let name = w(CONTAINER);
    let mut sid: PSID = null_mut();
    let hr = unsafe { CreateAppContainerProfile(name.as_ptr(), w("Super App code box").as_ptr(), w("Runs the AI's code locked away").as_ptr(), null(), 0, &mut sid) };
    if hr >= 0 { return Ok(sid); }
    let hr = unsafe { DeriveAppContainerSidFromAppContainerName(name.as_ptr(), &mut sid) };
    if hr >= 0 { Ok(sid) } else { Err(BoxError::NoLock(format!("AppContainer ({hr:#x})"))) }
}

/// Let the box `mask` on `path` (and, with `inherit`, everything inside it).
fn grant(path: &Path, sid: PSID, mask: u32, inherit: bool) -> Result<(), BoxError> {
    let p = w(path.as_os_str());
    unsafe {
        let mut old: *mut ACL = null_mut();
        let mut sd: PSECURITY_DESCRIPTOR = null_mut();
        let e = GetNamedSecurityInfoW(p.as_ptr(), SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, null_mut(), null_mut(), &mut old, null_mut(), &mut sd);
        if e != 0 { return Err(BoxError::NoLock(format!("reading permissions of {} ({e})", path.display()))); }
        let ea = EXPLICIT_ACCESS_W {
            grfAccessPermissions: mask,
            grfAccessMode: GRANT_ACCESS,
            grfInheritance: if inherit { SUB_CONTAINERS_AND_OBJECTS_INHERIT } else { NO_INHERITANCE },
            Trustee: TRUSTEE_W { pMultipleTrustee: null_mut(), MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE, TrusteeForm: TRUSTEE_IS_SID, TrusteeType: TRUSTEE_IS_UNKNOWN, ptstrName: sid as *mut u16 },
        };
        let mut new: *mut ACL = null_mut();
        let e = SetEntriesInAclW(1, &ea, old, &mut new);
        if e != 0 { LocalFree(sd as _); return Err(BoxError::NoLock(format!("building permissions ({e})"))); }
        let e = SetNamedSecurityInfoW(p.as_ptr() as _, SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, null_mut(), null_mut(), new, null());
        LocalFree(new as _);
        LocalFree(sd as _);
        if e != 0 { return Err(BoxError::NoLock(format!("setting permissions of {} ({e})", path.display()))); }
    }
    Ok(())
}

fn python_dirs(python: &Path) -> Result<Vec<PathBuf>, BoxError> {
    use std::os::windows::process::CommandExt;
    // CREATE_NO_WINDOW: no black window flashes up (Ali's PX13, 2026-12-10)
    let out = std::process::Command::new(python).creation_flags(0x0800_0000).args(["-I", "-c", "import sys;print(sys.base_prefix)"]).output().map_err(|e| BoxError::NoPython(e.to_string()))?;
    if !out.status.success() { return Err(BoxError::NoPython(String::from_utf8_lossy(&out.stderr).into())); }
    let mut v = vec![PathBuf::from(String::from_utf8_lossy(&out.stdout).trim())];
    if let Some(d) = python.parent() { if !v.iter().any(|x| d.starts_with(x)) { v.push(d.to_path_buf()); } }
    Ok(v)
}

fn pipe(sa: &SECURITY_ATTRIBUTES, parent_reads: bool) -> Result<(H, H), BoxError> {
    let (mut r, mut wr): (HANDLE, HANDLE) = (null_mut(), null_mut());
    if unsafe { CreatePipe(&mut r, &mut wr, sa, 0) } == 0 { return Err(last("CreatePipe")); }
    // the parent's end must not be inherited by the box
    let parent = if parent_reads { r } else { wr };
    unsafe { SetHandleInformation(parent, HANDLE_FLAG_INHERIT, 0) };
    Ok((H(r), H(wr)))
}

pub fn spawn(b: &CodeBox, dir: &Path, l: &Limits) -> Result<Outcome, BoxError> {
    let python = crate::resolve_python(&b.python)?;
    // one box at a time makes or finds the box's identity: on a fresh computer the first box is still making it
    // while others started inside it and Windows said "file not found" (2) (Windows build 48585932556, 3 of 8 boxes)
    let sid = { let _one = SETUP.lock().unwrap_or_else(|e| e.into_inner()); container_sid()? };
    let result = run_in(sid, b, &python, dir, l);
    unsafe { FreeSid(sid) };
    result
}

/// Permission changes one at a time: two boxes starting together (two chats, or tests in parallel) changed the same
/// Python folder's permissions at once and one failed ("refused:nobox", Windows build 48315911026).
static SETUP: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// Python's folders are granted once per run of the app (thousands of files: slow to redo every time).
static GRANTED: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

fn run_in(sid: PSID, b: &CodeBox, python: &Path, dir: &Path, l: &Limits) -> Result<Outcome, BoxError> {
    {
        let _one = SETUP.lock().unwrap_or_else(|e| e.into_inner());
        let mut done = GRANTED.lock().unwrap_or_else(|e| e.into_inner());
        for d in python_dirs(python)? {
            if !done.contains(&d) { grant(&d, sid, FILE_GENERIC_READ | FILE_GENERIC_EXECUTE, true)?; done.push(d); }
        }
        grant(&b.runner, sid, FILE_GENERIC_READ, false)?;
        grant(dir, sid, FILE_ALL_ACCESS, true)?;
    }

    let mut caps: Vec<SID_AND_ATTRIBUTES> = vec![];
    let mut net_sid: PSID = null_mut();
    if l.network {
        if unsafe { ConvertStringSidToSidW(w(INTERNET_CLIENT).as_ptr(), &mut net_sid) } == 0 { return Err(last("internet permission")); }
        caps.push(SID_AND_ATTRIBUTES { Sid: net_sid, Attributes: SE_GROUP_ENABLED });
    }
    let sc = SECURITY_CAPABILITIES { AppContainerSid: sid, Capabilities: if caps.is_empty() { null_mut() } else { caps.as_mut_ptr() }, CapabilityCount: caps.len() as u32, Reserved: 0 };
    let result = launch(&sc, python, &b.runner, dir, l);
    if !net_sid.is_null() { unsafe { LocalFree(net_sid as _) }; }
    result
}

fn launch(sc: &SECURITY_CAPABILITIES, python: &Path, runner: &Path, dir: &Path, l: &Limits) -> Result<Outcome, BoxError> {
    let sa = SECURITY_ATTRIBUTES { nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: null_mut(), bInheritHandle: 1 };
    let (in_r, in_w) = pipe(&sa, false)?;
    let (out_r, out_w) = pipe(&sa, true)?;
    let (err_r, err_w) = pipe(&sa, true)?;
    drop(in_w); // the box reads nothing from the app

    unsafe {
        let mut size = 0usize;
        InitializeProcThreadAttributeList(null_mut(), 2, 0, &mut size);
        let mut buf = vec![0u8; size];
        let list = buf.as_mut_ptr() as LPPROC_THREAD_ATTRIBUTE_LIST;
        if InitializeProcThreadAttributeList(list, 2, 0, &mut size) == 0 { return Err(last("attribute list")); }
        let handles = [in_r.0, out_w.0, err_w.0];
        let ok = UpdateProcThreadAttribute(list, 0, PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES as usize, sc as *const _ as *const c_void, std::mem::size_of::<SECURITY_CAPABILITIES>(), null_mut(), null()) != 0
            && UpdateProcThreadAttribute(list, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize, handles.as_ptr() as *const c_void, std::mem::size_of_val(&handles), null_mut(), null()) != 0;
        if !ok { DeleteProcThreadAttributeList(list); return Err(last("box attributes")); }

        let mut si: STARTUPINFOEXW = std::mem::zeroed();
        si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        si.StartupInfo.hStdInput = in_r.0;
        si.StartupInfo.hStdOutput = out_w.0;
        si.StartupInfo.hStdError = err_w.0;
        si.lpAttributeList = list;

        let q = |p: &Path| format!("\"{}\"", p.display());
        // -X utf8: Arabic in and out of the run (-I ignores PYTHONIOENCODING; Windows pipes are cp1252 otherwise)
        let mut cmd = w(format!("{} -X utf8 -I {} {}", q(python), q(runner), q(dir)));
        let sysroot = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        let tmp = dir.join("tmp");
        let py_dir = python.parent().map(|d| d.display().to_string()).unwrap_or_default();
        // Windows adds its own box folders to this list when it starts a process in the box
        // (AppContainer): it looks for LOCALAPPDATA and USERPROFILE there, and fails with error 203
        // ("environment option not found") when they are missing. The names must also be sorted.
        let mut vars: Vec<(String, String)> = vec![
            ("SystemRoot".into(), sysroot.clone()),
            ("TEMP".into(), tmp.display().to_string()),
            ("TMP".into(), tmp.display().to_string()),
            ("PYTHONIOENCODING".into(), "utf-8".into()),
            ("PATH".into(), format!("{py_dir};{sysroot}\\System32")),
        ];
        for k in ["LOCALAPPDATA", "USERPROFILE", "APPDATA", "SystemDrive", "USERNAME"] {
            if let Ok(v) = std::env::var(k) {
                vars.push((k.into(), v));
            }
        }
        let env = crate::env_block(&vars);
        let cwd = w(dir.as_os_str());
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        let flags = EXTENDED_STARTUPINFO_PRESENT | CREATE_SUSPENDED | CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT;
        let made = CreateProcessW(null(), cmd.as_mut_ptr(), null(), null(), 1, flags, env.as_ptr() as *const c_void, cwd.as_ptr(), &si.StartupInfo, &mut pi);
        DeleteProcThreadAttributeList(list);
        if made == 0 { return Err(last("starting Python in the box")); }
        let (proc_h, thread_h) = (H(pi.hProcess), H(pi.hThread));
        drop((in_r, out_w, err_w)); // the box has its copies now

        // the Job Object: one process, memory limit, killed when the app lets go
        let job = H(CreateJobObjectW(null(), null()));
        if job.0.is_null() { TerminateProcessSafe(&proc_h); return Err(last("job object")); }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_ACTIVE_PROCESS | JOB_OBJECT_LIMIT_JOB_MEMORY | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
        info.BasicLimitInformation.ActiveProcessLimit = 1;
        info.JobMemoryLimit = (l.memory_mb as usize) * 1024 * 1024;
        let set = SetInformationJobObject(job.0, JobObjectExtendedLimitInformation, &info as *const _ as *const c_void, std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32);
        if set == 0 || AssignProcessToJobObject(job.0, proc_h.0) == 0 { TerminateProcessSafe(&proc_h); return Err(last("job limits")); }
        ResumeThread(thread_h.0);

        let cap = l.output_kb * 1024;
        let (o, e) = (File::from_raw_handle(out_r.0 as _), File::from_raw_handle(err_r.0 as _));
        std::mem::forget(out_r);
        std::mem::forget(err_r); // now owned by the Files
        let to = std::thread::spawn(move || read_capped(o, cap));
        let te = std::thread::spawn(move || read_capped(e, cap));
        let ms = (l.seconds * 1000).min(u32::MAX as u64 - 1) as u32;
        let timed_out = WaitForSingleObject(proc_h.0, ms) == WAIT_TIMEOUT;
        if timed_out { TerminateJobObject(job.0, 1); WaitForSingleObject(proc_h.0, INFINITE); }
        let mut code: u32 = 0;
        let got = GetExitCodeProcess(proc_h.0, &mut code) != 0;
        drop(job); // kills anything left
        let (stdout, c1) = to.join().unwrap_or_default();
        let (stderr, c2) = te.join().unwrap_or_default();
        Ok(Outcome { exit: if timed_out || !got { None } else { Some(code as i32) }, stdout, stderr, timed_out, cut: c1 || c2, ..Default::default() })
    }
}

#[allow(non_snake_case)]
fn TerminateProcessSafe(p: &H) { unsafe { windows_sys::Win32::System::Threading::TerminateProcess(p.0, 1) }; }
