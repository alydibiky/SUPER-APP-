//! T1 tester build: the safety core. Real signed bundles (a fixed test key, never the real one), then
//! tampered with in every way we could think of; each must give exactly the right answer.
//! 10,000 + held-out + a 2,500 sample every run; HARD mode adds odd paths and formats.

use ed25519_dalek::{Signer, SigningKey};
use std::io::Write;
use superapp_desktop_lib::tester::*;
use superapp_engine::rng::Rng;

fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}
fn public(k: &SigningKey) -> [u8; 32] {
    k.verifying_key().to_bytes()
}

/// A bundle: (zip name, bytes) in order; deflated or stored.
fn zip_of(entries: &[(String, Vec<u8>)], deflate: bool) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opt = zip::write::SimpleFileOptions::default().compression_method(if deflate {
        zip::CompressionMethod::Deflated
    } else {
        zip::CompressionMethod::Stored
    });
    for (n, b) in entries {
        w.start_file(n.as_str(), opt).unwrap();
        w.write_all(b).unwrap();
    }
    w.finish().unwrap().into_inner()
}

fn manifest(files: &[(String, Vec<u8>)], api: u32, commit: &str) -> Manifest {
    Manifest {
        commit: commit.into(),
        built: "2026-12-05T14:05:00Z".into(),
        api,
        files: files
            .iter()
            .map(|(p, b)| FileEntry {
                path: p.clone(),
                size: b.len() as u64,
                sha256: sha256_hex(b),
            })
            .collect(),
    }
}

fn signed(
    files: &[(String, Vec<u8>)],
    m: &Manifest,
    k: &SigningKey,
    hex: bool,
) -> Vec<(String, Vec<u8>)> {
    let mb = serde_json::to_vec_pretty(m).unwrap();
    let sig = k.sign(&mb).to_bytes();
    let sb = if hex {
        sig.iter()
            .map(|x| format!("{x:02x}"))
            .collect::<String>()
            .into_bytes()
    } else {
        sig.to_vec()
    };
    let mut e = vec![
        ("manifest.json".to_string(), mb),
        ("manifest.sig".to_string(), sb),
    ];
    e.extend(files.iter().cloned());
    e
}

fn site_files() -> Vec<(String, Vec<u8>)> {
    vec![
        (
            "dist/index.html".into(),
            b"<!doctype html><div id=root></div><script src=/assets/index-3f2a.js></script>"
                .to_vec(),
        ),
        (
            "dist/assets/index-3f2a.js".into(),
            b"console.log('hi')".to_vec(),
        ),
        (
            "dist/assets/index-9c1d.css".into(),
            b"body{margin:0}".to_vec(),
        ),
    ]
}

#[test]
fn a_good_bundle_is_accepted_and_installed() {
    let k = key(7);
    let f = site_files();
    let m = manifest(&f, SCREENS_API, "a91f0c2");
    let z = zip_of(&signed(&f, &m, &k, false), true);
    let v = verify(&z, &public(&k), SCREENS_API).unwrap();
    assert_eq!(v.manifest, m);
    assert_eq!(
        v.files.keys().cloned().collect::<Vec<_>>(),
        vec![
            "assets/index-3f2a.js",
            "assets/index-9c1d.css",
            "index.html"
        ]
    );
    let root = std::env::temp_dir().join(format!("superapp_tester_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let dir = install(&v, &root).unwrap();
    assert_eq!(
        std::fs::read(dir.join("assets/index-3f2a.js")).unwrap(),
        b"console.log('hi')"
    );
    // installing the same commit again replaces it cleanly; no ".part" or ".old" left behind
    install(&v, &root).unwrap();
    let mut names: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, vec!["a91f0c2"]);
    // serving: only files inside the folder
    assert_eq!(file_for(&dir, "/"), Some(dir.join("index.html")));
    assert_eq!(
        file_for(&dir, "/assets/index-3f2a.js?v=1"),
        Some(dir.join("assets/index-3f2a.js"))
    );
    for bad in [
        "/../a91f0c2/index.html",
        "/..%2f..%2fx",
        "/assets/../../x",
        "/C:/Windows/win.ini",
        "/assets\\index-3f2a.js",
        "/nothing.js",
    ] {
        assert_eq!(file_for(&dir, bad), None, "{bad}");
    }
    assert_eq!(mime(&dir.join("index.html")), "text/html; charset=utf-8");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn paths() {
    for p in ["index.html", "dist/assets/a-1.js", "dist/عربي/x.png"] {
        assert!(safe_path(p), "{p}");
    }
    for p in [
        "", "/x", "../x", "a/../b", "a//b", "a/./b", "a\\b", "C:x", "a/b.", "a/b ", "a\u{0}b",
        "a\nb",
    ] {
        assert!(!safe_path(p), "{p:?}");
    }
    assert!(
        safe_commit("a91f0c2")
            && safe_commit(&"f".repeat(40))
            && !safe_commit("a91f0")
            && !safe_commit("../x0000")
            && !safe_commit("a91f0c2.part")
    );
}

const PARTS: &[&str] = &[
    "assets",
    "img",
    "fonts",
    "index",
    "chat",
    "models",
    "settings",
    "vendor",
    "ar",
    "en",
    "icons",
    "plex-sans",
    "app",
];
const EXTS: &[&str] = &["js", "css", "png", "svg", "woff2", "json", "txt", "webp"];

fn rand_files(r: &mut Rng, hard: bool, shape: &mut Vec<String>) -> Vec<(String, Vec<u8>)> {
    let n = r.range(1, 12) as usize;
    let mut f = vec![(
        "dist/index.html".to_string(),
        format!("<!doctype html><title>{}</title>", r.range(0, 99999)).into_bytes(),
    )];
    while f.len() <= n {
        let depth = r.range(0, 3);
        let mut p = String::from("dist");
        for _ in 0..depth {
            p.push('/');
            p.push_str(PARTS[r.range(0, PARTS.len() as u64 - 1) as usize]);
        }
        let name = format!(
            "{}-{:x}.{}",
            PARTS[r.range(0, PARTS.len() as u64 - 1) as usize],
            r.next_u64() % 0xffff,
            EXTS[r.range(0, EXTS.len() as u64 - 1) as usize]
        );
        p.push('/');
        p.push_str(&name);
        if hard && r.chance(5) {
            p = p.replace("dist/", "dist/عربي/");
            shape.push("arabic-path".into());
        }
        if f.iter().any(|x| x.0 == p) {
            continue;
        }
        let bucket = r.range(0, 3);
        let size = match bucket {
            0 => 0,
            1 => r.range(1, 40),
            2 => r.range(100, 5_000),
            _ => r.range(20_000, 120_000),
        } as usize;
        shape.push(format!(
            "{depth}{bucket}{}",
            p.rsplit('.').next().unwrap_or("")
        ));
        let b: Vec<u8> = (0..size).map(|_| r.range(0, 255) as u8).collect();
        f.push((p, b));
    }
    shape.push(format!("files{}", f.len().min(6)));
    f
}

/// One case: (bundle bytes, expected error code or "ok", expected detail)
fn case(r: &mut Rng, hard: bool, shape: &mut Vec<String>) -> (Vec<u8>, &'static str) {
    let k = key(7);
    let mut f = rand_files(r, hard, shape);
    let commit: String = (0..r.range(7, 40))
        .map(|_| char::from(b"0123456789abcdef"[r.range(0, 15) as usize]))
        .collect();
    let kind = r.range(0, 14);
    shape.push(format!("kind{kind}"));
    let deflate = r.chance(70);
    shape.push(format!("deflate{deflate}"));
    let hex = r.chance(30);
    shape.push(format!("hex{hex}"));
    let mut m = manifest(&f, SCREENS_API, &commit);
    let pick = |r: &mut Rng, n: usize| r.range(0, n as u64 - 1) as usize;
    let (entries, want): (Vec<(String, Vec<u8>)>, &str) = match kind {
        0 => (signed(&f, &m, &k, hex), "ok"),
        1 => {
            // a byte changed after signing (or a file grew)
            let mut e = signed(&f, &m, &k, hex);
            let i = 2 + pick(r, f.len());
            if e[i].1.is_empty() || r.chance(30) {
                e[i].1.push(b'x');
                shape.push("grew".into());
            } else {
                let j = pick(r, e[i].1.len());
                e[i].1[j] ^= 1 + r.range(0, 254) as u8;
            }
            (e, "file_changed")
        }
        2 => {
            let mut e = signed(&f, &m, &k, hex);
            e.push((
                format!("dist/assets/evil-{}.js", r.range(0, 999)),
                b"steal()".to_vec(),
            ));
            (e, "extra_file")
        }
        3 => {
            let mut e = signed(&f, &m, &k, hex);
            let i = 2 + pick(r, f.len());
            e.remove(i);
            (e, "file_missing")
        }
        4 => {
            // the manifest edited after signing, to match a changed file
            let i = pick(r, f.len());
            let mb = serde_json::to_vec_pretty(&m).unwrap();
            let sig = k.sign(&mb).to_bytes().to_vec();
            f[i].1.push(b'!');
            m.files[i].size += 1;
            m.files[i].sha256 = sha256_hex(&f[i].1);
            let mut e = vec![
                (
                    "manifest.json".to_string(),
                    serde_json::to_vec_pretty(&m).unwrap(),
                ),
                ("manifest.sig".to_string(), sig),
            ];
            e.extend(f.iter().cloned());
            (e, "bad_signature")
        }
        5 => (signed(&f, &m, &key(9), hex), "bad_signature"), // someone else's key
        6 => {
            m.api = SCREENS_API + 1 + r.range(0, 3) as u32;
            (signed(&f, &m, &k, hex), "needs_new_installer")
        }
        7 => {
            // a zip entry that tries to leave the folder (not listed)
            let mut e = signed(&f, &m, &k, hex);
            let bad = [
                "../evil.js",
                "dist/../../evil.js",
                "/etc/x",
                "dist\\..\\evil.js",
                "C:/Windows/evil.dll",
                "dist/a/./b.js",
                "dist//x.js",
                "dist/x.js.",
                "dist/x\u{1}.js",
            ];
            let b = bad[pick(r, if hard { bad.len() } else { 3 })];
            shape.push(format!("bad{b}"));
            let at = pick(r, e.len() + 1);
            e.insert(at, (b.to_string(), b"x".to_vec()));
            (e, "bad_path")
        }
        8 => {
            // the signed manifest itself lists a path outside dist/
            let b = ["dist/../evil.js", "evil.js", "assets/x.js"][pick(r, 3)];
            f.push((b.to_string(), b"x".to_vec()));
            let m = manifest(&f, SCREENS_API, &commit);
            (signed(&f, &m, &k, hex), "bad_path")
        }
        9 => {
            f.remove(0);
            let m = manifest(&f, SCREENS_API, &commit);
            (signed(&f, &m, &k, hex), "file_missing")
        }
        10 => {
            // not a zip: random bytes, or a good zip cut short
            let z = zip_of(&signed(&f, &m, &k, hex), deflate);
            let b = if r.chance(50) {
                (0..r.range(0, 300))
                    .map(|_| r.range(0, 255) as u8)
                    .collect()
            } else {
                z[..z.len() / 2].to_vec()
            };
            return (b, "not_zip");
        }
        11 => {
            let mut e = signed(&f, &m, &k, hex);
            e.remove(if r.chance(50) { 1 } else { 0 });
            (e, "no_manifest")
        }
        12 => {
            let mut e = signed(&f, &m, &k, hex);
            let n = e[1].1.len();
            e[1].1.truncate(n - 1 - r.range(0, 5) as usize);
            (e, "bad_signature")
        } // signature cut
        13 => {
            // the same file listed twice (signed)
            let mut m2 = m.clone();
            let i = pick(r, m2.files.len());
            m2.files.push(m2.files[i].clone());
            (signed(&f, &m2, &k, hex), "bad_path")
        }
        _ => {
            // files in a different order in the zip: still fine
            let mut e = signed(&f, &m, &k, hex);
            let tail = e.split_off(2);
            let mut t = tail;
            t.reverse();
            e.splice(0..0, t);
            (e, "ok")
        }
    };
    (zip_of(&entries, deflate), want)
}

fn run(seed: u64, n: usize, hard: bool) -> (usize, usize) {
    let mut r = Rng::new(seed);
    let k = public(&key(7));
    let mut ok = 0;
    let mut shapes = std::collections::HashSet::new();
    for _ in 0..n {
        let mut shape = vec![];
        let (z, want) = case(&mut r, hard, &mut shape);
        let got = match verify(&z, &k, SCREENS_API) {
            Ok(_) => "ok",
            Err(e) => e.code(),
        };
        if got == want {
            ok += 1;
        } else if seed < 3 {
            eprintln!("want {want} got {got} {shape:?}");
        }
        shapes.insert(shape.join(","));
    }
    (ok, shapes.len())
}

fn report(name: &str, n: usize, (ok, shapes): (usize, usize)) {
    println!(
        "{name}: {ok}/{n} ({:.2} %), shapes {shapes} ({:.1} %)",
        ok as f64 / n as f64 * 100.0,
        shapes as f64 / n as f64 * 100.0
    );
    assert_eq!(
        ok, n,
        "{name}: every bundle must get exactly the right answer"
    );
}

#[test]
fn generator_sample_2500() {
    report("tester bundles (2.5k, HARD)", 2_500, run(1, 2_500, true));
}

#[test]
#[ignore = "full run: cargo test --release --test tester -- --ignored --nocapture"]
fn generator_full_10k_and_held_out() {
    report("tester bundles 10k normal", 10_000, run(2, 10_000, false));
    report("tester bundles 10k HARD", 10_000, run(2, 10_000, true));
    report(
        "tester bundles held-out HARD",
        10_000,
        run(0x7E57_2026, 10_000, true),
    );
}

// ---------- getting the newest screens (fake GitHub) ----------

struct FakeHub {
    list: (u16, String),
    download: (u16, Option<String>, Vec<u8>),
    storage: (u16, Vec<u8>),
    seen: std::sync::Mutex<Vec<(String, bool)>>,
}
impl Net for FakeHub {
    fn get(&self, url: &str, token: Option<&str>) -> Result<Reply, String> {
        self.seen
            .lock()
            .unwrap()
            .push((url.to_string(), token.is_some()));
        if url.starts_with("https://api.github.com/repos/alydibiky/SUPER-APP-/actions/artifacts?") {
            return Ok(Reply {
                status: self.list.0,
                location: None,
                body: self.list.1.clone().into_bytes(),
            });
        }
        if url.starts_with("https://api.github.com/repos/alydibiky/SUPER-APP-/actions/artifacts/") {
            return Ok(Reply {
                status: self.download.0,
                location: self.download.1.clone(),
                body: self.download.2.clone(),
            });
        }
        if url.starts_with("https://storage.example/") {
            return Ok(Reply {
                status: self.storage.0,
                location: None,
                body: self.storage.1.clone(),
            });
        }
        Err("dns".into())
    }
}

fn artifact(id: u64, branch: &str, at: &str, expired: bool, url: Option<&str>) -> String {
    let u = url.map(str::to_string).unwrap_or(format!(
        "https://api.github.com/repos/alydibiky/SUPER-APP-/actions/artifacts/{id}/zip"
    ));
    format!(
        r#"{{"id":{id},"name":"screens","expired":{expired},"created_at":"{at}","archive_download_url":"{u}","workflow_run":{{"head_branch":"{branch}","head_sha":"a91f0c2{id}"}}}}"#
    )
}

fn package() -> Vec<u8> {
    let k = key(7);
    let f = site_files();
    let inner = zip_of(
        &signed(&f, &manifest(&f, SCREENS_API, "a91f0c2"), &k, true),
        true,
    );
    zip_of(&[("screens.zip".to_string(), inner)], false)
}

fn hub(
    list: (u16, String),
    download: (u16, Option<String>, Vec<u8>),
    storage: (u16, Vec<u8>),
) -> FakeHub {
    FakeHub {
        list,
        download,
        storage,
        seen: Default::default(),
    }
}

#[test]
fn newest_screens_from_github() {
    let pk = public(&key(7));
    let b = BRANCH;
    let list = format!(
        r#"{{"total_count":4,"artifacts":[{},{},{},{}]}}"#,
        artifact(1, b, "2026-12-05T10:00:00Z", false, None),
        artifact(2, b, "2026-12-05T14:05:00Z", false, None),
        artifact(3, "main", "2026-12-05T15:00:00Z", false, None),
        artifact(4, b, "2026-12-05T16:00:00Z", true, None)
    );
    assert_eq!(
        newest_artifact(list.as_bytes(), b).map(|a| a.0),
        Some(2),
        "newest of this branch, not expired"
    );
    let evil = format!(
        r#"{{"artifacts":[{}]}}"#,
        artifact(
            5,
            b,
            "2026-12-05T10:00:00Z",
            false,
            Some("https://evil.example/steal")
        )
    );
    assert_eq!(
        newest_artifact(evil.as_bytes(), b),
        None,
        "an address that isn't GitHub's API never gets the key"
    );

    // the usual way: GitHub sends us on to its storage, which gets no key
    let h = hub(
        (200, list.clone()),
        (302, Some("https://storage.example/x?sig=1".into()), vec![]),
        (200, package()),
    );
    let v = fetch_newest(&h, Some(" ghp_test "), &pk, SCREENS_API).unwrap();
    assert_eq!(v.manifest.commit, "a91f0c2");
    let seen = h.seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 3);
    for (u, with_key) in &seen {
        assert_eq!(*with_key, u.starts_with("https://api.github.com/"), "{u}");
    }

    let e =
        |h: &FakeHub, t: Option<&str>| fetch_newest(h, t, &pk, SCREENS_API).err().map(|e| e.code());
    let ok_list = (200, list.clone());
    assert_eq!(
        e(
            &hub(ok_list.clone(), (200, None, package()), (200, vec![])),
            Some("k")
        ),
        None,
        "a direct answer works too"
    );
    assert_eq!(
        e(
            &hub(ok_list.clone(), (200, None, package()), (200, vec![])),
            None
        )
        .as_deref(),
        Some("no_key")
    );
    assert_eq!(
        e(
            &hub(ok_list.clone(), (200, None, package()), (200, vec![])),
            Some("  ")
        )
        .as_deref(),
        Some("no_key")
    );
    assert_eq!(
        e(
            &hub((401, "{}".into()), (200, None, vec![]), (200, vec![])),
            Some("k")
        )
        .as_deref(),
        Some("key_refused")
    );
    assert_eq!(
        e(
            &hub((404, "{}".into()), (200, None, vec![]), (200, vec![])),
            Some("k")
        )
        .as_deref(),
        Some("key_refused"),
        "a key without access to the private repo sees 404"
    );
    assert_eq!(
        e(
            &hub(
                (200, r#"{"artifacts":[]}"#.into()),
                (200, None, vec![]),
                (200, vec![])
            ),
            Some("k")
        )
        .as_deref(),
        Some("nothing_yet")
    );
    assert_eq!(
        e(
            &hub(
                ok_list.clone(),
                (302, Some("http://storage.example/x".into()), vec![]),
                (200, package())
            ),
            Some("k")
        )
        .as_deref(),
        Some("bad_reply"),
        "no plain http"
    );
    assert_eq!(
        e(
            &hub(ok_list.clone(), (302, None, vec![]), (200, package())),
            Some("k")
        )
        .as_deref(),
        Some("bad_reply")
    );
    assert_eq!(
        e(
            &hub(
                ok_list.clone(),
                (302, Some("https://storage.example/x".into()), vec![]),
                (403, vec![])
            ),
            Some("k")
        )
        .as_deref(),
        Some("bad_reply")
    );
    assert_eq!(
        e(
            &hub(
                ok_list.clone(),
                (200, None, b"not a zip".to_vec()),
                (200, vec![])
            ),
            Some("k")
        )
        .as_deref(),
        Some("not_zip")
    );
    assert_eq!(
        e(
            &hub(
                ok_list.clone(),
                (200, None, zip_of(&[("other.zip".into(), vec![1])], false)),
                (200, vec![])
            ),
            Some("k")
        )
        .as_deref(),
        Some("no_manifest")
    );
    assert_eq!(
        fetch_newest(
            &hub(ok_list, (200, None, package()), (200, vec![])),
            Some("k"),
            &public(&key(9)),
            SCREENS_API
        )
        .err()
        .map(|e| e.code())
        .as_deref(),
        Some("bad_signature"),
        "signed by someone else"
    );
}

#[test]
fn which_screens_are_used() {
    let root = std::env::temp_dir().join(format!("superapp_tester_active_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(active(&root), None);
    assert!(set_active(&root, "a91f0c2").is_err(), "not installed yet");
    let k = key(7);
    let f = site_files();
    let v = verify(
        &zip_of(
            &signed(&f, &manifest(&f, SCREENS_API, "a91f0c2"), &k, false),
            true,
        ),
        &public(&k),
        SCREENS_API,
    )
    .unwrap();
    install(&v, &root.join("screens")).unwrap();
    set_active(&root, "a91f0c2").unwrap();
    assert_eq!(active(&root).map(|a| a.0).as_deref(), Some("a91f0c2"));
    std::fs::write(root.join("active.txt"), "../../etc").unwrap();
    assert_eq!(
        active(&root),
        None,
        "a tampered pointer is ignored → the installer's own screens"
    );
    clear_active(&root).unwrap();
    clear_active(&root).unwrap();
    assert_eq!(active(&root), None);
    let _ = std::fs::remove_dir_all(&root);
}

// ---------- the desk the screen talks to ----------

use superapp_desktop_lib::tester_desk::{self, MemStore, TesterDesk};

fn desk(root: &std::path::Path, enabled: bool, pk: Option<[u8; 32]>, net: FakeHub) -> TesterDesk {
    TesterDesk::new(
        root.to_path_buf(),
        Box::new(MemStore::default()),
        std::sync::Arc::new(net),
        pk,
        enabled,
    )
}

#[test]
fn the_desk_flow_and_its_guards() {
    let root = std::env::temp_dir().join(format!("superapp_tester_desk_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let list = format!(
        r#"{{"artifacts":[{}]}}"#,
        artifact(2, BRANCH, "2026-12-05T14:05:00Z", false, None)
    );
    let pk = public(&key(7));
    // the normal installer: every tester command refuses, nothing is stored or loaded
    let d = desk(
        &root,
        false,
        Some(pk),
        hub((200, list.clone()), (200, None, package()), (200, vec![])),
    );
    assert_eq!(
        d.set_key("ghp_aaaaaaaaaaaaaaaaaaaaaaaa"),
        Err("not_tester".into())
    );
    assert_eq!(d.check().err().as_deref(), Some("not_tester"));
    assert_eq!(d.use_screens("a91f0c2"), Err("not_tester".into()));
    let i = d.info();
    assert_eq!(
        (i.enabled, i.has_key, i.active.clone()),
        (false, false, None)
    );
    // the tester build before the signing key exists: nothing can be accepted
    let d = desk(
        &root,
        true,
        None,
        hub((200, list.clone()), (200, None, package()), (200, vec![])),
    );
    assert_eq!(d.check().err().as_deref(), Some("not_set_up"));
    assert!(!d.info().set_up);
    // set up
    let d = desk(
        &root,
        true,
        Some(pk),
        hub((200, list), (200, None, package()), (200, vec![])),
    );
    assert_eq!(d.check().err().as_deref(), Some("no_key"));
    for bad in [
        "",
        "short",
        "ghp_aaaa aaaaaaaaaaaaaaaaaaaa",
        "ghp_aaaaaaaaaa\naaaaaaaaaa",
    ] {
        assert_eq!(d.set_key(bad), Err("bad_key".into()), "{bad:?}");
    }
    d.set_key("  github_pat_11AAAAAAAAAAAAAAAAAAAAAA  ")
        .unwrap();
    assert!(d.info().has_key);
    let c = d.check().unwrap();
    assert_eq!((c.commit.as_str(), c.files), ("a91f0c2", 3));
    let i = d.info();
    assert_eq!(
        (i.active.clone(), i.ready.clone()),
        (None, vec!["a91f0c2".to_string()]),
        "checked, but not used until Ali presses Use"
    );
    assert!(d.use_screens("b000000").is_err());
    d.use_screens("a91f0c2").unwrap();
    assert_eq!(d.info().active.as_deref(), Some("a91f0c2"));
    d.back().unwrap();
    assert_eq!(d.info().active, None);
    d.remove_key().unwrap();
    assert!(!d.info().has_key);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn downloaded_screens_get_the_same_security_rule() {
    let conf: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tauri.conf.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        conf["app"]["security"]["csp"].as_str(),
        Some(tester_desk::CSP)
    );
    assert_eq!(
        tester_desk::public_key(),
        None,
        "no signing key yet: waiting for Ali's OK"
    );
}

/// End to end: a bundle made by scripts/screens_bundle.cjs (the build server's script) from the real
/// built screens is accepted by the app's checks. Needs SUPERAPP_SCREENS_BUNDLE (the zip) and
/// SUPERAPP_SCREENS_PUBKEY (hex); otherwise SKIPPED.
#[test]
fn the_build_servers_bundle_is_accepted() {
    let (Ok(zip), Ok(hex)) = (
        std::env::var("SUPERAPP_SCREENS_BUNDLE"),
        std::env::var("SUPERAPP_SCREENS_PUBKEY"),
    ) else {
        println!("SKIPPED: set SUPERAPP_SCREENS_BUNDLE and SUPERAPP_SCREENS_PUBKEY");
        return;
    };
    let mut pk = [0u8; 32];
    for (i, b) in pk.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap();
    }
    let bytes = std::fs::read(zip).unwrap();
    let v = verify(&bytes, &pk, SCREENS_API).unwrap_or_else(|e| panic!("refused: {e:?}"));
    assert!(
        v.files.contains_key("index.html") && v.files.len() >= 3,
        "{:?}",
        v.files.keys().collect::<Vec<_>>()
    );
    println!(
        "accepted: commit {} · {} files · api {}",
        v.manifest.commit,
        v.files.len(),
        v.manifest.api
    );
    // and the same bundle signed by another key is refused
    assert_eq!(
        verify(&bytes, &public(&key(3)), SCREENS_API).err(),
        Some(BundleError::BadSignature)
    );
}
