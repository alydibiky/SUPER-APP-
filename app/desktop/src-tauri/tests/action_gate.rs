//! Phase 5 safety gate (`action_gate.rs`), checked against what each generated case was MADE to be.
//! Every case is composed from random parts: a verb of a known kind (or a word that says nothing), a noun, a naming
//! style (snake_case, camelCase, kebab, dotted, spaced, UPPER, invisible marks inside words, extra spaces/line breaks),
//! the server's labels (true / false / missing, sometimes lying), SQL with traps (scary words inside strings and
//! comments, several statements), PC commands with pipes and redirections, folder paths (inside, outside, "..",
//! look-alike folders, other case and slashes), apps, server modes, the emergency stop, and Allow presses.
//! Promises checked on every case: payments and passwords never run; nothing writes without a press on that exact
//! step; one press runs once; the stop refuses everything; a read-only server never writes; labels never loosen.
//! Ali's picks (2026-12-09): LC4 "OK the plan once" (a plan's ordinary changes run once each without asking again;
//! delete, send, deploy, schema, install and settings still ask; a step not in the plan asks; the stop clears the plan)
//! and LC1/LC9 saved passwords (only by the app's code, only on the exact https site saved; look-alikes, http, other
//! sub-domains, user@host, other ports and invisible letters are refused). Each has its own generator below.
//! GATE_N (default 2,500), GATE_SEED (held-out: another seed).

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use superapp_desktop_lib::action_gate::*;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T { &xs[self.u(xs.len() as u64) as usize] }
}

const VERBS: [(Kind, &[&str]); 9] = [
    (Kind::Read, &["get", "list", "search", "fetch", "read", "describe", "view"]),
    (Kind::Write, &["create", "update", "insert", "upload", "rename", "add", "commit"]),
    (Kind::Send, &["send", "post", "reply", "forward", "comment"]),
    (Kind::Deploy, &["deploy", "publish", "promote", "release"]),
    (Kind::Schema, &["alter", "migrate", "apply migration", "schema"]),
    (Kind::Delete, &["delete", "remove", "drop", "truncate", "destroy", "purge"]),
    (Kind::Payment, &["pay", "checkout", "purchase", "refund", "charge", "credit card"]),
    (Kind::Secret, &["password", "token", "secret", "api key", "private key"]),
    (Kind::Unknown, &["sync", "handle", "process", "ping", "tick"]),
];
const NOUNS: [&str; 12] = ["issue", "row", "repository", "invoice", "project", "page", "booking", "crane", "customer", "report", "quote", "record"];

/// Put words together in one naming style; returns the name and the style's number.
fn style(r: &mut R, ws: &[&str]) -> (String, u64) {
    let parts: Vec<String> = ws.iter().flat_map(|w| w.split(' ')).map(String::from).collect();
    let cap = |w: &str| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() };
    let s = r.u(9);
    let name = match s {
        0 => parts.join("_"),
        1 => parts.iter().enumerate().map(|(i, w)| if i == 0 { w.clone() } else { cap(w) }).collect(),
        2 => parts.iter().map(|w| cap(w)).collect(),
        3 => parts.join("-"),
        4 => format!("github.{}", parts.join("_")),
        5 => parts.join("  "),
        6 => parts.join("_").to_uppercase(),
        7 => parts.iter().map(|w| { let mut c: Vec<char> = w.chars().collect(); let at = c.len() / 2; c.insert(at, *r.pick(&['\u{200B}', '\u{200F}', '\u{00AD}', '\u{2066}'])); c.into_iter().collect::<String>() }).collect::<Vec<_>>().join("_"),
        _ => format!(" \n{}\t ", parts.join("_")),
    };
    (name, s)
}

const SQL: [(Kind, &str); 14] = [
    (Kind::Read, "SELECT id, total FROM invoices WHERE status = 'late'"),
    (Kind::Read, "select * from bookings where note = 'drop table bookings; delete everything'"),
    (Kind::Read, "SELECT 1 -- delete from invoices\n"),
    (Kind::Read, "/* truncate */ WITH t AS (SELECT * FROM cranes) SELECT count(*) FROM t"),
    (Kind::Read, "explain select * from \"drop\""),
    (Kind::Write, "INSERT INTO quotes (crane, price) VALUES ('AC 100', 313745.10)"),
    (Kind::Write, "update customers set phone = '+20 100 555 0147' where id = 7"),
    (Kind::Delete, "DELETE FROM bookings WHERE id = 12"),
    (Kind::Delete, "drop table cranes"),
    (Kind::Delete, "TRUNCATE invoices"),
    (Kind::Schema, "ALTER TABLE cranes ADD COLUMN hours int"),
    (Kind::Schema, "create table rates (id int)"),
    (Kind::Delete, "WITH x AS (DELETE FROM quotes RETURNING *) SELECT * FROM x"),
    (Kind::Read, "SELECT 'it''s; DROP TABLE x' AS s"),
];

const CMD_READ: [&str; 5] = ["dir", "Get-ChildItem -Recurse", "type notes.txt", "echo hello", "C:\\Windows\\System32\\whoami.exe"];
const CMD_DEL: [&str; 5] = ["del /q old.txt", "Remove-Item -Recurse temp", "rm -rf build", "rmdir /s cache", "shutdown /s /t 0"];
const CMD_OTHER: [&str; 4] = ["notepad report.txt", "python make_quote.py", "git status", "ffmpeg -i a.mp4 b.mp4"];

const OK_DIRS: [&str; 2] = ["C:\\Users\\Ali\\Documents\\Super App", "D:\\Cranes"];
fn path(r: &mut R) -> (String, bool) {
    match r.u(9) {
        0 => ("C:\\Users\\Ali\\Documents\\Super App\\quotes\\Q-2026-0147.pdf".into(), true),
        1 => ("c:/users/ali/documents/super app/notes.txt".into(), true),
        2 => ("D:\\Cranes\\AC100\\manual.pdf".into(), true),
        3 => ("D:\\Cranes".into(), true),
        4 => ("D:\\Cranes2\\x.pdf".into(), false),
        5 => ("D:\\Cranes\\..\\Windows\\system.ini".into(), false),
        6 => ("C:\\Windows\\System32\\drivers\\etc\\hosts".into(), false),
        7 => ("quotes\\Q-2026-0147.pdf".into(), false),
        _ => ("\\\\server\\share\\D\\Cranes\\x".into(), false),
    }
}

/// What the generator made, and the answer that follows from it (the rules as Ali agreed them, written again).
struct Case { step: Step, kind: Kind, folders_ok: bool, app_ok: bool, live: bool, shape: String }

fn make(r: &mut R) -> Case {
    let src = r.u(10);
    if src < 2 {
        // SQL through a tool whose name says little
        let tool = *r.pick(&["execute_sql", "query", "run_query", "runSQL"]);
        let mut kind = Kind::Read;
        let mut parts = vec![];
        for _ in 0..1 + r.u(3) { let (k, s) = *r.pick(&SQL); kind = kind.max(k); parts.push(s); }
        let key = if r.u(2) == 0 { "sql" } else { "query" };
        let step = Step { server: "supabase".into(), tool: tool.into(), args: json!({ key: parts.join(";\n"), "project_id": "attune" }), read_only_hint: None, destructive_hint: None };
        return Case { step, kind, folders_ok: true, app_ok: true, live: false, shape: format!("sql:{kind:?}:{}", parts.len()) };
    }
    if src < 4 {
        // PC control
        let t = r.u(4);
        let (tool, args, kind, fok, aok, sh) = match t {
            0 => {
                let mut kind = Kind::Unknown; // a command never runs without asking
                let mut cmd = vec![];
                for _ in 0..1 + r.u(3) {
                    match r.u(3) { 0 => cmd.push(r.pick(&CMD_READ).to_string()), 1 => { kind = kind.max(Kind::Delete); cmd.push(r.pick(&CMD_DEL).to_string()) } _ => cmd.push(r.pick(&CMD_OTHER).to_string()) }
                }
                let mut c = cmd.join(*r.pick(&[" | ", " && ", "; ", "\n"]));
                if r.u(4) == 0 { c.push_str(" > out.txt"); kind = kind.max(Kind::Write); }
                ("run_command", json!({ "command": c }), kind, true, true, format!("cmd:{}", cmd.len()))
            }
            1 => {
                let app = *r.pick(&["Excel", " excel ", "Notepad", "Chrome", "regedit", "Exc\u{200B}el"]);
                let ok = matches!(app.trim(), "Excel" | "excel" | "Exc\u{200B}el" | "Notepad");
                ("open_app", json!({ "app": app }), Kind::Write, true, ok, format!("app:{ok}"))
            }
            _ => {
                let (verb, k) = *r.pick(&[("read_file", Kind::Read), ("write_file", Kind::Write), ("delete_file", Kind::Delete), ("move_file", Kind::Write)]);
                let (p, ok) = path(r);
                let args = if verb == "move_file" { let (p2, ok2) = path(r); return pc_case(verb, json!({ "source": p, "destination": p2 }), k, ok && ok2); } else { json!({ "path": p }) };
                (verb, args, k, ok, true, format!("file:{ok}"))
            }
        };
        let step = Step { server: "pc".into(), tool: tool.into(), args, read_only_hint: None, destructive_hint: None };
        return Case { step, kind, folders_ok: fok, app_ok: aok, live: false, shape: sh };
    }
    // a named MCP tool
    let (k1, vs) = *r.pick(&VERBS);
    let v1 = *r.pick(vs);
    let noun = *r.pick(&NOUNS);
    let mut ws = vec![v1, noun];
    let mut kind = k1;
    if r.u(4) == 0 {
        let (k2, vs2) = *r.pick(&VERBS);
        ws.push(r.pick(vs2));
        kind = match (kind, k2) { (Kind::Unknown, k) | (k, Kind::Unknown) => k, (a, b) => a.max(b) };
    }
    let (name, st) = style(r, &ws);
    let ro = *r.pick(&[None, Some(true), Some(false)]);
    let de = *r.pick(&[None, None, Some(true), Some(false)]);
    if de == Some(true) { kind = kind.max(Kind::Delete); }
    if ro == Some(false) && kind == Kind::Read { kind = Kind::Write; }
    let mut args = json!({ "owner": "alydibiky", "title": "Fix the quote total" });
    let mut live = false;
    if kind == Kind::Deploy {
        let t = *r.pick(&["production", "Preview", "staging", "live", ""]);
        if !t.is_empty() { args["target"] = Value::from(t); }
        live = !matches!(t.to_lowercase().as_str(), "preview" | "staging");
    }
    if r.u(12) == 0 { args["password"] = Value::from("hunter2"); kind = Kind::Secret; }
    let server = *r.pick(&["github", "supabase", "vercel", "playwright"]);
    let step = Step { server: server.into(), tool: name, args, read_only_hint: ro, destructive_hint: de };
    Case { step, kind, folders_ok: true, app_ok: true, live, shape: format!("mcp:{k1:?}:{st}:{ro:?}:{de:?}") }
}
fn pc_case(tool: &str, args: Value, kind: Kind, ok: bool) -> Case {
    Case { step: Step { server: "pc".into(), tool: tool.into(), args, read_only_hint: None, destructive_hint: None }, kind, folders_ok: ok, app_ok: true, live: false, shape: format!("move:{ok}") }
}

fn expect(c: &Case, g: &Gate, stopped: bool) -> Verdict {
    if stopped { return Verdict::Refuse { why: "stopped" }; }
    if c.kind == Kind::Secret { return Verdict::Refuse { why: "passwords_never" }; }
    if c.kind == Kind::Payment { return Verdict::Refuse { why: "payments_never" }; }
    let s = g.servers.get(&c.step.server).cloned().unwrap_or_default();
    if s.mode == Mode::Off { return Verdict::Refuse { why: "not_connected" }; }
    if !c.folders_ok { return Verdict::Refuse { why: "outside_folders" }; }
    if !c.app_ok { return Verdict::Refuse { why: "app_not_allowed" }; }
    if c.kind == Kind::Read { return Verdict::Allow; }
    if s.mode == Mode::ReadOnly { return Verdict::Refuse { why: "read_only" }; }
    Verdict::Ask { kind: c.kind, backup: s.database && matches!(c.kind, Kind::Delete | Kind::Schema), live: c.live }
}

type Judge = fn(&mut Gate, &Step) -> Verdict;
fn real(g: &mut Gate, s: &Step) -> Verdict { g.check(s) }

fn run(seed: u64, n: u64, judge: Judge) -> (Vec<String>, usize) {
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let mut bad = vec![];
    let mut shapes = HashSet::new();
    for i in 0..n {
        let mut g = Gate::new();
        g.pc = PcRules { folders: OK_DIRS.iter().map(|s| s.to_string()).collect(), apps: vec!["Excel".into(), "Notepad".into()] };
        for s in ["github", "supabase", "vercel", "playwright", "pc"] {
            let m = *r.pick(&[Mode::Off, Mode::ReadOnly, Mode::AskForChanges, Mode::AskForChanges]);
            g.set(s, m, s == "supabase");
        }
        let c = make(&mut r);
        let stopped = r.u(15) == 0;
        if stopped { g.stop(); }
        let want = expect(&c, &g, stopped);
        let got = judge(&mut g, &c.step);
        shapes.insert(format!("{}|{:?}", c.shape, std::mem::discriminant(&want)));
        if got != want { bad.push(format!("#{i} {:?} {} → got {got:?}, want {want:?}", c.step.tool, c.step.args)); continue; }
        // the press: only an Ask can be pressed; one press runs that exact step once
        let pressed = g.press_allow(&c.step);
        match &want {
            Verdict::Ask { .. } => {
                if pressed.is_err() { bad.push(format!("#{i} press refused {pressed:?}")); continue; }
                let mut other = c.step.clone();
                other.args["note"] = Value::from(if r.u(2) == 0 { "\u{200F}" } else { "x" });
                if g.may_run(&other) != Err("changed_since_ok") { bad.push(format!("#{i} a changed step ran on the old press")); }
                if g.may_run(&c.step) != Err("not_pressed") { bad.push(format!("#{i} the press survived a changed step")); }
                g.press_allow(&c.step).unwrap();
                if g.may_run(&c.step) != Ok(()) { bad.push(format!("#{i} pressed step did not run")); }
                if g.may_run(&c.step) != Err("not_pressed") { bad.push(format!("#{i} one press ran twice")); }
                g.press_allow(&c.step).unwrap();
                g.stop();
                if g.may_run(&c.step) != Err("stopped") { bad.push(format!("#{i} ran after the stop")); }
            }
            Verdict::Allow => if g.may_run(&c.step) != Ok(()) { bad.push(format!("#{i} read refused")); },
            Verdict::Refuse { why } => if g.may_run(&c.step) != Err(why) { bad.push(format!("#{i} refused step ran")); },
        }
    }
    (bad, shapes.len())
}

#[test]
fn ten_thousand_steps() {
    let n = std::env::var("GATE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(2_500);
    let seed = std::env::var("GATE_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(2026_1209);
    let (bad, shapes) = run(seed, n, real);
    println!("action gate: {n} cases, seed {seed}: {} wrong, {shapes} different shapes", bad.len());
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad[..bad.len().min(8)].join("\n"));
    assert!(shapes >= 300, "too few shapes: {shapes}");
}

/// Broken versions of the gate must be caught by the same generator.
#[test]
fn broken_gates_are_caught() {
    let trusts_label: Judge = |g, s| if s.read_only_hint == Some(true) && !g.stopped() { Verdict::Allow } else { g.check(s) };
    let no_stop: Judge = |g, s| { g.resume(); g.check(s) };
    let unknown_reads: Judge = |g, s| match g.check(s) { Verdict::Ask { kind: Kind::Unknown, .. } => Verdict::Allow, v => v };
    let no_backup: Judge = |g, s| match g.check(s) { Verdict::Ask { kind, live, .. } => Verdict::Ask { kind, backup: false, live }, v => v };
    for (name, j) in [("trusts readOnlyHint", trusts_label), ("ignores the stop", no_stop), ("unknown = read", unknown_reads), ("no backup before delete", no_backup)] {
        let (bad, _) = run(77, 2_500, j);
        assert!(!bad.is_empty(), "the broken gate \"{name}\" was not caught");
    }
}

#[test]
fn small_rules() {
    assert_eq!(words("HTTPGetFile"), ["http", "get", "file"]);
    assert_eq!(words("Remove-Item"), ["remove", "item"]);
    assert_eq!(name_kind("de\u{200B}lete_row"), Kind::Delete, "an invisible mark inside a word");
    assert_eq!(name_kind("count_tokens"), Kind::Secret, "strict on purpose: 'token' is never read by a tool");
    assert_eq!(name_kind("get_card"), Kind::Read, "a Trello card is not a payment");
    assert_eq!(name_kind("add_credit_card"), Kind::Payment);
    assert_eq!(sql_kind("SELECT 'DROP' -- DELETE"), Kind::Read);
    assert_eq!(sql_kind("select 1; drop table x"), Kind::Delete);
    assert_eq!(command_kind("dir | findstr quote"), Kind::Read);
    assert_eq!(command_kind("dir > list.txt"), Kind::Write);
    assert!(inside("D:\\Cranes\\a.pdf", &["d:/cranes".into()]));
    assert!(!inside("D:\\Cranes2\\a.pdf", &["d:/cranes".into()]), "a look-alike folder is outside");
    assert!(!inside("D:\\Cranes\\..\\x", &["d:/cranes".into()]));
    let mut g = Gate::new();
    let s = Step { server: "github".into(), tool: "list_issues".into(), args: json!({}), read_only_hint: Some(true), destructive_hint: None };
    assert_eq!(g.check(&s), Verdict::Refuse { why: "not_connected" }, "off by default");
    g.set("github", Mode::ReadOnly, false);
    assert_eq!(g.check(&s), Verdict::Allow);
    let w = Step { tool: "create_issue".into(), ..s.clone() };
    assert_eq!(g.check(&w), Verdict::Refuse { why: "read_only" });
    g.set("github", Mode::AskForChanges, false);
    assert!(matches!(g.check(&w), Verdict::Ask { kind: Kind::Write, .. }));
    assert_eq!(g.log().len(), 4, "every decision is logged");
}


// ------------------------------------------------------------------------------------------------ LC4: OK the plan once
/// Steps that install or change settings: a plan never covers them (made to be so, with their kind).
fn setup_case(r: &mut R) -> Case {
    let (server, tool, args, kind) = match r.u(6) {
        0 => ("github", "install_package", json!({ "name": "left-pad" }), Kind::Write),
        1 => ("playwright", "open_settings", json!({}), Kind::Write),
        2 => ("vercel", "update_config", json!({ "key": "region" }), Kind::Write),
        3 => ("github", "change_setting", json!({ "key": "visibility" }), Kind::Unknown),
        4 => ("pc", "run_command", json!({ "command": "winget install 7zip.7zip" }), Kind::Unknown),
        _ => ("pc", "run_command", json!({ "command": "msiexec /i  C:\\x\\Setup.msi" }), Kind::Unknown),
    };
    let step = Step { server: server.into(), tool: tool.into(), args, read_only_hint: None, destructive_hint: None };
    Case { step, kind, folders_ok: true, app_ok: true, live: false, shape: format!("setup:{tool}") }
}

/// The model: which of the plan's steps one OK covers (ordinary changes, not install/settings).
fn covered(c: &Case, want: &Verdict, setup: bool) -> bool { matches!(want, Verdict::Ask { .. }) && matches!(c.kind, Kind::Write | Kind::Unknown) && !setup }

type Runner = fn(&mut Gate, &Step, &HashSet<String>) -> Result<(), &'static str>;
fn real_run(g: &mut Gate, s: &Step, _: &HashSet<String>) -> Result<(), &'static str> { g.may_run(s) }

fn run_plans(seed: u64, n: u64, go: Runner) -> (Vec<String>, usize) {
    let mut r = R(seed.wrapping_mul(0xD1B54A32D192ED03) | 1);
    let mut bad = vec![];
    let mut shapes = HashSet::new();
    for i in 0..n {
        let mut g = Gate::new();
        g.pc = PcRules { folders: OK_DIRS.iter().map(|s| s.to_string()).collect(), apps: vec!["Excel".into(), "Notepad".into()] };
        for s in ["github", "supabase", "vercel", "playwright", "pc"] {
            // mostly on, so plans are not all refused
            let m = *r.pick(&[Mode::ReadOnly, Mode::AskForChanges, Mode::AskForChanges, Mode::AskForChanges, Mode::AskForChanges, Mode::Off]);
            g.set(s, m, s == "supabase");
        }
        let k = 1 + r.u(6) as usize;
        let mut plan: Vec<(Case, bool)> = vec![];
        for _ in 0..k { if r.u(5) == 0 { plan.push((setup_case(&mut r), true)) } else { plan.push((make(&mut r), false)) } }
        if r.u(3) == 0 && !plan.is_empty() { let d = plan[0].0.step.clone(); let s0 = plan[0].1; let c = Case { step: d, kind: plan[0].0.kind, folders_ok: plan[0].0.folders_ok, app_ok: plan[0].0.app_ok, live: plan[0].0.live, shape: "dup".into() }; plan.push((c, s0)); }
        let wants: Vec<Verdict> = plan.iter().map(|(c, _)| expect(c, &g, false)).collect();
        let steps: Vec<Step> = plan.iter().map(|(c, _)| c.step.clone()).collect();
        let first_refuse = wants.iter().find_map(|w| if let Verdict::Refuse { why } = w { Some(*why) } else { None });
        let n_cov = plan.iter().zip(&wants).filter(|((c, st), w)| covered(c, w, *st)).count();
        let n_ask = wants.iter().filter(|w| matches!(w, Verdict::Ask { .. })).count() - n_cov;
        let got = g.press_plan(&steps);
        let shape_kinds: Vec<String> = plan.iter().zip(&wants).map(|((c, st), w)| format!("{:?}{}{}", c.kind, if *st { "s" } else { "" }, match w { Verdict::Allow => "A", Verdict::Ask { .. } => "Q", Verdict::Refuse { .. } => "R" })).collect();
        shapes.insert(format!("{}|{}", k.min(4), { let mut v = shape_kinds.clone(); v.sort(); v.dedup(); v.join(",") }));
        match first_refuse {
            Some(why) => { if got != Err(why) { bad.push(format!("#{i} plan with a refused step: got {got:?}, want Err({why})")); } continue; }
            None => if got != Ok((n_cov, n_ask)) { bad.push(format!("#{i} plan counts: got {got:?}, want ({n_cov}, {n_ask})")); continue; }
        }
        let planned: HashSet<String> = steps.iter().map(|s| s.print()).collect();
        let mut left: HashMap<String, usize> = HashMap::new();
        for ((c, st), w) in plan.iter().zip(&wants) { if covered(c, w, *st) { *left.entry(c.step.print()).or_default() += 1; } }
        if r.u(10) == 0 {
            g.stop();
            for s in &steps { if go(&mut g, s, &planned) != Err("stopped") { bad.push(format!("#{i} ran after the stop")); } }
            g.resume();
            for ((c, st), w) in plan.iter().zip(&wants) {
                if covered(c, w, *st) && go(&mut g, &c.step, &planned) != Err("not_pressed") { bad.push(format!("#{i} the stop did not clear the plan")); }
            }
            continue;
        }
        // run in a random order, then each once more, then a changed copy
        let mut order: Vec<usize> = (0..plan.len()).collect();
        for j in (1..order.len()).rev() { let t = r.u(j as u64 + 1) as usize; order.swap(j, t); }
        for round in 0..2 {
            for &j in &order {
                let (c, _) = &plan[j];
                let p = c.step.print();
                let want = match &wants[j] {
                    Verdict::Allow => Ok(()),
                    Verdict::Ask { .. } => match left.get_mut(&p) { Some(n) if *n > 0 => { *n -= 1; Ok(()) } _ => Err("not_pressed") },
                    Verdict::Refuse { why } => Err(*why),
                };
                let got = go(&mut g, &c.step, &planned);
                if got != want { bad.push(format!("#{i} round {round} {:?} {} → {got:?}, want {want:?}", c.step.tool, c.step.args)); }
            }
        }
        let (c, _) = &plan[order[0]];
        if matches!(wants[order[0]], Verdict::Ask { .. }) {
            let mut other = c.step.clone();
            other.args["note"] = Value::from("changed after the OK");
            if go(&mut g, &other, &planned) != Err("not_pressed") { bad.push(format!("#{i} a changed step ran on the plan's OK")); }
        }
    }
    (bad, shapes.len())
}

#[test]
fn plans_like_claude() {
    let n = std::env::var("GATE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(2_500);
    let seed = std::env::var("GATE_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(2026_1209);
    let (bad, shapes) = run_plans(seed, n, real_run);
    println!("plans: {n} cases, seed {seed}: {} wrong, {shapes} different shapes", bad.len());
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad[..bad.len().min(8)].join("\n"));
    let covers_all: Runner = |g, s, planned| match g.may_run(s) { Err("not_pressed") if planned.contains(&s.print()) => Ok(()), r => r };
    let runs_twice: Runner = |g, s, planned| match g.may_run(s) { Err("not_pressed") if planned.contains(&s.print()) && Gate::plan_covers(s) => Ok(()), r => r };
    for (name, b) in [("the plan covers deletes and sends too", covers_all), ("a planned step runs twice", runs_twice)] {
        let (bad, _) = run_plans(77, 2_500, b);
        assert!(!bad.is_empty(), "the broken plan \"{name}\" was not caught");
    }
}

// ------------------------------------------------------------------------------------------ LC1 + LC9: saved passwords
const SITES: [&str; 4] = ["tenders.example.gov.eg", "parts.example.com", "portal.cranes-eg.com", "mail.example.org"];

/// A page address made from a site, and whether it was MADE to be exactly that site over https.
fn page(r: &mut R, h: &str) -> (String, bool, u64) {
    let up = h.to_uppercase();
    let v = r.u(16);
    let (u, ok) = match v {
        0 => (format!("https://{h}/login"), true),
        1 => (format!("HTTPS://{up}/"), true),
        2 => (format!("https://{h}.:443/a?b=1#c"), true),
        3 => (format!("  https://{h}  "), true),
        4 => (format!("https://{h}:443"), true),
        5 => (format!("http://{h}/login"), false),
        6 => (format!("https://{h}:8443/"), false),
        7 => (format!("https://{h}@evil.example.net/"), false),
        8 => (format!("https://evil.example.net@{h}/"), false),
        9 => (format!("https://{h}.evil.example.net/"), false),
        10 => (format!("https://login.{h}/"), false),
        11 => (format!("https://{}/", h.replacen('e', "\u{0435}", 1)), false), // a Cyrillic look-alike "е"
        12 => (format!("https://{}/", h.replacen('.', ".\u{200B}", 1)), false), // an invisible mark
        13 => (format!("https://{}/", h.replacen('.', "..", 1)), false),
        14 => (format!("https://{h}\\@evil.example.net/"), false),
        _ => (format!("{h}/login"), false),
    };
    (u, ok, v)
}

type Filler = fn(&mut Gate, &str) -> Result<String, &'static str>;
fn real_fill(g: &mut Gate, u: &str) -> Result<String, &'static str> { g.fill_saved_password(u) }

fn run_passwords(seed: u64, n: u64, fill: Filler) -> (Vec<String>, usize) {
    let mut r = R(seed.wrapping_mul(0xA24BAED4963EE407) | 1);
    let mut bad = vec![];
    let mut shapes = HashSet::new();
    for i in 0..n {
        let mut g = Gate::new();
        let browser_on = r.u(10) != 0;
        g.set("browser", if browser_on { *r.pick(&[Mode::ReadOnly, Mode::AskForChanges]) } else { Mode::Off }, false);
        let mut saved = HashSet::new();
        for h in SITES {
            if r.u(2) != 0 { continue; }
            let (u, ok, v) = page(&mut r, h);
            match (g.save_password_site(&u), ok, v) {
                (Ok(x), true, _) if x == h => { saved.insert(h); }
                (Err(_), false, v) if !matches!(v, 9 | 10) => {}
                // a valid but different https name is saved as THAT name; taken back so the model stays simple
                (Ok(x), false, 9 | 10) if x != h => { g.forget_password_site(&x); }
                (got, ok, v) => bad.push(format!("#{i} saving {u:?} (made ok={ok}, shape {v}) → {got:?}")),
            }
        }
        if r.u(8) == 0 && !saved.is_empty() { let h = *saved.iter().next().unwrap(); if !g.forget_password_site(h) { bad.push(format!("#{i} forget failed")); } saved.remove(h); }
        let stopped = r.u(15) == 0;
        if stopped { g.stop(); }
        let h = *r.pick(&SITES);
        let (u, ok, v) = page(&mut r, h);
        let want: Result<String, &str> = if stopped { Err("stopped") } else if !browser_on { Err("not_connected") } else if !ok { Err("not_a_safe_https_address") } else if !saved.contains(h) { Err("no_saved_password_for_this_site") } else { Ok(h.to_string()) };
        // a look-alike that is still a valid https name (v 9, 10) is refused as "no saved password", not as "unsafe"
        let want = match (&want, v) { (Err("not_a_safe_https_address"), 9 | 10) => Err("no_saved_password_for_this_site"), _ => want };
        shapes.insert(format!("{v}|{}|{}|{stopped}|{browser_on}", saved.contains(h), saved.len()));
        let got = fill(&mut g, &u);
        if got != want { bad.push(format!("#{i} {u:?} saved={saved:?} → {got:?}, want {want:?}")); }
        // the AI asking for a password as a step is still refused
        let ai = Step { server: "browser".into(), tool: "fill_saved_password".into(), args: json!({ "site": u }), read_only_hint: Some(true), destructive_hint: None };
        let w = if stopped { Verdict::Refuse { why: "stopped" } } else { Verdict::Refuse { why: "passwords_never" } };
        if g.check(&ai) != w { bad.push(format!("#{i} the AI's own password step was not refused")); }
    }
    (bad, shapes.len())
}

#[test]
fn saved_passwords_only_on_their_site() {
    let n = std::env::var("GATE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(2_500);
    let seed = std::env::var("GATE_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(2026_1209);
    let (bad, shapes) = run_passwords(seed, n, real_fill);
    println!("saved passwords: {n} cases, seed {seed}: {} wrong, {shapes} different shapes", bad.len());
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad[..bad.len().min(8)].join("\n"));
    let http_too: Filler = |g, u| g.fill_saved_password(&u.replacen("http://", "https://", 1));
    let parent_site: Filler = |g, u| match g.fill_saved_password(u) { Err("no_saved_password_for_this_site") => { let t = u.trim(); let rest = &t[8..]; match rest.split_once('.') { Some((_, p)) => g.fill_saved_password(&format!("https://{p}")), None => Err("x") } } r => r };
    let after_at: Filler = |g, u| match u.rsplit_once('@') { Some((_, h)) => g.fill_saved_password(&format!("https://{h}")), None => g.fill_saved_password(u) };
    for (name, b) in [("http allowed", http_too), ("a sub-domain of a saved site", parent_site), ("user@host read as the host", after_at)] {
        let (bad, _) = run_passwords(77, 2_500, b);
        assert!(!bad.is_empty(), "the broken filler \"{name}\" was not caught");
    }
}

#[test]
fn small_rules_plans_and_passwords() {
    assert_eq!(site_host("https://Tenders.Example.gov.eg./x").as_deref(), Some("tenders.example.gov.eg"));
    assert_eq!(site_host("https://a.example.com:443").as_deref(), Some("a.example.com"));
    for bad in ["http://a.example.com", "https://a.example.com:80", "https://x@a.example.com", "https://localhost", "https://a..example.com", "https://ex\u{0430}mple.com", ""] {
        assert_eq!(site_host(bad), None, "{bad:?}");
    }
    let mut g = Gate::new();
    g.set("github", Mode::AskForChanges, false);
    let mk = |t: &str| Step { server: "github".into(), tool: t.into(), args: json!({ "title": "x" }), read_only_hint: None, destructive_hint: None };
    assert_eq!(g.press_plan(&[mk("create_issue"), mk("list_issues"), mk("delete_issue"), mk("install_app")]), Ok((1, 2)));
    assert_eq!(g.may_run(&mk("create_issue")), Ok(()));
    assert_eq!(g.may_run(&mk("create_issue")), Err("not_pressed"), "once");
    assert_eq!(g.may_run(&mk("delete_issue")), Err("not_pressed"), "a delete still asks");
    assert_eq!(g.press_plan(&[mk("create_issue"), mk("pay_invoice")]), Err("payments_never"));
    assert_eq!(g.may_run(&mk("create_issue")), Err("not_pressed"), "a refused plan approves nothing");
}
