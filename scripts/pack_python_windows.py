#!/usr/bin/env python3
"""Pack the Python the Windows installer ships (Ali, 2026-12-07: "everything inside the app").

Builds, from app/sidecar/python-windows.lock.json only (every file pinned and checked):
  <out>/python/   Python 3.13 for Windows (the Python Software Foundation's NuGet package, tools/ folder)
                  + every library the helpers need, unpacked into Lib/site-packages (pip left out)
  <out>/sidecar/  the helpers: maths/, files/ (with fonts, art), codebox/, library/, support/, calc/, automation/, pdf/,
                transcribe/, learn/  (tests left out)
The app finds <app>/python/python.exe by itself (code_tool::python_for).

Files come from --cache, then app/sidecar/vendor/python (kept copies), then the internet; a file whose
fingerprint differs from the lock is refused, never used. Nothing outside <out> is changed.

  python3 scripts/pack_python_windows.py --out app/desktop/src-tauri [--cache DIR] [--offline]
"""
import argparse
import base64
import hashlib
import json
import os
import pathlib
import shutil
import sys
import urllib.request
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
SIDECAR = ROOT / "app" / "sidecar"
LOCK = SIDECAR / "python-windows.lock.json"
# every helper folder the app looks for next to itself (tested against the Rust source: test_every_helper_the_app_uses)
HELPERS = ("maths", "files", "codebox", "library", "support", "calc", "automation", "pdf", "transcribe", "learn", "food", "organizer", "skills-library", "attune_test")


class PackError(Exception):
    pass


def digest(path, kind):
    h = hashlib.sha512() if kind == "sha512" else hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return base64.b64encode(h.digest()).decode() if kind == "sha512" else h.hexdigest()


def fetch(name, url, check, cache, offline):
    """The file, from the cache, the kept copies or the internet; only if its fingerprint matches."""
    for d in [cache, SIDECAR / "vendor" / "python"]:
        if d and (d / name).is_file() and check(d / name):
            return d / name
    if offline:
        raise PackError(f"{name}: not in the cache or the kept copies (offline)")
    cache.mkdir(parents=True, exist_ok=True)
    part = cache / (name + ".part")
    with urllib.request.urlopen(url, timeout=120) as r, open(part, "wb") as f:
        shutil.copyfileobj(r, f)
    if not check(part):
        part.unlink()
        raise PackError(f"{name}: downloaded file does not match the lock (refused)")
    part.replace(cache / name)
    return cache / name


def safe_target(base, member):
    """Where a zip member goes; refuses absolute paths and '..' (a planted archive can't write outside)."""
    p = pathlib.PurePosixPath(member)
    if p.is_absolute() or ".." in p.parts or (p.parts and ":" in p.parts[0]):
        raise PackError(f"unsafe path in archive: {member}")
    return base.joinpath(*p.parts)


def unpack_python(nupkg, dest):
    n = 0
    with zipfile.ZipFile(nupkg) as z:
        for m in z.infolist():
            if not m.filename.startswith("tools/") or m.is_dir():
                continue
            rel = m.filename[len("tools/"):]
            # pip is left out: the app installs nothing at run time
            if rel.startswith("Lib/site-packages/pip") or rel.startswith("Scripts/pip"):
                continue
            t = safe_target(dest, rel)
            t.parent.mkdir(parents=True, exist_ok=True)
            with z.open(m) as src, open(t, "wb") as out:
                shutil.copyfileobj(src, out)
            n += 1
    return n


def unpack_wheel(whl, site):
    """A wheel is a zip laid out like site-packages; `.data/purelib|platlib` go there too, the rest of `.data` is left out."""
    tops = set()
    with zipfile.ZipFile(whl) as z:
        for m in z.infolist():
            if m.is_dir():
                continue
            parts = pathlib.PurePosixPath(m.filename).parts
            if parts and parts[0].endswith(".data"):
                if len(parts) < 3 or parts[1] not in ("purelib", "platlib", "data", "scripts", "headers"):
                    raise PackError(f"{whl.name}: {m.filename} is not a known wheel part")
                if parts[1] not in ("purelib", "platlib"):
                    continue  # manual pages, command launchers, C headers: the app never uses them
                parts = parts[2:]
            t = safe_target(site, "/".join(parts))
            t.parent.mkdir(parents=True, exist_ok=True)
            with z.open(m) as src, open(t, "wb") as out:
                shutil.copyfileobj(src, out)
            tops.add(parts[0])
    return tops


def copy_helpers(dest):
    n = 0
    for h in HELPERS:
        for src in sorted((SIDECAR / h).rglob("*")):
            rel = src.relative_to(SIDECAR)
            # .cjs is a skill's own script in the skill library (our helpers' .cjs are dev tools); no test files anywhere
            dev_js = src.suffix == ".cjs" and h != "skills-library"
            if src.is_dir() or "__pycache__" in rel.parts or src.name.startswith("test_") or src.suffix == ".pyc" or dev_js:
                continue
            t = dest / rel
            t.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src, t)
            n += 1
    return n


def pack(out, cache, offline, lock_path=LOCK):
    lock = json.loads(pathlib.Path(lock_path).read_text())
    py, sc = out / "python", out / "sidecar"
    for d in (py, sc):
        if d.exists():
            shutil.rmtree(d)  # only the folders this script makes, inside --out
    p = lock["python"]
    nupkg = fetch(f"python.{p['version']}.nupkg", p["url"], lambda f: digest(f, "sha512") == p["sha512_base64"], cache, offline)
    files = unpack_python(nupkg, py)
    site = py / "Lib" / "site-packages"
    tops = {}
    for w in lock["wheels"]:
        whl = fetch(w["file"], w["url"], lambda f, w=w: digest(f, "sha256") == w["sha256"], cache, offline)
        tops[w["file"]] = sorted(unpack_wheel(whl, site))
    helpers = copy_helpers(sc)
    report = {"python": p["version"], "python_files": files, "wheels": tops, "helper_files": helpers}
    (py / "SUPERAPP_PACKED.json").write_text(json.dumps(report, indent=1) + "\n")
    check(out, lock)
    return report


def check(out, lock):
    """The packed folder is complete: Python itself, every library's files, the helpers, no pip."""
    py = out / "python"
    for f in ("python.exe", "python313.dll", "vcruntime140.dll", "LICENSE.txt", "Lib/os.py", "DLLs/_ctypes.pyd", "DLLs/_sqlite3.pyd"):
        if not (py / f).is_file():
            raise PackError(f"missing in python/: {f}")
    site = py / "Lib" / "site-packages"
    if any(x.name.lower().startswith("pip") for x in site.iterdir()):
        raise PackError("pip is in the packed Python")
    for w in lock["wheels"]:
        dist = w["file"].split("-")[0] + "-" + w["file"].split("-")[1] + ".dist-info"
        if not (site / dist).is_dir():
            raise PackError(f"{w['file']}: not unpacked ({dist} missing)")
        if not (site / dist / "RECORD").is_file():
            raise PackError(f"{w['file']}: no RECORD")
        for line in (site / dist / "RECORD").read_text(encoding="utf-8").splitlines():
            rel = line.rsplit(",", 2)[0]
            if rel.startswith(("..", "/")) or ".data/" in rel:
                continue
            if not (site / rel).is_file():
                raise PackError(f"{w['file']}: {rel} missing")
    for f in ("maths/solver.py", "files/maker.py", "files/own_files.py", "files/pages.py", "codebox/runner.py", "library/library.py", "support/board.py", "support/rules.py", "calc/calc.py", "automation/egypt_holidays_2026_2032.json", "automation/automation_app.py", "automation/automation.py", "pdf/pdf_app.py", "transcribe/chat_export.py", "transcribe/speakers.py", "learn/learn_app.py", "learn/cards.py", "learn/starter_tr.json", "food/food_app.py", "food/foods.json", "attune_test/attune_test_app.py", "attune_test/probe.py"):
        if not (out / "sidecar" / f).is_file():
            raise PackError(f"missing helper: {f}")
    if list((out / "sidecar").rglob("test_*.py")):
        raise PackError("a test file was packed")


def main(argv=None):
    a = argparse.ArgumentParser()
    a.add_argument("--out", required=True, type=pathlib.Path)
    a.add_argument("--cache", type=pathlib.Path, default=ROOT / "third_party" / "python-cache")
    a.add_argument("--offline", action="store_true")
    args = a.parse_args(argv)
    try:
        r = pack(args.out.resolve(), args.cache.resolve(), args.offline)
    except PackError as e:
        print(f"pack failed: {e}", file=sys.stderr)
        return 1
    print(f"packed Python {r['python']}: {r['python_files']} files, {len(r['wheels'])} libraries, {r['helper_files']} helper files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
