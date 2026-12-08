"""DS-W tests: the deck's look on Word and PDF pages (design.paper_look, maker.paper, pdf_html, make_docx).

  * colours — 10,000 looks (every theme, mixes, brand kits and the AI's own colours, random and HARD:
    '#', lower case, 3 digits, words, empty) → every text colour reads on its ground (4.5 : 1);
  * Word    — 2,500 quotes (test_pdf_pages.gen_spec, half HARD) made as designed Word files and read back
    from the saved file: every word there, the header band in the look's colour with the title, every
    total row on the panel colour, headings in the look's colour and font;
  * single cases: a company template keeps its own look, a logo that is not a picture is left out,
    a brand name with < & > stays text.

  python3 -m pytest -q test_paper.py        (PAPER_N to change the 2,500)
"""
from __future__ import annotations

import json
import os
import random
import shutil
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import design  # noqa: E402
import maker  # noqa: E402
from test_pdf_pages import BRANDS, LOOKS, gen_spec  # noqa: E402


def rand_hex(r: random.Random, hard: bool) -> str:
    h = "".join(r.choice("0123456789ABCDEF") for _ in range(6))
    if not hard:
        return h
    return r.choice(["#" + h, h.lower(), h[:3], "red", "", " " + h + " ", h])


def check_colours(lk: dict) -> list:
    bad = []
    for ink, ground, what in (("head", "paper", "headings"), ("band_ink", "band", "title in the band"),
                              ("small", "band", "brand name in the band"), ("total_ink", "total", "total row")):
        c = design.contrast(lk[ink], lk[ground])
        if c < 4.5:
            bad.append(f"{what}: {lk[ink]} on {lk[ground]} = {c:.2f}")
    for k in ("head", "band", "band_ink", "small", "rule", "total", "total_ink"):
        if not design._hex(lk[k]):
            bad.append(f"{k} not a colour: {lk[k]!r}")
    return bad


def colour_case(seed: int) -> tuple[dict, dict]:
    r = random.Random(seed)
    hard = seed % 2 == 1
    brand = {"colors": {k: rand_hex(r, hard) for k in ("bg", "ink", "accent", "second") if r.random() < 0.8}}
    brand["colors"] = {k: design._hex(v) for k, v in brand["colors"].items() if design._hex(v)}
    d = {"theme": r.choice(LOOKS + ["custom", "nope"])}
    if r.random() < 0.3:
        d["colors"] = {k: rand_hex(r, hard) for k in ("bg", "ink", "accent", "second") if r.random() < 0.7}
    return {"design": d}, brand


class Colours(unittest.TestCase):
    def test_10000_looks_all_readable(self):
        wrong, shapes = [], set()
        for seed in range(1, 10_001):
            spec, brand = colour_case(seed)
            lk = design.paper_look(spec, brand)
            shapes.add((spec["design"]["theme"], "colors" in spec["design"], len(brand["colors"])))
            bad = check_colours(lk)
            if bad:
                wrong.append((seed, bad[:2]))
        print(f"\npaper colours: 10000 looks, {len(wrong)} wrong, {len(shapes)} shapes")
        self.assertEqual(wrong[:3], [])

    def test_held_out_2500(self):
        wrong = [s for s in range(7_000_001, 7_002_501) if check_colours(design.paper_look(*colour_case(s)))]
        self.assertEqual(wrong[:3], [])

    def test_the_approved_nile_quote(self):
        lk = design.paper_look({"design": {"theme": "nile"}}, {})
        # the mock-up's colours: band #0b2a2e, title #f3efe4, brand name #e9b949, total row #123c41
        self.assertEqual((lk["band"], lk["band_ink"], lk["small"], lk["total"]), ("0B2A2E", "F3EFE4", "E9B949", "123C41"))


def docx_read(path: str) -> dict:
    import docx
    from docx.oxml.ns import qn
    d = docx.Document(path)
    texts = [p.text for p in d.paragraphs]
    tables = []
    for t in d.tables:
        rows = []
        for row in t.rows:
            cells = []
            for c in row.cells:
                sh = c._tc.tcPr.find(qn("w:shd")) if c._tc.tcPr is not None else None
                cells.append((c.text, sh.get(qn("w:fill")) if sh is not None else ""))
                texts += [p.text for p in c.paragraphs]
            rows.append(cells)
        tables.append(rows)
    h1 = d.styles["Heading 1"].font
    return {"texts": texts, "tables": tables, "h_color": str(h1.color.rgb) if h1.color and h1.color.rgb else "", "h_font": h1.name}


def word_case(seed: int, d: str) -> list:
    """→ what is wrong with one designed Word file (empty = right)."""
    spec, _ = gen_spec(seed, seed % 2 == 1)
    spec["type"], spec["name"] = "docx", f"w{seed}"
    spec["design"] = {"theme": LOOKS[seed % len(LOOKS)]}
    if seed % 5 == 0:
        spec["blocks"].insert(0, {"h1": "Terms · الشروط"})
    b = BRANDS[seed % len(BRANDS)]
    bd = os.path.join(d, "_brand")
    os.makedirs(bd, exist_ok=True)
    with open(os.path.join(bd, "brand.json"), "w", encoding="utf-8") as f:
        json.dump(b, f)
    maker.ENGINE["brand"] = bd
    try:
        lk = design.paper_look(spec, design.load_brand(bd))
        made = maker.build(json.loads(json.dumps(spec)), d)
    finally:
        maker.ENGINE.pop("brand", None)
    if not made.get("ok"):
        return [f"not made: {made}"]
    got = docx_read(made["path"])
    os.remove(made["path"])
    bad = []
    alltext = "\n".join(got["texts"])
    for t in maker.all_texts(spec):
        if not maker.is_formula(t) and str(t).strip() and str(t).strip()[:60] not in alltext:
            bad.append(f"missing {str(t)[:30]!r}")
    band = got["tables"][0][0][0] if got["tables"] and len(got["tables"][0][0]) == 1 else ("", "")
    if band[1] != lk["band"] or str(spec["title"]).strip()[:40] not in band[0]:
        return bad + ["no header band with the title"]
    if b["name"] and (b["name"] if not spec.get("rtl") or not b["name_ar"] else b["name_ar"]) not in band[0]:
        bad.append("brand name not in the band")
    want = sum(1 for bl in spec["blocks"] if "table" in bl)  # gen_spec ends every table with its total row
    found = 0
    for t in got["tables"][1:]:
        for row in t[1:]:
            if row[0][0].strip() in ("الإجمالي", "Total") or row[0][0].strip().endswith(("الإجمالي", "Total")):
                found += 1
                if any(fill != lk["total"] for _, fill in row):
                    bad.append(f"total row not on the panel colour: {row[0]}")
    if found != want:
        bad.append(f"{want} total rows written, {found} found")
    if got["h_color"] != lk["head"] or got["h_font"] != lk["head_font"]:
        bad.append(f"heading look {got['h_color']} {got['h_font']}")
    return bad


class Word(unittest.TestCase):
    def test_sample(self):
        n = int(os.environ.get("PAPER_N", "2500"))
        d = tempfile.mkdtemp()
        try:
            wrong = [(s, w) for s in range(800_001, 800_001 + n) if (w := word_case(s, d))]
        finally:
            shutil.rmtree(d, ignore_errors=True)
        print(f"\nword designed: {n} files, {len(wrong)} wrong")
        self.assertEqual(wrong[:3], [])

    def test_a_template_keeps_its_own_look(self):
        import docx
        d = tempfile.mkdtemp()
        try:
            docx.Document().save(os.path.join(d, "Letter.docx"))
            made = maker.build({"type": "docx", "name": "x", "title": "Quote", "template": "Letter.docx", "design": {"theme": "nile"},
                                "blocks": [{"p": "hi"}]}, d, d)
            self.assertTrue(made["ok"], made)
            self.assertEqual(docx_read(made["path"])["tables"], [])  # no band
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_a_logo_that_is_not_a_picture_is_left_out(self):
        d = tempfile.mkdtemp()
        try:
            with open(os.path.join(d, "logo.png"), "wb") as f:
                f.write(b"<script>alert(1)</script>" * 10)
            self.assertIsNone(design.logo_file({"logo": "logo.png"}, d))
            self.assertIsNone(design.logo_file({"logo": "../../etc/passwd.png"}, d))
            from PIL import Image
            Image.new("RGB", (40, 20), "red").save(os.path.join(d, "ok.png"))
            self.assertEqual(design.logo_file({"logo": "ok.png"}, d)[1:], ((40, 20), "png"))
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_brand_name_stays_text_on_the_pdf_page(self):
        from pdf_html import html_doc
        lk = design.paper_look({"design": {"theme": "nile"}}, {"name": "<img src=x onerror=alert(1)> & Co", "contact": "<b>x</b>"})
        page = html_doc({"title": "Q <script>", "blocks": []}, [], False, lk)
        self.assertNotIn("<img src=x", page)
        self.assertNotIn("<script>", page)
        self.assertIn("&lt;img src=x onerror=alert(1)&gt; &amp; Co", page)
        self.assertIn("&lt;b&gt;x&lt;/b&gt;", page)


if __name__ == "__main__":
    unittest.main()
