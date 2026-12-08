//! Generator for "Egypt announced" month fixes with forced neighbours (`Fixes::set_deduced`, `Fixes::align`).
//!
//! Each case builds a random set of Ali's own fixes, then either sets one month (Settings → Dates) or asks the
//! laptop to say Egypt's date for today (the "Use Egypt's date" button). The oracle is separate from the code:
//! - every month near the change is 29–30 days, counted from the plain calendar plus the offsets;
//! - Ali's own other fixes are never changed;
//! - each extra month moved is needed (put it back and some month is 28 or 31 days);
//! - a refusal is checked by brute force: no choice of offsets for the 3 months on each side would work.
//!
//! cargo test --release --test hijri_fix_generators -- --ignored   (main 10k + held-out)

use jiff::civil::Date;
use std::collections::{BTreeMap, HashSet};
use superapp_tools::hijri::*;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % ((hi - lo + 1) as u64)) as i64
    }
    fn chance(&mut self, pct: u64) -> bool {
        self.next() % 100 < pct
    }
}

fn step(y: i32, m: u8, by: i32) -> (i32, u8) {
    let z = y * 12 + (m as i32 - 1) + by;
    (z.div_euclid(12), (z.rem_euclid(12) + 1) as u8)
}

/// Oracle: first day = plain calendar + offset (no code from Fixes).
fn start(map: &BTreeMap<(i32, u8), i8>, y: i32, m: u8, calc: Calc) -> Date {
    let base = from_hijri(HijriDate { year: y, month: m, day: 1 }, calc).unwrap();
    base.checked_add(jiff::Span::new().days(*map.get(&(y, m)).unwrap_or(&0) as i64)).unwrap()
}
fn len(map: &BTreeMap<(i32, u8), i8>, y: i32, m: u8, calc: Calc) -> i64 {
    let (ny, nm) = step(y, m, 1);
    (start(map, ny, nm, calc) - start(map, y, m, calc)).get_days() as i64
}
/// All months from `a` to `b` months away from (y, m) are 29–30 days.
fn all_ok(map: &BTreeMap<(i32, u8), i8>, y: i32, m: u8, a: i32, b: i32, calc: Calc) -> bool {
    (a..=b).all(|k| {
        let (cy, cm) = step(y, m, k);
        (29..=30).contains(&len(map, cy, cm, calc))
    })
}

fn random_fixes(r: &mut Rng, y: i32, m: u8, calc: Calc) -> Fixes {
    let mut f = Fixes::default();
    for _ in 0..r.range(0, 4) {
        let (fy, fm) = step(y, m, r.range(-4, 4) as i32);
        let _ = f.set(fy, fm, Some(r.range(-1, 1) as i8), calc);
    }
    f
}

/// Is there any choice of offsets for the 3 months on each side of (y, m) (Ali's own fixes kept, the asked month
/// as `want` says) that keeps every month 29–30 days and, for align, makes `today` read as `h`?
fn exists(ali: &Fixes, y: i32, m: u8, want: Option<Option<i8>>, today_h: Option<(Date, HijriDate)>, calc: Calc) -> bool {
    let free: Vec<(i32, u8)> = (-3..=3)
        .map(|k| step(y, m, k))
        .filter(|&(cy, cm)| (cy, cm) == (y, m) && want.is_none() || ali.get(cy, cm).is_none() && (cy, cm) != (y, m))
        .collect();
    let n = free.len() as u32;
    for code in 0..3u32.pow(n) {
        let mut map = ali.0.clone();
        if let Some(w) = want {
            match w {
                Some(o) => map.insert((y, m), o),
                None => map.remove(&(y, m)),
            };
        }
        let mut c = code;
        for &k in &free {
            let o = (c % 3) as i8 - 1;
            c /= 3;
            if o == 0 { map.remove(&k); } else { map.insert(k, o); }
        }
        if !all_ok(&map, y, m, -4, 3, calc) {
            continue;
        }
        if let Some((t, h)) = today_h {
            let f = Fixes(map.clone());
            if to_hijri_with(t, calc, &f).map(|x| x.0) != Ok(h) {
                continue;
            }
        }
        return true;
    }
    false
}

fn case(seed: u64) -> Result<String, String> {
    let mut r = Rng(seed);
    let calc = if r.chance(80) { Calc::UmmAlQura } else { Calc::Tabular };
    let tag = |e: String| format!("seed {seed} {calc:?}: {e}");
    let y = r.range(1360, 1590) as i32;
    let m = r.range(1, 12) as u8;
    let ali = random_fixes(&mut r, y, m, calc);
    if r.chance(55) {
        // Settings → Dates: one month, maybe forcing its neighbours
        let want = if r.chance(15) { None } else { Some(r.range(-1, 1) as i8) };
        let mut f = ali.clone();
        match f.set_deduced(y, m, want, calc) {
            Ok(ch) => {
                if ch.first() != Some(&(y, m, want)) {
                    return Err(tag(format!("first change {:?} is not the asked {y}/{m} {want:?}", ch.first())));
                }
                if f.get(y, m) != want {
                    return Err(tag("the asked month wasn't set".into()));
                }
                if !all_ok(&f.0, y, m, -14, 13, calc) {
                    return Err(tag(format!("a month is not 29–30 days after {ch:?}")));
                }
                for (&k, &v) in &ali.0 {
                    if k != (y, m) && f.0.get(&k) != Some(&v) {
                        return Err(tag(format!("Ali's own fix {k:?} changed")));
                    }
                }
                for &(cy, cm, o) in &ch[1..] {
                    if o.is_none_or(|o| !(-1..=1).contains(&o)) {
                        return Err(tag(format!("bad forced value {o:?}")));
                    }
                    // needed: put this one back and some month breaks
                    let mut back = f.0.clone();
                    match ali.get(cy, cm) {
                        Some(v) => back.insert((cy, cm), v),
                        None => back.remove(&(cy, cm)),
                    };
                    if all_ok(&back, y, m, -14, 13, calc) {
                        return Err(tag(format!("{cy}/{cm} moved without need ({ch:?})")));
                    }
                }
                Ok(format!("set-ok-{}-{want:?}", ch.len().min(4)))
            }
            Err(e) => {
                if f != ali {
                    return Err(tag("a refused fix changed something".into()));
                }
                if matches!(e, FixError::Length { .. }) && exists(&ali, y, m, Some(want), None, calc) {
                    return Err(tag(format!("refused ({e:?}) but a choice of neighbour fixes works")));
                }
                Ok(format!("set-refused-{}", matches!(e, FixError::Length { .. })))
            }
        }
    } else {
        // "Use Egypt's date": Egypt's date is the laptop's, a day either side, or the day-30 / day-1 edges
        let today = start(&ali.0, y, m, calc).checked_add(jiff::Span::new().days(r.range(0, 29))).unwrap();
        let (lap, _) = to_hijri_with(today, calc, &ali).map_err(|e| tag(format!("{e:?}")))?;
        let mut opts = vec![lap];
        if lap.day < 30 { opts.push(HijriDate { day: lap.day + 1, ..lap }); }
        if lap.day > 1 { opts.push(HijriDate { day: lap.day - 1, ..lap }); }
        if lap.day == 1 {
            let (py, pm) = step(lap.year, lap.month, -1);
            opts.push(HijriDate { year: py, month: pm, day: 30 });
            opts.push(HijriDate { year: py, month: pm, day: 29 });
        }
        if lap.day >= 29 {
            let (ny, nm) = step(lap.year, lap.month, 1);
            opts.push(HijriDate { year: ny, month: nm, day: 1 });
        }
        let h = opts[r.range(0, opts.len() as i64 - 1) as usize];
        let mut f = ali.clone();
        match f.align(today, h, calc) {
            Ok(ch) => {
                let got = to_hijri_with(today, calc, &f).map(|x| x.0);
                if got != Ok(h) {
                    return Err(tag(format!("after {ch:?} the laptop says {got:?}, Egypt {h:?}")));
                }
                if !all_ok(&f.0, h.year, h.month, -14, 13, calc) {
                    return Err(tag(format!("a month is not 29–30 days after {ch:?}")));
                }
                for (&k, &v) in &ali.0 {
                    let mine = k == (h.year, h.month) || k == step(h.year, h.month, 1);
                    if !mine && f.0.get(&k) != Some(&v) {
                        return Err(tag(format!("Ali's own fix {k:?} changed")));
                    }
                }
                if h == lap && !ch.is_empty() {
                    return Err(tag(format!("nothing differed but {ch:?} changed")));
                }
                Ok(format!("align-ok-{}-{}", ch.len().min(4), (h.day as i32 - lap.day as i32).signum()))
            }
            Err(e) => {
                if f != ali {
                    return Err(tag("a refused align changed something".into()));
                }
                if exists(&ali, h.year, h.month, None, Some((today, h)), calc) {
                    return Err(tag(format!("refused ({e:?}) for Egypt {h:?} on {today}, but a choice of fixes works")));
                }
                Ok("align-refused".into())
            }
        }
    }
}

fn run(name: &str, seeds: std::ops::RangeInclusive<u64>) -> (usize, usize) {
    let (mut pass, mut total, mut shapes, mut fails) = (0, 0, HashSet::new(), vec![]);
    for s in seeds {
        total += 1;
        match case(s) {
            Ok(sig) => { pass += 1; shapes.insert(sig); }
            Err(e) => if fails.len() < 8 { fails.push(e) },
        }
    }
    println!("{name}: {pass}/{total} ({:.2} %), {} outcomes", pass as f64 * 100.0 / total as f64, shapes.len());
    for f in &fails { println!("  FAIL {f}"); }
    (pass, total)
}

#[test]
#[ignore = "full run: cargo test --release --test hijri_fix_generators -- --ignored"]
fn fix_main_10k() {
    let (p, t) = run("fix main", 1..=10_000);
    assert_eq!(p, t);
}
#[test]
#[ignore = "full run, after fixes only"]
fn fix_held_out_10k() {
    let (p, t) = run("fix held-out", 800_001..=810_000);
    assert_eq!(p, t);
}
#[test]
fn fix_sample_2500_every_run() {
    let seed = 3_000_000 + (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() % 1_000) * 2_500;
    let (p, t) = run("fix sample", seed..=seed + 2_499);
    assert_eq!(p, t, "seeds {seed}..");
}

#[test]
fn fix_known() {
    // Egypt says 24 Jumada al-Akhirah 1448 on 2026-12-05; the Saudi table says 25. Moving Jumada al-Akhirah one day
    // later makes Jumada al-Ula 31 days, so Jumada al-Ula must move too (Egypt never has a 31-day month).
    let today = Date::new(2026, 12, 5).unwrap();
    let mut f = Fixes::default();
    let ch = f.align(today, HijriDate { year: 1448, month: 6, day: 24 }, Calc::UmmAlQura).unwrap();
    assert_eq!(to_hijri_with(today, Calc::UmmAlQura, &f).unwrap(), (HijriDate { year: 1448, month: 6, day: 24 }, true));
    assert_eq!(ch[0], (1448, 6, Some(1)));
    assert!(ch.len() >= 2, "{ch:?}");
    // the mistake found 2026-12-05: Egypt says day 30 while the calendar's month has 29 days
    let mut f = Fixes::default();
    let d = from_hijri(HijriDate { year: 1464, month: 3, day: 1 }, Calc::UmmAlQura).unwrap();
    let h = HijriDate { year: 1464, month: 2, day: 30 };
    f.align(d, h, Calc::UmmAlQura).unwrap();
    assert_eq!(to_hijri_with(d, Calc::UmmAlQura, &f).unwrap().0, h);
    // a fix Ali set himself is never moved by a forced neighbour: refused instead
    let mut f = Fixes::default();
    f.set(1448, 5, Some(0), Calc::UmmAlQura).unwrap();
    let before = f.clone();
    assert!(f.set_deduced(1448, 6, Some(1), Calc::UmmAlQura).is_err());
    assert_eq!(f, before);
}
