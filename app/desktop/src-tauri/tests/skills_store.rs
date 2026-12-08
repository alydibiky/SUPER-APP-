//! Skills on the laptop (K-U1, K-U4, K-U5): import, on/off, remove to trash, export for Claude.
//! Exact tests first, then a generator of random uploads (good ones and traps) where the expected
//! result is known from how each case was built. Nothing may ever be written outside the skills folder.

use std::io::Write;
use std::path::{Path, PathBuf};
use superapp_desktop_lib::skills_store::{SkillStore, StoreError, BUILT_IN};
use superapp_engine::rng::Rng;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_skills_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn md(name: &str, desc: &str, body: &str) -> String { format!("---\nname: {name}\ndescription: {desc}\n---\n{body}\n") }

enum Entry { File(String, Vec<u8>), Link(String, String), Bomb(String) }

/// 21 MB of one letter, compressed once (tiny in the zip) and copied into each bomb case.
fn bomb_zip() -> &'static [u8] {
    static B: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    B.get_or_init(|| zip_of(&[Entry::File("big.bin".into(), vec![b'a'; 21 * 1024 * 1024])]))
}

fn zip_of(entries: &[Entry]) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    {
        let mut w = zip::ZipWriter::new(&mut out);
        let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for e in entries {
            match e {
                Entry::File(n, b) => { w.start_file(n.as_str(), o).unwrap(); w.write_all(b).unwrap(); }
                Entry::Link(n, t) => { w.add_symlink(n.as_str(), t.as_str(), o).unwrap(); }
                Entry::Bomb(n) => {
                    let mut src = zip::ZipArchive::new(std::io::Cursor::new(bomb_zip())).unwrap();
                    w.raw_copy_file_rename(src.by_index(0).unwrap(), n.as_str()).unwrap();
                }
            }
        }
        w.finish().unwrap();
    }
    out.into_inner()
}

/// Every file under `dir` (relative), to prove nothing landed elsewhere.
fn all_files(dir: &Path) -> Vec<String> {
    let mut out = vec![];
    fn walk(b: &Path, d: &Path, o: &mut Vec<String>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { walk(b, &p, o) } else { o.push(p.strip_prefix(b).unwrap().to_string_lossy().replace('\\', "/")); }
        }
    }
    walk(dir, dir, &mut out);
    out.sort();
    out
}

#[test]
fn built_in_creator_is_valid_and_listed() {
    let d = tmp("builtin");
    let s = SkillStore::new(d.join("skills"));
    for (n, t) in BUILT_IN { assert_eq!(&superapp_engine::skills::parse(t).unwrap().name, n); }
    let l = s.list();
    assert_eq!(l[0].name, "skill-creator");
    assert!(l[0].built_in && l[0].on);
    assert_eq!(s.remove("skill-creator"), Err(StoreError::BuiltIn("skill-creator".into())));
    assert_eq!(s.import_md(&md("skill-creator", "mine", "x"), true), Err(StoreError::BuiltIn("skill-creator".into())));
    s.set_on("skill-creator", false).unwrap();
    assert!(!s.list()[0].on);
    assert!(s.enabled().iter().all(|r| r.name != "skill-creator"));
    s.set_on("skill-creator", true).unwrap();
    assert!(s.enabled().iter().any(|r| r.name == "skill-creator"));
}

#[test]
fn claude_zip_imports_and_round_trips() {
    let d = tmp("claude");
    let s = SkillStore::new(d.join("skills"));
    let skill = md("crane-quotation", "Write a crane rental quotation in KWD or EGP. Use for عرض سعر ونش.", "1. Ask for the client.");
    let z = zip_of(&[
        Entry::File("crane-quotation/SKILL.md".into(), skill.clone().into_bytes()),
        Entry::File("crane-quotation/reference/rates.md".into(), b"# Rates\nfrom Ali".to_vec()),
        Entry::File("crane-quotation/scripts/total.py".into(), b"print(1)".to_vec()),
        Entry::File("__MACOSX/crane-quotation/._SKILL.md".into(), b"junk".to_vec()),
    ]);
    assert_eq!(s.import_zip(&z, false), Ok("crane-quotation".into()));
    let r = s.list().into_iter().find(|r| r.name == "crane-quotation").unwrap();
    assert_eq!(r.files, vec!["reference/rates.md", "scripts/total.py"]);
    assert!(r.has_scripts && r.on && !r.built_in);
    assert_eq!(s.read("crane-quotation").unwrap().body, "1. Ask for the client.\n");
    assert_eq!(s.read_file("crane-quotation", "reference/rates.md").unwrap(), "# Rates\nfrom Ali");
    assert_eq!(s.read_file("crane-quotation", "../state.json"), Err(StoreError::NotFound));
    assert_eq!(s.read_file("crane-quotation", "SKILL.md"), Err(StoreError::NotFound));
    // the same again: never replaced silently
    assert_eq!(s.import_zip(&z, false), Err(StoreError::Exists("crane-quotation".into())));
    // export → import in a fresh store gives the same files
    let out = d.join("Documents");
    let p1 = s.export_to("crane-quotation", &out).unwrap();
    let p2 = s.export_to("crane-quotation", &out).unwrap();
    assert!(p1.ends_with("crane-quotation.zip") && p2.ends_with("crane-quotation (2).zip"));
    let s2 = SkillStore::new(d.join("other"));
    assert_eq!(s2.import_zip(&std::fs::read(&p1).unwrap(), false), Ok("crane-quotation".into()));
    assert_eq!(all_files(&d.join("other/crane-quotation")), all_files(&d.join("skills/crane-quotation")));
    // replace = old one to the trash, never deleted
    let z2 = zip_of(&[Entry::File("SKILL.md".into(), md("crane-quotation", "v2", "two").into_bytes())]);
    assert_eq!(s.import_zip(&z2, true), Ok("crane-quotation".into()));
    assert_eq!(s.read("crane-quotation").unwrap().body, "two\n");
    assert!(all_files(&d.join("skills/.trash")).iter().any(|f| f.ends_with("reference/rates.md")));
    // remove → trash; off state for a removed skill is harmless
    s.set_on("crane-quotation", false).unwrap();
    s.remove("crane-quotation").unwrap();
    assert!(s.list().iter().all(|r| r.name != "crane-quotation"));
    assert_eq!(s.remove("crane-quotation"), Err(StoreError::NotFound));
    // a re-made skill starts on again
    s.import_md(&md("crane-quotation", "v3", "three"), false).unwrap();
    assert!(s.enabled().iter().any(|r| r.name == "crane-quotation"));
}

#[test]
fn exact_traps() {
    let d = tmp("traps");
    let s = SkillStore::new(d.join("skills"));
    let good = md("a-skill", "Does a.", "x").into_bytes();
    let f = |n: &str, b: &[u8]| Entry::File(n.into(), b.to_vec());
    assert_eq!(s.import_zip(b"not a zip", false), Err(StoreError::NotZip));
    assert_eq!(s.import_zip(&zip_of(&[f("a/readme.md", b"x")]), false), Err(StoreError::NoSkillFile));
    assert_eq!(s.import_zip(&zip_of(&[f("a/b/c/SKILL.md", &good)]), false), Err(StoreError::NoSkillFile));
    assert_eq!(s.import_zip(&zip_of(&[f("a/SKILL.md", &good), f("b/SKILL.md", &good)]), false), Err(StoreError::TwoSkills));
    for bad in ["../evil.txt", "a/../../evil.txt", "/etc/evil", "C:/evil.txt", "a\\..\\..\\evil.txt"] {
        let r = s.import_zip(&zip_of(&[f("a/SKILL.md", &good), f(bad, b"x")]), false);
        assert!(matches!(r, Err(StoreError::UnsafePath(_)) | Err(StoreError::NotZip)), "{bad}: {r:?}");
    }
    assert!(matches!(s.import_zip(&zip_of(&[f("a/SKILL.md", &good), Entry::Link("a/l".into(), "/etc/passwd".into())]), false), Err(StoreError::UnsafePath(_))));
    // a zip bomb: 21 MB of one letter, small on the way in
    assert_eq!(s.import_zip(&zip_of(&[f("a/SKILL.md", &good), Entry::Bomb("a/big.bin".into())]), false), Err(StoreError::TooBig));
    let many: Vec<Entry> = std::iter::once(f("a/SKILL.md", &good)).chain((0..250).map(|i| f(&format!("a/f{i}.md"), b"x"))).collect();
    assert_eq!(s.import_zip(&zip_of(&many), false), Err(StoreError::TooManyFiles));
    assert!(matches!(s.import_md("no header", false), Err(StoreError::Bad(_))));
    assert!(matches!(s.import_md(&md("Bad_Name", "x", "y"), false), Err(StoreError::Bad(_))));
    // nothing at all was written by the refused uploads
    assert!(all_files(&d).is_empty(), "{:?}", all_files(&d));
    // windows line ends and a BOM are fine
    assert_eq!(s.import_md(&format!("\u{feff}{}", md("crlf-skill", "وصف بالعربي", "خطوة").replace('\n', "\r\n")), false), Ok("crlf-skill".into()));
    assert_eq!(s.read("crlf-skill").unwrap().description, "وصف بالعربي");
    // a hand-made folder whose SKILL.md is broken is simply not listed
    std::fs::create_dir_all(d.join("skills/broken")).unwrap();
    std::fs::write(d.join("skills/broken/SKILL.md"), "nothing").unwrap();
    // a folder whose name differs from the skill's name is not listed either
    std::fs::create_dir_all(d.join("skills/other-name")).unwrap();
    std::fs::write(d.join("skills/other-name/SKILL.md"), md("real-name", "x", "y")).unwrap();
    let names: Vec<String> = s.list().into_iter().map(|r| r.name).collect();
    assert_eq!(names, vec!["skill-creator", "crlf-skill"]);
    assert_eq!(s.set_on("broken", false), Err(StoreError::NotFound));
}

// ---------- the generator ----------

const WORDS: &[&str] = &["crane", "quote", "invoice", "report", "safety", "check", "rope", "hook", "ونش", "عرض", "سعر", "فاتورة", "فحص"];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Trap { None, Traversal, Link, Two, NoSkill, Deep, BadHeader, BadName, Bomb, BuiltIn, Exists, Replace }

/// One random upload and what must happen to it.
fn case(r: &mut Rng, i: u64, hard: bool) -> (Vec<Entry>, Trap, String, Vec<String>) {
    let name = format!("{}-{}{}", WORDS[r.range(0, 7) as usize], i, if r.chance(30) { "-v2" } else { "" });
    let pick = r.range(0, 99);
    let trap = match pick { 0..=54 => Trap::None, 55..=59 => Trap::Traversal, 60..=63 => Trap::Link, 64..=67 => Trap::Two, 68..=71 => Trap::NoSkill,
        72..=75 => Trap::Deep, 76..=79 => Trap::BadHeader, 80..=83 => Trap::BadName, 84..=85 => Trap::Bomb, 86..=89 => Trap::BuiltIn, 90..=94 => Trap::Exists, _ => Trap::Replace };
    let mut desc: String = (0..r.range(2, 12)).map(|_| WORDS[r.range(0, WORDS.len() as u64 - 1) as usize]).collect::<Vec<_>>().join(" ");
    if hard && r.chance(50) { desc = format!("  {desc}\u{200f} 🏗 ١٢٣ "); }
    let sk_name = match trap { Trap::BadName => format!("{}_X", name), Trap::BuiltIn => "skill-creator".into(), _ => name.clone() };
    let mut text = md(&sk_name, &desc, "1. step\n2. ثاني");
    if trap == Trap::BadHeader { text = text.replacen("---\n", "", 1); }
    if hard && r.chance(40) { text = text.replace('\n', "\r\n"); }
    if hard && r.chance(20) { text = format!("\u{feff}{text}"); }
    let top = r.chance(25); // SKILL.md at the zip's top instead of inside a folder
    let pre = if top { String::new() } else { format!("{}/", if r.chance(80) { name.clone() } else { format!("folder {i}") }) };
    let mut es = vec![Entry::File(format!("{pre}SKILL.md"), text.clone().into_bytes())];
    let mut extra = vec![];
    for k in 0..r.range(0, 5) {
        let rel = match r.range(0, 3) { 0 => format!("reference/r{k}.md"), 1 => format!("scripts/s{k}.py"), 2 => format!("assets/a {k}.txt"), _ => format!("n{k}.md") };
        es.push(Entry::File(format!("{pre}{rel}"), format!("file {k}").into_bytes()));
        extra.push(rel);
    }
    if r.chance(15) { es.push(Entry::File(format!("__MACOSX/{pre}._x"), b"j".to_vec())); }
    match trap {
        Trap::Traversal => { let bad = ["../x", "a/../../x", "/abs/x", "C:/x", "..\\x"][r.range(0, 4) as usize]; es.insert(r.range(0, es.len() as u64) as usize, Entry::File(bad.into(), b"x".to_vec())); }
        Trap::Link => es.push(Entry::Link(format!("{pre}link"), "../../outside".into())),
        Trap::Two => es.push(Entry::File(if top { "other/SKILL.md".into() } else { "SKILL.md".into() }, text.clone().into_bytes())),
        Trap::NoSkill => { es.remove(0); }
        Trap::Deep => { es[0] = Entry::File(format!("x/y/{pre}SKILL.md"), text.clone().into_bytes()); }
        Trap::Bomb => es.push(Entry::Bomb(format!("{pre}big.bin"))),
        _ => {}
    }
    extra.sort();
    (es, trap, name, extra)
}

fn run(seed: u64, n: u64, hard_share: u64) -> (u64, u64, Vec<String>) {
    let d = tmp(&format!("gen{seed}"));
    let root = d.join("skills");
    let s = SkillStore::new(root.clone());
    let mut r = Rng::new(seed);
    let (mut ok, mut shapes) = (0u64, std::collections::HashSet::new());
    let mut fails = vec![];
    let mut have: Vec<String> = vec![];
    for i in 0..n {
        let hard = r.chance(hard_share);
        let (es, trap, name, extra) = case(&mut r, i, hard);
        let target = match trap { Trap::Exists | Trap::Replace if !have.is_empty() => have[r.range(0, have.len() as u64 - 1) as usize].clone(), _ => name.clone() };
        let es = if matches!(trap, Trap::Exists | Trap::Replace) && target != name {
            es.into_iter().map(|e| match e { Entry::File(p, b) if p.ends_with("SKILL.md") => Entry::File(p, String::from_utf8(b).unwrap().replace(&format!("name: {name}"), &format!("name: {target}")).into_bytes()), e => e }).collect()
        } else { es };
        shapes.insert(format!("{trap:?}{hard}{}", extra.len()));
        let got = s.import_zip(&zip_of(&es), trap == Trap::Replace);
        let good = match (trap, &got) {
            (Trap::None, Ok(n)) => n == &name && s.row(&name).is_some_and(|x| x.files == extra && x.on),
            (Trap::Exists, Err(StoreError::Exists(n))) => n == &target && target != name,
            (Trap::Exists, Ok(n)) => have.is_empty() && n == &name,
            (Trap::Replace, Ok(n)) => n == &target && s.row(n).is_some_and(|x| x.files == extra),
            (Trap::Traversal, Err(StoreError::UnsafePath(_))) | (Trap::Link, Err(StoreError::UnsafePath(_))) => true,
            (Trap::Two, Err(StoreError::TwoSkills)) => true,
            (Trap::NoSkill, Err(StoreError::NoSkillFile)) | (Trap::Deep, Err(StoreError::NoSkillFile)) => true,
            (Trap::BadHeader, Err(StoreError::Bad(_))) | (Trap::BadName, Err(StoreError::Bad(_))) => true,
            (Trap::Bomb, Err(StoreError::TooBig)) => true,
            (Trap::BuiltIn, Err(StoreError::BuiltIn(_))) => true,
            _ => false,
        };
        if let Ok(n) = &got { if !have.contains(n) { have.push(n.clone()); } }
        if good { ok += 1 } else if fails.len() < 10 { fails.push(format!("seed {seed} case {i} {trap:?} hard={hard}: {got:?}")); }
    }
    // nothing outside the skills folder, no temp folders left behind
    let outside: Vec<String> = all_files(&d).into_iter().filter(|f| !f.starts_with("skills/")).collect();
    assert!(outside.is_empty(), "{outside:?}");
    assert!(std::fs::read_dir(&root).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().starts_with(".tmp")));
    let _ = std::fs::remove_dir_all(&d);
    let _ = shapes.len();
    (ok, n, fails)
}

#[test]
fn generator_sample_2500() {
    let (ok, n, fails) = run(7, 2_500, 50);
    assert_eq!(ok, n, "{fails:#?}");
}

#[test]
#[ignore]
fn generator_10000_and_held_out() {
    for (seed, label) in [(11, "main"), (90_001, "held-out")] {
        let (ok, n, fails) = run(seed, 10_000, 50);
        println!("{label}: {ok}/{n}");
        assert_eq!(ok, n, "{fails:#?}");
    }
}
