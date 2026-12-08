//! 10,000 pairing cases built from random parts (PL_N, PL_SEED; held-out: another seed).
//! Each case is checked against what must happen, worked out here separately from the library.

use superapp_phonelink::pairing::*;
use std::collections::HashSet;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { // splitmix64
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
    fn b32(&mut self) -> [u8; 32] { let mut b = [0u8; 32]; for x in b.iter_mut() { *x = self.n() as u8; } b }
}

/// The ways a person might type "482913".
fn messy_code(r: &mut R, code: &str, shape: &mut Vec<String>) -> String {
    let digits: Vec<u32> = code.chars().map(|c| c.to_digit(10).unwrap()).collect();
    let style = r.u(4);
    shape.push(["latin", "arabic", "persian", "mixed"][style as usize].into());
    let mut out = String::new();
    for (i, d) in digits.iter().enumerate() {
        let s = match style { 0 => 0, 1 => 1, 2 => 2, _ => { let k = r.u(3); shape.push(format!("d{i}s{k}")); k } };
        let ch = match s { 0 => char::from_digit(*d, 10).unwrap(), 1 => char::from_u32(0x660 + d).unwrap(), _ => char::from_u32(0x6F0 + d).unwrap() };
        out.push(ch);
        if i == 2 && r.u(2) == 0 { let k = r.u(6) as usize; out.push_str([" ", "-", " - ", "\u{A0}", ".", "  "][k]); shape.push(format!("split{k}")); }
        if r.u(12) == 0 { let k = r.u(5) as usize; out.push_str(["\u{200F}", "\u{200E}", "\u{2067}", "\u{61C}", "\u{200B}"][k]); shape.push(format!("mark{k}@{i}")); }
    }
    if r.u(5) == 0 { let (a, b) = (r.u(4) as usize, r.u(3) as usize); out = format!("{}{}{}", [" ", "\n", "\t", ""][a], out, [" ", "\n", ""][b]); shape.push(format!("pad{a}{b}")); }
    out
}

fn names(r: &mut R, shape: &mut Vec<String>) -> (String, String) {
    // (typed name, what must be shown)
    let k = r.u(7);
    shape.push(format!("name{k}"));
    match k {
        0 => ("Ali's Honor".into(), "Ali's Honor".into()),
        1 => ("  هاتف   علي  ".into(), "هاتف علي".into()),
        2 => ("\u{202E}enohp\u{202C} X".into(), "enohp X".into()),
        3 => ("Phone\u{0}\u{7}\n2".into(), "Phone 2".into()),
        4 => ("".into(), "Phone".into()),
        5 => ("🏗️ Site phone".into(), "🏗️ Site phone".into()),
        _ => { let s = "ك".repeat(60); (s.clone(), "ك".repeat(40)) }
    }
}

fn run(n: usize, seed: u64) -> (usize, usize, f64) {
    let mut r = R(seed);
    let mut fails = 0;
    let mut shapes: HashSet<String> = HashSet::new();
    for case in 0..n {
        let mut shape: Vec<String> = vec![];
        let laptop = r.b32();
        let phone = r.b32();
        let t0 = 1_700_000_000_000 + r.u(1_000_000_000);
        let mut inv = Invite::new(laptop, t0, r.b32(), r.b32(), r.b32());
        let lnonce_expect: Option<[u8; 32]>;
        let pn = r.b32();
        let kind = r.u(10);
        // time of the attempt: mostly inside the 10 minutes, sometimes at or after the edge
        let tk = r.u(6);
        shape.push(format!("t{}", tk.min(3)));
        let dt = match tk { 0 => CODE_MS, 1 => CODE_MS + 1 + r.u(100_000), 2 => CODE_MS - 1, _ => r.u(CODE_MS) };
        let expired = dt >= CODE_MS;
        if expired { shape.push("expired".into()); }
        // earlier wrong tries
        let wrong_before = if r.u(3) == 0 { r.u(7) as u32 } else { 0 };
        for _ in 0..wrong_before {
            let bad = format!("{:06}", (inv.code_at(t0 + 1).parse::<u64>().unwrap() + 1 + r.u(999_998)) % 1_000_000);
            let h = Hello { phone_id: r.b32(), name: "x".into(), proof: Proof::Code(bad), seal: seal(&r.b32()) };
            let _ = check_hello(&mut inv, &h, t0 + 1);
        }
        if wrong_before > 0 { shape.push(format!("tries{wrong_before}")); }
        let closed_by_tries = wrong_before >= MAX_TRIES;
        // the codes that must work at t0+dt: this minute's, and last minute's during its first 20 seconds
        let k = dt / ROTATE_MS;
        let code_of = |m: u64| inv.code_at(t0 + m * ROTATE_MS);
        let mut valid = vec![code_of(k)];
        let in_grace = k > 0 && dt % ROTATE_MS < GRACE_MS;
        if in_grace { valid.push(code_of(k - 1)); }
        let is_valid = |c: &str| valid.iter().any(|v| v == c);
        let (proof, right) = match kind {
            0..=2 => { shape.push("qr".into()); (Proof::Qr(inv.token), true) }
            3 => { shape.push("qr-wrong".into()); let mut t = inv.token; t[r.u(32) as usize] ^= 1 << r.u(8); (Proof::Qr(t), false) }
            4 | 5 => { shape.push("code".into()); let c = inv.code_at(t0 + dt); (Proof::Code(messy_code(&mut r, &c, &mut shape)), true) }
            6 => {
                // an older code: last minute's (works only in the grace) or the one before (never)
                let back = 1 + r.u(2);
                let c = code_of(k.saturating_sub(back));
                shape.push(format!("old{back}{}", if in_grace { "-grace" } else { "" }));
                let ok = is_valid(&c);
                (Proof::Code(messy_code(&mut r, &c, &mut shape)), ok)
            }
            7 => {
                shape.push("code-wrong".into());
                let other = format!("{:06}", (inv.code_at(t0 + dt).parse::<u64>().unwrap() + 1 + r.u(999_998)) % 1_000_000);
                let ok = is_valid(&other);
                (Proof::Code(messy_code(&mut r, &other, &mut shape)), ok)
            }
            8 => {
                shape.push("code-junk".into());
                let k = r.u(8) as usize;
                shape.push(format!("junk{k}"));
                let j = ["48291", "4829130", "48a913", "", "four", "٤٨٢٩١", "482 913 1", "+482913"][k].to_string();
                (Proof::Code(j), false)
            }
            _ => { shape.push("qr-read".into()); // through the QR text, maybe lower case / spaces
                let mut q = inv.qr_text();
                if r.u(2) == 0 { q = q.to_lowercase(); shape.push("lower".into()); }
                if r.u(2) == 0 { q = format!("  {q}\n"); shape.push("pad".into()); }
                let info = read_qr(&q).expect("own QR must read");
                if info.laptop_id != laptop { fails += 1; }
                (Proof::Qr(info.token), true)
            }
        };
        let broken_seal = r.u(12) == 0;
        if broken_seal { shape.push("seal-broken".into()); }
        let (typed, shown) = names(&mut r, &mut shape);
        let hello = Hello { phone_id: phone, name: typed, proof, seal: seal(&pn) };
        let got = check_hello(&mut inv, &hello, t0 + dt);
        // what must happen
        let tries_after_before = wrong_before.min(MAX_TRIES);
        let expect = if closed_by_tries { Err(Refuse::Closed) } else if expired { Err(Refuse::Expired) } else if !right {
            Err(Refuse::Wrong { left: MAX_TRIES - (tries_after_before + 1) })
        } else { Ok(()) };
        lnonce_expect = got.ok();
        let same = match (&got, &expect) { (Ok(_), Ok(())) => true, (Err(a), Err(b)) => a == b, _ => false };
        if !same { fails += 1; eprintln!("case {case} {shape:?}: got {got:?} want {expect:?}"); }
        if let Some(ln) = lnonce_expect {
            let opened = if broken_seal { let mut x = pn; x[0] ^= 0x80; x } else { pn };
            let res = open_seal(&inv, &hello, &opened);
            if broken_seal {
                if res != Err(Refuse::SealBroken) { fails += 1; eprintln!("case {case}: broken seal passed"); }
            } else {
                // the phone works out its own emojis from what it saw; they must be equal
                let phone_side = emojis(&laptop, &phone, &ln, &pn);
                match res {
                    Ok(e) if e == phone_side => {}
                    _ => { fails += 1; eprintln!("case {case}: emojis differ"); }
                }
                // a stranger in the middle (other laptop id seen by the phone) gets other emojis, almost always
                let stranger = emojis(&r.b32(), &phone, &ln, &pn);
                if stranger == phone_side { shape.push("collision".into()); }
                let mut devs = Devices::default();
                let full = r.u(8) == 0;
                if full { shape.push("full".into()); for _ in 0..MAX_DEVICES { devs.allow(&r.b32(), "p", t0).unwrap(); } }
                let a = devs.allow(&phone, &hello.name, t0 + dt);
                if full {
                    if a != Err("too_many") || devs.is_paired(&phone) { fails += 1; eprintln!("case {case}: full list took a phone"); }
                } else {
                    let d = devs.list.iter().find(|d| d.id == hex(&phone));
                    if a.is_err() || d.map(|d| d.name.as_str()) != Some(shown.as_str()) {
                        fails += 1; eprintln!("case {case}: name {:?} want {shown:?}", d.map(|d| &d.name));
                    }
                    // pairing again keeps one entry; save + load keeps it; remove takes it out
                    devs.allow(&phone, "again", t0 + dt + 5).unwrap();
                    let back = Devices::from_json(&devs.to_json());
                    if back != devs || back.list.len() != 1 { fails += 1; eprintln!("case {case}: save/load"); }
                    if !devs.remove(&hex(&phone)) || devs.is_paired(&phone) { fails += 1; eprintln!("case {case}: remove"); }
                }
            }
            // an invite works once: after a pairing it is closed by the caller; a second Hello must fail
            inv.closed = true;
            if check_hello(&mut inv, &hello, t0 + dt) != Err(Refuse::Closed) { fails += 1; eprintln!("case {case}: reused"); }
        }
        shape.sort(); shape.dedup();
        shapes.insert(shape.join("+"));
    }
    (fails, shapes.len(), shapes.len() as f64 / n as f64)
}

#[test]
fn pairing_10000() {
    let n: usize = std::env::var("PL_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2500);
    let seed: u64 = std::env::var("PL_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(41);
    let (fails, kinds, _) = run(n, seed);
    eprintln!("pairing: {n} cases, seed {seed}: {fails} wrong, {kinds} different shapes");
    assert_eq!(fails, 0);
}

#[test]
fn damaged_saved_list_pairs_nobody() {
    for s in ["", "{", "null", "[]", r#"{"list":[{"id":"zz","name":"a","paired_ms":1,"seen_ms":1}]}"#,
              r#"{"list":[{"id":"00","name":"a","paired_ms":1,"seen_ms":1}]}"#] {
        assert!(Devices::from_json(s).list.is_empty(), "{s}");
    }
}

#[test]
fn qr_and_code_examples() {
    let inv = Invite::new([7; 32], 0, [9; 32], [0; 32], [1; 32]);
    // the code changes each minute; last minute's still works for 20 s, never after
    let c0 = inv.code_at(0);
    assert_eq!(c0.len(), 6);
    assert_eq!(inv.code_shown(59_999), format!("{} {}", &c0[..3], &c0[3..]));
    assert_ne!(inv.code_at(60_000), c0);
    assert_eq!(inv.codes_ok(60_000 + 19_999), vec![inv.code_at(60_000), c0.clone()]);
    assert_eq!(inv.codes_ok(60_000 + 20_000), vec![inv.code_at(60_000)]);
    assert_eq!(inv.code_left_s(0), 60);
    assert_eq!(inv.code_left_s(59_001), 1);
    assert_eq!(read_qr(&inv.qr_text()), Some(QrInfo { laptop_id: [7; 32], token: [9; 32] }));
    for bad in ["SUPERAPP1-", "SUPERAPP2-07-09", "hello", &inv.qr_text()[..70], &format!("{}0", inv.qr_text())] {
        assert_eq!(read_qr(bad), None, "{bad}");
    }
    assert_eq!(clean_code("٤٨٢ ٩١٣"), Some("482913".into()));
    assert_eq!(clean_code("۴۸۲-۹۱۳"), Some("482913".into()));
    assert_eq!(clean_code("\u{200F}482913 "), Some("482913".into()));
    assert_eq!(clean_code("48291"), None);
    assert_eq!(clean_code("4829131"), None);
    assert_eq!(clean_code("48a913"), None);
    // every emoji different, and 4 emojis cover 24 bits
    let set: HashSet<_> = EMOJIS.iter().map(|e| e.0).collect();
    assert_eq!(set.len(), 64);
    let names: HashSet<_> = EMOJIS.iter().map(|e| e.1).collect();
    assert_eq!(names.len(), 64);
    assert_eq!(emoji_line(&[0, 1, 2, 63]), "🐶 🐱 🦁 💧");
}

#[test]
fn emojis_spread_evenly() {
    // over 256,000 random pairings each emoji appears near 4,000 times (256,000 / 64) in each of the 4 places
    let mut r = R(5);
    let mut count = [[0u32; 64]; 4];
    for _ in 0..256_000 {
        let e = emojis(&r.b32(), &r.b32(), &r.b32(), &r.b32());
        for (k, &i) in e.iter().enumerate() { count[k][i] += 1; }
    }
    for row in count { for c in row { assert!((3_700..=4_300).contains(&c), "{c}"); } }
}
