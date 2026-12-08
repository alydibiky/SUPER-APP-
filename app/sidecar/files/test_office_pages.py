"""DOC-U4 generator: random Word files (Ali's quotes: test_pdf_pages.gen_spec, half HARD, every look) → made by
maker.build → pages drawn by LibreOffice → read back by pages.check. Two kinds of case:
  clean — must give NO problem (a false alarm is a bug), and on a right-to-left file every Arabic body
          paragraph must START at the right side of the page (the bug the page pictures found);
  edge  — one paragraph pushed past the page edge (a negative indent) after saving: must be caught.

  python3 -I test_office_pages.py run <from_seed> <n>      (needs LibreOffice: SA_OFFICE or /usr/bin/soffice)
  python3 -m pytest -q test_office_pages.py                 (2,500-case sample; OFFICE_N to change)
"""
from __future__ import annotations

import json
import os
import random
import shutil
import sys
import tempfile
import unittest
from multiprocessing import Pool

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import maker  # noqa: E402
import office_pages  # noqa: E402
import pages  # noqa: E402
from test_pdf_pages import BRANDS, LOOKS, gen_spec  # noqa: E402

OFFICE = os.environ.get("SA_OFFICE", shutil.which("soffice") or "/usr/bin/soffice")


def push_off_page(path: str, r: random.Random) -> str:
    """Move one body paragraph 5 cm past the left/right page edge (a fault a renderer must show)."""
    import docx
    from docx.oxml import OxmlElement
    from docx.oxml.ns import qn
    d = docx.Document(path)
    cand = [p for p in d.paragraphs if len(pages.letters(pages.norm(p.text))) >= 3]
    if not cand:
        return ""
    p = r.choice(cand)
    ind = OxmlElement("w:ind")
    ind.set(qn("w:start"), "-2835")
    ind.set(qn("w:left"), "-2835")
    ind.set(qn("w:end"), "-2835")
    ind.set(qn("w:right"), "-2835")
    p._p.get_or_add_pPr().append(ind)
    d.save(path)
    return p.text[:30]


def rtl_on_the_right(pdf: str) -> list:
    """Arabic body paragraphs of a right-to-left file must end at the right margin."""
    import pypdfium2 as pdfium
    doc = pdfium.PdfDocument(pdf)
    bad = []
    try:
        page = doc[0]
        w, _ = page.get_size()
        tp = page.get_textpage()
        right_ends = []
        for line in office_lines(tp):
            if any("؀" <= ch <= "ۿ" for ch in line["text"]) and len(line["text"].strip()) >= 4:
                right_ends.append(line["right"])
        if right_ends and max(right_ends) < w * 0.6:
            bad.append(f"Arabic lines end at x={max(right_ends):.0f} of {w:.0f}: aligned left")
    finally:
        doc.close()
    return bad


def office_lines(tp) -> list:
    """Characters grouped by baseline → [{text, right}] (enough for the alignment check)."""
    rows: dict = {}
    for i in range(tp.count_chars()):
        ch = tp.get_text_range(i, 1)
        if not ch.strip():
            continue
        l, b, r, t = tp.get_charbox(i)
        key = round(b / 3)
        row = rows.setdefault(key, {"text": "", "right": 0.0})
        row["text"] += ch
        row["right"] = max(row["right"], r)
    return list(rows.values())


def one(seed: int) -> dict:
    hard = seed % 2 == 1
    spec, shape = gen_spec(seed, hard)
    spec["type"], spec["name"] = "docx", f"w{seed}"
    spec["design"] = {"theme": LOOKS[seed % len(LOOKS)]}
    rtl = any("؀" <= ch <= "ۿ" for ch in json.dumps(spec, ensure_ascii=False))
    spec["rtl"] = rtl and random.Random(seed).random() < 0.9  # the AI sets rtl for Arabic (sometimes forgets)
    d = tempfile.mkdtemp(prefix="sa_ot_")
    try:
        bd = os.path.join(d, "_brand")
        os.makedirs(bd)
        with open(os.path.join(bd, "brand.json"), "w", encoding="utf-8") as f:
            json.dump(BRANDS[seed % len(BRANDS)], f)
        maker.ENGINE["brand"] = bd
        maker.ENGINE.pop("office", None)  # made without pictures; drawn below (same code the maker calls)
        made = maker.build(json.loads(json.dumps(spec)), d)
        if not made.get("ok"):
            return {"seed": seed, "kind": "error", "bad": [str(made)[:200]], "shape": shape}
        kind = "edge" if seed % 4 == 0 else "clean"
        word = push_off_page(made["path"], random.Random(seed * 7 + 1)) if kind == "edge" else ""
        if kind == "edge" and not word:
            kind = "clean"
        pdf, work = office_pages.to_pdf(OFFICE, made["path"])
        try:
            res = pages.check(pdf, office_pages.docx_texts(made["path"]), pictures=0)
            bad = []
            if kind == "clean":
                bad = [f"false alarm: {p}" for p in res["problems"][:2]]
                if spec["rtl"]:
                    bad += rtl_on_the_right(pdf)
            elif not res["problems"]:
                bad = [f"not caught: paragraph {word!r} off the page"]
            return {"seed": seed, "kind": kind, "bad": bad, "shape": shape + ("-rtl" if spec["rtl"] else ""), "pages": res["pages"]}
        finally:
            shutil.rmtree(work, ignore_errors=True)
    except office_pages.OfficeError as ex:
        return {"seed": seed, "kind": "error", "bad": [str(ex)], "shape": shape}
    finally:
        shutil.rmtree(d, ignore_errors=True)


def run(start: int, n: int, par: int = 8) -> dict:
    with Pool(par) as pool:
        rows = pool.map(one, range(start, start + n), chunksize=4)
    out = {"n": n, "clean": sum(r["kind"] == "clean" for r in rows), "edge": sum(r["kind"] == "edge" for r in rows),
           "errors": sum(r["kind"] == "error" for r in rows), "wrong": sum(bool(r["bad"]) for r in rows),
           "pages": sum(r.get("pages", 0) for r in rows), "shapes": len({r["shape"] for r in rows}),
           "examples": [(r["seed"], r["kind"], r["bad"][:2]) for r in rows if r["bad"]][:8]}
    return out


class OfficePages(unittest.TestCase):
    @unittest.skipUnless(os.path.isfile(OFFICE), "LibreOffice not installed here")
    def test_sample(self):
        n = int(os.environ.get("OFFICE_N", "2500"))
        res = run(600_000, n)
        print("\nword pages generator:", json.dumps(res, ensure_ascii=False))
        self.assertEqual(res["examples"], [])

    @unittest.skipUnless(os.path.isfile(OFFICE), "LibreOffice not installed here")
    def test_the_saved_file_is_never_touched(self):
        import hashlib
        d = tempfile.mkdtemp()
        try:
            made = maker.build({"type": "docx", "name": "x", "title": "Quote", "blocks": [{"p": "LTM 1100 for 5 days"}]}, d)
            before = hashlib.sha256(open(made["path"], "rb").read()).hexdigest()
            res = office_pages.check_docx(OFFICE, made["path"])
            self.assertEqual(res["problems"], [])
            self.assertEqual(len(res["pictures"]), 1)
            self.assertEqual(hashlib.sha256(open(made["path"], "rb").read()).hexdigest(), before)
            self.assertEqual(sorted(os.listdir(d)), ["x.docx"])  # nothing else left in Ali's folder
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_no_libreoffice_says_so(self):
        d = tempfile.mkdtemp()
        try:
            maker.ENGINE.pop("office", None)
            made = maker.build({"type": "docx", "name": "x", "blocks": [{"p": "hi"}]}, d)
            self.assertTrue(made["ok"])
            self.assertEqual(made["office"], "office_missing")
            maker.ENGINE["office"] = "/no/such/soffice"
            made = maker.build({"type": "docx", "name": "y", "blocks": [{"p": "hi"}]}, d)
            self.assertTrue(made["ok"])  # the file is still made; only the pictures are missing
            self.assertEqual(made["office"], "office_missing")
        finally:
            maker.ENGINE.pop("office", None)
            shutil.rmtree(d, ignore_errors=True)


if __name__ == "__main__":
    if len(sys.argv) >= 4 and sys.argv[1] == "run":
        print(json.dumps(run(int(sys.argv[2]), int(sys.argv[3])), ensure_ascii=False, indent=1))
    else:
        unittest.main()
