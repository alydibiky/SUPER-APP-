// The Android part lives in ./android (an Android library: the share activity + its intent filters).
const COMMANDS: &[&str] = &[];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).android_path("android").build();
}
