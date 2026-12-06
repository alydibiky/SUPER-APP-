//! W-U1/W-U2 (Ali's OK, 2026-12-06): the first-run "Laptop check": installed memory, graphics, GPU memory
//! and free disk, read from Windows itself, and code's verdict on each line. GPU memory is a Windows/MyASUS
//! setting the app cannot change, so when it is too low the wizard guides Ali step by step and checks again.

use std::path::Path;

/// What the laptop has. None = Windows didn't say (shown as "not known", never guessed).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hw {
    /// Memory installed in the laptop (not what Windows keeps after the GPU's share).
    pub ram_mb: Option<u64>,
    pub gpu_name: Option<String>,
    /// Memory set aside for the graphics chip (MyASUS "Memory allocated to GPU").
    pub gpu_mb: Option<u64>,
    pub free_mb: Option<u64>,
}

/// What the models need.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Need { pub ram_mb: u64, pub gpu_mb: u64, pub disk_mb: u64 }

/// Ali's daily GPU memory setting (docs/MODELS.md; the OK'd wizard guide says "→ 64 GB").
pub const GPU_TARGET_GB: u64 = 64;
/// 64 GB for the GPU + 32 GB for Windows.
pub const RAM_NEED_GB: u64 = 96;

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// ram | gpu | gpu_mem | disk
    pub key: &'static str,
    pub mb: Option<u64>,
    pub name: Option<String>,
    /// ok | low | unknown
    pub state: &'static str,
}

/// Code's verdict, one line each. A value a little under the target (Windows reports 63.9 GB for a
/// 64 GB setting) still counts: 2 % tolerance.
pub fn check(hw: &Hw, need: Need) -> Vec<Row> {
    let judge = |have: Option<u64>, want: u64| match have { None => "unknown", Some(h) if h * 100 >= want * 98 => "ok", Some(_) => "low" };
    vec![
        Row { key: "ram", mb: hw.ram_mb, name: None, state: judge(hw.ram_mb, need.ram_mb) },
        Row { key: "gpu", mb: None, name: hw.gpu_name.clone(), state: if hw.gpu_name.is_some() { "ok" } else { "unknown" } },
        Row { key: "gpu_mem", mb: hw.gpu_mb, name: None, state: judge(hw.gpu_mb, need.gpu_mb) },
        Row { key: "disk", mb: hw.free_mb, name: None, state: match hw.free_mb { None => "unknown", Some(f) if f >= need.disk_mb => "ok", Some(_) => "low" } },
    ]
}

/// Room for the models plus 10 % (the downloads are checked again before each byte, `download::space_check`).
pub fn need_for(models_mb: u64) -> Need {
    Need { ram_mb: RAM_NEED_GB * 1024, gpu_mb: GPU_TARGET_GB * 1024, disk_mb: models_mb + models_mb / 10 }
}

/// Read this laptop now. `disk`: the folder the models go to.
/// B3: how much graphics memory the engine may plan with. Ali's own setting (SUPERAPP_BUDGET_GB, for
/// testing) wins; else what Windows reports for the GPU (64 GB now, 96 GB later: then the brain and Jais
/// both stay loaded by themselves); else, when it can't be read, the 64 GB the wizard asks for.
/// Never a guess bigger than the target: a plan that is too big makes a load fail halfway.
pub fn engine_budget_mb(setting_gb: Option<u64>, gpu_mb: Option<u64>) -> u64 {
    setting_gb.map(|g| g * 1024).or(gpu_mb.filter(|m| *m > 0)).unwrap_or(GPU_TARGET_GB * 1024)
}

/// Only the GPU part of `read` (quick: a few registry values).
pub fn gpu_mb() -> Option<u64> {
    gpu().map(|(_, m)| m)
}

pub fn read(disk: &Path) -> Hw {
    let (gpu_name, gpu_mb) = gpu().map(|(n, m)| (Some(n), Some(m))).unwrap_or((None, None));
    Hw { ram_mb: ram_mb(), gpu_name, gpu_mb, free_mb: crate::download::free_space(disk).map(|b| b / (1024 * 1024)) }
}

#[cfg(windows)]
fn ram_mb() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::GetPhysicallyInstalledSystemMemory;
    let mut kb: u64 = 0;
    // SAFETY: the out pointer is a valid u64 for the call.
    let ok = unsafe { GetPhysicallyInstalledSystemMemory(&mut kb) };
    (ok != 0 && kb > 0).then_some(kb / 1024)
}

#[cfg(not(windows))]
fn ram_mb() -> Option<u64> {
    let t = std::fs::read_to_string("/proc/meminfo").ok()?;
    t.lines().find(|l| l.starts_with("MemTotal:"))?.split_whitespace().nth(1)?.parse::<u64>().ok().map(|kb| kb / 1024)
}

/// The display adapters Windows lists (Device Manager's "Display adapters" class), each with its name and
/// the memory the driver reports; the one with the most memory wins (the basic display driver is skipped).
#[cfg(windows)]
fn gpu() -> Option<(String, u64)> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_BINARY, RRF_RT_REG_DWORD, RRF_RT_REG_QWORD, RRF_RT_REG_SZ};
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let mut best: Option<(String, u64)> = None;
    for i in 0..16 {
        let key = wide(&format!("SYSTEM\\CurrentControlSet\\Control\\Class\\{{4d36e968-e325-11ce-bfc1-08002be10318}}\\{i:04}"));
        let mut buf = [0u16; 256];
        let mut size = (buf.len() * 2) as u32;
        // SAFETY: every pointer is valid for the call; sizes are in bytes as the API wants.
        let ok = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), wide("DriverDesc").as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr() as *mut _, &mut size) };
        if ok != 0 { continue; }
        let name = String::from_utf16_lossy(&buf[..(size as usize / 2).saturating_sub(1)]);
        if name.contains("Microsoft Basic") { continue; }
        let mut mem: u64 = 0;
        let mut size = 8u32;
        let q = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), wide("HardwareInformation.qwMemorySize").as_ptr(), RRF_RT_REG_QWORD | RRF_RT_REG_BINARY, std::ptr::null_mut(), &mut mem as *mut u64 as *mut _, &mut size) };
        if q != 0 {
            let mut m32: u32 = 0;
            let mut size = 4u32;
            let d = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), wide("HardwareInformation.MemorySize").as_ptr(), RRF_RT_REG_DWORD | RRF_RT_REG_BINARY, std::ptr::null_mut(), &mut m32 as *mut u32 as *mut _, &mut size) };
            if d == 0 { mem = m32 as u64; }
        }
        let mb = mem / (1024 * 1024);
        if best.as_ref().is_none_or(|(_, b)| mb > *b) { best = Some((name, mb)); }
    }
    best
}

#[cfg(not(windows))]
fn gpu() -> Option<(String, u64)> { None }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_mock_up_example() {
        // 128 GB, Radeon 8060S, GPU memory 4 GB (too low), 612 GB free; models 89.7 GB
        let hw = Hw { ram_mb: Some(128 * 1024), gpu_name: Some("AMD Radeon(TM) 8060S Graphics".into()), gpu_mb: Some(4096), free_mb: Some(612 * 1024) };
        let rows = check(&hw, need_for(91_850));
        assert_eq!(rows.iter().map(|r| r.state).collect::<Vec<_>>(), vec!["ok", "ok", "low", "ok"]);
        let fixed = Hw { gpu_mb: Some(65_400), ..hw };
        assert_eq!(check(&fixed, need_for(91_850))[2].state, "ok", "63.9 GB reported for 64 GB still counts");
        assert_eq!(check(&Hw::default(), need_for(1))[0].state, "unknown", "not known is never guessed");
    }
}
