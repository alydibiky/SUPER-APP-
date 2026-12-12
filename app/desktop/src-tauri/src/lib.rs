//! The desktop app's Rust side: starts the engine quietly when the app opens, answers the screen's
//! "how is the engine?" question, and stops the engine cleanly when the app closes.

pub mod chat;
pub mod mcp_desk;
pub mod pc_desk;
#[cfg(windows)]
pub mod win_type;
pub mod pending_actions;
pub mod duet;
pub mod self_change;
pub mod self_desk;
pub mod video_plan;
pub mod video_desk;
pub mod attune_test_desk;
pub mod duet_watch;
pub mod duet_desk;
pub mod organize_desk;
pub mod chats;
pub mod corrections_store;
pub mod strength_store;
pub mod wizard;
pub mod models_place;
pub mod date_turn;
pub mod host;
pub mod models;
pub mod old_copies;
pub mod memory_store;
pub mod backup_store;
pub mod activity_store;
pub mod assistants_store;
pub mod backup_desk;
pub mod skills_store;
pub mod tool_box;
pub mod code_tool;
pub mod file_tool;
pub mod attach;
pub mod office;
pub mod own_tool;
pub mod pdf_app;
pub mod library_desk;
pub mod library_meaning;
pub mod transcriber_app;
pub mod transcriber_desk;
pub mod jais_engine;
/// GG2: Gmail sign-in (Google's desktop way, PKCE + 127.0.0.1) and read-only reading.
pub mod google;
/// GG2: Gmail keys in Windows Credential Manager, the browser sign-in, the real mailbox.
pub mod gmail_desk;
/// Design studio (DS-U1–U7): the model's layout, saved designs, exports.
pub mod studio;
pub mod learn_desk;
pub mod auto_desk;
pub mod ideas_desk;
pub mod food_desk;
pub mod screen_desk;
pub mod chat_exports;
pub mod speaker_pack;
pub mod ocr_pack;
pub mod ocr_app;
pub mod ink_read;
pub mod phone_app;
pub mod phone_inbox;
pub mod shortcut;
pub mod connections;
pub mod support_desk;
pub mod attune_link;
pub mod local_model;
pub mod action_gate;
pub mod excel_folder;
pub mod winname;
pub mod ask_box;
pub mod shortcut_app;
pub mod tabs;
pub mod money_turn;
pub mod tester;
pub mod tester_desk;
pub mod web_turn;
pub mod sites_store;
pub mod sites_desk;
pub mod agent_tasks;
pub mod agent_desk;

use host::{find_server, EngineHost, LoadOut, ModelOut, StatusOut};
use models::{ModelsDesk, ViewOut};
use std::sync::Arc;
use tauri::{Emitter, Manager};

#[tauri::command]
fn engine_status(host: tauri::State<'_, EngineHost>) -> StatusOut {
    host.status()
}

#[tauri::command]
fn engine_try_again(host: tauri::State<'_, EngineHost>) {
    host.try_again();
}

#[tauri::command]
fn models_list(host: tauri::State<'_, EngineHost>) -> Vec<ModelOut> {
    host.models()
}

/// Loading can take many seconds, so it runs on a worker thread and the window stays smooth.
#[tauri::command]
async fn model_load(app: tauri::AppHandle, id: String) -> LoadOut {
    tauri::async_runtime::spawn_blocking(move || app.state::<EngineHost>().load(&id))
        .await
        .unwrap_or_else(|e| {
            host::load_out(Err(superapp_engine::router::LoadError::Engine(
                e.to_string(),
            )))
        })
}

#[tauri::command]
async fn model_unload(app: tauri::AppHandle, id: String) -> LoadOut {
    tauri::async_runtime::spawn_blocking(move || app.state::<EngineHost>().unload(&id))
        .await
        .unwrap_or_else(|e| {
            host::load_out(Err(superapp_engine::router::LoadError::Engine(
                e.to_string(),
            )))
        })
}

/// The Models screen in one answer: the list, what the app would use for each job, and its log.
#[tauri::command]
fn catalog_view(host: tauri::State<'_, EngineHost>, desk: tauri::State<'_, ModelsDesk>) -> ViewOut {
    let engine = host.models();
    let loaded: Vec<(String, &str, Option<u64>)> = engine
        .iter()
        .map(|m| (m.id.clone(), m.state, m.size_mb))
        .collect();
    desk.view(&loaded, host.budget_mb(), host.reserve_mb)
}

/// Ali said yes (size + licence shown first). When every file is checked, the engine restarts to see it.
#[tauri::command]
fn model_download(
    app: tauri::AppHandle,
    desk: tauri::State<'_, ModelsDesk>,
    id: String,
) -> Result<(), String> {
    let arrived: models::Arrived = Arc::new(move |_id: &str| app.state::<EngineHost>().try_again());
    desk.start_download(&id, arrived).map_err(String::from)
}

#[tauri::command]
fn model_download_pause(desk: tauri::State<'_, ModelsDesk>, id: String) -> bool {
    desk.pause_download(&id)
}

/// F1 (Ali's OK U6–U9): the older model copies kept aside, for the line on the Models screen.
#[tauri::command]
fn old_copies_view(old: tauri::State<'_, old_copies::OldCopies>) -> old_copies::View {
    old.view()
}

/// "Move to Recycle Bin" (for_good = false), or, only after Windows refused that folder, "Delete for good".
#[tauri::command]
async fn old_copies_free(old: tauri::State<'_, old_copies::OldCopies>, folder: String, for_good: bool) -> Result<old_copies::Freed, String> {
    old.free(&folder, for_good)
}

/// "Use a model yourself": an id, or null for Automatic.
#[tauri::command]
fn model_pick(desk: tauri::State<'_, ModelsDesk>, id: Option<String>) -> Result<(), String> {
    desk.pick(id).map_err(String::from)
}

/// Send Ali's message. The answer arrives word by word as "chat" events; this returns when it is finished.
#[tauri::command]
/// `clock`: the laptop's time as Ali sees it; `web`: his answer to the web card, if he was asked.
/// `depth`: Ali's tap on ⚡ / ⚖ / 🔬 (speed | balanced | deep), this question only; null = Auto.
/// `refresh`: "Search again now" (skip the saved copies once).
/// `money`: Ali's money button ("Change" or a choice): his amount and currencies, this question only.
#[allow(clippy::too_many_arguments)]
async fn chat_send(
    app: tauri::AppHandle,
    text: String,
    has_image: bool,
    today: Option<String>,
    clock: Option<String>,
    web: Option<web_turn::WebChoice>,
    depth: Option<String>,
    refresh: Option<bool>,
    money: Option<money_turn::MoneyFix>,
    attach: Option<bool>,
    model: Option<String>,
    hear: Option<Vec<String>>,
) {
    let _ = tauri::async_runtime::spawn_blocking(move || {
        let mut sound_paths: Vec<std::path::PathBuf> = vec![];
        if attach == Some(true) {
            // DOC-U5: the type box's chips go with this message and become this chat's files
            let chips = app.state::<attach::AttachDesk>().take();
            sound_paths = chips.iter().filter(|c| c.kind != "folder").flat_map(|c| c.paths.iter().map(std::path::PathBuf::from)).collect();
            app.state::<chat::ChatDesk>().attach_turn(chips);
        }
        // TR-U2/U3: recordings are written out first (short: here, with progress; long: in the 🎙 Transcriber,
        // and the screen asks again when it is done). `hear`: recordings already written out, asked about again.
        match transcriber_app::hear_for_chat(&app, &sound_paths, &hear.unwrap_or_default(), &text, &mut |ev| { let _ = app.emit("chat", ev); }) {
            transcriber_app::Hear::Ready(h) => app.state::<chat::ChatDesk>().hear_turn(h),
            transcriber_app::Hear::Later => { app.state::<chat::ChatDesk>().forget_turn(); return; }
            transcriber_app::Hear::Stop(code) => { app.state::<chat::ChatDesk>().forget_turn(); let _ = app.emit("chat", chat::ChatEvent::Error { code, detail: String::new() }); return; }
        }
        let (host, desk, chat) = (
            app.state::<EngineHost>(),
            app.state::<ModelsDesk>(),
            app.state::<chat::ChatDesk>(),
        );
        chat.set_today(today);
        chat.set_clock(clock);
        chat.set_depth(
            depth
                .as_deref()
                .and_then(superapp_engine::research::Depth::from_code),
        );
        if refresh == Some(true) {
            chat.search_again();
        }
        chat.set_money_fix(money);
        // S-U3: while the strength test runs the engine is busy with it; the chat says so instead of waiting
        if app.try_state::<StrengthDesk>().is_some_and(|s| s.store.progress.lock().unwrap().is_some()) {
            let _ = app.emit("chat", chat::ChatEvent::Error { code: "busy_test".into(), detail: String::new() });
            return;
        }
        // R-U3: only a model on the list, and only for this one question
        chat.set_model_once(model.filter(|m| desk.catalog.iter().any(|c| &c.id == m && c.helper_of.is_none())));
        chat.send_with(&host, &desk, &text, has_image, None, web, &mut |ev| {
            let _ = app.emit("chat", ev);
        });
    })
    .await;
}

/// Settings → Dates: the calendar, Ali's "Egypt announced" fixes and the Hijri line (U3, U6).
#[tauri::command]
fn dates_view(
    chat: tauri::State<'_, chat::ChatDesk>,
    today: Option<String>,
) -> date_turn::DatesView {
    let t = today
        .as_deref()
        .and_then(|t| superapp_tools::dates::parse_date(t).ok())
        .or_else(|| chat.today_date());
    date_turn::view(&chat.dates.get(), t)
}

#[tauri::command]
fn dates_set_calc(
    chat: tauri::State<'_, chat::ChatDesk>,
    calc: String,
    today: Option<String>,
) -> Result<(date_turn::DatesView, Vec<date_turn::FixRow>), String> {
    let (s, dropped) = chat.dates.set_calc(&calc)?;
    let t = today
        .as_deref()
        .and_then(|t| superapp_tools::dates::parse_date(t).ok())
        .or_else(|| chat.today_date());
    Ok((date_turn::view(&s, t), dropped))
}

#[tauri::command]
fn dates_set_line(
    chat: tauri::State<'_, chat::ChatDesk>,
    on: bool,
    today: Option<String>,
) -> Result<date_turn::DatesView, String> {
    let s = chat.dates.set_line(on)?;
    let t = today
        .as_deref()
        .and_then(|t| superapp_tools::dates::parse_date(t).ok())
        .or_else(|| chat.today_date());
    Ok(date_turn::view(&s, t))
}

/// "Egypt announced": offset -1 / 0 / +1, or none to clear. A neighbour month it forces (else 28 or 31 days)
/// moves too, and every change is returned. Refused (nothing changes) when a forced move would pass ±1 or move a
/// month Ali fixed himself: the error says which month and how many days.
#[tauri::command]
fn dates_set_fix(
    chat: tauri::State<'_, chat::ChatDesk>,
    year: i32,
    month: u8,
    offset: Option<i8>,
    today: Option<String>,
) -> Result<(date_turn::DatesView, Vec<date_turn::FixChange>), String> {
    let (s, ch) = chat.dates.set_fix(year, month, offset)?;
    let t = today
        .as_deref()
        .and_then(|t| superapp_tools::dates::parse_date(t).ok())
        .or_else(|| chat.today_date());
    Ok((date_turn::view(&s, t), ch))
}

/// What a fix would change, saving nothing (Settings asks Ali before moving a neighbour month).
#[tauri::command]
fn dates_plan_fix(
    chat: tauri::State<'_, chat::ChatDesk>,
    year: i32,
    month: u8,
    offset: Option<i8>,
) -> Result<Vec<date_turn::FixChange>, String> {
    chat.dates.plan_fix(year, month, offset)
}

/// The chat card's "Use Egypt's date" button: the laptop then says Egypt's date `hijri` [y, m, d] today.
#[tauri::command]
fn dates_use_egypt(
    chat: tauri::State<'_, chat::ChatDesk>,
    hijri: [i32; 3],
    today: Option<String>,
) -> Result<(date_turn::DatesView, Vec<date_turn::FixChange>), String> {
    let t = today
        .as_deref()
        .and_then(|t| superapp_tools::dates::parse_date(t).ok())
        .or_else(|| chat.today_date())
        .ok_or("today")?;
    let (s, ch) = chat.dates.use_egypt(t, hijri)?;
    Ok((date_turn::view(&s, Some(t)), ch))
}

/// Settings → Internet: the "search by myself" switch (no key: the search is free).
#[tauri::command]
fn web_settings(chat: tauri::State<'_, chat::ChatDesk>) -> web_turn::SettingsOut {
    chat.web.settings.view()
}

#[tauri::command]
fn web_set_auto(
    chat: tauri::State<'_, chat::ChatDesk>,
    on: bool,
) -> Result<web_turn::SettingsOut, String> {
    chat.web
        .settings
        .set_auto(on)
        .map_err(|e| format!("{e:?}"))?;
    Ok(chat.web.settings.view())
}

/// Settings → Internet: how many saved copies (search lists and pages) and their size, on this laptop.
#[derive(serde::Serialize)]
struct SavedOut {
    count: usize,
    bytes: u64,
}

#[tauri::command]
fn web_saved_info(chat: tauri::State<'_, chat::ChatDesk>) -> SavedOut {
    let (count, bytes) = chat.web.cache.as_ref().map(|c| c.size()).unwrap_or((0, 0));
    SavedOut { count, bytes }
}

/// "Move to trash…": the whole saved folder moves to `trash/` (a backup). The screen asks Ali first.
#[tauri::command]
fn web_saved_trash(
    chat: tauri::State<'_, chat::ChatDesk>,
    when: String,
) -> Result<SavedOut, String> {
    let Some(c) = chat.web.cache.as_ref() else {
        return Ok(SavedOut { count: 0, bytes: 0 });
    };
    let trash = c
        .dir()
        .parent()
        .map(|p| p.join("trash"))
        .ok_or("no folder")?;
    c.move_to_trash(&trash, &when).map_err(|e| e.to_string())?;
    let (count, bytes) = c.size();
    Ok(SavedOut { count, bytes })
}

/// The meaning model (R3) has its own small list (never chosen to chat): its row for Settings.
pub struct MeaningDesk(pub ModelsDesk);

#[tauri::command]
fn meaning_view(
    host: tauri::State<'_, EngineHost>,
    m: tauri::State<'_, MeaningDesk>,
) -> Option<models::ItemOut> {
    let engine = host.models();
    let loaded: Vec<(String, &str, Option<u64>)> = engine
        .iter()
        .map(|x| (x.id.clone(), x.state, x.size_mb))
        .collect();
    m.0.view(&loaded, host.budget_mb(), host.reserve_mb)
        .items
        .into_iter()
        .next()
}

/// Ali said yes (size, licence and source shown first). When the file is checked, the engine restarts
/// so it reads the meaning model's settings (router_preset.ini).
#[tauri::command]
fn meaning_download(app: tauri::AppHandle, m: tauri::State<'_, MeaningDesk>) -> Result<(), String> {
    let arrived: models::Arrived = Arc::new(move |_id: &str| app.state::<EngineHost>().try_again());
    m.0.start_download(superapp_engine::meaning::ID, arrived)
        .map_err(String::from)
}

#[tauri::command]
fn meaning_download_pause(m: tauri::State<'_, MeaningDesk>) -> bool {
    m.0.pause_download(superapp_engine::meaning::ID)
}

// ---------- Skills (K-U1–U5): the screen's commands. Errors come back as short codes (i18n "skills.err.*"). ----------

fn skill_store(chat: &chat::ChatDesk) -> Result<&skills_store::SkillStore, String> {
    chat.skills.as_ref().ok_or_else(|| "disk".to_string())
}

#[tauri::command]
fn skills_list(chat: tauri::State<'_, chat::ChatDesk>) -> Vec<skills_store::SkillRow> {
    chat.skills.as_ref().map(|s| s.list()).unwrap_or_default()
}

/// A skill's instructions, to show on the Skills screen.
#[tauri::command]
fn skills_read(chat: tauri::State<'_, chat::ChatDesk>, name: String) -> Result<String, String> {
    skill_store(&chat)?.read(&name).map(|s| s.body).map_err(|e| e.code())
}

#[tauri::command]
fn skills_set_on(chat: tauri::State<'_, chat::ChatDesk>, name: String, on: bool) -> Result<(), String> {
    skill_store(&chat)?.set_on(&name, on).map_err(|e| e.code())
}

/// Remove = move to the skills trash (the screen asks Ali first).
#[tauri::command]
fn skills_remove(chat: tauri::State<'_, chat::ChatDesk>, name: String) -> Result<(), String> {
    skill_store(&chat)?.remove(&name).map_err(|e| e.code())
}

/// Upload (K-U1, SK-U6): a `.zip` or a `SKILL.md` Ali picked or dropped. `replace`: only after he said yes to "Replace?".
#[tauri::command]
fn skills_import(chat: tauri::State<'_, chat::ChatDesk>, file_name: String, bytes: Vec<u8>, replace: bool) -> Result<String, String> {
    let u = skills_store::unpack_upload(&file_name, &bytes).map_err(|e| e.code())?;
    let source = if file_name.to_ascii_lowercase().ends_with(".zip") || bytes.starts_with(b"PK") { "zip" } else { "file" };
    skill_store(&chat)?.add(u, replace, source).map_err(|e| e.code())
}

/// SK-U6: a folder Ali picked or dropped (each file's path inside it + bytes).
#[tauri::command]
fn skills_import_folder(chat: tauri::State<'_, chat::ChatDesk>, files: Vec<(String, Vec<u8>)>, replace: bool) -> Result<String, String> {
    skill_store(&chat)?.import_files(files, replace).map_err(|e| e.code())
}

/// SK-U6 check card: what a file or folder holds, before anything is saved (`files` set = a folder).
#[tauri::command]
fn skills_check(chat: tauri::State<'_, chat::ChatDesk>, file_name: String, bytes: Vec<u8>, files: Option<Vec<(String, Vec<u8>)>>) -> Result<skills_store::SkillCheck, String> {
    let u = match files { Some(f) => skills_store::unpack_files(f), None => skills_store::unpack_upload(&file_name, &bytes) }.map_err(|e| e.code())?;
    Ok(skill_store(&chat)?.check(&u))
}

/// "Save to my skills" under a skill-creator answer (K-U3, SK-U6): the text is checked again here.
#[tauri::command]
fn skills_save_made(chat: tauri::State<'_, chat::ChatDesk>, text: String, replace: bool) -> Result<String, String> {
    skill_store(&chat)?.import_made(&text, replace).map_err(|e| e.code())
}

/// SK-U6: the check card for a skill written in the chat (nothing is saved).
#[tauri::command]
fn skills_check_made(chat: tauri::State<'_, chat::ChatDesk>, text: String) -> Result<skills_store::SkillCheck, String> {
    let u = skills_store::unpack_md(&text).map_err(|e| e.code())?;
    Ok(skill_store(&chat)?.check(&u))
}

/// SK-U5 File tab: the whole SKILL.md as written.
#[tauri::command]
fn skills_text(chat: tauri::State<'_, chat::ChatDesk>, name: String) -> Result<String, String> {
    skill_store(&chat)?.text(&name).map_err(|e| e.code())
}

/// SK-U5: move a skill to another group.
#[tauri::command]
fn skills_set_group(chat: tauri::State<'_, chat::ChatDesk>, name: String, group: String) -> Result<(), String> {
    skill_store(&chat)?.set_group(&name, &group).map_err(|e| e.code())
}

/// SK-U5 "Used in": the questions in which the AI read this skill (from the saved chats).
#[tauri::command]
fn skills_used_in(chat: tauri::State<'_, chat::ChatDesk>, name: String) -> Vec<chats::SkillUse> {
    chat.store().map(|s| s.skill_uses(&name)).unwrap_or_default()
}

/// SK-U3 "Not this skill": the next question (the same words again) is answered without these skills.
#[tauri::command]
fn skills_skip_once(chat: tauri::State<'_, chat::ChatDesk>, names: Vec<String>) {
    chat.skip_skills_once(names);
}

/// SK-U6 "Drop here": whether the Skills screen takes drops now, and the dropped file or folder waiting for Add.
#[derive(Default)]
pub struct SkillDrop { on: std::sync::atomic::AtomicBool, path: std::sync::Mutex<Option<std::path::PathBuf>> }

/// The Skills screen opens (true) or closes (false): drops go to it, not to the chat, while it is open.
#[tauri::command]
fn skills_drop_here(drop: tauri::State<'_, SkillDrop>, on: bool) {
    drop.on.store(on, std::sync::atomic::Ordering::SeqCst);
    if !on { *drop.path.lock().unwrap() = None; }
}

/// Add the dropped skill after Ali read its check card (read again from disk and checked again).
#[tauri::command]
fn skills_import_dropped(chat: tauri::State<'_, chat::ChatDesk>, drop: tauri::State<'_, SkillDrop>, replace: bool) -> Result<String, String> {
    let p = drop.path.lock().unwrap().clone().ok_or_else(|| "not_found".to_string())?;
    let u = skills_store::unpack_path(&p).map_err(|e| e.code())?;
    let source = if p.is_dir() { "folder" } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zip")) { "zip" } else { "file" };
    let r = skill_store(&chat)?.add(u, replace, source).map_err(|e| e.code());
    if r.is_ok() { *drop.path.lock().unwrap() = None; }
    r
}

/// SK-U5 Export for Claude as a folder: Documents/Super App/Skills/<name>/ (never replacing one).
#[tauri::command]
fn skills_export_folder(app: tauri::AppHandle, chat: tauri::State<'_, chat::ChatDesk>, name: String) -> Result<String, String> {
    let dir = app.path().document_dir().map_err(|_| "disk".to_string())?.join("Super App").join("Skills");
    skill_store(&chat)?.export_folder(&name, &dir).map(|p| p.display().to_string()).map_err(|e| e.code())
}

/// Download for Claude (K-U4): Documents/Super App/Skills/<name>.zip, never replacing a file.
#[tauri::command]
fn skills_export(app: tauri::AppHandle, chat: tauri::State<'_, chat::ChatDesk>, name: String) -> Result<String, String> {
    let dir = app.path().document_dir().map_err(|_| "disk".to_string())?.join("Super App").join("Skills");
    skill_store(&chat)?.export_to(&name, &dir).map(|p| p.display().to_string()).map_err(|e| e.code())
}

/// C-U2: Ali's tap on the code box's question (Allow once = true, No = false).
#[tauri::command]
fn code_answer(chat: tauri::State<'_, chat::ChatDesk>, id: u64, allow: bool) -> bool {
    chat.code_answer(id, allow)
}

// DS2 / DS2a–c: the Assistants screen, the brand kit, the chat's "Using:" chip and Save card.
// Errors come back as short codes (AsstError::code): the screen words them.
fn asst(chat: &chat::ChatDesk) -> Result<&assistants_store::AssistantStore, String> { chat.tools.assistants.as_ref().ok_or_else(|| "disk".to_string()) }

#[tauri::command]
fn assistants_list(chat: tauri::State<'_, chat::ChatDesk>) -> Result<Vec<assistants_store::Assistant>, String> { Ok(asst(&chat)?.list()) }

#[tauri::command]
fn assistant_add(chat: tauri::State<'_, chat::ChatDesk>, a: assistants_store::Assistant) -> Result<String, String> {
    asst(&chat)?.add(a, now_ms_u64()).map_err(|e| e.code())
}

#[tauri::command]
fn assistant_update(chat: tauri::State<'_, chat::ChatDesk>, a: assistants_store::Assistant) -> Result<(), String> { asst(&chat)?.update(a).map_err(|e| e.code()) }

#[tauri::command]
fn assistant_set_on(chat: tauri::State<'_, chat::ChatDesk>, id: String, on: bool) -> Result<(), String> { asst(&chat)?.set_on(&id, on).map_err(|e| e.code()) }

/// Delete (the screen asks first): to the assistants' trash.
#[tauri::command]
fn assistant_delete(chat: tauri::State<'_, chat::ChatDesk>, id: String) -> Result<(), String> { asst(&chat)?.delete(&id).map_err(|e| e.code()) }

/// Put a deleted assistant back (the screen's "Undo").
#[tauri::command]
fn assistant_restore(chat: tauri::State<'_, chat::ChatDesk>, id: String) -> Result<(), String> { asst(&chat)?.restore(&id).map_err(|e| e.code()) }

#[tauri::command]
fn brand_get(chat: tauri::State<'_, chat::ChatDesk>) -> Result<assistants_store::Brand, String> { Ok(asst(&chat)?.brand()) }

#[tauri::command]
fn brand_set(chat: tauri::State<'_, chat::ChatDesk>, b: assistants_store::Brand) -> Result<assistants_store::Brand, String> { asst(&chat)?.set_brand(b).map_err(|e| e.code()) }

#[tauri::command]
fn brand_logo_set(chat: tauri::State<'_, chat::ChatDesk>, bytes: Vec<u8>) -> Result<String, String> { asst(&chat)?.set_logo(&bytes).map_err(|e| e.code()) }

#[tauri::command]
fn brand_logo_get(chat: tauri::State<'_, chat::ChatDesk>) -> Result<Option<Vec<u8>>, String> { Ok(asst(&chat)?.logo()) }

#[tauri::command]
fn brand_logo_remove(chat: tauri::State<'_, chat::ChatDesk>) -> Result<(), String> { asst(&chat)?.remove_logo().map_err(|e| e.code()) }

/// "Change" on the "Using:" chip: this chat's assistant from the next message (id None = no assistant;
/// auto = let the app pick again).
#[tauri::command]
fn assistant_choose(chat: tauri::State<'_, chat::ChatDesk>, id: Option<String>, auto: bool) {
    if auto { chat.auto_assistant() } else { chat.choose_assistant(id) }
}

/// Ali's tap when two assistants fitted (None = no assistant).
#[tauri::command]
fn assistant_answer(chat: tauri::State<'_, chat::ChatDesk>, id: u64, pick: Option<String>) -> bool { chat.assistant_answer(id, pick) }

/// DOC-U4: is LibreOffice there (the app's own copy or one Ali has), and is a download running?
#[tauri::command]
fn office_status(desk: tauri::State<'_, office::OfficeDesk>) -> office::OfficeStatus {
    desk.status()
}

/// DOC-U4 "Get it": read the size and checksum LibreOffice publishes (a few KB), for Ali's yes or no.
#[tauri::command]
async fn office_offer(desk: tauri::State<'_, office::OfficeDesk>) -> Result<office::Offer, String> {
    desk.ask()
}

/// DOC-U4 "Download": only the offer Ali saw; progress arrives as "office" events.
#[tauri::command]
fn office_get(app: tauri::AppHandle, desk: tauri::State<'_, office::OfficeDesk>, seen: office::Offer) -> Result<(), String> {
    desk.start(&seen, Box::new(move |ev| { let _ = app.emit("office", ev); }))
}

#[tauri::command]
fn office_cancel(desk: tauri::State<'_, office::OfficeDesk>) {
    desk.cancel()
}

/// DS3: Ali's tap on the three looks ("use:…", "mix:…+…", "more"; None = stop).
#[tauri::command]
fn looks_answer(chat: tauri::State<'_, chat::ChatDesk>, id: u64, answer: Option<String>) -> bool {
    chat.looks_answer(id, answer)
}

/// "Change" on the Save card: Ali's own fields, checked now and used when he taps Save.
#[tauri::command]
fn assistant_card_edit(chat: tauri::State<'_, chat::ChatDesk>, a: assistants_store::Assistant) -> Result<(), String> {
    let a = assistants_store::check(a).map_err(|e| e.code())?;
    *chat.tools.assistant_edit.lock().unwrap_or_else(|e| e.into_inner()) = Some(a);
    Ok(())
}

fn now_ms_u64() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }

/// F-U1: "Open" / "Folder" on a file card (only files the app saved in Documents/Super App).
#[tauri::command]
fn file_open(chat: tauri::State<'_, chat::ChatDesk>, path: String, folder: bool) -> Result<(), String> {
    let f = chat.tools.files.as_ref().ok_or_else(|| "no_files".to_string())?;
    file_tool::open_saved(&f.save_dir, &path, folder)
}

/// X-U3: the maths panel solves directly with the helper (no AI): the same check and steps as in the chat.
/// Returns {ok, kind, checked, detail} or {ok: false, refused}.
#[tauri::command]
async fn maths_run(chat: tauri::State<'_, chat::ChatDesk>, req: serde_json::Value) -> Result<serde_json::Value, String> {
    let m = chat.tools.maths.as_ref().ok_or_else(|| "no_helper".to_string())?;
    let op = req["op"].as_str().unwrap_or("");
    if !tool_box::MATHS_OPS.contains(&op) { return Err("unknown_op".into()); }
    let r = m.ask(&req)?;
    Ok(serde_json::json!({ "ok": r["ok"] == true, "kind": r["kind"], "checked": r["checked"] == true, "refused": r["refused"], "detail": tool_box::maths_detail(&req, &r) }))
}

/// "Undo" on "🧠 Remembered …" (M-AI): the fact moves to the memory trash (nothing deleted for good).
#[tauri::command]
fn memory_undo(chat: tauri::State<'_, chat::ChatDesk>, id: u64) -> Result<(), String> {
    let m = chat.tools.memory.as_ref().ok_or_else(|| "disk".to_string())?;
    m.delete(&[id]).map(|_| ()).map_err(|e| match e {
        memory_store::MemError::NotFound => "not_found".to_string(),
        _ => "disk".to_string(),
    })
}

// M-U3: the Memory screen. Errors come back as short codes (MemError::code): the screen words them.
fn mem(chat: &chat::ChatDesk) -> Result<&memory_store::MemoryStore, String> { chat.tools.memory.as_ref().ok_or_else(|| "disk".to_string()) }

#[tauri::command]
fn memory_list(chat: tauri::State<'_, chat::ChatDesk>, query: String) -> Result<memory_store::MemoryView, String> {
    mem(&chat)?.view(&query).map_err(|e| e.code())
}
/// "+ Add" on the Memory screen: Ali typed it himself, so no price question (he is the one deciding).
#[tauri::command]
fn memory_add(chat: tauri::State<'_, chat::ChatDesk>, group: String, text: String) -> Result<(), String> {
    match mem(&chat)?.add(&group, &text, "ali", chats::now_ms()) {
        Ok(memory_store::Added::New(_)) => Ok(()),
        Ok(memory_store::Added::Already(_)) => Err("same".into()),
        Err(e) => Err(e.code()),
    }
}
#[tauri::command]
fn memory_edit(chat: tauri::State<'_, chat::ChatDesk>, id: u64, group: String, text: String) -> Result<(), String> {
    mem(&chat)?.edit(id, &group, &text, chats::now_ms()).map_err(|e| e.code())
}
/// Delete = to the trash (Undo with memory_restore).
#[tauri::command]
fn memory_delete(chat: tauri::State<'_, chat::ChatDesk>, ids: Vec<u64>) -> Result<usize, String> {
    mem(&chat)?.delete(&ids).map_err(|e| e.code())
}
#[tauri::command]
fn memory_restore(chat: tauri::State<'_, chat::ChatDesk>, id: u64) -> Result<(), String> {
    mem(&chat)?.restore(id).map_err(|e| e.code())
}
/// For good: the screen asks first.
#[tauri::command]
fn memory_empty_trash(chat: tauri::State<'_, chat::ChatDesk>) -> Result<usize, String> {
    mem(&chat)?.empty_trash().map_err(|e| e.code())
}

// L-U1–U5: Ali's corrections. Errors come back as short codes (CorrError::code): the screen words them.
fn corr(chat: &chat::ChatDesk) -> Result<&corrections_store::CorrectionStore, String> { chat.corrections.as_ref().ok_or_else(|| "disk".to_string()) }

/// What the corrections were last re-checked with: the app's version + the models on this laptop.
fn corrections_with(host: &EngineHost) -> String {
    let mut ids: Vec<String> = host.models().into_iter().map(|m| m.id).collect();
    ids.sort();
    format!("{} · {}", env!("CARGO_PKG_VERSION"), ids.join(", "))
}

#[derive(serde::Serialize)]
struct CorrectionsView { items: Vec<corrections_store::Correction>, checked_with: String, now_with: String }

#[tauri::command]
fn corrections_list(app: tauri::AppHandle) -> Result<CorrectionsView, String> {
    let chat = app.state::<chat::ChatDesk>();
    let s = corr(&chat)?;
    let m = s.load().map_err(|e| e.code())?;
    let mut items = m.items;
    items.sort_by(|a, b| b.updated_ms.cmp(&a.updated_ms).then(b.id.cmp(&a.id)));
    Ok(CorrectionsView { items, checked_with: m.checked_with, now_with: corrections_with(&app.state::<EngineHost>()) })
}
/// L-U1 "Save correction": Ali's question, the answer that was wrong, his right answer.
#[tauri::command]
fn correction_add(chat: tauri::State<'_, chat::ChatDesk>, question: String, wrong: String, right: String) -> Result<u64, String> {
    let id = corr(&chat)?.add(&question, &wrong, &right, chats::now_ms()).map_err(|e| e.code())?;
    if let Some(a) = &chat.activity {
        a.record(activity_store::Event { ms: chats::now_ms(), kind: "memory".into(), what: "corrected".into(), text: question.trim().chars().take(200).collect(), detail: right.trim().chars().take(200).collect(), ..Default::default() });
    }
    Ok(id)
}
#[tauri::command]
fn correction_edit(chat: tauri::State<'_, chat::ChatDesk>, id: u64, question: String, right: String) -> Result<(), String> {
    corr(&chat)?.edit(id, &question, &right, chats::now_ms()).map_err(|e| e.code())
}
#[tauri::command]
fn correction_on(chat: tauri::State<'_, chat::ChatDesk>, id: u64, on: bool) -> Result<(), String> {
    corr(&chat)?.set_on(id, on).map_err(|e| e.code())
}
/// Delete = to the trash (Undo with correction_restore).
#[tauri::command]
fn correction_delete(chat: tauri::State<'_, chat::ChatDesk>, id: u64) -> Result<(), String> {
    corr(&chat)?.delete(id).map_err(|e| e.code())
}
#[tauri::command]
fn correction_restore(chat: tauri::State<'_, chat::ChatDesk>, id: u64) -> Result<(), String> {
    corr(&chat)?.restore(id).map_err(|e| e.code())
}
/// PDF app U7: a picture of Ali's ink (PNG, base64) → the typed words, read on this laptop by the Photos model.
#[tauri::command]
async fn pdf_read_ink(app: tauri::AppHandle, png: String) -> Result<String, String> {
    if png.len() > 4_000_000 || png.is_empty() { return Err("cant_read".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let (host, desk, chat) = (app.state::<EngineHost>(), app.state::<ModelsDesk>(), app.state::<chat::ChatDesk>());
        chat.read_ink(&host, &desk, &png)
    }).await.map_err(|_| "disk".to_string())?
}

/// L-U4: every switched-on correction's question is asked again; code's verdict says pass / fail.
/// → [passed, failed, no answer]. "busy" when a chat is answering (try again in a moment).
#[tauri::command]
async fn corrections_recheck(app: tauri::AppHandle) -> Result<(usize, usize, usize), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (host, desk, chat) = (app.state::<EngineHost>(), app.state::<ModelsDesk>(), app.state::<chat::ChatDesk>());
        if host.port().is_none() || host.status().state != "ready" { return Err("no_engine".to_string()); }
        let s = corr(&chat)?;
        let with = corrections_with(&host);
        let r = s.recheck(&with, chats::now_ms(), &mut |c, note| chat.quick_answer(&host, &desk, &c.question, note.as_deref()).map(|a| (a, vec![]))).map_err(|e| e.code())?;
        if r.2 > 0 && r.0 + r.1 == 0 { let _ = s.clear_checked_with(); return Err("busy".into()); }
        Ok(r)
    }).await.map_err(|_| "disk".to_string())?
}

// S (S-U1–S-U5): strength tests. They run on a separate chat desk with only the maths and code tools and no
// internet, so Ali's chats, memory, files and corrections are never touched; code grades every answer.
pub struct StrengthDesk {
    pub store: Arc<strength_store::StrengthStore>,
    pub sandbox: Arc<chat::ChatDesk>,
}

/// The models on this laptop now (not helpers), as the tests and the "run again" reminder see them.
fn strength_models(desk: &ModelsDesk) -> Vec<String> {
    superapp_engine::catalog::installed(&desk.catalog, &desk.models_dir).into_iter().map(|(id, _)| id)
        .filter(|id| desk.catalog.iter().any(|m| &m.id == id && m.helper_of.is_none())).collect()
}

#[tauri::command]
fn strength_view(app: tauri::AppHandle) -> Result<strength_store::StrengthView, String> {
    let sd = app.try_state::<StrengthDesk>().ok_or("disk")?;
    Ok(sd.store.view(&strength_models(&app.state::<ModelsDesk>()), env!("CARGO_PKG_VERSION")))
}

/// S-U3 / S-U4: the screen asked first. "auto" = Run again; "compare" = every model, with and without tools.
#[tauri::command]
fn strength_run(app: tauri::AppHandle, kind: String) -> Result<(), String> {
    let sd = app.try_state::<StrengthDesk>().ok_or("disk")?;
    let host = app.state::<EngineHost>();
    if host.port().is_none() || host.status().state != "ready" { return Err("no_engine".into()); }
    let models = match kind.as_str() { "auto" => vec!["auto".to_string()], "compare" => strength_models(&app.state::<ModelsDesk>()), _ => return Err("kind".into()) };
    if models.is_empty() { return Err("no_models".into()); }
    {
        let mut p = sd.store.progress.lock().unwrap();
        if p.is_some() { return Err("running".into()); }
        *p = Some(strength_store::Progress { kind: kind.clone(), done: 0, total: 1, model: String::new() });
    }
    sd.store.cancel.store(false, std::sync::atomic::Ordering::SeqCst);
    let (store, sandbox) = (sd.store.clone(), sd.sandbox.clone());
    std::thread::Builder::new().name("strength".into()).spawn(move || {
        let (host, desk) = (app.state::<EngineHost>(), app.state::<ModelsDesk>());
        let t0 = std::time::Instant::now();
        let seed = chats::now_ms();
        let mut ask = |q: &superapp_engine::strength::Question, m: &str, tools: bool| {
            let fixed = (m != "auto").then_some(m);
            let text = strength_store::asked(q);
            if tools { sandbox.answer_once(&host, &desk, &text, fixed) } else { sandbox.quick_answer_with(&host, &desk, &text, None, fixed) }
        };
        let (results, finished) = strength_store::run(&kind, seed, strength_store::PER_CELL, &models, &mut ask,
            &mut |p| *store.progress.lock().unwrap() = Some(p), &store.cancel);
        let mut now = strength_models(&desk);
        now.sort();
        let run = strength_store::Run { kind: kind.clone(), at_ms: chats::now_ms(), took_ms: t0.elapsed().as_millis() as u64, models: now,
            version: env!("CARGO_PKG_VERSION").into(), seed, per_cell: strength_store::PER_CELL, finished, results };
        let total = run.results.first().map(|r| r.with_tools.cells.iter().flatten().fold((0, 0), |s, c| (s.0 + c.right, s.1 + c.total))).unwrap_or((0, 0));
        let _ = store.add(run);
        if let Some(a) = &app.state::<chat::ChatDesk>().activity {
            a.record(activity_store::Event { ms: chats::now_ms(), kind: "models".into(), what: "strength".into(), text: if kind == "auto" { "Run again".into() } else { "Compare models".into() },
                detail: format!("{} of {} right with tools{}", total.0, total.1, if finished { "" } else { " (stopped)" }), ..Default::default() });
        }
        *store.progress.lock().unwrap() = None;
    }).map_err(|_| "no_thread".to_string())?;
    Ok(())
}

#[tauri::command]
fn strength_stop(app: tauri::AppHandle) -> bool {
    app.try_state::<StrengthDesk>().is_some_and(|s| { s.store.cancel.store(true, std::sync::atomic::Ordering::SeqCst); s.store.progress.lock().unwrap().is_some() })
}

// W (W-U1–W-U5): the first-run wizard. Its file sits in <data>/settings (so it is in the backups); the
// models it fetches go through the Models desk (resume + every file checked), the Arabic one first.
pub struct WizardDesk {
    pub store: wizard::WizardStore,
    pub queue: Arc<std::sync::atomic::AtomicBool>,
    pub stop: Arc<std::sync::atomic::AtomicBool>,
}

fn wizard_models(app: &tauri::AppHandle) -> Vec<wizard::ModelOut> {
    let (host, desk) = (app.state::<EngineHost>(), app.state::<ModelsDesk>());
    let loaded: Vec<(String, &str, Option<u64>)> = host.models().iter().map(|m| (m.id.clone(), m.state, m.size_mb)).collect();
    let v = desk.view(&loaded, host.budget_mb(), host.reserve_mb);
    wizard::order(&desk.catalog).into_iter().filter_map(|id| {
        let it = v.items.iter().find(|i| i.id == id)?;
        let state = match it.state { "loaded" | "loading" => "installed", s => s };
        Some(wizard::ModelOut { id: it.id.clone(), name: it.name.clone(), job: it.jobs.first().cloned().unwrap_or_default(), size_mb: it.size_mb,
            licence: it.licence.clone(), note_en: it.note_en.clone(), note_ar: it.note_ar.clone(), state: state.into(), have_mb: it.have_mb, eta_s: it.eta_s, error: it.error.clone() })
    }).collect()
}

/// W-U1/W-U2: also "Check again" after Ali changed the GPU memory in MyASUS.
#[tauri::command]
async fn wizard_view(app: tauri::AppHandle) -> Result<wizard::WizardView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let wd = app.try_state::<WizardDesk>().ok_or("disk")?;
        let models = wizard_models(&app);
        let hw = superapp_engine::hardware::read(&app.state::<ModelsDesk>().models_dir);
        Ok(wizard::view(&wd.store.load(), &hw, models, wd.queue.load(std::sync::atomic::Ordering::SeqCst)))
    }).await.map_err(|_| "disk".to_string())?
}

#[tauri::command]
fn wizard_save(app: tauri::AppHandle, name: String, done: bool) -> Result<wizard::WizardFile, String> {
    app.try_state::<WizardDesk>().ok_or("disk")?.store.save(&name, done, chats::now_ms())
}

/// IN3: the drives the models may go on, and whether a change is allowed now (nothing downloaded yet).
fn place_inputs(app: &tauri::AppHandle) -> (u64, bool) {
    let models = wizard_models(app);
    let total: u64 = models.iter().map(|m| m.size_mb).sum();
    let has_bytes = models.iter().any(|m| m.state != "missing" || m.have_mb > 0);
    (superapp_engine::hardware::need_for(total).disk_mb, has_bytes)
}

#[tauri::command]
async fn wizard_places(app: tauri::AppHandle) -> Result<models_place::Places, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (need, has) = place_inputs(&app);
        let roots = superapp_engine::download::fixed_drives();
        Ok(models_place::places(&app.state::<ModelsDesk>().models_dir, need, &roots, has))
    }).await.map_err(|_| "disk".to_string())?
}

/// IN3: Ali picked a drive. Checked, saved in the app's folder, then the app restarts to use it (the wizard reopens
/// on the models screen). Refused if any model already has bytes on disk.
#[tauri::command]
fn wizard_set_place(app: tauri::AppHandle, root: String) -> Result<String, String> {
    let data = app.path().app_data_dir().map_err(|_| "disk".to_string())?;
    let (need, has) = place_inputs(&app);
    let roots = superapp_engine::download::fixed_drives();
    let dir = models_place::choose(&data, &root, need, &roots, has).map_err(String::from)?;
    let a = app.clone();
    std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(400)); a.restart(); });
    Ok(dir.display().to_string())
}

/// W-U3/W-U4: Ali tapped "Download". The Arabic model first, then the big brain, one after the other.
#[tauri::command]
fn wizard_download(app: tauri::AppHandle) -> Result<(), String> {
    use std::sync::atomic::Ordering::SeqCst;
    let wd = app.try_state::<WizardDesk>().ok_or("disk")?;
    if wd.queue.swap(true, SeqCst) { return Err("already_running".into()); }
    wd.stop.store(false, SeqCst);
    let (queue, stop) = (wd.queue.clone(), wd.stop.clone());
    let ids = wizard::order(&app.state::<ModelsDesk>().catalog);
    let a = app.clone();
    std::thread::Builder::new().name("wizard-queue".into()).spawn(move || {
        let desk = a.state::<ModelsDesk>();
        let b = a.clone();
        let arrived: models::Arrived = Arc::new(move |_id: &str| b.state::<EngineHost>().try_again());
        let r = wizard::run_queue(&ids, &mut |id| desk.start_download(id, arrived.clone()).map_err(String::from),
            &mut |id| desk.download_state(id).map_or((false, None), |d| (d.running, d.error)), &|| stop.load(SeqCst), std::time::Duration::from_millis(500));
        if stop.load(SeqCst) { for id in &ids { desk.pause_download(id); } }
        let _ = r;
        queue.store(false, SeqCst);
    }).map_err(|_| { wd.queue.store(false, SeqCst); "no_thread".to_string() })?;
    Ok(())
}

/// Pause the wizard's downloads (they resume from where they stopped).
#[tauri::command]
fn wizard_pause(app: tauri::AppHandle) -> bool {
    let Some(wd) = app.try_state::<WizardDesk>() else { return false };
    wd.stop.store(true, std::sync::atomic::Ordering::SeqCst);
    let desk = app.state::<ModelsDesk>();
    // every one is paused (not only the first that answers)
    let mut paused = false;
    for id in wizard::order(&desk.catalog) { paused |= desk.pause_download(&id); }
    paused
}

// A-U1–U4: "What happened" and the Backups card.
#[tauri::command]
fn activity_list(app: tauri::AppHandle, filter: String, query: String) -> Vec<activity_store::Event> {
    app.try_state::<Arc<backup_desk::BackupDesk>>().and_then(|b| b.activity.as_ref().map(|a| a.list(&filter, &query, 500))).unwrap_or_default()
}
#[tauri::command]
fn backups_list(app: tauri::AppHandle) -> Vec<backup_store::BackupInfo> {
    app.try_state::<Arc<backup_desk::BackupDesk>>().map(|b| b.backups.list()).unwrap_or_default()
}
#[tauri::command]
async fn backup_now(app: tauri::AppHandle) -> Result<backup_store::BackupInfo, String> {
    let b = app.try_state::<Arc<backup_desk::BackupDesk>>().ok_or("disk")?.inner().clone();
    tauri::async_runtime::spawn_blocking(move || b.make("now", chats::now_ms()).map_err(|e| backup_desk::error_code(&e))).await.map_err(|_| "disk".to_string())?
}
/// Restore: the screen asked first; today's data is backed up before anything changes.
#[tauri::command]
async fn backup_restore(app: tauri::AppHandle, name: String) -> Result<String, String> {
    let b = app.try_state::<Arc<backup_desk::BackupDesk>>().ok_or("disk")?.inner().clone();
    tauri::async_runtime::spawn_blocking(move || b.restore(&name, chats::now_ms()).map_err(|e| backup_desk::error_code(&e))).await.map_err(|_| "disk".to_string())?
}

#[tauri::command]
fn chat_stop(chat: tauri::State<'_, chat::ChatDesk>) -> bool {
    chat.stop()
}

#[tauri::command]
fn chat_clear(chat: tauri::State<'_, chat::ChatDesk>) {
    chat.clear()
}

/// The saved chats, newest first; with a query, only the ones that match (Arabic spelling variants too).
#[tauri::command]
fn chat_list(chat: tauri::State<'_, chat::ChatDesk>, query: String) -> Vec<chats::ChatRow> {
    chat.list(&query)
}

#[tauri::command]
fn chat_open(
    chat: tauri::State<'_, chat::ChatDesk>,
    id: String,
) -> Result<chats::SavedChat, String> {
    let mut c = chat.open(&id).map_err(|e| format!("{e:?}"))?;
    for t in &mut c.turns {
        t.files = t.files.iter().map(screen_view).collect(); // the screen gets chip names, never paths
    }
    Ok(c)
}

#[tauri::command]
fn chat_current(chat: tauri::State<'_, chat::ChatDesk>) -> Option<String> {
    chat.current_id()
}

/// Moves the chat to the trash folder (a backup, not erased). The screen asks Ali first.
/// The Organizer (or Ali): rename a saved chat. Returns the name as kept (one line, ≤ 60 characters).
#[tauri::command]
fn chat_rename(chat: tauri::State<'_, chat::ChatDesk>, id: String, title: String) -> Result<String, String> {
    chat.rename(&id, &title).map_err(|e| format!("{e:?}"))
}

/// The Organizer (or Ali): move a saved chat into a project ("" = out of every project).
#[tauri::command]
fn chat_move(chat: tauri::State<'_, chat::ChatDesk>, id: String, project: String) -> Result<(), String> {
    chat.move_to(&id, &project).map_err(|e| format!("{e:?}"))
}

#[tauri::command]
fn chat_trash(chat: tauri::State<'_, chat::ChatDesk>, id: String) -> Result<(), String> {
    chat.trash(&id).map_err(|e| format!("{e:?}"))
}

/// Flag the app gets when Windows starts it at log-on: run the engine, keep the window hidden.
pub const BACKGROUND_FLAG: &str = "--background";

fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

// ---------- T1 tester build ----------

#[tauri::command]
fn tester_info(desk: tauri::State<'_, tester_desk::TesterDesk>) -> tester_desk::InfoOut {
    desk.info()
}

#[tauri::command]
fn tester_set_key(
    desk: tauri::State<'_, tester_desk::TesterDesk>,
    key: String,
) -> Result<(), String> {
    desk.set_key(&key)
}

#[tauri::command]
fn tester_remove_key(desk: tauri::State<'_, tester_desk::TesterDesk>) -> Result<(), String> {
    desk.remove_key()
}

/// Downloading can take a while, so it runs on a worker thread.
#[tauri::command]
async fn tester_check(app: tauri::AppHandle) -> Result<tester_desk::CheckOut, String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<tester_desk::TesterDesk>().check())
        .await
        .map_err(|e| e.to_string())?
}

/// Use checked screens: the window reloads with them.
#[tauri::command]
fn tester_use(
    app: tauri::AppHandle,
    desk: tauri::State<'_, tester_desk::TesterDesk>,
    commit: String,
) -> Result<(), String> {
    // A-U3: a backup before every update; if it can't be made, the update waits (nothing is changed)
    if let Some(b) = app.try_state::<Arc<backup_desk::BackupDesk>>() {
        b.make("before_update", chats::now_ms()).map_err(|_| "backup_failed".to_string())?;
    }
    desk.use_screens(&commit)?;
    open_screens(&app, true);
    Ok(())
}

/// Back to the screens inside the installer.
#[tauri::command]
fn tester_back(
    app: tauri::AppHandle,
    desk: tauri::State<'_, tester_desk::TesterDesk>,
) -> Result<(), String> {
    desk.back()?;
    open_screens(&app, false);
    Ok(())
}

fn open_screens(app: &tauri::AppHandle, downloaded: bool) {
    if let (Some(w), Ok(u)) = (
        app.get_webview_window("main"),
        tauri::Url::parse(tester_desk::screens_url(downloaded)),
    ) {
        let _ = w.navigate(u);
    }
}

/// Serves the screens in use from the tester folder (only checked files inside it; see `tester::file_for`).
#[cfg(feature = "tester")]
fn serve_tester(root: &std::path::Path, path: &str) -> tauri::http::Response<Vec<u8>> {
    let found = tester::active(root).and_then(|(_, dir)| tester::file_for(&dir, path));
    match found.and_then(|f| std::fs::read(&f).ok().map(|b| (f, b))) {
        Some((f, body)) => tauri::http::Response::builder()
            .status(200)
            .header("Content-Type", tester::mime(&f))
            .header("Content-Security-Policy", tester_desk::CSP)
            .body(body)
            .unwrap_or_default(),
        None => tauri::http::Response::builder()
            .status(404)
            .body(Vec::new())
            .unwrap_or_default(),
    }
}

/// DOC-U5: what the type box shows after files were added (names and counts only, never paths).
#[derive(Clone, serde::Serialize)]
struct AttachOut { added: Vec<attach::AttachView>, skipped: Vec<String>, pending: Vec<attach::AttachView> }

fn screen_view(v: &attach::AttachView) -> attach::AttachView { attach::AttachView { paths: vec![], root: String::new(), ..v.clone() } }

impl AttachOut {
    fn clean(self) -> Self {
        AttachOut { added: self.added.iter().map(screen_view).collect(), skipped: self.skipped, pending: self.pending.iter().map(screen_view).collect() }
    }
}

/// U1: 📎 → Files… (any type, several) or A folder… — Windows' own picker, opened from Rust.
#[tauri::command]
async fn attach_pick(app: tauri::AppHandle, folder: bool) -> Result<serde_json::Value, String> {
    use tauri_plugin_dialog::DialogExt;
    let paths: Vec<std::path::PathBuf> = tauri::async_runtime::spawn_blocking({
        let app = app.clone();
        move || {
            let d = app.dialog().file();
            let picked = if folder { d.blocking_pick_folder().map(|p| vec![p]) } else { d.blocking_pick_files() };
            picked.unwrap_or_default().into_iter().filter_map(|p| p.into_path().ok()).collect()
        }
    }).await.map_err(|e| e.to_string())?;
    let desk = app.state::<attach::AttachDesk>();
    let (added, skipped) = desk.add(&paths);
    Ok(serde_json::to_value(AttachOut { added, skipped, pending: desk.pending() }.clean()).unwrap_or_default())
}

#[tauri::command]
fn attach_pending(desk: tauri::State<'_, attach::AttachDesk>) -> Vec<attach::AttachView> { desk.pending().iter().map(screen_view).collect() }

#[tauri::command]
fn attach_remove(desk: tauri::State<'_, attach::AttachDesk>, id: u64) -> Vec<attach::AttachView> { desk.remove(id); desk.pending().iter().map(screen_view).collect() }

/// U4: recent files (Documents/Super App + files given before), newest first.
#[tauri::command]
fn attach_recent(desk: tauri::State<'_, attach::AttachDesk>) -> Vec<attach::RecentView> { desk.recent() }

#[tauri::command]
fn attach_add_recent(desk: tauri::State<'_, attach::AttachDesk>, name: String) -> Result<Vec<attach::AttachView>, String> {
    desk.add_recent(&name)?;
    Ok(desk.pending().iter().map(screen_view).collect())
}

// ---------- LIB (Ali's OK 2026-12-07, LIB-U1–U12): libraries of Ali's books ----------

fn lib_desk(app: &tauri::AppHandle) -> Result<std::sync::Arc<library_desk::LibraryDesk>, String> {
    app.state::<chat::ChatDesk>().library.clone().ok_or_else(|| "no_helper".to_string())
}
pub(crate) fn lib_desk_of(app: &tauri::AppHandle) -> Result<std::sync::Arc<library_desk::LibraryDesk>, String> { lib_desk(app) }

/// LIB-U7: the libraries, each with its books and pages counted.
#[tauri::command]
async fn library_list(app: tauri::AppHandle) -> Result<Vec<library_desk::LibView>, String> {
    tauri::async_runtime::spawn_blocking(move || Ok(lib_desk(&app)?.views())).await.map_err(|e| e.to_string())?
}

/// LIB-U7: + New library (Ali names it).
#[tauri::command]
async fn library_new(app: tauri::AppHandle, name: String) -> Result<library_desk::LibView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let d = lib_desk(&app)?;
        let l = d.create(&name, chats::now_ms())?;
        Ok(d.view(&l))
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn library_books(app: tauri::AppHandle, id: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || lib_desk(&app)?.books(&id)).await.map_err(|e| e.to_string())?
}

/// Adds books and tells the screen every step ("library" events: { id, step }).
fn lib_add(app: &tauri::AppHandle, id: &str, paths: &[std::path::PathBuf]) -> Result<serde_json::Value, String> {
    let d = lib_desk(app)?;
    let a = app.clone();
    let lid = id.to_string();
    d.add(id, paths, &mut |step| { let _ = a.emit("library", serde_json::json!({ "id": lid, "step": step })); })
}

/// LIB-U8: + Add books… / + A folder… — Windows' own picker, opened from Rust (the screen gets no file access).
#[tauri::command]
async fn library_pick(app: tauri::AppHandle, id: String, folder: bool) -> Result<serde_json::Value, String> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let d = app.dialog().file().add_filter("Books", &["pdf", "docx", "txt", "md"]);
        let picked = if folder { app.dialog().file().blocking_pick_folder().map(|p| vec![p]) } else { d.blocking_pick_files() };
        let paths: Vec<std::path::PathBuf> = picked.unwrap_or_default().into_iter().filter_map(|p| p.into_path().ok()).collect();
        if paths.is_empty() { return Ok(serde_json::json!({ "added": [], "already": [], "refused": [], "cancelled": true })); }
        lib_add(&app, &id, &paths)
    }).await.map_err(|e| e.to_string())?
}

/// LIB-U8 (dropped files) and LIB-U11 ("add these to my crane manuals" → Add): the chips waiting in the type box.
#[tauri::command]
async fn library_add_chips(app: tauri::AppHandle, id: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let chips = app.state::<attach::AttachDesk>().take();
        let paths: Vec<std::path::PathBuf> = chips.iter().flat_map(|c| c.paths.iter().map(std::path::PathBuf::from)).collect();
        lib_add(&app, &id, &paths)
    }).await.map_err(|e| e.to_string())?
}

/// LIB-U10: Remove… (the screen asked first): out of the library only; the file is never touched.
#[tauri::command]
async fn library_remove(app: tauri::AppHandle, id: String, book: i64) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || lib_desk(&app)?.remove(&id, book)).await.map_err(|e| e.to_string())?
}

/// LIB-U9: "Watch its folder" (off until Ali switches it on).
#[tauri::command]
async fn library_watch(app: tauri::AppHandle, id: String, on: bool) -> Result<library_desk::LibView, String> {
    tauri::async_runtime::spawn_blocking(move || { let d = lib_desk(&app)?; let l = d.set_watch(&id, on)?; Ok(d.view(&l)) }).await.map_err(|e| e.to_string())?
}

/// LIB-U9: look in a watched folder now: new books are added; books taken out are listed for Ali's yes.
#[tauri::command]
async fn library_scan(app: tauri::AppHandle, id: String) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let d = lib_desk(&app)?;
        let a = app.clone();
        let lid = id.clone();
        d.scan(&id, &mut |step| { let _ = a.emit("library", serde_json::json!({ "id": lid, "step": step })); })
    }).await.map_err(|e| e.to_string())?
}

/// LIB-U3: the cited page with the sentence marked.
#[tauri::command]
async fn library_page(app: tauri::AppHandle, id: String, book: i64, page: String, mark: String) -> Result<library_desk::PageView, String> {
    tauri::async_runtime::spawn_blocking(move || lib_desk(&app)?.page(&id, book, &page, &mark)).await.map_err(|e| e.to_string())?
}

/// LIB-U1: Ali's 📚 button / Change: this library for this chat (None = the AI picks).
#[tauri::command]
fn library_choose(chat: tauri::State<'_, chat::ChatDesk>, id: Option<String>) { chat.choose_library(id); }

#[tauri::command]
fn library_choice(chat: tauri::State<'_, chat::ChatDesk>) -> Option<String> { chat.library_choice() }

pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(feature = "tester")]
    let builder = builder.register_uri_scheme_protocol("tester", |ctx, req| {
        let root = ctx
            .app_handle()
            .path()
            .app_data_dir()
            .map(|d| d.join("tester"))
            .unwrap_or_default();
        serve_tester(&root, req.uri().path())
    });
    builder
        // Opening the app again (Start menu, shortcut) just brings the running window forward.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app)
        }))
        // DOC-U5 (U1): Windows' own file / folder picker, used from Rust only (the screens get no file access)
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        // Ali's K1 + Q1: Ctrl+Alt+Space from any program opens the small ask box
        .plugin(shortcut_app::plugin())
        // DOC-U5 (U2): files or folders dropped on the window become chips (paths stay in Rust)
        .on_window_event(|w, e| {
            shortcut_app::on_window_event(w, e);
            // S1: closing the window keeps the app running by the clock, so the shortcut still works
            // (the icon's menu has "Quit Super App")
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                if w.label() == "main" {
                    api.prevent_close();
                    let _ = w.hide();
                }
            }
            if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = e {
                let app = w.app_handle().clone();
                let paths = paths.clone();
                // SK-U6 "Drop here": while the Skills screen is open, a drop is a skill to check (not a chat file)
                if app.state::<SkillDrop>().on.load(std::sync::atomic::Ordering::SeqCst) {
                    tauri::async_runtime::spawn_blocking(move || {
                        let Some(p) = paths.first().cloned() else { return };
                        let r = skills_store::unpack_path(&p).map_err(|e| e.code()).and_then(|u| app.state::<chat::ChatDesk>().skills.as_ref().map(|s| s.check(&u)).ok_or_else(|| "disk".to_string()));
                        *app.state::<SkillDrop>().path.lock().unwrap() = r.is_ok().then_some(p);
                        let _ = app.emit("skills_drop", match r { Ok(c) => serde_json::json!({ "check": c }), Err(e) => serde_json::json!({ "err": e }) });
                    });
                    return;
                }
                tauri::async_runtime::spawn_blocking(move || {
                    let (added, skipped) = app.state::<attach::AttachDesk>().add(&paths);
                    let _ = app.emit("attach", AttachOut { added, skipped, pending: app.state::<attach::AttachDesk>().pending() }.clean());
                });
            }
        })
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![BACKGROUND_FLAG]),
        ))
        .setup(|app| {
            // Start with Windows: switched on once, on the first run. After that the user's choice is kept
            // (a later Settings screen; until then Windows' own Startup apps list).
            if let Ok(dir) = app.path().app_data_dir() {
                let marker = dir.join("autostart_set_once");
                if !marker.exists() {
                    use tauri_plugin_autostart::ManagerExt;
                    if app.autolaunch().enable().is_ok() {
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = std::fs::write(&marker, b"1");
                    }
                }
            }
            if !std::env::args().any(|a| a == BACKGROUND_FLAG) {
                show_main(app.handle());
            }
            let data = app.path().app_data_dir().ok();
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.to_path_buf()));
            let program = find_server(
                std::env::var("SUPERAPP_LLAMA_SERVER").ok(),
                data.as_deref(),
                exe_dir.as_deref(),
            );
            let extra: Vec<String> = std::env::var("SUPERAPP_LLAMA_ARGS")
                .unwrap_or_default()
                .split_whitespace()
                .map(String::from)
                .collect();
            // B3: plan with the GPU memory Windows reports (64 GB now: the brain and Jais take turns;
            // 96 GB later: both stay loaded), not a fixed number.
            let budget = superapp_engine::hardware::engine_budget_mb(
                std::env::var("SUPERAPP_BUDGET_GB").ok().and_then(|v| v.trim().parse::<u64>().ok()),
                superapp_engine::hardware::gpu_mb(),
            );
            let mut host = EngineHost::new(program, extra, budget);
            // Models live in the app's own folder (everything inside the app). SUPERAPP_MODELS_DIR is for development.
            host.models_dir = std::env::var("SUPERAPP_MODELS_DIR")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .map(std::path::PathBuf::from)
                // IN3: the drive Ali picked in the wizard (saved in the app's folder), else the app's own folder
                .or_else(|| data.as_ref().and_then(|d| models_place::load(d)))
                .or_else(|| data.as_ref().map(|d| d.join("models")));
            host.pinned = std::env::var("SUPERAPP_PINNED")
                .unwrap_or_default()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            // The model list is built into the app and checked by tests; if it ever failed to read, the screen shows an empty list.
            let catalog = superapp_engine::catalog::parse(superapp_engine::catalog::TEAM_P)
                .unwrap_or_default();
            host.catalog = catalog.clone();
            if host.pinned.is_empty() {
                host.pinned = catalog
                    .iter()
                    .filter(|m| m.pinned)
                    .map(|m| m.id.clone())
                    .collect();
            }
            // Downloads sit next to the models folder (same disk), so moving a finished model in is one rename.
            let models_dir = host
                .models_dir
                .clone()
                .unwrap_or_else(|| std::path::PathBuf::from("models"));
            let downloads_dir = models_dir.with_file_name("downloads");
            // Chats are saved in the app's own folder, on this laptop only.
            let chats_dir = data
                .as_ref()
                .map(|d| d.join("chats"))
                .unwrap_or_else(|| std::path::PathBuf::from("chats"));
            // Internet settings (On/Off, Ali's own key) sit in the app's folder on this laptop too.
            let web_file = data
                .as_ref()
                .map(|d| d.join("settings").join("internet.json"))
                .unwrap_or_else(|| std::path::PathBuf::from("internet.json"));
            // Saved searches (R6) sit in the app's folder on this laptop too; never sent anywhere.
            let cache = data
                .as_ref()
                .map(|d| Arc::new(superapp_engine::webcache::Cache::open(d.join("web_saved"))));
            // Settings → Dates (calendar, Egypt fixes, Hijri line) sit in the app's folder on this laptop too.
            let dates_file = data
                .as_ref()
                .map(|d| d.join("settings").join("dates.json"))
                .unwrap_or_else(|| std::path::PathBuf::from("dates.json"));
            // What the AI remembers (M-AI) sits in the app's folder on this laptop too.
            let memory_file = data
                .as_ref()
                .map(|d| d.join("memory").join("memory.json"))
                .unwrap_or_else(|| std::path::PathBuf::from("memory.json"));
            // C-AI: the locked code box runs in the app's folder; files Ali allows go to Documents/Super App/Code results.
            let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
            let code = code_tool::find_runner(exe_dir.clone()).map(|runner| code_tool::CodeTool {
                cb: superapp_codebox::CodeBox {
                    python: code_tool::python(),
                    runner,
                    root: data.as_ref().map(|d| d.join("codebox")).unwrap_or_else(|| std::env::temp_dir().join("superapp-codebox")),
                },
                save_dir: app.path().document_dir().map(|d| d.join("Super App").join("Code results")).unwrap_or_else(|_| std::path::PathBuf::from("Code results")),
            });
            let corrections_file = data
                .as_ref()
                .map(|d| d.join("corrections").join("corrections.json"))
                .unwrap_or_else(|| std::path::PathBuf::from("corrections.json"));
            // Ali's skills (K-U1–U5) sit in the app's folder on this laptop too.
            let skills_dir = data
                .as_ref()
                .map(|d| d.join("skills"))
                .unwrap_or_else(|| std::path::PathBuf::from("skills"));
            // Ali's skill library (13 collections from his list, licences checked): added once, switched off
            {
                let lib = [exe_dir.clone().map(|d| d.join("sidecar").join("skills-library")), Some(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("skills-library"))]
                    .into_iter().flatten().find(|p| p.join("library.json").is_file());
                if let Some(lib) = lib { let _ = skills_store::SkillStore::new(skills_dir.clone()).install_library(&lib); }
            }
            // A-U1: "What happened", and the backups (A-U3/U4): Ali's data only, into Documents/Super App/Backups
            let activity_dir = data.as_ref().map(|d| d.join("activity")).unwrap_or_else(|| std::path::PathBuf::from("activity"));
            let docs_dir = app.path().document_dir().map(|d| d.join("Super App")).unwrap_or_else(|_| std::path::PathBuf::from("Super App"));
            if let Some(d) = data.as_ref() {
                let desk = Arc::new(backup_desk::BackupDesk::new(
                    backup_store::Backups { data: d.clone(), templates: docs_dir.join("Templates"), dir: docs_dir.join("Backups") },
                    Some(activity_store::ActivityStore::new(activity_dir.clone())),
                ));
                // the daily timer: checks every 5 minutes (a laptop that was off at 09:15 backs up when the app runs);
                // the 12-month rule for the log (A-U5) is applied at the same time
                let timer = desk.clone();
                let log_dir = activity_dir.clone();
                std::thread::spawn(move || loop {
                    std::thread::sleep(std::time::Duration::from_secs(60));
                    let now = chats::now_ms();
                    timer.tick(now);
                    activity_store::ActivityStore::new(log_dir.clone()).prune(&activity_store::local(now).2);
                    std::thread::sleep(std::time::Duration::from_secs(240));
                });
                app.manage(desk);
            }
            // One chat on the laptop and the phone, like Claude (Ali, 2026-12-08): the chat desk is made from this
            // recipe twice, for the window and for the phone; both use the same chats, memory, libraries and settings.
            let library: Option<Arc<library_desk::LibraryDesk>> = library_desk::find_script(exe_dir.clone()).map(|script| std::sync::Arc::new(library_desk::LibraryDesk::new(
                        code_tool::python(),
                        script,
                        data.as_ref().map(|d| d.join("libraries")).unwrap_or_else(|| std::path::PathBuf::from("libraries")),
                        docs_dir.join("Libraries"),
                    )));
            // X1–X5: Excel from the OneDrive folder on the laptop; one shared choice for every chat desk and the screen
            let excel = Arc::new(excel_folder::ExcelFolder::open(data.as_ref().map(|d| d.join("excel_folder.json"))));
            app.manage(excel.clone());
            // MC1: outside tools through MCP (list in the app's data, keys in Windows Credential Manager)
            let mcp = Arc::new(mcp_desk::McpDesk::open(data.as_ref().map(|d| d.join("mcp.json")), Box::new(mcp_desk::WinKeys), mcp_desk::real_opener()));
            app.manage(mcp.clone());
            // PC control (PC1–PC5, LC4): the plan, the first-time question, one OK through the gate, Stop
            app.manage(Arc::new(pc_desk::PcDesk::open(data.as_ref().map(|d| d.join("pc_control.json")), pc_desk::Disk { root: None }, Box::new(pc_desk::ShellOpener))));
            // PA3: steps waiting for Ali's Yes (phone or laptop)
            let pending = Arc::new(pending_actions::PendingActions::open(data.as_ref().map(|d| d.join("waiting_actions.json"))));
            // DU-U1…U9: the assistant that writes first (Excel, papers, Attune, Gmail, websites), checked every 5 min
            {
                let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(std::path::PathBuf::from);
                let mut folders: Vec<std::path::PathBuf> = excel.folder().into_iter().collect();
                if let Some(h) = &home { for f in ["Documents", "Desktop"] { let p = h.join(f); if p.is_dir() && !folders.contains(&p) { folders.push(p); } } }
                let duet = Arc::new(duet::Duet::open(data.as_ref().map(|d| d.join("assistant.json"))));
                // LC1: Settings → Sites (the app's own browser window; passwords only when Ali asks, kept by Windows)
                app.manage(Arc::new(sites_desk::SitesDesk::open(data.as_ref().map(|d| d.join("sites.json")), gmail_desk::system_secrets())));
                let _ = duet_desk::DESK.set(Arc::new(duet_desk::DuetDesk::new(duet, folders)));
                duet_desk::start(app.handle().clone());
            }
            let recipe: Arc<dyn Fn() -> chat::ChatDesk + Send + Sync> = {
                let excel = excel.clone();
                let app_h = app.handle().clone();
                let mcp = mcp.clone();
                let pending = pending.clone();
                let (chats_dir, activity_dir, web_file, cache, dates_file, skills_dir) = (chats_dir, activity_dir.clone(), web_file, cache, dates_file, skills_dir.clone());
                let (corrections_file, memory_file, code, exe_dir, data, docs_dir) = (corrections_file, memory_file, code, exe_dir.clone(), data.clone(), docs_dir.clone());
                Arc::new(move || {
                    
                chat::ChatDesk::with_store(chats::ChatStore::new(chats_dir.clone()))
                    .with_activity(activity_store::ActivityStore::new(activity_dir.clone()))
                    .with_web(web_turn::WebDesk { settings: web_turn::SettingsStore::open(web_file.clone()), cache: cache.clone(), ..Default::default() })
                    .with_dates(date_turn::DateStore::open(dates_file.clone()))
                    .with_skills(skills_store::SkillStore::new(skills_dir.clone()))
                    // L-U5: Ali's corrections, on this laptop only (and in the backups)
                    .with_corrections(corrections_store::CorrectionStore::new(corrections_file.clone()))
                    // LIB: Ali's libraries: their files in the app's data, the watched folders in Documents/Super App/Libraries
                    .with_library_opt(library.clone())
                    .with_tools(tool_box::ToolBox {
                        // X-AI: the maths helper next to the app (or the source folder while developing)
                        maths: tool_box::MathsHelper::find(std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()))),
                        // Task 28: units, Egypt working days, EGP money, exact (next to the app or the source folder)
                        calc: tool_box::MathsHelper::find_calc(std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()))),
                        // M-AI: what the AI remembers, on this laptop only
                        memory: Some(memory_store::MemoryStore::new(memory_file.clone())),
                        code: code.clone(),
                        // F-AI: files are built next to the app's data, saved in Documents/Super App
                        files: file_tool::find_maker(exe_dir.clone()).map(|maker| {
                            let docs = docs_dir.clone();
                            file_tool::FileTool {
                                python: code_tool::python(),
                                maker,
                                work: data.as_ref().map(|d| d.join("files-work")).unwrap_or_else(|| std::env::temp_dir().join("superapp-files")),
                                templates: docs.join("Templates"),
                                save_dir: docs,
                                // PDF-U1: Microsoft Edge's engine prints PDFs (part of Windows 11)
                                browser: file_tool::find_browser(),
                                fixed: Default::default(),
                                // DS2: the brand kit (logo, colours, names) saved in the app's data
                                brand: data.as_ref().map(|d| d.join("brand")),
                                theme: Default::default(),
                                look: Default::default(),
                                // DOC-U4: LibreOffice (unpacked here after Ali's OK, or the one he has)
                                tools: data.as_ref().map(|d| d.join("tools")),
                            }
                        }),
                        // DOC-U5: Ali's own files, worked on as new copies in Documents/Super App
                        own: file_tool::find_maker(exe_dir.clone()).map(|m| m.with_file_name("own_files.py")).filter(|p| p.is_file()).map(|script| own_tool::OwnTool {
                            python: code_tool::python(),
                            script,
                            save_dir: docs_dir.clone(),
                            given: Default::default(),
                            browser: file_tool::find_browser(),
                            office: data.as_ref().and_then(|d| office::find(&d.join("tools")).map(|(p, _)| p)),
                        }),
                        // DS2: Ali's assistants and brand kit, in the app's data
                        assistants: data.as_ref().map(|d| assistants_store::AssistantStore::new(d.join("assistants"), d.join("brand"))),
                        assistant_edit: Default::default(),
                        excel: Some(excel.clone()),
                        mcp: Some(mcp.clone()),
                        pending: Some(pending.clone()),
                        defer: Default::default(),
                        // LC1/LC2: read a site from Settings → Sites with Ali's own sign-in (reading never asks)
                        sites: Some(Arc::new(sites_desk::AppSites(app_h.clone()))),
                        // DA1: a drafted reply goes only after Ali's Yes, through the Connections gate (AF1: the exact email)
                        send_mail: Some({
                            let app_m = app_h.clone();
                            Arc::new(move |card: &connections::Card| {
                                use support_desk::Mail as _;
                                let conn = app_m.try_state::<connections::ConnDesk>().ok_or("not_ready")?;
                                let gm = app_m.try_state::<Arc<gmail_desk::GmailDesk>>().ok_or("not_ready")?;
                                let today = duet::egypt(duet_desk::now_ms()).0.to_string();
                                {
                                    let mut c = conn.0.lock().unwrap_or_else(|e| e.into_inner());
                                    c.press_send(card).map_err(|e| if e == "sending_off" { "sending is off: allow it in Settings → Connections → Gmail".to_string() } else { e.to_string() })?;
                                    c.take_approval(card, &today).map_err(String::from)?;
                                }
                                gmail_desk::GmailMail { secrets: gm.secrets.clone(), http: Box::new(google::Web) }.send(card)
                            }) as Arc<dyn Fn(&connections::Card) -> Result<(), String> + Send + Sync>
                        }),
                    })
                })
            };
            app.manage(recipe());
            // LC2/LC3: the daily agent's tasks (each at its own time; outward steps wait for Ali's Yes)
            app.manage(Arc::new({
                let mut a = agent_desk::AgentDesk::new(data.as_ref().map(|d| d.join("agent_tasks.json")), recipe.clone(),
                    data.as_ref().map(|d| d.join("settings").join("dates.json")).unwrap_or_else(|| std::path::PathBuf::from("dates.json")));
                a.pending = Some(pending.clone());
                a
            }));
            agent_desk::start(app.handle().clone());
            shortcut_app::setup(app, recipe.clone(), data.clone());
            // Connections (Ali's OK U1–U9): which apps are connected, reading only or sending (always asks)
            let secrets = gmail_desk::system_secrets();
            app.manage(connections::ConnDesk::start_with(data.as_ref().map(|d| d.join("connections.json")), Box::new(gmail_desk::GoogleKeys(secrets.clone()))));
            app.manage(Arc::new(gmail_desk::GmailDesk::new(data.clone().unwrap_or_default(), secrets)));
            // Files organizer (OR1–OR4, LC8): organizer.py moves, undoes, finds exact copies, uses the Recycle Bin
            if let Some(script) = organize_desk::find_script(exe_dir.clone()) {
                let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(std::path::PathBuf::from).unwrap_or_default();
                app.manage(std::sync::Arc::new(organize_desk::OrganizeDesk { python: code_tool::python(), script, logs: data.clone().unwrap_or_default().join("organizer"), home, app_data: data.clone().unwrap_or_default() }));
            }
            app.manage(studio::StudioDesk { dir: data.clone().unwrap_or_default().join("studio"), docs: docs_dir.clone() });
            // Learn (LN-U1–U6): cards and lessons in the app's folder, checked by learn_app.py
            if let Some(script) = learn_desk::find_script(exe_dir.clone()) {
                app.manage(learn_desk::LearnDesk { python: code_tool::python(), script, dir: data.clone().unwrap_or_default().join("learn") });
            }
            // Food (FO1–FO3): food.json in the app's folder; numbers by food_app.py
            if let Some(script) = food_desk::find_script(exe_dir.clone()) {
                app.manage(food_desk::FoodDesk { python: code_tool::python(), script, file: data.clone().unwrap_or_default().join("food.json") });
            }
            // Idea inbox (IB1, IB2): ideas.json + ideas/photos in the app's folder
            app.manage(video_desk::VideoDesk::default());
            // QA2 Attune tests: the runner next to the app (or the source folder while developing)
            {
                let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
                let script = [exe_dir.map(|d| d.join("sidecar").join("attune_test").join("attune_test_app.py")),
                              Some(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("attune_test").join("attune_test_app.py"))]
                    .into_iter().flatten().find(|p| p.is_file()).unwrap_or_default();
                app.manage(Arc::new(attune_test_desk::AttuneTestDesk::new(code_tool::python(), script, data.clone().unwrap_or_default())));
            }
            app.manage(ideas_desk::IdeasDesk { dir: data.clone().unwrap_or_default(), lock: std::sync::Mutex::new(()) });
            app.manage(Arc::new(self_desk::SelfDesk { dir: data.clone().unwrap_or_default(), lock: std::sync::Mutex::new(()), busy: std::sync::Mutex::new(None) }));
            // Automations (AU-U1–U5): rules in the app's folder; time rules and reminders checked every minute
            if let Some(script) = auto_desk::find_script(exe_dir.clone()) {
                app.manage(auto_desk::AutoDesk { python: code_tool::python(), script, file: data.clone().unwrap_or_default().join("automations.json"), lock: std::sync::Mutex::new(()), docs: docs_dir.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| docs_dir.clone()) });
                auto_desk::start_ticker(app.handle().clone());
            }
            // the Attune link (Ali's AT-U1…U6): rules, ask cards, what waits for the phone to pull
            app.manage(attune_link::AttuneDesk::open(data.as_ref().map(|d| d.join("attune.json"))));
            // Attune's questions answered by the laptop's model, one at a time, only while the engine is idle
            let bell = local_model::Bell::default();
            app.manage(attune_link::AnswerBell(bell.clone()));
            attune_link::start_answerer(app.handle().clone(), bell);
            // the support helper (Ali's SU-U1…U5): the board's state stays in the app's folder; Gmail only through Connections
            if let Some(script) = support_desk::find_board(exe_dir.clone()) {
                app.manage(support_desk::SupportDesk(support_desk::Support::new(code_tool::python(), script, data.as_ref().map(|d| d.join("support.json")))));
                // drafts by the laptop's model: one card at a time, only while the engine is idle; never sent by themselves
                let bell = local_model::Bell::default();
                app.manage(support_desk::DraftBell(bell.clone()));
                support_desk::start_drafter(app.handle().clone(), bell);
            }
            {
                // the phone's chats, voice notes (→ the Transcriber) and offline copy (chats + chosen libraries)
                let pc = phone_app::PhoneChat::new(recipe.clone(), data.as_ref().map(|d| d.join("phone").join("asked.json")));
                let pc = match &data {
                    Some(d) => pc.with_extras(Arc::new(phone_app::AppExtras { app: app.handle().clone() }), d.join("phone").join("voice")),
                    None => pc,
                };
                app.manage(pc);
            }
            // LIB-U9: watched folders, looked at every minute while the app runs (only libraries Ali switched on):
            // new books are added by themselves; books taken out are only reported (the screen asks Ali first)
            {
                let h = app.handle().clone();
                std::thread::spawn(move || loop {
                    std::thread::sleep(std::time::Duration::from_secs(60));
                    let Some(d) = h.state::<chat::ChatDesk>().library.clone() else { break };
                    for l in d.list().into_iter().filter(|l| l.watch) {
                        let (a, lid) = (h.clone(), l.id.clone());
                        if let Ok(r) = d.scan(&l.id, &mut |step| { let _ = a.emit("library", serde_json::json!({ "id": lid, "step": step })); }) {
                            let added = r["added"].as_array().map(|x| x.len()).unwrap_or(0);
                            let gone = r["gone"].as_array().map(|x| x.len()).unwrap_or(0);
                            if added + gone > 0 { let _ = h.emit("library", serde_json::json!({ "id": l.id, "watched": r })); }
                        }
                    }
                });
            }
            // DOC-U5: the files and folders Ali gives the chat (📎, drop, recent); PDF pages counted by own_files.py
            let mut attach = attach::AttachDesk::new(docs_dir.clone(), data.as_ref().map(|d| d.join("recent_files.json")));
            if let Some(script) = file_tool::find_maker(exe_dir.clone()).map(|m| m.with_file_name("own_files.py")).filter(|p| p.is_file()) {
                let python = code_tool::python();
                attach.counter = Some(Box::new(move |pdfs: &[String]| {
                    let mut cmd = code_tool::py_cmd(&python);
                    cmd.arg(&script).arg(std::env::temp_dir());
                    let r = file_tool::run_json(cmd, &serde_json::json!({ "op": "count", "files": pdfs }).to_string(), std::time::Duration::from_secs(60)).unwrap_or_default();
                    r["files"].as_array().into_iter().flatten().map(|f| f["pages"].as_u64().unwrap_or(0) as u32).collect()
                }));
            }
            app.manage(attach);
            app.manage(SkillDrop::default());
            // DOC-U4: LibreOffice for Word page pictures, unpacked into <data>/tools only after Ali's OK
            app.manage(office::OfficeDesk::new(
                data.as_ref().map(|d| d.join("tools")).unwrap_or_else(|| std::env::temp_dir().join("superapp-tools")),
                Arc::new(superapp_engine::download::Web::default()),
            ));
            app.manage(MeaningDesk(ModelsDesk::new(
                vec![superapp_engine::meaning::model()],
                downloads_dir.clone(),
                models_dir.clone(),
                Arc::new(superapp_engine::download::Web::default()),
            )));
            // TR-U1: the speech model's own small list (never chosen to chat)
            app.manage(transcriber_app::SpeechDesk(ModelsDesk::new(
                vec![superapp_engine::speech::model()],
                downloads_dir.clone(),
                models_dir.clone(),
                Arc::new(superapp_engine::download::Web::default()),
            )));
            // JS3: Jais-ASR's own small list (its download asks first, U4) and its engine (started only when needed)
            app.manage(transcriber_app::JaisDesk(ModelsDesk::new(
                vec![superapp_engine::speech::jais()],
                downloads_dir.clone(),
                models_dir.clone(),
                Arc::new(superapp_engine::download::Web::default()),
            )));
            app.manage(Arc::new(jais_engine::JaisEngine::new(
                jais_engine::find_exe(exe_dir.as_deref()),
                Some(models_dir.clone()),
                data.as_ref().map(|d| d.join("settings").join("speech.json")),
            )));
            pdf_app::manage(app, exe_dir.clone(), data.as_deref(), &docs_dir);
            // OCR-U4/U5: the scanned-page reader (asked first), in the app's data
            ocr_app::manage(app, data.as_deref());
            // U1, U3, U4: the phone link (off until Ali presses "Turn on phone link")
            phone_app::manage(app, data.as_deref());
            // TR: the Transcriber: recordings in the app's data, saved files in Documents/Super App/Transcripts
            if let Some(script) = transcriber_desk::find_script(exe_dir.clone()) {
                app.manage(Arc::new(transcriber_desk::TranscriberDesk::new(
                    code_tool::python(),
                    script.clone(),
                    data.as_ref().map(|d| d.join("transcripts")).unwrap_or_else(|| std::path::PathBuf::from("transcripts")),
                    docs_dir.join("Transcripts"),
                )));
                // TR-U6: the speaker pack (asked first on the screen), in the app's data
                if let Ok((files, parts)) = speaker_pack::from_catalog(speaker_pack::CATALOG) {
                    app.manage(Arc::new(speaker_pack::SpeakerPack::new(
                        data.as_ref().map(|d| d.join("packs").join("speakers")).unwrap_or_else(|| std::path::PathBuf::from("packs/speakers")),
                        files, parts, code_tool::python(), script.with_file_name("speakers.py"),
                    )));
                }
                // TR-U8–U10: chat exports, read by chat_export.py (next to transcribe.py)
                app.manage(Arc::new(chat_exports::ExportDesk::new(
                    code_tool::python(),
                    script.with_file_name("chat_export.py"),
                    data.as_ref().map(|d| d.join("chat_exports")).unwrap_or_else(|| std::path::PathBuf::from("chat_exports")),
                )));
                transcriber_app::start_worker(app.handle().clone());
            }
            app.manage(old_copies::OldCopies::new(
                superapp_engine::catalog::old_dir(&models_dir),
                Box::new(old_copies::SystemBin),
            ));
            app.manage(ModelsDesk::new(
                catalog,
                downloads_dir,
                models_dir,
                Arc::new(superapp_engine::download::Web::default()),
            ));
            // T1: the tester folder; with checked screens in use, the window opens them (tester build only)
            let tester_root = data
                .as_ref()
                .map(|d| d.join("tester"))
                .unwrap_or_else(|| std::path::PathBuf::from("tester"));
            let tdesk = tester_desk::TesterDesk::new(
                tester_root,
                Box::new(tester_desk::WinStore),
                Arc::new(tester_desk::RealNet),
                tester_desk::public_key(),
                tester_desk::ENABLED,
            );
            if tdesk.info().active.is_some() {
                open_screens(app.handle(), true);
            }
            app.manage(tdesk);
            // S: the strength tests' own desk (maths + code tools only, its own work folders, no internet)
            let strength_file = data.as_ref().map(|d| d.join("strength").join("strength.json")).unwrap_or_else(|| std::path::PathBuf::from("strength.json"));
            let work = data.as_ref().map(|d| d.join("strength-work")).unwrap_or_else(|| std::env::temp_dir().join("superapp-strength"));
            let sandbox = chat::ChatDesk::default().with_tools(tool_box::ToolBox {
                maths: tool_box::MathsHelper::find(exe_dir.clone()),
                code: code_tool::find_runner(exe_dir.clone()).map(|runner| code_tool::CodeTool {
                    cb: superapp_codebox::CodeBox { python: code_tool::python(), runner, root: work.join("codebox") },
                    save_dir: work.join("results"),
                }),
                ..Default::default()
            });
            let wizard_file = data.as_ref().map(|d| d.join("settings").join("wizard.json")).unwrap_or_else(|| std::path::PathBuf::from("wizard.json"));
            app.manage(WizardDesk { store: wizard::WizardStore::new(wizard_file), queue: Default::default(), stop: Default::default() });
            app.manage(StrengthDesk { store: Arc::new(strength_store::StrengthStore::new(strength_file)), sandbox: Arc::new(sandbox) });
            host.log_path = data.as_ref().map(|d| d.join("logs").join("engine.log"));
            host.start();
            app.manage(host);
            // L-U4: after an update (a new app version or other models), every correction is asked again once,
            // in a quiet moment when the engine is ready and no chat is answering; the screen shows the result.
            let h = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(120));
                let (host, desk, chat) = (h.state::<EngineHost>(), h.state::<ModelsDesk>(), h.state::<chat::ChatDesk>());
                let Some(s) = chat.corrections.as_ref() else { return };
                if host.port().is_none() || host.status().state != "ready" { continue; }
                let with = corrections_with(&host);
                if s.checked_with() == with { continue; }
                if !s.list().iter().any(|c| c.on) { continue; }
                let r = s.recheck(&with, chats::now_ms(), &mut |c, note| chat.quick_answer(&host, &desk, &c.question, note.as_deref()).map(|a| (a, vec![])));
                // a chat was answering (nothing could be asked): forget the stamp, try again later
                if let Ok((0, 0, n)) = r { if n > 0 { let _ = s.clear_checked_with(); } }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            old_copies_view,
            old_copies_free,
            library_list,
            library_new,
            library_books,
            library_pick,
            library_add_chips,
            library_remove,
            library_watch,
            library_scan,
            pdf_read_ink,
            phone_app::phone_view,
            shortcut_app::shortcut_view,
            connections::connections_view,
            excel_folder::excel_view,
            excel_folder::excel_choose,
            excel_folder::excel_open,
            studio::studio_list, studio::studio_save, studio::studio_load, studio::studio_export, studio::studio_ask, studio::studio_materials, studio::studio_materials_save, studio::studio_export_image, learn_desk::learn, learn_desk::learn_ask, learn_desk::learn_read_photo, auto_desk::automations, auto_desk::auto_ask, ideas_desk::ideas_list, ideas_desk::ideas_add, ideas_desk::ideas_tags, ideas_desk::ideas_delete, ideas_desk::ideas_photo, ideas_desk::ideas_task, ideas_desk::ideas_suggest, food_desk::food, food_desk::food_ask, food_desk::food_look, screen_desk::screen_picture, screen_desk::screen_ask, screen_desk::screen_find, screen_desk::screen_again, screen_desk::screen_close, screen_desk::screen_start, mcp_desk::mcp_view, mcp_desk::mcp_add, mcp_desk::mcp_mode, mcp_desk::mcp_refresh, mcp_desk::mcp_remove, mcp_desk::mcp_stop, organize_desk::organize, organize_desk::organize_ask, organize_desk::organize_places, organize_desk::files_rows, organize_desk::files_set, pending_actions::actions_list, pending_actions::actions_answer, duet_desk::duet_view, duet_desk::duet_answer, duet_desk::duet_set, duet_desk::duet_rule, duet_desk::duet_add_rule, duet_desk::duet_toast, sites_desk::sites_view, sites_desk::sites_add, sites_desk::sites_watch, sites_desk::sites_remove, sites_desk::sites_save_password, sites_desk::sites_forget_password, sites_desk::sites_open, sites_desk::sites_fill, sites_desk::sites_check, agent_desk::tasks_view, agent_desk::tasks_save, agent_desk::tasks_switch, agent_desk::tasks_delete, agent_desk::tasks_run_now, agent_desk::tasks_archive, agent_desk::tasks_complete, agent_desk::tasks_pause_all, self_desk::changes_view, self_desk::changes_source, self_desk::change_ask, self_desk::change_ok_plan, self_desk::change_ok, self_desk::change_back, self_desk::change_drop, self_desk::changes_tools, self_desk::changes_install_tool, self_desk::changes_clone, self_desk::change_make_app, self_desk::change_install_app, attune_test_desk::at_view, attune_test_desk::at_write, attune_test_desk::at_check, attune_test_desk::at_save, attune_test_desk::at_delete, attune_test_desk::at_settings, attune_test_desk::at_run, attune_test_desk::at_answer, attune_test_desk::at_stop, attune_test_desk::at_shot, attune_test_desk::at_devices, attune_test_desk::at_adb_get, video_desk::video_pick, video_desk::video_source, video_desk::video_transcribe, video_desk::video_plan, video_desk::video_check, video_desk::video_save, video_desk::video_logo, video_desk::video_music_pick, pc_desk::pc_plan, pc_desk::pc_permit, pc_desk::pc_ok, pc_desk::pc_run, pc_desk::pc_job, pc_desk::pc_answer, pc_desk::pc_stop, pc_desk::pc_allowed, pc_desk::pc_forget,
            gmail_desk::gmail_view, gmail_desk::gmail_tick, gmail_desk::gmail_open, gmail_desk::gmail_save_client, gmail_desk::gmail_connect,
            connections::connections_sending,
            connections::connections_disconnect,
            support_desk::support_view,
            support_desk::support_fetch,
            support_desk::support_decide,
            support_desk::support_move,
            support_desk::support_open,
            support_desk::support_draft,
            support_desk::support_stop,
            support_desk::support_approve,
            attune_link::attune_view,
            attune_link::attune_rules,
            attune_link::attune_answer,
            shortcut_app::shortcut_set,
            shortcut_app::shortcut_on,
            shortcut_app::shortcut_retry,
            shortcut_app::ask_send,
            shortcut_app::ask_hide,
            shortcut_app::ask_open_in_app,
            phone_app::phone_on,
            phone_app::phone_pair,
            phone_app::phone_cancel,
            phone_app::phone_answer,
            phone_app::phone_remove,
            phone_app::phone_keep_view,
            phone_app::phone_keep_set,
            phone_app::phone_arrived,
            phone_app::phone_arrived_open, phone_app::phone_arrived_pdf, phone_app::phone_arrived_ask,
            phone_app::phone_arrived_library,
            phone_app::phone_arrived_save,
            ocr_app::ocr_view,
            ocr_app::ocr_download,
            ocr_app::ocr_pause_download,
            ocr_app::ocr_remove,
            ocr_app::ocr_read,
            ocr_app::ocr_pause,
            ocr_app::ocr_now,
            library_page,
            library_choose,
            library_choice,
            engine_status,
            engine_try_again,
            models_list,
            model_load,
            model_unload,
            catalog_view,
            model_download,
            model_download_pause,
            model_pick,
            chat_send,
            attach_pick,
            attach_pending,
            attach_remove,
            attach_recent,
            attach_add_recent,
            chat_stop,
            chat_clear,
            chat_list,
            chat_open,
            chat_current,
            chat_trash,
            chat_rename,
            chat_move,
            web_settings,
            web_set_auto,
            dates_view,
            dates_set_calc,
            dates_set_line,
            dates_set_fix,
            dates_plan_fix,
            dates_use_egypt,
            web_saved_info,
            web_saved_trash,
            meaning_view,
            meaning_download,
            meaning_download_pause,
            pdf_app::pdf_pick,
            pdf_app::pdf_call,
            pdf_app::pdf_open_made,
            pdf_app::pdf_to_chat, pdf_app::pdf_notes_to_library,
            transcriber_app::transcriber_list,
            transcriber_app::transcriber_get,
            transcriber_app::transcriber_pick,
            transcriber_app::transcriber_add_chips,
            transcriber_app::transcriber_record,
            transcriber_app::transcriber_source,
            transcriber_app::transcriber_put_sound,
            transcriber_app::transcriber_sound,
            transcriber_app::transcriber_remove,
            transcriber_app::chatx_list,
            transcriber_app::chatx_get,
            transcriber_app::chatx_open,
            transcriber_app::chatx_folder,
            transcriber_app::chatx_transcribe,
            transcriber_app::chatx_check,
            transcriber_app::chatx_save,
            transcriber_app::chatx_remove,
            transcriber_app::chatx_sound,
            transcriber_app::speakers_view,
            transcriber_app::speakers_download,
            transcriber_app::speakers_pause,
            transcriber_app::transcriber_name,
            transcriber_app::transcriber_tab,
            transcriber_app::chatx_tab,
            transcriber_app::transcriber_stop,
            transcriber_app::transcriber_retry,
            transcriber_app::transcriber_rename,
            transcriber_app::transcriber_save,
            transcriber_app::transcriber_to_library,
            transcriber_app::speech_view,
            transcriber_app::jais_model_view,
            transcriber_app::jais_download,
            transcriber_app::jais_download_pause,
            jais_engine::jais_view,
            jais_engine::jais_always_qwen,
            transcriber_app::speech_download,
            transcriber_app::speech_download_pause,
            tester_info,
            tester_set_key,
            tester_remove_key,
            tester_check,
            tester_use,
            tester_back,
            skills_list,
            skills_read,
            skills_set_on,
            skills_remove,
            skills_import,
            skills_save_made,
            skills_export,
            skills_import_folder,
            skills_check,
            skills_check_made,
            skills_text,
            skills_set_group,
            skills_used_in,
            skills_skip_once,
            skills_export_folder,
            skills_drop_here,
            skills_import_dropped,
            memory_undo, maths_run, file_open, memory_list, memory_add, memory_edit, memory_delete, memory_restore, memory_empty_trash, corrections_list, correction_add, correction_edit, correction_on, correction_delete, correction_restore, corrections_recheck, strength_view, strength_run, strength_stop, wizard_view, wizard_save, wizard_download, wizard_pause, wizard_places, wizard_set_place, activity_list, backups_list, backup_now, backup_restore,
            code_answer,
            assistants_list, assistant_add, assistant_update, assistant_set_on, assistant_delete, assistant_restore,
            brand_get, brand_set, brand_logo_set, brand_logo_get, brand_logo_remove, assistant_choose, assistant_answer, assistant_card_edit, looks_answer, office_status, office_offer, office_get, office_cancel
        ])
        .build(tauri::generate_context!())
        .expect("error while building the app")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                app.state::<EngineHost>().shutdown();
            }
        });
}
