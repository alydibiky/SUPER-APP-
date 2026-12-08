//! Pairing a phone with the laptop (Ali's U1, 2026-12-08).
//!
//! The laptop shows a QR code and a 6-digit code. The phone scans the QR (or Ali types the code).
//! Then both screens show the same 4 emojis, and nothing is paired until Ali presses Allow on the laptop.
//!
//! The steps, one message each:
//! 1. phone → laptop: `Hello` (the phone's id, its name, the QR secret or the typed code, and a sealed
//!    random number: only its SHA-256, the "commitment").
//! 2. laptop → phone: the laptop's own random number (only if step 1's secret or code was right).
//! 3. phone → laptop: the phone opens its sealed number. The laptop checks it matches the seal.
//! 4. Both work out 4 emojis from both ids and both random numbers. Ali compares them and presses Allow.
//!
//! The seal in step 1 stops a stranger in the middle from trying many keys until the emojis match:
//! the phone's number is fixed before it sees the laptop's, so a stranger gets one guess in 16.7 million
//! (64 × 64 × 64 × 64) per Allow press.

use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// An invite (the QR) is good for 10 minutes; then "Pair a phone" is pressed again.
pub const CODE_MS: u64 = 10 * 60 * 1000;
/// The 6-digit code changes every 60 seconds (the OK'd mock-up: "Works once, changes every 60 s").
pub const ROTATE_MS: u64 = 60 * 1000;
/// The code before still works for 20 seconds, for someone in the middle of typing it.
pub const GRACE_MS: u64 = 20 * 1000;
/// Five wrong codes close the invite; a new one needs a new press of the button.
pub const MAX_TRIES: u32 = 5;
/// The longest phone name kept.
pub const NAME_MAX: usize = 40;

/// 64 emojis that look different from each other at a glance, each with its English name
/// (screen readers, and saying them aloud). One emoji is 6 bits, so 4 emojis are 24 bits.
pub const EMOJIS: [(&str, &str); 64] = [
    ("🐶", "dog"), ("🐱", "cat"), ("🦁", "lion"), ("🐴", "horse"), ("🦄", "unicorn"), ("🐮", "cow"),
    ("🐷", "pig"), ("🐘", "elephant"), ("🐰", "rabbit"), ("🐼", "panda"), ("🐧", "penguin"), ("🐦", "bird"),
    ("🐢", "turtle"), ("🐍", "snake"), ("🐙", "octopus"), ("🐟", "fish"), ("🐬", "dolphin"), ("🐳", "whale"),
    ("🦋", "butterfly"), ("🐝", "bee"), ("🐞", "ladybird"), ("🦀", "crab"), ("🐪", "camel"), ("🦒", "giraffe"),
    ("🌵", "cactus"), ("🌴", "palm tree"), ("🌻", "sunflower"), ("🌹", "rose"), ("🍄", "mushroom"), ("🍎", "apple"),
    ("🍌", "banana"), ("🍇", "grapes"), ("🍉", "watermelon"), ("🍋", "lemon"), ("🍓", "strawberry"), ("🥕", "carrot"),
    ("🌽", "corn"), ("🍞", "bread"), ("🧀", "cheese"), ("🍕", "pizza"), ("🎂", "cake"), ("☕", "coffee"),
    ("⚽", "football"), ("🏀", "basketball"), ("🎸", "guitar"), ("🎺", "trumpet"), ("🥁", "drum"), ("🎈", "balloon"),
    ("🎁", "gift"), ("🔑", "key"), ("🔨", "hammer"), ("⚓", "anchor"), ("🚲", "bicycle"), ("🚗", "car"),
    ("🚀", "rocket"), ("✈️", "aeroplane"), ("⛵", "sailboat"), ("🚂", "train"), ("🏠", "house"), ("⭐", "star"),
    ("🌙", "moon"), ("☀️", "sun"), ("🔥", "fire"), ("💧", "drop"),
];

/// 32 secure random bytes from the system.
pub fn random32() -> [u8; 32] {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).expect("the system's random numbers");
    b
}

/// What the laptop keeps while it waits for a phone (made by "Turn on phone link" / "Pair a phone").
#[derive(Clone, Debug)]
pub struct Invite {
    pub laptop_id: [u8; 32],
    /// In the QR only; 32 random bytes, so it cannot be guessed.
    pub token: [u8; 32],
    /// Makes the 6-digit codes: one per minute, worked out from this and the minute's number.
    code_seed: [u8; 32],
    pub made_ms: u64,
    pub tries: u32,
    pub closed: bool,
    nonce: [u8; 32],
}

impl Invite {
    /// A new invite from given random bytes (tests pass their own; the app passes `random32()`).
    pub fn new(laptop_id: [u8; 32], now_ms: u64, token: [u8; 32], code_rand: [u8; 32], nonce: [u8; 32]) -> Invite {
        Invite { laptop_id, token, code_seed: code_rand, made_ms: now_ms, tries: 0, closed: false, nonce }
    }
    /// The code for minute `k` of this invite (k = 0 for the first minute).
    fn code_n(&self, k: u64) -> String {
        let mut d = Sha256::new();
        d.update(b"superapp-pair-code-v1");
        d.update(self.code_seed);
        d.update(k.to_le_bytes());
        let h: [u8; 32] = d.finalize().into();
        // 6 digits from 8 random bytes: the bias is below one in 10^13.
        format!("{:06}", u64::from_le_bytes(h[..8].try_into().unwrap()) % 1_000_000)
    }
    /// The code to show at this moment.
    pub fn code_at(&self, now_ms: u64) -> String {
        self.code_n(now_ms.saturating_sub(self.made_ms) / ROTATE_MS)
    }
    /// The codes that work at this moment: the current one, and the one before during its 20-second grace.
    pub fn codes_ok(&self, now_ms: u64) -> Vec<String> {
        let el = now_ms.saturating_sub(self.made_ms);
        let k = el / ROTATE_MS;
        let mut v = vec![self.code_n(k)];
        if k > 0 && el % ROTATE_MS < GRACE_MS { v.push(self.code_n(k - 1)); }
        v
    }
    /// Seconds before the shown code changes (the countdown next to it).
    pub fn code_left_s(&self, now_ms: u64) -> u64 {
        let el = now_ms.saturating_sub(self.made_ms);
        (ROTATE_MS - el % ROTATE_MS).div_ceil(1000)
    }
    pub fn fresh(laptop_id: [u8; 32], now_ms: u64) -> Invite {
        Invite::new(laptop_id, now_ms, random32(), random32(), random32())
    }
    /// Milliseconds before the code stops working (0 once closed or expired).
    pub fn left_ms(&self, now_ms: u64) -> u64 {
        if self.closed { return 0; }
        (self.made_ms + CODE_MS).saturating_sub(now_ms)
    }
    /// The text inside the QR code: `SUPERAPP1-<laptop id>-<secret>`, both in hex.
    pub fn qr_text(&self) -> String {
        format!("SUPERAPP1-{}-{}", hex(&self.laptop_id), hex(&self.token))
    }
    /// The code as Ali sees it: "482 913".
    pub fn code_shown(&self, now_ms: u64) -> String {
        let c = self.code_at(now_ms);
        format!("{} {}", &c[..3], &c[3..])
    }
}

/// How the phone proves it was invited.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Proof {
    /// The secret from the QR.
    Qr([u8; 32]),
    /// The code Ali typed, exactly as typed (the laptop cleans it).
    Code(String),
}

/// Step 1, from the phone.
#[derive(Clone, Debug)]
pub struct Hello {
    pub phone_id: [u8; 32],
    pub name: String,
    pub proof: Proof,
    /// SHA-256 of the phone's random number.
    pub seal: [u8; 32],
}

/// Why the laptop said no. The phone shows these as plain sentences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refuse {
    /// Over 10 minutes old: press "Pair a phone" again on the laptop.
    Expired,
    /// Closed after 5 wrong codes, after a pairing, or by Cancel.
    Closed,
    /// Wrong code or QR; `left` tries remain.
    Wrong { left: u32 },
    /// The opened number does not match its seal: someone in the middle; stop.
    SealBroken,
}

/// Step 2: the laptop's answer when the code or QR was right.
pub fn check_hello(inv: &mut Invite, h: &Hello, now_ms: u64) -> Result<[u8; 32], Refuse> {
    if inv.closed { return Err(Refuse::Closed); }
    if inv.left_ms(now_ms) == 0 { inv.closed = true; return Err(Refuse::Expired); }
    let ok = match &h.proof {
        Proof::Qr(t) => bool::from(t.ct_eq(&inv.token)),
        Proof::Code(typed) => match clean_code(typed) {
            Some(c) => inv.codes_ok(now_ms).iter().fold(false, |any, ok| any | bool::from(c.as_bytes().ct_eq(ok.as_bytes()))),
            None => false,
        },
    };
    if !ok {
        inv.tries += 1;
        if inv.tries >= MAX_TRIES { inv.closed = true; }
        return Err(Refuse::Wrong { left: MAX_TRIES.saturating_sub(inv.tries) });
    }
    Ok(inv.nonce)
}

/// Step 3 on the laptop: the phone opened its number. On success, the 4 emojis to show next to Allow.
pub fn open_seal(inv: &Invite, h: &Hello, phone_nonce: &[u8; 32]) -> Result<[usize; 4], Refuse> {
    if !bool::from(seal(phone_nonce).ct_eq(&h.seal)) { return Err(Refuse::SealBroken); }
    Ok(emojis(&inv.laptop_id, &h.phone_id, &inv.nonce, phone_nonce))
}

/// The seal the phone sends in step 1.
pub fn seal(nonce: &[u8; 32]) -> [u8; 32] {
    let mut d = Sha256::new();
    d.update(b"superapp-pair-seal-v1");
    d.update(nonce);
    d.finalize().into()
}

/// The 4 emojis (as positions in `EMOJIS`). Both sides compute the same 4 from the same inputs.
pub fn emojis(laptop_id: &[u8; 32], phone_id: &[u8; 32], laptop_nonce: &[u8; 32], phone_nonce: &[u8; 32]) -> [usize; 4] {
    let mut d = Sha256::new();
    d.update(b"superapp-pair-emoji-v1");
    for part in [laptop_id, phone_id, laptop_nonce, phone_nonce] { d.update(part); }
    let h: [u8; 32] = d.finalize().into();
    let bits = u32::from_be_bytes([h[0], h[1], h[2], 0]) >> 8; // 24 bits
    [(bits >> 18) as usize & 63, (bits >> 12) as usize & 63, (bits >> 6) as usize & 63, bits as usize & 63]
}

/// The emojis as one line: "🐶 🚀 🍋 ⚓".
pub fn emoji_line(e: &[usize; 4]) -> String {
    e.iter().map(|&i| EMOJIS[i].0).collect::<Vec<_>>().join(" ")
}

/// A typed code, cleaned: Arabic-Indic (٠–٩) and Persian (۰–۹) digits become 0–9; spaces, dashes,
/// dots and invisible direction marks are dropped. Exactly 6 digits, or None.
pub fn clean_code(typed: &str) -> Option<String> {
    let mut out = String::new();
    for ch in typed.chars() {
        let d = match ch {
            '0'..='9' => ch as u32 - '0' as u32,
            '\u{660}'..='\u{669}' => ch as u32 - 0x660,
            '\u{6F0}'..='\u{6F9}' => ch as u32 - 0x6F0,
            '\u{FF10}'..='\u{FF19}' => ch as u32 - 0xFF10,
            ' ' | '\u{A0}' | '\u{202F}' | '\t' | '\n' | '\r' | '-' | '\u{2010}'..='\u{2015}' | '.' | '·'
            | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{61C}' | '\u{FEFF}' => continue,
            _ => return None,
        };
        out.push(char::from_digit(d, 10).unwrap());
        if out.len() > 6 { return None; }
    }
    (out.len() == 6).then_some(out)
}

/// What the phone reads from the QR.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QrInfo {
    pub laptop_id: [u8; 32],
    pub token: [u8; 32],
}

/// Reads a scanned QR. Upper or lower case, spaces or line breaks around it are fine; anything else is refused.
pub fn read_qr(text: &str) -> Option<QrInfo> {
    let t: String = text.trim().chars().filter(|c| !c.is_whitespace()).collect();
    let rest = t.strip_prefix("SUPERAPP1-").or_else(|| t.strip_prefix("superapp1-"))?;
    let (a, b) = rest.split_once('-')?;
    Some(QrInfo { laptop_id: unhex32(a)?, token: unhex32(b)? })
}

/// A paired phone, as the devices list keeps it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Device {
    /// The phone's public key, in hex.
    pub id: String,
    pub name: String,
    pub paired_ms: u64,
    pub seen_ms: u64,
    /// U4: which way its last request came: "wifi" (home network) or "tunnel" (away). Empty before the first.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub way: String,
}

/// At most this many phones; a new one past it is refused (remove one first).
pub const MAX_DEVICES: usize = 8;

/// The paired phones. Only these may connect after pairing.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Devices {
    pub list: Vec<Device>,
}

impl Devices {
    /// After Ali pressed Allow. Pairing the same phone again keeps one entry (new name, new date).
    pub fn allow(&mut self, phone_id: &[u8; 32], name: &str, now_ms: u64) -> Result<(), &'static str> {
        let id = hex(phone_id);
        let name = clean_name(name);
        if let Some(d) = self.list.iter_mut().find(|d| d.id == id) {
            d.name = name; d.paired_ms = now_ms; d.seen_ms = now_ms;
            return Ok(());
        }
        if self.list.len() >= MAX_DEVICES { return Err("too_many"); }
        self.list.push(Device { id, name, paired_ms: now_ms, seen_ms: now_ms, way: String::new() });
        Ok(())
    }
    pub fn is_paired(&self, phone_id: &[u8; 32]) -> bool {
        let id = hex(phone_id);
        self.list.iter().any(|d| d.id == id)
    }
    /// Remove a phone (Ali tapped Remove and said yes). True when it was there.
    pub fn remove(&mut self, id_hex: &str) -> bool {
        let n = self.list.len();
        self.list.retain(|d| d.id != id_hex);
        n != self.list.len()
    }
    pub fn seen(&mut self, phone_id: &[u8; 32], now_ms: u64) {
        let id = hex(phone_id);
        if let Some(d) = self.list.iter_mut().find(|d| d.id == id) { d.seen_ms = d.seen_ms.max(now_ms); }
    }
    /// Which way a paired phone's request came (only "wifi" or "tunnel" are kept; anything else is ignored).
    pub fn set_way(&mut self, phone_id: &[u8; 32], way: &str) {
        if way != "wifi" && way != "tunnel" { return; }
        let id = hex(phone_id);
        if let Some(d) = self.list.iter_mut().find(|d| d.id == id) { d.way = way.into(); }
    }
    /// Reads the saved list; a damaged file gives an empty list (nothing is paired by mistake).
    pub fn from_json(s: &str) -> Devices {
        let mut d: Devices = serde_json::from_str(s).unwrap_or_default();
        d.list.retain(|x| x.id.len() == 64 && unhex32(&x.id).is_some());
        d.list.truncate(MAX_DEVICES);
        d
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap()
    }
}

/// A phone's name as shown: control characters and direction tricks removed, spaces collapsed, at most 40 letters.
pub fn clean_name(name: &str) -> String {
    let cut = clean_text(name);
    if cut.is_empty() { "Phone".to_string() } else { cut }
}

/// The same cleaning, with no default: "" when nothing visible is left (a site name, S5).
pub fn clean_text(name: &str) -> String {
    let kept: String = name
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .filter(|c| !c.is_control() && !matches!(*c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{61C}' | '\u{FEFF}'))
        .collect();
    let joined = kept.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    joined.chars().take(NAME_MAX).collect()
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn unhex32(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 || !s.is_ascii() { return None; }
    let mut out = [0u8; 32];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}
