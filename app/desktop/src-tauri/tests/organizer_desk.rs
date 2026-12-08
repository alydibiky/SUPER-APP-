//! The Organizer's chat actions in the store: rename and move into a project. Safe writes, the open chat
//! kept in step, unknown projects and empty names refused; clean_title on 10,000 random HARD names.
use superapp_desktop_lib::chat::ChatDesk;
use superapp_desktop_lib::chats::{clean_title, ChatStore, SavedChat, PROJECTS, TITLE_CHARS};

fn desk(name: &str) -> (ChatDesk, ChatStore, std::path::PathBuf) {
    let d = std::env::temp_dir().join(format!("org-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let store = ChatStore::new(d.clone());
    (ChatDesk::with_store(ChatStore::new(d.clone())), store, d)
}

fn saved(store: &ChatStore, title: &str) -> String {
    let id = store.new_id();
    store.save(&SavedChat { id: id.clone(), title: title.into(), created_ms: 1, updated_ms: 1, turns: vec![], project: String::new() }).unwrap();
    id
}

#[test]
fn rename_and_move() {
    let (desk, store, d) = desk("rm");
    let a = saved(&store, "عرض سعر الصاير");
    let b = saved(&store, "Crane 500 t plan");
    assert_eq!(desk.rename(&a, "  Al-Sayer\n quote  ").unwrap(), "Al-Sayer quote");
    desk.move_to(&a, "adrighem").unwrap();
    let rows = store.list();
    let ra = rows.iter().find(|r| r.id == a).unwrap();
    assert_eq!((ra.title.as_str(), ra.project.as_str()), ("Al-Sayer quote", "adrighem"));
    // refused: unknown project, empty name, a chat that isn't there; nothing changed
    assert!(desk.move_to(&b, "Adrighem").is_err());
    assert!(desk.move_to(&b, "../x").is_err());
    assert!(desk.rename(&b, " \n\t ").is_err());
    assert!(desk.rename("nope", "x").is_err());
    let rb = store.list().into_iter().find(|r| r.id == b).unwrap();
    assert_eq!((rb.title.as_str(), rb.project.as_str()), ("Crane 500 t plan", ""));
    // out of the project again
    desk.move_to(&a, "").unwrap();
    assert_eq!(store.list().into_iter().find(|r| r.id == a).unwrap().project, "");
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn the_open_chat_keeps_its_new_name() {
    let (desk, store, d) = desk("open");
    let a = saved(&store, "old name");
    desk.open(&a).unwrap();
    desk.rename(&a, "new name").unwrap();
    desk.move_to(&a, "study").unwrap();
    // the open chat in memory changed too: opening it again (as a later save would write it) shows both
    let c = desk.open(&a).unwrap();
    assert_eq!((c.title.as_str(), c.project.as_str()), ("new name", "study"));
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn clean_title_10k_hard() {
    let mut x: u64 = 0x5eed_2026_1207;
    let mut next = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
    let parts = ["عرض", "سعر", "Crane", "٥٠٠", "t", "\n", "\t", "  ", "\u{200f}", "🙂", "", "Al-Sayer", "\r\n", "\u{0007}"];
    let mut shapes = std::collections::HashSet::new();
    for i in 0..10_000 {
        let n = (next() % 40) as usize;
        let picks: Vec<usize> = (0..n).map(|_| (next() % parts.len() as u64) as usize).collect();
        let glue = next() % 2 == 0;
        let raw: String = picks.iter().map(|&k| parts[k]).collect::<Vec<_>>().join(if glue { " " } else { "" });
        // shape: which parts, in which order of first use, glued or not
        let mut order: Vec<usize> = vec![];
        for &k in &picks { if !order.contains(&k) { order.push(k); } }
        shapes.insert((order, glue, n.min(12)));
        // a second calculation: words split by any white space, joined by one space, control marks gone, cut at 60
        // (a word of only direction marks or control characters shows nothing, so it is not kept)
        let shows = |w: &str| w.chars().any(|c| !c.is_control() && c != '\u{200f}');
        let words: Vec<String> = raw.split_whitespace().map(|w| w.chars().filter(|c| !c.is_control()).collect::<String>()).filter(|w| shows(w)).collect();
        let mut want: String = words.join(" ").chars().take(TITLE_CHARS).collect();
        want = want.trim().to_string();
        let got = clean_title(&raw);
        assert_eq!(got, (!want.is_empty()).then_some(want.clone()), "case {i}: {raw:?}");
        if let Some(t) = got { assert!(t.chars().count() <= TITLE_CHARS && !t.contains('\n') && !t.contains("  ")); }
    }
    assert!(PROJECTS.len() == 5);
    println!("clean_title 10k: 0 wrong, {} shapes ({:.1} %)", shapes.len(), shapes.len() as f64 / 100.0);
    assert!(shapes.len() >= 6_000);
}
