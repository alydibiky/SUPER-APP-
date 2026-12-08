//! Which JOB is this message? (Models screen U1: the app picks the model for every task.)
//!
//! A fast first look by code, in under a millisecond, before any model is loaded:
//! a photo → Photos; "second opinion" → SecondOpinion; code → Coding; "in my files" → Search;
//! Egyptian Arabic (or Franco "3ayez") → EgyptianArabic; anything else → General (the Brain).
//! `sure: false` means the signals were weak or mixed: the manager model may look again later.
//! The words are matched after cleaning (no diacritics, one alef, no invisible marks, Western digits),
//! so "عايـــز" and "عَايِز" and "عايز" are the same word, but the user's own text is never changed.

use crate::choose::Job;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detected {
    pub job: Job,
    pub sure: bool,
    /// Short reason codes, e.g. ["egyptian:عايز", "egyptian:ازاي"] (for "What the app decided").
    pub why: Vec<String>,
}

/// Clean text for matching only: lower-case, Arabic letters unified, marks and invisible characters removed.
pub fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let c = match c {
            // diacritics, tatweel, invisible direction marks / joiners / BOM
            '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}' | '\u{061C}' => continue,
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            'ؤ' => 'و',
            'ئ' => 'ي',
            '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
            '۰'..='۹' => char::from(b'0' + (c as u32 - '۰' as u32) as u8),
            '\u{060C}' => ',',
            '\u{061F}' => '?',
            _ => c,
        };
        for l in c.to_lowercase() { out.push(l); }
    }
    out
}

/// Words: letters/digits runs (Arabic and Latin), after cleaning.
fn words(c: &str) -> Vec<&str> {
    c.split(|ch: char| !(ch.is_alphanumeric() || ch == '_')).filter(|w| !w.is_empty()).collect()
}

// Egyptian words (cleaned spelling). Each one alone is a fair sign; two are a sure sign.
const EGY: &[&str] = &[
    "عايز", "عاوز", "عايزه", "عاوزه", "ازاي", "ايه", "دلوقتي", "دلوقت", "كده", "كدا", "مش", "بتاع", "بتاعت", "بتاعي", "بتاعتي", "ليه", "فين",
    "امتي", "بقي", "خلاص", "اوي", "برضه", "برضو", "ماشي", "ده", "دي", "دول", "احنا", "انتو", "حاجه", "عشان", "علشان", "فاكر", "شويه", "مفيش", "مافيش",
    "معلش", "ياريت", "بكره", "النهارده", "ازيك", "اهو", "كمان", "لسه", "زي", "بس", "يلا", "عامل", "تمام", "ايوه",
    "هعمل", "هيعمل", "بيعمل", "بعمل", "بنعمل", "اعمل", "اقدر", "تقدر", "يقدر", "اتأكد", "اتاكد", "جامد", "خالص", "ازاى", "دا", "اللي", "مين", "المفروض", "بتاعتنا", "بتاعنا", "بتاعك", "بتاعه", "بتاعها", "اكتبلي", "قولي", "قوللي", "اشرحلي", "ابعتلي", "هاتلي", "وريني", "اعملي", "شوفلي", "دورلي", "فهمني", "ازاي",
];
// Franco-Arabic (Arabic in Latin letters with numbers): only clear Egyptian words, never short English ones.
const FRANCO: &[&str] = &[
    "3ayez", "3awez", "3ayza", "3awza", "ezay", "ezzay", "izay", "delwa2ty", "dilwa2ti", "delwa2t", "keda", "kda", "msh", "mesh", "leh", "fen", "feen",
    "3shan", "3ashan", "ya3ni", "y3ni", "khalas", "5alas", "awi", "awy", "bokra", "ennaharda", "enaharda", "7aga", "ma3lesh", "m3lsh", "mafeesh", "mafish",
    "ezayak", "ezayek", "dol", "basha", "rady", "keda", "ba2a", "sa7", "ma3a", "ba3d", "b3d", "bardo", "kaman", "tamam", "ahu", "lessa", "lsa", "zay", "yalla", "eh", "ana", "enta", "enty", "e7na", "howa", "heya", "bta3", "beta3", "momken",
];
// Formal (standard) Arabic words: these point to the Brain, which answers formal Arabic well.
const FORMAL: &[&str] = &["سوف", "لماذا", "ماذا", "كيف", "هذا", "هذه", "الذي", "التي", "اريد", "لكن", "ليس", "اين", "متي", "اود", "يرجي", "الرجاء", "هل", "ذلك", "تلك", "لقد", "قد", "ثم", "حيث", "انني", "نحن"];

const CODE_WORDS: &[&str] = &[
    "code", "coding", "bug", "debug", "python", "javascript", "typescript", "rust", "java", "sql", "html", "css", "regex", "compile", "compiler", "function",
    "script", "api", "json", "react", "tauri", "cargo", "npm", "powershell", "bash", "vba", "macro", "kotlin", "swift", "c#", "c++", "golang", "github", "git",
    "كود", "برمجه", "باج", "سكريبت", "بايثون", "جافا", "دالة", "داله", "فانكشن", "ماكرو",
];
const SEARCH_PHRASES: &[&str] = &[
    "in my files", "in my documents", "in my books", "in my notes", "in my pdf", "in the pdf", "in the book", "in my library", "search my", "find in my",
    "where did i", "which file", "which document", "in my emails", "from my files",
    "في ملفاتي", "في الملفات بتاعتي", "في كتبي", "في الكتاب", "في المكتبه", "في الملف", "في ملف", "في الملاحظات", "في المستندات", "دور في", "ابحث في", "دورلي", "دور لي",
    "fe el file", "fel file", "fe el pdf", "fel pdf", "fe kotby", "fel ketab",
];
const SECOND: &[&str] = &[
    "second opinion", "double check", "double-check", "check this answer", "check your answer", "another opinion", "verify this answer",
    "رأي تاني", "راي تاني", "رأي ثاني", "راي ثاني", "رأي تانى", "راي تانى", "اتأكد من الاجابه", "اتاكد من الاجابه", "راجع الاجابه", "رأيك التاني", "راي اخر",
    "ra2y tany", "rai tany",
];
const PHOTO_PHRASES: &[&str] = &[
    "this photo", "this picture", "this image", "the photo", "the picture", "the image", "in the photo", "screenshot",
    "الصوره دي", "الصوره ديه", "في الصوره", "الصوره", "صوره", "الاسكرين", "سكرين شوت", "el sora", "elsora", "el soora",
];

/// The word lists are written the normal way; they are cleaned the same way as the message before comparing.
pub(crate) fn in_list(w: &str, list: &[&str]) -> bool {
    let bare = strip_prefixes(w);
    list.iter().any(|x| { let x = clean(x); x == w || x == bare })
}

/// "الكود", "والكود", "بالكود", "للكود" → "كود" (found by the generator: "الباج" was not seen as "باج").
pub(crate) fn strip_prefixes(w: &str) -> &str {
    for p in ["وال", "بال", "فال", "كال", "لل", "ال"] {
        if let Some(rest) = w.strip_prefix(p) {
            if rest.chars().count() >= 2 { return rest; }
        }
    }
    w
}

/// A Latin word that uses Franco digits for Arabic letters: 3ayez, far2, yesht8al, 7aga, e7na.
fn franco_digit_word(w: &str) -> bool {
    let letters = w.chars().filter(|c| c.is_ascii_alphabetic()).count();
    letters >= 2 && w.chars().all(|c| c.is_ascii_alphanumeric()) && w.chars().any(|c| matches!(c, '2' | '3' | '5' | '7' | '8' | '9'))
        && !w.chars().all(|c| c.is_ascii_digit())
}

pub(crate) fn has_phrase(c: &str, list: &[&str]) -> Option<String> {
    list.iter().map(|p| clean(p)).find(|p| contains_bounded(c, p))
}

/// `p` appears in `c` with no letter or digit just before or after it (so "eh" doesn't match "when").
fn contains_bounded(c: &str, p: &str) -> bool {
    let mut from = 0;
    while let Some(i) = c[from..].find(p) {
        let s = from + i;
        let e = s + p.len();
        let before = c[..s].chars().next_back();
        let after = c[e..].chars().next();
        let ok = |ch: Option<char>| ch.is_none_or(|ch| !(ch.is_alphanumeric() || ch == '_'));
        if ok(before) && ok(after) { return true; }
        from = s + c[s..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

/// How code-like the text looks (0 = not at all). Fences and real syntax count most.
fn code_score(raw: &str, c: &str, ws: &[&str]) -> (u32, Vec<String>) {
    let mut s = 0;
    let mut why = Vec::new();
    if raw.contains("```") { s += 3; why.push("code:fence".into()); }
    let syntax = ["def ", "fn ", "function ", "=>", "#include", "import ", "console.log", "println!", "public static", "select * from", "</", "/>", "traceback (most recent call last)", "error[e", "exception:", "npm err", "segmentation fault", "syntaxerror", "typeerror", "undefined is not"];
    for k in syntax {
        if c.contains(k) { s += 2; why.push(format!("code:{}", k.trim())); break; }
    }
    let lines_with_semicolon = raw.lines().filter(|l| { let t = l.trim_end(); t.ends_with(';') || t.ends_with('{') || t.ends_with('}') }).count();
    if lines_with_semicolon >= 2 { s += 2; why.push("code:lines".into()); }
    // camelCase names (useEffect, getElementById) only appear in code
    if raw.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w.len() >= 5 && w.starts_with(|c: char| c.is_ascii_lowercase()) && w.chars().skip(1).any(|c| c.is_ascii_uppercase()) && w.chars().any(|c| c.is_ascii_lowercase())) {
        s += 1; why.push("code:camelCase".into());
    }
    let mut seen: Vec<&str> = ws.iter().copied().filter(|w| in_list(w, CODE_WORDS)).collect();
    seen.dedup();
    for w in seen.iter().take(2) { s += 1; why.push(format!("code:{w}")); }
    for ext in [".py", ".js", ".ts", ".tsx", ".rs", ".java", ".cs", ".cpp", ".html", ".css", ".sql", ".ps1", ".sh", ".vba", ".json"] {
        if c.split_whitespace().any(|t| t.trim_matches(|ch: char| !ch.is_alphanumeric() && ch != '.' && ch != '_').ends_with(ext) && t.len() > ext.len()) { s += 1; why.push(format!("code:{ext}")); break; }
    }
    (s, why)
}

fn arabic_share(c: &str) -> f32 {
    let letters: Vec<char> = c.chars().filter(|ch| ch.is_alphabetic()).collect();
    if letters.is_empty() { return 0.0; }
    letters.iter().filter(|ch| ('\u{0600}'..='\u{06FF}').contains(*ch) || ('\u{0750}'..='\u{077F}').contains(*ch)).count() as f32 / letters.len() as f32
}

/// The first look. `has_image`: a photo is attached to the message.
pub fn detect(text: &str, has_image: bool) -> Detected {
    // one space between words, so a line break inside "رأي تاني" still matches (found by the generator)
    let c = clean(text).split_whitespace().collect::<Vec<_>>().join(" ");
    let ws = words(&c);
    let d = |job, sure, why: Vec<String>| Detected { job, sure, why };
    if let Some(p) = has_phrase(&c, SECOND) { return d(Job::SecondOpinion, true, vec![format!("second:{p}")]); }
    if has_image { return d(Job::Photos, true, vec!["photo:attached".into()]); }
    let (code, code_why) = code_score(text, &c, &ws);
    if code >= 2 { return d(Job::Coding, true, code_why); }
    if let Some(p) = has_phrase(&c, SEARCH_PHRASES) { return d(Job::Search, true, vec![format!("search:{p}")]); }
    if let Some(p) = has_phrase(&c, PHOTO_PHRASES) { return d(Job::Photos, false, vec![format!("photo:{p}"), "photo:none_attached".into()]); }
    if code == 1 { return d(Job::Coding, false, code_why); }
    // Egyptian vs formal: count the words of each kind. Franco words count as Egyptian too, so a
    // mixed message ("لو سمحت delwa2ty 3ayez plan") is seen as one (found by the generator).
    let egy: Vec<&str> = ws.iter().copied().filter(|w| in_list(w, EGY)).collect();
    let formal = ws.iter().filter(|w| in_list(w, FORMAL)).count();
    let franco: Vec<&str> = ws.iter().copied().filter(|w| in_list(w, FRANCO) || franco_digit_word(w)).collect();
    // Franco needs a clear sign: a Franco-digit word (3ayez, far2) or a long Franco word, plus one more word,
    // so normal English ("eh", "ana", "mp3") never counts alone.
    let franco_ok = franco.len() >= 2 && franco.iter().any(|w| franco_digit_word(w) || w.len() >= 5);
    let franco_n = if franco_ok { franco.len() } else { 0 };
    let ar = arabic_share(&c);
    let why_egy = || egy.iter().chain(franco.iter()).take(3).map(|w| format!("egyptian:{w}")).collect::<Vec<_>>();
    if ar >= 0.3 || franco_ok {
        let n = egy.len() + franco_n;
        if n > 0 && n > formal { return d(Job::EgyptianArabic, n >= 2 || formal == 0, why_egy()); }
        if formal > 0 { return d(Job::General, true, vec!["arabic:formal".into()]); }
        // Arabic without clear markers: the Brain answers, but the manager model may look again.
        return d(Job::General, false, vec!["arabic:unclear".into()]);
    }
    d(Job::General, true, vec!["general".into()])
}
