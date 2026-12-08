//! F-AI + F-U1–U4 in the chat: the AI calls `make_file` itself; a pretend model replays scripted rounds,
//! the REAL maker (app/sidecar/files/maker.py) builds the files.

use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use superapp_desktop_lib::chat::{ChatDesk, ChatEvent};
use superapp_desktop_lib::code_tool::CodeAsk;
use superapp_desktop_lib::file_tool::{find_browser, find_maker, open_saved, FileTool};
use superapp_desktop_lib::tool_box::{ToolBox, ToolNote};
use superapp_engine::stream::{Answer, ChatError, Msg, Piece, ToolCall};

fn tmp(name: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("sa_file_{name}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
fn desk(name: &str) -> (ChatDesk, PathBuf) {
    let d = tmp(name);
    let docs = d.join("Super App");
    let f = FileTool { python: superapp_desktop_lib::code_tool::python_for_tests(), maker: find_maker(None).expect("maker.py"), work: d.join("work"), templates: docs.join("Templates"), save_dir: docs, browser: find_browser(), fixed: Default::default(), brand: None, theme: Default::default(), look: Default::default(), tools: None };
    (ChatDesk::default().with_tools(ToolBox { files: Some(f), ..Default::default() }), d)
}
fn ans(text: &str, calls: Vec<ToolCall>) -> Answer { Answer { text: text.into(), thinking: String::new(), finish: if calls.is_empty() { "stop".into() } else { "tool_calls".into() }, first_ms: Some(1), total_ms: 2, pieces: 1, tool_calls: calls } }
fn make(args: serde_json::Value) -> ToolCall { ToolCall { id: String::new(), name: "make_file".into(), arguments: args.to_string() } }

/// One turn; `allow` answers the money question ("Looks right, make it" / "Edit").
fn turn(d: &ChatDesk, rounds: Vec<Answer>, text: &str, allow: bool) -> (Answer, Vec<ChatEvent>, Vec<serde_json::Value>, Vec<CodeAsk>) {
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
    let (mut ev, mut asked) = (vec![], vec![]);
    let a = d.answer_with_tools(&mut send, "m", &msgs, text, None, &AtomicBool::new(false), &mut |e| {
        if let ChatEvent::CodeAsk { ask } = &e { asked.push(ask.clone()); assert!(d.code_answer(ask.id, allow)); }
        // DS3b: every deck asks for a look first; these tests use the first look offered
        if let ChatEvent::LooksAsk { ask } = &e { assert!(d.looks_answer(ask.id, Some(format!("use:{}", ask.looks[0].look)))); }
        ev.push(e)
    }).unwrap();
    (a, ev, bodies, asked)
}
fn notes(ev: &[ChatEvent]) -> Vec<ToolNote> { ev.iter().filter_map(|e| match e { ChatEvent::Tool { phase, note } if phase == "done" => Some(note.clone()), _ => None }).collect() }

fn quote() -> serde_json::Value {
    json!({"type": "xlsx", "name": "Quote Al-Sayer", "money": true, "sheets": [{"name": "Quote", "rows": [
        ["Item", "Days", "Rate (KWD)", "Total"], ["LTM 1100", 5, 1200, "=B2*C2"], ["Grove GMK", 3, 850.5, "=B3*C3"],
        ["Subtotal", null, null, "=SUM(D2:D3)"], ["VAT 15%", null, null, "=ROUND(D4*0.15,2)"], ["Total", null, null, "=D4+D5"]]}]})
}

#[test]
fn money_file_shows_the_numbers_first_then_saves() {
    let (d, dir) = desk("money");
    let (a, ev, bodies, asked) = turn(&d, vec![ans("", vec![make(quote())]), ans("Done: the quote's total is 9,834.23 KWD.", vec![])], "make a quote for Al-Sayer", true);
    // F-U3: the numbers came before the file, worked out by code
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].why, "money");
    assert_eq!(asked[0].money.last().unwrap()[..2], ["Total".to_string(), "9,834.23".to_string()]);
    assert!(bodies[0]["tools"].as_array().unwrap().iter().any(|t| t["function"]["name"] == "make_file"));
    let n = &notes(&ev)[0];
    let f = n.file.as_ref().unwrap();
    assert_eq!((n.output.as_str(), f.formulas, f.formulas_ok, f.name.as_str()), ("saved", 5, 5, "Quote Al-Sayer.xlsx"));
    assert!(PathBuf::from(&f.path).is_file());
    assert_eq!(PathBuf::from(&f.path).parent().unwrap(), dir.join("Super App"));
    // the AI's 9,834.23 matches code's value: the number check passes, no rewrite
    assert_eq!(a.text, "Done: the quote's total is 9,834.23 KWD.");
    // F-U4: the same again never replaces it
    let (_, ev, _, _) = turn(&d, vec![ans("", vec![make(quote())]), ans("Done.", vec![])], "again", true);
    assert_eq!(notes(&ev)[0].file.as_ref().unwrap().name, "Quote Al-Sayer (2).xlsx");
    assert!(dir.join("Super App").join("Quote Al-Sayer.xlsx").is_file());
    // a wrong total in the AI's words is caught by the number check (AI1)
    let (_, ev, _, _) = turn(&d, vec![ans("", vec![make(quote())]), ans("The total is 9,843.23 KWD.", vec![]), ans("The total is 9,834.23 KWD.", vec![])], "again", true);
    let c = ev.iter().find_map(|e| match e { ChatEvent::ToolCheck { check } => Some(check.clone()), _ => None }).unwrap();
    assert_eq!((c.verdict.as_str(), c.unknown.clone()), ("fixed", vec!["9,843.23".to_string()]));
}

#[test]
fn edit_means_nothing_is_saved() {
    let (d, dir) = desk("edit");
    let (_, ev, bodies, asked) = turn(&d, vec![ans("", vec![make(quote())]), ans("What should I change?", vec![])], "quote", false);
    assert_eq!(asked.len(), 1);
    assert_eq!(notes(&ev)[0].output, "money_no");
    assert!(!dir.join("Super App").exists() || std::fs::read_dir(dir.join("Super App")).unwrap().count() == 0);
    assert!(bodies[1].to_string().contains("NOT made"));
}

#[test]
fn failed_formulas_go_back_to_the_ai() {
    let (d, _) = desk("fail");
    let bad = json!({"type": "xlsx", "name": "Rates", "sheets": [{"rows": [["a", 1, "=XLOOKUP(1,B1,B1)"]]}]});
    let good = json!({"type": "xlsx", "name": "Rates", "sheets": [{"rows": [["a", 1, "=B1*2"]]}]});
    let (_, ev, bodies, asked) = turn(&d, vec![ans("", vec![make(bad)]), ans("", vec![make(good)]), ans("Made it.", vec![])], "rates file", true);
    let n = notes(&ev);
    assert_eq!(n.iter().map(|x| x.output.as_str()).collect::<Vec<_>>(), vec!["formulas_failed", "saved"]);
    assert!(bodies[1].to_string().contains("XLOOKUP") && bodies[1].to_string().contains("2 tries left"));
    assert!(asked.is_empty(), "no currency: not a money file");
    // three bad tries (each a little different: the loop answers an identical repeat from memory)
    // → the last is saved and the card names what failed
    let try_n = |i: usize| make(json!({"type": "xlsx", "name": format!("Rates {i}"), "sheets": [{"rows": [["a", 1, "=XLOOKUP(1,B1,B1)"]]}]}));
    let (_, ev, _, _) = turn(&d, vec![ans("", vec![try_n(1)]), ans("", vec![try_n(2)]), ans("", vec![try_n(3)]), ans("", vec![try_n(4)]), ans("One formula couldn't be checked.", vec![])], "x", true);
    let n = notes(&ev);
    assert_eq!(n.iter().map(|x| x.output.as_str()).collect::<Vec<_>>(), vec!["formulas_failed", "formulas_failed", "saved_with_failures", "stopped"]);
    assert_eq!(n[2].file.as_ref().unwrap().failed[0][2], "#UNCHECKED XLOOKUP");
}

#[test]
fn arabic_word_and_arabic_pdf_both_work() {
    // PDF-U1 (Ali 2026-12-06): Arabic PDFs are printed by the browser engine; they were refused before
    let (d, _) = desk("ar");
    let doc = json!({"type": "docx", "name": "عرض سعر", "rtl": true, "money": false, "blocks": [{"p": "السادة مجموعة الساير"}]});
    let (_, ev, _, _) = turn(&d, vec![ans("", vec![make(doc)]), ans("تمام.", vec![])], "اعمل عرض", true);
    assert_eq!(notes(&ev)[0].file.as_ref().unwrap().name, "عرض سعر.docx");
    assert_eq!(notes(&ev)[0].file.as_ref().unwrap().paper, "Plain", "DS-W: no brief and no brand colours → the Plain look");
    let pdf = json!({"type": "pdf", "name": "عرض", "money": false, "design": {"theme": "desert"}, "blocks": [{"p": "السادة مجموعة الساير"}, {"table": {"rows": [["البند", "KWD"], ["ونش LTM 1100", 6000]]}}]});
    let (_, ev, _, _) = turn(&d, vec![ans("", vec![make(pdf)]), ans("تمام.", vec![])], "pdf", true);
    let n = &notes(&ev)[0];
    assert_eq!(n.output, "saved");
    let f = n.file.as_ref().unwrap();
    assert!(f.rtl && f.pages == 1 && f.problems.is_empty() && f.fixed.is_empty(), "{f:?}");
    assert_eq!(f.pictures.len(), 1);
    assert!(f.pictures[0].starts_with("data:image/jpeg;base64,"));
    assert_eq!(f.checked, vec!["words", "numbers", "edges", "empty pages"]);
    assert_eq!(f.paper, "Desert", "DS-W: the PDF got the brief's look");
}

#[test]
fn a_cut_off_pdf_goes_back_to_the_ai_then_is_fixed() {
    // DOC-U2: a table too wide for the page (16 columns of big numbers, which never break) is caught by
    // code; the AI splits it and Ali only sees the fixed file
    let (d, _) = desk("cut");
    let head: Vec<String> = std::iter::once("Month".to_string()).chain((0..16).map(|i| format!("C{i}"))).collect();
    let row: Vec<serde_json::Value> = std::iter::once(json!("Jan")).chain((0..16).map(|i| json!(1234567890.125 + i as f64))).collect();
    let bad = json!({"type": "pdf", "name": "Fleet", "money": false, "blocks": [{"table": {"rows": [head, row]}}]});
    let good = json!({"type": "pdf", "name": "Fleet", "money": false, "blocks": [{"table": {"rows": [["Month", "C0", "C1"], ["Jan", 1234567890.125, 1234567891.125]]}}]});
    let (_, ev, bodies, _) = turn(&d, vec![ans("", vec![make(bad)]), ans("", vec![make(good)]), ans("Done.", vec![])], "fleet pdf", true);
    let n = notes(&ev);
    assert_eq!(n.iter().map(|x| x.output.as_str()).collect::<Vec<_>>(), vec!["pages_failed", "saved"]);
    assert!(bodies[1].to_string().contains("page_problems"), "{}", bodies[1]);
    let f = n[1].file.as_ref().unwrap();
    assert!(f.problems.is_empty());
    assert!(!f.fixed.is_empty(), "the card says what was fixed");
}

#[test]
fn a_crowded_deck_goes_back_to_the_ai_then_is_designed() {
    // DS5: one slide with 9 long bullets (a wall of text, and more bullets than the layout shows) is
    // caught by the design check on the saved file; the AI splits it and Ali sees the designed deck
    let (d, _) = desk("deck");
    let wall: Vec<String> = (0..9).map(|i| format!("Point {i}: our cranes from 20 to 500 tonnes are inspected before every single lift on site")).collect();
    let bad = json!({"type": "pptx", "name": "Fleet", "design": {"theme": "nile"}, "slides": [
        {"layout": "title", "title": "Our crane fleet", "sub": "150 people"},
        {"layout": "bullets", "title": "Why us", "bullets": wall}]});
    let good = json!({"type": "pptx", "name": "Fleet", "design": {"theme": "nile", "mood": "calm, premium"}, "slides": [
        {"layout": "title", "title": "Our crane fleet", "sub": "150 people"},
        {"layout": "three", "title": "Why us", "items": [{"value": "150", "label": "people", "icon": "users"}, {"value": "8", "label": "brands", "icon": "tag"}]},
        {"layout": "chart", "title": "XCMG is our largest brand", "chart": {"type": "bar", "rows": [["XCMG", 6], ["Sany", 5]]}}]});
    let (_, ev, bodies, _) = turn(&d, vec![ans("", vec![make(bad)]), ans("", vec![make(good)]), ans("Done.", vec![])], "fleet deck", true);
    let n = notes(&ev);
    assert_eq!(n.iter().map(|x| x.output.as_str()).collect::<Vec<_>>(), vec!["design_failed", "saved"]);
    let back = bodies[1].to_string();
    assert!(back.contains("design_problems") && back.contains("too_many"), "{back}");
    let f = n[1].file.as_ref().unwrap();
    let dv = f.design.as_ref().expect("the card has the design check");
    assert!(dv.pass && dv.score >= 85, "{dv:?}");
    assert_eq!(dv.theme, "Nile gold");
    assert_eq!(dv.layouts, vec!["title", "three", "chart"]);
    assert!(f.fixed.iter().any(|x| x[1] == "too_many"), "the card says what was fixed: {:?}", f.fixed);
    // DS3: Ali was asked for a look once; the AI's second try kept his pick
    assert_eq!(ev.iter().filter(|e| matches!(e, ChatEvent::LooksAsk { .. })).count(), 1);
    // DS6: the card shows pictures of the real slides
    assert_eq!(f.pictures.len(), 3);
    assert!(f.pictures.iter().all(|p| p.starts_with("data:image/svg+xml;base64,")));
}

/// DS3: one turn where Ali's taps on the looks question are given in order (None = Stop).
fn turn_looks(d: &ChatDesk, deck: serde_json::Value, taps: Vec<Option<&str>>) -> (Vec<ChatEvent>, Vec<superapp_desktop_lib::file_tool::LooksAsk>) {
    let rounds = [ans("", vec![make(deck)]), ans("Done.", vec![])];
    let mut i = 0;
    let mut send = |_body: String, on: &mut dyn FnMut(&Piece)| -> Result<Answer, ChatError> {
        let a = rounds[i.min(rounds.len() - 1)].clone();
        i += 1;
        on(&Piece::Text(a.text.clone()));
        Ok(a)
    };
    let msgs = vec![Msg { role: "system".into(), content: "sys".into() }, Msg { role: "user".into(), content: "deck".into() }];
    let (mut ev, mut asked) = (vec![], vec![]);
    let mut taps = taps.into_iter();
    d.answer_with_tools(&mut send, "m", &msgs, "deck", None, &AtomicBool::new(false), &mut |e| {
        if let ChatEvent::CodeAsk { ask } = &e { assert!(d.code_answer(ask.id, true)); } // the deck has KWD: the money check asks too
        if let ChatEvent::LooksAsk { ask } = &e {
            asked.push(ask.clone());
            let tap = taps.next().flatten().map(|t| t.replace("FIRST", &ask.looks[0].look).replace("SECOND", &ask.looks[1].look));
            assert!(d.looks_answer(ask.id, tap));
        }
        ev.push(e)
    }).unwrap();
    (ev, asked)
}

fn fleet_deck() -> serde_json::Value {
    json!({"type": "pptx", "name": "Fleet", "design": {"theme": "nile"}, "slides": [
        {"layout": "title", "kicker": "Al-Sayer Group", "title": "Fleet plan for Kuwait 2027", "sub": "5 cranes · 1,200.000 KWD a day"},
        {"layout": "three", "title": "Why us", "items": [{"value": "150", "label": "people", "icon": "users"}, {"value": "8", "label": "brands", "icon": "tag"}]}]})
}

#[test]
fn three_looks_then_more_then_a_mix_then_the_deck() {
    // DS3/DS3b: the first slide in 3 looks (the brief's look first); "3 more" shows 3 new ones; a mix
    // (colours of one, style of another) is shown first before anything is made; Use makes the deck in it
    let (d, _) = desk("looks");
    let (ev, asked) = turn_looks(&d, fleet_deck(), vec![Some("more"), Some("mix:nile+steel"), Some("use:FIRST")]);
    assert_eq!(asked.len(), 3);
    let names = |k: usize| asked[k].looks.iter().map(|l| l.look.clone()).collect::<Vec<_>>();
    assert_eq!(names(0), vec!["nile", "steel", "blueprint"]);
    assert!(names(1).iter().all(|l| !names(0).contains(l)), "3 more are new: {:?}", names(1));
    assert_eq!(names(2)[0], "nile+steel", "the mix comes first");
    for a in &asked {
        assert_eq!(a.looks.len(), 3);
        assert!(a.looks.iter().all(|l| l.picture.starts_with("data:image/svg+xml;base64,") && l.colors.len() == 4 && !l.label.is_empty()));
    }
    let n = notes(&ev);
    assert_eq!(n.iter().map(|x| x.output.as_str()).collect::<Vec<_>>(), vec!["saved"]);
    let f = n[0].file.as_ref().unwrap();
    assert_eq!(f.design.as_ref().unwrap().theme, "Nile gold colours, Site steel style");
    assert!(std::path::Path::new(&f.path).is_file());
}

#[test]
fn stop_on_the_looks_makes_nothing() {
    let (d, dir) = desk("looks_stop");
    let (ev, asked) = turn_looks(&d, fleet_deck(), vec![None]);
    assert_eq!(asked.len(), 1);
    let n = notes(&ev);
    assert_eq!(n[0].output, "looks_stopped");
    assert!(n[0].file.as_ref().unwrap().path.is_empty());
    assert!(!dir.join("Super App").join("Fleet.pptx").exists(), "nothing saved");
}

#[test]
fn a_look_that_was_not_offered_counts_as_stop() {
    // only what was on the screen can be picked: anything else (or a made-up name) makes nothing
    let (d, _) = desk("looks_bad");
    for bad in ["use:desert", "use:nile; rm -rf", "mix:custom+steel", "mix:nile+evil", "use:", "anything"] {
        let (ev, _) = turn_looks(&d, fleet_deck(), vec![Some(bad)]);
        assert_eq!(notes(&ev)[0].output, "looks_stopped", "{bad}");
    }
}

#[test]
fn the_ais_own_colours_are_the_first_look() {
    let (d, _) = desk("looks_custom");
    let mut deck = fleet_deck();
    deck["design"]["colors"] = json!({"bg": "#FFFFFF", "ink": "#111111", "accent": "#C2410C", "second": "#555555"});
    let (ev, asked) = turn_looks(&d, deck, vec![Some("use:FIRST")]);
    assert_eq!(asked[0].looks[0].look, "custom");
    assert_eq!(asked[0].looks[0].colors[0], "#FFFFFF");
    let f = notes(&ev)[0].file.clone().unwrap();
    assert_eq!(f.design.unwrap().colors[2], "#C2410C", "the AI's colours were kept, as shown");
}

#[test]
fn no_pdf_engine_says_why() {
    let d0 = tmp("noeng");
    let docs = d0.join("Super App");
    let f = FileTool { python: superapp_desktop_lib::code_tool::python_for_tests(), maker: find_maker(None).unwrap(), work: d0.join("work"), templates: docs.join("Templates"), save_dir: docs, browser: Some("/no/such/edge".into()), fixed: Default::default(), brand: None, theme: Default::default(), look: Default::default(), tools: None };
    let d = ChatDesk::default().with_tools(ToolBox { files: Some(f), ..Default::default() });
    let pdf = json!({"type": "pdf", "name": "x", "money": false, "blocks": [{"p": "hello"}]});
    let (_, ev, bodies, _) = turn(&d, vec![ans("", vec![make(pdf)]), ans("Here it is as Word.", vec![])], "pdf", true);
    assert_eq!(notes(&ev)[0].output, "refused:pdf_engine");
    assert!(bodies[1].to_string().contains("offer Ali the same file as Word"));
}

#[test]
fn open_only_inside_super_app() {
    let (_, dir) = desk("open");
    let docs = dir.join("Super App");
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::write(dir.join("secret.txt"), "x").unwrap();
    assert_eq!(open_saved(&docs, dir.join("secret.txt").to_str().unwrap(), false), Err("not_allowed".into()));
    assert_eq!(open_saved(&docs, docs.join("..").join("secret.txt").to_str().unwrap(), true), Err("not_allowed".into()));
    assert_eq!(open_saved(&docs, docs.join("missing.xlsx").to_str().unwrap(), false), Err("not_found".into()));
}

#[test]
fn templates_are_listed_for_the_ai() {
    let (d, dir) = desk("tpl");
    let t = dir.join("Super App").join("Templates");
    std::fs::create_dir_all(&t).unwrap();
    for n in ["Adrighem letter.docx", "Rates.xlsx", "~$lock.docx", ".hidden.docx", "notes.txt"] { std::fs::write(t.join(n), "x").unwrap(); }
    let (_, _, bodies, _) = turn(&d, vec![ans("Hi", vec![])], "hi", true);
    let desc = bodies[0]["tools"].as_array().unwrap().iter().find(|x| x["function"]["name"] == "make_file").unwrap()["function"]["description"].as_str().unwrap().to_string();
    assert!(desc.contains("Adrighem letter.docx, Rates.xlsx."), "{desc}");
    assert!(!desc.contains("~$lock.docx") && !desc.contains(".hidden.docx") && !desc.contains("notes.txt"));
}

#[test]
fn look_answers_are_checked_against_what_was_offered() {
    use superapp_desktop_lib::file_tool::{look_answer, LookAnswer, LookView};
    let lv = |l: &str| LookView { look: l.into(), ..Default::default() };
    let offered = vec![lv("custom"), lv("brand"), lv("nile+steel")];
    assert_eq!(look_answer(&offered, true, "use:brand"), Some(LookAnswer::Use("brand".into())));
    assert_eq!(look_answer(&offered, true, "use:nile+steel"), Some(LookAnswer::Use("nile+steel".into())));
    assert_eq!(look_answer(&offered, true, "use:nile"), None, "not on the screen");
    assert_eq!(look_answer(&offered, true, "more"), Some(LookAnswer::More));
    assert_eq!(look_answer(&offered, false, "more"), None, "no more looks left");
    // colours of brand + style of the mix (steel); brand's own style is plain's
    assert_eq!(look_answer(&offered, true, "mix:brand+steel"), Some(LookAnswer::Mix("brand+steel".into())));
    assert_eq!(look_answer(&offered, true, "mix:nile+plain"), Some(LookAnswer::Mix("nile+plain".into())));
    assert_eq!(look_answer(&offered, true, "mix:custom+steel"), None, "the AI's one-off colours can't be mixed");
    assert_eq!(look_answer(&offered, true, "mix:desert+steel"), None, "desert isn't on the screen");
    assert_eq!(look_answer(&offered, true, "mix:nile+nile"), None, "nile's style isn't on the screen");
    let two = vec![lv("nile"), lv("steel")];
    assert_eq!(look_answer(&two, true, "mix:nile+nile"), Some(LookAnswer::Mix("nile".into())), "colours and style of the same look = that look");
    assert_eq!(look_answer(&two, true, "mix:steel+nile"), Some(LookAnswer::Mix("steel+nile".into())));
}
