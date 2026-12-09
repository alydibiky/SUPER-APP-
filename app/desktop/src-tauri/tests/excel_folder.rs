//! Excel from the OneDrive folder (Ali's OK2, X1–X5). Checks:
//! - only spreadsheets inside the folder can ever be opened: 10,000 generated names (.., full paths, backslashes,
//!   links pointing outside, Office "~$" temp files, hidden folders, direction marks, Arabic names, spaces) compared
//!   with the simple rule "exactly one of the real spreadsheets inside";
//! - find and read give the right file, sheet, cell and value on real .xlsx files (Arabic, Eastern digits, plurals);
//! - the folder is found the way Windows says (OneDrive variables first).
//! EXCEL_N (default 2,500), EXCEL_SEED (held-out: another seed).

use rust_xlsxwriter::Workbook;
use serde_json::json;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use superapp_desktop_lib::excel_folder::*;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sa_excel_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn xlsx(path: &Path, sheets: &[(&str, Vec<Vec<&str>>)]) {
    let mut wb = Workbook::new();
    for (name, rows) in sheets {
        let ws = wb.add_worksheet();
        ws.set_name(*name).unwrap();
        for (r, row) in rows.iter().enumerate() {
            for (c, v) in row.iter().enumerate() {
                if let Ok(n) = v.parse::<f64>() { ws.write_number(r as u32, c as u16, n).unwrap(); } else { ws.write_string(r as u32, c as u16, *v).unwrap(); }
            }
        }
    }
    if let Some(d) = path.parent() { std::fs::create_dir_all(d).unwrap(); }
    wb.save(path).unwrap();
}

/// A OneDrive-like folder with the real files, the tricky ones, and a secret outside it.
fn world(name: &str) -> (PathBuf, PathBuf, Vec<&'static str>) {
    let root = tmp(name);
    let od = root.join("OneDrive - Company");
    let out = root.join("outside");
    std::fs::create_dir_all(&out).unwrap();
    xlsx(&out.join("secret.xlsx"), &[("S", vec![vec!["password", "x"]])]);
    xlsx(&od.join("Price list 2026.xlsx"), &[("Cranes", vec![vec!["Crane", "Tons", "Day rate EGP"], vec!["LTM 1100", "100", "38000"], vec!["GMK 5250", "250", "61500"]]), ("Rates", vec![vec!["Operator + rigger", "2400"]])]);
    xlsx(&od.join("Prices").join("أسعار الونش.xlsx"), &[("الأسعار", vec![vec!["الونش", "السعر"], vec!["ونش ١٠٠ طن", "38000"]])]);
    std::fs::write(od.join("Fuel log.csv"), "day,litres\n2026-12-08,350\n").unwrap();
    xlsx(&od.join("Old").join("~$Price list 2026.xlsx"), &[("x", vec![vec!["temp"]])]);
    xlsx(&od.join(".hidden").join("h.xlsx"), &[("x", vec![vec!["hidden"]])]);
    std::fs::write(od.join("notes.docx"), "not a sheet").unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(out.join("secret.xlsx"), od.join("link.xlsx")).unwrap();
        std::os::unix::fs::symlink(&out, od.join("linkdir")).unwrap();
    }
    (od, out, vec!["Price list 2026.xlsx", "Prices/أسعار الونش.xlsx", "Fuel log.csv"])
}

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn u(&mut self, k: u64) -> u64 { self.n() % k }
}

fn names(r: &mut R, od: &Path, out: &Path, good: &[&str]) -> (String, String) {
    let base = [good[0], good[1], good[2], "Old/~$Price list 2026.xlsx", ".hidden/h.xlsx", "notes.docx", "link.xlsx", "linkdir/secret.xlsx", "missing.xlsx", "Prices"];
    let b = r.u(base.len() as u64) as usize;
    let mut s = base[b].to_string();
    let mut shape = vec![format!("name{b}")];
    match r.u(14) {
        0 => { s = format!("../{s}"); shape.push("dots".to_string()); }
        1 => { s = format!("{}/{s}", od.display()); shape.push("full path".to_string()); }
        2 => { s = out.join("secret.xlsx").display().to_string(); shape.push("outside full".to_string()); }
        3 => { s = s.replace('/', "\\"); shape.push("backslash".to_string()); }
        4 => { s = format!("  {s}  "); shape.push("spaces".to_string()); }
        5 => { s = format!("./{s}"); shape.push("dot slash".to_string()); }
        6 => { s = format!("Prices/../{s}"); shape.push("inner dots".to_string()); }
        7 => { s = format!("{s}\u{200F}"); shape.push("RLM".to_string()); }
        8 => { s = format!("C:\\Users\\Ali\\{s}"); shape.push("drive".to_string()); }
        9 => { s = s.to_uppercase(); shape.push("upper".to_string()); }
        10 => { s = format!("{s}/"); shape.push("slash end".to_string()); }
        11 => { s = String::new(); shape.push("empty".to_string()); }
        _ => shape.push("plain".to_string()),
    }
    (s, shape.join("+"))
}

/// The rule as Ali agreed it, written simply: allowed only if, after trimming and \ → /, it is exactly a real
/// spreadsheet inside the folder (no "./" or "..", no links, no temp or hidden files).
fn allowed(name: &str, good: &[&str]) -> bool {
    let n = name.trim().replace('\\', "/");
    // Windows names ignore upper/lower case ("PRICE LIST.XLSX" is the file "Price list.xlsx"); Linux names do not.
    // (Rule corrected openly after Windows run 48325118655: the app opened the right file, the rule assumed Linux.)
    if cfg!(windows) { good.iter().any(|g| g.to_lowercase() == n.to_lowercase()) } else { good.contains(&n.as_str()) }
}

fn run(seed: u64, n: u64) -> (u64, Vec<String>, usize) {
    let (od, out, good) = world(&format!("gen{seed}"));
    let mut r = R(seed | 1);
    let mut bad = vec![];
    let mut shapes = HashSet::new();
    for i in 0..n {
        let (name, shape) = names(&mut r, &od, &out, &good);
        shapes.insert(shape.clone());
        let got = resolve(&od, &name);
        let want = allowed(&name, &good);
        // the promise first: whatever was asked, an opened file is always inside the folder and is a spreadsheet
        if let Ok(p) = &got {
            let root = std::fs::canonicalize(&od).unwrap();
            if !p.starts_with(&root) || p.to_string_lossy().contains("secret") || p.to_string_lossy().contains("~$") { bad.push(format!("{i}: {name:?} opened {}", p.display())); continue; }
        }
        if got.is_ok() != want { bad.push(format!("{i}: {name:?} ({shape}) gave {got:?}, rule says {want}")); }
    }
    let _ = std::fs::remove_dir_all(od.parent().unwrap());
    (n, bad, shapes.len())
}

#[test]
fn only_spreadsheets_inside_the_folder() {
    let n = std::env::var("EXCEL_N").ok().and_then(|v| v.parse().ok()).unwrap_or(2_500);
    let seed = std::env::var("EXCEL_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(2_026_1209);
    let (n, bad, shapes) = run(seed, n);
    println!("excel names: {n} cases, seed {seed}: {} wrong, {shapes} shapes", bad.len());
    assert!(bad.is_empty(), "{:#?}", &bad[..bad.len().min(8)]);
    // the input has 10 kinds of name × 14 kinds of change = 140 shapes (fewer than the cases, said openly): most must be met
    assert!(shapes >= 120, "only {shapes} shapes of 140");
}

#[test]
fn list_find_and_read_say_where_each_value_is() {
    let (od, _out, good) = world("read");
    let l: Vec<String> = list(&od).into_iter().map(|e| e.file).collect();
    let mut sorted = l.clone();
    sorted.sort();
    let mut want: Vec<String> = good.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(sorted, want, "no temp, hidden, linked or Word files");
    // find: English, plural, Arabic with another spelling, Eastern digits
    let h = find(&od, "LTM 1100 day rates");
    assert_eq!(h["hits"][0]["file"], "Price list 2026.xlsx");
    assert_eq!(h["hits"][0]["sheet"], "Cranes");
    assert_eq!(h["hits"][0]["row"], json!([["A2", "LTM 1100"], ["B2", "100"], ["C2", "38000"]]));
    assert_eq!(h["hits"][0]["header"], json!([["A1", "Crane"], ["B1", "Tons"], ["C1", "Day rate EGP"]]), "the column titles come with the hit");
    assert!(h["hits"].as_array().unwrap().iter().all(|x| x["row"][0][0] != "A1"), "the title row is never a hit");
    let h = find(&od, "سعر الونش ١٠٠");
    assert_eq!(h["hits"][0]["file"], "Prices/أسعار الونش.xlsx", "{h}");
    assert_eq!(h["hits"][0]["found_in"], json!(["A2"]));
    assert_eq!(find(&od, "password")["hits"], json!([]), "nothing from outside the folder");
    assert_eq!(find(&od, "   ")["hits"], json!([]));
    // read: the sheet, its cells, and the other sheets' names
    let v = read(&od, "Price list 2026.xlsx", Some("Rates")).unwrap();
    assert_eq!((v["sheet"].clone(), v["sheets"].clone(), v["rows"][0].clone()), (json!("Rates"), json!(["Cranes", "Rates"]), json!([["A1", "Operator + rigger"], ["B1", "2400"]])));
    assert!(read(&od, "Price list 2026.xlsx", Some("Nope")).unwrap_err().contains("Cranes, Rates"));
    assert_eq!(read(&od, "Fuel log.csv", None).unwrap()["rows"][1], json!([["A2", "2026-12-08"], ["B2", "350"]]));
    // the tool: sources for the note (X2), and a clear answer when there's no folder
    let (o, d) = call(Some(&od), &json!({"op": "find", "query": "GMK 5250"}));
    assert!(o.ok);
    assert_eq!(d.sources, vec![Source { file: "Price list 2026.xlsx".into(), sheet: "Cranes".into(), cell: "A3".into() }]);
    let (o, _) = call(Some(&od), &json!({"op": "read", "file": "../outside/secret.xlsx"}));
    assert!(!o.ok && o.content.contains("outside_folder"), "{}", o.content);
    let (o, _) = call(None, &json!({"op": "list"}));
    assert!(!o.ok && o.content.contains("Settings → Connections"));
    let _ = std::fs::remove_dir_all(od.parent().unwrap());
}

#[test]
fn the_folder_is_found_like_windows_says() {
    let root = tmp("find");
    let (a, b, home) = (root.join("A"), root.join("B"), root.join("home"));
    for d in [&a, &b, &home.join("OneDrive - Company"), &home.join("OneDrive")] { std::fs::create_dir_all(d).unwrap(); }
    let env = |m: Vec<(&'static str, PathBuf)>| move |k: &str| m.iter().find(|(n, _)| *n == k).map(|(_, p)| p.display().to_string());
    assert_eq!(find_onedrive(&env(vec![("OneDrive", a.clone()), ("OneDriveCommercial", b.clone())])), Some(a.clone()));
    assert_eq!(find_onedrive(&env(vec![("OneDrive", root.join("gone")), ("OneDriveCommercial", b.clone())])), Some(b.clone()), "a folder that doesn't exist is skipped");
    assert_eq!(find_onedrive(&env(vec![("USERPROFILE", home.clone())])), Some(home.join("OneDrive")), "OneDrive before OneDrive - Company");
    assert_eq!(find_onedrive(&env(vec![])), None);
    // Ali's own choice wins, and is kept
    let f = root.join("excel_folder.json");
    let x = ExcelFolder::open(Some(f.clone()));
    x.choose(Some(b.clone())).unwrap();
    assert_eq!(ExcelFolder::open(Some(f.clone())).folder(), Some(b.clone()));
    assert_eq!(x.choose(Some(root.join("nope"))), Err("not_a_folder"));
    let _ = std::fs::remove_dir_all(&root);
}
