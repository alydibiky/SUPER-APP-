//! Chat exports (TR-U8–U10): an export opened through chat_export.py (folder and zip), the Voice Notes folder
//! matched by time (W2), Right/Wrong kept when matched again, Remove keeps Ali's files, and a 10,000-case
//! generator for the readable record (every message once, in order, each voice note with exactly its own text
//! and tag).
use serde_json::json;
use std::collections::BTreeMap;
use superapp_desktop_lib::chat_exports::{self, Export, ExportDesk, Voice};
use superapp_desktop_lib::transcriber_desk::{stamp, Item, Line};
use superapp_engine::rng::Rng;

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("chx-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn desk(d: &std::path::Path) -> ExportDesk {
    let script = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../sidecar/transcribe/chat_export.py");
    ExportDesk::new(superapp_desktop_lib::code_tool::python_for_tests(), script, d.join("chat_exports"))
}

const CHAT: &str = "07/12/2026, 09:05 - Hany: PTT-20261207-WA0001.opus (file attached)\n\
07/12/2026, 09:06 - Ali: تمام يا هاني\n\
07/12/2026, 09:07 - Hany: audio omitted\n\
07/12/2026, 09:30 - Hany: <Media omitted>\n\
08/12/2026, 10:00 - Ali: The crane is at the site\n";

fn touch(p: &std::path::Path, when: &str) {
    std::fs::write(p, b"OggS not really").unwrap();
    assert!(std::process::Command::new("touch").arg("-d").arg(when).arg(p).status().unwrap().success());
}

#[test]
fn opens_a_folder_export_matches_voice_notes_and_keeps_alis_files() {
    let d = tmp("folder");
    let ex = d.join("WhatsApp Chat with Hany");
    std::fs::create_dir_all(&ex).unwrap();
    std::fs::write(ex.join("WhatsApp Chat with Hany.txt"), CHAT).unwrap();
    std::fs::write(ex.join("PTT-20261207-WA0001.opus"), b"OggS").unwrap();
    let x = desk(&d);
    let e = x.open(&ex, 1_000).expect("opens");
    assert_eq!(e.kind, "whatsapp");
    assert_eq!(e.name, "Hany");
    assert_eq!(e.messages.len(), 5);
    let c = e.counts();
    assert_eq!((c.exact, c.close, c.unsure, c.none), (1, 0, 0, 2), "{:?}", e.voices);
    assert!(!x.media(&e.id).exists(), "a folder is read where it is, nothing copied");
    assert_eq!(e.to_send().len(), 1);

    // W2: the phone's Voice Notes folder: 09:07 ("audio omitted") has its file 3 s later → close; 09:30 says only
    // "<Media omitted>" (could be a photo) → at best "not sure", even 5 s apart
    let vn = d.join("Voice Notes");
    std::fs::create_dir_all(&vn).unwrap();
    touch(&vn.join("PTT-20261207-WA0002.opus"), "2026-12-07 09:07:03");
    touch(&vn.join("PTT-20261207-WA0003.opus"), "2026-12-07 09:30:05");
    let e = x.with_folder(&e.id, &vn).expect("matched");
    let by: BTreeMap<u64, &Voice> = e.voices.iter().map(|v| (v.n, v)).collect();
    assert_eq!(by[&0].how, "exact");
    assert_eq!(by[&2].how, "close");
    assert_eq!(by[&2].apart, 3);
    assert_eq!(by[&3].how, "unsure");
    assert_eq!(by[&3].apart, 5);

    // Right/Wrong; a voice note with no file can't be checked; a bad word is refused
    let e = x.check(&e.id, 2, "wrong").unwrap();
    assert_eq!(e.counts().wrong, 1);
    assert_eq!(e.to_send().len(), 2, "a Wrong match is not sent");
    assert!(x.check(&e.id, 4, "right").is_err(), "a message that is no voice note");
    assert!(x.check(&e.id, 2, "maybe").is_err());
    // matched again: the check stays for the same file
    let e = x.with_folder(&e.id, &vn).unwrap();
    assert_eq!(e.voices.iter().find(|v| v.n == 2).unwrap().check, "wrong");
    let e = x.check(&e.id, 2, "").unwrap();
    let e = x.set_items(&e.id, &[(0, "t1".into()), (2, "t2".into()), (3, "t3".into())]).unwrap();
    assert_eq!(e.counts().sent, 3);
    assert!(e.to_send().is_empty());

    assert_eq!(x.list().len(), 1);
    assert!(x.get("../x").is_none() && x.get("a.b").is_none() && x.get("").is_none());
    x.remove(&e.id).unwrap();
    assert!(x.list().is_empty());
    assert!(ex.join("WhatsApp Chat with Hany.txt").is_file() && ex.join("PTT-20261207-WA0001.opus").is_file(), "Ali's export untouched");
    assert!(vn.join("PTT-20261207-WA0002.opus").is_file() && vn.join("PTT-20261207-WA0003.opus").is_file(), "Ali's voice notes untouched");
}

#[test]
fn opens_a_zip_into_the_apps_own_folder_and_says_plainly_what_is_wrong() {
    let d = tmp("zip");
    let z = d.join("WhatsApp Chat with Site team.zip");
    let py = format!(
        "import zipfile,sys\nwith zipfile.ZipFile(sys.argv[1],'w') as z:\n z.writestr('WhatsApp Chat with Site team.txt', {CHAT:?})\n z.writestr('PTT-20261207-WA0001.opus', b'OggS')\n"
    );
    assert!(std::process::Command::new(superapp_desktop_lib::code_tool::python_for_tests()).arg("-c").arg(py).arg(&z).status().unwrap().success());
    let x = desk(&d);
    let e = x.open(&z, 2_000).expect("opens");
    assert_eq!(e.name, "Site team");
    assert_eq!(e.counts().exact, 1);
    let v = e.voices.iter().find(|v| v.how == "exact").unwrap();
    assert!(std::path::Path::new(v.path.as_ref().unwrap()).starts_with(x.media(&e.id)), "unpacked inside the app's folder");
    // W2 later reads the unpacked copy, even if the zip moved
    std::fs::rename(&z, d.join("moved.zip")).unwrap();
    let vn = d.join("vn");
    std::fs::create_dir_all(&vn).unwrap();
    assert!(x.with_folder(&e.id, &vn).is_ok());
    x.remove(&e.id).unwrap();
    assert!(!x.root.join(&e.id).exists());
    assert!(d.join("moved.zip").is_file());

    // not an export: an error code, and nothing kept
    let bad = d.join("notes.txt");
    std::fs::write(&bad, "hello\nthis is not a chat\n").unwrap();
    assert!(x.open(&bad, 3_000).is_err());
    let broken = d.join("broken.zip");
    std::fs::write(&broken, b"PK not a zip").unwrap();
    assert_eq!(x.open(&broken, 4_000).unwrap_err(), "broken_zip");
    assert!(x.list().is_empty());
    assert_eq!(std::fs::read_dir(&x.root).unwrap().count(), 0, "nothing left behind");
}

// ---------- the record: 10,000 generated chats ----------

const WORDS: &[&str] = &["الونش", "وصل", "الموقع", "crane", "at", "site", "  spaces  ", "٣٠ طن", "\u{200f}mark", "😀", "Hany", "يا", "باشا", "500t", "boom", "تمام"];
const PEOPLE: &[&str] = &["Hany", "Ali", "محمد", "Site team ", "\u{200e}+20 100 000 0000"];

fn words(r: &mut Rng, lo: u64, hi: u64) -> String {
    (0..r.range(lo, hi)).map(|_| WORDS[r.range(0, WORDS.len() as u64 - 1) as usize]).collect::<Vec<_>>().join(" ")
}

#[test]
fn record_10000() {
    let mut r = Rng::new(std::env::var("CHX_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(5150));
    let n = std::env::var("CHX_N").ok().and_then(|v| v.parse().ok()).unwrap_or(10_000u64);
    let mut shapes = std::collections::HashSet::new();
    for case in 0..n {
        let kind = if r.chance(30) { "telegram" } else { "whatsapp" };
        let count = r.range(0, 40) as usize;
        let mut msgs = vec![];
        let mut voices = vec![];
        let mut items = BTreeMap::new();
        for k in 0..count {
            let who = if r.chance(5) { None } else { Some(PEOPLE[r.range(0, PEOPLE.len() as u64 - 1) as usize]) };
            let t = format!("2026-{:02}-{:02}T{:02}:{:02}:{:02}", r.range(1, 12), r.range(1, 28), r.range(0, 23), r.range(0, 59), r.range(0, 59));
            let voice = who.is_some() && r.chance(35);
            let text = if !voice { words(&mut r, 0, 12) } else if kind == "telegram" {
                if r.chance(30) { words(&mut r, 1, 4) } else { String::new() }
            } else {
                let first = if r.chance(50) { "PTT-20260101-WA0001.opus (file attached)".to_string() } else { "<Media omitted>".to_string() };
                if r.chance(20) { format!("{first}\n{}", words(&mut r, 1, 4)) } else { first }
            };
            msgs.push(json!({ "n": k, "time": t, "sender": who, "text": text, "system": who.is_none() }));
            if voice {
                let how = ["exact", "close", "unsure", "none"][r.range(0, 3) as usize];
                let path = (how != "none").then(|| format!("C:/v/{k}.opus"));
                let check = if path.is_some() { ["", "", "right", "wrong"][r.range(0, 3) as usize] } else { "" };
                let item = if path.is_some() && r.chance(70) { format!("t{k}") } else { String::new() };
                if !item.is_empty() && r.chance(90) {
                    let state = ["done", "done", "done", "waiting", "reading", "failed"][r.range(0, 5) as usize];
                    let lines: Vec<Line> = (0..r.range(0, 5)).map(|i| Line { start: i as f64, end: i as f64 + 1.0, text: words(&mut r, 1, 6), sure: r.chance(80), ..Default::default() }).collect();
                    items.insert(item.clone(), Item { id: item.clone(), state: state.into(), seconds: r.range(1, 400) as f64, lines, ..Default::default() });
                }
                voices.push(Voice { n: k as u64, path, how: how.into(), apart: r.range(0, 7200) as i64, check: check.into(), item });
            }
        }
        let e = Export { id: format!("c{case}"), name: "Chat".into(), kind: kind.into(), messages: msgs.clone(), voices: voices.clone(), ..Default::default() };
        let rows = chat_exports::rows(&e, &items);
        assert_eq!(rows.len(), msgs.len(), "every message once");
        let by: BTreeMap<u64, &Voice> = voices.iter().map(|v| (v.n, v)).collect();
        for (m, row) in msgs.iter().zip(&rows) {
            let n = m["n"].as_u64().unwrap();
            assert_eq!(row.who, m["sender"].as_str().unwrap_or(""));
            assert_eq!(row.time, m["time"].as_str().unwrap().replacen('T', " ", 1)[..16]);
            let Some(v) = by.get(&n) else {
                assert_eq!(row.text, m["text"].as_str().unwrap(), "a message's words exactly as written");
                continue;
            };
            let it = items.get(&v.item);
            // the expected text, built here independently of the code under test
            let usable = v.path.is_some() && v.how != "none" && v.check != "wrong";
            let want_voice = if !usable {
                "🎤 Voice note — no file found for it".to_string()
            } else {
                let tag = if v.check == "right" || v.how == "exact" { String::new() } else if v.how == "close" { format!(" (matched by time, {} s apart)", v.apart) } else { " (not sure it is this voice note)".into() };
                match it {
                    Some(i) if i.state == "done" && !i.lines.is_empty() => {
                        let body: Vec<String> = i.lines.iter().map(|l| if l.sure { l.text.clone() } else { format!("{} [not sure]", l.text) }).collect();
                        format!("🎤 Voice note {}{tag}: {}", stamp(i.seconds, false), body.join(" "))
                    }
                    Some(i) if i.state == "done" => format!("🎤 Voice note {}{tag}: (no speech)", stamp(i.seconds, false)),
                    Some(i) if i.state == "failed" => format!("🎤 Voice note{tag}: could not be written out"),
                    Some(_) => format!("🎤 Voice note{tag}: still being written out"),
                    None => format!("🎤 Voice note{tag}: not written out yet"),
                }
            };
            let text = m["text"].as_str().unwrap();
            let cap = if kind == "telegram" { text.trim().to_string() } else { text.lines().skip(1).collect::<Vec<_>>().join("\n").trim().to_string() };
            let want = if cap.is_empty() { want_voice } else { format!("{cap}\n{want_voice}") };
            assert_eq!(row.text, want, "case {case} message {n}");
            assert!(!row.text.contains("PTT-") && !row.text.contains("<Media omitted>"), "the file's own line is not shown");
        }
        // counts add up
        let c = e.counts();
        assert_eq!(c.exact + c.close + c.unsure + c.none, voices.len());
        assert_eq!(c.wrong, voices.iter().filter(|v| v.check == "wrong").count());
        assert_eq!(e.to_send().len(), voices.iter().filter(|v| v.path.is_some() && v.how != "none" && v.check != "wrong" && v.item.is_empty()).count());
        // Word/PDF: To do / Decisions go in only when written from this same text
        let src = chat_exports::tab_source(&e, &items);
        let fresh = r.chance(50);
        let mut e2 = e.clone();
        e2.tabs.insert("todo".into(), superapp_desktop_lib::tabs::Tab { text: "- call the crane owner [2026-12-07 10:03]\n- none".into(), unchecked: 0, source_hash: if fresh { superapp_desktop_lib::tabs::source_hash(&src) } else { "old".into() } });
        let spec = chat_exports::file_spec(&e2, &items, "docx");
        let blocks = spec["blocks"].as_array().unwrap();
        assert_eq!(blocks[2]["table"]["rows"].as_array().unwrap().len(), msgs.len() + 1, "case {case}: one row per message");
        if fresh && !src.is_empty() {
            assert_eq!(blocks.len(), 5, "case {case}");
            assert_eq!(blocks[3]["h2"], "To do");
            assert_eq!(blocks[4]["bullets"], json!(["call the crane owner [2026-12-07 10:03]"]));
        } else if !fresh {
            assert_eq!(blocks.len(), 3, "case {case}: a stale To do must be left out");
        }
        // the saved text has one line start per message
        let txt = chat_exports::text(&e, &items);
        assert_eq!(txt.lines().filter(|l| l.starts_with("[2026-")).count(), msgs.len());
        // matched again: checks stay only where the file is the same
        let again: Vec<Voice> = voices.iter().map(|v| Voice { check: String::new(), item: String::new(), path: if r.chance(20) { Some("C:/other.opus".into()) } else { v.path.clone() }, ..v.clone() }).collect();
        for (k, (old, new)) in voices.iter().zip(chat_exports::keep_checks(&voices, again.clone())).enumerate() {
            if old.path == again[k].path && old.path.is_some() { assert_eq!((&new.check, &new.item), (&old.check, &old.item)); } else { assert!(new.check.is_empty() && new.item.is_empty()); }
        }
        shapes.insert((kind, count.min(3), voices.len().min(4), c.wrong > 0, c.sent > 0, items.values().any(|i| i.state == "failed"), msgs.iter().any(|m| m["system"].as_bool().unwrap())));
    }
    println!("records: {n}, shapes {}", shapes.len());
    assert!(shapes.len() >= 60, "only {} shapes", shapes.len());
}
