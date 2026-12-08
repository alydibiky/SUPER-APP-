//! Task 13 probe: one command that runs the phone link's QR reader inside the phone app.

/// The fixed QR text the probe reads (a made-up laptop id and token: 32 bytes each, in hex).
pub const TEST_QR: &str = "SUPERAPP1-0101010101010101010101010101010101010101010101010101010101010101-abababababababababababababababababababababababababababababababab";

/// What the screen shows: the laptop id's start, or why the QR was refused.
pub fn describe(text: &str) -> String {
    match superapp_phonelink::pairing::read_qr(text) {
        Some(q) => format!("QR read OK: laptop {:02x}{:02x}… token {:02x}{:02x}…", q.laptop_id[0], q.laptop_id[1], q.token[0], q.token[1]),
        None => "Not a Super App pairing QR".to_string(),
    }
}

#[tauri::command]
fn probe_read_qr() -> String {
    describe(TEST_QR)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![probe_read_qr])
        .run(tauri::generate_context!())
        .expect("the probe app could not start");
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_the_fixed_qr() {
        assert_eq!(super::describe(super::TEST_QR), "QR read OK: laptop 0101… token abab…");
        assert_eq!(super::describe("hello"), "Not a Super App pairing QR");
    }
}
