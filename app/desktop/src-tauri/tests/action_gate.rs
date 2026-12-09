//! Phase 5 safety gate (`action_gate.rs`), checked against what each generated case was MADE to be.
//! Every case is composed from random parts: a verb of a known kind (or a word that says nothing), a noun, a naming
//! style (snake_case, camelCase, kebab, dotted, spaced, UPPER, invisible marks inside words, extra spaces/line breaks),
//! the server's labels (true / false / missing, sometimes lying), SQL with traps (scary words inside strings and
//! comments, several statements), PC commands with pipes and redirections, folder paths (inside, outside, "..",
//! look-alike folders, other case and slashes), apps, server modes, the emergency stop, and Allow presses.
//! Promises checked on every case: payments and passwords never run; nothing writes without a press on that exact
//! step; one press runs once; the stop refuses everything; a read-only server never writes; labels never loosen.
//! GATE_N (default 2,500), GATE_SEED (held-out: another seed).

use serde_json::{json, Value};
use std::collections::HashSet;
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
