#!/usr/bin/env python3
"""Open-source licences inside the app (CLAUDE.md: "the About → Open-source licences screen is generated
automatically from them"; only licences safe for commercial use: MIT, Apache-2.0, BSD… — never GPL/AGPL).

Collects every part the Windows app ships:
- Rust: the desktop app's normal dependencies for Windows (cargo metadata), texts from each crate's own files;
- screens: the npm packages in the built page (npm ls --omit=dev), texts from node_modules;
- Python: the interpreter and the 14 wheels packed into the installer (python-windows.lock.json), texts read from
  each wheel's own dist-info (downloaded by its pinned URL and checked by SHA-256, or a folder of the wheels);
- llama.cpp (the engine) from docs/licences_extra.json.

Writes app/desktop/public/licences.json (the screen reads it) and fails when a part's licence is not on the safe list.
  python3 scripts/licences.py            # write
  python3 scripts/licences.py --check    # only check the saved file is up to date and every licence is safe
"""
import hashlib
import io
import json
import os
import re
import subprocess
import sys
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DESK = ROOT / "app" / "desktop"
OUT = DESK / "public" / "licences.json"
LOCK = ROOT / "app" / "sidecar" / "python-windows.lock.json"
EXTRA = ROOT / "docs" / "licences_extra.json"
STANDARD = ROOT / "docs" / "licence_texts"  # the standard text, for a part that ships no licence file of its own
WHEEL_CACHE = Path(os.environ.get("SA_WHEELS", ROOT / ".wheels"))

# Safe for a commercial app. MPL-2.0 is file-level: fine while its files are used unchanged (we never change them).
SAFE = {
    "MIT", "MIT-0", "Apache-2.0", "BSD-1-Clause", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unlicense", "0BSD",
    "Unicode-3.0", "Unicode-DFS-2016", "CC0-1.0", "BSL-1.0", "CDLA-Permissive-2.0", "MPL-2.0", "PSF-2.0", "OFL-1.1",
    "HPND", "MIT-CMU", "BlueOak-1.0.0", "Python-2.0", "X11", "curl", "FTL", "IJG", "libpng-2.0", "CC-BY-4.0",
    # AGG 2.3 (inside PDFium): "permission to copy, use, modify, sell and distribute … provided this copyright notice
    # appears in all copies" (not an SPDX id; read from its own file)
    "AGG-2.3",
}
NEVER = ("GPL", "AGPL", "SSPL", "CC-BY-NC", "BUSL", "Commons-Clause")


def _tokens(expr):
    return re.findall(r"\(|\)|[A-Za-z0-9.\-+]+", expr.replace("/", " OR "))


def safe(expr):
    """Is an SPDX licence expression safe for a commercial app? OR: one safe choice is enough; AND: all of them;
    "X WITH exception": X decides. The old "A/B" spelling means OR. Unknown words are not safe."""
    toks = _tokens(expr or "")
    pos = 0

    def atom():
        nonlocal pos
        if pos >= len(toks):
            raise ValueError("cut off")
        t = toks[pos]
        pos += 1
        if t == "(":
            v = alt()
            if pos >= len(toks) or toks[pos] != ")":
                raise ValueError("no )")
            pos += 1
            return v
        if t in (")", "OR", "AND", "WITH"):
            raise ValueError(f"unexpected {t}")
        v = t.rstrip("+") in SAFE and not any(t.startswith(n) or ("-" + n) in t for n in NEVER)
        if pos < len(toks) and toks[pos] == "WITH":
            pos += 2  # the exception only adds rights
        return v

    def conj():
        nonlocal pos
        v = atom()
        while pos < len(toks) and toks[pos] == "AND":
            pos += 1
            v = atom() and v
        return v

    def alt():
        nonlocal pos
        v = conj()
        while pos < len(toks) and toks[pos] == "OR":
            pos += 1
            v = conj() or v
        return v

    try:
        v = alt()
        return v and pos == len(toks)
    except ValueError:
        return False


TEXT_NAME = re.compile(r"^(LICEN[CS]E|COPYING|NOTICE|COPYRIGHT|UNLICENSE)([-._].*)?$", re.I)


def only_names(text):
    """A "licence file" that only names licences ("MIT OR Apache-2.0", typenum's LICENSE): not a text to show.
    Found by the screen's test (2026-12-08): it showed a 17-letter "licence text"."""
    t = text.strip()
    return len(t) < 100 and bool(t) and all(w in ("OR", "AND", "WITH", "(", ")") or w.rstrip("+") in SAFE or re.fullmatch(r"[A-Z][A-Za-z0-9]*([.\-][A-Za-z0-9.\-]*)+\+?", w) for w in _tokens(t))


def texts_in(folder):
    """The licence files a package ships (LICENSE, LICENSE-MIT, COPYING, NOTICE…), top level only."""
    out = []
    try:
        for p in sorted(Path(folder).iterdir()):
            if p.is_file() and TEXT_NAME.match(p.name) and p.stat().st_size < 400_000:
                out.append((p.name, p.read_text("utf-8", "replace")))
    except OSError:
        pass
    return out


def rust():
    m = json.loads(subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", "x86_64-pc-windows-msvc",
         "--manifest-path", str(DESK / "src-tauri" / "Cargo.toml")], capture_output=True, text=True, check=True).stdout)
    pkgs = {p["id"]: p for p in m["packages"]}
    nodes = {n["id"]: n for n in m["resolve"]["nodes"]}
    root = m["resolve"]["root"]
    seen, todo = set(), [root]
    while todo:
        i = todo.pop()
        if i in seen:
            continue
        seen.add(i)
        for d in nodes[i]["deps"]:
            # shipped code: normal dependencies only (build scripts and tests don't go into the app)
            if any(k["kind"] is None for k in d["dep_kinds"]):
                todo.append(d["pkg"])
    out = []
    for i in seen:
        p = pkgs[i]
        if p["source"] is None:
            continue  # our own crates
        lic = p.get("license") or ("file:" + (p.get("license_file") or ""))
        out.append({"kind": "rust", "name": p["name"], "version": p["version"], "licence": lic,
                    "url": p.get("repository") or f"https://crates.io/crates/{p['name']}",
                    "texts": texts_in(Path(p["manifest_path"]).parent)})
    return out


def npm():
    r = subprocess.run(["npm", "ls", "--omit=dev", "--all", "--json"], cwd=DESK, capture_output=True, text=True, shell=os.name == "nt")
    tree = json.loads(r.stdout)
    seen = {}

    def walk(n):
        for name, v in (n.get("dependencies") or {}).items():
            key = (name, v.get("version"))
            if key not in seen:
                seen[key] = True
                walk(v)
    walk(tree)
    out = []
    for name, ver in sorted(seen):
        folder = DESK / "node_modules" / name
        meta = json.loads((folder / "package.json").read_text("utf-8")) if (folder / "package.json").is_file() else {}
        lic = meta.get("license") or ""
        if isinstance(lic, dict):
            lic = lic.get("type", "")
        repo = meta.get("repository")
        url = repo.get("url") if isinstance(repo, dict) else repo
        out.append({"kind": "screen", "name": name, "version": ver, "licence": lic,
                    "url": (url or f"https://www.npmjs.com/package/{name}").removeprefix("git+"), "texts": texts_in(folder)})
    return out


def wheel_bytes(w):
    WHEEL_CACHE.mkdir(parents=True, exist_ok=True)
    f = WHEEL_CACHE / w["file"]
    if not f.is_file():
        with urllib.request.urlopen(w["url"], timeout=120) as r:  # the pinned file; checked below
            f.write_bytes(r.read())
    b = f.read_bytes()
    if hashlib.sha256(b).hexdigest() != w["sha256"]:
        f.unlink()
        raise SystemExit(f"{w['file']}: SHA-256 differs from the lock file")
    return b


def wheel_licence(meta):
    """A wheel's licence: License-Expression (new), else a "License ::" classifier or License: (old)."""
    for line in meta.splitlines():
        if line.startswith("License-Expression:"):
            return line.split(":", 1)[1].strip()
    found = [l.split("::")[-1].strip() for l in meta.splitlines() if l.startswith("Classifier: License ::")]
    names = {"MIT License": "MIT", "BSD License": "BSD-3-Clause", "Apache Software License": "Apache-2.0",
             "Python Software Foundation License": "PSF-2.0", "Historical Permission Notice and Disclaimer (HPND)": "HPND",
             "MIT No Attribution License (MIT-0)": "MIT-0"}
    if found:
        return " OR ".join(dict.fromkeys(names.get(f, f) for f in found))
    for line in meta.splitlines():
        if line.startswith("License:"):
            return line.split(":", 1)[1].strip()
    return ""


def python_texts(py):
    """Python's own licence (tools/LICENSE.txt in the pinned package, checked by its SHA-512)."""
    WHEEL_CACHE.mkdir(parents=True, exist_ok=True)
    f = WHEEL_CACHE / py["url"].rsplit("/", 1)[-1]
    if not f.is_file():
        with urllib.request.urlopen(py["url"], timeout=300) as r:
            f.write_bytes(r.read())
    b = f.read_bytes()
    import base64
    if base64.b64encode(hashlib.sha512(b).digest()).decode() != py["sha512_base64"]:
        f.unlink()
        raise SystemExit("python package: SHA-512 differs from the lock file")
    z = zipfile.ZipFile(io.BytesIO(b))
    return [("LICENSE.txt", z.read("tools/LICENSE.txt").decode("utf-8", "replace"))]


def python():
    lock = json.loads(LOCK.read_text("utf-8"))
    py = lock["python"]
    out = [{"kind": "python", "name": "Python", "version": py["version"], "licence": py["licence"].split(" ")[0],
            "url": "https://www.python.org/", "texts": python_texts(py)}]
    for w in lock["wheels"]:
        z = zipfile.ZipFile(io.BytesIO(wheel_bytes(w)))
        info = next(n.split("/")[0] for n in z.namelist() if n.endswith(".dist-info/METADATA"))
        meta = z.read(f"{info}/METADATA").decode("utf-8", "replace")
        name = next(l.split(":", 1)[1].strip() for l in meta.splitlines() if l.startswith("Name:"))
        ver = next(l.split(":", 1)[1].strip() for l in meta.splitlines() if l.startswith("Version:"))
        # top-level LICENSE/COPYING files, and everything under dist-info/licenses/ (PEP 639: pypdfium2 keeps
        # PDFium's 17 licence files there)
        texts = [(n[len(info) + 1:].removeprefix("licenses/"), z.read(n).decode("utf-8", "replace")) for n in sorted(z.namelist())
                 if n.startswith(info + "/") and z.getinfo(n).file_size < 400_000
                 and (TEXT_NAME.match(n.split("/")[-1]) or n.startswith(info + "/licenses/"))]
        lic = w.get("licence") or wheel_licence(meta)
        url = next((l.split(",", 1)[1].strip() for l in meta.splitlines() if l.startswith("Project-URL:") and "ource" in l), "")
        out.append({"kind": "python", "name": name, "version": ver, "licence": lic, "url": url or f"https://pypi.org/project/{name}/", "texts": texts})
    return out


def skills():
    """The Claude skill collections shipped in app/sidecar/skills-library (scripts/vendor_skills.py): each pinned to
    a commit, with its LICENSE (and, for collections licensed per skill, each skill's own licence file)."""
    lib = ROOT / "app" / "sidecar" / "skills-library"
    idx = lib / "library.json"
    if not idx.is_file():
        return []
    out = []
    for c in json.loads(idx.read_text("utf-8")):
        spdx = {"MIT License": "MIT", "Apache License": "Apache-2.0", "Permission is hereby granted": "MIT"}.get(c["licence"], "Apache-2.0")
        texts = texts_in(lib / c["collection"])
        for sk in c["skills"]:
            for t in texts_in(lib / c["collection"] / sk["name"]):
                if t not in texts:
                    texts.append(t)
        out.append({"kind": "skills", "name": c["repo"], "version": c["commit"][:12], "licence": spdx, "url": f"https://github.com/{c['repo']}", "texts": texts})
    return out


def extra():
    return [dict(e, texts=[(t["name"], t["text"]) for t in e.get("texts", [])]) for e in json.loads(EXTRA.read_text("utf-8"))]


def build():
    parts = rust() + npm() + python() + skills() + extra()
    parts.sort(key=lambda p: (p["kind"], p["name"].lower(), p["version"]))
    # the same licence text is stored once (most crates share the MIT and Apache texts)
    store, out = {}, []
    for p in parts:
        p["texts"] = [(n, t) for n, t in p["texts"] if not only_names(t)]
        if not p["texts"]:
            # no licence file in the package: the standard text of each licence it names
            p["standard"] = True
            for lic in dict.fromkeys(re.findall(r"[A-Za-z0-9.\-]+", p["licence"].replace("/", " "))):
                f = STANDARD / f"{lic}.txt"
                if f.is_file():
                    p["texts"].append((f"{lic} (standard text)", f.read_text("utf-8")))
        ids = []
        for name, text in p["texts"]:
            h = hashlib.sha256(text.strip().encode()).hexdigest()[:16]
            store.setdefault(h, {"name": name, "text": text})
            ids.append(h)
        out.append({k: p[k] for k in ("kind", "name", "version", "licence", "url")} | {"texts": ids, "safe": safe(p["licence"])}
                   | ({"standard": True} if p.get("standard") else {}))
    return {"note": "Made by scripts/licences.py; do not edit by hand.", "parts": out, "texts": store}


def problems(doc):
    bad = [f"{p['kind']} {p['name']} {p['version']}: {p['licence'] or 'no licence given'}" for p in doc["parts"] if not p["safe"]]
    return bad + [f"{p['kind']} {p['name']} {p['version']}: no licence text" for p in doc["parts"] if not p["texts"]]


def main():
    doc = build()
    bad = problems(doc)
    if "--check" in sys.argv:
        saved = json.loads(OUT.read_text("utf-8")) if OUT.is_file() else {"parts": []}
        key = lambda d: sorted((p["kind"], p["name"], p["version"], p["licence"]) for p in d["parts"])
        if key(saved) != key(doc):
            old, new = set(key(saved)), set(key(doc))
            print("licences.json is out of date: run python3 scripts/licences.py", sorted(new - old)[:5], sorted(old - new)[:5])
            return 1
    else:
        OUT.parent.mkdir(parents=True, exist_ok=True)
        OUT.write_text(json.dumps(doc, ensure_ascii=False, separators=(",", ":")), "utf-8")
    kinds = {}
    for p in doc["parts"]:
        kinds[p["kind"]] = kinds.get(p["kind"], 0) + 1
    print(f"licences: {len(doc['parts'])} parts {kinds}, {len(doc['texts'])} different texts, {len(bad)} not safe")
    for b in bad:
        print("  NOT SAFE:", b)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
