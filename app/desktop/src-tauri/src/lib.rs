//! The desktop app's Rust side: starts the engine quietly when the app opens, answers the screen's
//! "how is the engine?" question, and stops the engine cleanly when the app closes.

pub mod host;

use host::{find_server, EngineHost, StatusOut, DEFAULT_BUDGET_MB};
use tauri::Manager;

#[tauri::command]
fn engine_status(host: tauri::State<'_, EngineHost>) -> StatusOut {
    host.status()
}

#[tauri::command]
fn engine_try_again(host: tauri::State<'_, EngineHost>) {
    host.try_again();
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data = app.path().app_data_dir().ok();
            let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
            let program = find_server(std::env::var("SUPERAPP_LLAMA_SERVER").ok(), data.as_deref(), exe_dir.as_deref());
            let extra: Vec<String> = std::env::var("SUPERAPP_LLAMA_ARGS").unwrap_or_default().split_whitespace().map(String::from).collect();
            let budget = std::env::var("SUPERAPP_BUDGET_GB").ok().and_then(|v| v.trim().parse::<u64>().ok()).map_or(DEFAULT_BUDGET_MB, |g| g * 1024);
            let host = EngineHost::new(program, extra, budget);
            host.start();
            app.manage(host);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![engine_status, engine_try_again])
        .build(tauri::generate_context!())
        .expect("error while building the app")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                app.state::<EngineHost>().shutdown();
            }
        });
}
