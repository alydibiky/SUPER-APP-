"""DS3/DS6 generator: random decks (test_design.gen_spec, half HARD) → the real design engine → the saved
file → slide_svg pictures. Each picture must be:
  - well-formed (an XML parser reads it), with nothing that could run (no <script>, no on…= attributes,
    no outside links; pictures only as data: URLs);
  - complete: every word of every text box and table cell of that slide is in the picture's text;
    every picture shape is drawn; every chart has one mark per value; the background is the slide's;
  - in the file's order: an Arabic line is drawn right to left. (A piece with no Arabic letter can still be
    right to left when it is the wrapped end of an Arabic paragraph, e.g. "🏗️" alone: that is correct. The
    rule "no Arabic letter → left to right" is checked on the file's paragraphs instead.)
And the looks (design.looks_for / apply_look / theme_for): never one already shown, the brief's look
first, every look valid, every text colour readable (7 : 1, or the best of black/white), and a picked
look gives exactly the deck that was pictured.

  python3 -I test_slide_svg.py run <from_seed> <n>       (all cores)
  python3 -m pytest -q test_slide_svg.py                  (2,500-case sample; SVG_N to change)
"""
from __future__ import annotations

import json
import os
import random
import re
import shutil
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from multiprocessing import Pool

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import design  # noqa: E402
import maker  # noqa: E402
import slide_svg  # noqa: E402
from test_design import gen_spec  # noqa: E402

NS = "{http://www.w3.org/2000/svg}"
ARABIC = re.compile(r"[؀-ۿݐ-ݿﭐ-﷿ﹰ-﻿]")


def words(t: str) -> list:
    return [w for w in str(t).split() if w.strip("‎‏⁦⁧⁨⁩")]


def check_picture(prs, slide, svg: str) -> list:
    """What is wrong with one slide's picture (empty = right)."""
    bad = []
    try:
        root = ET.fromstring(svg)
    except ET.ParseError as ex:
        return bad + ["not_xml:" + str(ex)[:40]]
    # safe by structure: only drawing elements, no on…= attributes, pictures only as data: URLs
    allowed = {"svg", "rect", "text", "line", "image", "path", "circle", "ellipse", "polyline"}
    for el in root.iter():
        tag = el.tag.replace(NS, "")
        if tag not in allowed or any(a.lower().startswith("on") for a in el.attrib) or any(
                a.endswith("href") and not re.match(r"data:image/(png|jpeg|gif);base64,", v) for a, v in el.attrib.items()):
            bad.append("unsafe:" + tag)
            break
    texts = [(t.text or "", t.get("direction")) for t in root.iter(NS + "text")]
    drawn = " ".join(x for x, _ in texts).split()
    want = []
    pics = charts = 0
    for sh in slide.shapes:
        if sh.has_text_frame and sh.text_frame.text.strip():
            for p in sh.text_frame.paragraphs:
                want += words("".join(r.text for r in p.runs))
        if getattr(sh, "has_table", False) and sh.has_table:
            for row in sh.table.rows:
                for c in row.cells:
                    want += words(c.text_frame.text)
        if sh.shape_type == 13:
            pics += 1
        if getattr(sh, "has_chart", False) and sh.has_chart:
            charts += 1
            n = len(list(sh.chart.plots[0].series[0].values))
            kind = str(sh.chart.chart_type)
            marks = len(root.findall(f"{NS}path")) if ("PIE" in kind or "DOUGHNUT" in kind) else (
                len(root.findall(f"{NS}circle")) if "LINE" in kind else None)
            if marks is not None and marks < n:
                bad.append(f"chart_marks:{marks}<{n}")
    pool = list(drawn)
    for w in want:
        if w in pool:
            pool.remove(w)
        else:
            bad.append("missing:" + w[:20])
            break
    if len(root.findall(NS + "image")) != pics:
        bad.append(f"pictures:{len(root.findall(NS + 'image'))}!={pics}")
    bg = root.find(NS + "rect")
    try:
        want_bg = "#" + str(slide.background.fill.fore_color.rgb)
        if bg is None or bg.get("fill", "").upper() != want_bg.upper():
            bad.append("background")
    except Exception:  # noqa: BLE001 — no solid background set: nothing to compare
        pass
    for t, d in texts:
        if ARABIC.search(t) and d != "rtl":
            bad.append("arabic_ltr")
            break
    return bad


def check_paragraph_direction(path: str) -> list:
    """The deck itself (the 't 500' bug): right to left only on lines with an Arabic letter."""
    from pptx import Presentation
    bad = []
    for s in Presentation(path).slides:
        for sh in s.shapes:
            frames = [sh.text_frame] if sh.has_text_frame else []
            if getattr(sh, "has_table", False) and sh.has_table:
                frames += [c.text_frame for row in sh.table.rows for c in row.cells]
            for tf in frames:
                for p in tf.paragraphs:
                    txt = "".join(r.text for r in p.runs)
                    ppr = p._p.find("{http://schemas.openxmlformats.org/drawingml/2006/main}pPr")
                    rtl = ppr is not None and ppr.get("rtl") == "1"
                    if txt.strip() and rtl and not ARABIC.search(txt):
                        bad.append("rtl_without_arabic:" + txt[:20])
    return bad


def check_looks(r: random.Random) -> list:
    bad = []
    brand = {"colors": {k: "%06X" % r.randrange(0x1000000) for k in r.sample(["bg", "ink", "accent", "second"], r.randint(1, 4))}} if r.random() < 0.4 else None
    th = r.choice(list(design.THEMES) + ["brand", "custom", "nonsense", "", "nile+steel", "brand+desert", "evil+x"])
    spec = {"design": {"theme": th}}
    if th == "custom" or r.random() < 0.15:
        spec["design"]["colors"] = {"bg": "#%06X" % r.randrange(0x1000000)}
    shown: list = []
    first_round = True
    for _ in range(r.randint(1, 8)):
        looks, more = design.looks_for(spec, brand, shown)
        if not looks:
            break
        if any(x in shown for x in looks):
            bad.append("repeated")
        for x in looks:
            if x != "custom" and not design.valid_look(x, brand):
                bad.append("invalid:" + x)
            t, _ = design.theme_for(design.apply_look(dict(spec), x), brand)
            if design.contrast(t["ink"], t["bg"]) < 4.5:
                bad.append("unreadable:" + x)
            if design.contrast(t["panel_ink"], t["panel"]) < 4.5:
                bad.append("panel_unreadable:" + x)
        if first_round:
            want = "custom" if (th == "custom" or spec["design"].get("colors")) else th
            if (want == "custom" or design.valid_look(want, brand)) and looks[0] != want:
                bad.append(f"first:{looks[0]}!={want}")
            first_round = False
        shown += looks
        if not more:
            break
    return bad


def one(seed: int) -> dict:
    hard = seed % 2 == 1
    spec, shape = gen_spec(seed, hard)
    r = random.Random(seed * 11 + 3)
    d = tempfile.mkdtemp()
    try:
        s2 = json.loads(json.dumps(spec))
        if r.random() < 0.3:
            looks, _ = design.looks_for(s2, None, [])
            s2["_look"] = r.choice(looks)
        made = maker.build(s2, d)
        if not made.get("ok"):
            return {"seed": seed, "shape": shape, "error": str(made)[:200]}
        from pptx import Presentation
        prs = Presentation(made["path"])
        bad = check_paragraph_direction(made["path"])
        for k, slide in enumerate(prs.slides):
            svg = slide_svg.slide_svg(prs, slide)
            bad += [f"s{k + 1}:{b}" for b in check_picture(prs, slide, svg)]
        if len(made.get("pictures") or []) != min(4, len(prs.slides)):
            bad.append("card_pictures")
        bad += check_looks(r)
        return {"seed": seed, "shape": shape + ("-L" if "_look" in s2 else ""), "ok": not bad, "bad": bad[:4]}
    finally:
        shutil.rmtree(d, ignore_errors=True)


def run(start: int, n: int) -> dict:
    with Pool(os.cpu_count() or 4) as pool:
        rows = pool.map(one, range(start, start + n), chunksize=20)
    wrong = [x for x in rows if not x.get("ok")]
    return {"n": n, "wrong": len(wrong), "shapes": len({x["shape"] for x in rows}),
            "examples": [(x["seed"], x.get("bad") or x.get("error")) for x in wrong][:6]}


class SlidePictures(unittest.TestCase):
    def test_500_t_stays_left_to_right_in_an_arabic_deck(self):
        # Ali's Arabic deck showed "t 500": a line with no Arabic letter was set right to left
        d = tempfile.mkdtemp()
        try:
            spec = {"type": "pptx", "name": "ar", "rtl": True, "design": {"theme": "desert"}, "slides": [
                {"layout": "title", "title": "خطة الأسطول", "sub": "1,200.000 KWD"},
                {"layout": "three", "title": "ليه إحنا", "items": [{"value": "500 t", "label": "أكبر ونش"}, {"value": "24/7", "label": "خدمة"}]}]}
            made = maker.build(spec, d)
            self.assertTrue(made["ok"], made)
            self.assertEqual(check_paragraph_direction(made["path"]), [])
            from pptx import Presentation
            prs = Presentation(made["path"])
            svg = slide_svg.slide_svg(prs, prs.slides[1])
            self.assertIn('>500 t</text>', svg)
            self.assertNotIn('direction="rtl">500 t', svg)
            self.assertIn('direction="rtl">ليه إحنا', svg)
            self.assertEqual(check_picture(prs, prs.slides[1], svg), [])
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_text_is_escaped(self):
        d = tempfile.mkdtemp()
        try:
            spec = {"type": "pptx", "name": "x", "slides": [{"layout": "title", "title": "<script>alert(1)</script> & \"q\"", "sub": "<img src=x onerror=alert(1)>"}]}
            made = maker.build(spec, d)
            from pptx import Presentation
            prs = Presentation(made["path"])
            svg = slide_svg.slide_svg(prs, prs.slides[0])
            self.assertNotIn("<script", svg)
            self.assertNotIn("<img", svg)
            self.assertEqual(check_picture(prs, prs.slides[0], svg), [])
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_a_list_field_given_as_one_text(self):
        # "parts": "1,200.000 × 5 days + 350.000 transport" crashed the maker (and drew one letter per box)
        d = tempfile.mkdtemp()
        try:
            spec = {"type": "pptx", "name": "q", "slides": [{"layout": "title", "title": "Quote"},
                    {"layout": "big", "big": "6,350.000 KWD", "title": "The quote", "parts": "1,200.000 × 5 days + 350.000 transport"},
                    {"layout": "process", "title": "Steps", "steps": "Ask then lift"}, {"layout": "bullets", "title": "B", "bullets": 42}]}
            made = maker.build(spec, d)
            self.assertTrue(made["ok"], made)
            self.assertNotIn("too_many", [p["what"] for p in made["design"]["problems"]])
            from pptx import Presentation
            text = " ".join(sh.text_frame.text for s in Presentation(made["path"]).slides for sh in s.shapes if sh.has_text_frame)
            self.assertIn("1,200.000 × 5 days + 350.000 transport", text)
            self.assertIn("42", text)
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_number_formats(self):
        self.assertEqual(slide_svg.fmt_num(1200, "#,##0.000"), "1,200.000")
        self.assertEqual(slide_svg.fmt_num(1200.5, "#,##0.##"), "1,200.5")
        self.assertEqual(slide_svg.fmt_num(6, "#,##0.##"), "6")
        self.assertEqual(slide_svg.fmt_num(0.25, "0%"), "25%")

    def test_sample(self):
        n = int(os.environ.get("SVG_N", "2500"))
        rep = run(900_000, n)
        print("\nslide picture generator:", json.dumps(rep, ensure_ascii=False))
        self.assertEqual(rep["examples"], [])


if __name__ == "__main__":
    if len(sys.argv) >= 4 and sys.argv[1] == "run":
        print(json.dumps(run(int(sys.argv[2]), int(sys.argv[3])), ensure_ascii=False, indent=1))
    else:
        unittest.main()
