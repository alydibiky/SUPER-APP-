//! The engine as a quiet Windows service (`service.rs`): the task XML, the Run key line, start and undo.
//!
//! Checked with things that are NOT the code under test: quick-xml (an independent XML reader) reads the
//! XML back, and `argv` below is a separate copy of Windows' CommandLineToArgvW rules that splits the
//! command lines again. Generator: `SVC_N` cases (default 2,500), seed `SVC_SEED` (default 2212).

use quick_xml::events::Event;
use quick_xml::Reader;
use superapp_engine::backoff::RestartPolicy;
use superapp_engine::rng::Rng;
use superapp_engine::service::*;
use std::collections::{HashMap, HashSet};

/// Every element's text, by its path, e.g. "Task/Actions/Exec/Command" → [text]. Panics if the XML is not well formed.
type Texts = HashMap<String, Vec<String>>;

fn read_xml(x: &str) -> (Texts, Vec<(String, String)>) {
    let mut r = Reader::from_str(x);
    r.config_mut().check_end_names = true;
    let mut path: Vec<String> = vec![];
    let mut text: HashMap<String, Vec<String>> = HashMap::new();
    let mut root_attrs = vec![];
    let mut cur = String::new();
    loop {
        match r.read_event().expect("XML must be well formed") {
            Event::Start(e) => {
                let name = e.name().as_ref().to_string();
                if path.is_empty() {
                    for a in e.attributes() {
                        let a = a.unwrap();
                        root_attrs.push((a.key.as_ref().to_string(), a.value.to_string()));
                    }
                }
                path.push(name);
                cur.clear();
            }
            Event::Text(t) => cur.push_str(&t),
            Event::GeneralRef(g) => {
                let n = g.to_string();
                cur.push_str(match n.as_str() { "amp" => "&", "lt" => "<", "gt" => ">", "quot" => "\"", "apos" => "'", o => panic!("unknown entity {o}") });
            }
            Event::End(_) => {
                text.entry(path.join("/")).or_default().push(cur.clone());
                cur.clear();
                path.pop();
            }
            Event::Eof => break,
            Event::Empty(_) => panic!("no empty elements expected"),
            _ => {}
        }
    }
    assert!(path.is_empty(), "every element closed");
    (text, root_attrs)
}

/// Windows' command-line splitting (CommandLineToArgvW / the C runtime, 2008+ rules), written again
/// from the docs: the program name is read without escapes; then backslashes count only before a quote.
fn argv(line: &str) -> Vec<String> {
    let c: Vec<char> = line.chars().collect();
    let mut i = 0;
    let mut out = vec![];
    // program name
    let mut prog = String::new();
    if c.first() == Some(&'"') {
        i = 1;
        while i < c.len() && c[i] != '"' {
            prog.push(c[i]);
            i += 1;
        }
        i += 1;
    } else {
        while i < c.len() && c[i] != ' ' && c[i] != '\t' {
            prog.push(c[i]);
            i += 1;
        }
    }
    out.push(prog);
    out.extend(args_of(&c[i..]));
    out
}

fn args_of(c: &[char]) -> Vec<String> {
    let mut out = vec![];
    let mut i = 0;
    loop {
        while i < c.len() && (c[i] == ' ' || c[i] == '\t') {
            i += 1;
        }
        if i >= c.len() {
            return out;
        }
        let mut a = String::new();
        let mut inq = false;
        while i < c.len() {
            if !inq && (c[i] == ' ' || c[i] == '\t') {
                break;
            }
            if c[i] == '\\' {
                let mut n = 0;
                while i < c.len() && c[i] == '\\' {
                    n += 1;
                    i += 1;
                }
                if i < c.len() && c[i] == '"' {
                    a.push_str(&"\\".repeat(n / 2));
                    if n % 2 == 1 {
                        a.push('"');
                        i += 1;
                    }
                } else {
                    a.push_str(&"\\".repeat(n));
                }
                continue;
            }
            if c[i] == '"' {
                if inq && i + 1 < c.len() && c[i + 1] == '"' {
                    a.push('"');
                    i += 2;
                    continue;
                }
                inq = !inq;
                i += 1;
                continue;
            }
            a.push(c[i]);
            i += 1;
        }
        out.push(a);
    }
}

/// What the answer should be, decided again by different code (not `check`).
fn expect_refusal(s: &Setup, task_allowed: bool) -> Option<&'static str> {
    let p = &s.exe;
    let full = (p.len() > 3 && p.as_bytes()[0].is_ascii_alphabetic() && &p[1..3] == ":\\") || (p.starts_with(r"\\") && p[2..].matches('\\').count() >= 2);
    if !full {
        return Some("not_full");
    }
    let body = p.strip_prefix(r"\\").unwrap_or(&p[3..]);
    if body.contains(['"', '<', '>', '|', '?', '*', ':', '/']) || body.chars().any(|c| c.is_control()) {
        return Some("bad_char");
    }
    if body.split('\\').any(|x| x.is_empty() || x.ends_with('.') || x.ends_with(' ')) {
        return Some("not_full");
    }
    if p.encode_utf16().count() >= 260 {
        return Some("too_long");
    }
    let u = &s.user;
    let user_ok = !u.is_empty()
        && u.trim() == u
        && !u.chars().any(|c| c.is_control() || "\"/[]:;|=,+*?<>".contains(c))
        && u.split('\\').count() <= 2
        && u.split('\\').all(|x| !x.is_empty() && x.trim() == x);
    if !user_ok {
        return Some("bad_user");
    }
    if s.args.iter().any(|a| a.chars().any(|c| c.is_control())) {
        return Some("bad_arg");
    }
    if !task_allowed {
        let line_len = 2 + s.exe.encode_utf16().count() + 1 + all_args(s).iter().map(|a| quote_arg(a).encode_utf16().count()).sum::<usize>() + all_args(s).len() - 1;
        if line_len > 260 {
            return Some("run_key_too_long");
        }
    }
    None
}

fn kind(r: &Refused) -> &'static str {
    match r {
        Refused::NotFullPath => "not_full",
        Refused::BadCharInPath(_) => "bad_char",
        Refused::PathTooLong(_) => "too_long",
        Refused::BadUser => "bad_user",
        Refused::BadArg => "bad_arg",
        Refused::CommandTooLongForRunKey(_) => "run_key_too_long",
    }
}

fn pick<'a>(r: &mut Rng, v: &[&'a str]) -> (usize, &'a str) {
    let i = r.range(0, v.len() as u64 - 1) as usize;
    (i, v[i])
}

/// One generated case and its shape (for the "how varied" count).
fn gen(r: &mut Rng) -> (Setup, bool, String) {
    let mut shape = vec![];
    let (ui, uname) = pick(r, &["Ali", "علي", "Ali Dibiky", "علي الدبيكي", "A&B Cranes", "O'Neil", "ali.d", "ali@outlook.com", "Ahmed_2", "مُحَمَّد", "علي ١٢", "Ali 😀"]);
    let (di, dom) = pick(r, &["", "PX13\\", "AzureAD\\", "DESKTOP-7Q2K\\", "شركة\\"]);
    let mut user = format!("{dom}{uname}");
    // HARD: a user name Windows would never give (the code must refuse it, not write it into the XML)
    if r.chance(4) {
        let (bi, bad) = pick(r, &[" Ali", "Ali ", "a:b", "PX13\\a\\b", "", "ali[1]", "\\Ali", "a\u{1}b"]);
        shape.push(format!("baduser{bi}"));
        user = bad.to_string();
    }
    let sid = r.chance(8);
    if sid {
        user = format!("S-1-5-21-{}-{}-{}-{}", r.range(1, 4_000_000_000), r.range(1, 4_000_000_000), r.range(1, 4_000_000_000), r.range(1000, 1200));
    }
    shape.push(if sid { "sid".to_string() } else { format!("u{ui}d{di}") });
    let home = uname.to_string();
    let (bi, base) = pick(
        r,
        &[
            "C:\\Users\\{u}\\AppData\\Local\\Programs\\Super App",
            "C:\\Program Files\\Super App",
            "C:\\Users\\{u}\\OneDrive - شركة النيل للأوناش\\Desktop\\Super App",
            "C:\\Users\\{u}\\OneDrive\\سطح المكتب\\تطبيق سوبر",
            "D:\\Apps\\super app (2)",
            "\\\\NAS\\share\\apps\\Super App",
            "E:\\{u}\\Work & Play\\O'Brien's tools",
            "C:\\Users\\{u}\\Downloads\\v1.2.0\\Super.App",
        ],
    );
    shape.push(format!("b{bi}"));
    let mut dir = base.replace("{u}", &home);
    // HARD bits, each may or may not be there
    let hard: [(&str, u64); 9] = [("rlm", 8), ("digits", 8), ("emoji", 6), ("dspace", 8), ("long", 10), ("trail_dot", 3), ("bad_char", 3), ("relative", 3), ("slash", 3)];
    for (h, pct) in hard {
        if !r.chance(pct) {
            continue;
        }
        shape.push(h.to_string());
        match h {
            "rlm" => dir.push_str("\\\u{200f}نسخة\u{200e} 2"),
            "digits" => dir.push_str("\\إصدار ٢٠٢٦"),
            "emoji" => dir.push_str("\\📁 tools"),
            "dspace" => dir.push_str("\\two  spaces"),
            "long" => {
                let n = r.range(3, 14);
                for k in 0..n {
                    dir.push_str(&format!("\\مجلد طويل جدا رقم {k} for testing"));
                }
            }
            "trail_dot" => dir.push_str("\\old."),
            "bad_char" => dir.push_str(["\\what?", "\\a|b", "\\x\"y", "\\c:d"][r.range(0, 3) as usize]),
            "relative" => dir = dir.split_once('\\').map(|x| x.1.to_string()).unwrap_or(dir.clone()),
            "slash" => dir = dir.replacen('\\', "/", 2),
            _ => {}
        }
    }
    let (_, exe_name) = pick(r, &["super-app.exe", "Super App.exe", "سوبر.exe", "app-x64.exe"]);
    let exe = format!("{dir}\\{exe_name}");
    let all_args = ["--port", "8080", "C:\\a b\\", "say \"hi\"", "", "ملف عربي.txt", "\\\\server\\x y\\\\", "--models=D:\\Models\\", "a\\\\\"b"];
    let n = r.range(0, 4);
    let mut args = vec![];
    for _ in 0..n {
        let (ai, a) = pick(r, &all_args);
        shape.push(format!("a{ai}"));
        args.push(a.to_string());
    }
    if r.chance(4) {
        shape.push("ctl_arg".into());
        args.push(["tab\there", "line\nbreak"][r.range(0, 1) as usize].to_string());
    }
    let task_allowed = r.chance(70);
    shape.push(if task_allowed { "task" } else { "runkey" }.to_string());
    let len = exe.encode_utf16().count();
    shape.push(format!("len{}", (len / 40).min(8)));
    (Setup { exe, args, user }, task_allowed, shape.join("|"))
}

/// Check one case end to end. Returns an error text when anything is wrong.
fn check_case(s: &Setup, task_allowed: bool) -> Result<&'static str, String> {
    let want = expect_refusal(s, task_allowed);
    let got = choose(s, task_allowed);
    match (&got, want) {
        (Err(e), Some(w)) if kind(e) == w => return Ok(w),
        (Err(e), w) => return Err(format!("refused {:?} but expected {:?}", e, w)),
        (Ok(_), Some(w)) => return Err(format!("accepted but expected {w}")),
        (Ok(_), None) => {}
    }
    let way = got.unwrap();
    // 1. the XML is well formed and every value reads back exactly
    let xml = task_xml(s).map_err(|e| format!("{e:?}"))?;
    let (t, root) = read_xml(&xml);
    let one = |p: &str| -> Result<String, String> {
        match t.get(p).map(|v| v.as_slice()) {
            Some([x]) => Ok(x.clone()),
            other => Err(format!("{p}: {other:?}")),
        }
    };
    if !root.contains(&("xmlns".into(), "http://schemas.microsoft.com/windows/2004/02/mit/task".into())) || !root.contains(&("version".into(), "1.2".into())) {
        return Err("root".into());
    }
    if one("Task/Actions/Exec/Command")? != s.exe {
        return Err("Command".into());
    }
    if one("Task/Principals/Principal/UserId")? != s.user || one("Task/Triggers/LogonTrigger/UserId")? != s.user {
        return Err("UserId".into());
    }
    let dir = one("Task/Actions/Exec/WorkingDirectory")?;
    let want_dir = s.exe.rsplit_once('\\').map(|(d, _)| if d.len() == 2 { format!("{d}\\") } else { d.to_string() }).unwrap();
    if dir != want_dir {
        return Err(format!("WorkingDirectory {dir} != {want_dir}"));
    }
    let mut expect_args = vec!["--engine-service".to_string()];
    expect_args.extend(s.args.iter().cloned());
    let back = args_of(&one("Task/Actions/Exec/Arguments")?.chars().collect::<Vec<_>>());
    if back != expect_args {
        return Err(format!("Arguments {back:?} != {expect_args:?}"));
    }
    for (p, v) in [
        ("Task/Principals/Principal/LogonType", "InteractiveToken"),
        ("Task/Principals/Principal/RunLevel", "LeastPrivilege"),
        ("Task/Settings/RestartOnFailure/Count", "3"),
        ("Task/Settings/RestartOnFailure/Interval", "PT1M"),
        ("Task/Settings/MultipleInstancesPolicy", "IgnoreNew"),
        ("Task/Settings/Hidden", "true"),
        ("Task/Settings/ExecutionTimeLimit", "PT0S"),
        ("Task/Settings/DisallowStartIfOnBatteries", "false"),
        ("Task/RegistrationInfo/URI", "\\Super App Engine"),
    ] {
        if one(p)? != v {
            return Err(format!("{p} != {v}"));
        }
    }
    // 2. the file Windows reads: UTF-16 LE with BOM, and it decodes to the same XML
    let f = task_xml_file(s).unwrap();
    if f[..2] != [0xFF, 0xFE] || !f.len().is_multiple_of(2) {
        return Err("BOM".into());
    }
    let units: Vec<u16> = f[2..].chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    if String::from_utf16(&units).map_err(|e| e.to_string())? != xml {
        return Err("UTF-16 round trip".into());
    }
    // 3. the Run key line splits back into the program + arguments
    let line = command_line(s);
    let mut want_line = vec![s.exe.clone()];
    want_line.extend(expect_args.iter().cloned());
    if argv(&line) != want_line {
        return Err(format!("command line {:?} != {want_line:?}", argv(&line)));
    }
    // 4. install → undo removes exactly what was added, and the receipt survives saving
    let (steps, receipt) = install(s, way, "C:\\Users\\x\\AppData\\Local\\SuperApp\\engine-task.xml").map_err(|e| format!("{e:?}"))?;
    let undo_steps = undo(&receipt);
    match (&receipt, way) {
        (Receipt::Task { name }, Way::Task) => {
            if name != TASK_NAME || steps.len() != 1 || steps[0].args[..4] != ["/Create", "/TN", TASK_NAME, "/XML"] || steps[0].args.contains(&"/F".to_string()) {
                return Err("task install step".into());
            }
            if undo_steps.last().unwrap().args != ["/Delete", "/TN", TASK_NAME, "/F"] || undo_steps.iter().any(|u| u.args.get(2).map(|x| x.as_str()) != Some(TASK_NAME)) {
                return Err("task undo".into());
            }
        }
        (Receipt::RunKey { key, value }, Way::RunKey) => {
            if steps[0].args != ["add", RUN_KEY, "/v", RUN_VALUE, "/t", "REG_SZ", "/d", &line] {
                return Err("run key install".into());
            }
            if undo_steps.len() != 1 || undo_steps[0].args != ["delete", key.as_str(), "/v", value.as_str(), "/f"] {
                return Err("run key undo".into());
            }
        }
        _ => return Err("receipt does not match the way".into()),
    }
    if Receipt::from_json(&receipt.to_json()) != Some(receipt.clone()) {
        return Err("receipt json".into());
    }
    Ok(if way == Way::Task { "task" } else { "runkey" })
}

fn run(n: usize, seed: u64) -> (usize, usize, Vec<String>, HashMap<&'static str, usize>) {
    let mut r = Rng::new(seed);
    let mut shapes = HashSet::new();
    let mut wrong = vec![];
    let mut outcomes: HashMap<&'static str, usize> = HashMap::new();
    for i in 0..n {
        let (s, ta, shape) = gen(&mut r);
        shapes.insert(shape);
        match check_case(&s, ta) {
            Ok(k) => *outcomes.entry(k).or_default() += 1,
            Err(e) => wrong.push(format!("case {i}: {e}\n  {s:?} task_allowed={ta}")),
        }
    }
    (n - wrong.len(), shapes.len(), wrong, outcomes)
}

fn env_n(k: &str, d: u64) -> u64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

#[test]
fn generated_paths_and_users_round_trip() {
    let n = env_n("SVC_N", 2_500) as usize;
    let seed = env_n("SVC_SEED", 2212);
    let (ok, shapes, wrong, outcomes) = run(n, seed);
    let share = shapes as f64 / n as f64 * 100.0;
    let mut o: Vec<_> = outcomes.into_iter().collect();
    o.sort();
    println!("service generator seed {seed}: {ok}/{n} right, shapes {shapes} ({share:.1} %), outcomes {o:?}");
    for w in wrong.iter().take(5) {
        println!("{w}");
    }
    assert!(wrong.is_empty(), "{} wrong", wrong.len());
    assert!(share >= 60.0, "only {share:.1} % different shapes");
    // the generator must really reach every outcome, or the test proves less than it says
    for k in ["task", "runkey", "not_full", "bad_char", "too_long", "bad_user", "bad_arg", "run_key_too_long"] {
        assert!(o.iter().any(|(x, c)| *x == k && *c > 0), "outcome {k} never generated");
    }
}

#[test]
fn ali_example() {
    let s = Setup { exe: r"C:\Users\علي\AppData\Local\Programs\Super App\super-app.exe".into(), args: vec![], user: r"PX13\علي".into() };
    assert_eq!(choose(&s, true), Ok(Way::Task));
    assert_eq!(command_line(&s), "\"C:\\Users\\علي\\AppData\\Local\\Programs\\Super App\\super-app.exe\" --engine-service");
    let x = task_xml(&s).unwrap();
    assert!(x.contains("<Command>C:\\Users\\علي\\AppData\\Local\\Programs\\Super App\\super-app.exe</Command>"));
    assert!(x.contains("<WorkingDirectory>C:\\Users\\علي\\AppData\\Local\\Programs\\Super App</WorkingDirectory>"));
    assert!(x.contains("<RunLevel>LeastPrivilege</RunLevel>") && !x.contains("HighestAvailable"));
    let (_, r) = install(&s, Way::Task, r"C:\t.xml").unwrap();
    assert_eq!(undo(&r).len(), 2);
}

#[test]
fn quoting_examples_from_the_windows_docs() {
    // The examples Microsoft gives for parsing C++ command-line arguments, quoted and split back.
    for a in ["a b c", r#"a\\\b"#, r#"a\"b"#, r#"d e"#, r"c:\a b\", r#"\\""#, "", "plain"] {
        let q = quote_arg(a);
        assert_eq!(args_of(&q.chars().collect::<Vec<_>>()), vec![a.to_string()], "{a:?} → {q}");
    }
    assert_eq!(quote_arg(r"c:\a b\"), r#""c:\a b\\""#);
    assert_eq!(quote_arg("plain"), "plain");
}

#[test]
fn a_changed_receipt_cannot_delete_something_else() {
    use serde_json::json;
    for v in [
        json!({"way": "task", "name": "Microsoft\\Windows\\Defender"}),
        json!({"way": "run_key", "key": RUN_KEY, "value": "OneDrive"}),
        json!({"way": "run_key", "key": "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", "value": RUN_VALUE}),
        json!({"way": "other"}),
        json!({}),
    ] {
        assert_eq!(Receipt::from_json(&v), None, "{v}");
    }
    assert_eq!(Receipt::from_json(&json!({"way": "task", "name": TASK_NAME})), Some(Receipt::Task { name: TASK_NAME.into() }));
}

#[test]
fn watch_restarts_with_the_supervisor_rules_then_tells_ali() {
    let cfg = supervisor_config("llama-server.exe", vec![], 8080);
    assert_eq!(cfg.policy, RestartPolicy::default());
    let mut w = Watch::new(&cfg);
    let mut t = 0;
    let mut acts = vec![];
    // healthy, then never answers again: each 3 misses in a row = one restart, waits double, then give up
    assert_eq!(w.saw(true, t), Act::Nothing);
    for _ in 0..30 {
        t += 2_000;
        let a = w.saw(false, t);
        if a != Act::Nothing {
            acts.push(a);
        }
    }
    assert_eq!(acts, vec![Act::StartAgainAfter(1_000), Act::StartAgainAfter(2_000), Act::StartAgainAfter(4_000), Act::StartAgainAfter(8_000), Act::StartAgainAfter(16_000), Act::TellAli]);
    // after giving up it stays quiet until Ali presses "Try again"
    assert_eq!(w.saw(false, t + 2_000), Act::Nothing);
    w.reset();
    assert_eq!((w.saw(false, t), w.saw(false, t), w.saw(false, t)), (Act::Nothing, Act::Nothing, Act::StartAgainAfter(1_000)));
    // a healthy answer in between resets the misses in a row
    let mut w = Watch::new(&cfg);
    for i in 0..100 {
        assert_eq!(w.saw(i % 3 != 2, i * 2_000), Act::Nothing);
    }
}
