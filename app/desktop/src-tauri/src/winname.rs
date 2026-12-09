//! Can Windows hold this name? One piece of a path (a folder or file name), checked the same on every computer, so
//! what is refused on Windows is refused in the Linux tests too (Windows build 48304601498: a zip entry "a/NUL/ "
//! gave "The directory name is invalid" instead of a clean refusal).
//! Windows refuses: < > : " / \ | ? * and control characters; a name ending in a space or a dot; and the device
//! names CON, PRN, AUX, NUL, COM0–COM9, LPT0–LPT9, with or without an extension ("nul.txt"), in any letter case.

pub fn windows_can_hold(piece: &str) -> bool {
    if piece.is_empty() || piece.ends_with(' ') || piece.ends_with('.') { return false; }
    if piece.chars().any(|c| (c as u32) < 0x20 || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')) { return false; }
    !is_device_name(piece)
}

/// CON, PRN, AUX, NUL, COM0–9, LPT0–9, with or without an extension, any letter case ("nul.txt", "NUL .txt").
/// The one place for this rule: library names, phone voice notes and zip names all use it.
pub fn is_device_name(piece: &str) -> bool {
    let base = piece.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    ["CON", "PRN", "AUX", "NUL"].contains(&base.as_str())
        || ((base.starts_with("COM") || base.starts_with("LPT")) && base.len() == 4 && base.as_bytes()[3].is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::windows_can_hold as ok;
    #[test]
    fn windows_names() {
        for good in ["a", "rapidocr", "f.py", "عربي", "..a", "Company", "COM10", "console.txt", "nul_x", "a b", "cv2"] { assert!(ok(good), "{good}"); }
        for bad in ["", " ", "a ", "a.", "...", "NUL", "nul", "Nul.txt", "CON", "com1", "LPT9.log", "NUL .txt", "a<b", "a|b", "a?b", "a*b", "a\"b", "a:b", "a\u{1}b"] { assert!(!ok(bad), "{bad:?}"); }
    }
}
