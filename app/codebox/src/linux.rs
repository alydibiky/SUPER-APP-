//! Linux lock (the build server's tests; Ali's laptop uses windows.rs): bubblewrap gives the code
//! its own empty world: no network (unless allowed), no home folder, only /usr read-only, the run's
//! folder as /box (with /box/in read-only), and it dies with the app.

use crate::{read_capped, BoxError, CodeBox, Limits, Outcome};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn which(cmd: &str) -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join(cmd)).find(|f| f.is_file()))
}

/// The folder Python's own files live in (bound read-only inside the box).
fn python_home(python: &Path) -> Result<PathBuf, BoxError> {
    let out = Command::new(python).args(["-I", "-c", "import sys;print(sys.base_prefix)"]).output().map_err(|e| BoxError::NoPython(e.to_string()))?;
    if !out.status.success() { return Err(BoxError::NoPython(String::from_utf8_lossy(&out.stderr).into())); }
    Ok(PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()))
}

pub fn spawn(b: &CodeBox, dir: &Path, l: &Limits) -> Result<Outcome, BoxError> {
    let bwrap = which("bwrap").ok_or_else(|| BoxError::NoLock("bwrap is not installed".into()))?;
    let python = crate::resolve_python(&b.python)?;
    let home = python_home(&python)?;
    let mut c = Command::new(bwrap);
    c.args(["--unshare-all", "--die-with-parent", "--new-session", "--clearenv"]);
    if l.network { c.arg("--share-net"); }
    c.args(["--ro-bind", "/usr", "/usr", "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
    for top in ["/lib", "/lib64", "/bin", "/sbin"] {
        let p = Path::new(top);
        match std::fs::read_link(p) {
            Ok(t) => { c.args(["--symlink"]).arg(t).arg(top); }
            Err(_) if p.is_dir() => { c.args(["--ro-bind", top, top]); }
            Err(_) => {}
        }
    }
    if !home.starts_with("/usr") { c.arg("--ro-bind").arg(&home).arg(&home); }
    if let Some(d) = python.parent().filter(|d| !d.starts_with("/usr") && !d.starts_with(&home)) { c.arg("--ro-bind").arg(d).arg(d); }
    if l.network {
        for f in ["/etc/resolv.conf", "/etc/hosts", "/etc/nsswitch.conf", "/etc/ssl", "/etc/ca-certificates"] {
            if Path::new(f).exists() { c.args(["--ro-bind", f, f]); }
        }
    }
    c.arg("--bind").arg(dir).arg("/box");
    c.arg("--ro-bind").arg(dir.join("in")).arg("/box/in");
    c.arg("--ro-bind").arg(&b.runner).arg("/runner.py");
    c.args(["--chdir", "/box", "--setenv", "PATH", "/usr/bin", "--setenv", "HOME", "/box/tmp", "--setenv", "LANG", "C.UTF-8", "--setenv", "PYTHONIOENCODING", "utf-8"]);
    c.arg(&python).args(["-I", "-X", "utf8", "/runner.py", "/box"]); // -I ignores PYTHONIOENCODING: UTF-8 must be an option
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = c.spawn().map_err(|e| BoxError::NoLock(e.to_string()))?;
    let cap = l.output_kb * 1024;
    let (o, e) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    let to = std::thread::spawn(move || read_capped(o, cap));
    let te = std::thread::spawn(move || read_capped(e, cap));
    let deadline = Instant::now() + Duration::from_secs(l.seconds);
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if Instant::now() >= deadline => { timed_out = true; let _ = child.kill(); break child.wait().ok(); }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(_) => break None,
        }
    };
    let (stdout, c1) = to.join().unwrap_or_default();
    let (stderr, c2) = te.join().unwrap_or_default();
    Ok(Outcome { exit: if timed_out { None } else { status.and_then(|s| s.code()) }, stdout, stderr, timed_out, cut: c1 || c2, ..Default::default() })
}
