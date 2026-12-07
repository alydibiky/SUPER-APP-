//! `make_file`: Word, Excel, PowerPoint and PDF files made in the chat, like Claude (F-AI + F-U1–U4,
//! Ali's word 2026-12-05). The AI writes the content, the layout and the Excel formulas as a spec;
//! code builds the file (app/sidecar/files/maker.py) and checks it:
//! - F-U2: every formula is worked out again by code; a failed one goes back to the AI to fix (up to
//!   3 tries), then the card says which failed. The worked-out values go into the number check.
//! - F-U3: a money file (quote, invoice, prices; or any file with a currency in it) shows Ali the
//!   numbers code worked out first: "Looks right, make it" / "Edit". Nothing is saved before his tap.
//! - F-U4: saved in Documents/Super App, never replacing a file ("Quote (2).xlsx").
//! - F-U1: the chat shows a file card with Open / Folder; a company template from
//!   Documents/Super App/Templates is used when the AI names one.

use crate::code_tool::{save_unique, CodeAsk};
use crate::tool_box::ToolNote;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use superapp_engine::agent::{ToolOut, ToolSpec};
use superapp_engine::stream::ToolCall;

pub const MAX_TRIES: usize = 3;
pub const WAIT: Duration = Duration::from_secs(60);

pub struct FileTool {
    pub python: PathBuf,
    pub maker: PathBuf,
    /// Where files are built before saving (the app's own folder).
    pub work: PathBuf,
    /// Documents/Super App
    pub save_dir: PathBuf,
    /// Documents/Super App/Templates
    pub templates: PathBuf,
    /// PDF-U1: the browser engine that prints PDFs (Edge on Windows; Chromium while developing).
    pub browser: Option<PathBuf>,
    /// Page problems of earlier tries in this answer, shown as "fixed before showing you".
    pub fixed: std::sync::Mutex<Vec<[String; 3]>>,
    /// DS2: the brand kit folder (brand.json + logo), used by designed decks.
    pub brand: Option<PathBuf>,
    /// DS2a: the assistant in use this answer sets the deck's theme (code sets it, not the AI).
    pub theme: std::sync::Mutex<Option<String>>,
    /// DS3: the look Ali picked for this answer's deck (kept for the design check's retries).
    pub look: std::sync::Mutex<Option<String>>,
    /// DOC-U4: the app's tools folder (`<data>/tools`), where LibreOffice is unpacked after Ali's OK.
    /// Looked up at every file, so a copy downloaded a minute ago is used at once. None = never look.
    pub tools: Option<PathBuf>,
}

/// DS3: one of the three looks: a picture of the real first slide made in it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct LookView {
    /// nile | steel | blueprint | desert | plain | brand | custom | <colours>+<style>
    pub look: String,
    pub label: String,
    pub colors: Vec<String>,
    pub fonts: Vec<String>,
    /// data:image/svg+xml;base64,… (shown in an <img>, where it can't run anything)
    pub picture: String,
}

/// DS3/DS3b: "Here are 3 looks for the first slide": Use this / Mix / 3 more.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct LooksAsk {
    pub id: u64,
    pub looks: Vec<LookView>,
    /// more looks are left for "3 more"
    pub more: bool,
    pub round: u32,
}

pub const MAX_LOOK_ROUNDS: u32 = 12;

/// Ali's answer to a looks question, checked against what was offered. "use:<look>", "mix:<colours of>+<style of>",
/// "more"; anything else (or Stop) is None.
#[derive(Clone, Debug, PartialEq)]
pub enum LookAnswer { Use(String), Mix(String), More }

pub fn look_answer(offered: &[LookView], more: bool, a: &str) -> Option<LookAnswer> {
    let has = |x: &str| offered.iter().any(|l| l.look == x);
    if let Some(l) = a.strip_prefix("use:") { return has(l).then(|| LookAnswer::Use(l.to_string())); }
    if a == "more" { return more.then_some(LookAnswer::More); }
    let (c, st) = a.strip_prefix("mix:")?.split_once('+')?;
    // a mix is made only from the looks on the screen: the colours of one, the style of another
    let colour_of = |l: &str| l.split('+').next().unwrap_or("").to_string();
    let style_of = |l: &str| { let s = l.rsplit('+').next().unwrap_or(""); if s == "brand" || s == "custom" { "plain".to_string() } else { s.to_string() } };
    if !offered.iter().any(|l| colour_of(&l.look) == c) || !offered.iter().any(|l| style_of(&l.look) == st) { return None; }
    if c == "custom" { return None; } // the AI's one-off colours can't be mixed
    Some(LookAnswer::Mix(if c == st { c.to_string() } else { format!("{c}+{st}") }))
}

/// DS1 + DS5: the design brief the AI wrote (as code read it) and the design check's score.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct DesignView {
    pub score: u32,
    pub pass: bool,
    /// [name, points, of]: fit, words, contrast, fonts, margins, variety, visuals
    pub checks: Vec<(String, f64, u32)>,
    /// [slide ("0" = the whole deck), what, detail]
    pub problems: Vec<[String; 3]>,
    pub theme: String,
    pub mood: String,
    pub colors: Vec<String>,
    pub fonts: Vec<String>,
    pub motif: String,
    pub layouts: Vec<String>,
    /// what code changed in the brief (e.g. a text colour that couldn't be read)
    pub changed: Vec<String>,
}

pub fn design_view(r: &Value) -> Option<DesignView> {
    let d = r.get("design")?;
    let b = &d["brief"];
    let strs = |v: &Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(|x| x.chars().take(200).collect()).collect() };
    Some(DesignView {
        score: d["score"].as_u64().unwrap_or(0).min(100) as u32,
        pass: d["pass"] == true,
        checks: d["checks"].as_array().into_iter().flatten().map(|c| (c["name"].as_str().unwrap_or("").to_string(), c["points"].as_f64().unwrap_or(0.0), c["of"].as_u64().unwrap_or(0) as u32)).collect(),
        problems: d["problems"].as_array().into_iter().flatten().take(40).map(|p| [p["slide"].as_u64().unwrap_or(0).to_string(), p["what"].as_str().unwrap_or("").to_string(), p["detail"].as_str().unwrap_or("").chars().take(120).collect()]).collect(),
        theme: b["theme"].as_str().unwrap_or("").into(),
        mood: b["mood"].as_str().unwrap_or("").chars().take(200).collect(),
        colors: strs(&b["colors"]),
        fonts: strs(&b["fonts"]),
        motif: b["motif"].as_str().unwrap_or("").into(),
        layouts: strs(&b["layouts"]),
        changed: strs(&b["changed"]),
    })
}

/// The file card (saved with the chat).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct FileDetail {
    pub kind: String,
    pub name: String,
    /// Full path where it was saved ("" if not saved).
    pub path: String,
    pub size: u64,
    pub formulas: u64,
    pub formulas_ok: u64,
    /// [where, formula, why]
    pub failed: Vec<[String; 3]>,
    /// F-U3: [label, value, cell]
    pub money: Vec<[String; 3]>,
    pub rtl: bool,
    pub template: String,
    pub tries: usize,
    /// DOC-U2/U3: pages, small pictures of the first pages (data: URLs), what code checked,
    /// and what it found: [page ("0" = the whole file), what (missing / edge / empty), detail].
    #[serde(default)]
    pub pages: u32,
    #[serde(default)]
    pub pictures: Vec<String>,
    #[serde(default)]
    pub checked: Vec<String>,
    #[serde(default)]
    pub problems: Vec<[String; 3]>,
    /// Problems found on earlier tries that the AI fixed before Ali saw the file.
    #[serde(default)]
    pub fixed: Vec<[String; 3]>,
    /// DS1 + DS5: designed decks: the brief and the design check.
    #[serde(default)]
    pub design: Option<DesignView>,
    /// DS-W: the look a Word or PDF page got ("" = a company template or none).
    #[serde(default)]
    pub paper: String,
    /// DOC-U4: why a Word file has no page pictures: "office_missing" (the card offers LibreOffice),
    /// "office_slow" / "office_failed" (LibreOffice is there but couldn't draw it); "" = pictured.
    #[serde(default)]
    pub office: String,
}

/// The templates Ali keeps (plain files only, newest names first is not needed: sorted by name).
pub fn templates(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten()
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|n| !n.starts_with('.') && !n.starts_with("~$") && [".docx", ".xlsx", ".pptx"].iter().any(|x| n.to_lowercase().ends_with(x)))
        .collect();
    v.sort();
    v.truncate(40);
    v
}

pub const ICONS: &str = "award, banknote, building-2, calendar, chart-column, circle-check, clock, construction, factory, file-text, fuel, gauge, globe, handshake, hard-hat, mail, map-pin, package, phone, route, ruler, settings, shield-check, star, tag, target, timer, trending-up, truck, users, weight, wrench";

pub fn spec(templates: &[String]) -> ToolSpec {
    let cell = json!({ "description": "number, text, a formula like \"=B2*C2\", null, or {\"v\": value, \"bold\": true, \"fmt\": \"#,##0.00\"}" });
    let rows = json!({ "type": "array", "items": { "type": "array", "items": cell } });
    let t = if templates.is_empty() { "Ali has no company templates yet.".to_string() } else { format!("Ali's company templates (use one when it fits, by exact name): {}.", templates.join(", ")) };
    ToolSpec {
        name: "make_file".into(),
        description: format!("Make a Word (docx), Excel (xlsx), PowerPoint (pptx) or PDF file for Ali, the way Claude does. You write all the content and the Excel formulas; code builds the file, works every formula out again and saves it in Documents/Super App (never replacing a file). Use formulas for every total so code can check them; in Word/PDF/PowerPoint tables a formula uses the table's own cells (A1 = top-left). Set money for quotes, invoices and prices: Ali sees code's numbers first. Set rtl for Arabic. PDFs can be Arabic or English (printed right to left when Arabic). After a PDF is made, code reads every page back: a word or number missing, cut off at the edge (e.g. a table with too many columns) or an empty page comes back to you to fix. PowerPoint without a template is DESIGNED (DS1): first write the design brief (design: theme nile = calm premium teal and gold, steel = site yellow and black, blueprint = technical blue, desert = warm sand and terracotta, plain = white and one blue, brand = Ali's brand kit; or your own colors {{bg, ink, accent, second}} as #RRGGBB; mood; motif mobile, tower, hook or none). Then give every slide a layout and its parts: title {{kicker, title, sub}}, big {{kicker, big: one number, title, parts: the sum as a list of its pieces}}, chart {{title = the finding, chart: {{type bar|column|line|pie, rows: [[label, number]]}}}}, process {{title, steps (2-6), highlight}}, three {{title, items: [{{value, label, icon}}] (2-4)}}, bullets {{title, bullets (at most 6, short), icon}}, table {{title, table}}, compare {{title, left/right: {{title, bullets}}}}, closing {{title, sub}}. Icons: {icons}. No two slides in a row with the same layout; a chart, icon, number, table or drawing on at least half the slides; at most 40 words a slide. Before the deck is made, Ali sees its first slide in three looks and picks one (code applies it; you don't choose again). Word and PDF made without a template get the same look (design.theme; code draws the header band with Ali's brand name, the heading colours, the total rows and the fonts). Code draws it, fits every text and scores the saved deck out of 100 (text fits, words, contrast, fonts, margins, variety, visuals): under 85, or any text missing, cut, overlapping or unreadable, comes back to you to fix. {t}", icons = ICONS),
        parameters: json!({
            "type": "object",
            "properties": {
                "type": { "type": "string", "enum": ["docx", "xlsx", "pptx", "pdf"] },
                "name": { "type": "string", "description": "File name, e.g. \"Quote Al-Sayer\"" },
                "title": { "type": "string" },
                "rtl": { "type": "boolean", "description": "Arabic, right to left" },
                "money": { "type": "boolean", "description": "A quote, invoice or prices" },
                "template": { "type": "string", "description": "One of Ali's templates, exact name" },
                "accent": { "type": "string", "description": "pdf: heading colour as #RRGGBB (optional)" },
                "sheets": { "type": "array", "description": "xlsx", "items": { "type": "object", "properties": {
                    "name": { "type": "string" }, "rows": rows.clone(),
                    "widths": { "type": "array", "items": { "type": "number" } },
                    "formats": { "type": "object", "description": "column letter → Excel number format" } } } },
                "blocks": { "type": "array", "description": "docx/pdf: {\"h1\"}, {\"h2\"}, {\"p\"}, {\"bullets\": [..]}, {\"table\": {\"rows\": [[..]]}}", "items": { "type": "object" } },
                "design": { "type": "object", "description": "pptx design brief: {theme, mood, motif, colors}", "properties": {
                    "theme": { "type": "string", "enum": ["nile", "steel", "blueprint", "desert", "plain", "brand", "custom"] },
                    "mood": { "type": "string" },
                    "motif": { "type": "string", "enum": ["mobile", "tower", "hook", "none"] },
                    "colors": { "type": "object", "description": "{bg, ink, accent, second} as #RRGGBB" } } },
                "slides": { "type": "array", "description": "pptx: {\"layout\", \"title\", parts of that layout, \"notes\"}", "items": { "type": "object" } }
            },
            "required": ["type", "name"]
        }),
    }
}

/// Run maker.py once: spec in, report out (a new folder per call, removed after).
pub fn build(python: &Path, maker: &Path, out: &Path, templates: &Path, browser: Option<&Path>, brand: Option<&Path>, spec: &Value) -> Result<Value, String> {
    build_with(python, maker, out, templates, browser, brand, spec, None, None)
}

#[allow(clippy::too_many_arguments)]
fn build_with(python: &Path, maker: &Path, out: &Path, templates: &Path, browser: Option<&Path>, brand: Option<&Path>, spec: &Value, looks: Option<String>, office: Option<&Path>) -> Result<Value, String> {
    std::fs::create_dir_all(out).map_err(|e| format!("disk: {e}"))?;
    let mut cmd = crate::code_tool::python_cmd(python);
    cmd.arg(maker).arg(out).arg(templates);
    if let Some(l) = looks { cmd.arg(format!("--looks={l}")); }
    if let Some(b) = browser { cmd.arg(format!("--browser={}", b.display())); }
    if let Some(b) = brand.filter(|b| b.is_dir()) { cmd.arg(format!("--brand={}", b.display())); }
    if let Some(o) = office { cmd.arg(format!("--office={}", o.display())); }
    run_json(cmd, &spec.to_string(), WAIT).map_err(|e| if e == "slow" { "the file maker took too long".into() } else if e == "no_answer" { "the file maker gave no answer".into() } else { e })
}

/// Start a Python helper, send `input` on stdin, wait at most `wait`, read one JSON answer from stdout.
/// Shared by the file maker (make_file) and your-own-files (own_file). Errors: "slow", "no_answer", or start/send.
pub fn run_json(mut cmd: Command, input: &str, wait: Duration) -> Result<Value, String> {
    let mut c = cmd
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|e| format!("start: {e}"))?;
    c.stdin.take().ok_or("no stdin")?.write_all(input.as_bytes()).map_err(|e| format!("send: {e}"))?;
    let mut stdout = c.stdout.take().ok_or("no stdout")?;
    let reader = std::thread::spawn(move || { let mut s = String::new(); let _ = std::io::Read::read_to_string(&mut stdout, &mut s); s });
    let t0 = Instant::now();
    loop {
        match c.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if t0.elapsed() > wait => { let _ = c.kill(); let _ = c.wait(); return Err("slow".into()); }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(e.to_string()),
        }
    }
    let s = reader.join().unwrap_or_default();
    serde_json::from_str(s.trim()).map_err(|_| "no_answer".to_string())
}

static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A look name is plain letters and one "+" at most (it goes on the maker's command line).
fn plain_look(l: &str) -> bool { !l.is_empty() && l.len() <= 40 && l.chars().all(|c| c.is_ascii_lowercase() || c == '+') && l.matches('+').count() <= 1 }

impl FileTool {
    /// DS3: the first slide in three looks; for each answer of Ali's, the next round (3 more, a mix).
    /// Some(look) = his pick; None = he stopped; Err = the pictures couldn't be made (the deck is made
    /// in the brief's own look, as before).
    fn pick_look(&self, spec: &Value, choose: &mut dyn FnMut(LooksAsk) -> Option<String>) -> Result<Option<String>, String> {
        let (mut shown, mut first): (Vec<String>, Vec<String>) = (vec![], vec![]);
        for round in 1..=MAX_LOOK_ROUNDS {
            let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_nanos()).unwrap_or(0);
            let out = self.work.join(format!("looks-{}-{stamp}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
            let arg = format!("{};{}", shown.iter().filter(|x| plain_look(x)).cloned().collect::<Vec<_>>().join(","), first.iter().filter(|x| plain_look(x)).cloned().collect::<Vec<_>>().join(","));
            let r = build_with(&self.python, &self.maker, &out, &self.templates, None, self.brand.as_deref(), spec, Some(arg), None);
            let _ = std::fs::remove_dir_all(&out);
            let r = r?;
            if r["ok"] != true { return Err(r["refused"].as_str().unwrap_or("failed").to_string()); }
            let s = |v: &Value| v.as_str().unwrap_or("").to_string();
            let looks: Vec<LookView> = r["looks"].as_array().into_iter().flatten()
                .map(|l| LookView { look: s(&l["look"]), label: s(&l["label"]).chars().take(80).collect(), colors: l["colors"].as_array().into_iter().flatten().map(&s).take(4).collect(), fonts: l["fonts"].as_array().into_iter().flatten().map(&s).take(2).collect(), picture: s(&l["picture"]) })
                .filter(|l| plain_look(&l.look) && l.picture.starts_with("data:image/svg+xml;base64,") && l.picture.len() < 3_000_000)
                .take(3).collect();
            if looks.is_empty() { return Err("no_looks".into()); }
            let more = r["more"] == true;
            let answer = choose(LooksAsk { id: 0, looks: looks.clone(), more, round });
            match answer.as_deref().and_then(|a| look_answer(&looks, more, a)) {
                Some(LookAnswer::Use(l)) => return Ok(Some(l)),
                Some(LookAnswer::More) => { shown.extend(looks.iter().map(|l| l.look.clone())); first.clear(); }
                // the mix is shown first, next to this round's looks, before anything is made
                Some(LookAnswer::Mix(m)) => { first = std::iter::once(m).chain(looks.iter().map(|l| l.look.clone())).collect(); }
                None => return Ok(None),
            }
        }
        Ok(None)
    }

    /// One `make_file` call. `ask` shows Ali the money numbers and waits: true = "Looks right, make it".
    /// `choose` shows him the three looks of a designed deck and waits for his pick (DS3/DS3b).
    pub fn run(&self, c: &ToolCall, failed: &mut usize, ask: &mut dyn FnMut(CodeAsk) -> bool, choose: &mut dyn FnMut(LooksAsk) -> Option<String>, note: &mut Option<ToolNote>) -> ToolOut {
        let mut spec: Value = serde_json::from_str(&c.arguments).unwrap_or(json!({}));
        let kind = spec["type"].as_str().unwrap_or("").to_lowercase();
        if let Some(theme) = self.theme.lock().unwrap_or_else(|e| e.into_inner()).clone() {
            if spec.is_object() {
                if !spec["design"].is_object() { spec["design"] = json!({}); }
                spec["design"]["theme"] = json!(theme);
                if let Some(d) = spec["design"].as_object_mut() { d.remove("colors"); } // the assistant's look, not a one-off mix
            }
        }
        if *failed == 0 { self.fixed.lock().unwrap_or_else(|e| e.into_inner()).clear(); } // a new answer
        let mut n = ToolNote { tool: "make_file".into(), input: spec["name"].as_str().unwrap_or("").chars().take(120).collect(), ..Default::default() };
        let mut d = FileDetail { kind: kind.clone(), tries: *failed + 1, template: spec["template"].as_str().unwrap_or("").into(), ..Default::default() };
        let finish = |n: &mut ToolNote, d: FileDetail, out: &str, ok: bool, note: &mut Option<ToolNote>| { n.ok = ok; n.output = out.into(); n.file = Some(Box::new(d)); *note = Some(n.clone()); };
        if *failed >= MAX_TRIES {
            finish(&mut n, d, "stopped", false, note);
            return ToolOut::err("3 tries failed already: don't make the file again; tell Ali plainly which formulas failed and why");
        }
        // DS3/DS3b: every designed deck starts with Ali picking one of three looks of its first slide
        // (his assistant's look is the first one); the retries of the same answer keep his pick
        if kind == "pptx" && spec["template"].as_str().unwrap_or("").is_empty() && spec["slides"].as_array().is_some_and(|a| !a.is_empty()) {
            if *failed == 0 { *self.look.lock().unwrap_or_else(|e| e.into_inner()) = None; }
            let have = self.look.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let look = match have {
                Some(l) => Some(l),
                None => match self.pick_look(&spec, choose) {
                    Ok(Some(l)) => Some(l),
                    Ok(None) => {
                        finish(&mut n, d, "looks_stopped", false, note);
                        return ToolOut::err("Ali didn't pick a look: the deck was NOT made. Ask him what he'd like, then make it again");
                    }
                    Err(_) => None, // no pictures: the brief's own look, as before DS3
                },
            };
            if let Some(l) = look {
                *self.look.lock().unwrap_or_else(|e| e.into_inner()) = Some(l.clone());
                if spec.is_object() { spec["_look"] = json!(l); }
            }
        }
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_nanos()).unwrap_or(0);
        let out = self.work.join(format!("make-{}-{stamp}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        let office = self.tools.as_deref().and_then(crate::office::find).map(|(p, _)| p);
        let r = build_with(&self.python, &self.maker, &out, &self.templates, self.browser.as_deref(), self.brand.as_deref(), &spec, None, office.as_deref());
        let clean = || { let _ = std::fs::remove_dir_all(&out); };
        let r = match r {
            Ok(r) => r,
            Err(e) => { clean(); finish(&mut n, d, "refused:maker", false, note); return ToolOut::err(&format!("not made: {e}")); }
        };
        if r["ok"] != true {
            clean();
            let why = r["refused"].as_str().unwrap_or("failed").to_string();
            finish(&mut n, d, &format!("refused:{why}"), false, note);
            let help = match why.as_str() {
                "pdf_engine" | "pdf_engine_failed" | "pdf_engine_slow" => "the PDF printer (Microsoft Edge's engine) isn't working on this laptop: offer Ali the same file as Word (docx) instead",
                "template" => "that template isn't in Ali's Templates folder: use one listed, or none",
                "type" => "type must be docx, xlsx, pptx or pdf",
                _ => "check the spec and try again",
            };
            return ToolOut { content: json!({ "ok": false, "refused": why, "detail": r["detail"], "next": help }).to_string(), ok: false };
        }
        d.name = r["name"].as_str().unwrap_or("").into();
        d.size = r["size"].as_u64().unwrap_or(0);
        d.formulas = r["formulas"].as_u64().unwrap_or(0);
        d.formulas_ok = r["formulas_ok"].as_u64().unwrap_or(0);
        d.rtl = r["rtl"] == true;
        let three = |v: &Value, keys: [&str; 3]| -> [String; 3] { keys.map(|k| v[k].as_str().unwrap_or("").to_string()) };
        d.failed = r["failed"].as_array().into_iter().flatten().map(|f| three(f, ["where", "formula", "why"])).collect();
        d.money = r["money_lines"].as_array().into_iter().flatten().filter_map(|l| l.as_array()).map(|l| [0, 1, 2].map(|i| l.get(i).and_then(|x| x.as_str()).unwrap_or("").to_string())).collect();
        d.pages = r["pages"].as_u64().unwrap_or(0) as u32;
        d.pictures = r["pictures"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).filter(|x| x.starts_with("data:image/jpeg;base64,") || x.starts_with("data:image/svg+xml;base64,")).take(4).map(String::from).collect();
        d.checked = r["checked"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(String::from).collect();
        d.problems = r["problems"].as_array().into_iter().flatten().map(|p| [p["page"].as_u64().unwrap_or(0).to_string(), p["what"].as_str().unwrap_or("").to_string(), p["detail"].as_str().unwrap_or("").to_string()]).collect();
        d.fixed = self.fixed.lock().unwrap_or_else(|e| e.into_inner()).clone();
        d.design = design_view(&r);
        d.paper = r["paper"]["theme"].as_str().unwrap_or("").chars().take(80).collect();
        d.office = r["office"].as_str().filter(|o| ["office_missing", "office_slow", "office_failed"].contains(o)).unwrap_or("").into();
        let built = PathBuf::from(r["path"].as_str().unwrap_or(""));
        // DOC-U2: a page problem (a word missing or cut off at the edge, an empty page) goes back to the AI first
        if !d.problems.is_empty() && *failed + 1 < MAX_TRIES {
            *failed += 1;
            clean();
            let left = MAX_TRIES - *failed;
            let probs = d.problems.clone();
            self.fixed.lock().unwrap_or_else(|e| e.into_inner()).extend(probs.iter().cloned());
            finish(&mut n, d, "pages_failed", false, note);
            return ToolOut { content: json!({ "ok": false, "page_problems": probs, "next": format!("the made pages were checked and these words are missing, cut off at the page edge, or a page is empty: shorten long lines, split wide tables (fewer columns or shorter cells), then call make_file again ({left} tries left)") }).to_string(), ok: false };
        }
        // DS5: a deck that fails the design check (score under 85, or text missing, cut, overlapping or
        // unreadable) goes back to the AI with the list, within the same tries
        if let Some(dv) = d.design.clone().filter(|dv| !dv.pass) {
            if *failed + 1 < MAX_TRIES {
                *failed += 1;
                clean();
                let left = MAX_TRIES - *failed;
                self.fixed.lock().unwrap_or_else(|e| e.into_inner()).extend(dv.problems.iter().cloned());
                finish(&mut n, d, "design_failed", false, note);
                return ToolOut { content: json!({ "ok": false, "design_score": dv.score, "design_problems": dv.problems, "next": format!("the saved deck was checked like a designer would: score {}/100 (85 needed) and these problems (slide, what, detail). too_much_text / too_many_words: shorten or split the slide; overlap / margin: use the layouts as given; contrast: pick colours that read; same_layout: use a different layout; visuals: add a chart, icon, big number or drawing; missing: a word you wrote isn't in the deck. Fix them and call make_file again ({left} tries left)", dv.score) }).to_string(), ok: false };
            }
        }
        // F-U2: a failed formula goes back to the AI first (its last try is saved, with the failures shown)
        if !d.failed.is_empty() && *failed + 1 < MAX_TRIES {
            *failed += 1;
            clean();
            let left = MAX_TRIES - *failed;
            let fails = d.failed.clone();
            finish(&mut n, d, "formulas_failed", false, note);
            return ToolOut { content: json!({ "ok": false, "formulas_failed": fails, "next": format!("fix these formulas and call make_file again ({left} tries left); only SUM, AVERAGE, MIN, MAX, COUNT, COUNTA, ROUND, ROUNDUP, ROUNDDOWN, ABS, INT, MOD, SQRT, POWER, PRODUCT, SUMPRODUCT, IF, IFERROR, AND, OR, NOT, CONCAT are checked") }).to_string(), ok: false };
        }
        // F-U3: money → Ali sees code's numbers before anything is saved
        if r["money"] == true {
            let q = CodeAsk { id: 0, why: "money".into(), purpose: d.name.clone(), code: String::new(), files: vec![], money: d.money.clone(), facts: vec![] };
            if !ask(q) {
                clean();
                finish(&mut n, d, "money_no", false, note);
                return ToolOut::err("Ali tapped Edit: the file was NOT made. Ask him what to change, then make it again");
            }
        }
        let saved = save_unique(&self.save_dir, &d.name, &built);
        clean();
        match saved {
            Ok(p) => {
                d.path = p.display().to_string();
                d.name = p.file_name().and_then(|x| x.to_str()).unwrap_or("").to_string();
                let failed_n = d.failed.len();
                let out = if failed_n == 0 { "saved" } else { "saved_with_failures" };
                if failed_n > 0 { *failed = MAX_TRIES; } // the last try is saved: no more files this answer
                let result = json!({ "ok": true, "saved_as": d.path, "formulas": d.formulas, "formulas_ok": d.formulas_ok, "failed": d.failed, "values": r["values"] });
                finish(&mut n, d, out, true, note);
                ToolOut::ok(result)
            }
            Err(e) => { finish(&mut n, d, "refused:disk", false, note); ToolOut::err(&format!("couldn't save: {e}")) }
        }
    }
}

/// PDF-U1: the browser engine that prints PDFs. On Windows, Microsoft Edge (part of Windows 11, the same
/// engine as the app's WebView2); while developing, SUPERAPP_BROWSER or the test Chromium.
pub fn find_browser() -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = vec![];
    if let Some(p) = std::env::var_os("SUPERAPP_BROWSER") { c.push(p.into()); }
    if cfg!(windows) {
        for v in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
            if let Some(base) = std::env::var_os(v) { c.push(PathBuf::from(base).join("Microsoft").join("Edge").join("Application").join("msedge.exe")); }
        }
    } else {
        c.extend(["/opt/pw-browsers/chromium", "/usr/bin/chromium", "/usr/bin/chromium-browser", "/usr/bin/google-chrome", "/usr/bin/microsoft-edge"].map(PathBuf::from));
    }
    c.into_iter().find(|p| p.is_file())
}

/// The maker next to the app (or the source folder while developing).
pub fn find_maker(exe_dir: Option<PathBuf>) -> Option<PathBuf> {
    [
        std::env::var_os("SUPERAPP_FILES").map(PathBuf::from),
        exe_dir.map(|d| d.join("sidecar").join("files").join("maker.py")),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("sidecar").join("files").join("maker.py")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_file())
}

/// F-U1 "Open" / "Folder": only a file inside Documents/Super App, opened by Windows' own program for it.
pub fn open_saved(save_dir: &Path, path: &str, folder: bool) -> Result<(), String> {
    let p = std::fs::canonicalize(path).map_err(|_| "not_found".to_string())?;
    let root = std::fs::canonicalize(save_dir).map_err(|_| "not_found".to_string())?;
    if !p.starts_with(&root) || !p.is_file() { return Err("not_allowed".into()); }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("explorer.exe");
        // Explorer reads /select,"path" as one piece: written raw, so a name with spaces works
        if folder { c.raw_arg(format!("/select,\"{}\"", p.display())); } else { c.arg(&p); }
        c.spawn().map(|_| ()).map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let target = if folder { p.parent().map(Path::to_path_buf).unwrap_or(p) } else { p };
        Command::new("xdg-open").arg(target).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
}
