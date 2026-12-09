"""Tamper seal + audit trail (seal.py), checked against what each generated case was MADE to be.

  docs    random PDFs (1-6 pages; A4, Letter, landscape; English, Arabic, mixed, numbers like 313,745.10, extra spaces,
          an invisible direction mark) with a random edit: none, a plain re-save, a re-save with other compression,
          title/author only, one letter or one digit on one page, a page added / removed / turned, a note added.
          The answer must be exactly what the edit was: same / resaved / metadata_only / changed + which pages.
  trail   random trails (created, signed, viewed, sent) with a random tampering: none, a field edited, a line's
          fingerprints recomputed without the key, re-signed with another key, a line removed / swapped / added,
          the newest lines cut. The first broken line must be found (and a cut trail is caught through the seal).
  python3 -I test_seal.py docs <seed> <n> | trail <seed> <n>     (pytest: 2,500 each + broken versions caught)
"""
from __future__ import annotations

import copy
import io
import os
import random
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import seal as S  # noqa: E402
from pypdf import PdfReader, PdfWriter  # noqa: E402
from pypdf.generic import (ArrayObject, DictionaryObject, FloatObject, NameObject, NumberObject, StreamObject,  # noqa: E402
                           TextStringObject)

SIZES = [(595.28, 841.89), (612, 792), (841.89, 595.28), (419.53, 595.28)]
WORDS = ["Quote", "Q-2026-0147", "Terex", "AC 100", "313,745.10", "EGP", "deposit", "94,123.53", "عرض", "سعر",
         "ونش", "٣٥٠", "طن", "Total", "شامل", "الضريبة", "17–22 Dec", "  ", "‏", "signed:"]


def _text(r: random.Random, uid: int) -> str:
    return f"page-{uid} " + " ".join(r.choice(WORDS) for _ in range(r.randint(3, 14)))


def _stream(w: PdfWriter, text: str):
    s = StreamObject()
    hexed = text.encode("utf-16-be").hex()
    s.set_data(f"BT /F1 11 Tf 56 760 Td <FEFF{hexed}> Tj ET".encode())
    return w._add_object(s)


def _font(w: PdfWriter):
    f = DictionaryObject({NameObject("/Type"): NameObject("/Font"), NameObject("/Subtype"): NameObject("/Type1"),
                          NameObject("/BaseFont"): NameObject("/Helvetica")})
    return DictionaryObject({NameObject("/Font"): DictionaryObject({NameObject("/F1"): w._add_object(f)})})


def make(r: random.Random) -> tuple[bytes, list]:
    w = PdfWriter()
    font = _font(w)
    pages = []
    for i in range(r.randint(1, 6)):
        size, text = r.choice(SIZES), _text(r, r.getrandbits(40))
        p = w.add_blank_page(*size)
        p[NameObject("/Contents")] = _stream(w, text)
        p[NameObject("/Resources")] = font
        pages.append([size, text, 0, 0])  # size, text, rotation, notes
    w.add_metadata({"/Title": "Hire agreement", "/Author": "Super App"})
    b = io.BytesIO()
    w.write(b)
    return b.getvalue(), pages


def edit(r: random.Random, data: bytes, pages: list) -> tuple[bytes, dict, str]:
    """One edit; returns the new bytes, the answer it must give, and its name."""
    kind = r.choice(["none", "resave", "recompress", "meta", "letter", "digit", "add", "remove", "rotate", "note"])
    if kind == "none":
        return data, {"state": "same", "pages_changed": [], "pages_added": 0, "pages_removed": 0}, kind
    w = PdfWriter(clone_from=PdfReader(io.BytesIO(data)))
    new = copy.deepcopy(pages)
    meta_changed = False
    k = r.randrange(len(pages))
    if kind == "recompress":
        for p in w.pages:
            p.compress_content_streams()
    elif kind == "meta":
        w.add_metadata({"/Title": r.choice(["Hire agreement (2)", "عقد", "Hire agreement "])})
        meta_changed = True
    elif kind in ("letter", "digit"):
        old = new[k][1]
        idx = [i for i, c in enumerate(old) if (c.isdigit() if kind == "digit" else c.isalpha())]
        i = r.choice(idx)
        c = old[i]
        rep = r.choice([x for x in ("0123456789" if c.isdigit() else "abcdefgxyzسعر") if x != c])
        new[k][1] = old[:i] + rep + old[i + 1:]
        w.pages[k][NameObject("/Contents")] = _stream(w, new[k][1])
    elif kind == "add":
        p = w.add_blank_page(*SIZES[0])
        t = _text(r, r.getrandbits(40))
        p[NameObject("/Contents")] = _stream(w, t)
        p[NameObject("/Resources")] = w.pages[0]["/Resources"]
        new.append([SIZES[0], t, 0, 0])
    elif kind == "remove":
        if len(pages) == 1:
            return edit(r, data, pages)
        w.remove_page(k)
        del new[k]
    elif kind == "rotate":
        w.pages[k].rotate(90)
        new[k][2] = 90
    elif kind == "note":
        a = DictionaryObject({NameObject("/Type"): NameObject("/Annot"), NameObject("/Subtype"): NameObject("/Text"),
                              NameObject("/Rect"): ArrayObject([FloatObject(500), FloatObject(700), FloatObject(520), FloatObject(720)]),
                              NameObject("/Contents"): TextStringObject("ملاحظة: غيرت السعر")})
        w.pages[k][NameObject("/Annots")] = ArrayObject([w._add_object(a)])
        new[k][3] = 1
    b = io.BytesIO()
    w.write(b)
    changed = [i + 1 for i in range(min(len(pages), len(new))) if pages[i] != new[i]]
    added, removed = max(0, len(new) - len(pages)), max(0, len(pages) - len(new))
    if changed or added or removed:
        st = "changed"
    else:
        st = "metadata_only" if meta_changed else "resaved"
    return b.getvalue(), {"state": st, "pages_changed": changed, "pages_added": added, "pages_removed": removed}, kind


def run_docs(seed: int, n: int, check=S.check) -> tuple[list, set]:
    r = random.Random(seed)
    bad, shapes = [], set()
    for i in range(n):
        data, pages = make(r)
        sealed = S.seal(data)
        new, want, kind = edit(r, data, pages)
        got = check(new, sealed)
        shapes.add((kind, len(pages), want["state"]))
        if got != want:
            bad.append(f"#{i} {kind}: got {got}, want {want}")
    return bad, shapes


KEY = b"laptop-key-for-tests-only-32bytes"
OTHER = b"someone-elses-key-0000000000000000"


def run_trail(seed: int, n: int, broken=S.broken_at) -> tuple[list, set]:
    r = random.Random(seed)
    bad, shapes = [], set()
    data, _ = make(r)
    for i in range(n):
        trail: list = []
        S.add(trail, KEY, "2026-12-09T10:00", "Ali", "created", data)
        sealed = None
        for j in range(r.randint(1, 6)):
            what = r.choice(["signed", "viewed", "sent", "verified", "signed"])
            if what == "signed":
                sealed = S.sign(data, trail, KEY, f"2026-12-{10 + j}T11:0{j}", r.choice(["Ali", "م. سمير", "Eng. Samir "]), [r.randint(1, 4)])
            else:
                S.add(trail, KEY, f"2026-12-{10 + j}T12:00", r.choice(["Ali", "phone"]), what, data)
        t = copy.deepcopy(trail)
        kind = r.choice(["none", "field", "recompute", "otherkey", "remove", "swap", "insert", "cut", "mac"])
        k = r.randrange(len(t))
        want = None
        if kind == "field":
            f = r.choice(["at", "who", "what", "pages", "file"])
            t[k][f] = {"at": "2026-12-01T09:00", "who": "Ali ", "what": "viewed" if t[k]["what"] != "viewed" else "sent",
                       "pages": [9], "file": "0" * 64}[f]
            want = k + 1
        elif kind in ("recompute", "otherkey"):
            t[k]["who"] = "Someone else"
            t[k]["hash"], mac = S._line_mac(OTHER if kind == "otherkey" else KEY, t[k])
            if kind == "otherkey":
                t[k]["mac"] = mac
                for x in range(k + 1, len(t)):  # re-chain everything after it with the wrong key
                    t[x]["prev"] = t[x - 1]["hash"]
                    t[x]["hash"], t[x]["mac"] = S._line_mac(OTHER, t[x])
            want = k + 1
        elif kind == "remove":
            if k == len(t) - 1:
                kind = "cut"
            else:
                del t[k]
                want = k + 1
        elif kind == "swap":
            if len(t) < 2:
                kind = "none"
            else:
                k = min(k, len(t) - 2)
                t[k], t[k + 1] = t[k + 1], t[k]
                want = k + 1
        elif kind == "insert":
            fake = dict(t[k])
            fake["what"] = "viewed"
            t.insert(k, fake)
            # an exact copy of a "viewed" line is itself well-formed: the break is the line after it (the copy's
            # own number and chain no longer fit there). Generator corrected openly, 2026-12-09.
            want = k + 1 if fake != t[k + 1] else k + 2
        elif kind == "mac":
            t[k]["mac"] = t[k]["mac"][:-1] + ("0" if t[k]["mac"][-1] != "0" else "1")
            want = k + 1
        if kind == "cut":
            if len(t) == 1:
                kind = "none"
            else:
                c = r.randint(1, len(t) - 1)
                del t[-c:]
        shapes.add((kind, len(trail)))
        got = broken(t, KEY)
        if got != want:
            bad.append(f"#{i} {kind}: got {got}, want {want}")
        if sealed is not None:
            v = S.verify(data, t, sealed, KEY)
            cut_after_seal = kind == "cut" and len(t) < sealed["lines"]
            ok = (v["state"] == "trail_broken") if (want is not None or cut_after_seal) else (v["state"] == "same")
            if not ok:
                bad.append(f"#{i} verify {kind}: {v}")
    return bad, shapes


class SealTest(unittest.TestCase):
    def test_docs(self):
        bad, shapes = run_docs(20261209, int(os.environ.get("SEAL_N", 2500)))
        self.assertEqual(bad[:5], [])
        print(f"docs: {len(shapes)} shapes")

    def test_trail(self):
        bad, shapes = run_trail(20261209, int(os.environ.get("SEAL_N", 2500)))
        self.assertEqual(bad[:5], [])

    def test_broken_versions_are_caught(self):
        file_only = lambda d, s: {"state": "same" if S.fingerprint(d) == s["file"] else "changed",  # noqa: E731
                                  "pages_changed": [], "pages_added": 0, "pages_removed": 0}
        self.assertTrue(run_docs(5, 300, file_only)[0], "a file-only seal calls a re-save 'changed'")
        no_key = lambda t, key: S.broken_at(t, OTHER) and None or next(  # noqa: E731
            (i + 1 for i, x in enumerate(t) if x["n"] != i + 1 or x["prev"] != (t[i - 1]["hash"] if i else "")), None)
        self.assertTrue(run_trail(5, 300, no_key)[0], "a chain without the key misses a recomputed line")

    def test_signature_and_unreadable(self):
        data, _ = make(random.Random(1))
        trail: list = []
        self.assertEqual(S.verify(data, trail, S.seal(data), KEY), {"state": "not_signed"})
        sealed = S.sign(data, trail, KEY, "2026-12-09T10:00", "Ali", [1])
        self.assertEqual(S.verify(data, trail, sealed, KEY)["state"], "same")
        self.assertEqual(S.check(b"%PDF-1.7 broken", sealed)["state"], "unreadable")


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] in ("docs", "trail"):
        f = run_docs if sys.argv[1] == "docs" else run_trail
        bad, shapes = f(int(sys.argv[2]), int(sys.argv[3]))
        print(f"{sys.argv[1]}: {sys.argv[3]} cases, seed {sys.argv[2]}: {len(bad)} wrong, {len(shapes)} shapes")
        print("\n".join(bad[:10]))
    else:
        unittest.main()
