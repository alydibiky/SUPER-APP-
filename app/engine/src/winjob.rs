//! Windows "job object": every server process is put in a job that Windows closes when the app's
//! last handle to it goes away, even if the app crashes or is ended in Task Manager. Then the
//! ~76 GB model memory is always given back. On other systems this does nothing.

use std::process::Child;

#[cfg(windows)]
pub struct KillOnClose(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
unsafe impl Send for KillOnClose {}

#[cfg(windows)]
impl KillOnClose {
    pub fn new() -> Option<Self> {
        use windows_sys::Win32::System::JobObjects::*;
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return None;
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let ok = SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            if ok == 0 {
                windows_sys::Win32::Foundation::CloseHandle(job);
                return None;
            }
            Some(KillOnClose(job))
        }
    }

    /// Put a started server in the job. Returns false if Windows refused (the app still works;
    /// the server is then only stopped by the normal clean shutdown).
    pub fn add(&self, child: &Child) -> bool {
        use std::os::windows::io::AsRawHandle;
        unsafe { windows_sys::Win32::System::JobObjects::AssignProcessToJobObject(self.0, child.as_raw_handle() as _) != 0 }
    }
}

#[cfg(windows)]
impl Drop for KillOnClose {
    fn drop(&mut self) {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}

#[cfg(not(windows))]
pub struct KillOnClose;

#[cfg(not(windows))]
impl KillOnClose {
    pub fn new() -> Option<Self> {
        None
    }
    pub fn add(&self, _child: &Child) -> bool {
        false
    }
}
