//! The whole chat path with the REAL llama-server and two tiny real models standing in for the Brain
//! and Jais: job → model → load (and swap when memory is short) → word-by-word answer → log.
//! Needs SUPERAPP_REAL_LLAMA and SUPERAPP_REAL_MODELS (the CI sets both); otherwise it says SKIPPED.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use superapp_desktop_lib::chat::{trim_history, ChatDesk, ChatEvent};
use superapp_desktop_lib::host::EngineHost;
use superapp_desktop_lib::models::ModelsDesk;
use superapp_engine::catalog;
use superapp_engine::download::{Fetch, Opened};
use superapp_engine::stream::Msg;

struct NoWeb;
impl Fetch for NoWeb {
    fn open(&self, _: &str, _: u64) -> Result<Opened, String> {
        Err("no web in this test".into())
    }
}

const SMALL: &str = "SmolLM2-135M-Instruct-Q4_K_M.gguf";
const BIG: &str = "SmolLM2-360M-Instruct-Q4_K_M.gguf";

/// `name`: each test gets its own folder (two tests sharing one wiped each other's models on Windows CI).
fn setup(name: &str) -> Option<(EngineHost, ModelsDesk, PathBuf)> {
    setup_with(name, 300, None)
}

/// `meaning`: also put the real meaning model (R3) in `models/meaning/`, as a finished download does.
fn setup_with(
    name: &str,
    budget_mb: u64,
    meaning: Option<&str>,
) -> Option<(EngineHost, ModelsDesk, PathBuf)> {
    let (Ok(server), Ok(src)) = (
        std::env::var("SUPERAPP_REAL_LLAMA"),
        std::env::var("SUPERAPP_REAL_MODELS"),
    ) else {
        println!("SKIPPED: set SUPERAPP_REAL_LLAMA and SUPERAPP_REAL_MODELS");
        return None;
    };
    let root = std::env::temp_dir().join(format!("sa_chat_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let models = root.join("models");
    // Same layout as the real app: one folder per model, named by its id.
    for (id, file) in [("brain", BIG), ("jais", SMALL)] {
        std::fs::create_dir_all(models.join(id)).unwrap();
        std::fs::copy(PathBuf::from(&src).join(file), models.join(id).join(file)).unwrap();
    }
    if let Some(e5) = meaning {
        let m = superapp_engine::meaning::model();
        std::fs::create_dir_all(models.join(&m.id)).unwrap();
        std::fs::copy(
            e5,
            models
                .join(&m.id)
                .join(catalog::local_name(&m.files[0].path)),
        )
        .unwrap();
    }
    let size = |f: &str| {
        std::fs::metadata(PathBuf::from(&src).join(f))
            .unwrap()
            .len()
    };
    let entry = |id: &str, jobs: &str, file: &str| {
        format!(
            r#"{{"id":"{id}","name":"{id} (test)","jobs":[{jobs}],"pinned":false,"repo":"t/{id}","commit":"{c}","licence":"Apache-2.0","licence_note":["test","تجربة"],"files":[{{"path":"{file}","size":{},"sha256":"{s}"}}]}}"#,
            size(file),
            c = "a".repeat(40),
            s = "b".repeat(64)
        )
    };
    let list = catalog::parse(&format!(
        r#"{{"models":[{},{}]}}"#,
        entry(
            "brain",
            r#""General","Photos","Coding","Search","SecondOpinion""#,
            BIG
        ),
        entry("jais", r#""EgyptianArabic""#, SMALL)
    ))
    .unwrap();
    // Room for only one of the two at a time, so the second question must swap (unload the first).
    let mut host = EngineHost::new(
        Some(PathBuf::from(server)),
        vec!["-c".into(), "2048".into()],
        budget_mb,
    );
    host.reserve_mb = 0;
    host.models_dir = Some(models.clone());
    host.start();
    let end = Instant::now() + Duration::from_secs(60);
    while host.status().state != "ready" {
        assert!(
            Instant::now() < end,
            "engine never ready: {:?}",
            host.status()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let desk = ModelsDesk::new(list, root.join("downloads"), models, Arc::new(NoWeb));
    Some((host, desk, root))
}

fn turn(
    chat: &ChatDesk,
    host: &EngineHost,
    desk: &ModelsDesk,
    text: &str,
    stop_after_first: bool,
) -> Vec<ChatEvent> {
    let mut evs = Vec::new();
    chat.send(host, desk, text, false, Some(24), &mut |e| {
        if stop_after_first && matches!(e, ChatEvent::Token { .. }) {
            chat.stop();
        }
        evs.push(e);
    });
    evs
}

fn text_of(evs: &[ChatEvent]) -> String {
    evs.iter()
        .filter_map(|e| {
            if let ChatEvent::Token { text } = e {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn real_chat_job_model_swap_stream_stop() {
    let Some((host, desk, root)) = setup("swap") else {
        return;
    };
    let chat = ChatDesk::default();

    // 1. English → General → the Brain is loaded, then answers word by word.
    let evs = turn(
        &chat,
        &host,
        &desk,
        "Say hello in one short sentence.",
        false,
    );
    let ChatEvent::Plan {
        job, model, why, ..
    } = &evs[0]
    else {
        panic!("{evs:?}")
    };
    assert_eq!(
        (job.as_str(), model.as_str(), why.as_str()),
        ("General", "brain", "best")
    );
    assert!(
        matches!(&evs[1], ChatEvent::Loading { model } if model == "brain"),
        "{evs:?}"
    );
    let ChatEvent::Done {
        finish,
        first_ms,
        load_ms,
        total_ms,
        ..
    } = evs.last().unwrap()
    else {
        panic!("{evs:?}")
    };
    let answer = text_of(&evs);
    assert!(!answer.trim().is_empty(), "empty answer");
    assert!(finish == "stop" || finish == "length", "{finish}");
    println!("MEASURED brain: load {load_ms} ms, question → first word {} ms, whole answer {total_ms} ms: {answer:?}", first_ms.unwrap());

    // 2. Egyptian Arabic → Jais. Only one fits, so the Brain is unloaded first (the plan says so).
    let evs = turn(&chat, &host, &desk, "عايز اعرف ازاي الونش بيشتغل", false);
    let ChatEvent::Plan {
        job, model, unload, ..
    } = &evs[0]
    else {
        panic!("{evs:?}")
    };
    assert_eq!(
        (job.as_str(), model.as_str(), unload.clone()),
        ("EgyptianArabic", "jais", vec!["brain".to_string()])
    );
    let ChatEvent::Done {
        first_ms, load_ms, ..
    } = evs.last().unwrap()
    else {
        panic!("{evs:?}")
    };
    println!(
        "MEASURED swap brain → jais: load {load_ms} ms, first word {} ms",
        first_ms.unwrap()
    );
    let loaded: Vec<String> = host
        .models()
        .into_iter()
        .filter(|m| m.state == "loaded")
        .map(|m| m.id)
        .collect();
    assert_eq!(loaded, vec!["jais".to_string()]);

    // 3. Same job again: already loaded, no Loading step.
    let evs = turn(&chat, &host, &desk, "و كمان ايه اللي ممكن يبوظ فيه", false);
    assert!(
        !evs.iter().any(|e| matches!(e, ChatEvent::Loading { .. })),
        "{evs:?}"
    );

    // 4. Ali's own pick wins: English, but he chose Jais.
    desk.pick(Some("jais".into())).unwrap();
    let evs = turn(&chat, &host, &desk, "What is a crane?", false);
    assert!(
        matches!(&evs[0], ChatEvent::Plan { model, why, .. } if model == "jais" && why == "manual"),
        "{evs:?}"
    );
    desk.pick(None).unwrap();

    // 5. Stop after the first word: ends at once, says so, and keeps what was written.
    let evs = turn(&chat, &host, &desk, "Count from 1 to 100.", true);
    let ChatEvent::Done { finish, .. } = evs.last().unwrap() else {
        panic!("{evs:?}")
    };
    assert_eq!(finish, "stopped_by_you");

    // History: Ali's words exactly as typed, one answer each.
    let h = chat.history();
    assert_eq!(h.len(), 10);
    assert_eq!(h[2].content, "عايز اعرف ازاي الونش بيشتغل");
    // The decisions are written down.
    let log = desk.view(&[], 300, 0).log;
    assert_eq!(
        log.iter().filter(|l| l.kind == "answered").count(),
        5,
        "{log:?}"
    );
    assert!(
        log.iter()
            .any(|l| l.kind == "unloaded" && l.model == "brain"),
        "{log:?}"
    );

    host.shutdown();
    // 6. Engine stopped: a clear error, no hang.
    let evs = turn(&chat, &host, &desk, "hello", false);
    assert!(
        matches!(&evs[0], ChatEvent::Error { code, .. } if code == "engine_not_ready"),
        "{evs:?}"
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn empty_and_history_trim() {
    let chat = ChatDesk::default();
    let host = EngineHost::new(None, vec![], 1024);
    let desk = ModelsDesk::new(
        vec![],
        std::env::temp_dir(),
        std::env::temp_dir(),
        Arc::new(NoWeb),
    );
    let mut evs = Vec::new();
    chat.send(&host, &desk, "  \n ", false, None, &mut |e| evs.push(e));
    assert_eq!(
        evs,
        vec![ChatEvent::Error {
            code: "empty".into(),
            detail: String::new()
        }]
    );
    let m = |s: &str| Msg {
        role: "user".into(),
        content: s.into(),
    };
    let h = vec![m("aaaa"), m("bbbb"), m("cc")];
    assert_eq!(trim_history(&h, 6), vec![m("bbbb"), m("cc")]);
    assert_eq!(
        trim_history(&h, 1),
        vec![m("cc")],
        "the newest message is always kept"
    );
    assert_eq!(trim_history(&h, 100).len(), 3);
}

/// The screen (src/chat.ts) reads these exact shapes: a change here must change there too.
#[test]
fn event_shapes_match_the_screen() {
    let j = |e: ChatEvent| serde_json::to_string(&e).unwrap();
    assert_eq!(
        j(ChatEvent::Token {
            text: "عا".into()
        }),
        r#"{"kind":"token","text":"عا"}"#
    );
    assert_eq!(
        j(ChatEvent::Loading {
            model: "jais".into()
        }),
        r#"{"kind":"loading","model":"jais"}"#
    );
    assert_eq!(
        j(ChatEvent::Done {
            model: "b".into(),
            finish: "stop".into(),
            first_ms: Some(5),
            total_ms: 9,
            load_ms: 0
        }),
        r#"{"kind":"done","model":"b","finish":"stop","first_ms":5,"total_ms":9,"load_ms":0}"#
    );
    assert_eq!(
        j(ChatEvent::Error {
            code: "busy".into(),
            detail: String::new()
        }),
        r#"{"kind":"error","code":"busy","detail":""}"#
    );
    assert_eq!(
        j(ChatEvent::Plan {
            job: "General".into(),
            sure: true,
            model: "b".into(),
            why: "best".into(),
            unload: vec![]
        }),
        r#"{"kind":"plan","job":"General","sure":true,"model":"b","why":"best","unload":[]}"#
    );
}

/// A pure calculation is answered by the calculator at once, exactly, even with no engine at all.
#[test]
fn calculator_answers_without_any_model() {
    let chat = ChatDesk::default();
    let host = EngineHost::new(None, vec![], 1024); // no engine installed
    let desk = ModelsDesk::new(
        vec![],
        std::env::temp_dir(),
        std::env::temp_dir(),
        Arc::new(NoWeb),
    );
    let mut evs = Vec::new();
    chat.send(
        &host,
        &desk,
        "احسب ١٥٠٠٠ × ١٫١٤ لو سمحت",
        false,
        None,
        &mut |e| evs.push(e),
    );
    assert!(
        matches!(&evs[0], ChatEvent::Plan { model, why, .. } if model == "calculator" && why == "tool_exact"),
        "{evs:?}"
    );
    assert_eq!(
        evs[1],
        ChatEvent::Token {
            text: "17100".into()
        }
    );
    assert!(
        matches!(&evs[2], ChatEvent::Done { model, finish, .. } if model == "calculator" && finish == "stop")
    );
    let mut evs = Vec::new();
    chat.send(&host, &desk, "5 tons to kg", false, None, &mut |e| {
        evs.push(e)
    });
    assert!(
        matches!(&evs[1], ChatEvent::Ask { code, .. } if code == "ambiguous_ton"),
        "{evs:?}"
    );
    // A normal sentence still needs the engine (and says so clearly).
    let mut evs = Vec::new();
    chat.send(
        &host,
        &desk,
        "I need a 50 ton crane for 3 days",
        false,
        None,
        &mut |e| evs.push(e),
    );
    assert!(
        matches!(&evs[0], ChatEvent::Error { code, .. } if code == "engine_not_ready"),
        "{evs:?}"
    );
    assert_eq!(
        chat.history().len(),
        4,
        "both calculator turns are remembered for the model"
    );
}

#[test]
fn calendar_answers_without_any_model_in_alis_language() {
    let chat = ChatDesk::default();
    let host = EngineHost::new(None, vec![], 1024); // no engine installed
    let desk = ModelsDesk::new(
        vec![],
        std::env::temp_dir(),
        std::env::temp_dir(),
        Arc::new(NoWeb),
    );
    let mut evs = Vec::new();
    chat.send(
        &host,
        &desk,
        "كام يوم شغل بين ٦/١٢/٢٠٢٦ و ١٠/١٢/٢٠٢٦؟",
        false,
        None,
        &mut |e| evs.push(e),
    );
    assert!(
        matches!(&evs[0], ChatEvent::Plan { model, why, .. } if model == "calendar" && why == "tool_date"),
        "{evs:?}"
    );
    assert!(
        matches!(&evs[1], ChatEvent::Token { text } if text.starts_with("5 يوم شغل")),
        "{evs:?}"
    );
    let mut evs = Vec::new();
    chat.send(
        &host,
        &desk,
        "add 30 days to 2026-12-03",
        false,
        None,
        &mut |e| evs.push(e),
    );
    assert_eq!(
        evs[1],
        ChatEvent::Token {
            text: "2027-01-02 (Saturday) = 2026-12-03 + 30 days".into()
        }
    );
    // a 2-digit year is asked about, never guessed
    let mut evs = Vec::new();
    chat.send(
        &host,
        &desk,
        "how many days between 3/12/26 and 1/1/27",
        false,
        None,
        &mut |e| evs.push(e),
    );
    assert!(
        matches!(&evs[1], ChatEvent::Ask { code, .. } if code == "two_digit_year"),
        "{evs:?}"
    );
    // a sentence that only mentions a date goes to the model
    let mut evs = Vec::new();
    chat.send(
        &host,
        &desk,
        "the meeting is on 3/12/2026",
        false,
        None,
        &mut |e| evs.push(e),
    );
    assert!(
        matches!(&evs[0], ChatEvent::Error { code, .. } if code == "engine_not_ready"),
        "{evs:?}"
    );
}

#[test]
fn todays_date_goes_to_the_model() {
    use superapp_desktop_lib::chat::{system_prompt, SYSTEM};
    assert!(system_prompt(Some("2026-12-04")).contains("Today is 2026-12-04 (Friday)"));
    assert!(system_prompt(Some("٤/١٢/٢٠٢٦")).contains("Today is 2026-12-04 (Friday)"));
    // a date that can't be read is left out, never guessed
    assert_eq!(system_prompt(Some("31/2/2026")), SYSTEM);
    assert_eq!(system_prompt(Some("")), SYSTEM);
    assert_eq!(system_prompt(None), SYSTEM);
}

/// Web search through the whole real path (real engine + real model; a fake web, never online):
/// On + key → "Searching…" → sources → the answer → saved with its sources. Then no internet (U7):
/// the answer still comes, marked by `web_failed`.
#[test]
fn real_chat_with_web_search() {
    use superapp_desktop_lib::chats::ChatStore;
    use superapp_desktop_lib::web_turn::{SettingsStore, WebChoice, WebDesk};
    use superapp_engine::freesearch::{Got, Web};
    // A fake web shaped like DuckDuckGo + a bank page; `true` = no internet.
    struct Fake(bool);
    impl Web for Fake {
        fn get(&self, url: &str) -> Result<Got, String> {
            if self.0 {
                return Err("no network".into());
            }
            let body = if url.contains("duckduckgo") {
                "<div class=\"result results_links web-result \"><a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg=https%3A%2F%2Fnbe.example%2Frates\">NBE rates</a><a class=\"result__snippet\">USD buy 48.50 sell 48.60</a></div>".to_string()
            } else if url.contains("er-api") {
                r#"{"result":"success","base_code":"USD","time_last_update_utc":"today","rates":{"USD":1,"EGP":48.55}}"#.to_string()
            } else {
                "<p>US Dollar: buy 48.50, sell 48.60</p>".to_string()
            };
            Ok(Got {
                status: 200,
                content_type: "text/html".into(),
                body,
            })
        }
    }
    let Some((host, desk, root)) = setup("web") else {
        return;
    };
    let find = |evs: &[ChatEvent], f: &dyn Fn(&ChatEvent) -> bool| evs.iter().any(f);
    for offline in [false, true] {
        let st = SettingsStore::open(root.join(format!("internet_{offline}.json")));
        st.set_auto(true).unwrap();
        let chat = ChatDesk::with_store(ChatStore::new(root.join(format!("chats_{offline}"))))
            .with_web(WebDesk {
                settings: st,
                web: Arc::new(Fake(offline)),
                names: vec![],
                cache: None,
            });
        chat.set_clock(Some("2026-12-04 10:42".into()));
        let t0 = Instant::now();
        let evs = turn(&chat, &host, &desk, "what is the dollar rate today", false);
        // the tiny test model rarely writes a readable plan: then code's own plan is used (never stuck)
        assert!(
            find(&evs, &|e| matches!(e, ChatEvent::Searching { .. })),
            "{evs:?}"
        );
        if offline {
            assert!(
                find(&evs, &|e| *e
                    == ChatEvent::WebFailed {
                        code: "offline".into()
                    }),
                "{evs:?}"
            );
        } else {
            assert!(
                find(
                    &evs,
                    &|e| matches!(e, ChatEvent::Sources { at, sources, .. } if at == "2026-12-04 10:42" && sources.iter().any(|s| s.opened))
                ),
                "{evs:?}"
            );
        }
        assert!(
            matches!(evs.last().unwrap(), ChatEvent::Done { .. }),
            "{evs:?}"
        );
        assert!(!text_of(&evs).trim().is_empty());
        let saved = chat.open(&chat.current_id().unwrap()).unwrap();
        let w = saved.turns[0].web.clone().unwrap();
        assert_eq!(w.failed.is_some(), offline);
        println!(
            "MEASURED web turn (offline={offline}) in {} ms: {}",
            t0.elapsed().as_millis(),
            text_of(&evs)
        );
    }
    // Off (the start): the model plans, then the card waits for Ali; his "yes" searches exactly those lines.
    let st = SettingsStore::open(root.join("internet_off.json"));
    let chat = ChatDesk::with_store(ChatStore::new(root.join("chats_off"))).with_web(WebDesk {
        settings: st,
        web: Arc::new(Fake(false)),
        names: vec![],
        cache: None,
    });
    let evs = turn(&chat, &host, &desk, "what is the dollar rate today", false);
    let Some(ChatEvent::WebAsk { queries, .. }) = evs
        .iter()
        .find(|e| matches!(e, ChatEvent::WebAsk { .. }))
        .cloned()
    else {
        panic!("{evs:?}")
    };
    assert!(
        !find(&evs, &|e| matches!(
            e,
            ChatEvent::Searching { .. } | ChatEvent::Done { .. }
        )),
        "nothing searched before Ali says yes: {evs:?}"
    );
    let mut evs = vec![];
    chat.send_with(
        &host,
        &desk,
        "what is the dollar rate today",
        false,
        Some(24),
        Some(WebChoice::Search {
            query: String::new(),
            queries: queries.clone(),
        }),
        &mut |e| evs.push(e),
    );
    assert!(
        find(
            &evs,
            &|e| matches!(e, ChatEvent::Searching { query, reason, .. } if reason == "chosen" && *query == queries.join(" · "))
        ),
        "{evs:?}"
    );
    assert!(
        matches!(evs.last().unwrap(), ChatEvent::Done { .. }),
        "{evs:?}"
    );
    // U2 (R4): Deep shows the plan card first, even with automatic search On; nothing is searched yet.
    let st = SettingsStore::open(root.join("internet_deep.json"));
    st.set_auto(true).unwrap();
    let chat = ChatDesk::with_store(ChatStore::new(root.join("chats_deep"))).with_web(WebDesk {
        settings: st,
        web: Arc::new(Fake(false)),
        names: vec![],
        cache: None,
    });
    chat.set_depth(Some(superapp_engine::research::Depth::Deep));
    let evs = turn(&chat, &host, &desk, "what is the dollar rate today", false);
    let Some(ChatEvent::WebAsk {
        reason,
        queries,
        private,
        ..
    }) = evs
        .iter()
        .find(|e| matches!(e, ChatEvent::WebAsk { .. }))
        .cloned()
    else {
        panic!("{evs:?}")
    };
    assert_eq!(
        (reason.as_str(), private.len()),
        ("deep_plan", 0),
        "{evs:?}"
    );
    assert!(
        !find(&evs, &|e| matches!(
            e,
            ChatEvent::Searching { .. } | ChatEvent::Done { .. }
        )),
        "nothing searched before Start: {evs:?}"
    );
    // Ali ticks, edits and adds questions (5 lines: more than Deep's first 4); Start searches all of them, deep
    let mut mine = queries.clone();
    mine.extend(
        [
            "usd egp black market",
            "usd egp bank",
            "usd egp forecast",
            "usd egp cbe",
            "usd egp news",
        ]
        .map(String::from),
    );
    mine.truncate(5);
    chat.set_depth(Some(superapp_engine::research::Depth::Deep));
    let mut evs = vec![];
    chat.send_with(
        &host,
        &desk,
        "what is the dollar rate today",
        false,
        Some(24),
        Some(WebChoice::Search {
            query: String::new(),
            queries: mine.clone(),
        }),
        &mut |e| evs.push(e),
    );
    assert!(
        find(
            &evs,
            &|e| matches!(e, ChatEvent::Searching { query, depth, .. } if *query == mine.join(" · ") && depth == "deep")
        ),
        "all of Ali's lines, kept whole: {evs:?}"
    );
    assert!(
        !find(&evs, &|e| matches!(e, ChatEvent::WebAsk { .. })),
        "no second card after Start: {evs:?}"
    );
    assert!(
        matches!(evs.last().unwrap(), ChatEvent::Done { .. }),
        "{evs:?}"
    );
    let log = desk.view(&[], 300, 0).log;
    assert!(
        log.iter()
            .any(|l| l.kind == "web_search" && l.detail.contains("opened:")),
        "{log:?}"
    );
    assert!(
        log.iter()
            .any(|l| l.kind == "web_failed" && l.detail.contains("offline")),
        "{log:?}"
    );
    host.shutdown();
    let _ = std::fs::remove_dir_all(root);
}

/// R3 through the whole real path: the real chat engine, the real meaning model (needs
/// SUPERAPP_E5_MODEL as well), a fake web with an Arabic "near miss" page (fridges) and the English
/// page that answers. Little memory → words, and the chat model is never pushed out; room → meaning.
#[test]
fn real_meaning_model_in_the_chat() {
    use superapp_desktop_lib::chats::ChatStore;
    use superapp_desktop_lib::web_turn::{SettingsStore, WebDesk};
    use superapp_engine::freesearch::{Got, Web};
    let Ok(e5) = std::env::var("SUPERAPP_E5_MODEL") else {
        println!("SKIPPED: set SUPERAPP_E5_MODEL too");
        return;
    };
    struct Fake;
    impl Web for Fake {
        fn get(&self, url: &str) -> Result<Got, String> {
            let body = if url.contains("duckduckgo") {
                concat!("<div class=\"result results_links web-result \"><a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg=https%3A%2F%2Ffridge.example%2Fp\">ليبهير</a><a class=\"result__snippet\">ثلاجات</a></div>",
                        "<div class=\"result results_links web-result \"><a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg=https%3A%2F%2Fcrane.example%2Fltm\">LTM 1100</a><a class=\"result__snippet\">used crane</a></div>").to_string()
            } else if url.contains("fridge") {
                "<p>أسعار ثلاجات ليبهير في مصر تبدأ من 60 ألف جنيه في معارض الأجهزة المنزلية.</p>"
                    .to_string()
            } else if url.contains("crane") {
                "<p>A used Liebherr LTM 1100 mobile crane from 2005 sells for about EUR 180,000, depending on its operating hours.</p>".to_string()
            } else {
                String::new()
            };
            Ok(Got {
                status: if body.is_empty() { 404 } else { 200 },
                content_type: "text/html".into(),
                body,
            })
        }
    }
    for (budget, expect_on) in [(300u64, false), (700, true)] {
        let Some((host, desk, root)) = setup_with(&format!("meaning{budget}"), budget, Some(&e5))
        else {
            return;
        };
        let st = SettingsStore::open(root.join("internet.json"));
        st.set_auto(true).unwrap();
        let chat = ChatDesk::with_store(ChatStore::new(root.join("chats"))).with_web(WebDesk {
            settings: st,
            web: Arc::new(Fake),
            names: vec![],
            cache: None,
        });
        chat.set_clock(Some("2026-12-05 10:00".into()));
        let t0 = Instant::now();
        let evs = turn(
            &chat,
            &host,
            &desk,
            "ابحث في الانترنت: سعر ونش ليبهير LTM 1100 مستعمل",
            false,
        );
        let steps: Vec<(String, String)> = evs
            .iter()
            .filter_map(|e| {
                if let ChatEvent::WebStep { step, detail } = e {
                    Some((step.clone(), detail.clone()))
                } else {
                    None
                }
            })
            .collect();
        assert!(
            matches!(evs.last().unwrap(), ChatEvent::Done { .. }),
            "{evs:?}"
        );
        let on = steps
            .iter()
            .any(|s| s.0 == "meaning" && s.1.starts_with("on:"));
        assert_eq!(on, expect_on, "budget {budget} MB: {steps:?}");
        assert!(
            !steps
                .iter()
                .any(|s| s.0 == "meaning" && s.1.starts_with("off")),
            "no failures: {steps:?}"
        );
        let loaded: Vec<String> = host
            .models()
            .into_iter()
            .filter(|m| m.state == "loaded")
            .map(|m| m.id)
            .collect();
        assert!(
            loaded.contains(&"brain".to_string()),
            "the chat model stays loaded: {loaded:?}"
        );
        assert_eq!(
            loaded.contains(&"meaning".to_string()),
            expect_on,
            "{loaded:?}"
        );
        println!(
            "MEASURED meaning turn (budget {budget} MB, meaning {on}) in {} ms",
            t0.elapsed().as_millis()
        );
        host.shutdown();
    }
}

/// M6 (Ali's note: "the AI model should understand like Claude or ChatGPT would"): the honest pass rate of
/// the real models on money phrasings. Each answer is sorted: right (the model read amount and both
/// currencies right and code kept it), safe (the app asked, or code's own reading was right), wrong (a
/// wrong amount or currency would be converted: must stay 0). Run with --ignored --nocapture.
#[test]
#[ignore = "measurement: prints the pass rate per model"]
fn real_money_reading_pass_rate() {
    use superapp_desktop_lib::money_turn::{self, Reading};
    use superapp_engine::research;
    let Some((host, _desk, root)) = setup_with("money", 600, None) else {
        return;
    };
    let n: usize = std::env::var("SUPERAPP_MONEY_N")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);
    // (text, true amount as plain digits, from, to)
    let all: Vec<(String, String, &str, &str)> = {
        let mut r = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = |k: usize| {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            (r % k as u64) as usize
        };
        let curs = [
            ("يورو", "euro", "EUR"),
            ("دولار", "dollars", "USD"),
            ("ريال سعودي", "Saudi riyal", "SAR"),
            ("دينار كويتي", "Kuwaiti dinar", "KWD"),
            ("درهم", "dirham", "AED"),
        ];
        (0..n)
            .map(|_| {
                let (a_ar, a_en, f) = curs[next(curs.len())];
                let (text_amt, plain) = match next(4) {
                    0 => ("1.500".to_string(), "1500".to_string()),
                    1 => {
                        let v = 10 + next(990);
                        (v.to_string(), v.to_string())
                    }
                    2 => {
                        let v = 1 + next(9);
                        (format!("{v} آلاف"), format!("{v}000"))
                    }
                    _ => {
                        let v = 1000 + next(9000);
                        (format!("{},{:03}", v / 1000, v % 1000), v.to_string())
                    }
                };
                let t = match next(4) {
                    0 => format!("{text_amt} {a_ar} يعني كام جنيه؟"),
                    1 => format!("how much is {text_amt} {a_en} in Egyptian pounds"),
                    2 => format!("القطعة بـ {text_amt} {a_ar}، تبقى كام جنيه النهارده؟"),
                    _ => format!("convert {text_amt} {a_en} to EGP"),
                };
                (t, plain, f, "EGP")
            })
            .collect()
    };
    for model in ["brain", "jais"] {
        let l = host.load(model);
        assert!(l.ok, "{l:?}");
        let port = host.port().unwrap();
        let (mut right, mut safe, mut wrong, mut no_plan) = (0, 0, 0, 0);
        let t0 = Instant::now();
        for (text, plain, f, t) in &all {
            let msgs = research::plan_messages(Some("2026-12-05"), &[], text, Some("rate"));
            let cancel = std::sync::atomic::AtomicBool::new(false);
            let raw =
                superapp_engine::stream::chat(port, model, &msgs, Some(220), &cancel, &mut |_| {})
                    .ok()
                    .map(|a| a.text);
            let plan = raw
                .as_deref()
                .and_then(|r| research::parse_plan(r, text, Some("rate")));
            if plan.is_none() {
                no_plan += 1;
            }
            let p = plan.unwrap_or_else(|| research::Plan {
                understood: String::new(),
                route: research::Route::Search,
                queries: vec![],
                place: None,
                from: None,
                to: None,
                names: vec![],
                depth: research::Depth::Balanced,
                money: None,
            });
            let got = money_turn::read(
                text,
                "",
                p.money.as_ref(),
                p.from.as_deref(),
                p.to.as_deref(),
                None,
            );
            match got {
                Some(Reading::Sure {
                    amount,
                    from,
                    to,
                    by,
                    ..
                }) => {
                    let ok = money_turn::plain(&amount, 3) == *plain && from == *f && to == *t;
                    if !ok {
                        wrong += 1;
                        println!(
                            "  WRONG [{model}] {text} → {} {from}->{to} (by {by})",
                            money_turn::plain(&amount, 3)
                        );
                    } else if by == "model" {
                        right += 1
                    } else {
                        safe += 1
                    }
                }
                Some(Reading::Ask(_)) | None => safe += 1,
            }
        }
        let k = all.len() as f64;
        println!("MONEY READING [{model}] n={}: model right {:.0} % · safe (asked or code read it) {:.0} % · WRONG {:.0} % · plan unreadable {:.0} % · {:.1} s each",
            all.len(), 100.0 * right as f64 / k, 100.0 * safe as f64 / k, 100.0 * wrong as f64 / k, 100.0 * no_plan as f64 / k, t0.elapsed().as_secs_f64() / k);
    }
    drop(host);
    let _ = std::fs::remove_dir_all(root);
}
