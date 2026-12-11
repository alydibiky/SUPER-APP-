//! Ali's K1 + Q1 (OK S1–S9) on Windows: the shortcut (global-shortcut plugin), the small ask box window, the icon
//! by the clock and the commands the screens use. The rules themselves are in `shortcut.rs` and `ask_box.rs`.

use std::sync::{Arc, Mutex};

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::ask_box::AskBox;
use crate::shortcut::{Keys, Registrar, ShortcutDesk, ShortcutView};

pub const ASK: &str = "ask";
/// The screen helper's keys (SC1).
pub const SCREEN_KEYS: &str = "ctrl+shift+space";
/// PC4: PC control stops at once on Ctrl+Alt+Backspace.
pub const STOP_KEYS: &str = "ctrl+alt+backspace";

/// The real Registrar: Windows' global shortcut. Err = another program already holds the keys.
struct Plugin(AppHandle);
impl Registrar for Plugin {
    fn register(&self, keys: &Keys) -> Result<(), String> {
        self.0.global_shortcut().register(keys.plugin().as_str()).map_err(|e| e.to_string())
    }
    fn unregister(&self, keys: &Keys) {
        let _ = self.0.global_shortcut().unregister(keys.plugin().as_str());
    }
}

/// The plugin, with one handler: any press of the app's keys opens or hides the ask box.
pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, sc, ev| {
            if ev.state == ShortcutState::Pressed {
                // SC1: Ctrl+Shift+Space = the screen helper; any other of the app's keys = the ask box
                if SCREEN_KEYS.parse::<tauri_plugin_global_shortcut::Shortcut>().ok().as_ref() == Some(sc) { crate::screen_desk::start(app); }
                else if STOP_KEYS.parse::<tauri_plugin_global_shortcut::Shortcut>().ok().as_ref() == Some(sc) { use tauri::Manager; if let Some(d) = app.try_state::<std::sync::Arc<crate::pc_desk::PcDesk>>() { d.press_stop(); } }
                else { toggle(app); }
            }
        })
        .build()
}

/// The tray menu's first line changes with the keys and their state.
struct TrayLine(Mutex<Option<MenuItem<tauri::Wry>>>);

/// Called once from setup: the ask box window (hidden), its chat desk, the shortcut and the icon by the clock.
pub fn setup(app: &tauri::App, recipe: Arc<dyn Fn() -> crate::chat::ChatDesk + Send + Sync>, data: Option<std::path::PathBuf>) {
    app.manage(AskBox::new(recipe));
    let _ = WebviewWindowBuilder::new(app, ASK, WebviewUrl::App("index.html".into()))
        .title("Super App · Ask")
        .inner_size(600.0, 440.0)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .center()
        .visible(false)
        .build();
    // SC1/SC2: the screen helper's window (hidden; full screen when Ctrl+Shift+Space is pressed) and its keys
    app.manage(crate::screen_desk::Shot::default());
    let _ = WebviewWindowBuilder::new(app, crate::screen_desk::WINDOW, WebviewUrl::App("index.html".into()))
        .title("Super App · Screen helper").decorations(false).always_on_top(true).skip_taskbar(true).maximized(true).visible(false).build();
    // PC4: the red Stop that stays on top of every app while PC control works (shown only during a job)
    let _ = WebviewWindowBuilder::new(app, crate::pc_desk::STOP_WINDOW, WebviewUrl::App("index.html".into()))
        .title("Super App · Stop").decorations(false).always_on_top(true).skip_taskbar(true).resizable(false).inner_size(150.0, 56.0).position(16.0, 16.0).visible(false).build();
    let _ = app.global_shortcut().register(SCREEN_KEYS);
    let _ = app.global_shortcut().register(STOP_KEYS);
    let desk = ShortcutDesk::start(data.map(|d| d.join("shortcut.json")), Box::new(Plugin(app.handle().clone())));
    app.manage(desk);
    app.manage(TrayLine(Mutex::new(None)));
    if let Err(e) = tray(app) {
        eprintln!("tray icon: {e}");
    }
    refresh_tray(app.handle());
}

fn tray(app: &tauri::App) -> tauri::Result<()> {
    let line = MenuItem::with_id(app, "ask", "Ask…", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[
        &MenuItem::with_id(app, "open", "Open Super App", true, None::<&str>)?,
        &line,
        &MenuItem::with_id(app, "keys", "Shortcut settings…", true, None::<&str>)?,
        &PredefinedMenuItem::separator(app)?,
        &MenuItem::with_id(app, "quit", "Quit Super App", true, None::<&str>)?,
    ])?;
    *app.state::<TrayLine>().0.lock().unwrap() = Some(line);
    let mut b = TrayIconBuilder::with_id("main").tooltip("Super App").menu(&menu).show_menu_on_left_click(false);
    if let Some(icon) = app.default_window_icon() {
        b = b.icon(icon.clone());
    }
    b.on_menu_event(|app, ev| match ev.id().as_ref() {
        "open" => crate::show_main(app),
        "ask" => toggle(app),
        "keys" => {
            crate::show_main(app);
            let _ = app.emit_to("main", "open_settings", "shortcuts");
        }
        "quit" => app.exit(0),
        _ => {}
    })
    .on_tray_icon_event(|t, ev| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
            crate::show_main(t.app_handle());
        }
    })
    .build(app)?;
    Ok(())
}

/// S7: the note by the clock. Working: "Ask: Ctrl+Alt+Space"; held by another program: a warning.
fn refresh_tray(app: &AppHandle) {
    let v = app.state::<ShortcutDesk>().view();
    let (tip, line) = tray_text(&v);
    if let Some(t) = app.tray_by_id("main") {
        let _ = t.set_tooltip(Some(tip));
    }
    if let Some(l) = app.state::<TrayLine>().0.lock().unwrap().as_ref() {
        let _ = l.set_text(line);
    }
}

/// The tooltip and the menu line for a state (English interface; the screen has the same words).
pub fn tray_text(v: &ShortcutView) -> (String, String) {
    match v.state.as_str() {
        "free" => (format!("Super App · Ask: {}", v.keys), format!("Ask…  ({})", v.keys)),
        "taken" => (
            format!("Super App · ⚠ {} is used by another program: choose other keys in Settings", v.keys),
            "Ask…  (⚠ keys taken)".into(),
        ),
        _ => ("Super App".into(), "Ask…".into()),
    }
}

/// The shortcut was pressed (or the tray's "Ask…"): open the box over whatever is in front, or hide it again.
pub fn toggle(app: &AppHandle) {
    let Some(w) = app.get_webview_window(ASK) else { return };
    if w.is_visible().unwrap_or(false) {
        let _ = w.hide();
        return;
    }
    app.state::<AskBox>().opened();
    let _ = w.center();
    let _ = w.show();
    let _ = w.set_focus();
    let _ = app.emit_to(ASK, "ask_open", ());
}

/// Window events for the box: clicking outside it hides it (S4).
pub fn on_window_event(w: &tauri::Window, e: &tauri::WindowEvent) {
    if w.label() == ASK {
        if let tauri::WindowEvent::Focused(false) = e {
            let _ = w.hide();
        }
    }
}

// ---------- commands ----------

#[tauri::command]
pub fn shortcut_view(desk: tauri::State<'_, ShortcutDesk>) -> ShortcutView {
    desk.view()
}

/// "Change…": Err(code) = empty | unknown | no_key | two_keys | no_modifier | windows_uses | apps_use | taken.
#[tauri::command]
pub fn shortcut_set(app: AppHandle, keys: String) -> Result<ShortcutView, String> {
    let r = app.state::<ShortcutDesk>().set_keys(&keys);
    refresh_tray(&app);
    r
}

#[tauri::command]
pub fn shortcut_on(app: AppHandle, on: bool) -> ShortcutView {
    let v = app.state::<ShortcutDesk>().set_on(on);
    refresh_tray(&app);
    v
}

#[tauri::command]
pub fn shortcut_retry(app: AppHandle) -> ShortcutView {
    let v = app.state::<ShortcutDesk>().retry();
    refresh_tray(&app);
    v
}

/// One question from the box. The answer comes word by word as "ask" events to the box only (the main window's
/// chat is not touched); returns the chat it was saved in.
#[tauri::command]
pub async fn ask_send(app: AppHandle, text: String, today: Option<String>, clock: Option<String>) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let answer = |desk: &crate::chat::ChatDesk, text: &str, emit: &mut dyn FnMut(crate::chat::ChatEvent)| {
            if app.try_state::<crate::StrengthDesk>().is_some_and(|s| s.store.progress.lock().unwrap().is_some()) {
                return emit(crate::chat::ChatEvent::Error { code: "busy_test".into(), detail: String::new() });
            }
            let (host, models) = (app.state::<crate::EngineHost>(), app.state::<crate::ModelsDesk>());
            desk.send_with(&host, &models, text, false, None, None, emit);
        };
        let id = app.state::<AskBox>().ask(&text, today, clock, &answer, &mut |ev| {
            let _ = app.emit_to(ASK, "ask", ev);
        });
        if let Some(id) = &id {
            // the main window's chat list shows the new chat
            let _ = app.emit("chats_changed", serde_json::json!({ "id": id, "from": "ask" }));
        }
        id
    })
    .await
    .ok()
    .flatten()
}

/// Esc in the box.
#[tauri::command]
pub fn ask_hide(app: AppHandle) {
    if let Some(w) = app.get_webview_window(ASK) {
        let _ = w.hide();
    }
}

/// "Open in the app": the box's chat in the main window (S5).
#[tauri::command]
pub fn ask_open_in_app(app: AppHandle) {
    ask_hide(app.clone());
    crate::show_main(&app);
    if let Some(id) = app.state::<AskBox>().chat_id() {
        let _ = app.emit_to("main", "open_chat", id);
    }
}
