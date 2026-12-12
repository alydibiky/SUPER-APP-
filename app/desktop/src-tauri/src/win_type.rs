//! PC control typing on Windows (PC2/LC4): find the allowed app's window by its title, bring it to the front, and type
//! with Windows' own keyboard input (Unicode, so Arabic works). Before every small piece it checks the same window is
//! still in front; if Ali clicked elsewhere, it stops (it never types into another window).
use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const PIECE: usize = 40;

fn title(h: HWND) -> String {
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

struct Find { app: String, found: HWND, title: String }

unsafe extern "system" fn each(h: HWND, l: LPARAM) -> i32 {
    let f = unsafe { &mut *(l as *mut Find) };
    if unsafe { IsWindowVisible(h) } == 0 { return 1; }
    let t = title(h);
    if crate::pc_desk::window_matches(&t, &f.app) { f.found = h; f.title = t; return 0; }
    1
}

/// The app's window, in front, checked: (window, its title).
fn front(app: &str) -> Result<(HWND, String), String> {
    let mut f = Find { app: app.to_string(), found: std::ptr::null_mut(), title: String::new() };
    unsafe { EnumWindows(Some(each), &mut f as *mut Find as LPARAM) };
    if f.found.is_null() { return Err(format!("no open window of {app} (open it first)")); }
    if let Some(w) = crate::pc_desk::no_type_window(&f.title) { return Err(w.into()); }
    unsafe { SetForegroundWindow(f.found) };
    std::thread::sleep(std::time::Duration::from_millis(300));
    check(f.found)?;
    Ok((f.found, f.title))
}

fn check(h: HWND) -> Result<(), String> {
    if unsafe { GetForegroundWindow() } != h { return Err("another window came to the front: stopped".into()); }
    Ok(())
}

fn key_input(vk: u16, scan: u16, flags: u32) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 } } }
}

fn send(inputs: &[INPUT]) -> Result<(), String> {
    let n = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
    if n as usize != inputs.len() { return Err("Windows didn't take the keys (a window running as administrator?)".into()); }
    Ok(())
}

pub fn type_into(app: &str, text: &str) -> Result<(), String> {
    let (h, _) = front(app)?;
    let units: Vec<u16> = text.replace("\r\n", "\n").encode_utf16().collect();
    for piece in units.chunks(PIECE) {
        check(h)?;
        let mut v = Vec::with_capacity(piece.len() * 2);
        for &u in piece {
            if u == b'\n' as u16 {
                v.push(key_input(VK_RETURN, 0, 0));
                v.push(key_input(VK_RETURN, 0, KEYEVENTF_KEYUP));
            } else {
                v.push(key_input(0, u, KEYEVENTF_UNICODE));
                v.push(key_input(0, u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
            }
        }
        send(&v)?;
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    Ok(())
}

pub fn press(app: &str, key: &str) -> Result<(), String> {
    let (h, _) = front(app)?;
    let (mods, k): (Vec<u16>, u16) = match key {
        "enter" => (vec![], VK_RETURN), "ctrl+enter" => (vec![VK_CONTROL], VK_RETURN), "tab" => (vec![], VK_TAB),
        "shift+tab" => (vec![VK_SHIFT], VK_TAB), "escape" => (vec![], VK_ESCAPE), "backspace" => (vec![], VK_BACK),
        "up" => (vec![], VK_UP), "down" => (vec![], VK_DOWN), "left" => (vec![], VK_LEFT), "right" => (vec![], VK_RIGHT),
        "home" => (vec![], VK_HOME), "end" => (vec![], VK_END), "pageup" => (vec![], VK_PRIOR), "pagedown" => (vec![], VK_NEXT),
        "ctrl+s" => (vec![VK_CONTROL], b'S' as u16),
        _ => return Err("bad_key".into()),
    };
    check(h)?;
    let mut v: Vec<INPUT> = mods.iter().map(|m| key_input(*m, 0, 0)).collect();
    v.push(key_input(k, 0, 0));
    v.push(key_input(k, 0, KEYEVENTF_KEYUP));
    v.extend(mods.iter().rev().map(|m| key_input(*m, 0, KEYEVENTF_KEYUP)));
    send(&v)
}
