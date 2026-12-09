//! DOC-U5 (Ali's OK U1–U8): the AI may only name files Ali gave the chat (files, or folders with their files),
//! or a file directly in Documents/Super App AFTER Ali says "Use these" (U5). The real own_files.py does the
//! work and always writes a new copy (U7).
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use superapp_desktop_lib::attach::{labels, note_for_model, view_of, walk, AttachDesk, AttachView};
use superapp_desktop_lib::code_tool::CodeAsk;
use superapp_desktop_lib::file_tool::find_maker;
use superapp_desktop_lib::own_tool::{refused_code, resolve, Found, OwnDetail, OwnTool};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_own_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
/// Small PDFs made by reportlab (one page each, a unique word on each).
fn pdfs(dir: &Path, names: &[&str]) -> Vec<PathBuf> {
    let code = "import sys\nfrom reportlab.pdfgen import canvas\nfor i, p in enumerate(sys.argv[1:]):\n    c = canvas.Canvas(p); c.drawString(72, 720, 'PAGE-%d' % i); c.showPage(); c.save()\n";
    let ps: Vec<PathBuf> = names.iter().map(|n| dir.join(n)).collect();
    let ok = std::process::Command::new(superapp_desktop_lib::code_tool::python_for_tests()).arg("-I").arg("-c").arg(code).args(&ps).status().unwrap().success();
    assert!(ok);
    ps
}
fn tool(save: &Path) -> OwnTool {
    OwnTool { python: superapp_desktop_lib::code_tool::python_for_tests(), script: find_maker(None).unwrap().with_file_name("own_files.py"), save_dir: save.to_path_buf(), given: Mutex::new(vec![]), browser: None, office: None }
}
fn err(o: &superapp_engine::agent::ToolOut) -> String { serde_json::from_str::<Value>(&o.content).unwrap()["error"].as_str().unwrap_or("").to_string() }
fn chips(ps: &[PathBuf]) -> Vec<AttachView> { ps.iter().map(|p| view_of(p).unwrap()).collect() }

#[test]
fn a_folder_brings_its_files_subfolders_too_but_no_hidden_or_links() {
    let d = tmp("walk");
    let f = d.join("Invoices Nov");
    std::fs::create_dir_all(f.join("week 2")).unwrap();
    std::fs::create_dir_all(f.join(".git")).unwrap();
    std::fs::write(f.join("a.pdf"), b"%PDF").unwrap();
    std::fs::write(f.join("week 2/b.pdf"), b"%PDF").unwrap();
    std::fs::write(f.join("notes.txt"), b"x").unwrap();
    std::fs::write(f.join(".secret.pdf"), b"x").unwrap();
    std::fs::write(f.join("~$lock.docx"), b"x").unwrap();
    std::fs::write(f.join(".git/HEAD"), b"x").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("/etc/passwd", f.join("link.txt")).unwrap();
    let v = view_of(&f).unwrap();
    assert_eq!((v.kind.as_str(), v.files, v.more), ("folder", 3, false));
    assert_eq!(v.counts, vec![("pdf".to_string(), 2), ("text".to_string(), 1)]);
    let labs: Vec<String> = labels(std::slice::from_ref(&v)).into_iter().map(|(l, _, _)| l).collect();
    assert_eq!(labs, ["Invoices Nov/a.pdf", "Invoices Nov/notes.txt", "Invoices Nov/week 2/b.pdf"]);
    // the AI's note: names and kinds, never where the files are
    let note = note_for_model(&[v]);
    assert!(note.contains("folder \"Invoices Nov\": 3 files") && note.contains("\"Invoices Nov/week 2/b.pdf\" (pdf"), "{note}");
    assert!(!note.contains(&d.to_string_lossy().to_string()), "no full paths for the AI");
    // more than 200 → the first 200 by name, and it says so
    let big = d.join("Big");
    std::fs::create_dir_all(&big).unwrap();
    for i in 0..205 { std::fs::write(big.join(format!("{i:03}.pdf")), b"%PDF").unwrap(); }
    let (files, more) = walk(&big, 200);
    assert!(more && files.len() == 200 && files[199].ends_with("199.pdf"));
    let v = view_of(&big).unwrap();
    assert!(v.more && v.files == 200);
    // an empty folder and a missing file are not chips
    std::fs::create_dir_all(d.join("Empty")).unwrap();
    assert_eq!(view_of(&d.join("Empty")), Err("empty_folder".into()));
    assert_eq!(view_of(&d.join("nope.pdf")), Err("no_file".into()));
}

#[test]
fn chips_wait_in_the_type_box_then_go_with_the_message_and_become_recent() {
    let d = tmp("desk");
    let save = d.join("Super App");
    std::fs::create_dir_all(&save).unwrap();
    let ps = pdfs(&d, &["Quote 1.pdf", "Terms.pdf"]);
    let desk = AttachDesk::new(save.clone(), Some(d.join("data/recent_files.json")));
    let (added, skipped) = desk.add(&[ps[0].clone(), ps[0].clone(), ps[1].clone(), d.join("gone.pdf")]);
    assert_eq!(added.len(), 2, "the same file twice is one chip");
    assert_eq!(skipped, ["gone.pdf: no_file"]);
    desk.remove(added[1].id);
    assert_eq!(desk.pending().len(), 1);
    let sent = desk.take();
    assert_eq!(sent[0].name, "Quote 1.pdf");
    assert!(desk.pending().is_empty(), "sent chips leave the type box");
    // a file in Documents/Super App shows in Recent too; a recent file comes back by its NAME only
    std::fs::write(save.join("Made.docx"), b"PK").unwrap();
    let rec: Vec<String> = desk.recent().into_iter().map(|r| r.name).collect();
    assert!(rec.contains(&"Quote 1.pdf".to_string()) && rec.contains(&"Made.docx".to_string()), "{rec:?}");
    assert!(!rec.contains(&"Terms.pdf".to_string()), "a removed chip was never given");
    assert_eq!(desk.add_recent("Quote 1.pdf").unwrap().name, "Quote 1.pdf");
    assert!(desk.add_recent("../Terms.pdf").is_err() && desk.add_recent("Terms.pdf").is_err());
}

#[test]
fn only_given_files_or_the_apps_folder() {
    let d = tmp("resolve");
    let docs = d.join("Super App");
    std::fs::create_dir_all(&docs).unwrap();
    let elsewhere = d.join("Private");
    std::fs::create_dir_all(elsewhere.join("sub")).unwrap();
    let ps = pdfs(&elsewhere, &["Quote Al-Sayer.pdf", "sub/Inner.pdf"]);
    std::fs::write(docs.join("Mine.docx"), b"PK").unwrap();
    // not given and not in the app's folder → refused, whatever the spelling
    for n in ["Quote Al-Sayer.pdf", "../Private/Quote Al-Sayer.pdf", "/etc/passwd", "C:\\Windows\\x.pdf", "..", ".hidden.pdf", "", "Private/sub/Inner.pdf"] {
        assert!(resolve(n, &[], &docs).is_err(), "{n}");
    }
    // given → found by its name (any case); a folder's file by "Folder/sub/name"; the folder's name → all
    let given = vec![view_of(&ps[0]).unwrap(), view_of(&elsewhere).unwrap()];
    assert_eq!(resolve("quote al-sayer.PDF", &given, &docs).unwrap(), Found::Given(vec![ps[0].clone()]));
    assert_eq!(resolve("Private/sub/Inner.pdf", &given, &docs).unwrap(), Found::Given(vec![ps[1].clone()]));
    assert_eq!(resolve("private", &given, &docs).unwrap(), Found::Given(vec![ps[0].clone(), ps[1].clone()]));
    assert!(resolve("Private/../Private/sub/Inner.pdf", &given, &docs).is_err());
    // a plain name in Documents/Super App → found there (the tool asks Ali before using it)
    assert_eq!(resolve("Mine.docx", &[], &docs).unwrap(), Found::AppFolder(docs.join("Mine.docx")));
    assert!(resolve("sub/Mine.docx", &[], &docs).is_err(), "only files directly in the folder");
    std::fs::create_dir_all(docs.join("Box.pdf")).unwrap();
    assert!(resolve("Box.pdf", &[], &docs).is_err(), "a folder there is not a file");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&ps[0], docs.join("Link.pdf")).unwrap();
        assert_eq!(resolve("Link.pdf", &[], &docs), Err("no_file".into()), "a link is never followed");
        assert!(view_of(&docs.join("Link.pdf")).is_err());
    }
}

#[test]
fn merge_a_given_folder_into_a_new_copy() {
    let d = tmp("merge");
    let docs = d.join("Super App");
    let folder = d.join("Invoices Nov");
    std::fs::create_dir_all(&folder).unwrap();
    let ps = pdfs(&folder, &["01 Quote.pdf", "02 Terms.pdf", "03 Map.pdf"]);
    let before: Vec<Vec<u8>> = ps.iter().map(|p| std::fs::read(p).unwrap()).collect();
    let t = tool(&docs);
    let mut never = |_: CodeAsk| -> bool { panic!("given files need no question") };
    let mut note: Option<OwnDetail> = None;
    // before Ali gives them, the AI can't use them
    let o = t.run(&json!({"op": "merge", "files": ["Invoices Nov"]}), &mut never, &mut note);
    assert!(!o.ok && err(&o).starts_with("not_given"), "{}", o.content);
    t.give(&chips(std::slice::from_ref(&folder)));
    let o = t.run(&json!({"op": "merge", "files": ["Invoices Nov"]}), &mut never, &mut note);
    assert!(o.ok, "{}", o.content);
    let v: Value = serde_json::from_str(&o.content).unwrap();
    assert_eq!(v["made"][0]["pages"], 3);
    assert!(v["made"][0].get("pictures").is_none() && v["made"][0].get("path").is_none(), "the AI reads no pictures or paths");
    let card = note.take().expect("the result card");
    assert_eq!(card.op, "merge");
    assert_eq!(card.from.iter().map(|f| f.1).sum::<u32>(), card.made[0].pages, "page counts add up (R3)");
    assert!(Path::new(&card.made[0].path).starts_with(&docs));
    assert_eq!(ps.iter().map(|p| std::fs::read(p).unwrap()).collect::<Vec<_>>(), before, "the originals are byte for byte the same");
    // a page that doesn't exist → refused, nothing new left
    let n = std::fs::read_dir(&docs).unwrap().count();
    let o = t.run(&json!({"op": "pages", "files": ["Invoices Nov/02 Terms.pdf"], "keep": [1, 2]}), &mut never, &mut note);
    assert!(!o.ok && err(&o).starts_with("pages"), "{}", o.content);
    assert_eq!(std::fs::read_dir(&docs).unwrap().count(), n);
    // an unknown job is refused before anything runs
    assert_eq!(err(&t.run(&json!({"op": "delete", "files": ["Invoices Nov"]}), &mut never, &mut note)), "op");
}

#[test]
fn a_file_found_in_documents_super_app_is_used_only_after_yes() {
    let d = tmp("ask");
    let docs = d.join("Super App");
    std::fs::create_dir_all(&docs).unwrap();
    pdfs(&docs, &["Quote Nov.pdf"]);
    let t = tool(&docs);
    let mut note = None;
    let mut asked: Vec<CodeAsk> = vec![];
    let o = t.run(&json!({"op": "read", "files": ["Quote Nov.pdf"]}), &mut |a| { asked.push(a); false }, &mut note);
    assert!(!o.ok && err(&o).starts_with("not_allowed"), "{}", o.content);
    assert_eq!(asked.len(), 1);
    assert_eq!((asked[0].why.as_str(), asked[0].purpose.as_str()), ("use_files", "Documents/Super App"));
    assert_eq!(asked[0].files[0].0, "Quote Nov.pdf");
    assert!(t.given.lock().unwrap().is_empty(), "a No gives nothing");
    let o = t.run(&json!({"op": "read", "files": ["Quote Nov.pdf"]}), &mut |_| true, &mut note);
    assert!(o.ok, "{}", o.content);
    assert_eq!(t.given.lock().unwrap().len(), 1, "after Yes it is this chat's file");
    // now it is given: no second question
    let o = t.run(&json!({"op": "read", "files": ["Quote Nov.pdf"]}), &mut |_| panic!("asked twice"), &mut note);
    assert!(o.ok);
    // another chat starts with nothing
    t.reset(vec![]);
    assert_eq!(t.note(), "");
}

#[test]
fn the_screen_gets_only_a_short_refusal_code() {
    use superapp_engine::agent::ToolOut;
    assert_eq!(refused_code(&ToolOut::err("not_given: Quote.pdf")), "refused:not_given");
    assert_eq!(refused_code(&ToolOut::err("locked: C:\\Users\\Ali\\secret.pdf")), "refused:locked");
    assert_eq!(refused_code(&ToolOut::err("/home/x/y: boom")), "refused:failed", "a path is never a code");
    assert_eq!(refused_code(&ToolOut::err("")), "refused:failed");
}
