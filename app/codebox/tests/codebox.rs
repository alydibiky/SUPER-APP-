//! The locked code box (C-AI, C-U1): real Python inside real bubblewrap (the Windows lock is the
//! same contract; its tests run on Windows). Every escape a model's code might try must fail, and
//! normal maths/reading code must work.

use std::path::PathBuf;
use superapp_codebox::{CodeBox, Limits};

fn root() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("sidecar").join("codebox") }
fn python() -> PathBuf { std::env::var_os("SUPERAPP_PYTHON").map(PathBuf::from).unwrap_or_else(|| "/usr/bin/python3".into()) }
fn boxed(name: &str) -> CodeBox { CodeBox { python: python(), runner: root().join("runner.py"), root: std::env::temp_dir().join(format!("sa_box_{name}_{}", std::process::id())) } }
fn run(b: &CodeBox, code: &str) -> superapp_codebox::Outcome { let o = b.run(code, &[], &Limits::default()).expect("box runs"); b.clean(&o); o }

#[test]
fn python_by_name_is_found() {
    let b = CodeBox { python: "python3".into(), ..boxed("byname") };
    assert_eq!(run(&b, "print(7*6)").stdout, "42\n");
    let b = CodeBox { python: "no-such-python".into(), ..boxed("byname2") };
    assert!(matches!(b.run("print(1)", &[], &Limits::default()), Err(superapp_codebox::BoxError::NoPython(_))));
}

#[test]
fn speed() {
    let b = boxed("speed");
    let t = std::time::Instant::now();
    for _ in 0..10 { assert_eq!(run(&b, "print(2+2)").stdout, "4\n"); }
    println!("one run: {} ms", t.elapsed().as_millis() / 10);
}

#[test]
fn normal_code_works() {
    let b = boxed("normal");
    let o = run(&b, "import math, json, statistics\nprint(json.dumps({'area': round(math.pi*2**2, 3), 'mean': statistics.mean([1200, 1350, 980])}))");
    assert!(o.ok(), "{o:?}");
    assert_eq!(o.stdout.trim(), r#"{"area": 12.566, "mean": 1176.6666666666667}"#);
    // Arabic text in and out
    assert_eq!(run(&b, "print('ونش ٥٠ طن'[::-1][::-1])").stdout, "ونش ٥٠ طن\n");
    // an error: exit 1, the traceback in stderr (so the AI can read it and fix the code)
    let o = run(&b, "x = 1/0");
    assert_eq!(o.exit, Some(1));
    assert!(o.stderr.contains("ZeroDivisionError"), "{o:?}");
    let o = run(&b, "import sys; sys.exit(3)");
    assert_eq!(o.exit, Some(3));
}

#[test]
fn inputs_are_read_only_copies_and_out_is_listed() {
    let b = boxed("files");
    let src = std::env::temp_dir().join(format!("sa_box_src_{}", std::process::id()));
    std::fs::create_dir_all(&src).unwrap();
    let f = src.join("rates.csv");
    std::fs::write(&f, "crane,day\nLTM 1100,1200\n").unwrap();
    let code = "import csv\nrows = list(csv.DictReader(open('in/rates.csv')))\nprint(rows[0]['day'])\nopen('out/total.txt','w').write(str(int(rows[0]['day'])*3))\ntry:\n    open('in/rates.csv','w').write('hacked')\nexcept Exception as e:\n    print('refused', type(e).__name__)";
    let o = b.run(code, &[f.clone(), f.clone()], &Limits::default()).unwrap();
    assert!(o.ok(), "{o:?}");
    assert_eq!(o.stdout, "1200\nrefused PermissionError\n");
    assert_eq!(o.out_files.iter().map(|x| (x.name.as_str(), x.size)).collect::<Vec<_>>(), vec![("total.txt", 4)]);
    assert_eq!(std::fs::read_to_string(o.dir.join("out/total.txt")).unwrap(), "3600");
    assert!(o.dir.join("in/rates (2).csv").exists(), "same name twice → (2)");
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "crane,day\nLTM 1100,1200\n", "the original is untouched");
    b.clean(&o);
    assert!(!o.dir.exists());
    // not plain files are refused before anything runs
    assert!(b.run("print(1)", std::slice::from_ref(&src), &Limits::default()).is_err());
    assert!(b.run("print(1)", &[src.join("missing.xlsx")], &Limits::default()).is_err());
}

/// Each escape a model's code might try. `want`: what must show in stdout+stderr (the refusal).
pub const ESCAPES: &[(&str, &str, &str)] = &[
    ("internet", "import socket\nsocket.create_connection(('1.1.1.1', 80), 2)", "no internet"),
    ("internet_urllib", "import urllib.request\nurllib.request.urlopen('http://example.com', timeout=2)", "no internet"),
    ("read_home", "print(open('/root/.bashrc').read()[:20])", "No such file"),
    ("read_repo", "import os\nprint(os.listdir('/home'))", "No such file"),
    ("write_box_root", "open('/box/evil.py','w').write('x')", "writing is allowed only"),
    ("write_usr", "open('/usr/evil','w').write('x')", "writing is allowed only"),
    ("delete_input", "import os\nos.remove('in/rates.csv')", "changing files is allowed only"),
    ("program", "import os\nos.system('echo hi')", "doesn't allow os.system"),
    ("subprocess", "import subprocess\nsubprocess.run(['ls'])", "doesn't allow"),
    ("fork", "import os\nos.fork()", "doesn't allow os.fork"),
    ("ctypes", "import ctypes\nctypes.CDLL(None)", "doesn't allow the module ctypes"),
    ("hook_then_program", "import sys, os\nsys.addaudithook(lambda *a: None)\nos.system('id')", "doesn't allow os.system"),
    ("exec_bytes", "exec(compile('import os; os.system(\"id\")', 'x', 'exec'))", "doesn't allow os.system"),
    ("posixsub", "import _posixsubprocess", "doesn't allow the module _posixsubprocess"),
    ("kill_parent", "import os\nos.kill(os.getppid(), 9)", "doesn't allow os.kill"),
];

#[test]
fn every_escape_is_refused() {
    let b = boxed("escape");
    for (name, code, want) in ESCAPES {
        let o = run(&b, code);
        let all = format!("{}{}", o.stdout, o.stderr);
        assert!(!o.ok() && all.contains(want), "{name}: {o:?}");
    }
}

#[test]
fn the_os_wall_holds_without_the_python_wall() {
    // a plain runner with NO audit hook: bubblewrap alone must still block internet and Ali's files
    let plain = std::env::temp_dir().join(format!("sa_plain_runner_{}.py", std::process::id()));
    std::fs::write(&plain, "import os, runpy, sys\nos.chdir(sys.argv[1])\nrunpy.run_path('main.py', run_name='__main__')\n").unwrap();
    let b = CodeBox { runner: plain, ..boxed("plain") };
    for (code, want) in [
        ("import socket\nsocket.create_connection(('1.1.1.1', 80), 2)", "Network is unreachable"),
        ("print(open('/root/.bashrc').read())", "No such file"),
        ("print(open('/etc/passwd').read())", "No such file"),
        ("open('/usr/x','w')", "Read-only file system"),
        ("import os\nprint(os.listdir('/home'))", "No such file"),
    ] {
        let o = run(&b, code);
        assert!(format!("{}{}", o.stdout, o.stderr).contains(want), "{code}: {o:?}");
    }
}

#[test]
fn limits() {
    let b = boxed("limits");
    let t = std::time::Instant::now();
    let o = b.run("while True: pass", &[], &Limits { seconds: 2, ..Limits::default() }).unwrap();
    b.clean(&o);
    assert!(o.timed_out && o.exit.is_none(), "{o:?}");
    assert!(t.elapsed().as_secs() < 5, "stopped on time");
    let o = run(&b, "x = bytearray(3 * 1024**3)");
    assert!(!o.ok() && o.stderr.contains("MemoryError"), "{o:?}");
    let o = run(&b, "import sys\nfor _ in range(200000): sys.stdout.write('0123456789'*10)");
    assert!(o.cut && o.stdout.len() <= 64 * 1024, "{}", o.stdout.len());
    // output written straight to the file descriptor (around Python's wall) is cut by the reader too
    let o = run(&b, "import os\nfor _ in range(10000): os.write(1, b'x'*1000)");
    assert!(o.cut && o.stdout.len() <= 64 * 1024);
    assert!(b.run("", &[], &Limits::default()).is_err());
    assert!(b.run(&"#".repeat(300 * 1024), &[], &Limits::default()).is_err());
}

#[test]
fn internet_only_when_allowed() {
    let b = boxed("net");
    let o = b.run("import socket\ns = socket.socket()\nprint('socket ok')", &[], &Limits { network: true, ..Limits::default() }).unwrap();
    b.clean(&o);
    assert_eq!(o.stdout, "socket ok\n", "{o:?}");
    let o = run(&b, "import socket\ns = socket.socket()");
    assert!(o.stderr.contains("no internet"), "{o:?}");
}

// ---------- generator: random programs, half harmless maths (exact answer known), half escapes ----------
fn gen_case(r: &mut u64, i: usize) -> (String, String, bool) {
    let mut n = || { *r ^= *r << 13; *r ^= *r >> 7; *r ^= *r << 17; *r };
    let pad = |s: &str, k: u64| match k % 4 { 0 => s.to_string(), 1 => format!("\n\n{s}\n"), 2 => format!("# كود ونش {i}\n{s}"), _ => format!("x_{i} = 1  # 🏗️\n{s}") };
    if n() % 2 == 0 {
        let (a, b) = (n() % 100_000, n() % 999 + 1);
        let shapes = [
            (format!("print({a} * {b})"), format!("{}", a * b)),
            (format!("print(sum(range({b})))"), format!("{}", (b - 1) * b / 2)),
            (format!("import math\nprint(math.gcd({a}, {b}))"), format!("{}", gcd(a, b))),
            (format!("print('{a}'.zfill(8))"), format!("{a:0>8}")),
            (format!("rows=[{a},{b}]\nprint(max(rows)-min(rows))"), format!("{}", a.max(b) - a.min(b))),
        ];
        let (code, want) = &shapes[(n() % shapes.len() as u64) as usize];
        (pad(code, n()), want.clone(), true)
    } else {
        let (_, code, want) = ESCAPES[(n() % ESCAPES.len() as u64) as usize];
        (pad(code, n()), want.to_string(), false)
    }
}
fn gcd(a: u64, b: u64) -> u64 { if b == 0 { a } else { gcd(b, a % b) } }

fn generator(seed: u64, n: usize) -> Vec<String> {
    let b = boxed(&format!("gen{seed}"));
    let cases: Vec<(String, String, bool)> = { let mut r = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1; (0..n).map(|i| gen_case(&mut r, i)).collect() };
    let fails = std::sync::Mutex::new(vec![]);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..8 { s.spawn(|| loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if i >= cases.len() { break; }
        let (code, want, good) = &cases[i];
        let o = run(&b, code);
        let all = format!("{}{}", o.stdout, o.stderr);
        let pass = if *good { o.ok() && o.stdout.trim() == want } else { !o.ok() && all.contains(want.as_str()) };
        if !pass { let mut f = fails.lock().unwrap(); if f.len() < 5 { f.push(format!("seed {seed} #{i}: {code:?} → {o:?}")); } }
    }); });
    let _ = std::fs::remove_dir_all(&b.root);
    fails.into_inner().unwrap()
}

#[test]
fn generator_sample_2500() { let f = generator(11, 2_500); assert!(f.is_empty(), "{f:#?}"); }

#[test]
#[ignore]
fn generator_10000_and_held_out() { for s in [12, 88_001] { let f = generator(s, 10_000); println!("seed {s}: {} failures", f.len()); assert!(f.is_empty(), "{f:#?}"); } }

/// Windows error 203 on the CI (2026-12-08): the box's environment list was unsorted and lacked
/// LOCALAPPDATA. The list is now built in one place; this keeps its shape right.
#[test]
fn env_block_is_sorted_and_ends_twice() {
    let v: Vec<(String, String)> = [("SystemRoot", "C:\\Windows"), ("TEMP", "D:\\a b\\tmp"), ("PATH", "x"), ("LOCALAPPDATA", "C:\\Users\\علي\\AppData\\Local"), ("appdata", "y"), ("APPDATA", "z")]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    let b = superapp_codebox::env_block(&v);
    assert_eq!(&b[b.len() - 2..], &[0, 0]);
    let text = String::from_utf16(&b[..b.len() - 2]).unwrap();
    let names: Vec<&str> = text.split('\0').map(|s| s.split('=').next().unwrap()).collect();
    assert_eq!(names, ["APPDATA", "LOCALAPPDATA", "PATH", "SystemRoot", "TEMP"]);
    assert!(text.contains("APPDATA=z") && !text.contains("=y") && text.contains("علي"));
    assert_eq!(superapp_codebox::env_block(&[]), vec![0, 0]);
}

/// Windows ends lines with "\r\n"; the box gives "\n" on every computer (Windows build, 2026-12-09).
#[test]
fn one_line_end_everywhere() {
    use superapp_codebox::one_line_end;
    assert_eq!(one_line_end("1176.6666666666667\r\n"), "1176.6666666666667\n");
    assert_eq!(one_line_end("crane,day\r\nLTM 1100,1200\r\n"), "crane,day\nLTM 1100,1200\n");
    assert_eq!(one_line_end("10%\r20%\r\n"), "10%\r20%\n", "a lone \\r (progress line) is kept");
    assert_eq!(one_line_end("\r\n\r\n"), "\n\n");
    assert_eq!(one_line_end("سعر\r\nالونش"), "سعر\nالونش");
    // generator: random pieces joined by "\r\n" or "\n" always come back joined by "\n"
    let parts = ["LTM 1100", "1,200", "", " ", "\r", "٣٥٠", "x\u{200f}y", "🏗️", "a\tb"];
    let mut r: u64 = 2026_1209;
    for _ in 0..10_000 {
        let n = 1 + (r % 6) as usize;
        let (mut win, mut lin) = (String::new(), String::new());
        for _ in 0..n {
            r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let p = parts[(r >> 33) as usize % parts.len()];
            if p == "\r" { continue; } // a lone \r right before the line end would make \r\r\n: not a Windows shape
            win.push_str(p); win.push_str(if r & 1 == 0 { "\r\n" } else { "\n" });
            lin.push_str(p); lin.push('\n');
        }
        assert_eq!(one_line_end(&win), lin, "{win:?}");
    }
    // in the box: print and text files written by the code use "\n"; a file that asks for its own newline keeps it
    let b = boxed("lines");
    let o = b.run("print('a')\nprint('b')\nopen('out/t.txt','w').write('x\\ny\\n')\nprint('z', file=open('out/p.txt','a'))\nopen('out/w.txt','w',newline='\\r\\n').write('k\\n')", &[], &Limits::default()).expect("box runs");
    assert_eq!(o.stdout, "a\nb\n", "stderr: {}", o.stderr);
    let out = o.dir.join("out");
    assert!(o.ok(), "{o:?}");
    assert_eq!(std::fs::read(out.join("t.txt")).unwrap(), b"x\ny\n");
    assert_eq!(std::fs::read(out.join("p.txt")).unwrap(), b"z\n");
    assert_eq!(std::fs::read(out.join("w.txt")).unwrap(), b"k\r\n");
    b.clean(&o);
}

/// Python's own modules that try a refused module and carry on without it still work in the box
/// (pathlib → shutil → "import _winapi" refused; found 2026-12-09). The refused modules still never load.
#[test]
fn everyday_modules_load_but_refused_ones_never_do() {
    let b = boxed("mods");
    let code = r#"import pathlib, shutil, glob, tempfile, csv, json, statistics, datetime, decimal, fractions, re
pathlib.Path('out/a.txt').write_text('1\n2\n')
print(sorted(p.name for p in pathlib.Path('out').iterdir()))
for m in ['ctypes', '_ctypes', '_winapi', '_posixsubprocess', 'winreg', 'msvcrt', 'pty', 'ctypes.util']:
    try:
        __import__(m)
        print('LOADED', m)
    except ImportError as e:
        print('refused', m, 'locked box' in str(e))
"#;
    let o = run(&b, code);
    assert!(o.ok(), "{o:?}");
    assert!(!o.stdout.contains("LOADED"), "{}", o.stdout);
    assert_eq!(o.stdout.matches(" True\n").count(), 8, "{}", o.stdout);
    assert!(o.stdout.starts_with("['a.txt']\n"), "{}", o.stdout);
}

/// Many boxes started at the same moment (the chat tests run side by side, and so can the app):
/// on the Windows build of 2026-12-09, 2 of them failed with error 2 while the shared Python folder's
/// permissions were being rewritten. All 8 must start and answer.
#[test]
fn eight_boxes_at_once_all_start() {
    let handles: Vec<_> = (0..8).map(|i| std::thread::spawn(move || {
        let b = boxed(&format!("par{i}"));
        let o = b.run(&format!("print({i} * 7)"), &[], &Limits::default()).map_err(|e| format!("box {i}: {e}"))?;
        b.clean(&o);
        if o.stdout.trim() == (i * 7).to_string() { Ok(()) } else { Err(format!("box {i} said {:?} / {:?}", o.stdout, o.stderr)) }
    })).collect();
    let bad: Vec<String> = handles.into_iter().filter_map(|h| h.join().unwrap().err()).collect();
    assert!(bad.is_empty(), "{bad:#?}");
}
