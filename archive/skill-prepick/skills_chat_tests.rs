//! Skills in the chat (K-U2, K-AI), with a pretend engine on 127.0.0.1 that answers like llama-server.
//! Checks the loading order Claude uses: the pick request holds only names and descriptions; the
//! instructions are read only after a real, switched-on skill is picked; extra files only if asked for;
//! a made-up or switched-off name loads nothing; scripts are announced, never run.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::models::ModelsDesk;
use superapp_desktop_lib::skills_store::SkillStore;
use superapp_engine::download::{Fetch, Opened};

struct NoWeb;
impl Fetch for NoWeb {
    fn open(&self, _: &str, _: u64) -> Result<Opened, String> { Err("no web".into()) }
}

/// A pretend engine: answers the pick request with `pick` and the files request with `files`; keeps every request body.
fn engine(pick: &'static str, files: &'static str) -> (u16, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(vec![]));
    let s2 = seen.clone();
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let mut r = BufReader::new(c.try_clone().unwrap());
            let mut len = 0;
            loop {
                let mut line = String::new();
                if r.read_line(&mut line).unwrap_or(0) == 0 { break; }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") { len = v.trim().parse().unwrap(); }
                if line == "\r\n" { break; }
            }
            let mut body = vec![0; len];
            r.read_exact(&mut body).unwrap();
            let body = String::from_utf8(body).unwrap();
            let reply = if body.contains("Which of its extra files") { files } else { pick };
            s2.lock().unwrap().push(body);
            let chunk = serde_json::json!({"choices":[{"delta":{"content": reply},"finish_reason":"stop"}]});
            let sse = format!("data: {chunk}\n\ndata: [DONE]\n\n");
            let mut c = c;
            let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{sse}", sse.len());
        }
    });
    (port, seen)
}

fn setup(name: &str) -> (ChatDesk, ModelsDesk, std::path::PathBuf) {
    let root = std::env::temp_dir().join(format!("sa_skchat_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let store = SkillStore::new(root.join("skills"));
    store.import_md("---\nname: crane-quotation\ndescription: Write a crane rental quotation. عرض سعر ونش.\n---\nSECRET-BODY: use reference/rates.md for the day rate.\n", false).unwrap();
    std::fs::create_dir_all(root.join("skills/crane-quotation/reference")).unwrap();
    std::fs::write(root.join("skills/crane-quotation/reference/rates.md"), "RATES-FILE").unwrap();
    std::fs::write(root.join("skills/crane-quotation/reference/old.md"), "OLD-FILE").unwrap();
    store.import_md("---\nname: fleet-costs\ndescription: Fleet fuel and repair costs.\n---\nFLEET-BODY\n", false).unwrap();
    std::fs::create_dir_all(root.join("skills/fleet-costs/scripts")).unwrap();
    std::fs::write(root.join("skills/fleet-costs/scripts/sum.py"), "print(1)").unwrap();
    let desk = ModelsDesk::new(vec![], root.join("dl"), root.join("models"), Arc::new(NoWeb));
    (ChatDesk::default().with_skills(SkillStore::new(root.join("skills"))), desk, root)
}

fn run(chat: &ChatDesk, desk: &ModelsDesk, port: u16, text: &str) -> (Option<String>, Vec<ChatEvent>) {
    let mut ev = vec![];
    let note = chat.skill_step(port, "m", &AtomicBool::new(false), desk, text, &mut |e| ev.push(e));
    (note, ev)
}

#[test]
fn picked_skill_is_read_with_the_file_it_asks_for() {
    let (chat, desk, _) = setup("pick");
    let (port, seen) = engine("{\"skill\": \"crane-quotation\"}", "{\"files\": [\"reference/rates.md\"]}");
    let (note, ev) = run(&chat, &desk, port, "عايز عرض سعر ونش ٥٠ طن ٣ أيام");
    let note = note.unwrap();
    assert!(note.contains("SECRET-BODY") && note.contains("RATES-FILE") && !note.contains("OLD-FILE"));
    let seen = seen.lock().unwrap();
    // level 1: names and descriptions only, never the instructions
    assert!(seen[0].contains("crane-quotation: Write a crane rental quotation") && seen[0].contains("skill-creator") && !seen[0].contains("SECRET-BODY"));
    // level 3 asked with the file list
    assert!(seen[1].contains("reference/rates.md") && seen.len() == 2);
    let steps: Vec<(String, String)> = ev.iter().filter_map(|e| match e { ChatEvent::Skill { step, detail, .. } => Some((step.clone(), detail.clone())), _ => None }).collect();
    assert_eq!(steps, vec![("read".into(), "".into()), ("file".into(), "reference/rates.md".into())]);
}

#[test]
fn made_up_or_switched_off_names_load_nothing() {
    let (chat, desk, _) = setup("fake");
    for reply in ["{\"skill\": \"crane-quote\"}", "{\"skill\": \"none\"}", "I am not sure", "{\"skill\": \"../state\"}"] {
        let (port, seen) = engine(reply, "{}");
        let (note, ev) = run(&chat, &desk, port, "quote for a crane");
        assert!(note.is_none() && ev.is_empty(), "{reply}");
        assert_eq!(seen.lock().unwrap().len(), 1);
    }
    chat.skills.as_ref().unwrap().set_on("crane-quotation", false).unwrap();
    let (port, seen) = engine("{\"skill\": \"crane-quotation\"}", "{}");
    let (note, _) = run(&chat, &desk, port, "quote for a crane");
    assert!(note.is_none());
    assert!(!seen.lock().unwrap()[0].contains("crane-quotation"), "a switched-off skill is not even offered");
}

#[test]
fn scripts_are_announced_not_run() {
    let (chat, desk, _) = setup("scripts");
    let (port, seen) = engine("{\"skill\": \"fleet-costs\"}", "{}");
    let (note, ev) = run(&chat, &desk, port, "fleet fuel costs this month");
    assert!(note.unwrap().contains("FLEET-BODY"));
    // sum.py is not a text file the model can read, and nothing runs it
    assert_eq!(seen.lock().unwrap().len(), 1);
    assert!(ev.iter().any(|e| matches!(e, ChatEvent::Skill { step, .. } if step == "scripts_wait")));
}

#[test]
fn no_skills_switched_on_means_no_extra_request() {
    let (chat, desk, _) = setup("none");
    let s = chat.skills.as_ref().unwrap();
    for n in ["crane-quotation", "fleet-costs", "skill-creator"] { s.set_on(n, false).unwrap(); }
    let (port, seen) = engine("{\"skill\": \"crane-quotation\"}", "{}");
    assert!(run(&chat, &desk, port, "anything").0.is_none());
    assert!(seen.lock().unwrap().is_empty());
}
