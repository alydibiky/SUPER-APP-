//! Assistants and the brand kit (DS2, DS2a–c; Ali's OK 2026-12-06).
//!
//! An assistant is one kind of Ali's work ("Crane quotes · Gulf clients"): its look (a theme on top of
//! the brand kit), how it answers (language, tone, units, what it always asks) and the words that tell
//! the app when to use it. The brand kit (logo, colours, fonts, names, contact) is saved once and the
//! AI never changes it.
//!
//! Exact parts by code (tested in tests/assistants_store.rs, 10,000-message generator):
//! - `pick`: which assistant fits a message, from Ali's own "used when" words (Arabic spellings,
//!   prefixes and Eastern digits folded); one → use it, two or more equally → ask Ali, none → the brief;
//! - every field is checked before saving (lengths, a known theme, no passwords or keys);
//! - a deleted assistant goes to the trash (Undo puts it back); nothing is deleted for good here;
//! - the logo is only a real PNG or JPEG up to 5 MB, copied into the app's brand folder.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// The looks the design engine has (design.py THEMES + "brand" = the brand kit's own colours).
pub const THEMES: &[&str] = &["nile", "steel", "blueprint", "desert", "plain", "brand"];
pub const HEAD_FONTS: &[&str] = &["Segoe UI Semibold", "Bahnschrift SemiBold", "Georgia", "Cambria", "Segoe UI Black", "Sitka Heading"];
pub const BODY_FONTS: &[&str] = &["Segoe UI", "Calibri", "Cambria"];
pub const MAX_ASSISTANTS: usize = 100;
pub const MAX_NAME: usize = 60;
pub const MAX_ANSWERS: usize = 600;
pub const MAX_WORDS: usize = 20;
pub const MAX_WORD: usize = 40;
pub const MAX_LOGO: usize = 5 * 1024 * 1024;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Assistant {
    pub id: String,
    pub name: String,
    /// One of THEMES.
    pub theme: String,
    /// How it answers, in Ali's words ("Formal Arabic, KWD with 3 decimals, always asks the days").
    pub answers: String,
    /// The words that tell the app to use it ("quote", "عرض سعر", "Al-Sayer").
    pub used_when: Vec<String>,
    #[serde(default = "yes")]
    pub on: bool,
    /// How many chats used it ("Used in 4 chats").
    #[serde(default)]
    pub uses: u32,
    #[serde(default)]
    pub created_ms: u64,
}

fn yes() -> bool { true }

#[derive(Serialize, Deserialize, Default)]
struct File {
    #[serde(default)]
    next: u64,
    #[serde(default)]
    list: Vec<Assistant>,
    #[serde(default)]
    trash: Vec<Assistant>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Colors {
    #[serde(default)]
    pub bg: String,
    #[serde(default)]
    pub ink: String,
    #[serde(default)]
    pub accent: String,
    #[serde(default)]
    pub second: String,
}

/// The brand kit (`brand/brand.json`, read by design.py `load_brand`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Brand {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub name_ar: String,
    #[serde(default)]
    pub contact: String,
    #[serde(default)]
    pub colors: Colors,
    #[serde(default)]
    pub head_font: String,
    #[serde(default)]
    pub body_font: String,
    /// The logo's file name inside the brand folder ("logo.png"), empty = none.
    #[serde(default)]
    pub logo: String,
}

#[derive(Debug, PartialEq)]
pub enum AsstError {
    /// a field and why: exists, name_empty, name_long, theme, answers_long, words_empty, words_many, word_long, secret:<kind>, color, font, logo_type, logo_big, full, not_found, disk
    Bad(String),
}

impl AsstError {
    pub fn code(&self) -> String { match self { AsstError::Bad(s) => s.clone() } }
}

fn bad(s: &str) -> AsstError { AsstError::Bad(s.into()) }

/// What `pick` decided for one message.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    One(String),
    /// Two or more fit equally well: Ali is asked which (at most 3 shown).
    Ask(Vec<String>),
    None,
}

/// Lower case, Eastern digits → 0–9, أ/إ/آ → ا, ة → ه, ى → ي, short vowels, tatweel and direction marks
/// dropped; split into words; Arabic "ال" (and وال/بال/لل) taken off; a few English small words dropped.
/// Unlike the skills' word list, a final "s" is kept here, so "these" never turns into "thesis".
pub fn words(s: &str) -> Vec<String> {
    let t: String = s.chars().filter_map(|c| match c {
        '\u{064B}'..='\u{0652}' | '\u{0640}' | '\u{200E}' | '\u{200F}' | '\u{061C}' => None,
        'أ' | 'إ' | 'آ' => Some('ا'), 'ة' => Some('ه'), 'ى' => Some('ي'),
        '\u{0660}'..='\u{0669}' => char::from_u32('0' as u32 + (c as u32 - 0x0660)),
        c => Some(c),
    }).flat_map(char::to_lowercase).collect();
    t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| {
        for p in ["وال", "بال", "لل", "ال"] {
            if w.starts_with(p) && w.chars().count() > p.chars().count() + 2 { return w[p.len()..].to_string(); }
        }
        w.to_string()
    }).filter(|w| !["a", "an", "the", "of", "and", "or", "to", "for", "in", "on", "my"].contains(&w.as_str())).collect()
}

/// English singular: quotes → quote, boxes → box, theses / thesis → thes (both sides the same way).
pub fn singular(x: &str) -> &str {
    let n = x.len();
    if !x.is_ascii() { return x; }
    if n > 5 && x.ends_with("is") { return &x[..n - 2]; }
    if n > 4 && ["ses", "xes", "zes", "ches", "shes"].iter().any(|e| x.ends_with(e)) { return &x[..n - 2]; }
    if n > 3 && x.ends_with('s') && !x.ends_with("ss") { return &x[..n - 1]; }
    x
}

/// A message word matches a "used when" word: the same after folding (English singular/plural too), or
/// with one or two joined Arabic letters in front (و ب ل ف ك: "لعرض" → "عرض", "وبالسعر" → "سعر").
pub fn word_fits(w: &str, p: &str) -> bool {
    if w == p { return true; }
    if w.is_ascii() && p.is_ascii() { return singular(w) == singular(p); }
    if !w.chars().next().is_some_and(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) { return false; }
    let mut cur = w.to_string();
    for _ in 0..2 {
        let first = cur.chars().next().unwrap_or(' ');
        if !"وبلفك".contains(first) || cur.chars().count() <= p.chars().count() { return false; }
        cur = cur[first.len_utf8()..].to_string();
        if let Some(rest) = cur.strip_prefix("ال").filter(|r| r.chars().count() >= 2) { if rest == p { return true; } }
        if cur == p { return true; }
    }
    false
}

/// How well an assistant fits: how many of the message's words its "used when" phrases cover (each
/// word once, so "tax invoice" and "invoice" together still count 2, not 3).
pub fn fit(a: &Assistant, msg_words: &[String]) -> usize {
    let mut hit = vec![false; msg_words.len()];
    for phrase in &a.used_when {
        let p = words(phrase);
        if p.is_empty() || p.len() > msg_words.len() { continue; }
        for i in 0..=msg_words.len() - p.len() {
            if p.iter().enumerate().all(|(k, pw)| word_fits(&msg_words[i + k], pw)) {
                hit[i..i + p.len()].iter_mut().for_each(|h| *h = true);
            }
        }
    }
    hit.iter().filter(|h| **h).count()
}

/// DS2c: the assistant for this message, from Ali's own words (switched-off ones are never picked).
pub fn pick(list: &[Assistant], message: &str) -> Pick {
    let mw = words(message);
    let mut scored: Vec<(usize, &Assistant)> = list.iter().filter(|a| a.on).map(|a| (fit(a, &mw), a)).filter(|s| s.0 > 0).collect();
    scored.sort_by_key(|b| std::cmp::Reverse(b.0));
    match scored.as_slice() {
        [] => Pick::None,
        [best, rest @ ..] if rest.first().is_none_or(|r| r.0 < best.0) => Pick::One(best.1.id.clone()),
        [best, ..] => Pick::Ask(scored.iter().take_while(|s| s.0 == best.0).take(3).map(|s| s.1.id.clone()).collect()),
    }
}

/// Clean and check an assistant before it is saved (the chat's Save card and the screen both use this).
pub fn check(mut a: Assistant) -> Result<Assistant, AsstError> {
    a.name = a.name.split_whitespace().collect::<Vec<_>>().join(" ");
    a.answers = a.answers.trim().to_string();
    a.theme = a.theme.trim().to_lowercase();
    let mut seen = std::collections::HashSet::new();
    a.used_when = a.used_when.iter().map(|w| w.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|w| !w.is_empty() && seen.insert(words(w).iter().map(|x| singular(x)).collect::<Vec<_>>().join(" "))).collect();
    if a.name.is_empty() { return Err(bad("name_empty")); }
    if a.name.chars().count() > MAX_NAME { return Err(bad("name_long")); }
    if !THEMES.contains(&a.theme.as_str()) { return Err(bad("theme")); }
    if a.answers.chars().count() > MAX_ANSWERS { return Err(bad("answers_long")); }
    if a.used_when.is_empty() || a.used_when.iter().all(|w| words(w).is_empty()) { return Err(bad("words_empty")); }
    if a.used_when.len() > MAX_WORDS { return Err(bad("words_many")); }
    if a.used_when.iter().any(|w| w.chars().count() > MAX_WORD) { return Err(bad("word_long")); }
    for t in [&a.name, &a.answers].into_iter().chain(a.used_when.iter()) {
        if let Some(k) = crate::memory_store::secret_kind(t) { return Err(AsstError::Bad(format!("secret:{k}"))); }
    }
    Ok(a)
}

/// Two names are the same when their words are (capitals, spaces, Arabic spellings ignored).
fn same_name(a: &str, b: &str) -> bool { words(a).iter().map(|x| singular(x)).eq(words(b).iter().map(|x| singular(x))) }

fn hex(s: &str) -> Option<String> {
    let h = s.trim().trim_start_matches('#').to_ascii_uppercase();
    (h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit())).then_some(h)
}

/// Clean and check the brand kit (empty colours and fonts mean "not set").
pub fn check_brand(mut b: Brand) -> Result<Brand, AsstError> {
    let cut = |s: &str, n: usize| s.trim().chars().take(n).collect::<String>();
    b.name = cut(&b.name, 80);
    b.name_ar = cut(&b.name_ar, 80);
    b.contact = cut(&b.contact, 160);
    for c in [&mut b.colors.bg, &mut b.colors.ink, &mut b.colors.accent, &mut b.colors.second] {
        if c.trim().is_empty() { c.clear(); continue; }
        *c = hex(c).ok_or_else(|| bad("color"))?;
    }
    if !b.head_font.is_empty() && !HEAD_FONTS.contains(&b.head_font.as_str()) { return Err(bad("font")); }
    if !b.body_font.is_empty() && !BODY_FONTS.contains(&b.body_font.as_str()) { return Err(bad("font")); }
    for t in [&b.name, &b.name_ar, &b.contact] {
        if let Some(k) = crate::memory_store::secret_kind(t) { return Err(AsstError::Bad(format!("secret:{k}"))); }
    }
    Ok(b)
}

/// A real PNG or JPEG (by its first bytes, never by its name) → its extension.
pub fn logo_kind(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) { Some("png") }
    else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) { Some("jpg") }
    else { None }
}

pub struct AssistantStore { pub dir: PathBuf, pub brand_dir: PathBuf }

impl AssistantStore {
    pub fn new(dir: PathBuf, brand_dir: PathBuf) -> Self { Self { dir, brand_dir } }

    fn path(&self) -> PathBuf { self.dir.join("assistants.json") }

    fn load(&self) -> Result<File, AsstError> {
        match std::fs::read(self.path()) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(File::default()),
            Err(_) => Err(bad("disk")),
            Ok(b) => serde_json::from_slice(&b).map_err(|_| bad("disk")),
        }
    }

    /// Written to a new file first, then moved over the old one (a crash never leaves half a file).
    fn save(&self, f: &File) -> Result<(), AsstError> {
        std::fs::create_dir_all(&self.dir).map_err(|_| bad("disk"))?;
        let tmp = self.dir.join("assistants.json.new");
        std::fs::write(&tmp, serde_json::to_vec_pretty(f).map_err(|_| bad("disk"))?).map_err(|_| bad("disk"))?;
        std::fs::rename(&tmp, self.path()).map_err(|_| bad("disk"))
    }

    pub fn list(&self) -> Vec<Assistant> { self.load().map(|f| f.list).unwrap_or_default() }

    pub fn get(&self, id: &str) -> Option<Assistant> { self.list().into_iter().find(|a| a.id == id) }

    /// Add a new assistant; returns its id.
    pub fn add(&self, a: Assistant, now_ms: u64) -> Result<String, AsstError> {
        let mut a = check(a)?;
        let mut f = self.load()?;
        if f.list.len() >= MAX_ASSISTANTS { return Err(bad("full")); }
        if f.list.iter().any(|x| same_name(&x.name, &a.name)) { return Err(bad("exists")); }
        f.next += 1;
        a.id = format!("a{}", f.next);
        a.on = true;
        a.uses = 0;
        a.created_ms = now_ms;
        let id = a.id.clone();
        f.list.push(a);
        self.save(&f)?;
        Ok(id)
    }

    /// Change an assistant (its id, uses and date are kept).
    pub fn update(&self, a: Assistant) -> Result<(), AsstError> {
        let a = check(a)?;
        let mut f = self.load()?;
        if f.list.iter().any(|x| x.id != a.id && same_name(&x.name, &a.name)) { return Err(bad("exists")); }
        let old = f.list.iter_mut().find(|x| x.id == a.id).ok_or_else(|| bad("not_found"))?;
        *old = Assistant { uses: old.uses, created_ms: old.created_ms, ..a };
        self.save(&f)
    }

    pub fn set_on(&self, id: &str, on: bool) -> Result<(), AsstError> {
        let mut f = self.load()?;
        f.list.iter_mut().find(|x| x.id == id).ok_or_else(|| bad("not_found"))?.on = on;
        self.save(&f)
    }

    /// To the trash (the screen asks first; "What happened" has Undo).
    pub fn delete(&self, id: &str) -> Result<(), AsstError> {
        let mut f = self.load()?;
        let i = f.list.iter().position(|x| x.id == id).ok_or_else(|| bad("not_found"))?;
        let a = f.list.remove(i);
        f.trash.retain(|x| x.id != id);
        f.trash.push(a);
        self.save(&f)
    }

    /// Put a trashed assistant back.
    pub fn restore(&self, id: &str) -> Result<(), AsstError> {
        let mut f = self.load()?;
        let i = f.trash.iter().position(|x| x.id == id).ok_or_else(|| bad("not_found"))?;
        if f.list.iter().any(|x| same_name(&x.name, &f.trash[i].name)) { return Err(bad("exists")); }
        let a = f.trash.remove(i);
        f.list.push(a);
        self.save(&f)
    }

    /// One more chat used it.
    pub fn used(&self, id: &str) {
        if let Ok(mut f) = self.load() {
            if let Some(a) = f.list.iter_mut().find(|x| x.id == id) { a.uses += 1; let _ = self.save(&f); }
        }
    }

    pub fn brand(&self) -> Brand {
        std::fs::read(self.brand_dir.join("brand.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    /// Save the brand kit (the logo is kept as it is; it changes only through `set_logo`).
    pub fn set_brand(&self, b: Brand) -> Result<Brand, AsstError> {
        let mut b = check_brand(b)?;
        b.logo = self.brand().logo;
        self.write_brand(&b)?;
        Ok(b)
    }

    fn write_brand(&self, b: &Brand) -> Result<(), AsstError> {
        std::fs::create_dir_all(&self.brand_dir).map_err(|_| bad("disk"))?;
        let tmp = self.brand_dir.join("brand.json.new");
        std::fs::write(&tmp, serde_json::to_vec_pretty(b).map_err(|_| bad("disk"))?).map_err(|_| bad("disk"))?;
        std::fs::rename(&tmp, self.brand_dir.join("brand.json")).map_err(|_| bad("disk"))
    }

    /// A new logo: checked, then saved as logo.png / logo.jpg; the old one is kept as logo-old.*.
    pub fn set_logo(&self, bytes: &[u8]) -> Result<String, AsstError> {
        if bytes.len() > MAX_LOGO { return Err(bad("logo_big")); }
        let ext = logo_kind(bytes).ok_or_else(|| bad("logo_type"))?;
        std::fs::create_dir_all(&self.brand_dir).map_err(|_| bad("disk"))?;
        let mut b = self.brand();
        if !b.logo.is_empty() {
            let old = self.brand_dir.join(&b.logo);
            if old.is_file() { let _ = std::fs::rename(&old, self.brand_dir.join(format!("logo-old.{}", b.logo.rsplit('.').next().unwrap_or("png")))); }
        }
        let name = format!("logo.{ext}");
        std::fs::write(self.brand_dir.join(&name), bytes).map_err(|_| bad("disk"))?;
        b.logo = name.clone();
        self.write_brand(&b)?;
        Ok(name)
    }

    /// The logo's bytes for the screen (None = no logo).
    pub fn logo(&self) -> Option<Vec<u8>> {
        let b = self.brand();
        if b.logo.is_empty() || b.logo.contains(['/', '\\']) { return None; }
        std::fs::read(self.brand_dir.join(&b.logo)).ok().filter(|x| logo_kind(x).is_some())
    }

    /// Take the logo off (the file is kept as logo-old.*).
    pub fn remove_logo(&self) -> Result<(), AsstError> {
        let mut b = self.brand();
        if !b.logo.is_empty() {
            let old = self.brand_dir.join(&b.logo);
            if old.is_file() { let _ = std::fs::rename(&old, self.brand_dir.join(format!("logo-old.{}", b.logo.rsplit('.').next().unwrap_or("png")))); }
        }
        b.logo.clear();
        self.write_brand(&b)
    }
}

/// What the model is told when an assistant is in use (DS2a): how to answer and which look files get.
pub fn note(a: &Assistant) -> String {
    let look = if a.theme == "brand" { "Ali's brand kit colours".to_string() } else { format!("the \"{}\" theme", a.theme) };
    format!("Ali's assistant for this kind of work is in use: \"{}\". Answer the way he set for it: {}. Any PowerPoint, Word or PDF you make uses {look} (code sets it; you don't need to choose a theme).",
        a.name, if a.answers.is_empty() { "as usual" } else { &a.answers })
}
