//! R4 accuracy checks (Ali's picks B2–B5): exact cases first, then one generator per check
//! (10,000 cases + a held-out set on new seeds + a 2,500-case sample that runs every time).
//! Cases are composed from random parts, with a HARD mode (capitals, spaces, Arabic digits, odd
//! quoting, invisible marks, distractor dates). The share of different shapes is reported (aim ≥ 60 %).

use std::collections::HashSet;
use superapp_engine::rng::Rng;
use superapp_engine::trust::*;

const TODAY: Day = (2026, 12, 5);

// ---------- exact cases ----------

#[test]
fn site_keys() {
    for (u, k) in [
        ("https://www.mascus.com/x", "mascus"), ("https://de.mascus.com/a?b", "mascus"), ("http://mascus.de", "mascus"),
        ("https://cbe.org.eg/en/rates", "cbe"), ("https://www.nbe.com.eg/", "nbe"), ("https://user@Shop.Liebherr.COM:8443/p", "liebherr"),
        ("https://m.facebook.com/p", "facebook"), ("https://bbc.co.uk/news", "bbc"), ("https://192.168.1.4/x", "192.168.1.4"), ("https://en.wikipedia.org/wiki/X", "wikipedia"),
    ] { assert_eq!(site_key(u), k, "{u}"); }
    assert_eq!(distinct_sites(&["https://mascus.com/a", "https://www.mascus.de/b", "https://machineryline.com/c"]), 2);
    assert_eq!(sites_for(&[1, 2, 3], &[(1, "https://mascus.com/a".into()), (2, "https://mascus.de/b".into()), (3, "https://truck1.eu/c".into())]), 2);
}

#[test]
fn kinds() {
    let q = "Used Liebherr LTM 1100-4.2 price";
    for (u, k) in [
        ("https://www.liebherr.com/en/int/products", Kind::Maker), ("https://www.cbe.org.eg/en", Kind::Official), ("https://www.capmas.gov.eg/", Kind::Official),
        ("https://www.mascus.com/x", Kind::Market), ("https://www.reuters.com/x", Kind::News), ("https://en.wikipedia.org/wiki/Crane", Kind::Reference),
        ("https://www.reddit.com/r/cranes", Kind::Forum), ("https://forum.cranes.example/t/1", Kind::Forum), ("https://example.com/forum/thread-9", Kind::Forum),
        ("https://some-blog.example/post", Kind::Unknown), ("https://mit.edu/x", Kind::Official),
    ] { assert_eq!(kind_of(u, q), k, "{u}"); }
    // the site of what Ali asked about is that thing's own site
    assert_eq!(kind_of("https://www.adrighem.nl/", "what does adrighem rent?"), Kind::Maker);
}

#[test]
fn dates_from_the_page_itself() {
    let h = r#"<html><head><meta property="article:published_time" content="2024-03-05T10:00:00+02:00"><meta name="x" content="2025-01-01"></head><body>In 2019-01-01 they said</body></html>"#;
    assert_eq!(page_date(h, "https://a.com/x", TODAY), Some(PageDate { day: (2024, 3, 5), from: DateFrom::Published }));
    let j = r#"<script type="application/ld+json">{"@type":"Article", "dateModified" : "2025-06-01", "datePublished": "2023-11-30T08:00Z"}</script>"#;
    assert_eq!(page_date(j, "", TODAY).unwrap().day, (2023, 11, 30));
    assert_eq!(page_date(r#"<p>Updated <time datetime="2026-10-02">2 Oct</time></p>"#, "", TODAY).unwrap(), PageDate { day: (2026, 10, 2), from: DateFrom::TimeTag });
    assert_eq!(page_date("<p>nothing</p>", "https://news.example/2023/03/14/crane-prices", TODAY).unwrap(), PageDate { day: (2023, 3, 14), from: DateFrom::Address });
    assert_eq!(page_date("<p>On 2024-05-05 the price was…</p>", "https://a.com/p", TODAY), None, "dates in the text are never used");
    assert_eq!(page_date(r#"<meta name="date" content="2023-02-30">"#, "", TODAY), None, "invalid day");
    assert_eq!(page_date(r#"<meta name="date" content="2027-01-01">"#, "", TODAY), None, "future day");
    assert_eq!(url_date("https://a.com/2023/", TODAY), None, "a year alone is not a date");
    assert_eq!(parse_day("٢٠٢٤-٠٣-٠٥"), Some((2024, 3, 5)));
    assert_eq!(parse_day("20240305"), Some((2024, 3, 5)));
    assert_eq!(parse_day("2024-3-5"), Some((2024, 3, 5)));
    assert!(is_old((2026, 6, 4), TODAY) && !is_old((2026, 6, 5), TODAY));
}

#[test]
fn time_words() {
    for t in ["سعر الدولار النهارده كام؟", "Latest price of a used LTM 1100", "بكام الونش ده", "والأسعار دلوقتي", "news about Tadano", "exchange rate EGP"] { assert!(time_sensitive(t), "{t}"); }
    for t in ["What is the boom length of an LTM 1100?", "اشرحلي الهيدروليك في الونش", "how does a crane outrigger work"] { assert!(!time_sensitive(t), "{t}"); }
}

#[test]
fn which_value_wins() {
    let c = |v: &str, s: &[(&str, i32)]| Claim { value: v.into(), sources: s.iter().enumerate().map(|(i, (k, p))| (i + 1, k.to_string(), *p)).collect() };
    assert_eq!(prefer(&[c("60", &[("liebherr", 3)]), c("52", &[("reddit", 0)])]), Pick::Winner { best: 0, others: vec![1] });
    assert_eq!(prefer(&[c("60", &[("liebherr", 3)]), c("61", &[("cbe", 3)])]), Pick::Both(vec![0, 1]));
    assert_eq!(prefer(&[c("60", &[("mascus", 2)]), c("61", &[("truck1", 2)])]), Pick::Unsure(vec![0, 1]));
    assert_eq!(prefer(&[c("60", &[("mascus", 2), ("truck1", 2)]), c("61", &[("autoline", 2)])]), Pick::Winner { best: 0, others: vec![1] });
    assert_eq!(prefer(&[c("60", &[("mascus", 2), ("mascus", 2)]), c("61", &[("autoline", 2)])]), Pick::Unsure(vec![0, 1]), "the same site twice counts once");
    assert_eq!(prefer(&[c("60", &[("x", 1)])]), Pick::Single(0));
}

#[test]
fn citations_are_checked() {
    let src = vec![
        (1, "Liebherr LTM 1100-4.2 for sale. Year 2016. Asking price €410,000. Crane hours 9,850.".to_string()),
        (2, "The main boom of the LTM 1100-4.2 is 60 m long, with a lifting capacity of 100 tonnes.".to_string()),
        (3, "سعر الونش المستعمل في مصر حوالي ١٥ مليون جنيه حسب الحالة".to_string()),
    ];
    let st = |a: &str| check_cites(a, &src, &["what is the price?"]).into_iter().map(|c| c.state).collect::<Vec<_>>();
    assert_eq!(st("The asking price is €410,000 [1]."), vec![CiteState::Ok]);
    assert_eq!(st("The asking price is €420,000 [1]."), vec![CiteState::NumberMissing("420,000".into())]);
    assert_eq!(st("The main boom is 60 m long [2]. The asking price is €410,000 [2]."), vec![CiteState::Ok, CiteState::NumberMissing("410,000".into())]);
    assert_eq!(st("Price €410,000 [7]."), vec![CiteState::UnknownSource]);
    assert_eq!(st("السعر المطلوب ٤١٠٬٠٠٠ يورو [1]."), vec![CiteState::Ok], "Arabic answer, English page: the number decides");
    assert_eq!(st("الونش ده حالته كويسة جدًا [2]."), vec![CiteState::Unchecked], "other language, nothing exact to compare");
    assert_eq!(st("سعر الونش المستعمل حوالي ١٥ مليون [3]."), vec![CiteState::Ok]);
    assert_eq!(st("The telescope pads wear quickly on these cranes [2]."), vec![CiteState::WordsMissing]);
    assert_eq!(st("Price €410,000 and boom 60 m [1][2]."), vec![CiteState::Ok], "two citations: either page");
    assert_eq!(cites("a [1, 2] b [١] [x] [3"), vec![1, 2]);
    assert_eq!(sentences("Price 3.5 t. Next one.\nLast"), vec!["Price 3.5 t.", "Next one.", "Last"]);
    assert_eq!(sentences("It costs €410,000. [1][2] Then"), vec!["It costs €410,000. [1][2]", "Then"]);
}

#[test]
fn trust_points_and_reasons() {
    let t = trust("https://www.mascus.com/x", Some(PageDate { day: (2023, 3, 1), from: DateFrom::Published }), "used LTM 1100 price", TODAY);
    assert_eq!((t.kind, t.old, t.points, t.level), (Kind::Market, true, 1, Level::Low));
    assert_eq!(t.why, vec!["kind:market", "date:2023-03-01", "old"]);
    let t = trust("https://www.mascus.com/x", Some(PageDate { day: (2023, 3, 1), from: DateFrom::Published }), "LTM 1100 boom length", TODAY);
    assert_eq!((t.old, t.level), (false, Level::Medium), "old only matters when the answer depends on time");
    assert_eq!(trust("https://liebherr.com/", None, "x", TODAY).why, vec!["kind:maker", "date:unknown"]);
}

// ---------- generators ----------

const BRANDS: &[&str] = &["mascus", "machineryline", "truck1", "liebherr", "tadano", "reuters", "ahram", "autoline", "cranenetwork", "olx", "dubizzle", "youm7", "hatla2ee", "contactcars", "masrawy"];
const ENDS: &[&str] = &["com", "de", "nl", "fr", "it", "eu", "net", "org", "co.uk", "com.eg", "org.eg", "com.sa", "com.tr", "co.ae", "com.au", "io", "info", "ae"];
const SUBS: &[&str] = &["", "www.", "m.", "de.", "en.", "shop.", "used.", "ar.", "www2.", "amp."];

fn pick<'a>(r: &mut Rng, xs: &[&'a str]) -> &'a str { xs[r.range(0, xs.len() as u64 - 1) as usize] }

fn made_brand(r: &mut Rng, i: usize) -> String {
    let parts = ["crane", "lift", "heavy", "nile", "delta", "max", "pro", "trade", "hub", "baraka", "masr", "gulf", "euro", "cargo"];
    format!("{}{}{}", parts[r.range(0, 13) as usize], parts[r.range(0, 13) as usize], i)
}

fn hard_url(r: &mut Rng, brand: &str, hard: bool, shape: &mut Vec<&'static str>) -> String {
    let sub = pick(r, SUBS);
    let end = pick(r, ENDS);
    let scheme = if r.chance(80) { "https://" } else { "http://" };
    let mut host = format!("{sub}{brand}.{end}");
    let mut url;
    if hard && r.chance(30) { host = host.to_uppercase(); shape.push("caps"); }
    if hard && r.chance(15) { host.push('.'); shape.push("dot"); }
    url = format!("{scheme}{host}");
    if hard && r.chance(15) { url = format!("{scheme}user@{host}"); shape.push("user"); }
    if hard && r.chance(20) { url.push_str(":8443"); shape.push("port"); }
    let paths: &[&'static str] = &["", "/", "/used/liebherr-ltm-1100-4.2", "/p?id=77&q=crane#top", "/ar/عرض/٧٧", "/en/products/mobile-cranes/ltm-1100-4-2.html", "/search?make=tadano&page=2", "/listing/8841023-xcmg-qy50"];
    let path = pick(r, paths);
    url.push_str(path);
    shape.push(path);
    if hard && r.chance(20) { url = format!("  {url}  "); shape.push("spaces"); }
    shape.push(end);
    shape.push(if sub.is_empty() { "-" } else { sub });
    url
}

/// B2: N addresses from K different sites → K. The same site may come in other countries and sub-sites.
fn gen_sites(seed: u64, n: usize, hard: bool) -> (usize, usize) {
    let mut r = Rng::new(seed);
    let mut shapes = HashSet::new();
    let mut ok = 0;
    for i in 0..n {
        let k = r.range(1, 5) as usize;
        let mut brands: Vec<String> = Vec::new();
        while brands.len() < k {
            let b = if r.chance(60) { pick(&mut r, BRANDS).to_string() } else { made_brand(&mut r, i * 10 + brands.len()) };
            if !brands.contains(&b) { brands.push(b); }
        }
        let total = k + r.range(0, 4) as usize;
        let mut urls = Vec::new();
        let mut shape = vec![];
        for j in 0..total { let b = brands[if j < k { j } else { r.range(0, k as u64 - 1) as usize }].clone(); urls.push(hard_url(&mut r, &b, hard, &mut shape)); }
        let refs: Vec<&str> = urls.iter().map(|s| s.as_str()).collect();
        if distinct_sites(&refs) == k { ok += 1; } else if seed < 3 { eprintln!("sites: {urls:?} want {k} got {}", distinct_sites(&refs)); }
        shapes.insert(format!("{k}{total}{}", shape.join(",")));
    }
    (ok, shapes.len())
}

/// Real official addresses (the first version glued ".gov" onto random endings: "capmas.gov.co.ae").
const OFFICIAL_URLS: &[&str] = &["https://www.capmas.gov.eg/Pages/StaticPages.aspx?page_id=5035", "https://www.cbe.org.eg/en/economic-research", "https://www.osha.gov/cranes-derricks",
    "https://www.hse.gov.uk/work-equipment-machinery/loler.htm", "https://mts.gov.eg/ar/", "https://www.gafi.gov.eg/English/", "https://ec.europa.eu/eurostat/web/main", "https://web.mit.edu/x"];

const PUB: &[&str] = &["article:published_time", "datePublished", "date", "pubdate", "publishdate", "DC.date.issued", "og:published_time", "citation_publication_date", "parsely-pub-date"];
const UPD: &[&str] = &["article:modified_time", "dateModified", "og:updated_time"];

fn rand_day(r: &mut Rng) -> Day {
    let y = r.range(2005, 2026) as i32;
    let m = r.range(1, 12) as u32;
    let d = r.range(1, 28) as u32;
    if (y, m, d) > TODAY { (2026, 11, d) } else { (y, m, d) }
}

fn day_text(r: &mut Rng, d: Day, hard: bool, shape: &mut Vec<&'static str>) -> String {
    let f = r.range(0, 4);
    shape.push(["iso", "iso-time", "iso-z", "slash", "compact"][f as usize]);
    let t = match f {
        0 => format!("{:04}-{:02}-{:02}", d.0, d.1, d.2),
        1 => format!("{:04}-{:02}-{:02}T{:02}:{:02}:00+02:00", d.0, d.1, d.2, r.range(0, 23), r.range(0, 59)),
        2 => format!("{:04}-{:02}-{:02}T08:00:00Z", d.0, d.1, d.2),
        3 => format!("{:04}/{:02}/{:02}", d.0, d.1, d.2),
        _ => format!("{:04}{:02}{:02}", d.0, d.1, d.2),
    };
    if hard && r.chance(10) { shape.push("arabic-digits"); return t.chars().map(|c| if c.is_ascii_digit() { char::from_u32('٠' as u32 + (c as u32 - '0' as u32)).unwrap() } else { c }).collect(); }
    if hard && r.chance(15) { shape.push("pad"); return format!(" {t} "); }
    t
}

fn meta(r: &mut Rng, key: &str, val: &str, hard: bool, shape: &mut Vec<&'static str>) -> String {
    let an = pick(r, &["property", "name", "itemprop"]);
    shape.push(an);
    let q = if hard && r.chance(30) { shape.push("single-quote"); '\'' } else { '"' };
    let (a, c) = (format!("{an}={q}{key}{q}"), format!("content={q}{val}{q}"));
    let tag = if r.chance(50) { "meta" } else { shape.push("content-first"); "meta" };
    let inner = if shape.last() == Some(&"content-first") { format!("{c} {a}") } else { format!("{a} {c}") };
    let t = format!("<{tag} {inner}{}>", if r.chance(50) { " /" } else { "" });
    if hard && r.chance(20) { shape.push("upper-tag"); t.replace("<meta", "<META").replace("content=", "CONTENT=") } else { t }
}

/// B3: a page whose date comes from one channel (or none), with distractors: other dates in the
/// text, broken or future dates in the data, lower-priority channels with other dates.
fn gen_dates(seed: u64, n: usize, hard: bool) -> (usize, usize) {
    let mut r = Rng::new(seed);
    let mut shapes = HashSet::new();
    let mut ok = 0;
    for _ in 0..n {
        let mut shape: Vec<&'static str> = vec![];
        let mut head = String::new();
        let mut body = String::from("<p>Liebherr LTM 1100-4.2, sehr guter Zustand.</p>");
        let mut url = format!("https://{}.com/listing/{}", pick(&mut r, BRANDS), r.range(100, 999));
        // which channels are present (each with its own date)
        let p = r.chance(40).then(|| rand_day(&mut r));
        let jl = r.chance(25).then(|| rand_day(&mut r));
        let tt = r.chance(30).then(|| rand_day(&mut r));
        let up = r.chance(30).then(|| rand_day(&mut r));
        let ud = r.chance(25).then(|| rand_day(&mut r));
        if let Some(d) = p { let k = pick(&mut r, PUB); shape.push(k); let v = day_text(&mut r, d, hard, &mut shape); head.push_str(&meta(&mut r, k, &v, hard, &mut shape)); shape.push("meta-pub"); }
        if let Some(d) = jl { let v = day_text(&mut r, d, hard, &mut shape); let sp = if hard && r.chance(30) { " " } else { "" }; body.push_str(&format!(r#"<script type="application/ld+json">{{"@context":"https://schema.org","@type":"Product","datePublished"{sp}:{sp}"{v}","name":"crane"}}</script>"#)); shape.push("jsonld"); }
        if let Some(d) = tt { let v = day_text(&mut r, d, false, &mut shape); body.push_str(&format!(r#"<span>Posted <time class="t" datetime="{v}">{}</time></span>"#, d.2)); shape.push("time"); }
        if let Some(d) = up { let k = pick(&mut r, UPD); shape.push(k); let v = day_text(&mut r, d, hard, &mut shape); head.push_str(&meta(&mut r, k, &v, hard, &mut shape)); shape.push("meta-upd"); }
        if let Some(d) = ud { url = format!("https://news.example/{:04}/{:02}/{:02}/crane-prices-{}", d.0, d.1, d.2, r.range(1, 99)); shape.push("url"); }
        // distractors
        if r.chance(50) { body.push_str(&format!("<p>Built 2016, first registered {}-0{}-1{}.</p>", r.range(1998, 2020), r.range(1, 9), r.range(0, 9))); shape.push("text-date"); }
        if hard && r.chance(30) { head.insert_str(0, &meta(&mut r, "date", "2023-02-30", hard, &mut shape)); shape.push("bad-day"); }
        if hard && r.chance(20) { head.insert_str(0, &meta(&mut r, "date", "2031-05-05", hard, &mut shape)); shape.push("future"); }
        if hard && r.chance(15) { body.push_str("<p>\u{200f}٢٠١٩-٠١-٠١\u{200e}</p>"); shape.push("text-ar-date"); }
        // what the page says for itself: published (meta, then JSON-LD) → time → updated → address
        let want = p.map(|d| (d, DateFrom::Published)).or(jl.map(|d| (d, DateFrom::Published))).or(tt.map(|d| (d, DateFrom::TimeTag))).or(up.map(|d| (d, DateFrom::Updated))).or(ud.map(|d| (d, DateFrom::Address)));
        let html = format!("<html><head>{head}</head><body>{body}</body></html>");
        let got = page_date(&html, &url, TODAY).map(|g| (g.day, g.from));
        if got == want { ok += 1; } else if seed < 3 { eprintln!("dates: want {want:?} got {got:?}\n{html}\n{url}"); }
        shapes.insert(shape.join(","));
    }
    (ok, shapes.len())
}

/// Sources giving one value: (address, page date).
type Vals = Vec<(String, Option<PageDate>)>;

/// B4: scenarios with a known right outcome, built from random sites, dates and questions.
fn gen_prefer(seed: u64, n: usize, hard: bool) -> (usize, usize) {
    let mut r = Rng::new(seed);
    let mut shapes = HashSet::new();
    let mut ok = 0;
    let makers = ["liebherr", "tadano", "xcmg", "sany", "zoomlion", "demag", "terex"];
    let markets = ["mascus", "machineryline", "truck1", "autoline", "cranenetwork", "ritchiebros"];
    let news = ["reuters", "ahram", "youm7", "bbc", "khl"];
    let forums = ["reddit", "quora", "facebook", "youtube"];
    let qs_time = ["Used Liebherr LTM 1100 price", "سعر ونش تادانو مستعمل النهارده كام", "latest XCMG QY50 price in Egypt", "بكام الونش ده دلوقتي"];
    let qs_fact = ["LTM 1100-4.2 boom length", "قدرة رفع ونش تادانو GR-500", "how many axles does the XCMG QY50 have", "طول ذراع ليبهر"];
    for _ in 0..n {
        let sc = r.range(0, 6);
        let fresh = |r: &mut Rng| Some(PageDate { day: (2026, r.range(7, 11) as u32, r.range(1, 28) as u32), from: DateFrom::Published });
        let old = |r: &mut Rng| Some(PageDate { day: (r.range(2015, 2024) as i32, r.range(1, 12) as u32, r.range(1, 28) as u32), from: DateFrom::Published });
        let mut ushape: Vec<&'static str> = vec![];
        let mut url = |r: &mut Rng, b: &str| hard_url(r, b, hard, &mut ushape);
        // (sources per value: (url, date)), question, expected kind of pick
        let (vals, q, want): (Vec<Vals>, &str, &str) = match sc {
            // maker/official vs a forum → the maker wins
            0 => { let m = pick(&mut r, &makers); let f = pick(&mut r, &forums); (vec![vec![(url(&mut r, m), fresh(&mut r))], vec![(url(&mut r, f), fresh(&mut r))]], pick(&mut r, &qs_fact), "winner0") }
            // two different high sources disagree → both shown
            1 => { let m = pick(&mut r, &makers); (vec![vec![(url(&mut r, m), fresh(&mut r))], vec![(pick(&mut r, OFFICIAL_URLS).to_string(), fresh(&mut r))]], pick(&mut r, &qs_fact), "both") }
            // market vs market, one site each → not sure
            2 => { let a = pick(&mut r, &markets); let mut b = pick(&mut r, &markets); while b == a { b = pick(&mut r, &markets); } (vec![vec![(url(&mut r, a), fresh(&mut r))], vec![(url(&mut r, b), fresh(&mut r))]], pick(&mut r, &qs_time), "unsure") }
            // a value two sites agree on vs one site → the agreed one wins
            3 => { let a = pick(&mut r, &markets); let mut c = pick(&mut r, &markets); while c == a { c = pick(&mut r, &markets); } let nw = pick(&mut r, &news);
                   let (u1, d1) = (url(&mut r, c), fresh(&mut r)); let (u2, d2) = (url(&mut r, a), fresh(&mut r)); let (u3, d3) = (url(&mut r, nw), fresh(&mut r));
                   (vec![vec![(u1, d1)], vec![(u2, d2), (u3, d3)]], pick(&mut r, &qs_time), "winner1") }
            // on a price question, an old market page vs a fresh market page → the fresh one wins
            4 => { let a = pick(&mut r, &markets); let mut b = pick(&mut r, &markets); while b == a { b = pick(&mut r, &markets); } (vec![vec![(url(&mut r, a), old(&mut r))], vec![(url(&mut r, b), fresh(&mut r))]], pick(&mut r, &qs_time), "winner1") }
            // the same site twice (other country) is not "two sites" → still not sure against another market
            5 => { let a = pick(&mut r, &markets); let mut b = pick(&mut r, &markets); while b == a { b = pick(&mut r, &markets); } (vec![vec![(url(&mut r, a), fresh(&mut r)), (url(&mut r, a), fresh(&mut r))], vec![(url(&mut r, b), fresh(&mut r))]], pick(&mut r, &qs_time), "unsure") }
            // on a fact question an old page is not punished: old maker vs fresh forum → maker
            _ => { let m = pick(&mut r, &makers); let f = pick(&mut r, &forums); (vec![vec![(url(&mut r, f), fresh(&mut r))], vec![(url(&mut r, m), old(&mut r))]], pick(&mut r, &qs_fact), "winner1") }
        };
        let mut nsrc = 0;
        let claims: Vec<Claim> = vals.iter().enumerate().map(|(i, ss)| Claim { value: format!("{}", 50 + i), sources: ss.iter().map(|(u, d)| { nsrc += 1; (nsrc, site_key(u), trust(u, *d, q, TODAY).points) }).collect() }).collect();
        let got = prefer(&claims);
        let good = match want {
            "winner0" => got == Pick::Winner { best: 0, others: vec![1] },
            "winner1" => got == Pick::Winner { best: 1, others: vec![0] },
            "both" => got == Pick::Both(vec![0, 1]),
            "unsure" => got == Pick::Unsure(vec![0, 1]),
            _ => false,
        };
        if good { ok += 1; } else if seed < 3 { eprintln!("prefer sc{sc} q={q} want {want} got {got:?} {claims:?} {vals:?}"); }
        let _ = &mut url;
        ushape.sort();
        shapes.insert(format!("{sc}{q}{}{}", vals.iter().map(|v| v.len()).sum::<usize>(), ushape.join(",")));
    }
    (ok, shapes.len())
}

/// B5: answers built from the real source facts (right), with a changed number, the wrong source,
/// a source that doesn't exist, or another language.
fn gen_cites(seed: u64, n: usize, hard: bool) -> (usize, usize) {
    let mut r = Rng::new(seed);
    let mut shapes = HashSet::new();
    let mut ok = 0;
    // (English page sentence, English answer, Arabic answer): {n} is the number
    let facts: &[(&str, &str, &str)] = &[
        ("Asking price for this Liebherr crane is €{n} excluding transport.", "The asking price for this Liebherr crane is €{n}", "السعر المطلوب للونش ده €{n}"),
        ("The telescopic main boom reaches {n} m on the Tadano model.", "The telescopic main boom reaches {n} m", "الذراع التلسكوبي الرئيسي بيوصل {n} م"),
        ("Total crane operating hours recorded: {n} hours.", "Recorded crane operating hours are {n}", "ساعات تشغيل الونش {n} ساعة"),
        ("Maximum lifting capacity is {n} tonnes at minimum radius.", "Maximum lifting capacity is {n} tonnes", "أقصى قدرة رفع {n} طن"),
        ("Shipping from Rotterdam to Alexandria costs about ${n} per unit.", "Shipping from Rotterdam to Alexandria costs about ${n}", "الشحن من روتردام لإسكندرية حوالي ${n}"),
        ("Counterweight configuration totals {n} kg with ballast.", "The counterweight configuration totals {n} kg", "الثقل الموازن إجمالي {n} كجم"),
    ];
    let ar_facts: &[(&str, &str)] = &[
        ("سعر الونش المستعمل في السوق المصري حوالي {n} جنيه حسب الحالة", "سعر الونش المستعمل في السوق المصري حوالي {n} جنيه"),
        ("تكلفة صيانة الهيدروليك السنوية للونش تقريبا {n} جنيه", "تكلفة صيانة الهيدروليك السنوية للونش حوالي {n} جنيه"),
        ("مرتب سواق الونش في القاهرة بيبدأ من {n} جنيه في الشهر", "مرتب سواق الونش في القاهرة بيبدأ من {n} جنيه"),
    ];
    let num = |r: &mut Rng| -> String { let v = r.range(12, 980_000); if v >= 1000 && r.chance(60) { let s = v.to_string(); let (a, b) = s.split_at(s.len() - 3); format!("{a},{b}") } else { v.to_string() } };
    for _ in 0..n {
        let mut shape: Vec<String> = vec![];
        // 2–4 sources, each one fact with its own number
        let k = r.range(2, 4) as usize;
        let mut idx: Vec<usize> = Vec::new();
        while idx.len() < k { let i = r.range(0, (facts.len() + ar_facts.len()) as u64 - 1) as usize; if !idx.contains(&i) { idx.push(i); } }
        let nums: Vec<String> = (0..k).map(|_| num(&mut r)).collect();
        let srcs: Vec<(usize, String)> = idx.iter().zip(&nums).enumerate().map(|(j, (i, v))| (j + 1, if *i < facts.len() { facts[*i].0.replace("{n}", v) } else { ar_facts[*i - facts.len()].0.replace("{n}", v) })).collect();
        let t = r.range(0, k as u64 - 1) as usize; // the fact the answer talks about
        let i = idx[t];
        let src_ar = i >= facts.len();
        let ans_ar = if src_ar { true } else { r.chance(40) };
        let mut v = nums[t].clone();
        let case = r.range(0, 3);
        let mut cite = t + 1;
        match case {
            1 => { // number changed
                let mut w = num(&mut r); while srcs.iter().any(|s| superapp_engine::research::numbers(&s.1).iter().any(|x| x.plain == superapp_engine::research::plain(&w))) { w = num(&mut r); } v = w; }
            2 => { cite = (t + 1) % k + 1; } // the wrong source
            3 => { cite = k + 1 + r.range(0, 5) as usize; } // a source that doesn't exist
            _ => {}
        }
        let base = if src_ar { ar_facts[i - facts.len()].1.to_string() } else if ans_ar { facts[i].2.to_string() } else { facts[i].1.to_string() };
        let mut s = base.replace("{n}", &v);
        if hard && r.chance(20) { s = s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('٠' as u32 + (c as u32 - '0' as u32)).unwrap() } else if c == ',' && ans_ar { '٬' } else { c }).collect(); shape.push("ar-digits".into()); }
        let mark = if hard && r.chance(20) { shape.push("ar-cite".into()); format!("[{}]", cite.to_string().chars().map(|c| char::from_u32('٠' as u32 + (c as u32 - '0' as u32)).unwrap()).collect::<String>()) } else { format!("[{cite}]") };
        let place = r.range(0, 2);
        shape.push(format!("place{place}{}", v.contains(',')));
        s = match place { 0 => format!("{s} {mark}."), 1 => format!("{s}. {mark}"), _ => format!("{s}{mark}") };
        if hard && r.chance(20) { s = format!("\u{200f}{s}\u{200f}"); shape.push("rlm".into()); }
        if hard && r.chance(20) { s = s.replace(' ', "  "); shape.push("spaces".into()); }
        // other sentences around it (no citation, so not checked)
        let wrap = r.range(0, 2);
        shape.push(format!("wrap{wrap}{t}"));
        let answer = match wrap { 0 => s.clone(), 1 => format!("Here is what I found.\n{s}\nCheck it before buying."), _ => format!("ده اللي لقيته: \n{s} وده رأيي.") };
        let got = check_cites(&answer, &srcs, &["what is it?"]);
        let mine: Vec<&CiteCheck> = got.iter().filter(|c| !c.cited.is_empty()).collect();
        let st = mine.first().map(|c| c.state.clone());
        let good = match case {
            0 => st == Some(CiteState::Ok),
            1 => matches!(st, Some(CiteState::NumberMissing(_))),
            2 => matches!(st, Some(CiteState::NumberMissing(_)) | Some(CiteState::WordsMissing)),
            _ => st == Some(CiteState::UnknownSource),
        } && mine.len() == 1;
        if good { ok += 1; } else if seed < 3 { eprintln!("cites case{case} ar={ans_ar} src_ar={src_ar}: {answer:?}\n  {srcs:?}\n  got {got:?}"); }
        shape.push(format!("{case}{ans_ar}{src_ar}{k}{i}"));
        shape.sort();
        shapes.insert(shape.join(","));
    }
    (ok, shapes.len())
}

fn report(name: &str, n: usize, (ok, shapes): (usize, usize)) {
    let share = shapes as f64 / n as f64 * 100.0;
    println!("{name}: {ok}/{n} ({:.2} %), shapes {shapes} ({share:.1} %)", ok as f64 / n as f64 * 100.0);
    assert_eq!(ok, n, "{name}: every case must be right");
}

#[test]
fn generator_sample_2500() {
    // every run: 2,500 per check, HARD mode on (seed 1 prints any failure)
    report("B2 sites (2.5k)", 2_500, gen_sites(1, 2_500, true));
    report("B3 dates (2.5k)", 2_500, gen_dates(1, 2_500, true));
    report("B4 prefer (2.5k)", 2_500, gen_prefer(1, 2_500, true));
    report("B5 cites (2.5k)", 2_500, gen_cites(1, 2_500, true));
}

#[test]
#[ignore = "full run: cargo test --test trust -- --ignored --nocapture"]
fn generator_full_10k_and_held_out() {
    for (name, f) in [("B2 sites", gen_sites as fn(u64, usize, bool) -> (usize, usize)), ("B3 dates", gen_dates), ("B4 prefer", gen_prefer), ("B5 cites", gen_cites)] {
        report(&format!("{name} 10k normal"), 10_000, f(2, 10_000, false));
        report(&format!("{name} 10k HARD"), 10_000, f(2, 10_000, true));
        report(&format!("{name} held-out HARD"), 10_000, f(0xBEEF_2026, 10_000, true));
    }
}
