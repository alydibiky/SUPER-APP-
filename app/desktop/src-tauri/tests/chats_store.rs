//! Saved chats.
//! - 10,000 random chats (Arabic, English, Franco, emoji, invisible marks, line breaks, quotes,
//!   backslashes) are saved and read back EXACTLY as written; held-out seeds and the 2,500 sample too.
//! - 10,000 searches, each written in a different spelling (أ/ا, ة/ه, ى/ي, diacritics, Eastern
//!   digits, capitals), find the chat that holds the word, and every chat found really holds it.
//! - Safety: odd ids refused, a broken file skipped and left untouched, delete = move to trash.
//! - The chat desk saves finished turns, and opening a chat gives its history back to the model.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::chats::{
    title_of, valid_id, ChatStore, SavedChat, SavedTurn, StoreError,
};
use superapp_desktop_lib::host::EngineHost;
use superapp_desktop_lib::models::ModelsDesk;
use superapp_engine::download::{Fetch, Opened};
use superapp_engine::jobs::clean;

struct R(u64);
impl R {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len())]
    }
}

fn tmp(name: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "sa_chats_{}_{}_{}",
        name,
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&d);
    d
}

const WORDS: &[&str] = &[
    "ونش",
    "الونش",
    "فاتورة",
    "حسن",
    "علام",
    "مشروع",
    "العاصمة",
    "الإدارية",
    "عايز",
    "إزاي",
    "أسعار",
    "سلندر",
    "هيدروليك",
    "مكتب",
    "الكنبة",
    "crane",
    "invoice",
    "Liebherr",
    "Grove",
    "quote",
    "tonnes",
    "radius",
    "boom",
    "Turkish",
    "lesson",
    "far2",
    "3ayez",
    "ezay",
    "١٥٠٠٠",
    "50",
    "2026-12-03",
    "٣/١٢/٢٠٢٦",
    "LTM1200",
    "Qwen3.8",
    "😀",
    "🙏",
    "\"quoted\"",
    "C:\\Users\\Ali",
    "a\tb",
    "مُشْكِلَة",
    "ـــطويل",
];

fn text(r: &mut R, n: usize) -> String {
    let mut s = String::new();
    for i in 0..n {
        if i > 0 {
            s.push_str(r.pick(&[" ", " ", " ", "  ", "\n", "\n\n", "، ", ", "]));
        }
        if r.below(25) == 0 {
            s.push(
                r.pick(&["\u{200F}", "\u{200E}", "\u{202B}", "\u{FEFF}"])
                    .chars()
                    .next()
                    .unwrap(),
            );
        }
        s.push_str(r.pick(WORDS));
    }
    s
}

fn chat(r: &mut R, id: String) -> SavedChat {
    let n = 1 + r.below(6);
    let turns: Vec<SavedTurn> = (0..n)
        .map(|_| {
            let (nu, na) = (1 + r.below(20), r.below(40));
            SavedTurn {
                date: None,
                user: text(r, nu),
                answer: text(r, na),
                thinking: if r.below(3) == 0 {
                    text(r, 5)
                } else {
                    String::new()
                },
                job: r
                    .pick(&["General", "EgyptianArabic", "Coding", "Tool"])
                    .into(),
                model: r.pick(&["brain", "jais", "calculator", "calendar"]).into(),
                why: r
                    .pick(&["best", "manual", "tool_exact", "tool_date"])
                    .into(),
                finish: r.pick(&["stop", "length", "stopped_by_you"]).into(),
                first_ms: if r.below(4) == 0 {
                    None
                } else {
                    Some(r.below(5000) as u64)
                },
                total_ms: r.below(90_000) as u64,
                load_ms: r.below(30_000) as u64,
                ask: if r.below(8) == 0 {
                    Some(("ambiguous_ton".into(), text(r, 3)))
                } else {
                    None
                },
                // web sources (titles in any language, odd links), or a failed search
                web: match r.below(4) {
                    0 => Some(superapp_desktop_lib::chats::SavedWeb {
                        query: text(r, 4),
                        at: "2026-12-04 10:42".into(),
                        sources: (0..r.below(8))
                            .map(|i| superapp_desktop_lib::web_turn::Source {
                                title: text(r, 3),
                                url: format!("https://s{i}.example/{}?a=1&b=\"2\"", r.below(99)),
                                opened: r.below(2) == 0,
                                kind: r.pick(&["", "maker", "forum"]).into(),
                                date: if r.below(2) == 0 {
                                    Some("2024-03-05".into())
                                } else {
                                    None
                                },
                                level: r.pick(&["", "high", "low"]).into(),
                                old: r.below(3) == 0,
                                why: if r.below(2) == 0 {
                                    vec!["kind:maker".into(), "old".into()]
                                } else {
                                    vec![]
                                },
                            })
                            .collect(),
                        failed: None,
                        understood: text(r, 3),
                        depth: r.pick(&["", "speed", "deep"]).into(),
                        steps: (0..r.below(6))
                            .map(|_| {
                                (
                                    r.pick(&[
                                        "search", "read", "known", "round", "blocked", "cleaned",
                                        "engines",
                                    ])
                                    .to_string(),
                                    text(r, 2),
                                )
                            })
                            .collect(),
                        checked: (0..r.below(5))
                            .map(|_| superapp_desktop_lib::chats::CheckedNum {
                                shown: r.pick(&["48.50", "١٢٫٥", "1,250"]).into(),
                                sources: (1..=r.below(3)).collect(),
                                sites: r.below(3),
                            })
                            .collect(),
                        cites: (0..r.below(3))
                            .map(|_| superapp_desktop_lib::chats::CheckedCite {
                                sentence: text(r, 5),
                                cited: (1..=r.below(3) + 1).collect(),
                                state: r.pick(&["ok", "number_missing", "unchecked"]).into(),
                                detail: r.pick(&["", "420,000"]).into(),
                            })
                            .collect(),
                        copies: (0..r.below(3))
                            .map(|_| (r.below(8) + 2, r.below(2) + 1))
                            .collect(),
                        saved: if r.below(2) == 0 {
                            None
                        } else {
                            Some(superapp_desktop_lib::chats::SavedFrom {
                                from_saved: r.below(9),
                                fetched: r.below(9),
                                oldest: 1_800_000_000 + r.below(99_999) as u64,
                                stale: r.below(2) == 0,
                            })
                        },
                    }),
                    1 => Some(superapp_desktop_lib::chats::SavedWeb {
                        query: text(r, 2),
                        failed: Some(r.pick(&["offline", "blocked", "service"]).into()),
                        ..Default::default()
                    }),
                    _ => None,
                },
                // money card / money question (U1, U5), with Ali's own odd words
                money: if r.below(4) == 0 {
                    Some(superapp_desktop_lib::money_turn::MoneyCard {
                        amount_text: r.pick(&["1.500", "٥ آلاف", "", "1,500"]).into(),
                        amount: "1,500.00".into(),
                        from: "EUR".into(),
                        to: r.pick(&["EGP", "KWD", "JPY"]).into(),
                        value: r.pick(&["80,505.00", "153.210", "0"]).into(),
                        rate: "53.6700".into(),
                        hops: (0..1 + r.below(2))
                            .map(|_| superapp_desktop_lib::money_turn::Hop {
                                from: "USD".into(),
                                to: "EUR".into(),
                                rate: "0.9213".into(),
                                back: r.below(2) == 0,
                            })
                            .collect(),
                        route: r.pick(&["direct", "opposite", "via_usd"]).into(),
                        source: "open.er-api.com".into(),
                        updated: "Fri, 05 Dec 2026 00:02:31 +0000".into(),
                        second: if r.below(2) == 0 {
                            Some("xe.com".into())
                        } else {
                            None
                        },
                        old: r.below(3) == 0,
                        read: text(r, 4),
                        by: r.pick(&["model", "code", "ali"]).into(),
                        others: (0..r.below(3))
                            .map(|_| superapp_desktop_lib::money_turn::MoneyChoice {
                                kind: r.pick(&["amount", "from", "to"]).into(),
                                fix: superapp_desktop_lib::money_turn::MoneyFix {
                                    amount: "1.5".into(),
                                    from: "EUR".into(),
                                    to: "EGP".into(),
                                },
                            })
                            .collect(),
                    })
                } else {
                    None
                },
                money_ask: if r.below(6) == 0 {
                    Some(superapp_desktop_lib::money_turn::MoneyAsk {
                        why: r.pick(&["amount", "currency", "target", "unsure"]).into(),
                        word: text(r, 1),
                        choices: vec![],
                    })
                } else {
                    None
                },
            }
        })
        .collect();
    SavedChat {
        id,
        title: title_of(&turns[0].user),
        created_ms: r.below(1 << 40) as u64,
        updated_ms: r.below(1 << 40) as u64,
        turns,
    }
}

fn roundtrip(from: u64, n: u64) -> Vec<String> {
    let dir = tmp("rt");
    let store = ChatStore::new(dir.clone());
    let mut bad = Vec::new();
    for seed in from..from + n {
        let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let c = chat(&mut r, format!("c{seed}"));
        store.save(&c).unwrap();
        match store.load(&c.id) {
            Ok(back) if back == c => {}
            other => {
                if bad.len() < 3 {
                    bad.push(format!("seed {seed}: {other:?}"))
                }
            }
        }
    }
    assert_eq!(store.list().len() as u64, n, "every chat is listed");
    std::fs::remove_dir_all(dir).unwrap();
    bad
}

#[test]
fn ten_thousand_chats_saved_exactly() {
    assert_eq!(roundtrip(1, 10_000), Vec::<String>::new());
}
#[test]
fn held_out() {
    assert_eq!(roundtrip(7_000_001, 10_000), Vec::<String>::new());
}
#[test]
fn sample_2500() {
    assert_eq!(roundtrip(555, 2_500), Vec::<String>::new());
}

/// The same word as someone might type it differently.
fn variant(r: &mut R, w: &str) -> String {
    let mut s: String = w
        .chars()
        .map(|c| match (c, r.below(3)) {
            ('ا', 0) => 'أ',
            ('ه', 0) => 'ة',
            ('ي', 0) => 'ى',
            ('إ', 0) | ('أ', 0) => 'ا',
            (d @ '0'..='9', 0) => char::from_u32('٠' as u32 + (d as u32 - '0' as u32)).unwrap(),
            (l, 1) if l.is_ascii_alphabetic() => l.to_ascii_uppercase(),
            (c, _) => c,
        })
        .collect();
    if r.below(3) == 0 && s.chars().any(|c| ('\u{0621}'..='\u{064A}').contains(&c)) {
        let at = s.char_indices().nth(1).map_or(s.len(), |(i, _)| i);
        s.insert(at, '\u{064E}'); // a diacritic (fatha)
    }
    s
}

#[test]
fn ten_thousand_searches_in_any_spelling() {
    let dir = tmp("search");
    let store = ChatStore::new(dir.clone());
    let mut r = R(99);
    let chats: Vec<SavedChat> = (0..40).map(|i| chat(&mut r, format!("s{i}"))).collect();
    for c in &chats {
        store.save(c).unwrap();
    }
    let hay = |c: &SavedChat| {
        let mut h = clean(&c.title);
        for t in &c.turns {
            h.push(' ');
            h.push_str(&clean(&t.user));
            h.push(' ');
            h.push_str(&clean(&t.answer));
        }
        h
    };
    let mut bad = Vec::new();
    let mut shapes = std::collections::BTreeSet::new();
    for q in 0..10_000u64 {
        let mut r = R(q.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let target = &chats[r.below(chats.len())];
        let t = &target.turns[r.below(target.turns.len())];
        let words: Vec<&str> = t
            .user
            .split(|c: char| c.is_whitespace() || c == ',' || c == '،')
            .filter(|w| w.chars().any(char::is_alphanumeric))
            .collect();
        let Some(w) = words.get(r.below(words.len().max(1))) else {
            continue;
        };
        let query = variant(&mut r, w);
        shapes.insert(query.clone());
        let hits = store.search(&query);
        if !hits.iter().any(|h| h.id == target.id) && bad.len() < 3 {
            bad.push(format!("{query:?} (from {w:?}) did not find {}", target.id));
        }
        let needle = clean(&query);
        for h in &hits {
            let c = chats.iter().find(|c| c.id == h.id).unwrap();
            if !hay(c).contains(needle.trim()) && bad.len() < 3 {
                bad.push(format!("{query:?} found {} which does not hold it", c.id));
            }
        }
    }
    println!("different query spellings: {}", shapes.len());
    assert_eq!(bad, Vec::<String>::new());
    assert!(
        store.search("").len() == 40 && store.search("   ").len() == 40,
        "an empty search lists everything"
    );
    assert!(store.search("zzzz-not-there").is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn odd_ids_are_refused() {
    let store = ChatStore::new(tmp("ids"));
    for id in [
        "",
        "../x",
        "..\\x",
        "C:\\x",
        "a/b",
        "A",
        "x.json",
        "c 1",
        "ج",
        &"a".repeat(41),
    ] {
        assert!(!valid_id(id), "{id:?}");
        assert_eq!(store.load(id), Err(StoreError::BadId), "{id:?}");
        assert_eq!(store.trash(id), Err(StoreError::BadId), "{id:?}");
    }
    assert!(valid_id(&store.new_id()));
    assert_ne!(
        store.new_id(),
        store.new_id(),
        "two new chats never share an id"
    );
}

#[test]
fn broken_file_is_skipped_and_left_alone() {
    let dir = tmp("broken");
    let store = ChatStore::new(dir.clone());
    let mut r = R(5);
    store.save(&chat(&mut r, "good".into())).unwrap();
    std::fs::write(dir.join("bad.json"), b"{ not json").unwrap();
    std::fs::write(dir.join("left.json.tmp"), b"half").unwrap(); // a save cut off by a crash
    let mut other = chat(&mut r, "other".into());
    std::fs::write(
        dir.join("wrongname.json"),
        serde_json::to_vec(&{
            other.id = "other".into();
            other
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        store
            .list()
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        vec!["good"]
    );
    assert!(matches!(store.load("bad"), Err(StoreError::Unreadable(_))));
    assert!(
        matches!(store.load("wrongname"), Err(StoreError::Unreadable(_))),
        "a file whose id differs from its name is not trusted"
    );
    assert_eq!(
        std::fs::read(dir.join("bad.json")).unwrap(),
        b"{ not json",
        "never overwritten"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn delete_moves_to_trash_as_a_backup() {
    let dir = tmp("trash");
    let store = ChatStore::new(dir.clone());
    let mut r = R(6);
    let c = chat(&mut r, "keepme".into());
    store.save(&c).unwrap();
    store.trash("keepme").unwrap();
    assert!(store.list().is_empty());
    let kept: SavedChat =
        serde_json::from_slice(&std::fs::read(dir.join("trash").join("keepme.json")).unwrap())
            .unwrap();
    assert_eq!(kept, c, "the whole chat is still there");
    // the same id trashed again never overwrites the first backup
    store.save(&c).unwrap();
    store.trash("keepme").unwrap();
    assert!(dir.join("trash").join("keepme-1.json").exists());
    assert_eq!(store.trash("keepme"), Err(StoreError::NotFound));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn titles() {
    assert_eq!(title_of("  احسب\n١٥٠٠٠ × ١٫١٤  "), "احسب ١٥٠٠٠ × ١٫١٤");
    let long = "ا".repeat(80);
    assert_eq!(title_of(&long), format!("{}…", "ا".repeat(60)));
    assert_eq!(
        title_of(&"😀".repeat(61)).chars().count(),
        61,
        "cut by characters, never inside one"
    );
}

struct NoWeb;
impl Fetch for NoWeb {
    fn open(&self, _: &str, _: u64) -> Result<Opened, String> {
        Err("no web in this test".into())
    }
}

#[test]
fn chat_desk_saves_and_reopens() {
    let dir = tmp("desk");
    let chat = ChatDesk::with_store(ChatStore::new(dir.clone()));
    let host = EngineHost::new(None, vec![], 1024); // no engine: the calculator and calendar still answer
    let desk = ModelsDesk::new(
        vec![],
        std::env::temp_dir(),
        std::env::temp_dir(),
        Arc::new(NoWeb),
    );
    let mut sink = |_e: ChatEvent| {};
    chat.send(&host, &desk, "احسب ١٥٠٠٠ × ١٫١٤", false, None, &mut sink);
    chat.send(
        &host,
        &desk,
        "add 30 days to 2026-12-03",
        false,
        None,
        &mut sink,
    );
    chat.send(&host, &desk, "a normal question", false, None, &mut sink); // engine not ready: not saved
    let rows = chat.list("");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].title.as_str(), rows[0].turns),
        ("احسب ١٥٠٠٠ × ١٫١٤", 2)
    );
    let first = rows[0].id.clone();
    assert_eq!(chat.current_id(), Some(first.clone()));
    // New chat: the old one stays saved, the next message makes a second one
    chat.clear();
    chat.send(
        &host,
        &desk,
        "what day is 4/12/2026?",
        false,
        None,
        &mut sink,
    );
    assert_eq!(chat.list("").len(), 2);
    assert_eq!(chat.list("الحاسبه").len(), 0); // nothing about that in either chat
    assert_eq!(chat.list("احسب").len(), 1);
    // Reopen the first: its history goes back to the model, exactly
    let c = chat.open(&first).unwrap();
    assert_eq!(c.turns[0].model, "calculator");
    assert_eq!(c.turns[0].answer, "17100");
    assert_eq!(c.turns[1].model, "calendar");
    assert_eq!(c.turns[1].why, "tool_date");
    let h = chat.history();
    assert_eq!(h.len(), 4);
    assert_eq!(
        h[0].content, "احسب ١٥٠٠٠ × ١٫١٤",
        "Ali's own words, exactly as typed"
    );
    // one more turn goes into the SAME chat
    chat.send(&host, &desk, "2+2", false, None, &mut sink);
    assert_eq!(chat.open(&first).unwrap().turns.len(), 3);
    // trash the open chat: it is backed up and the desk starts fresh
    chat.trash(&first).unwrap();
    assert_eq!(chat.current_id(), None);
    assert!(chat.history().is_empty());
    assert_eq!(chat.list("").len(), 1);
    assert!(dir.join("trash").read_dir().unwrap().count() == 1);
    std::fs::remove_dir_all(dir).unwrap();
}
