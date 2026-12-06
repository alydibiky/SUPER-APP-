//! DOC-U5: the AI may only name files Ali gave the chat or files directly in Documents/Super App (own_tool.rs);
//! the real own_files.py does the work and always writes a new copy.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use superapp_desktop_lib::file_tool::find_maker;
use superapp_desktop_lib::own_tool::{resolve, OwnTool};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_own_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
/// Two small PDFs made by reportlab (one page each, a unique word on each).
fn pdfs(dir: &Path) -> (PathBuf, PathBuf) {
    let code = "import sys\nfrom reportlab.pdfgen import canvas\nfor p, w in ((sys.argv[1], 'ALPHA-PAGE'), (sys.argv[2], 'BETA-PAGE')):\n    c = canvas.Canvas(p); c.drawString(72, 720, w); c.showPage(); c.save()\n";
    let (a, b) = (dir.join("Quote Al-Sayer.pdf"), dir.join("Terms.pdf"));
    let ok = std::process::Command::new("python3").arg("-I").arg("-c").arg(code).arg(&a).arg(&b).status().unwrap().success();
    assert!(ok);
    (a, b)
}
fn tool(save: &Path) -> OwnTool {
    OwnTool { python: "python3".into(), script: find_maker(None).unwrap().with_file_name("own_files.py"), save_dir: save.to_path_buf(), given: Mutex::new(vec![]), browser: None, office: None }
}
fn err(o: &superapp_engine::agent::ToolOut) -> String { serde_json::from_str::<Value>(&o.content).unwrap()["error"].as_str().unwrap_or("").to_string() }

#[test]
fn only_given_files_or_the_apps_folder() {
    let d = tmp("resolve");
    let docs = d.join("Super App");
    std::fs::create_dir_all(&docs).unwrap();
    let elsewhere = d.join("Private");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let (a, _) = pdfs(&elsewhere);
    std::fs::write(docs.join("Mine.docx"), b"PK").unwrap();
    // not given and not in the app's folder → refused, whatever the spelling
    for n in ["Quote Al-Sayer.pdf", "../Private/Quote Al-Sayer.pdf", "/etc/passwd", "C:\\Windows\\x.pdf", "..", ".hidden.pdf", ""] {
        assert!(resolve(n, &[], &docs).is_err(), "{n}");
    }
    // given → found by its name (any case); in the app's folder → found
    assert_eq!(resolve("quote al-sayer.PDF", std::slice::from_ref(&a), &docs).unwrap(), a);
    assert_eq!(resolve("Mine.docx", &[], &docs).unwrap(), docs.join("Mine.docx"));
    // a folder or another kind of file is not a file to work on
    std::fs::create_dir_all(docs.join("Box.pdf")).unwrap();
    assert!(resolve("Box.pdf", &[], &docs).is_err());
    std::fs::write(docs.join("notes.txt"), b"x").unwrap();
    assert_eq!(resolve("notes.txt", &[], &docs), Err("not_supported".into()));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&a, docs.join("Link.pdf")).unwrap();
        assert_eq!(resolve("Link.pdf", &[], &docs), Err("no_file".into()), "a link is never followed");
        let t = tool(&docs);
        assert_eq!(t.give(&docs.join("Link.pdf")), Err("no_file".into()));
    }
}

#[test]
fn merge_two_given_pdfs_into_a_new_copy() {
    let d = tmp("merge");
    let docs = d.join("Super App");
    let (a, b) = pdfs(&d);
    let before = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
    let t = tool(&docs);
    // before Ali gives them, the AI can't use them
    let o = t.run(&json!({"op": "merge", "files": ["Quote Al-Sayer.pdf", "Terms.pdf"]}));
    assert!(!o.ok && err(&o).starts_with("not_given"), "{}", o.content);
    t.give(&a).unwrap();
    t.give(&b).unwrap();
    let o = t.run(&json!({"op": "merge", "files": ["Quote Al-Sayer.pdf", "Terms.pdf"]}));
    assert!(o.ok, "{}", o.content);
    let v: Value = serde_json::from_str(&o.content).unwrap();
    assert_eq!(v["made"][0]["name"], "Quote Al-Sayer (merged).pdf");
    assert_eq!(v["made"][0]["pages"], 2);
    assert!(v["made"][0].get("pictures").is_none() && v["made"][0].get("path").is_none(), "the AI reads no pictures or paths");
    assert_eq!(v["original_unchanged"], true);
    assert!(docs.join("Quote Al-Sayer (merged).pdf").is_file());
    assert_eq!((std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap()), before, "the originals are byte for byte the same");
    // a page that doesn't exist → refused, nothing new left
    let o = t.run(&json!({"op": "pages", "files": ["Terms.pdf"], "keep": [1, 2]}));
    assert!(!o.ok && err(&o).starts_with("pages"), "{}", o.content);
    assert_eq!(std::fs::read_dir(&docs).unwrap().count(), 1);
    // an unknown job is refused before anything runs
    assert_eq!(err(&t.run(&json!({"op": "delete", "files": ["Terms.pdf"]}))), "op");
}
