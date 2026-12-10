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

// ---------- SK-U5 / SK-U6 (Ali's picks 2026-12-09) ----------

#[test]
fn check_card_says_exactly_what_is_inside_before_saving() {
    use superapp_desktop_lib::skills_store::{unpack_files, unpack_upload};
    let d = tmp("check");
    let s = SkillStore::new(d.join("skills"));
    let text = md("pdf-fill-forms", "Fill a PDF form (customs, site permits) from your data. ملء النماذج.", "1. Read the form.");
    let files = vec![
        ("pdf-fill-forms/SKILL.md".to_string(), text.clone().into_bytes()),
        ("pdf-fill-forms/fill.py".to_string(), b"print('fill')".to_vec()),
        ("pdf-fill-forms/forms/customs.md".to_string(), b"# Customs".to_vec()),
        ("pdf-fill-forms/.DS_Store".to_string(), b"junk".to_vec()),
    ];
    let u = unpack_files(files.clone()).unwrap();
    let c = s.check(&u);
    assert_eq!(c.name, "pdf-fill-forms");
    assert_eq!(c.desc_chars, "Fill a PDF form (customs, site permits) from your data. ملء النماذج.".chars().count());
    assert_eq!(c.md_bytes, text.len() as u64);
    assert_eq!(c.total_bytes, (text.len() + 13 + 9) as u64);
    assert_eq!(c.files, vec!["fill.py", "forms/customs.md"]);
    assert_eq!(c.programs, vec!["fill.py"]);
    assert!(!c.exists && c.text == text);
    assert!(s.list().iter().all(|r| r.name != "pdf-fill-forms"), "checking saves nothing");
    // the same skill as a zip and as a folder give the same card
    let z = zip_of(&files.iter().map(|(n, b)| Entry::File(n.clone(), b.clone())).collect::<Vec<_>>());
    assert_eq!(s.check(&unpack_upload("pdf-fill-forms.zip", &z).unwrap()), c);
    // saved from the folder: source, group guess, programs, size
    assert_eq!(s.import_files(files.clone(), false), Ok("pdf-fill-forms".into()));
    let r = s.row("pdf-fill-forms").unwrap();
    assert_eq!((r.source.as_str(), r.group.as_str(), r.programs.clone(), r.size), ("folder", "papers", vec!["fill.py".to_string()], text.len() as u64));
    assert!(s.check(&u).exists, "now the card says it is there (Add asks Replace?)");
    assert_eq!(s.import_files(files, false), Err(StoreError::Exists("pdf-fill-forms".into())));
    // folder traps: a path outside, the same path twice, SKILL.md over 256 KB
    for (bad, want) in [
        (vec![("a/SKILL.md".to_string(), md("a", "b", "c").into_bytes()), ("a/../../evil.md".to_string(), b"x".to_vec())], StoreError::UnsafePath("a/../../evil.md".into())),
        (vec![("C:/a/SKILL.md".to_string(), md("a", "b", "c").into_bytes())], StoreError::UnsafePath("C:/a/SKILL.md".into())),
        (vec![("a/SKILL.md".to_string(), md("a", "b", "c").into_bytes()), ("a\\SKILL.md".to_string(), md("a", "b", "d").into_bytes())], StoreError::UnsafePath("a\\SKILL.md".into())),
    ] { assert_eq!(unpack_files(bad).err(), Some(want)); }
    let big = md("big", "b", &"x".repeat(256 * 1024));
    assert!(matches!(unpack_files(vec![("big/SKILL.md".into(), big.clone().into_bytes())]).err(), Some(StoreError::Bad(superapp_engine::skills::SkillError::TooBig(_)))));
    assert!(matches!(unpack_upload("SKILL.md", big.as_bytes()).err(), Some(StoreError::Bad(superapp_engine::skills::SkillError::TooBig(_)))));
    assert_eq!(all_files(&d.join("skills")).iter().filter(|f| f.contains("evil")).count(), 0);
}

#[test]
fn export_is_byte_for_byte_and_comes_back_unchanged() {
    let d = tmp("roundtrip");
    let s = SkillStore::new(d.join("skills"));
    // a Claude-made skill with CRLF, a BOM, extra header keys and a binary file: nothing may change
    let text = "\u{feff}---\r\nname: load-chart-check\r\ndescription: \"Read a crane's load chart: radius, boom, margin.\"\r\nlicense: Apache-2.0\r\nmetadata:\r\n  author: Ali\r\n---\r\n# Steps\r\n1. Read charts/README.md\r\n";
    let bin: Vec<u8> = (0..=255u8).collect();
    let z = zip_of(&[Entry::File("load-chart-check/SKILL.md".into(), text.as_bytes().to_vec()), Entry::File("load-chart-check/charts/README.md".into(), b"rows".to_vec()), Entry::File("load-chart-check/charts/ltm.bin".into(), bin.clone())]);
    s.import_zip(&z, false).unwrap();
    assert_eq!(s.text("load-chart-check").unwrap(), text);
    let folder = s.export_folder("load-chart-check", &d.join("out")).unwrap();
    assert!(folder.ends_with("load-chart-check"));
    assert_eq!(std::fs::read(folder.join("SKILL.md")).unwrap(), text.as_bytes());
    assert_eq!(std::fs::read(folder.join("charts/ltm.bin")).unwrap(), bin);
    assert!(s.export_folder("load-chart-check", &d.join("out")).unwrap().ends_with("load-chart-check (2)"), "never replaces a folder");
    // the exported folder comes back into a fresh app unchanged
    let s2 = SkillStore::new(d.join("other"));
    let files: Vec<(String, Vec<u8>)> = all_files(&folder).into_iter().map(|f| (format!("load-chart-check/{f}"), std::fs::read(folder.join(&f)).unwrap())).collect();
    s2.import_files(files, false).unwrap();
    for f in ["SKILL.md", "charts/README.md", "charts/ltm.bin"] {
        assert_eq!(std::fs::read(d.join("other/load-chart-check").join(f)).unwrap(), std::fs::read(d.join("skills/load-chart-check").join(f)).unwrap(), "{f}");
    }
    // and the .zip export holds the same bytes
    let mut zz = zip::ZipArchive::new(std::io::Cursor::new(s.export_zip("load-chart-check").unwrap())).unwrap();
    let mut got = vec![];
    std::io::Read::read_to_end(&mut zz.by_name("load-chart-check/SKILL.md").unwrap(), &mut got).unwrap();
    assert_eq!(got, text.as_bytes());
}

#[test]
fn groups_guess_then_ali_decides() {
    use superapp_desktop_lib::skills_store::guess_group;
    assert_eq!(guess_group("crane-quotation", "Write a crane rental quotation in EGP."), "work");
    assert_eq!(guess_group("site-photo-report", "Turn site photos into a short report."), "papers");
    assert_eq!(guess_group("turkish-practice", "Turkish practice: 10 phrases a day."), "learning");
    assert_eq!(guess_group("skill-creator", "Make a skill."), "other");
    let d = tmp("groups");
    let s = SkillStore::new(d.join("skills"));
    s.import_md(&md("rfq-reply", "Answer an RFQ email.", "x"), false).unwrap();
    assert_eq!(s.row("rfq-reply").unwrap().group, "work");
    s.set_group("rfq-reply", "papers").unwrap();
    assert_eq!(SkillStore::new(d.join("skills")).row("rfq-reply").unwrap().group, "papers", "kept on disk");
    assert_eq!(s.set_group("rfq-reply", "money"), Err(StoreError::NotFound));
    assert_eq!(s.set_group("nope", "work"), Err(StoreError::NotFound));
    s.set_group("skill-creator", "work").unwrap();
    assert_eq!(s.row("skill-creator").unwrap().group, "work");
    assert_eq!(s.row("skill-creator").unwrap().source, "built_in");
    s.import_made(&md("made-one", "From a chat.", "x"), false).unwrap();
    assert_eq!(s.row("made-one").unwrap().source, "chat");
}

#[test]
fn used_in_lists_the_questions_that_read_the_skill() {
    use superapp_desktop_lib::chats::{ChatStore, SavedChat, SavedTurn, SkillStep};
    let d = tmp("usedin");
    let cs = ChatStore::new(d.join("chats"));
    let turn = |q: &str, steps: &[(&str, &str)]| SavedTurn { user: q.into(), skills: steps.iter().map(|(s, n)| SkillStep { step: (*s).into(), name: (*n).into(), detail: String::new() }).collect(), ..Default::default() };
    cs.save(&SavedChat { id: "c1".into(), title: "Delta Steel".into(), created_ms: 1, updated_ms: 10, project: String::new(), turns: vec![
        turn("Quote for Delta Steel Co.: 50 t crane, 6 days", &[("read", "crane-quotation"), ("file", "crane-quotation")]),
        turn("thanks", &[]),
        turn("Again with transport", &[("read", "crane-quotation"), ("read", "rfq-reply")]),
    ] }).unwrap();
    cs.save(&SavedChat { id: "c2".into(), title: "Nile Build".into(), created_ms: 2, updated_ms: 20, project: String::new(), turns: vec![
        turn("Quote for Nile Build", &[("skipped", "crane-quotation")]),
        turn("100 t crawler quote", &[("read", "crane-quotation")]),
    ] }).unwrap();
    let u = cs.skill_uses("crane-quotation");
    assert_eq!(u.iter().map(|x| (x.chat.as_str(), x.turn)).collect::<Vec<_>>(), vec![("c2", 1), ("c1", 2), ("c1", 0)]);
    assert_eq!(u[2].question, "Quote for Delta Steel Co.: 50 t crane, 6 days");
    assert_eq!(cs.skill_uses("rfq-reply").len(), 1);
    assert!(cs.skill_uses("crane").is_empty(), "exact names only");
}

#[test]
fn dropped_file_or_folder_is_read_with_the_same_limits() {
    use superapp_desktop_lib::skills_store::unpack_path;
    let d = tmp("drop");
    let s = SkillStore::new(d.join("skills"));
    let f = d.join("in/site-photo-report");
    std::fs::create_dir_all(f.join("refs")).unwrap();
    std::fs::write(f.join("SKILL.md"), md("site-photo-report", "Turn site photos into a short report.", "x")).unwrap();
    std::fs::write(f.join("refs/captions.md"), "c").unwrap();
    let c = s.check(&unpack_path(&f).unwrap());
    assert_eq!((c.name.as_str(), c.files.clone()), ("site-photo-report", vec!["refs/captions.md".to_string()]));
    #[cfg(unix)]
    {
        std::fs::write(d.join("secret.txt"), "SECRET").unwrap();
        std::os::unix::fs::symlink(d.join("secret.txt"), f.join("refs/link.md")).unwrap();
        let c = s.check(&unpack_path(&f).unwrap());
        assert!(!c.files.iter().any(|x| x.contains("link")), "a link is never followed");
        std::os::unix::fs::symlink(&f, d.join("in/linked")).unwrap();
        assert!(matches!(unpack_path(&d.join("in/linked")), Err(StoreError::UnsafePath(_))));
    }
    // a single dropped SKILL.md and a dropped zip
    std::fs::write(d.join("in/SKILL.md"), md("one-file", "One file.", "x")).unwrap();
    assert_eq!(s.check(&unpack_path(&d.join("in/SKILL.md")).unwrap()).name, "one-file");
    std::fs::write(d.join("in/z.zip"), zip_of(&[Entry::File("zz/SKILL.md".into(), md("zz", "Zip.", "x").into_bytes())])).unwrap();
    assert_eq!(s.check(&unpack_path(&d.join("in/z.zip")).unwrap()).name, "zz");
    // a folder with no SKILL.md, or too many files
    std::fs::create_dir_all(d.join("in/empty")).unwrap();
    assert!(matches!(unpack_path(&d.join("in/empty")), Err(StoreError::NoSkillFile)));
    let many = d.join("in/many");
    std::fs::create_dir_all(&many).unwrap();
    for i in 0..=200 { std::fs::write(many.join(format!("{i}.md")), "x").unwrap(); }
    assert!(matches!(unpack_path(&many), Err(StoreError::TooManyFiles)));
}

#[test]
fn saved_header_is_one_claude_can_read() {
    let d = tmp("claudefix");
    let s = SkillStore::new(d.join("skills"));
    let text = "---\nname: rfq-reply\ndescription: Answer an RFQ email: draft the reply for you to check.\n---\n1. x\n";
    let c = s.check(&superapp_desktop_lib::skills_store::unpack_md(text).unwrap());
    assert!(c.claude_fix);
    s.import_made(text, false).unwrap();
    assert_eq!(s.text("rfq-reply").unwrap(), "---\nname: rfq-reply\ndescription: 'Answer an RFQ email: draft the reply for you to check.'\n---\n1. x\n");
    assert_eq!(s.row("rfq-reply").unwrap().description, "Answer an RFQ email: draft the reply for you to check.");
}
