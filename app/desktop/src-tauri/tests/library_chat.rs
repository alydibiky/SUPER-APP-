//! Libraries (LIB-U1–U12) with the REAL library helper (Python, app/sidecar/library/library.py) and a pretend model
//! that replays scripted rounds:
//! - the desk: new library (name rules), add with progress lines, remove (the file stays), watched folder;
//! - the chat: the AI picks the library (or Ali's 📚 pick wins), every 📖 is checked by code before the answer is
//!   shown, a wrong one goes back to the AI (at most 3 times), what is still wrong is reported, never dropped;
//! - "everything each book says" counts the books with nothing; the cited page comes back with its mark.

use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::library_desk::{find_script, Citations, LibUse, LibraryDesk};
use superapp_engine::stream::{Answer, ChatError, Msg, Piece, ToolCall};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_lib_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn desk(d: &Path) -> Option<Arc<LibraryDesk>> {
    let script = find_script(None)?;
    let desk = LibraryDesk::new(superapp_desktop_lib::code_tool::python(), script, d.join("data"), d.join("Documents").join("Libraries"));
    // the helper needs Python with its libraries; say so plainly if this machine has none
    let probe = desk.create("probe", 1).ok()?;
    match desk.books(&probe.id) { Ok(_) => {} Err(e) => { println!("SKIPPED libraries: {e}"); return None } }
    let _ = std::fs::remove_dir_all(d.join("data"));
    Some(Arc::new(desk))
}

const PADS: &str = "The ground under each outrigger pad must be firm and level. Keep at least 1 m between a pad and the edge of any excavation. Use the pads supplied with the crane.";
const POWER: &str = "No overhead power line may be inside the working radius of the crane.";

fn book(d: &Path, name: &str, text: &str) -> PathBuf {
    let p = d.join("books").join(name);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, text).unwrap();
    p
}

fn ans(text: &str, calls: Vec<ToolCall>) -> Answer {
    Answer { text: text.into(), thinking: String::new(), finish: if calls.is_empty() { "stop".into() } else { "tool_calls".into() }, first_ms: Some(3), total_ms: 5, pieces: 1, tool_calls: calls }
}
fn call(args: serde_json::Value) -> ToolCall { ToolCall { id: String::new(), name: "library_search".into(), arguments: args.to_string() } }

fn turn(chat: &ChatDesk, rounds: Vec<Answer>, text: &str) -> (Answer, Vec<ChatEvent>, Vec<serde_json::Value>) {
    let mut i = 0;
    let mut bodies = vec![];
    let mut send = |body: String, on: &mut dyn FnMut(&Piece)| -> Result<Answer, ChatError> {
        bodies.push(serde_json::from_str::<serde_json::Value>(&body).unwrap());
        let a = rounds[i.min(rounds.len() - 1)].clone();
        i += 1;
        on(&Piece::Text(a.text.clone()));
        Ok(a)
    };
    let msgs = vec![Msg { role: "system".into(), content: "sys".into() }, Msg { role: "user".into(), content: text.into() }];
    let mut ev = vec![];
    let a = chat.answer_with_tools(&mut send, "m", &msgs, text, None, &AtomicBool::new(false), &mut |e| ev.push(e)).unwrap();
    (a, ev, bodies)
}

fn cites_of(ev: &[ChatEvent]) -> Citations {
    ev.iter().find_map(|e| match e { ChatEvent::Citations { citations } => Some(citations.clone()), _ => None }).expect("citations event")
}
fn using_of(ev: &[ChatEvent]) -> Option<LibUse> { ev.iter().find_map(|e| match e { ChatEvent::Library { using } => Some(using.clone()), _ => None }) }
fn shown(ev: &[ChatEvent]) -> String { ev.iter().filter_map(|e| match e { ChatEvent::Token { text } => Some(text.clone()), _ => None }).collect() }

/// One library "Crane manuals" with two books (Pads, Power lines).
fn crane(d: &Path, desk: &LibraryDesk) -> String {
    let l = desk.create("Crane manuals", 10).unwrap();
    let mut steps = vec![];
    let r = desk.add(&l.id, &[book(d, "Pads.txt", PADS), book(d, "Power lines.txt", POWER)], &mut |s| steps.push(s.clone())).unwrap();
    assert_eq!(r["added"].as_array().unwrap().len(), 2, "{r}");
    // LIB-U8: one progress line per book before the answer
    assert_eq!(steps, vec![json!({"file": "Pads.txt", "book": 1, "books": 2}), json!({"file": "Power lines.txt", "book": 2, "books": 2})]);
    l.id
}

#[test]
fn the_desk_new_add_remove_watch() {
    let d = tmp("desk");
    let Some(desk) = desk(&d) else { return };
    let id = crane(&d, &desk);
    assert_eq!(desk.create(" crane MANUALS ", 11), Err("taken".into()));
    assert_eq!(desk.create("a/b", 11), Err("bad_char".into()));
    let v = desk.views();
    assert_eq!((v.len(), v[0].name.as_str(), v[0].books, v[0].watch), (1, "Crane manuals", 2, false));
    assert!(v[0].folder.ends_with("Crane manuals"));
    // the same book again is not added twice; a spreadsheet is not a book
    let r = desk.add(&id, &[d.join("books").join("Pads.txt"), book(&d, "list.xlsx", "x")], &mut |_| {}).unwrap();
    assert_eq!((r["added"].as_array().unwrap().len(), r["already"].as_array().unwrap().len()), (0, 1));
    assert_eq!(desk.add(&id, &[book(&d, "only.xlsx", "x")], &mut |_| {}), Err("no_books".into()));
    // a folder brings its book files
    std::fs::create_dir_all(d.join("folder")).unwrap();
    std::fs::write(d.join("folder").join("Mats.md"), "Spread the load with timber mats if the ground is doubtful.").unwrap();
    let r = desk.add(&id, &[d.join("folder")], &mut |_| {}).unwrap();
    assert_eq!(r["added"][0]["title"], "Mats");
    // LIB-U10: Remove takes the book out of the library only: its file stays where it was
    let books = desk.books(&id).unwrap();
    let mats = books["books"].as_array().unwrap().iter().find(|b| b["title"] == "Mats").unwrap()["book"].as_i64().unwrap();
    desk.remove(&id, mats).unwrap();
    assert!(d.join("folder").join("Mats.md").is_file());
    assert_eq!(desk.views()[0].books, 2);
    // LIB-U9: off at first → nothing looked at; on → the folder is made; a book put there is added by itself
    assert_eq!(desk.scan(&id, &mut |_| {}).unwrap()["added"], json!([]));
    let l = desk.set_watch(&id, true).unwrap();
    let folder = desk.folder(&l);
    assert!(folder.is_dir());
    std::fs::write(folder.join("Rules.txt"), "Wear a hard hat on site at all times.").unwrap();
    let r = desk.scan(&id, &mut |_| {}).unwrap();
    assert_eq!(r["added"][0]["title"], "Rules");
    assert_eq!(desk.scan(&id, &mut |_| {}).unwrap()["added"], json!([]), "added once only");
    // …a book taken out of the folder is only listed: it leaves the library after Ali's yes
    std::fs::remove_file(folder.join("Rules.txt")).unwrap();
    let r = desk.scan(&id, &mut |_| {}).unwrap();
    assert_eq!(r["gone"][0]["title"], "Rules");
    assert_eq!(desk.views()[0].books, 3);
    // the list survives a restart (a new desk on the same folders)
    let again = LibraryDesk::new(desk.python.clone(), desk.script.clone(), desk.root.clone(), desk.docs.clone());
    assert!(again.list()[0].watch);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn chat_cites_checked_before_shown() {
    let d = tmp("chat");
    let Some(desk) = desk(&d) else { return };
    let id = crane(&d, &desk);
    let chat = ChatDesk::default().with_library(desk.clone());
    let q = "What must I check before setting the outriggers?";
    let search = call(json!({"question": "outrigger pad ground excavation"}));
    // right the first time: the AI picked the only library; every 📖 checked; nothing streamed before the check
    let good = "The ground under each pad must be firm and level [Pads, p. §1]. Keep at least 1 m from an excavation edge [Pads, p. §1]. No power line inside the radius [Power lines, p. §1].";
    let (a, ev, bodies) = turn(&chat, vec![ans("", vec![search.clone()]), ans(good, vec![])], q);
    assert!(bodies[0]["tools"].as_array().unwrap().iter().any(|t| t["function"]["name"] == "library_search" && t["function"]["description"].as_str().unwrap().contains("\"Crane manuals\" (2 books)")));
    assert_eq!(using_of(&ev), Some(LibUse { id: id.clone(), name: "Crane manuals".into(), how: "auto".into() }));
    let c = cites_of(&ev);
    assert_eq!((c.tries, c.cites.len(), c.cites.iter().all(|x| x.ok)), (0, 3, true), "{c:?}");
    assert_eq!(c.cites[2].title, "Power lines");
    assert_eq!(c.cites[0].mark, "The ground under each pad must be firm and level .");
    assert_eq!(a.text, good);
    assert_eq!(shown(&ev), good);
    // the passages the AI read carry their "cite", never a path
    let tool_msg = bodies[1]["messages"].as_array().unwrap().iter().find(|m| m["role"] == "tool").unwrap()["content"].as_str().unwrap().to_string();
    assert!(tool_msg.contains("[Pads, p. §1]") && !tool_msg.contains(d.to_string_lossy().as_ref()), "{tool_msg}");

    // LIB-U4: a wrong number goes back to the AI; the rewrite is checked; the wrong one is never shown
    let bad = "Keep at least 3 m from an excavation edge [Pads, p. §1].";
    let fixed = "Keep at least 1 m from an excavation edge [Pads, p. §1].";
    let (a, ev, bodies) = turn(&chat, vec![ans("", vec![search.clone()]), ans(bad, vec![]), ans(fixed, vec![])], q);
    assert_eq!(a.text, fixed);
    assert!(!shown(&ev).contains("3 m"), "{ev:?}");
    assert!(ev.iter().any(|e| matches!(e, ChatEvent::Replace { text } if text == fixed)));
    let c = cites_of(&ev);
    assert_eq!((c.tries, c.cites[0].ok), (1, true));
    let told = bodies[2]["messages"].as_array().unwrap().last().unwrap()["content"].as_str().unwrap().to_string();
    assert!(told.contains("[Pads, p. §1] after \"Keep at least 3 m from an excavation edge .\": a number in this sentence is not on that page"), "{told}");
    // the AI gets the passages it had, to fix it from
    assert!(bodies[2]["messages"].as_array().unwrap().iter().any(|m| m["content"].as_str().unwrap_or("").contains("The passages the library gave")));

    // LIB-U5: still wrong after 3 tries → reported (coral on screen), never dropped quietly
    let (a, ev, bodies) = turn(&chat, vec![ans("", vec![search.clone()]), ans(bad, vec![])], q);
    let c = cites_of(&ev);
    assert_eq!((c.tries, c.cites.len(), c.cites[0].ok, c.cites[0].problem.as_str()), (3, 1, false, "number_not_on_page"));
    assert_eq!(bodies.len(), 2 + 3, "the first two rounds, then exactly 3 rewrites");
    assert_eq!(a.text, bad);
    // a book that isn't in the library, and a page that isn't in the book
    let (_, ev, _) = turn(&chat, vec![ans("", vec![search.clone()]), ans("Firm ground [Crane Bible, p. 4]. Level ground [Pads, p. §7].", vec![])], q);
    let c = cites_of(&ev);
    assert_eq!(c.cites.iter().map(|x| x.problem.as_str()).collect::<Vec<_>>(), ["no_book", "no_page"]);

    // a check that can't run is said, never shown as "all right" (the helper gone, as if the laptop lost it)
    // a stand-in helper that answers everything but the check (it stops with no answer, as a crash would)
    let shim = d.join("shim.py");
    std::fs::write(&shim, format!("import sys, runpy\nspec = sys.stdin.read()\nif '\"check\"' in spec: sys.exit(1)\nimport io\nsys.stdin = io.StringIO(spec)\nsys.argv = [{:?}, sys.argv[1]]\nrunpy.run_path({:?}, run_name='__main__')\n", desk.script.to_string_lossy(), desk.script.to_string_lossy())).unwrap();
    let broken = ChatDesk::default().with_library(Arc::new(LibraryDesk::new(desk.python.clone(), shim, desk.root.clone(), desk.docs.clone())));
    let (a, ev, _) = turn(&broken, vec![ans("", vec![search.clone()]), ans(good, vec![])], q);
    let c = cites_of(&ev);
    assert_eq!((c.error.as_str(), c.cites.len(), c.tries), ("no_answer", 0, 0), "{c:?}");
    assert_eq!(a.text, good, "the answer is still shown, with the check's failure said beside it");
    let (_, ev, _) = turn(&chat, vec![ans("", vec![search.clone()]), ans(good, vec![])], q);
    assert_eq!(cites_of(&ev).error, "");
    // no library used → no citations event (an ordinary answer)
    let (_, ev, _) = turn(&chat, vec![ans("Hello!", vec![])], "hi");
    assert!(!ev.iter().any(|e| matches!(e, ChatEvent::Citations { .. } | ChatEvent::Library { .. })));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn which_library_and_everything() {
    let d = tmp("which");
    let Some(desk) = desk(&d) else { return };
    let crane_id = crane(&d, &desk);
    let hist = desk.create("History", 20).unwrap();
    desk.add(&hist.id, &[book(&d, "Egypt.txt", "Cairo was founded in 969. The Nile floods every summer.")], &mut |_| {}).unwrap();
    let chat = ChatDesk::default().with_library(desk.clone());
    // two libraries and none named: the AI is told their names and tries again
    let (_, ev, bodies) = turn(&chat, vec![ans("", vec![call(json!({"question": "Nile"}))]), ans("", vec![call(json!({"question": "Nile", "library": "history"}))]), ans("The Nile floods every summer [Egypt, p. §1].", vec![])], "When does the Nile flood?");
    let told = bodies[1]["messages"].as_array().unwrap().iter().find(|m| m["role"] == "tool").unwrap()["content"].as_str().unwrap().to_string();
    assert!(told.contains("name one of \\\"Crane manuals\\\", \\\"History\\\""), "{told}");
    assert_eq!(using_of(&ev).unwrap().name, "History");
    assert!(cites_of(&ev).cites[0].ok);
    // Ali's 📚 pick wins over the name the AI wrote, and only his library is offered
    chat.choose_library(Some(crane_id.clone()));
    let (_, ev, bodies) = turn(&chat, vec![ans("", vec![call(json!({"question": "outrigger pad", "library": "History"}))]), ans("Use the pads supplied with the crane [Pads, p. §1].", vec![])], "pads?");
    let desc = bodies[0]["tools"].as_array().unwrap().iter().find(|t| t["function"]["name"] == "library_search").unwrap()["function"]["description"].as_str().unwrap().to_string();
    assert!(desc.contains("Crane manuals") && !desc.contains("History"));
    assert!(bodies[0]["messages"][0]["content"].as_str().unwrap().contains("Ali chose his library \"Crane manuals\""));
    assert_eq!(using_of(&ev), Some(LibUse { id: crane_id.clone(), name: "Crane manuals".into(), how: "chosen".into() }));
    // LIB-U6: everything each book says: books with nothing are counted
    let (_, ev, bodies) = turn(&chat, vec![ans("", vec![call(json!({"question": "outrigger pad excavation", "everything": true}))]), ans("**Pads**\nKeep at least 1 m from an excavation edge [Pads, p. §1].\nTogether: firm ground and 1 m from excavations. 1 other book had nothing.", vec![])], "Everything each book says about outriggers");
    let c = cites_of(&ev);
    assert_eq!((c.books, c.nothing), (2, 1), "{c:?}");
    let tool_msg = bodies[1]["messages"].as_array().unwrap().iter().find(|m| m["role"] == "tool").unwrap()["content"].as_str().unwrap().to_string();
    assert!(tool_msg.contains("\"books_with_nothing\":1") && tool_msg.contains("\"book\":\"Pads\""), "{tool_msg}");
    // a new chat: the AI picks again
    chat.clear();
    assert_eq!(chat.library_choice(), None);
    let _ = std::fs::remove_dir_all(&d);
}

/// The smallest real PDF: one page, one line of text (Helvetica).
fn tiny_pdf(text: &str) -> Vec<u8> {
    let stream = format!("BT /F1 18 Tf 72 700 Td ({text}) Tj ET");
    let objs = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string(),
        format!("<< /Length {} >>\nstream\n{stream}\nendstream", stream.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
    ];
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut at = vec![];
    for (i, o) in objs.iter().enumerate() {
        at.push(out.len());
        out.extend(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for a in at { out.extend(format!("{a:010} 00000 n \n").as_bytes()); }
    out.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
    out
}

#[test]
fn the_cited_page() {
    let d = tmp("page");
    let Some(desk) = desk(&d) else { return };
    let id = crane(&d, &desk);
    let pdf = d.join("books").join("Manual.pdf");
    std::fs::write(&pdf, tiny_pdf("Keep at least 1 m from any excavation edge.")).unwrap();
    let r = desk.add(&id, std::slice::from_ref(&pdf), &mut |_| {}).unwrap();
    let bid = r["added"][0]["book"].as_i64().unwrap();
    // LIB-U3: a PDF page: its picture, the sentence marked in gold
    let p = desk.page(&id, bid, "1", "Keep at least 1 m from any excavation edge.").unwrap();
    assert!(p.picture.starts_with("data:image/png;base64,") && p.picture.len() > 1000);
    assert_eq!((p.title.as_str(), p.pages, p.found, p.exact, p.unsure, p.marks.len()), ("Manual", 1, true, true, false, 1));
    let m = p.marks[0];
    assert!(m[0] > 0.0 && m[2] <= p.width as f64 && m[1] > 0.0 && m[3] < p.height as f64 / 3.0, "{m:?} (the line is near the top)");
    // words not on the page: shown with no mark rather than a wrong place
    let p = desk.page(&id, bid, "1", "timber mats on soft ground").unwrap();
    assert!(!p.found && p.marks.is_empty());
    // a text book: the section's words, the sentence marked
    let books = desk.books(&id).unwrap();
    let pads = books["books"].as_array().unwrap().iter().find(|b| b["title"] == "Pads").unwrap()["book"].as_i64().unwrap();
    let p = desk.page(&id, pads, "§1", "Use the pads supplied with the crane.").unwrap();
    assert_eq!((p.picture.as_str(), &p.text[p.span[0]..p.span[1]]), ("", "Use the pads supplied with the crane."));
    // a changed book file is refused, never shown from a different file
    std::fs::write(&pdf, tiny_pdf("Something else entirely.")).unwrap();
    assert_eq!(desk.page(&id, bid, "1", "Keep"), Err("book_changed".into()));
    let _ = std::fs::remove_dir_all(&d);
}
