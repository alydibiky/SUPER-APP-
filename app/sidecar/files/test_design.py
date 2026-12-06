"""DS1/DS4/DS5 generator (Ali's OK 2026-12-06): random decks → the real design engine → the saved file is
broken on purpose (or not) → the design check must say the right thing.
  clean    — a well-written deck: must PASS (score >= 85, no hard problem); a fail is a false alarm (a bug)
  missing  — one word taken out of the saved file: must be caught as "missing"
  chart    — one chart number changed in the saved file: must be caught as "chart_numbers"
  contrast — one text recoloured to almost its background: must be caught as "contrast"
  overlap  — one text moved onto another: must be caught as "overlap"
  margin   — one text moved to the slide's edge: must be caught as "margin"
  toolong  — a slide with far too much text: must be caught as "too_much_text"
HARD mode (half): extra spaces, line breaks, direction marks, Eastern digits, tatweel, emoji, Egyptian vs
formal Arabic, mixed Arabic/English, cut-off text, custom colours of any kind, long decks.

  python3 -I test_design.py run <from_seed> <n>          (all cores)
  python3 -m pytest -q test_design.py                     (2,500-case sample; DESIGN_N to change)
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
import design  # noqa: E402
import maker  # noqa: E402

BRANDS = ["XCMG", "Sany", "Hitachi", "Liebherr", "Demag", "Terex", "Zoomlion", "Grove"]
CLIENTS = ["Al-Sayer Group", "مجموعة الساير", "Kuwait Oil Co.", "شركة النيل للمقاولات", "Adrighem and Aldibiki"]
T_EN = ["Our crane fleet", "Why choose us", "How a job runs", "The quote", "Safety first", "Day rate or monthly", "Our numbers in 2026", "Next steps"]
T_AR = ["أسطول الونشات بتاعنا", "ليه تختارنا", "إزاي الشغل بيمشي", "عرض السعر", "السلامة أولاً", "يومي ولا شهري", "أرقامنا في ٢٠٢٦", "الخطوات الجاية"]
T_AR_F = ["أسطول الرافعات لدينا", "لماذا نحن", "مراحل تنفيذ العمل", "عرض السعر", "السلامة أولاً", "الإيجار اليومي أم الشهري"]
B_EN = ["Operator included", "Insurance on every job", "Cranes from 20 to 500 t", "Site visit before the lift", "Fuel included", "Valid for 14 days"]
B_AR = ["المشغل معانا", "تأمين على كل شغلانة", "ونشات من ٢٠ لـ ٥٠٠ طن", "زيارة الموقع قبل الرفع", "السولار علينا", "العرض ساري أسبوعين"]
STEPS_EN = ["Ask", "Quote", "Site visit", "Lift", "Invoice", "Follow up"]
STEPS_AR = ["السؤال", "عرض السعر", "زيارة الموقع", "الرفع", "الفاتورة", "المتابعة"]
EAST = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")


def hard_text(r: random.Random, t: str) -> str:
    k = r.randrange(9)
    if k == 0:
        return "  " + t.replace(" ", "   ") + " "
    if k == 1:
        return t.replace(" ", "\n", 1)
    if k == 2:
        return "‏" + t + "‏"
    if k == 3:
        return t.translate(EAST)
    if k == 4:
        return t.replace("ا", "ـا", 1)
    if k == 5:
        return t + " 🏗️"
    if k == 6:
        return t[: max(4, len(t) * 2 // 3)]
    return t


def gen_spec(seed: int, hard: bool) -> tuple[dict, str]:
    r = random.Random(seed)
    lang = r.choice(["en", "en", "ar", "ar", "mixed"])
    arf = r.random() < 0.4

    def pick(en, ar, arf_list=None):
        if lang == "en" or (lang == "mixed" and r.random() < 0.5):
            return r.choice(en)
        return r.choice(arf_list if arf and arf_list else ar)
    H = (lambda t: hard_text(r, t)) if hard else (lambda t: t)
    slides = []
    n = r.choice([3, 5, 6, 8, 10]) if not hard else r.choice([2, 4, 7, 12, 16])
    layouts = ["title"] + [r.choice(["big", "chart", "process", "three", "bullets", "table", "compare"]) for _ in range(n - 2)] + ["closing"]
    for i in range(1, len(layouts)):
        if layouts[i] == layouts[i - 1] and layouts[i] not in ("title", "closing"):
            layouts[i] = r.choice([x for x in ("big", "chart", "process", "three", "bullets", "table", "compare") if x != layouts[i - 1]])
    for lay in layouts:
        sl = {"layout": lay, "title": H(pick(T_EN, T_AR, T_AR_F))}
        if r.random() < 0.5:
            sl["kicker"] = H(r.choice(CLIENTS))
        if lay == "title":
            sl["sub"] = H(pick(["150 people · 8 brands · 20 to 500 tonnes"], ["١٥٠ موظف · ٨ ماركات · من ٢٠ لـ ٥٠٠ طن"]))
        elif lay == "big":
            days, rate, tr = r.choice([1, 3, 5, 7, 14]), r.choice([850, 1200, 2400, 15000]), r.choice([0, 150, 350])
            total = days * rate + tr
            cur = r.choice(["KWD", "EGP", "USD", "د.ك"])
            sl["big"] = f"{total:,.3f} {cur}" if cur in ("KWD", "د.ك") else f"{total:,} {cur}"
            sl["parts"] = [f"{rate:,} × {days} = {days * rate:,}"] + ([f"+ {pick(['transport'], ['نقل'])} {tr:,}"] if tr else [])
        elif lay == "chart":
            k = r.choice([2, 3, 5, 8])
            sl["chart"] = {"type": r.choice(["bar", "column", "line", "pie"]),
                           "rows": [[b, r.choice([1, 2, 3, 4, 5, 6, 12, 40, 250, 1200.5])] for b in r.sample(BRANDS, k)]}
        elif lay == "process":
            k = r.choice([3, 4, 5, 6])
            sl["steps"] = [H(x) for x in (STEPS_EN if lang == "en" else STEPS_AR)[:k]]
            sl["highlight"] = r.randrange(1, k + 1)
        elif lay == "three":
            k = r.choice([2, 3, 4])
            vals = [("150", "people", "موظف"), ("8", "brands", "ماركات"), ("20–500 t", "capacity", "الحمولة"), ("24/7", "service", "خدمة"), ("1987", "since", "من سنة")]
            sl["items"] = [{"value": v, "label": H(pick([en], [ar])), "icon": r.choice(design.ICONS + ["", "rocket"])} for v, en, ar in r.sample(vals, k)]
        elif lay == "bullets":
            sl["bullets"] = [H(pick(B_EN, B_AR)) for _ in range(r.choice([2, 3, 4]))]
            if r.random() < 0.5:
                sl["icon"] = r.choice(design.ICONS)
        elif lay == "table":
            rows = [[pick(["Item"], ["البند"]), pick(["Days"], ["الأيام"]), pick(["Rate"], ["السعر"]), r.choice(["KWD", "EGP", "USD"])]]
            k = r.choice([1, 2, 3, 5, 8])
            fmt = r.choice([None, "#,##0", "#,##0.000"])
            for j in range(k):
                cell = {"v": f"=B{j + 2}*C{j + 2}", "fmt": fmt} if fmt else f"=B{j + 2}*C{j + 2}"
                rows.append([H(pick(["LTM 1100 day rate", "Transport", "Operator"], ["إيجار يومي LTM 1100", "نقل الونش", "مشغل"])), r.choice([1, 2, 5, 10]), r.choice([350, 1200, 99.5]), cell])
            rows.append([pick(["Total"], ["الإجمالي"]), "", "", {"v": f"=SUM(D2:D{k + 1})", "fmt": fmt or "#,##0.00"}])
            sl["table"] = {"rows": rows}
        elif lay == "compare":
            sl["left"] = {"title": pick(["Day rate"], ["يومي"]), "bullets": [H(pick(B_EN, B_AR)) for _ in range(2)]}
            sl["right"] = {"title": pick(["Monthly"], ["شهري"]), "bullets": [H(pick(B_EN, B_AR)) for _ in range(2)]}
        elif lay == "closing":
            sl["sub"] = r.choice(["Adrighem and Aldibiki", "أدريجم والدبيكي", ""])
        slides.append(sl)
    # a deck written the way the AI is told: a chart, picture, table, big number or drawing on at least
    # half the slides (the design check sends any other deck back, which is right)
    def visual(sl, motif):
        lay = sl["layout"]
        return lay in ("big", "chart", "table", "process") or (lay in ("title", "closing") and motif != "none") \
            or (lay == "three" and any(it.get("icon") in design.ICONS for it in sl["items"])) or (lay == "bullets" and sl.get("icon") in design.ICONS)
    des_motif = r.choice(list(design.MOTIFS) + ["zebra"])
    eff = des_motif if des_motif in design.MOTIFS else None
    for sl in slides:
        if sum(visual(x, eff or "mobile") for x in slides) * 2 >= len(slides):
            break
        if sl["layout"] == "bullets":
            sl["icon"] = r.choice(design.ICONS)
        elif sl["layout"] == "three":
            sl["items"][0]["icon"] = r.choice(design.ICONS)
        elif sl["layout"] in ("title", "closing") and des_motif == "none":
            des_motif = "mobile"
            eff = "mobile"
    des = {"theme": r.choice(list(design.THEMES) + ["custom", "nonsense"]), "motif": des_motif}
    if hard and r.random() < 0.5:
        rnd = lambda: "#%06X" % r.randrange(0, 0xFFFFFF + 1)  # noqa: E731
        des["colors"] = {"bg": rnd(), "ink": rnd(), "accent": rnd(), "second": rnd()}
    spec = {"type": "pptx", "name": "case", "rtl": lang == "ar" or (lang == "mixed" and r.random() < 0.5), "design": des, "slides": slides}
    shape = f"{lang}-{des['theme']}-{'C' if 'colors' in des else 'c'}-n{min(n, 9) // 3}-{'H' if hard else 'n'}-{'r' if spec['rtl'] else 'l'}"
    return spec, shape


def break_file(path: str, kind: str, r: random.Random) -> str:
    """Change the SAVED deck the way a bug would. Returns what was changed ('' when nothing fits)."""
    from pptx import Presentation
    from pptx.dml.color import RGBColor
    prs = Presentation(path)
    slides = list(prs.slides)
    texts = [(si, sh) for si, s in enumerate(slides) for sh in s.shapes if (sh.name or "").startswith("text:") and sh.text_frame.text.strip()]
    what = ""
    if kind == "missing":
        import pages
        # the word must be nowhere else in the deck (text, tables, chart labels), or it isn't missing
        alltext = " ".join(sh.text_frame.text for _, sh in texts) + " " + " ".join(
            c.text for s in slides for sh in s.shapes if getattr(sh, "has_table", False) and sh.has_table for row in sh.table.rows for c in row.cells) + " " + " ".join(
            str(c) for s in slides for sh in s.shapes if getattr(sh, "has_chart", False) and sh.has_chart for c in sh.chart.plots[0].categories)
        for _ in range(40):
            si, sh = r.choice(texts)
            runs = [ru for p in sh.text_frame.paragraphs for ru in p.runs if ru.text.strip()]
            ru = r.choice(runs)
            words = [w for w in ru.text.split() if len(pages.letters(pages.norm(w))) >= 3 and not pages.NUM.fullmatch(pages.norm(w))]
            if words:
                w = r.choice(words)
                core = pages.letters(pages.norm(w)).lower()
                if pages.letters(pages.norm(alltext)).lower().count(core) == 1:
                    ru.text = ru.text.replace(w, "", 1)
                    what = w
                    break
    elif kind == "chart":
        charts = [sh for s in slides for sh in s.shapes if getattr(sh, "has_chart", False) and sh.has_chart]
        if charts:
            ch = r.choice(charts).chart
            from pptx.chart.data import CategoryChartData
            cats = list(ch.plots[0].categories)
            vals = list(ch.plots[0].series[0].values)
            j = r.randrange(len(vals))
            vals[j] = vals[j] + r.choice([1, 10, 0.5])
            d = CategoryChartData()
            d.categories = cats
            d.add_series(ch.plots[0].series[0].name, vals)
            ch.replace_data(d)
            what = f"value {j + 1}"
    elif kind == "contrast":
        si, sh = r.choice(texts)
        bg = str(slides[si].background.fill.fore_color.rgb)
        under = [u for u in slides[si].shapes if (u.name or "").startswith("panel:") and design_check_inside(sh, u)]
        ground = str(under[-1].fill.fore_color.rgb) if under else bg
        near = design._mix(ground, "FFFFFF" if design.luminance(ground) < 0.5 else "000000", 0.12)
        for p in sh.text_frame.paragraphs:
            for ru in p.runs:
                ru.font.color.rgb = RGBColor.from_string(near)
        what = sh.name
    elif kind == "overlap":
        if len(texts) >= 2:
            for _ in range(30):
                (sa, a), (sb, b) = r.sample(texts, 2)
                if sa == sb and not ((a.name or "").startswith("text:part") and (b.name or "").startswith("text:part")):
                    a.left, a.top = b.left + b.width // 4, b.top + b.height // 4
                    what = f"{a.name} onto {b.name}"
                    break
    elif kind == "margin":
        si, sh = r.choice(texts)
        if r.random() < 0.5:
            sh.left = int(0.1 * 914400)
        else:
            sh.top = prs.slide_height - sh.height - int(0.05 * 914400)
        what = sh.name
    if what:
        prs.save(path)
    return what


def design_check_inside(sh, under) -> bool:
    cx, cy = sh.left + sh.width / 2, sh.top + sh.height / 2
    return under.left <= cx <= under.left + under.width and under.top <= cy <= under.top + under.height


EXPECT = {"missing": "missing", "chart": "chart_numbers", "contrast": "contrast", "overlap": "overlap", "margin": "margin", "toolong": "too_many_words"}


def one(seed: int) -> dict:
    hard = seed % 2 == 1
    spec, shape = gen_spec(seed, hard)
    r = random.Random(seed * 7 + 5)
    kind = "clean" if seed % 3 else r.choice(list(EXPECT))
    if kind == "toolong":
        i = r.randrange(1, len(spec["slides"]))
        spec["slides"][i] = {"layout": "bullets", "title": spec["slides"][i].get("title") or "x",
                             "bullets": [" ".join(r.choice(B_EN + B_AR).split() * 6) for _ in range(r.choice([5, 6, 7, 8]))]}
    d = tempfile.mkdtemp()
    try:
        s2 = json.loads(json.dumps(spec))
        made = maker.build(s2, d)
        if not made.get("ok"):
            return {"seed": seed, "kind": kind, "shape": shape, "error": made}
        res = made["design"]
        what = ""
        if kind not in ("clean", "toolong"):
            what = break_file(made["path"], kind, r)
            if not what:
                kind = "clean"
            else:
                import design_check
                expect = [t for t in maker.all_texts(s2) if not maker.is_formula(t)] + [str(x) for x in s2.get("_cells") or []]
                res = design_check.check_deck(made["path"], expect, s2["_design"]["charts"])
        whats = {p["what"] for p in res["problems"]}
        out = {"seed": seed, "kind": kind, "shape": shape, "score": res["score"], "pass": res["pass"], "whats": sorted(whats), "what": what}
        if kind == "clean":
            out["ok"] = bool(res["pass"])
        elif kind == "margin":
            out["ok"] = "margin" in whats  # a small thing: scored and listed on the card, not always sent back
        else:
            out["ok"] = EXPECT[kind] in whats and not res["pass"]
        return out
    finally:
        shutil.rmtree(d, ignore_errors=True)


def run(start: int, n: int) -> dict:
    with Pool(os.cpu_count() or 4) as pool:
        rows = pool.map(one, range(start, start + n), chunksize=20)
    rep = {"n": n, "errors": [x for x in rows if "error" in x][:5], "shapes": len({x["shape"] for x in rows})}
    for k in ["clean"] + list(EXPECT):
        sel = [x for x in rows if x.get("kind") == k and "error" not in x]
        rep[k] = {"cases": len(sel), "wrong": len([x for x in sel if not x["ok"]]),
                  "examples": [(x["seed"], x["score"], x["whats"][:4], x["what"][:30]) for x in sel if not x["ok"]][:4]}
    scores = [x["score"] for x in rows if x.get("kind") == "clean" and "score" in x]
    rep["clean_score_avg"] = round(sum(scores) / max(len(scores), 1), 1)
    rep["clean_score_min"] = min(scores) if scores else None
    return rep


class BrandKit(unittest.TestCase):
    """DS2: the brand kit saved by the app reaches every designed deck; the AI can't change it."""

    def test_logo_fonts_and_colours(self):
        from PIL import Image
        from pptx import Presentation
        d = tempfile.mkdtemp()
        try:
            bd = os.path.join(d, "brand")
            os.makedirs(bd)
            Image.new("RGB", (400, 100), (11, 42, 46)).save(os.path.join(bd, "logo.png"))
            with open(os.path.join(bd, "brand.json"), "w", encoding="utf-8") as h:
                json.dump({"name": "Adrighem and Aldibiki", "contact": "+965 0000 0000", "logo": "logo.png",
                           "colors": {"bg": "FFFFFF", "accent": "C2410C"}, "head_font": "Georgia", "body_font": "Calibri"}, h)
            spec = {"type": "pptx", "name": "Kit", "design": {"theme": "brand", "head_font": "Segoe UI Black"},
                    "slides": [{"layout": "title", "title": "Our crane fleet", "sub": "150 people"},
                               {"layout": "closing", "title": "Thank you"}]}
            made = design.build_deck(spec, os.path.join(d, "k.pptx"), lambda i, rows: [], bd)
            self.assertEqual(made["brief"]["fonts"], ["Georgia", "Calibri"], "the brand kit's fonts win over the AI's")
            prs = Presentation(os.path.join(d, "k.pptx"))
            names = [sh.name for sl in prs.slides for sh in sl.shapes]
            self.assertIn("deco:logo", names)
            self.assertEqual(str(prs.slides[0].background.fill.fore_color.rgb), "FFFFFF")
            # the closing slide uses the brand's contact line when the AI gave none
            self.assertIn("+965 0000 0000", " ".join(sh.text_frame.text for sh in prs.slides[1].shapes if sh.has_text_frame))
            # a file that is not a picture is never put in, and never crashes the deck
            with open(os.path.join(bd, "logo.png"), "wb") as h:
                h.write(b"not a picture")
            design.build_deck(spec, os.path.join(d, "k2.pptx"), lambda i, rows: [], bd)
            self.assertNotIn("deco:logo", [sh.name for sl in Presentation(os.path.join(d, "k2.pptx")).slides for sh in sl.shapes])
        finally:
            shutil.rmtree(d, ignore_errors=True)


class LongTable(unittest.TestCase):
    def test_a_long_table_stays_inside_the_margin(self):
        # DS-M found it: a 10-row table ended 0.1 in past the bottom margin (its 0.1 in gap wasn't counted)
        d = tempfile.mkdtemp()
        try:
            rows = [["Crane", "Days", "Rate"]] + [[f"LTM {1000 + k}", 5, 1200] for k in range(9)]
            spec = {"type": "pptx", "name": "t", "slides": [{"layout": "title", "title": "Fleet"}, {"layout": "table", "title": "Rates", "table": {"rows": rows}}]}
            made = maker.build(spec, d)
            self.assertNotIn("margin", [p["what"] for p in made["design"]["problems"]])
        finally:
            shutil.rmtree(d, ignore_errors=True)


class DesignGenerator(unittest.TestCase):
    def test_sample(self):
        n = int(os.environ.get("DESIGN_N", "2500"))
        rep = run(800_000, n)
        print("\ndesign generator:", json.dumps({k: (v if not isinstance(v, dict) else {kk: vv for kk, vv in v.items() if kk != "examples"}) for k, v in rep.items()}, ensure_ascii=False))
        self.assertEqual(rep["errors"], [])
        for k in ["clean"] + list(EXPECT):
            self.assertEqual(rep[k]["examples"], [], k)


if __name__ == "__main__":
    if len(sys.argv) >= 4 and sys.argv[1] == "run":
        print(json.dumps(run(int(sys.argv[2]), int(sys.argv[3])), ensure_ascii=False, indent=1))
    else:
        unittest.main()
