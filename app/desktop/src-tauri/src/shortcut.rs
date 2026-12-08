//! Ali's K1 + Q1 (OK S1–S9, 2026-12-08): one keyboard shortcut that works in any program (default
//! Ctrl+Alt+Space) and opens the small ask box. This file is the one place that decides:
//! - what keys are written like and whether they can be used (`Keys::parse`): the Settings screen, the saved file
//!   and the plugin all go through it;
//! - the saved choice (`shortcut.json`: keys + on/off), and whether the keys are free or another program holds them.
//!
//! Windows itself is reached through a `Registrar` (the real one is the global-shortcut plugin in lib.rs), so the
//! rules here are tested without a desktop.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

pub const DEFAULT_KEYS: &str = "Ctrl+Alt+Space";

/// Spaces and invisible marks that may come with copied or typed text (Unicode White_Space + direction marks,
/// zero-width space, word joiner, BOM). They never change the keys.
fn invisible(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{200B}'..='\u{200F}' | '\u{2060}' | '\u{2066}'..='\u{2069}' | '\u{202A}'..='\u{202E}' | '\u{FEFF}' | '\u{061C}')
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Keys {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    /// "Space", "A"…"Z", "0"…"9", "F1"…"F24"
    pub key: String,
}

impl Keys {
    /// Read keys as a person (or the screen) writes them: "Ctrl+Alt+Space", "ctrl + alt + space", "Control+Alt+Spacebar",
    /// "alt+ctrl+SPACE", "Ctrl+Alt+KeyK", "Ctrl+Shift+٣". Errors (codes the screen words):
    /// empty · unknown · no_key · two_keys · no_modifier (Ctrl, Alt or Win is needed, else typing would set it off) ·
    /// windows_uses (Windows keeps these: Alt+Space, Alt+F4, Win+letter…) · apps_use (Ctrl+C, Alt+F… every program uses them).
    pub fn parse(text: &str) -> Result<Keys, &'static str> {
        let clean: String = text.chars().filter(|c| !invisible(*c)).collect::<String>().replace('＋', "+");
        if clean.trim_matches('+').is_empty() {
            return Err("empty");
        }
        let mut k = Keys::default();
        for part in clean.split('+').filter(|p| !p.is_empty()) {
            let low = part.to_lowercase();
            match low.as_str() {
                "ctrl" | "control" | "ctl" | "controlleft" | "controlright" => k.ctrl = true,
                "alt" | "option" | "menu" | "altleft" | "altright" | "altgr" => k.alt = true,
                "shift" | "shiftleft" | "shiftright" => k.shift = true,
                "win" | "windows" | "super" | "meta" | "metaleft" | "metaright" | "cmd" => k.win = true,
                _ => {
                    let key = key_name(&low).ok_or("unknown")?;
                    if !k.key.is_empty() && k.key != key {
                        return Err("two_keys");
                    }
                    k.key = key;
                }
            }
        }
        if k.key.is_empty() {
            return Err("no_key");
        }
        if !(k.ctrl || k.alt || k.win) {
            return Err("no_modifier");
        }
        let plain = k.key.len() == 1; // a letter or a digit
        if (k.alt && !k.ctrl && !k.shift && !k.win && (k.key == "Space" || k.key == "F4"))
            || (k.win && !k.ctrl && !k.alt)
        {
            return Err("windows_uses");
        }
        if !k.win && !k.shift && (k.ctrl ^ k.alt) && (plain || k.key == "Space") {
            return Err("apps_use");
        }
        Ok(k)
    }

    /// As the screen shows it, always in this order: "Ctrl+Alt+Shift+Win+Key".
    pub fn text(&self) -> String {
        let mut p: Vec<&str> = vec![];
        if self.ctrl { p.push("Ctrl"); }
        if self.alt { p.push("Alt"); }
        if self.shift { p.push("Shift"); }
        if self.win { p.push("Win"); }
        p.push(&self.key);
        p.join("+")
    }

    /// As the global-shortcut plugin reads it ("Control+Alt+Space", "Super+KeyK", "Control+Digit3").
    pub fn plugin(&self) -> String {
        let mut p: Vec<String> = vec![];
        if self.ctrl { p.push("Control".into()); }
        if self.alt { p.push("Alt".into()); }
        if self.shift { p.push("Shift".into()); }
        if self.win { p.push("Super".into()); }
        let k = &self.key;
        p.push(if k.len() == 1 && k.as_bytes()[0].is_ascii_alphabetic() {
            format!("Key{k}")
        } else if k.len() == 1 {
            format!("Digit{k}")
        } else {
            k.clone()
        });
        p.join("+")
    }
}

/// One key's name, the same way every time: "space"/"spacebar"/"keyk"/"k"/"digit3"/"٣"/"f12".
fn key_name(low: &str) -> Option<String> {
    let s = low.strip_prefix("key").filter(|r| r.chars().count() == 1).unwrap_or(low);
    let s = s.strip_prefix("digit").filter(|r| r.chars().count() == 1).unwrap_or(s);
    if s == "space" || s == "spacebar" || s == "space bar" {
        return Some("Space".into());
    }
    let mut cs = s.chars();
    if let (Some(c), None) = (cs.next(), cs.next()) {
        if c.is_ascii_alphabetic() {
            return Some(c.to_ascii_uppercase().to_string());
        }
        if c.is_ascii_digit() {
            return Some(c.to_string());
        }
        // Arabic-Indic and Eastern (Persian) digits
        if let Some(d) = ('٠'..='٩').position(|x| x == c).or_else(|| ('۰'..='۹').position(|x| x == c)) {
            return Some(d.to_string());
        }
        return None;
    }
    let n: u8 = s.strip_prefix('f')?.parse().ok()?;
    (1..=24).contains(&n).then(|| format!("F{n}"))
}

/// Windows' side: take the keys for the app, or give them back. `Err` = another program holds them.
pub trait Registrar: Send + Sync {
    fn register(&self, keys: &Keys) -> Result<(), String>;
    fn unregister(&self, keys: &Keys);
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct Saved {
    keys: String,
    on: bool,
}

impl Default for Saved {
    fn default() -> Self {
        Saved { keys: DEFAULT_KEYS.into(), on: true }
    }
}

/// What Settings → Shortcuts shows. state: free (working) · taken (another program holds the keys) · off.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ShortcutView {
    pub keys: String,
    pub on: bool,
    pub state: String,
}

pub struct ShortcutDesk {
    file: Option<PathBuf>,
    reg: Box<dyn Registrar>,
    now: Mutex<(Saved, Option<Keys>)>, // the choice, and the keys the app holds right now
}

impl ShortcutDesk {
    /// Reads the saved choice (a missing or broken file = Ctrl+Alt+Space, on) and takes the keys if it is on.
    pub fn start(file: Option<PathBuf>, reg: Box<dyn Registrar>) -> Self {
        let mut saved: Saved = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        if Keys::parse(&saved.keys).is_err() {
            saved.keys = DEFAULT_KEYS.into(); // a file changed by hand to keys that can't be used
        }
        let d = ShortcutDesk { file, reg, now: Mutex::new((saved, None)) };
        d.apply();
        d
    }

    fn apply(&self) {
        let mut g = self.now.lock().unwrap();
        if let Some(old) = g.1.take() {
            self.reg.unregister(&old);
        }
        if g.0.on {
            let k = Keys::parse(&g.0.keys).expect("saved keys are checked");
            if self.reg.register(&k).is_ok() {
                g.1 = Some(k);
            }
        }
    }

    pub fn view(&self) -> ShortcutView {
        let g = self.now.lock().unwrap();
        let state = if !g.0.on { "off" } else if g.1.is_some() { "free" } else { "taken" };
        ShortcutView { keys: Keys::parse(&g.0.keys).map(|k| k.text()).unwrap_or_default(), on: g.0.on, state: state.into() }
    }

    fn save(&self, s: &Saved) {
        if let Some(f) = &self.file {
            if let Some(p) = f.parent() { let _ = std::fs::create_dir_all(p); }
            let tmp = f.with_extension("json.tmp");
            if std::fs::write(&tmp, serde_json::to_vec_pretty(s).unwrap_or_default()).is_ok() {
                let _ = std::fs::rename(&tmp, f);
            }
        }
    }

    /// "Change…": new keys, and the shortcut is on. If another program holds them, nothing changes (the old keys
    /// keep working) and the answer is Err("taken"); other refusals use `Keys::parse`'s codes.
    pub fn set_keys(&self, text: &str) -> Result<ShortcutView, String> {
        let k = Keys::parse(text).map_err(String::from)?;
        {
            let mut g = self.now.lock().unwrap();
            if g.1.as_ref() == Some(&k) && g.0.on {
                drop(g);
                return Ok(self.view());
            }
            if let Some(old) = g.1.take() {
                self.reg.unregister(&old);
            }
            match self.reg.register(&k) {
                Ok(()) => {
                    g.1 = Some(k.clone());
                    g.0 = Saved { keys: k.text(), on: true };
                    let s = g.0.clone();
                    drop(g);
                    self.save(&s);
                }
                Err(_) => {
                    // give the old keys back, exactly as they were
                    if g.0.on {
                        if let Ok(old) = Keys::parse(&g.0.keys) {
                            if self.reg.register(&old).is_ok() { g.1 = Some(old); }
                        }
                    }
                    return Err("taken".into());
                }
            }
        }
        Ok(self.view())
    }

    /// "Turn off" / "Turn on". On with keys another program holds: saved as on, shown as taken.
    pub fn set_on(&self, on: bool) -> ShortcutView {
        let s = {
            let mut g = self.now.lock().unwrap();
            g.0.on = on;
            g.0.clone()
        };
        self.save(&s);
        self.apply();
        self.view()
    }

    /// "Try again" after the other program let go of the keys.
    pub fn retry(&self) -> ShortcutView {
        self.apply();
        self.view()
    }
}
