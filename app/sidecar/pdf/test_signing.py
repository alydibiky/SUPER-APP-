"""Sign documents (signing.py), checked against what each generated case was MADE to be.

  match   a laptop with 1-4 signed documents (random PDFs from test_seal.make, each signed from its own original),
          sometimes a "sibling" signed too (the same contract with one page different). The file checked is, by
          construction, one of: the signed copy; the signed copy edited (test_seal.edit: re-save, title only, a
          letter, a digit, a page added/removed/turned, a note); the copy with the record page; the unsigned
          original; an unrelated PDF; a signed copy whose record was edited by hand. Names vary (HARD: Arabic,
          upper case, extra spaces, "(signed 2)", "(edited)", renamed). The answer must name the right document and
          the exact state + pages.
          Honest rule kept in the expectations: a file sharing under half its pages with every signed document AND
          renamed is "not_signed" (nothing left to tie it to); a sibling case never removes the differing page (the
          file would fit both documents equally; either answer is honest). Corrected openly 2026-12-09: an edit on the very
          page where the two signed versions differ also fits both equally (2 of 300 at first): either is accepted,
          and the state must still be "changed".
  spot    random places of signature words on random pages/sizes: the signature must go by the LAST word (last
          page, lowest line), the same size, inside the page edges, never over the word; right of it when it fits.
  python3 -I test_signing.py match <seed> <n> | spot <seed> <n>      (pytest: 2,500 each + broken versions caught)
"""
from __future__ import annotations

import copy
import io
import json
import os
import random
import shutil
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import seal as S  # noqa: E402
import signing as G  # noqa: E402
from test_seal import SIZES, _stream, _text, edit, make  # noqa: E402
from pypdf import PdfReader, PdfWriter  # noqa: E402
from pypdf.generic import NameObject  # noqa: E402

NAMES = ["contract", "Hire agreement Terex AC 100", "عقد إيجار ونش", "Quote Q-2026-0147", "عرض سعر  شامل"]


def _sign_copy(r: random.Random, data: bytes, pages: list) -> tuple[bytes, list]:
    """The "signed" copy: one random page gets a mark drawn in (its content changes), like the real save does."""
    w = PdfWriter(clone_from=PdfReader(io.BytesIO(data)))
    k = r.randrange(len(pages))
    new = copy.deepcopy(pages)
    new[k][1] = pages[k][1] + " [signed]"
    w.pages[k][NameObject("/Contents")] = _stream(w, new[k][1])
    b = io.BytesIO()
    w.write(b)
    return b.getvalue(), new, k + 1


def _with_page(data: bytes) -> bytes:
    w = PdfWriter(clone_from=PdfReader(io.BytesIO(data)))
    p = w.add_blank_page(*SIZES[0])
    p[NameObject("/Contents")] = _stream(w, "Signing record " + S.fingerprint(data)[:12])
    b = io.BytesIO()
    w.write(b)
    return b.getvalue()


def _sibling(r: random.Random, pages: list) -> tuple[bytes, list]:
    """The same contract with one page different (another version Ali also signed)."""
    w = PdfWriter()
    from test_seal import _font
    font = _font(w)
    new = copy.deepcopy(pages)
    j = r.randrange(len(pages))
    new[j][1] = _text(r, r.getrandbits(40))
    for size, text, _, _ in new:
        p = w.add_blank_page(*size)
        p[NameObject("/Contents")] = _stream(w, text)
        p[NameObject("/Resources")] = font
    w.add_metadata({"/Title": "Hire agreement", "/Author": "Super App"})
    b = io.BytesIO()
    w.write(b)
    return b.getvalue(), new


def _name(r: random.Random, base: str, hard: bool) -> str:
    n = base + r.choice(["", " (signed)", " (signed 2)", " (edited)", " (signed) (edited)", " (2)"])
    if hard:
        n = r.choice([n, n.upper(), "  " + n + " ", n.replace(" ", "  ")])
    return n + r.choice([".pdf", ".PDF"])


def run_match(seed: int, n: int, matcher=G.match) -> tuple[list, set]:
    r = random.Random(seed)
    bad, shapes = [], set()
    root = tempfile.mkdtemp(prefix="signtest_")
    try:
        for i in range(n):
            store = os.path.join(root, str(i))
            hard = r.random() < 0.5
            docs = []  # (rec, original bytes, signed bytes, signed pages model)
            used = r.sample(NAMES, r.randint(1, 4))
            for j, base in enumerate(used):
                orig, pages = make(r)
                signed, spages, pg = _sign_copy(r, orig, pages)
                rec = G.record_signing(store, signed, base + " (signed).pdf", [pg], f"2026-12-0{j + 1}T10:00", src_data=orig)
                docs.append((rec, orig, signed, spages))
            sib = None
            if len(docs[0][3]) > 1 and r.random() < 0.3:
                sdata, spages = _sibling(r, docs[0][3])
                rec = G.record_signing(store, sdata, used[0] + " v2 (signed).pdf", [1], "2026-12-09T10:00")
                sib = (rec, None, sdata, spages)
            kind = r.choice(["same", "edited", "edited", "edited", "record_page", "original", "unrelated", "tampered"])
            t = r.randrange(len(docs))
            rec, orig, signed, spages = docs[t]
            base = used[t]
            name = _name(r, base, hard)
            want_rid = rec["rid"]
            if kind == "same":
                data, want = signed, {"state": "same", "pages_changed": [], "pages_added": 0, "pages_removed": 0}
            elif kind == "edited":
                data, want, ek = edit(r, signed, spages)
                if sib and t == 0 and ek == "remove":
                    data, want, ek = signed, {"state": "same", "pages_changed": [], "pages_added": 0, "pages_removed": 0}, "none"
                kind = "edited:" + ek
                mine = S.seal(data)["pages"]
                shared = len(set(mine) & set(rec["seal"]["pages"]))
                renamed = r.random() < 0.25
                if renamed:
                    name = "scan_" + str(r.randrange(10 ** 6)) + ".pdf"
                need = max(1, (min(len(mine), len(rec["seal"]["pages"])) + 1) // 2)
                if sib and t == 0:
                    other = len(set(mine) & set(sib[0]["seal"]["pages"]))
                    if other >= shared:  # the edit hit the page the two versions differ on: it fits both equally
                        want_rid = "tie"
                if shared < need and (renamed or sib):
                    # honest rule: nothing ties it to this document (a sibling with the same name is just as close)
                    want_rid = None if renamed else "either"
                    if renamed:
                        want = {"state": "not_signed"}
            elif kind == "record_page":
                data = _with_page(signed)
                G.add_copy(store, rec, data, "2026-12-09T11:00")
                want = {"state": "same", "pages_changed": [], "pages_added": 0, "pages_removed": 0}
            elif kind == "original":
                data, want = orig, {"state": "before_signing"}
            elif kind == "unrelated":
                data, _ = make(r)
                name = "invoice " + str(r.randrange(999)) + ".pdf"
                want, want_rid = {"state": "not_signed"}, None
            else:  # tampered: the record file edited by hand (who / pages / a line removed)
                p = os.path.join(store, G.DIR, rec["rid"] + ".json")
                with open(p, encoding="utf-8") as f:
                    raw = json.load(f)
                how = r.choice(["who", "pages", "drop"])
                if how == "who":
                    raw["trail"][-1]["who"] = "Someone else"
                elif how == "pages":
                    raw["trail"][-1]["pages"] = [99]
                else:
                    raw["trail"].pop()
                with open(p, "w", encoding="utf-8") as f:
                    json.dump(raw, f)
                data, want = signed, {"state": "trail_broken"}
                kind = "tampered:" + how
            recs = G.records(store)
            got = matcher(recs, data, name, G.key(store))
            got_rid = (got.get("record") or {}).get("rid")
            shapes.add((kind.split(":")[0], kind, len(docs), sib is not None, hard))
            ok = all(got.get(k) == v for k, v in want.items())
            if want_rid == "tie":
                ok = got["state"] == "changed" and got_rid in (rec["rid"], sib[0]["rid"]) and (
                    got_rid != rec["rid"] or all(got.get(k) == v for k, v in want.items()))
            elif want_rid == "either":
                ok = got["state"] in ("changed", "not_signed") and got_rid in (rec["rid"], sib[0]["rid"], None)
            elif got_rid != want_rid:
                ok = False
            if not ok:
                bad.append(f"#{i} {kind} hard={hard} sib={sib is not None} name={name!r}: got {got}, want {want} rid {want_rid}")
            shutil.rmtree(store, ignore_errors=True)
    finally:
        shutil.rmtree(root, ignore_errors=True)
    return bad, shapes


def run_spot(seed: int, n: int, chooser=G.choose_spot) -> tuple[list, set]:
    r = random.Random(seed)
    bad, shapes = [], set()
    for i in range(n):
        sizes = [list(r.choice(SIZES)) for _ in range(r.randint(1, 6))]
        hits = []
        for _ in range(r.randint(0, 5)):
            p = r.randrange(len(sizes))
            w, h = sizes[p]
            wd = r.uniform(30, 160)
            x = r.choice([r.uniform(20, w - wd - 20), w - wd - r.uniform(10, 60), r.uniform(20, 80)])
            y = r.choice([r.uniform(40, h - 40), h - r.uniform(15, 40), r.uniform(5, 30)])
            rects = [[round(x, 2), round(y, 2), round(x + wd, 2), round(y + 12, 2)]]
            if r.random() < 0.2:  # the word wrapped: two boxes, the last one counts
                rects.insert(0, [x, y - 14, x + 40, y - 2])
            hits.append({"page": p, "rects": rects, "text": "... Signature ...", "word": r.choice(G.WORDS)})
        if r.random() < 0.1:
            hits.append({"page": 99, "rects": [[1, 2, 3, 4]]})  # a page that isn't there: ignored
        got = chooser(hits, sizes)
        real = [h for h in hits if h["page"] < len(sizes)]
        shapes.add((len(real) > 0, len(sizes), len(hits)))
        if not real:
            if got is not None:
                bad.append(f"#{i}: no word, got {got}")
            continue
        last = max(real, key=lambda h: (h["page"], h["rects"][-1][3], h["rects"][-1][2]))
        l, t, rr, b = last["rects"][-1]
        w, h = sizes[last["page"]]
        x0, y0, x1, y1 = got["rect"]
        errs = []
        if got["page"] != last["page"]:
            errs.append("page")
        if abs((x1 - x0) - G.SPOT_W) > 0.02 or abs((y1 - y0) - G.SPOT_H) > 0.02:
            errs.append("size")
        if x0 < G.EDGE - 0.01 or y0 < G.EDGE - 0.01 or x1 > w - G.EDGE + 0.01 or y1 > h - G.EDGE + 0.01:
            errs.append("outside")
        fits_right = rr + G.GAP + G.SPOT_W <= w - G.EDGE
        if fits_right and not (x0 >= rr + G.GAP - 0.01):
            errs.append("not right of the word")
        overlap = min(x1, rr) - max(x0, l) > 0.5 and min(y1, b) - max(y0, t) > 0.5
        if overlap and h - G.EDGE - G.SPOT_H >= b + 4:  # room below the word: it must not cover it
            errs.append("over the word")
        if got["label"] != last["word"]:
            errs.append("label")
        if errs:
            bad.append(f"#{i} {errs}: got {got}, last word {last}, page {w}x{h}")
    return bad, shapes


class SigningTest(unittest.TestCase):
    N = int(os.environ.get("SIGN_N", 2500))

    def test_match(self):
        bad, shapes = run_match(20261209, self.N)
        self.assertEqual(bad[:5], [])
        print(f"match: {len(shapes)} shapes")

    def test_spot(self):
        bad, _ = run_spot(20261209, self.N)
        self.assertEqual(bad[:5], [])

    def test_broken_versions_are_caught(self):
        no_source = lambda recs, d, n, k: (lambda x: x if x.get("state") != "before_signing" else {"state": "changed"})(  # noqa: E731
            G.match([{**r, "source": ""} for r in recs], d, n, k))
        self.assertTrue(run_match(5, 200, no_source)[0], "without the source, the original reads as 'changed'")
        exact_only = lambda recs, d, n, k: next(({"state": "same", "record": {"rid": r["rid"]}} for r in recs  # noqa: E731
                                                 if r["seal"]["file"] == S.fingerprint(d)), {"state": "not_signed"})
        self.assertTrue(run_match(5, 200, exact_only)[0], "exact bytes only miss every edited copy")
        no_trail = lambda recs, d, n, k: G.match(recs, d, n, b"x" * 32) if False else (  # noqa: E731
            lambda res: res if res["state"] != "trail_broken" else {**res, "state": "same"})(G.match(recs, d, n, k))
        self.assertTrue(run_match(5, 300, no_trail)[0], "not checking the trail misses a record edited by hand")
        first = lambda hits, sizes: G.choose_spot(hits[:1], sizes)  # noqa: E731
        self.assertTrue(run_spot(5, 300, first)[0], "the first word instead of the last")

    def test_signing_again_keeps_the_record(self):
        d = tempfile.mkdtemp()
        try:
            data, _ = make(random.Random(3))
            a = G.record_signing(d, data, "x (signed).pdf", [1], "2026-12-09T10:00", src_data=b"%PDF orig")
            b = G.record_signing(d, data, "x (signed).pdf", [1], "2026-12-09T11:00")
            self.assertEqual([x["what"] for x in b["trail"]], ["created", "signed", "signed"])
            self.assertEqual(a["rid"], b["rid"])
            self.assertEqual(len(G.records(d)), 1)
            self.assertEqual(G.match(G.records(d), b"%PDF orig", "x.pdf", G.key(d))["state"], "before_signing")
            self.assertEqual(G.key(d), G.key(d))
            self.assertIn("Signing record", G.record_html(b, "x (signed).pdf"))
        finally:
            shutil.rmtree(d)


def _plain(w: PdfWriter, text: str):
    """Text the way most PDFs write it (searchable by PDFium; test_seal's hex text is not)."""
    from pypdf.generic import StreamObject
    st = StreamObject()
    st.set_data(f"BT /F1 12 Tf 72 700 Td ({text}) Tj ET".encode("latin-1"))
    return w._add_object(st)


class RealSaveTest(unittest.TestCase):
    """The whole path on a real PDF (the browser engine prints the marks and the record page)."""

    @unittest.skipUnless(os.environ.get("PDF_BROWSER"), "needs PDF_BROWSER (the browser engine)")
    def test_sign_save_open_check(self):
        import base64
        import pdf_app as A
        import pdf_notes as N
        from PIL import Image, ImageDraw
        d = tempfile.mkdtemp()
        try:
            w = PdfWriter()
            from test_seal import _font
            font = _font(w)
            for i, text in enumerate(["Hire agreement Terex AC 100", "Total 313,745.10 EGP. Signature:"]):
                p = w.add_blank_page(595.28, 841.89)
                p[NameObject("/Contents")] = _plain(w, text)
                p[NameObject("/Resources")] = font
            src = os.path.join(d, "contract.pdf")
            with open(src, "wb") as f:
                w.write(f)
            store, out, br = os.path.join(d, "store"), os.path.join(d, "out"), os.environ["PDF_BROWSER"]
            spot = A.run({"op": "sign_spot", "path": src, "store": store})["spot"]
            self.assertEqual((spot["page"], spot["label"]), (1, "signature"))
            im = Image.new("RGBA", (300, 90), (0, 0, 0, 0))
            ImageDraw.Draw(im).line([(10, 70), (80, 20), (150, 75), (290, 15)], fill=(20, 40, 160, 255), width=6)
            b = io.BytesIO()
            im.save(b, "PNG")
            mk = {"id": "s1", "kind": "sign", "page": 1, "rect": spot["rect"], "img": "data:image/png;base64," + base64.b64encode(b.getvalue()).decode()}
            A.run({"op": "keep", "path": src, "store": store, "sha": N.sha_file(src), "data": {"marks": [mk], "notes": []}})
            r1 = A.run({"op": "save", "path": src, "store": store, "out_dir": out, "browser": br})
            r2 = A.run({"op": "save", "path": src, "store": store, "out_dir": out, "browser": br, "record_page": True})
            self.assertTrue(r1["ok"] and r2["ok"], (r1, r2))
            self.assertNotEqual(r1["path"], r2["path"])  # the second copy never overwrites the first
            self.assertEqual(r1["signed"]["pages"], [2])
            self.assertEqual(len(PdfReader(r2["path"]).pages), 3)  # the record as the last page
            for path in (r1["path"], r2["path"]):
                self.assertEqual(A.run({"op": "open", "path": path, "store": store})["signed"]["state"], "same")
            self.assertEqual(A.run({"op": "open", "path": src, "store": store})["signed"]["state"], "before_signing")
            # a plain re-save is not "changed"; a changed page is, with its number
            rs = PdfWriter(clone_from=PdfReader(r1["path"]))
            rs.add_metadata({"/Title": "re-saved"})
            p_rs = os.path.join(d, "re-saved.pdf")
            with open(p_rs, "wb") as f:
                rs.write(f)
            ch = PdfWriter(clone_from=PdfReader(r1["path"]))
            ch.pages[0][NameObject("/Contents")] = _plain(ch, "Hire agreement Terex AC 200")
            p_ch = os.path.join(d, "contract (signed).pdf")
            with open(p_ch, "wb") as f:
                ch.write(f)
            got = A.run({"op": "sign_check", "files": [p_rs, p_ch, src], "store": store})["files"]
            self.assertEqual([g["state"] for g in got], ["metadata_only", "changed", "before_signing"])
            self.assertEqual(got[1]["pages_changed"], [1])
            rec = A.run({"op": "sign_record", "path": r1["path"], "store": store})["record"]
            self.assertEqual([x["what"] for x in rec["lines"]][:3], ["created", "signed", "signed"])
            self.assertIn("verified", [x["what"] for x in rec["lines"]])
        finally:
            shutil.rmtree(d, ignore_errors=True)


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] in ("match", "spot"):
        f = run_match if sys.argv[1] == "match" else run_spot
        bad, shapes = f(int(sys.argv[2]), int(sys.argv[3]))
        print(f"{sys.argv[1]}: {sys.argv[3]} cases, seed {sys.argv[2]}: {len(bad)} wrong, {len(shapes)} shapes")
        print("\n".join(bad[:10]))
    else:
        unittest.main()
