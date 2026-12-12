//! Every window the app opens must be in the screens' permission file (capabilities/default.json), or in Tauri 2 it
//! can't call the app at all. The screen helper's window was missing from it (found 2026-12-11 while adding PC
//! control's Stop window): its pictures and questions would have failed on the real PC.
use superapp_desktop_lib::{pc_desk, screen_desk, shortcut_app};

#[test]
fn every_window_may_call_the_app() {
    let caps: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/capabilities/default.json")).unwrap()).unwrap();
    let windows: Vec<&str> = caps["windows"].as_array().unwrap().iter().filter_map(|w| w.as_str()).collect();
    for w in ["main", shortcut_app::ASK, screen_desk::WINDOW, pc_desk::STOP_WINDOW] { assert!(windows.contains(&w), "window {w} is not in capabilities/default.json"); }
    // and the screens get only Tauri's basic features (no file, shell or network)
    assert_eq!(caps["permissions"], serde_json::json!(["core:default"]));
    // every window the Rust code builds is one of those (a new one must be added to the file and to this test)
    let src = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap().flatten().map(|e| std::fs::read_to_string(e.path()).unwrap_or_default()).collect::<String>();
    // + the one place a site window is made (LC1), which must NOT be able to call the app
    assert_eq!(src.matches("WebviewWindowBuilder::new(").count(), 4, "a new window: add it to capabilities/default.json and to this test");
}

/// The browser windows (LC1) show real websites: they must never be able to call the app, so their labels are in no
/// permission file, and no permission file lets remote pages in (except the tester build's own address).
#[test]
fn site_windows_have_no_permissions() {
    use superapp_desktop_lib::sites_desk::{CHECK_WINDOW, WINDOW};
    for f in ["default.json", "tester.json"] {
        let caps: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{}/capabilities/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
        let windows: Vec<&str> = caps["windows"].as_array().unwrap().iter().filter_map(|w| w.as_str()).collect();
        assert!(!windows.iter().any(|w| *w == WINDOW || *w == CHECK_WINDOW || w.contains('*')), "{f} gives a site window permissions");
        for u in caps["remote"]["urls"].as_array().into_iter().flatten() { assert!(u.as_str().unwrap().contains("tester"), "{f}: remote {u}"); }
    }
}
