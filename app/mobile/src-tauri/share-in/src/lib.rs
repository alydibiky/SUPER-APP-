//! "Share › Super App" on Android (helper Task 26). Written for this app because the one ready-made plugin
//! (tauri-plugin-sharetarget 0.1.6) is GPL-2.0, which our rules don't allow.
//!
//! How it works: Android shows "Super App" in the share sheet of WhatsApp, Gallery, Files… for photos and PDFs
//! (intent filters in android/src/main/AndroidManifest.xml). `ShareInActivity` copies each shared item into the
//! app's private folder `files/shared_in/` (only `content://` items, at most 60, each at most 22 MB, counted while
//! copying), then opens the app and closes itself. The app reads that folder (`share_in.rs` in the app) and puts
//! what Ali confirms into the same waiting list as "+ Pick a file" and the photo sheet.
//! This crate only tells the app where that folder is (`Inbox`).

use std::path::PathBuf;
use tauri::{plugin::{Builder, TauriPlugin}, Manager, Runtime};

/// The folder the share activity writes to. `None` where there is no share sheet (desktop builds, tests).
pub struct Inbox(pub Option<PathBuf>);

#[cfg(target_os = "android")]
#[derive(serde::Deserialize)]
struct Dir { path: String }

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("share-in")
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            {
                let h = api.register_android_plugin("app.superapp.sharein", "ShareInPlugin")?;
                let d: Dir = h.run_mobile_plugin("inboxDir", ())?;
                app.manage(Inbox(Some(PathBuf::from(d.path))));
            }
            #[cfg(not(target_os = "android"))]
            {
                let _ = api;
                app.manage(Inbox(None));
            }
            Ok(())
        })
        .build()
}
