"""Folder organizer (organizer.py): random real folders, plan → apply → undo, against a separate model.

Each folder: 1-14 files (Arabic, spaces, emoji, the same name in another case, 200-letter names, read-only files,
no extension, double extensions), sometimes a link, an existing "PDFs" folder already holding a file of the same
name, a FILE named like a target folder ("Images"). Between plan and apply, Ali may: change a file, delete one,
keep one open in another program (its move is refused, as Windows does), or save a new file under a planned name.
Before undo he may save a new file under an old name. Rules: by type, by date, or his own rules.
Checked every time:
- nothing deleted, nothing overwritten: the contents of all files (SHA-256) are the same set before and after apply;
- each file ends exactly where the model says (or is skipped with the right reason);
- undo puts every file back (same SHA-256), keeps anything that now has an old name, removes only empty folders
  it made: the tree is exactly as before (except Ali's own new files).
  python3 -I test_organizer.py <seed> <n>      (pytest: 2,500 folders + broken versions caught)
"""
from __future__ import annotations

import hashlib
import json
import os
import random
import shutil
import stat
import sys
import tempfile
import unittest
from datetime import datetime

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import organizer as O  # noqa: E402

KIND = {".pdf": "PDFs", ".PDF": "PDFs", ".docx": "Documents", ".txt": "Documents", ".xlsx": "Spreadsheets",
        ".csv": "Spreadsheets", ".jpg": "Images", ".JPG": "Images", ".png": "Images", ".mp4": "Videos",
        ".opus": "Audio", ".zip": "Archives", ".exe": "Installers", "": "Other", ".tar.gz": "Archives", ".bin": "Other"}
STEMS = ["عرض سعر ونش 350 طن", "Quote Q-2026-0147", "quote q-2026-0147", "site photo 1", "IMG_2041", "صورة الموقع ٣",
         "invoice  INV-0311", "مانيوال AC100", "notes 🏗️", "WhatsApp Audio 2026-12-09", "x" * 200, "Images", "setup"]
EXTS = list(KIND)


def snapshot(root: str) -> dict:
    out = {}
    for d, dirs, files in os.walk(root):
        for f in files:
            p = os.path.join(d, f)
            if f.endswith(".undo.json") or os.path.islink(p):
                continue
            with open(p, "rb") as fh:
                out[os.path.relpath(p, root)] = hashlib.sha256(fh.read()).hexdigest()
        for x in dirs:
            out.setdefault("dir:" + os.path.relpath(os.path.join(d, x), root), "")
    return out


def model_plan(folder: str, files: list[str], rule: dict, existing: dict, mtimes: dict) -> dict:
    """Where each file goes (by the rules written again here)."""
    taken: dict = {}
    names_here = {n.casefold() for n in os.listdir(folder)}
    out = {}
    for name in sorted(files, key=lambda n: (n.casefold(), n)):
        if rule["by"] == "type":
            ext = ".tar.gz" if name.endswith(".tar.gz") else os.path.splitext(name)[1]
            sub = KIND.get(ext, "Other") if ext != ".tar.gz" else "Archives"
            if ext == ".tar.gz":
                sub = "Archives"
            elif ext == ".gz":
                sub = "Archives"
        elif rule["by"] == "date":
            d = datetime.fromtimestamp(mtimes[name])
            sub = f"{d.year:04d}{os.sep}{d.month:02d}"
        else:
            low = " ".join(name.casefold().split())
            sub = next((r["to"] for r in rule["rules"] if any(w.casefold() in low for w in r["name_has"])), rule.get("else"))
            if sub is None:
                continue
        top = sub.split(os.sep)[0]
        if top.casefold() in names_here and not os.path.isdir(os.path.join(folder, top)):
            n = 2
            while f"{top} ({n})".casefold() in names_here:
                n += 1
            sub = os.sep.join([f"{top} ({n})"] + sub.split(os.sep)[1:])
        t = taken.setdefault(sub, {x.casefold() for x in existing.get(sub, [])})
        stem, ext = os.path.splitext(name)
        cand, n = name, 1
        while cand.casefold() in t:
            n += 1
            cand = f"{stem} ({n}){ext}"
        t.add(cand.casefold())
        out[name] = os.path.join(folder, sub, cand)
    return out


SHAPES: set = set()


def one(r: random.Random, base: str, i: int, mod=O) -> list[str]:
    bad = []
    folder = os.path.join(base, f"Downloads {i}")
    os.makedirs(folder)
    files, mtimes, existing = [], {}, {}
    used = set()
    for _ in range(r.randint(1, 14)):
        name = r.choice(STEMS) + r.choice(EXTS)
        if name.casefold() in {u.casefold() for u in used} and r.random() < 0.7 or name in used:
            continue
        if os.name == "nt" and name.casefold() in {u.casefold() for u in used}:
            continue
        used.add(name)
        p = os.path.join(folder, name)
        with open(p, "wb") as f:
            f.write(os.urandom(r.randint(0, 3000)) + name.encode())
        t = datetime(r.choice([2025, 2026]), r.randint(1, 12), r.randint(1, 28), 12).timestamp()
        os.utime(p, (t, t))
        mtimes[name] = t
        if r.random() < 0.1:
            os.chmod(p, stat.S_IREAD)
        files.append(name)
    if r.random() < 0.2 and files:
        sub = os.path.join(folder, "PDFs")
        os.makedirs(sub, exist_ok=True)
        clash = next((f for f in files if f.lower().endswith(".pdf")), "Quote Q-2026-0147.pdf")
        with open(os.path.join(sub, clash.upper() if r.random() < 0.5 else clash), "wb") as f:
            f.write(b"older copy")
        existing["PDFs"] = os.listdir(sub)
    if r.random() < 0.1:
        try:  # Windows: making a link needs admin rights or Developer Mode (WinError 1314); then this part is skipped
            os.symlink(os.path.join(folder, files[0]) if files else "/nonexistent", os.path.join(folder, "shortcut.pdf"))
        except OSError:
            pass
    rule = r.choice([{"by": "type"}, {"by": "date"},
                     {"by": "rules", "rules": [{"name_has": ["quote", "عرض سعر"], "to": "Quotes"},
                                               {"name_has": ["ونش", "AC100", "site"], "to": "Cranes"}], "else": r.choice([None, "Other"])}])
    real = [f for f in files]
    want = model_plan(folder, real, rule, existing, mtimes)
    p = mod.plan(folder, rule)
    got = {os.path.basename(m["from"]): m["to"] for m in p["moves"]}
    if got != want:
        return [f"#{i} plan differs: {sorted(set(got.items()) ^ set(want.items()))[:3]}"]
    # Ali between plan and apply
    events = {}
    moves = list(want)
    if moves and r.random() < 0.15:
        n = r.choice(moves)
        os.chmod(os.path.join(folder, n), stat.S_IREAD | stat.S_IWRITE)
        with open(os.path.join(folder, n), "ab") as f:
            f.write(b"edited")
        events[n] = "changed since the plan"
    if moves and r.random() < 0.1:
        n = r.choice(moves)
        if n not in events:
            os.remove(os.path.join(folder, n))
            events[n] = "gone"
    opened = None
    if moves and r.random() < 0.15:
        opened = r.choice(moves)
        if opened in events:
            opened = None
    late = None
    if moves and r.random() < 0.1:
        late = r.choice(moves)
        if late in events or late == opened:
            late = None
        else:
            os.makedirs(os.path.dirname(want[late]), exist_ok=True)
            with open(want[late], "wb") as f:
                f.write(b"saved by Ali just now")
    before = snapshot(folder)
    SHAPES.add((rule["by"], rule.get("else") is None, bool(existing), os.path.lexists(os.path.join(folder, "shortcut.pdf")),
                tuple(sorted(set(events.values()))), opened is not None, late is not None, len(files) > 7))
    real_move = mod._move

    def move(src, dst):
        if opened and os.path.basename(src) == opened and os.path.dirname(src) == folder:
            raise PermissionError("in use")
        return real_move(src, dst)
    mod._move = move
    try:
        log_path = os.path.join(base, f"{i}.undo.json")
        log = mod.apply(p, log_path)
    finally:
        mod._move = real_move
    after = snapshot(folder)
    files_before = sorted(v for k, v in before.items() if not k.startswith("dir:"))
    files_after = sorted(v for k, v in after.items() if not k.startswith("dir:"))
    if files_before != files_after:
        return [f"#{i} contents lost or overwritten ({len(files_before)} → {len(files_after)})"]
    for m in log["moves"]:
        n = os.path.basename(m["from"])
        why = events.get(n) or ("open in another program or not allowed" if n == opened else None)
        if why:
            if m["state"] != "skipped" or m.get("why") != why:
                bad.append(f"#{i} {n}: {m['state']} {m.get('why')} want skipped {why}")
        elif m["state"] != "done":
            bad.append(f"#{i} {n}: {m['state']} {m.get('why')}")
        elif n == late:
            if m["to"] == want[n] or os.path.dirname(m["to"]) != os.path.dirname(want[n]):
                bad.append(f"#{i} late name not avoided: {m['to']}")
        elif m["to"] != want[n]:
            bad.append(f"#{i} {n} went to {m['to']} want {want[n]}")
    # before undo, Ali saves a new file under an old name
    newfile = None
    done = [m for m in log["moves"] if m["state"] == "done"]
    if done and r.random() < 0.1:
        newfile = done[0]["from"]
        with open(newfile, "wb") as f:
            f.write(b"new file with the old name")
    res = mod.undo(log_path)
    final = snapshot(folder)
    expect = dict(before)
    if newfile:
        rel_old = os.path.relpath(newfile, folder)
        expect[rel_old] = hashlib.sha256(b"new file with the old name").hexdigest()
        expect[os.path.relpath(done[0]["to"], folder)] = before[rel_old]
        for d in range(1, 3):
            parent = os.path.dirname(os.path.relpath(done[0]["to"], folder))
            if parent:
                expect["dir:" + parent] = ""
                if os.sep in parent:
                    expect["dir:" + parent.split(os.sep)[0]] = ""
        if not any(k["file"] == done[0]["to"] for k in res["kept"]):
            bad.append(f"#{i} the new file with an old name was not reported")
    if final != expect:
        bad.append(f"#{i} undo: {sorted(set(final) ^ set(expect))[:4]}")
    return bad


def run(seed: int, n: int, mod=O) -> tuple[list, int]:
    r = random.Random(seed)
    base = tempfile.mkdtemp(prefix="sa_org_")
    bad = []
    try:
        for i in range(n):
            bad += one(r, base, i, mod)
            if i % 200 == 199:
                for x in os.listdir(base):
                    p = os.path.join(base, x)
                    for d, _, fs in os.walk(p):
                        for f in fs:
                            try:
                                os.chmod(os.path.join(d, f), stat.S_IREAD | stat.S_IWRITE)
                            except OSError:
                                pass
                    shutil.rmtree(p, ignore_errors=True) if os.path.isdir(p) else os.remove(p)
    finally:
        shutil.rmtree(base, ignore_errors=True)
    return bad, n


class OrganizerTest(unittest.TestCase):
    def test_folders(self):
        bad, _ = run(20261209, int(os.environ.get("ORG_N", 2500)))
        self.assertEqual(bad[:5], [])

    def test_broken_versions_are_caught(self):
        import importlib
        def overwrites(m):
            m._free = lambda name, taken: name
            m._move = lambda s, d: os.replace(s, d)
        def undo_overwrites(m):
            orig = m.undo
            def u(log_path):
                with open(log_path, encoding="utf-8") as f:
                    log = json.load(f)
                for x in reversed(log["moves"]):
                    if x.get("state") == "done":
                        os.replace(x["to"], x["from"])
                return orig(log_path)
            m.undo = u
        def drops_duplicates(m):
            real = m._move
            def mv(s, d):
                real(s, d)
                if os.path.getsize(d) < 200:
                    os.remove(d)
            m._move = mv
        for name, change in [("overwrites", overwrites), ("undo overwrites", undo_overwrites), ("deletes small files", drops_duplicates)]:
            m = importlib.reload(importlib.import_module("organizer"))
            change(m)
            bad, _ = run(31, 400, m)
            self.assertTrue(bad, f"broken version '{name}' was not caught")
        importlib.reload(O)


if __name__ == "__main__":
    if len(sys.argv) == 3:
        bad, n = run(int(sys.argv[1]), int(sys.argv[2]))
        print(f"organizer: {n} folders, seed {sys.argv[1]}: {len(bad)} wrong, {len(SHAPES)} shapes")
        print("\n".join(bad[:10]))
    else:
        unittest.main()
