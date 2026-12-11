"""The organizer's new parts (Ali's OR1-OR4 + LC8): AI groups → folders, undo one file, exact copies, the Recycle Bin.
A generator of 10,000 folders (ORG_FULL=1; + a held-out seed; 2,500 every run): random files (same names in other
case, same content under other names, names that look like folders), the AI's groups (unsafe names: "../x", "a/b",
"CON", empty, a file in two groups, files that aren't there), Ali's choice of copies to delete (and a copy changed
after the list). A separate model says what must happen; checked on the real disk, then Undo must bring every byte
back. A stand-in Recycle Bin writes real Windows "$I" files (version 2), so restore is tested end to end."""
import hashlib
import os
import random
import shutil
import struct
import tempfile
import unittest

import organizer as O

FULL = os.environ.get("ORG_FULL") == "1"


def fake_bin(root):
    """Like Windows: $R<id> is the file, $I<id> holds its original path (version 2 layout)."""
    os.makedirs(root, exist_ok=True)

    def put(path):
        k = "%06X" % random.getrandbits(24)
        while os.path.exists(os.path.join(root, "$R" + k)):
            k = "%06X" % random.getrandbits(24)
        p = os.path.abspath(path)
        raw = struct.pack("<qqq", 2, os.path.getsize(p), 0) + struct.pack("<i", len(p) + 1) + (p + "\0").encode("utf-16-le")
        with open(os.path.join(root, "$I" + k), "wb") as f:
            f.write(raw)
        shutil.move(p, os.path.join(root, "$R" + k))
    return put


def digest(folder):
    out = {}
    for r, _, fs in os.walk(folder):
        for n in fs:
            p = os.path.join(r, n)
            with open(p, "rb") as f:
                out[os.path.relpath(p, folder)] = hashlib.sha256(f.read()).hexdigest()
    return out


def run_case(seed, broken=0):
    rnd = random.Random(seed)
    hard = seed % 2 == 0
    d = tempfile.mkdtemp(prefix="org_")
    try:
        top = os.path.join(d, "Downloads")
        os.mkdir(top)
        contents = [os.urandom(rnd.randint(1, 300)) for _ in range(rnd.randint(1, 6))]
        names = []
        for i in range(rnd.randint(2, 14)):
            stem = rnd.choice(["IMG_%d" % rnd.randint(1000, 9999), "Invoice %d" % i, "Sokhna site %d" % i, "lesson-%d" % i, "Terex AC100 manual"])
            name = stem + rnd.choice([".jpg", ".pdf", ".xlsx", ".mp3", ".PDF", ""])
            if name.casefold() in {n.casefold() for n in names}:
                continue
            names.append(name)
            with open(os.path.join(top, name), "wb") as f:
                f.write(rnd.choice(contents))
            os.utime(os.path.join(top, name), ns=(10**18 + i * 10**9, 10**18 + i * 10**9))
        before = digest(top)
        # the AI's groups (Ali may have renamed some)
        gnames = ["Sokhna", "Invoices", "Lessons", "../escape", "a/b", "CON", "", "  Site  · 2  ", "x" * 90]
        groups = {}
        for n in names + (["not_here.pdf"] if hard else []):
            if rnd.random() < 0.7:
                groups[n] = rnd.choice(gnames if hard else gnames[:3])
        p = O.plan(top, {"by": "groups", "groups": groups})
        # the model: a file moves only if its group cleans to a safe name; it lands in top/<clean>/, nothing leaves top
        want = {n: O.clean_group(g) for n, g in groups.items() if n in names and O.clean_group(g)}
        got = {os.path.basename(m["from"]): os.path.relpath(os.path.dirname(m["to"]), top) for m in p["moves"]}
        if broken == 1:
            want = {n: g for n, g in groups.items() if n in names and g}
        if got != want:
            return f"seed {seed}: plan {got} != model {want}"
        for m in p["moves"]:
            if not os.path.abspath(m["to"]).startswith(top + os.sep) or ".." in os.path.relpath(m["to"], top).split(os.sep):
                return f"seed {seed}: a file would leave the folder"
        log = os.path.join(d, "log.json")
        res = O.apply(p, log)
        if any(m["state"] != "done" for m in res["moves"]):
            return f"seed {seed}: a move was skipped"
        if sorted(digest(top).values()) != sorted(before.values()):
            return f"seed {seed}: content changed while moving"
        # undo one, then the rest
        if res["moves"] and rnd.random() < 0.6:
            one = rnd.choice(res["moves"])
            if O.undo_one(log, one["to"]).get("back") != 1 or not os.path.exists(one["from"]):
                return f"seed {seed}: undo one"
        O.undo(log)
        if digest(top) != before:
            return f"seed {seed}: undo did not bring everything back"
        # exact copies: the model groups by content
        by = {}
        for rel, h in before.items():
            by.setdefault(h, []).append(rel)
        want_dup = sorted(sorted(v) for v in by.values() if len(v) > 1)
        dup = O.duplicates(top)
        got_dup = sorted(sorted([os.path.relpath(g["keep"], top)] + [os.path.relpath(c["path"], top) for c in g["copies"]]) for g in dup["groups"])
        if got_dup != want_dup:
            return f"seed {seed}: copies {got_dup} != {want_dup}"
        if dup["total_bytes"] != sum(c["size"] for g in dup["groups"] for c in g["copies"]):
            return f"seed {seed}: sizes don't add up"
        if not dup["groups"]:
            return ""
        chosen = [c["path"] for g in dup["groups"] for c in g["copies"] if rnd.random() < 0.8]
        changed = None
        if hard and chosen and rnd.random() < 0.3:
            changed = rnd.choice(chosen)
            with open(changed, "ab") as f:
                f.write(b"!")
        if hard and rnd.random() < 0.2:
            chosen.append(dup["groups"][0]["keep"])  # the file that stays is never a "copy"
        bin_root = os.path.join(d, "$Recycle.Bin", "S-1-5-21")
        tl = os.path.join(d, "trash.json")
        tr = O.trash(dup, chosen, tl, fake_bin(bin_root))
        keeps = {g["keep"] for g in dup["groups"]}
        should = [c for c in chosen if c not in keeps and c != changed]
        if broken == 2:
            should = chosen
        if sorted(t["path"] for t in tr["trashed"]) != sorted(should):
            return f"seed {seed}: trashed {[t['path'] for t in tr['trashed']]} != {should}"
        if any(not os.path.exists(k) for k in keeps):
            return f"seed {seed}: a file that stays was touched"
        r = O.restore(tl, [bin_root])
        if r["back"] != len(should) or any(not os.path.exists(t) for t in should):
            return f"seed {seed}: restore {r}"
        after = digest(top)
        if changed:
            before[os.path.relpath(changed, top)] = after[os.path.relpath(changed, top)]
        if after != before:
            return f"seed {seed}: restore did not bring the same bytes back"
        return ""
    finally:
        shutil.rmtree(d, ignore_errors=True)


class More(unittest.TestCase):
    def test_clean_group(self):
        self.assertEqual(O.clean_group("../escape"), "escape")
        self.assertEqual(O.clean_group("a/b"), "ab")
        self.assertEqual(O.clean_group("CON"), "CON_")
        self.assertEqual(O.clean_group("  Site  · 2  "), "Site · 2")
        self.assertIsNone(O.clean_group("..."))
        self.assertIsNone(O.clean_group(None))

    def test_read_i_both_versions(self):
        p = r"C:\Users\Ali\Downloads\Invoice 3 (2).pdf"
        v2 = struct.pack("<qqq", 2, 100, 0) + struct.pack("<i", len(p) + 1) + (p + "\0").encode("utf-16-le")
        v1 = struct.pack("<qqq", 1, 100, 0) + (p + "\0").encode("utf-16-le").ljust(520, b"\0")
        self.assertEqual(O.read_i(v2), p)
        self.assertEqual(O.read_i(v1), p)
        self.assertIsNone(O.read_i(b"short"))

    def test_sample_2500(self):
        import time
        s0 = 40_000_000 + (int(time.time()) % 10_000) * 2_500
        n = 2500 if FULL else 600
        bad = [e for e in (run_case(s) for s in range(s0, s0 + n)) if e]
        self.assertEqual(bad[:1], [])

    def test_broken_models_are_caught(self):
        for b in (1, 2):
            self.assertTrue(any(run_case(s, b) for s in range(1, 300)), b)

    @unittest.skipUnless(FULL, "ORG_FULL=1")
    def test_10000_and_held_out(self):
        for name, seeds in (("organizer", range(1, 10_001)), ("held-out", range(9_500_001, 9_510_001))):
            bad = [e for e in (run_case(s) for s in seeds) if e]
            print(name, 10_000 - len(bad), "/ 10000")
            self.assertEqual(bad[:1], [])


if __name__ == "__main__":
    unittest.main()
