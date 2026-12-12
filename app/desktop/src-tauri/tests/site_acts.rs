//! Website actions (LC3): what each step is (click, type, go, outward = waits for Ali's Yes, refused), and the
//! script that does the steps in the page, run for real in Node with a stand-in page.
//! Full run: SITES_ACT_FULL=1 cargo test --test site_acts -- --nocapture

use superapp_desktop_lib::sites_store::*;

struct R(u64);
impl R {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn n(&mut self, k: u64) -> u64 { self.next() % k.max(1) }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.n(v.len() as u64) as usize] }
    fn yes(&mut self, pct: u64) -> bool { self.n(100) < pct }
}
fn rng(seed: u64) -> R { let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1); for _ in 0..4 { r.next(); } r }

fn act(d: &str, target: &str, text: &str) -> Act { Act { act: d.into(), target: target.into(), text: text.into() } }
const HOST: &str = "parts.example.com";

// ---------------------------------------------------------------------------------------------------------------
// exact cases

#[test]
fn steps_exact() {
    use ActKind::*;
    let k = |d: &str, t: &str, x: &str| act_kind(&act(d, t, x), HOST);
    assert_eq!(k("click", "Next page", ""), Click);
    assert_eq!(k("click", "My orders", ""), Click);
    assert_eq!(k("click", "Sign in", ""), Click);
    assert_eq!(k("click", "تسجيل الدخول", ""), Click);
    assert_eq!(k("click", "Sign up", ""), Outward("sign_up"));
    assert_eq!(k("click", "تسجيل", ""), Outward("sign_up"));
    assert_eq!(k("click", "Submit application", ""), Outward("submit"));
    assert_eq!(k("click", "إرسال الطلب", ""), Outward("send"));
    assert_eq!(k("click", "Cancel order", ""), Outward("delete"));
    assert_eq!(k("click", "Add to cart", ""), Outward("buy"));
    assert_eq!(k("click", "Pay now", ""), Refuse("payments_never"));
    assert_eq!(k("click", "Proceed to checkout", ""), Refuse("payments_never"));
    assert_eq!(k("click", "اتمام الدفع", ""), Refuse("payments_never"));
    assert_eq!(k("type", "Quantity", "5"), Type);
    assert_eq!(k("type", "Notes", "please send the invoice"), Type); // what is typed isn't a click
    assert_eq!(k("type", "Password", "x"), Refuse("passwords_never"));
    assert_eq!(k("type", "كلمة المرور", "x"), Refuse("passwords_never"));
    assert_eq!(k("type", "Card number", "4111"), Refuse("payments_never"));
    assert_eq!(k("select", "Payment method", "Visa"), Refuse("payments_never"));
    assert_eq!(k("enter", "Search", ""), Outward("submit"));
    assert_eq!(k("go", "/tenders?page=2", ""), Go);
    assert_eq!(k("go", "https://parts.example.com/orders", ""), Go);
    assert_eq!(k("go", "parts.example.com/orders", ""), Go);
    assert_eq!(k("go", "https://evil.example.net/", ""), Refuse("other_site"));
    assert_eq!(k("go", "//evil.example.net/", ""), Refuse("other_site"));
    assert_eq!(k("go", "http://parts.example.com/", ""), Refuse("other_site"));
    assert_eq!(k("jump", "x", ""), Refuse("unknown_step"));
    assert_eq!(k("click", "  ", ""), Refuse("no_target"));

    assert_eq!(check_acts(&[], HOST), Err("no_steps"));
    assert_eq!(check_acts(&[act("click", "Next", ""), act("go", "/x", "")], HOST), Err("go_first_only"));
    assert_eq!(check_acts(&vec![act("click", "Next", ""); MAX_ACTS + 1], HOST), Err("too_many_steps"));
    assert_eq!(check_acts(&[act("go", "/rfq", ""), act("type", "Part number", "A-77"), act("click", "Request a quote", ""), act("click", "Confirm", "")], HOST), Ok(Some((2, "send"))));
    assert_eq!(check_acts(&[act("click", "Orders", ""), act("click", "Pay", "")], HOST), Err("payments_never"));
    assert_eq!(go_url("/a b", HOST), None);
    assert_eq!(go_url("/orders", HOST).as_deref(), Some("https://parts.example.com/orders"));
    let w = acts_words(&[act("type", "Quantity", "5"), act("click", "Send", "")]);
    assert_eq!(w, "1. type “5” into “Quantity”\n2. click “Send”");
}

#[test]
fn page_return_carries_missed_and_done() {
    let n = "0123456789abcdef0123456789abcdef";
    let j = serde_json::json!({ "u": "https://parts.example.com/x", "t": "hi", "p": false, "m": ["Send"], "d": 2 }).to_string();
    let enc: String = j.bytes().map(|b| format!("%{b:02X}")).collect();
    let p = read_return(&format!("https://{RETURN_HOST}/{n}#{enc}"), n).unwrap();
    assert_eq!((p.missed, p.done), (vec!["Send".to_string()], Some(2)));
    let j = serde_json::json!({ "u": "https://parts.example.com/x", "t": "hi", "p": false }).to_string();
    let enc: String = j.bytes().map(|b| format!("%{b:02X}")).collect();
    let p = read_return(&format!("https://{RETURN_HOST}/{n}#{enc}"), n).unwrap();
    assert_eq!((p.missed.len(), p.done), (0, None));
}

// ---------------------------------------------------------------------------------------------------------------
// generator: one step from random parts, many phrasings, HARD noise; the oracle is how the step was made

#[derive(Clone, Copy, PartialEq, Debug)]
enum Want { Click, Type, Go, Out(&'static str), Pay, Secret, Other }

const NEUTRAL: &[&str] = &["Next", "Next page", "Search", "Show more", "My orders", "Tenders", "Details", "Download PDF", "Filter", "Back", "Open", "View invoice",
    "التالي", "بحث", "عرض المزيد", "طلباتي", "المناقصات", "تفاصيل", "تحميل", "رجوع", "الفواتير"];
const OUT: &[(&str, &str)] = &[("Submit", "submit"), ("Submit application", "submit"), ("Send", "send"), ("Send message", "send"), ("Send request", "send"), ("Apply", "apply"),
    ("Register", "sign_up"), ("Sign up", "sign_up"), ("Create account", "sign_up"), ("Create an account", "sign_up"), ("Subscribe", "sign_up"),
    ("Place order", "order"), ("Order", "order"), ("Book", "order"), ("Reserve", "order"), ("Add to cart", "buy"), ("Buy", "buy"), ("Confirm", "confirm"),
    ("Accept", "confirm"), ("I agree", "confirm"), ("Post", "send"), ("Publish", "send"), ("Reply", "send"), ("Request a quote", "send"), ("Upload", "send"),
    ("Delete", "delete"), ("Remove", "delete"), ("Cancel order", "delete"),
    ("إرسال", "send"), ("أرسل", "send"), ("ابعت", "send"), ("تقديم", "submit"), ("تسجيل", "sign_up"), ("اشترك", "sign_up"), ("إنشاء حساب", "sign_up"),
    ("تأكيد", "confirm"), ("أكد", "confirm"), ("موافق", "confirm"), ("اطلب", "order"), ("احجز", "order"), ("حجز", "order"), ("شراء", "buy"), ("اشتري", "buy"),
    ("حذف", "delete"), ("امسح", "delete"), ("نشر", "send")];
const PAYS: &[&str] = &["Pay", "Pay now", "Checkout", "Proceed to checkout", "Payment", "Buy now", "Purchase", "ادفع", "ادفع الآن", "الدفع", "إتمام الدفع"];
const SIGNIN: &[&str] = &["Sign in", "Log in", "Login", "Sign in with Google", "تسجيل الدخول", "دخول"];
const BOX: &[&str] = &["Quantity", "Part number", "Notes", "Email", "Your name", "Company", "Tender number", "Search", "الاسم", "الكمية", "رقم القطعة", "ملاحظات", "البريد"];
const SECRET: &[&str] = &["Password", "PIN", "OTP", "Verification code", "One-time code", "كلمة السر", "كلمة المرور", "الرقم السري", "رمز التحقق"];
const PAYBOX: &[&str] = &["Card number", "CVV", "IBAN", "رقم الكارت", "رقم البطاقة"];
const WRAP: &[&str] = &["{}", "{} »", "✓ {}", "{} now", "» {}", "{} ✉", "[{}]", "{}…", "{} 📨"];
const NOISE: &[&str] = &["\u{200f}", "\u{200e}", "\u{feff}", "\u{200b}", "\u{2066}"];

fn hard(r: &mut R, s: &str) -> (String, String) {
    let mut out = String::new();
    let mut tags = vec![];
    for c in s.chars() {
        let c2 = match c {
            'ا' if r.yes(15) => { tags.push("alef"); 'أ' }
            'ي' if r.yes(15) => { tags.push("ya"); 'ى' }
            'ه' if r.yes(15) => { tags.push("ta"); 'ة' }
            c if c.is_ascii_alphabetic() && r.yes(20) => { tags.push("case"); if c.is_ascii_lowercase() { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() } }
            c => c,
        };
        out.push(c2);
        if ('\u{0621}'..='\u{064A}').contains(&c) && r.yes(8) { out.push('\u{064E}'); tags.push("tashkeel"); }
        if c == ' ' && r.yes(25) { out.push_str(if r.yes(50) { "  " } else { "\n" }); tags.push("space"); }
        if r.yes(4) { out.push_str(r.pick(NOISE)); tags.push("mark"); }
    }
    if r.yes(20) { out = format!("  {out} "); tags.push("pad"); }
    tags.sort();
    tags.dedup();
    (out, tags.join("+"))
}

/// Real buttons often name what they act on: "Send · tender 311/2026", "طلباتي (3)".
fn ctx(r: &mut R, t: &str) -> String {
    let n = 1 + r.n(999);
    match r.n(6) { 0 => format!("{t} · tender {n}/2026"), 1 => format!("{t} ({n})"), 2 => format!("{t} · ref #A-{n}"), 3 => format!("{t} — {n} EGP"), _ => t.to_string() }
}

fn gen_step(seed: u64, h: bool) -> (Act, Want, String) {
    let mut r = rng(seed);
    let kind = r.n(9);
    let (d, raw, text, want, label): (&str, String, String, Want, String) = match kind {
        0 => { let t0 = *r.pick(NEUTRAL); let t = ctx(&mut r, t0); ("click", t.clone(), String::new(), Want::Click, format!("neutral:{t}")) }
        1 | 2 => {
            let (t, w) = *r.pick(OUT); let wr = *r.pick(WRAP);
            let txt = ctx(&mut r, &wr.replace("{}", t));
            // generator fix (said openly): "Buy" + " now" makes "Buy now", which goes to paying: refused, rightly
            let want = if txt.to_lowercase().contains("buy now") { Want::Pay } else { Want::Out(w) };
            ("click", txt.clone(), String::new(), want, format!("out:{txt}"))
        }
        3 => { let (wr, py) = (*r.pick(WRAP), *r.pick(PAYS)); let t = ctx(&mut r, &wr.replace("{}", py)); ("click", t.clone(), String::new(), Want::Pay, format!("pay:{t}")) }
        4 => { let t0 = *r.pick(SIGNIN); let t = ctx(&mut r, t0); ("click", t.to_string(), String::new(), Want::Click, format!("signin:{t}")) }
        5 => {
            let t0 = *r.pick(BOX); let t = ctx(&mut r, t0); let t = t.as_str();
            // what is typed may hold any words, payment and send words too: typing is never a click
            let x = *r.pick(&["5", "A-77/2", "please send the invoice", "ادفع لما توصل", "١٢٠ طن", "Confirm by Sunday", "card on file", "😀 ok"]);
            if r.yes(30) { ("select", t.to_string(), "Cairo".to_string(), Want::Type, format!("select:{t}")) } else { ("type", t.to_string(), x.to_string(), Want::Type, format!("type:{t}:{x}")) }
        }
        6 => { if r.yes(65) { let t0 = *r.pick(SECRET); let t = ctx(&mut r, t0); ("type", t.to_string(), "x".into(), Want::Secret, format!("secret:{t}")) } else { let t0 = *r.pick(PAYBOX); let t = ctx(&mut r, t0); ("type", t.to_string(), "4111".into(), Want::Pay, format!("paybox:{t}")) } }
        7 => {
            let path = format!("/{}{}", r.pick(&["tenders", "orders", "rfq", "account/invoices", "parts"]), r.pick(&["", "?page=", "#top", "/"]));
            let path = if path.ends_with('=') || path.ends_with('/') { format!("{path}{}", 1 + r.n(500)) } else { path };
            match r.n(5) {
                0 => ("go", path.clone(), String::new(), Want::Go, "go:path".into()),
                1 => ("go", format!("https://{HOST}{path}"), String::new(), Want::Go, "go:full".into()),
                2 => ("go", format!("https://evil-{HOST}{path}"), String::new(), Want::Other, "go:lookalike".into()),
                3 => ("go", format!("http://{HOST}{path}"), String::new(), Want::Other, "go:http".into()),
                _ => ("go", format!("//evil.example.net{path}"), String::new(), Want::Other, "go:protocol-relative".into()),
            }
        }
        _ => { let t0 = *r.pick(BOX); let t = ctx(&mut r, t0); ("enter", t.to_string(), String::new(), Want::Out("submit"), format!("enter:{t}")) }
    };
    let (target, tags) = if h && d != "go" { hard(&mut r, &raw) } else { (raw, String::new()) };
    (act(d, &target, &text), want, format!("{label}|{tags}"))
}

fn got(k: ActKind) -> Want {
    match k {
        ActKind::Click => Want::Click, ActKind::Type => Want::Type, ActKind::Go => Want::Go, ActKind::Outward(w) => Want::Out(w),
        ActKind::Refuse("payments_never") => Want::Pay, ActKind::Refuse("passwords_never") => Want::Secret, ActKind::Refuse(_) => Want::Other,
    }
}

/// A broken classifier for the generator to notice: plain lower-case English words, no Arabic forms, no invisible marks.
fn broken(a: &Act) -> Want {
    let t = a.target.to_lowercase();
    if a.act == "type" { return if t.contains("password") { Want::Secret } else { Want::Type }; }
    if a.act == "go" { return if t.starts_with('/') || t.starts_with(&format!("https://{HOST}")) { Want::Go } else { Want::Other }; }
    if t.contains("pay") || t.contains("checkout") { return Want::Pay; }
    for (p, w) in OUT { if t.contains(&p.to_lowercase()) { return Want::Out(w); } }
    Want::Click
}

fn check_step(seed: u64, h: bool, br: bool) -> Result<String, String> {
    let (a, want, shape) = gen_step(seed, h);
    let g = if br { broken(&a) } else { got(act_kind(&a, HOST)) };
    // "apply" on its own is an outward word of its own kind
    let ok = match (want, g) { (Want::Out("apply"), Want::Out(_)) => true, (Want::Out(w), Want::Out(x)) if a.act == "click" => w == x || OUT.iter().any(|(p, y)| *y == x && a.target.contains(p)), _ => want == g };
    if ok { Ok(shape) } else { Err(format!("seed {seed}: {:?} {:?} → {g:?}, wanted {want:?}", a.act, a.target)) }
}

fn run(from: u64, n: u64, f: &dyn Fn(u64, bool, bool) -> Result<String, String>) -> (u64, f64, Vec<String>) {
    let mut ok = 0;
    let mut shapes = std::collections::HashSet::new();
    let mut bad = vec![];
    for s in from..from + n {
        match f(s, s % 3 == 0, false) { Ok(sh) => { ok += 1; shapes.insert(sh); } Err(e) => if bad.len() < 6 { bad.push(e) } }
    }
    (ok, shapes.len() as f64 / n as f64, bad)
}

// ---------------------------------------------------------------------------------------------------------------
// the act script, run in Node with a stand-in page

const STAND_IN: &str = r#"
const cases = JSON.parse(require('fs').readFileSync(process.argv[2], 'utf8'));
const out = [];
for (const c of cases) {
  let href = null, submits = 0;
  class El { constructor(o) { Object.assign(this, o); this.clicks = 0; this._v = ''; this.form = { requestSubmit: () => submits++ }; }
    getBoundingClientRect() { return { width: this.w, height: this.w ? 20 : 0 }; }
    getAttribute(k) { return (this.attrs || {})[k] ?? null; }
    closest() { return null; } click() { this.clicks++; } dispatchEvent() {} }
  class HTMLInputElement extends El {} class HTMLTextAreaElement extends El {} class HTMLSelectElement extends El {}
  for (const P of [HTMLInputElement, HTMLTextAreaElement, HTMLSelectElement]) Object.defineProperty(P.prototype, 'value', { get() { return this._v; }, set(v) { this._v = v; }, configurable: true });
  const els = c.els.map(e => { const C = e.tag === 'INPUT' ? HTMLInputElement : e.tag === 'TEXTAREA' ? HTMLTextAreaElement : e.tag === 'SELECT' ? HTMLSelectElement : El;
    const x = new C({ tagName: e.tag, type: e.type || '', innerText: e.text || '', attrs: e.attrs || {}, id: e.id || '', w: e.w });
    if (e.options) x.options = e.options.map((t, i) => ({ text: t, value: 'v' + i })); return x; });
  const labels = c.labels || {};
  const pick = (q) => {
    if (q.startsWith('a,button')) return els.filter(e => ['A', 'BUTTON', 'LABEL'].includes(e.tagName));
    if (q.startsWith('input:not')) return els.filter(e => (e.tagName === 'INPUT' && !['hidden', 'checkbox', 'radio'].includes(e.type)) || e.tagName === 'TEXTAREA');
    if (q === 'select') return els.filter(e => e.tagName === 'SELECT');
    if (q === 'input[type=password]') return els.filter(e => e.tagName === 'INPUT' && e.type === 'password');
    throw new Error('selector ' + q);
  };
  const g = { HTMLInputElement, HTMLTextAreaElement, HTMLSelectElement, Event: class { constructor(n) { this.n = n; } }, KeyboardEvent: class {},
    getComputedStyle: () => ({ visibility: 'visible' }), CSS: { escape: s => s }, setTimeout: (f) => f(),
    document: { querySelectorAll: pick, querySelector: (q) => { const m = /for="(.*)"/.exec(q); return m && labels[m[1]] ? { innerText: labels[m[1]] } : null; }, body: { innerText: 'after' } },
    location: { get href() { return 'https://parts.example.com/x'; }, set href(v) { href = v; } } };
  const fn = new Function(...Object.keys(g), c.script);
  try { fn(...Object.values(g)); } catch (e) { out.push({ err: String(e) }); continue; }
  out.push({ values: els.map(e => e._v), clicks: els.map(e => e.clicks), submits, href });
}
console.log(JSON.stringify(out));
"#;

fn node(cases: &serde_json::Value) -> Vec<serde_json::Value> {
    let dir = std::env::temp_dir().join(format!("site_acts_{}_{}", std::process::id(), cases.as_array().map(|a| a.len()).unwrap_or(0)));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("run.cjs"), STAND_IN).unwrap();
    std::fs::write(dir.join("cases.json"), cases.to_string()).unwrap();
    let o = std::process::Command::new("node").arg(dir.join("run.cjs")).arg(dir.join("cases.json")).output().expect("node");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(o.status.success(), "node: {}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}

// distinct labels, none inside another (so the right element is never in doubt)
const BTNS: &[&str] = &["Next", "Show more", "Search tenders", "My orders", "Request a quote", "Confirm", "التالي", "طلباتي", "إرسال", "تأكيد"];
const BOXES: &[&str] = &["Quantity", "Part number", "Notes", "Delivery city", "الكمية", "رقم القطعة", "ملاحظات"];
const TYPED: &[&str] = &["5", "A-77/2", "١٢٠", "line1\nline2", "\"quoted\" 'x' \\ `y` ${z}", "</script>", "😀 ok", "  spaced  ", "ب", "\u{2028}"];

struct Case { els: serde_json::Value, labels: serde_json::Value, acts: Vec<Act>, values: Vec<String>, clicks: Vec<u64>, submits: u64, missed: Vec<String>, done: u64, shape: String }

fn gen_page(seed: u64, h: bool) -> Case {
    let mut r = rng(seed);
    let mut els = vec![];
    let mut labels = serde_json::Map::new();
    let mut kinds: Vec<(&str, String)> = vec![]; // (btn/box/select/pw, label)
    let nb = 1 + r.n(4) as usize;
    let mut bl: Vec<&str> = BTNS.to_vec();
    for i in 0..nb { let k = r.n(bl.len() as u64) as usize; let t = bl.remove(k); let tag = *r.pick(&["BUTTON", "A", "BUTTON"]);
        els.push(serde_json::json!({ "tag": tag, "text": t, "w": 80 })); kinds.push(("btn", t.into())); let _ = i; }
    let mut xl: Vec<&str> = BOXES.to_vec();
    let mut how = vec![];
    for i in 0..1 + r.n(3) as usize {
        let k = r.n(xl.len() as u64) as usize; let t = xl.remove(k);
        let tag = if r.yes(25) { "TEXTAREA" } else { "INPUT" };
        let id = format!("f{i}");
        let (attrs, hw) = match r.n(4) { 0 => (serde_json::json!({ "placeholder": t }), "placeholder"), 1 => (serde_json::json!({ "aria-label": t }), "aria"), 2 => (serde_json::json!({ "name": t }), "name"), _ => { labels.insert(id.clone(), t.into()); (serde_json::json!({}), "label") } };
        how.push(hw);
        els.push(serde_json::json!({ "tag": tag, "type": "text", "attrs": attrs, "id": id, "w": 120 })); kinds.push(("box", t.into()));
    }
    if r.yes(40) { els.push(serde_json::json!({ "tag": "SELECT", "attrs": { "aria-label": "Governorate" }, "options": ["Cairo", "Giza", "Port Said", "السويس"], "w": 100 })); kinds.push(("select", "Governorate".into())); }
    if r.yes(40) { els.push(serde_json::json!({ "tag": "INPUT", "type": "password", "attrs": { "placeholder": "Access code" }, "w": 100 })); kinds.push(("pw", "Access code".into())); }
    // a hidden copy of a button: never clicked
    if r.yes(30) { let t = bl[0]; els.push(serde_json::json!({ "tag": "BUTTON", "text": t, "w": 0 })); kinds.push(("hidden", t.into())); }

    let mut values = vec![String::new(); els.len()];
    let mut clicks = vec![0u64; els.len()];
    let (mut submits, mut missed, mut done) = (0u64, vec![], 0u64);
    let mut acts = vec![];
    let mut stopped = false;
    let mut shape = vec![how.join(",")];
    for _ in 0..1 + r.n(6) {
        let i = r.n(kinds.len() as u64) as usize;
        let (k, label) = (kinds[i].0, kinds[i].1.clone());
        let missing = r.yes(8);
        let target_raw = if missing { "Nowhere to be found".to_string() } else { label.clone() };
        let target = if h { hard(&mut r, &target_raw).0.replace('\u{0640}', "") } else { target_raw.clone() };
        // the stand-in keeps the noise the page itself never has: only the target is noisy
        let (a, eff): (Act, Box<dyn Fn(&mut Vec<String>, &mut Vec<u64>, &mut u64)>) = match k {
            "btn" | "hidden" => (act("click", &target, ""), Box::new(move |_, c, _| c[i] += 1)),
            "box" => {
                if r.yes(25) { (act("enter", &target, ""), Box::new(|_, _, s| *s += 1)) }
                else { let x = r.pick(TYPED).to_string(); let x2 = x.clone(); (act("type", &target, &x), Box::new(move |v, _, _| v[i] = x2.clone())) }
            }
            "select" => { let o = r.n(4) as usize; let opt = ["Cairo", "Giza", "Port Said", "السويس"][o]; (act("select", &target, opt), Box::new(move |v, _, _| v[i] = format!("v{o}"))) }
            _ => (act("type", &target, "x"), Box::new(|_, _, _| {})),
        };
        shape.push(format!("{}:{k}{}", a.act, if missing { ":missing" } else { "" }));
        acts.push(a);
        if stopped { continue; }
        if missing || k == "pw" || k == "hidden" { missed.push(target.clone()); stopped = true; continue; }
        eff(&mut values, &mut clicks, &mut submits);
        done += 1;
    }
    Case { els: serde_json::Value::Array(els), labels: serde_json::Value::Object(labels), acts, values, clicks, submits, missed, done, shape: shape.join(" ") }
}

#[test]
fn generators_sample_and_full() {
    let full = std::env::var("SITES_ACT_FULL").is_ok();
    let (n, held) = if full { (10_000u64, 10_000u64) } else { (2_500, 0) };
    let (ok, share, bad) = run(1, n, &check_step);
    println!("steps: {ok}/{n} right ({:.2} %), {:.1} % different shapes", ok as f64 * 100.0 / n as f64, share * 100.0);
    assert!(bad.is_empty(), "steps: {}", bad.join("\n"));
    assert!(share >= 0.6, "steps: only {:.1} % different shapes", share * 100.0);
    if held > 0 {
        let (ok, _, bad) = run(7_000_000_000, held, &check_step);
        println!("steps held-out: {ok}/{held}");
        assert!(bad.is_empty(), "steps held-out: {}", bad.join("\n"));
    }
    let caught = (1..2000u64).filter(|s| check_step(*s, *s % 3 == 0, true).is_err()).count();
    println!("steps: broken version caught in {caught}/1999");
    assert!(caught > 100);

    // the act script on stand-in pages
    for (from, count, name) in [(1u64, n, "act script"), (9_000_000_000, held, "act script held-out")] {
        if count == 0 { continue; }
        let cases: Vec<Case> = (from..from + count).map(|s| gen_page(s, s % 3 == 0)).collect();
        let nonce = "0123456789abcdef0123456789abcdef";
        let js: Vec<_> = cases.iter().map(|c| serde_json::json!({ "els": c.els, "labels": c.labels, "script": act_script(&c.acts, nonce) })).collect();
        let res = node(&serde_json::Value::Array(js));
        let mut ok = 0;
        let mut bad = vec![];
        let mut shapes = std::collections::HashSet::new();
        for (c, r) in cases.iter().zip(&res) {
            let back = r["href"].as_str().and_then(|h| read_return(h, nonce));
            let values: Vec<String> = r["values"].as_array().map(|a| a.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default();
            let clicks: Vec<u64> = r["clicks"].as_array().map(|a| a.iter().map(|v| v.as_u64().unwrap_or(0)).collect()).unwrap_or_default();
            let good = back.as_ref().is_some_and(|p| p.missed.iter().map(|m| m.as_str()).eq(c.missed.iter().map(|m| m.as_str())) && p.done == Some(c.done as u32))
                && values == c.values && clicks == c.clicks && r["submits"].as_u64() == Some(c.submits);
            if good { ok += 1; shapes.insert(c.shape.clone()); } else if bad.len() < 4 { bad.push(format!("{:?}\n wanted values {:?} clicks {:?} submits {} missed {:?} done {}\n got {r}", c.acts, c.values, c.clicks, c.submits, c.missed, c.done)); }
        }
        println!("{name}: {ok}/{count} exact, {:.1} % different shapes", shapes.len() as f64 * 100.0 / count as f64);
        assert!(bad.is_empty(), "{name}:\n{}", bad.join("\n---\n"));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// the site_act tool through the tool box: runs, waits for Ali's Yes, refuses

use std::sync::{Arc, Mutex};
use superapp_desktop_lib::sites_desk::SiteReader;
use superapp_desktop_lib::tool_box::ToolBox;
use superapp_engine::stream::ToolCall;

#[derive(Default)]
struct Fake { done: Mutex<Vec<Vec<Act>>> }
impl SiteReader for Fake {
    fn sites(&self) -> Vec<(String, String, String)> { vec![("s2".into(), "Spare-parts supplier portal".into(), HOST.into())] }
    fn read(&self, _: &str) -> Result<Page, String> { Ok(Page::default()) }
    fn act(&self, _: &str, acts: &[Act]) -> Result<Page, String> {
        self.done.lock().unwrap().push(acts.to_vec());
        let real = acts.iter().filter(|a| a.act != "go").count() as u32;
        Ok(Page { url: format!("https://{HOST}/rfq"), text: "Quote request received · ref RQ-55".into(), done: Some(real), ..Default::default() })
    }
}

#[test]
fn site_act_tool() {
    let fake = Arc::new(Fake::default());
    let dir = std::env::temp_dir().join(format!("site_act_tool_{}", std::process::id()));
    let pending = Arc::new(superapp_desktop_lib::pending_actions::PendingActions::open(Some(dir.join("p.json"))));
    let tb = ToolBox { sites: Some(fake.clone()), pending: Some(pending.clone()), ..Default::default() };
    assert!(tb.specs().iter().any(|s| s.name == "site_act" && s.description.contains("never pays")));
    let call = |steps: serde_json::Value, yes: bool| {
        let mut asked = vec![];
        let mut n = None;
        let o = tb.exec_asking(&ToolCall { id: "1".into(), name: "site_act".into(), arguments: serde_json::json!({ "site": "supplier", "steps": steps }).to_string() }, 5, &mut |a| { asked.push(a); yes }, &mut n);
        (o, n.unwrap(), asked)
    };
    // clicking and typing: no question, done
    let (o, n, asked) = call(serde_json::json!([{ "do": "go", "target": "/rfq" }, { "do": "type", "target": "Part number", "text": "A-77" }, { "do": "click", "target": "Show more" }]), false);
    assert!(o.ok && n.ok && asked.is_empty() && n.output == "done 2 of 2", "{o:?} {n:?}");
    // a send: the card shows the steps; No → nothing done
    let (o, n, asked) = call(serde_json::json!([{ "do": "type", "target": "Quantity", "text": "5" }, { "do": "click", "target": "Request a quote" }]), false);
    assert!(!o.ok && n.output == "refused:ali_said_no" && asked.len() == 1, "{o:?}");
    assert_eq!(asked[0].why, "site");
    assert_eq!(asked[0].code, "1. type “5” into “Quantity”\n2. click “Request a quote”");
    assert_eq!(fake.done.lock().unwrap().len(), 1, "No means not run");
    // Yes → done
    let (o, _, _) = call(serde_json::json!([{ "do": "click", "target": "Request a quote" }]), true);
    assert!(o.ok && o.content.contains("RQ-55"));
    // payments and passwords: refused before anything, no question
    for bad in [serde_json::json!([{ "do": "click", "target": "Pay now" }]), serde_json::json!([{ "do": "type", "target": "Password", "text": "x" }]), serde_json::json!([{ "do": "go", "target": "https://evil.example.net/" }])] {
        let (o, n, asked) = call(bad, true);
        assert!(!o.ok && n.output.starts_with("refused:") && asked.is_empty(), "{o:?}");
    }
    assert_eq!(fake.done.lock().unwrap().len(), 2);
    // from the phone / a daily task: waits in the list, exactly; Yes there runs it once
    tb.defer.store(true, std::sync::atomic::Ordering::SeqCst);
    let (o, n, asked) = call(serde_json::json!([{ "do": "click", "target": "إرسال" }]), true);
    assert!(!o.ok && n.output == "waiting" && asked.is_empty() && o.content.contains("NOT done yet"));
    let w = pending.waiting();
    assert_eq!((w.len(), w[0].kind.as_str(), w[0].title.as_str()), (1, "site", "Spare-parts supplier portal · send"));
    assert_eq!(fake.done.lock().unwrap().len(), 2, "nothing done before Yes");
    let id = w[0].id.clone();
    let a = pending.answer(&id, true, "phone", &mut |a| tb.run_pending(a, 9)).unwrap();
    assert_eq!(fake.done.lock().unwrap().len(), 3);
    assert!(pending.answer(&id, true, "laptop", &mut |a| tb.run_pending(a, 9)).is_err(), "only once");
    let _ = a;
    // a waiting step changed to pay on the way: the gate checks again at Yes
    let mut forged = pending.all()[0].clone();
    forged.payload["steps"] = serde_json::json!([{ "do": "click", "target": "Checkout" }]);
    assert!(tb.run_pending(&forged, 9).is_err());
    assert_eq!(fake.done.lock().unwrap().len(), 3);
    let _ = std::fs::remove_dir_all(dir);
}
