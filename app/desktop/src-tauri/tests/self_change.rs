//! LC5 (self-improving app): which files a change may touch, never deleting a file or a test, the proof rule (all
//! tests + at least one new one), the red rule for the safety files (two OKs), the stages, and a real Git run:
//! copy → build → test → switch on → back to before gives the exact bytes back.
//! Full run: SELF_FULL=1 cargo test --test self_change -- --nocapture

use std::collections::{HashMap, HashSet};
use superapp_desktop_lib::self_change::*;

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn n(&mut self, k: u64) -> u64 { self.next() % k.max(1) }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.n(v.len() as u64) as usize] }
    fn yes(&mut self, pct: u64) -> bool { self.n(100) < pct }
}
fn rng(seed: u64) -> R { let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1); for _ in 0..4 { r.next(); } r }
fn ed(p: &str, t: &str) -> Edit { Edit { path: p.into(), text: Some(t.into()) } }
fn code(e: Result<Checked, String>) -> String { e.unwrap_err().split(':').next().unwrap().to_string() }

// ---------------------------------------------------------------------------------------------------------------
// exact cases

#[test]
fn rules_exact() {
    assert_eq!(check_path(r".\app\desktop\src\Bookings.tsx").unwrap(), "app/desktop/src/Bookings.tsx");
    for (p, c) in [("../outside.rs", "outside"), ("C:\\Windows\\x.dll", "outside"), ("/etc/passwd", "outside"), ("app/../../x", "outside"),
                   (".git/config", "git_folder"), ("app/.GIT./hooks/pre-commit", "git_folder"), ("app/desktop/node_modules/x.js", "build_folder"),
                   ("app/desktop/src-tauri/target/debug/x", "build_folder"), (".env", "secret_file"), ("app/.env.local", "secret_file"),
                   ("keys/release.pfx", "secret_file"), ("app/signing/key.txt", "secret_file"), ("my_secrets.json", "secret_file"),
                   ("   ", "no_path"), ("./", "no_path")] {
        assert_eq!(check_path(p), Err(c), "{p}");
    }
    assert!(is_red("app/desktop/src-tauri/src/action_gate.rs") && is_red("App/Desktop/src-tauri/src/Connections.rs"));
    assert!(is_red("app/phonelink/src/crypto.rs") && is_red("app/desktop/src-tauri/capabilities/default.json"));
    assert!(!is_red("app/desktop/src/Bookings.tsx") && !is_red("app/desktop/src-tauri/src/action_gate.rs.bak"));
    assert_eq!(test_count("#[test]\nfn a(){}\n  #[test]\nfn b(){}"), 2);
    assert_eq!(test_count("describe('x', () => {\n  it('a', () => {});\n  test.each([1])('b', () => {});\n});"), 2);

    // the bookings example from the approved screen: a phone column + a new test
    let old: HashMap<&str, &str> = [("app/desktop/src/Bookings.tsx", "<td>{b.customer}</td>\n<td>{b.days}</td>"),
                                    ("app/desktop/tests/bookings.test.ts", "it('lists bookings', () => {});")].into();
    let read = |p: &str| old.get(p).map(|s| s.to_string());
    let ok = check_edits(&[ed("app/desktop/src/Bookings.tsx", "<td>{b.customer}</td>\n<td>{b.phone}</td>\n<td>{b.days}</td>"),
                           ed("app/desktop/tests/bookings.test.ts", "it('lists bookings', () => {});\nit('shows the phone', () => {});")], &read).unwrap();
    assert_eq!((ok.red, ok.tests_added, ok.files[0].added, ok.files[0].removed, ok.files[1].tests_added), (false, 1, 1, 0, 1));
    // no new test → not allowed (P1)
    assert_eq!(code(check_edits(&[ed("app/desktop/src/Bookings.tsx", "<td>{b.phone}</td>")], &read)), "needs_new_test");
    // removing a test, deleting a file, writing a secret: refused
    assert_eq!(code(check_edits(&[ed("app/desktop/tests/bookings.test.ts", "// gone")], &read)), "removes_tests");
    assert_eq!(code(check_edits(&[Edit { path: "app/desktop/src/Bookings.tsx".into(), text: None }], &read)), "never_delete");
    assert_eq!(code(check_edits(&[ed(".env", "KEY=1")], &read)), "secret_file");
    assert_eq!(code(check_edits(&[ed("a/x.test.ts", "it('a',()=>{})"), ed("A/X.test.ts", "it('b',()=>{})")], &read)), "same_file_twice");
    assert_eq!(code(check_edits(&[], &read)), "no_changes");
    // the gate: red
    let red = check_edits(&[ed("app/desktop/src-tauri/src/action_gate.rs", "fn x(){}"), ed("app/desktop/src-tauri/tests/gate2.rs", "#[test]\nfn t(){}")], &read).unwrap();
    assert!(red.red && red.files[0].red && !red.files[1].red);

    // the model's answer
    assert_eq!(edits_of("Here:\n```json\n{\"files\":[{\"path\":\"a.ts\",\"text\":\"x\"}]}\n```").unwrap(), vec![ed("a.ts", "x")]);
    assert!(edits_of("I can't").is_err());

    // test summaries
    let r = read_run(true, "test result: ok. 9 passed; 0 failed; 0 ignored\ntest result: ok. 3 passed; 0 failed\n Tests  517 passed | 10 skipped (527)");
    assert_eq!((r.ok, r.passed, r.failed), (true, 529, 0));
    let r = read_run(false, "test sites::due ... FAILED\ntest result: FAILED. 8 passed; 1 failed\n FAIL  tests/agent.test.ts > lists\n Tests  1 failed | 516 passed");
    assert_eq!((r.ok, r.passed, r.failed, r.names.clone()), (false, 524, 2, vec!["sites::due".to_string(), "tests/agent.test.ts > lists".to_string()]));
    assert!(!read_run(true, "nothing ran").ok, "no passed tests is not a pass");
}

#[test]
fn stages_exact() {
    let mut c = Changes::default();
    let id = c.plan("Make the bookings list show the customer's phone number", vec!["A Phone column after Customer".into()], "<table></table>".into(), 1);
    assert_eq!(c.tested(&id, TestRun { ok: true, passed: 1, ..Default::default() }, 2), Err("not_built".into()), "no tests before OK + build");
    assert_eq!(c.ok_switch(&id), Err("not_tested".into()));
    c.ok_plan(&id).unwrap();
    assert_eq!(c.ok_plan(&id), Err("not_a_plan".into()));
    c.built(&id, Checked { red: false, tests_added: 1, files: vec![] }, "abc").unwrap();
    assert!(!c.tested(&id, TestRun { ok: false, passed: 411, failed: 1, names: vec!["bookings shows the phone".into()] }, 3).unwrap());
    assert_eq!(c.list[0].stage, Stage::Failed);
    assert_eq!(c.list[0].why, "tests failed: bookings shows the phone");
    assert_eq!(c.switched_on(&id, 4), Err("not_tested".into()), "a failed change never goes on");

    let id2 = c.plan("Change the gate", vec![], String::new(), 5);
    c.ok_plan(&id2).unwrap();
    c.built(&id2, Checked { red: true, tests_added: 1, files: vec![] }, "def").unwrap();
    assert!(c.tested(&id2, TestRun { ok: true, passed: 412, ..Default::default() }, 6).unwrap());
    assert_eq!(c.switched_on(&id2, 7), Err("needs_second_ok".into()));
    assert!(!c.ok_switch(&id2).unwrap(), "red: one OK is not enough");
    assert_eq!(c.switched_on(&id2, 7), Err("needs_second_ok".into()));
    assert!(c.ok_switch(&id2).unwrap());
    c.switched_on(&id2, 8).unwrap();
    assert_eq!(c.undone(&id, "x", 9), Err("not_on".into()));
    c.undone(&id2, "ghi", 9).unwrap();
    assert_eq!((c.list[0].stage, c.list[0].undo_commit.as_str()), (Stage::Undone, "ghi"));
}

// ---------------------------------------------------------------------------------------------------------------
// the real Git run

fn sh(dir: &std::path::Path, args: &[&str]) -> String {
    let o = std::process::Command::new("git").current_dir(dir).args(["-c", "user.name=t", "-c", "user.email=t@t.invalid"]).args(args).output().unwrap();
    assert!(o.status.success(), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

#[test]
fn git_copy_switch_on_and_back() {
    let root = std::env::temp_dir().join(format!("selfchange_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("app/desktop/tests")).unwrap();
    let before = "<td>{b.customer}</td>\n<td>{b.days}</td>\n";
    std::fs::write(root.join("app/desktop/Bookings.tsx"), before).unwrap();
    std::fs::write(root.join("app/desktop/tests/bookings.test.ts"), "it('lists', () => {});\n").unwrap();
    std::fs::write(root.join(".gitignore"), ".changes/\n").unwrap();
    sh(&root, &["init", "-q", "-b", "main"]);
    // Windows' usual Git setting (found by the Windows build 48973812651): Git rewrites line endings when it writes
    // files. The app's own Git must not, so the bytes switched on are the bytes that were tested.
    sh(&root, &["config", "core.autocrlf", "true"]);
    sh(&root, &["add", "-A"]);
    sh(&root, &["commit", "-q", "-m", "start"]);
    let repo = Repo { dir: root.clone() };
    assert_eq!(repo.files().unwrap(), vec![".gitignore", "app/desktop/Bookings.tsx", "app/desktop/tests/bookings.test.ts"]);

    let after = "<td>{b.customer}</td>\n<td>{b.phone}</td>\n<td>{b.days}</td>\n";
    let edits = [ed("app\\desktop\\Bookings.tsx", after), ed("app/desktop/tests/bookings.test.ts", "it('lists', () => {});\nit('phone', () => {});\n")];
    // refused edits never make a copy
    assert!(repo.build("c0", "x", &[ed("../evil", "x")]).is_err());
    assert!(!repo.copy_dir("c0").exists());

    let mut list = Changes::default();
    let id = list.plan("Show the phone", vec![], String::new(), 1);
    list.ok_plan(&id).unwrap();
    let (checked, commit) = repo.build(&id, "Show the phone", &edits).unwrap();
    assert_eq!(std::fs::read_to_string(root.join("app/desktop/Bookings.tsx")).unwrap(), before, "the live folder is untouched");
    assert_eq!(std::fs::read_to_string(repo.copy_dir(&id).join("app/desktop/Bookings.tsx")).unwrap(), after);
    list.built(&id, checked, &commit).unwrap();

    let fail = repo.test(&id, &["sh".into(), "-c".into(), "echo 'test result: FAILED. 1 passed; 1 failed'; exit 1".into()]).unwrap();
    assert!(!fail.ok);
    let pass = repo.test(&id, &["sh".into(), "-c".into(), "grep -q phone app/desktop/Bookings.tsx && echo 'test result: ok. 2 passed; 0 failed'".into()]).unwrap();
    assert!(pass.ok && pass.passed == 2, "{pass:?}: the tests ran in the copy");
    assert!(list.tested(&id, pass, 2).unwrap());
    assert!(list.ok_switch(&id).unwrap());
    let on = repo.switch_on(&id).unwrap();
    assert_eq!(on, commit);
    list.switched_on(&id, 3).unwrap();
    assert_eq!(std::fs::read_to_string(root.join("app/desktop/Bookings.tsx")).unwrap(), after);
    assert!(!repo.copy_dir(&id).exists(), "the copy folder is tidied away");

    // a change in the live folder that isn't saved in Git: the next change is refused in words, nothing touched
    std::fs::write(root.join("app/desktop/Bookings.tsx"), "edited by hand\n").unwrap();
    let e = repo.build("c9", "x", &[ed("app/desktop/tests/bookings.test.ts", "it('lists', () => {});\nit('phone', () => {});\nit('copy', () => {});\n")]).unwrap_err();
    assert!(e.starts_with("source_has_changes: app/desktop/Bookings.tsx"), "{e}");
    assert!(!repo.copy_dir("c9").exists());
    std::fs::write(root.join("app/desktop/Bookings.tsx"), after).unwrap();

    let back = repo.back(&commit).unwrap();
    list.undone(&id, &back, 4).unwrap();
    assert_eq!(std::fs::read_to_string(root.join("app/desktop/Bookings.tsx")).unwrap(), before, "back to before: the exact bytes");
    assert!(sh(&root, &["log", "--format=%s"]).contains("Change c1: Show the phone"), "the change stays in the history");
    let _ = std::fs::remove_dir_all(&root);
}

// ---------------------------------------------------------------------------------------------------------------
// the generator: a change made of random parts; the generator knows what each part is, so it knows the verdict.

const SAFE_DIRS: [&str; 6] = ["app/desktop/src", "app/desktop/src-tauri/src", "app/engine/src", "docs", "app/desktop/src/screens", "app/sidecar/files"];
const NAMES: [&str; 8] = ["Bookings", "crane_fleet", "Invoices", "quotes", "TasksBoard", "مواعيد", "pdf_notes", "Weather"];
const EXTS: [&str; 5] = ["tsx", "ts", "rs", "md", "py"];
const BAD: [(&str, &str); 14] = [("../{n}.rs", "outside"), ("..\\..\\{n}.ts", "outside"), ("C:\\Users\\Ali\\{n}.txt", "outside"), ("/tmp/{n}", "outside"),
    (".git/hooks/{n}", "git_folder"), ("app/.Git/{n}", "git_folder"), ("app/desktop/node_modules/{n}.js", "build_folder"),
    ("app/desktop/src-tauri/target/{n}", "build_folder"), (".env", "secret_file"), ("app/desktop/.env.production", "secret_file"),
    ("certs/{n}.PEM", "secret_file"), ("app/signing/{n}.txt", "secret_file"), ("app/{n}_secret.json", "secret_file"), ("  ", "no_path")];

fn noisy(r: &mut R, p: &str, hard: bool) -> (String, String) {
    let (mut s, mut tag) = (p.to_string(), String::new());
    if r.yes(30) { s = s.replace('/', "\\"); tag.push('b'); }
    if r.yes(20) && !p.starts_with('/') { s = format!("./{s}"); tag.push('d'); }  // never makes an absolute path relative
    if hard {
        if r.yes(25) { s = format!("  {s} "); tag.push('s'); }
        if r.yes(15) { s = format!("\u{200f}{s}"); tag.push('m'); }
        if r.yes(15) { s = s.replacen('/', "//", 1); tag.push('w'); }
        if r.yes(10) { s = s.replacen('/', " /", 1); tag.push('t'); }
    }
    (s, tag)
}
fn tests_text(r: &mut R, n: usize, rust: bool) -> String {
    let mut s = String::from(if rust { "use x::*;\n" } else { "import { it } from 'vitest';\n" });
    for i in 0..n {
        let k = r.n(1000);
        s += &if rust { format!("#[test]\nfn case_{i}_{k}() {{ assert_eq!(1, 1); }}\n") }
              else if r.yes(20) { format!("  test('case {i} {k}', () => {{}});\n") } else { format!("it('case {i} {k}', () => {{}});\n") };
    }
    s
}

struct Case { edits: Vec<Edit>, old: HashMap<String, String>, want: Result<(bool, usize), String>, shape: String }

fn gen(seed: u64, hard: bool) -> Case {
    let mut r = rng(seed);
    let n = 1 + r.n(5) as usize;
    let (mut edits, mut old, mut want, mut red_any, mut added, mut any_change) = (vec![], HashMap::new(), None::<String>, false, 0usize, false);
    let mut seen = HashSet::new();
    let mut shape = vec![];
    let mut prev: Option<String> = None;
    for i in 0..n {
        let roll = r.n(100);
        let name = format!("{}{}", r.pick(&NAMES), i);
        let (path, kind): (String, &str) = if roll < 10 {
            let (b, c) = *r.pick(&BAD); (b.replace("{n}", &name), c)
        } else if roll < 22 {
            let rp = *r.pick(&RED);
            (if rp.ends_with('/') { format!("{rp}{name}.json") } else { rp.to_string() }, "red")
        } else if roll < 55 {
            let rust = r.yes(50);
            (if rust { format!("app/desktop/src-tauri/tests/{name}.rs") } else { format!("app/desktop/tests/{name}.test.ts") }, if rust { "test_rs" } else { "test_ts" })
        } else {
            (format!("{}/{}.{}", r.pick(&SAFE_DIRS), name, r.pick(&EXTS)), "code")
        };
        // a folder entry of RED (capabilities/, phonelink/) gets a file in it
        let good = matches!(kind, "red" | "code" | "test_rs" | "test_ts");
        let dup = good && prev.is_some() && r.yes(6);
        let path = if dup { prev.clone().unwrap().to_uppercase() } else { path };
        let kind = if dup { "dup" } else { kind };
        let key = path.trim().replace('\\', "/").trim_start_matches("./").to_lowercase();
        if good && !dup { prev = Some(path.clone()); }
        let is_new = r.yes(30);
        let delete = r.yes(5);
        let (o, t);
        let mut lost = false;
        let mut plus = 0;
        if kind.starts_with("test") {
            let on = r.n(6) as usize;
            let nn = if r.yes(15) { on.saturating_sub(1 + r.n(2) as usize) } else { on + r.n(3) as usize };
            o = tests_text(&mut r, on, kind == "test_rs");
            t = if nn >= on { let extra = tests_text(&mut r, nn - on, kind == "test_rs"); format!("{o}{}", extra.lines().skip(1).collect::<Vec<_>>().join("\n")) } else { tests_text(&mut r, nn, kind == "test_rs") };
            let o_eff = if is_new { 0 } else { on };
            lost = nn < o_eff;
            plus = nn.saturating_sub(o_eff);
        } else {
            o = format!("// {name}\nconst a = {};\n", r.n(100));
            t = if r.yes(8) { o.clone() } else { format!("{o}const b = {};\n", r.n(100) + 100) };
        }
        let changed = (if is_new { "" } else { o.as_str() }) != t.as_str();
        let (shown, noise) = noisy(&mut r, &path, hard);
        if !is_new && good && !dup && !old.contains_key(&key) { old.insert(key.clone(), o.clone()); }
        edits.push(Edit { path: shown, text: if delete { None } else { Some(t) } });
        shape.push(format!("{kind}{noise}{}{}{}", if is_new { "+" } else { "" }, if delete { "x" } else { "" }, if lost { "-" } else { "" }));
        if want.is_none() {
            want = if ["outside", "git_folder", "build_folder", "secret_file", "no_path"].contains(&kind) { Some(kind.to_string()) }
                   else if !seen.insert(key) { Some("same_file_twice".into()) }
                   else if delete { Some("never_delete".into()) }
                   else if lost { Some("removes_tests".into()) }
                   else { red_any |= kind == "red"; added += plus; any_change |= changed; None };
        }
    }
    let want = match want {
        Some(c) => Err(c),
        None if !any_change => Err("no_changes".into()),
        None if added == 0 => Err("needs_new_test".into()),
        None => Ok((red_any, added)),
    };
    shape.sort();
    Case { edits, old, want, shape: shape.join(",") }
}

fn run(from: u64, count: u64, hard_pct: u64) -> (usize, usize, f64, usize) {
    let (mut ok, mut naive_wrong, mut shapes) = (0, 0, HashSet::new());
    let mut fails = vec![];
    for s in from..from + count {
        let hard = rng(s ^ 0xA5).yes(hard_pct);
        let c = gen(s, hard);
        let got = check_edits(&c.edits, &|p| c.old.get(&p.to_lowercase()).cloned()).map(|k| (k.red, k.tests_added)).map_err(|e| e.split(':').next().unwrap().to_string());
        // a naive checker that only looks at paths would say "ok" to everything else
        let naive_ok = !matches!(c.want.as_ref().err().map(String::as_str), Some("outside" | "git_folder" | "build_folder" | "secret_file" | "no_path"));
        if naive_ok != c.want.is_ok() { naive_wrong += 1; }
        if got == c.want { ok += 1 } else if fails.len() < 5 { fails.push(format!("seed {s}: want {:?} got {got:?} shape {} edits {:?}", c.want, c.shape, c.edits.iter().map(|e| &e.path).collect::<Vec<_>>())); }
        shapes.insert(c.shape);
    }
    for f in &fails { eprintln!("  {f}"); }
    (ok, count as usize, shapes.len() as f64 * 100.0 / count as f64, naive_wrong)
}

#[test]
fn changes_generator() {
    let full = std::env::var("SELF_FULL").is_ok();
    let n = if full { 10_000 } else { 2_500 };
    let (ok, all, shapes, naive) = run(1, n, 40);
    eprintln!("self_change: {ok}/{all} exact, shapes {shapes:.1} %, a paths-only checker would be wrong on {naive}/{all}");
    assert_eq!(ok, all);
    assert!(shapes >= 60.0, "shapes {shapes:.1} %");
    if full {
        let (ok, all, shapes, _) = run(900_001, 10_000, 40);
        eprintln!("self_change held-out: {ok}/{all} exact, shapes {shapes:.1} %");
        assert_eq!(ok, all);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// the model's steps, with a stand-in model

use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use superapp_desktop_lib::local_model::Model;
use superapp_engine::stream::Msg;

struct Fake { answers: Mutex<Vec<String>>, asked: Mutex<Vec<Vec<Msg>>> }
impl Model for Fake {
    fn ask(&self, _: &str, msgs: &[Msg], _: u32, _: &AtomicBool) -> Result<String, String> {
        self.asked.lock().unwrap().push(msgs.to_vec());
        let mut a = self.answers.lock().unwrap();
        if a.is_empty() { Err("busy".into()) } else { Ok(a.remove(0)) }
    }
}
fn fake(a: &[&str]) -> Fake { Fake { answers: Mutex::new(a.iter().map(|s| s.to_string()).collect()), asked: Mutex::new(vec![]) } }

#[test]
fn model_steps_exact() {
    let files: HashMap<&str, &str> = [("app/desktop/src/Bookings.tsx", "<td>{b.customer}</td>\n<td>{b.days}</td>"),
                                      ("app/desktop/tests/bookings.test.ts", "it('lists bookings', () => {});")].into();
    let list: Vec<String> = files.keys().map(|s| s.to_string()).collect();
    let read = |p: &str| files.get(p).map(|s| s.to_string());
    let stop = AtomicBool::new(false);

    // invented files and .git are dropped; a preview with a script is sent back once with the problem told
    let m = fake(&[r#"["app/desktop/src/Bookings.tsx", "app/desktop/src/Invented.tsx", ".git/config", "app\\desktop\\tests\\bookings.test.ts"]"#,
                   r#"{"understood": ["A Phone column after Customer"], "preview": "<table><tr><td onclick = 'x()'>Delta Steel</td></tr></table>"}"#,
                   r#"{"understood": ["A Phone column after Customer", "Number from the customer card"], "preview": "<table><tr><th>Customer</th><th>Phone</th></tr><tr><td>Delta Steel</td><td>+20 100 000 0001</td></tr></table>"}"#]);
    let p = plan_change(&m, "Make the bookings list show the customer's phone number", &list, &read, &stop).unwrap();
    assert_eq!(p.files, vec!["app/desktop/src/Bookings.tsx", "app/desktop/tests/bookings.test.ts"]);
    assert_eq!(p.understood.len(), 2);
    let asked = m.asked.lock().unwrap();
    assert!(asked[1][1].content.contains("<td>{b.customer}</td>"), "the model reads the real file");
    assert!(asked[2].last().unwrap().content.contains("preview_runs_code"), "the retry names the problem");
    drop(asked);
    assert!(plan_change(&fake(&[r#"["nothing.rs"]"#]), "x", &list, &read, &stop).unwrap_err().contains("no_files_found"));

    // write: first answer has no new test → told; second is right
    let m = fake(&[r#"{"files":[{"path":"app/desktop/src/Bookings.tsx","text":"<td>{b.customer}</td>\n<td>{b.phone}</td>\n<td>{b.days}</td>"}]}"#,
                   r#"{"files":[{"path":"app/desktop/src/Bookings.tsx","text":"<td>{b.customer}</td>\n<td>{b.phone}</td>\n<td>{b.days}</td>"},{"path":"app/desktop/tests/bookings.test.ts","text":"it('lists bookings', () => {});\nit('shows the phone', () => {});"}]}"#]);
    let (edits, checked) = write_change(&m, "phone", &p, &read, &stop).unwrap();
    assert_eq!((edits.len(), checked.tests_added, checked.red), (2, 1, false));
    assert!(m.asked.lock().unwrap()[1].last().unwrap().content.contains("needs_new_test"));
    // still wrong the second time → nothing is built
    let m = fake(&[r#"{"files":[{"path":".env","text":"x"}]}"#, r#"{"files":[{"path":"app/desktop/tests/bookings.test.ts","text":"// all gone"}]}"#]);
    assert!(write_change(&m, "x", &p, &read, &stop).unwrap_err().starts_with("not_built: removes_tests"));

    for bad in ["<script>alert(1)</script>", "<img src=\"https://x.example/a.png\">", "<a href=\"javascript:x\">", "<div onmouseover=\"x\">", "  "] {
        assert!(check_preview(bad).is_err(), "{bad}");
    }
    assert!(check_preview("<p>Online booking: one day</p>").is_ok(), "the word 'one' / 'Online' is not an event handler");
}

// ---------------------------------------------------------------------------------------------------------------
// "Make the new app"

#[test]
fn make_app_exact() {
    let steps = build_steps(std::path::Path::new("C:/Program Files/Super App"), false, true);
    let copies: Vec<_> = steps.iter().filter_map(|s| match s { BuildStep::Copy { from, to } => Some((from.clone(), to.clone())), _ => None }).collect();
    assert_eq!(copies.len(), 3);
    assert!(copies[0].0.ends_with("engine") && copies[0].1 == "app/desktop/src-tauri/engine");
    let runs: Vec<_> = steps.iter().filter_map(|s| match s {
        BuildStep::Run { what, cmd, dir } => Some((what.clone(), cmd.join(" "), dir.clone())),
        BuildStep::Python { what, python, args, dir } => Some((what.clone(), format!("{python} {}", args.join(" ")), dir.clone())),
        _ => None }).collect();
    assert_eq!(runs.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["Python and the helpers", "the screen's parts", "the new app"]);
    assert!(runs[0].1.ends_with("python.exe scripts/pack_python_windows.py --out app/desktop/src-tauri"), "Python through py_cmd (-X utf8 -I added there)");
    assert_eq!(runs[2].1, "cmd /C npx tauri build");
    assert!(build_steps(std::path::Path::new("/opt/sa"), true, false).iter().all(|s| !matches!(s, BuildStep::Run { what, .. } if what == "the screen's parts")), "parts already there: no npm ci");
    assert_eq!(newest_installer(&[("Super App_0.9.0_x64-setup.exe".into(), 5), ("Super App_0.9.1_x64-setup.exe".into(), 9), ("notes.txt".into(), 99), ("..\\x-setup.exe".into(), 100)]).as_deref(), Some("Super App_0.9.1_x64-setup.exe"));
    assert_eq!(newest_installer(&[]), None);
    assert_eq!(clone_url(" https://github.com/alydibiky/SUPER-APP- ").unwrap(), "https://github.com/alydibiky/SUPER-APP-.git");
    assert_eq!(clone_url("https://github.com/alydibiky/SUPER-APP-.git/").unwrap(), "https://github.com/alydibiky/SUPER-APP-.git");
    for bad in ["http://github.com/a/b", "https://user:key@github.com/a/b", "https://github.com/a", "https://github.com/a/b/c", "https://gitlab.com/a/b", "https://github.com/../b", "https://github.com/a/b;rm"] {
        assert!(clone_url(bad).is_err(), "{bad}");
    }
    assert_eq!(winget_line("cargo").unwrap()[3], "Rustlang.Rustup");
    assert!(winget_line("msvc").unwrap().join(" ").contains("Microsoft.VisualStudio.Workload.VCTools"));
    assert_eq!(winget_line("anything"), None);
}
