"""DS5 (Ali's OK 2026-12-06): the design check, an art director in code.

It reads the SAVED PowerPoint back (not the AI's plan) and scores it out of 100:
  fit 25       every text fits its box at its size (fit.py, measured a little wide)
  words 15     at most 40 words on a slide (tables and chart labels not counted)
  contrast 15  every text against what is really behind it: 4.5 : 1, big text 3 : 1
  fonts 10     at most 2 fonts in the deck (plus Segoe UI only where there is Arabic)
  margins 10   nothing but decoration within 5 % of the slide's width from an edge
  variety 10   no slide looks the same as the one before it
  visuals 15   a chart, picture, table or big number on at least half the slides
Every word and number the AI wrote must be in the file, and every chart must hold the AI's numbers:
those are hard problems, like the PDF page check. Under PASS (85), or any hard problem, the deck goes back
to the AI with the list, within the same 3 tries.
"""
from __future__ import annotations

import re

from design import ARABIC, contrast
from fit import fits_at

PASS = 85
# these always go back to the AI, whatever the score: a reader would see them at once
HARD = {"missing", "chart_numbers", "overlap", "too_much_text", "contrast", "too_many", "chart_not_number", "chart_empty", "table_too_long", "too_many_words"}
WEIGHTS = {"fit": 25, "words": 15, "contrast": 15, "fonts": 10, "margins": 10, "variety": 10, "visuals": 15}
MAX_WORDS = 40
EMU = 914400


def _rgb(fill) -> str | None:
    try:
        if fill.type == 1:  # solid
            return str(fill.fore_color.rgb)
    except Exception:  # noqa: BLE001 — no colour set
        return None
    return None


def _box(sh):
    return (sh.left / EMU, sh.top / EMU, (sh.left + sh.width) / EMU, (sh.top + sh.height) / EMU)


def _inside(p, b):
    return b[0] <= p[0] <= b[2] and b[1] <= p[1] <= b[3]


def _overlap(a, b) -> bool:
    eps = 0.02
    return a[0] < b[2] - eps and b[0] < a[2] - eps and a[1] < b[3] - eps and b[1] < a[3] - eps


def _kind(sh) -> str:
    n = sh.name or ""
    if n.startswith("deco:"):
        return "deco"
    if n.startswith(("panel:", "rule:")):
        return "ground"
    if getattr(sh, "has_chart", False) and sh.has_chart:
        return "chart"
    if getattr(sh, "has_table", False) and sh.has_table:
        return "table"
    if sh.shape_type == 13:
        return "picture"
    if sh.has_text_frame and sh.text_frame.text.strip():
        return "text"
    return "other"


def check_deck(path: str, expected: list, charts: list) -> dict:
    from pptx import Presentation
    import pages
    prs = Presentation(path)
    sw, sh_ = prs.slide_width / EMU, prs.slide_height / EMU
    edge = 0.05 * sw
    problems, lines = [], []
    fonts, has_arabic = set(), False
    per = {k: [] for k in ("fit", "words", "contrast", "margins", "variety", "visuals")}
    prev_sig = None
    read_charts = []
    for si, slide in enumerate(prs.slides, 1):
        bg = _rgb(slide.background.fill) or "FFFFFF"
        shapes = list(slide.shapes)
        ok = {k: True for k in per}
        words, visual = 0, False
        sig = []
        content = []
        for z, sh in enumerate(shapes):
            k = _kind(sh)
            # a layout is known by its parts (title, kicker, bullets, chart…), not by how many texts it has
            sig.append(re.sub(r"\d+#?$", "", sh.name or k) if k != "deco" else "")
            if (sh.name or "").startswith("rule:step"):
                visual = True  # a drawn process is a picture too
            if k in ("deco", "other"):
                continue
            b = _box(sh)
            if k != "ground":
                if b[0] < edge - 1e-3 or b[1] < edge - 1e-3 or b[2] > sw - edge + 1e-3 or b[3] > sh_ - edge + 1e-3:
                    ok["margins"] = False
                    problems.append({"slide": si, "what": "margin", "detail": (sh.name or k)[:40]})
                content.append((k, b, sh.name or k))
            if k == "chart":
                visual = True
                try:
                    plot = sh.chart.plots[0]
                    read_charts.append({"slide": si, "values": [float(v) for v in plot.series[0].values], "cats": [str(c) for c in plot.categories]})
                    lines += [str(c) for c in plot.categories]
                except Exception:  # noqa: BLE001
                    read_charts.append({"slide": si, "values": [], "cats": []})
            elif k == "picture":
                visual = True
            elif k == "table":
                visual = True
                for row in sh.table.rows:
                    lines.append("  ".join(c.text for c in row.cells))
                    for c in row.cells:
                        for p in c.text_frame.paragraphs:
                            for r in p.runs:
                                if r.font.name:
                                    fonts.add(r.font.name)
                                if ARABIC.search(r.text):
                                    has_arabic = True
                                col = str(r.font.color.rgb) if r.font.color and r.font.color.type is not None else None
                                ground = _rgb(c.fill) or bg
                                size = r.font.size.pt if r.font.size else 18
                                if col and contrast(col, ground) < (3 if size >= 24 else 4.5):
                                    ok["contrast"] = False
                                    problems.append({"slide": si, "what": "contrast", "detail": f"table text {contrast(col, ground):.1f} : 1"})
            elif k == "text":
                tf = sh.text_frame
                paras = [p.text for p in tf.paragraphs]
                lines += paras
                txt = " ".join(paras)
                words += len(txt.split())
                runs = [r for p in tf.paragraphs for r in p.runs if r.text.strip()]
                size = max((r.font.size.pt for r in runs if r.font.size), default=18)
                bold = any(r.font.bold for r in runs)
                if size >= 60:
                    visual = True
                head = (sh.name or "").startswith("text:")
                if not fits_at(paras, b[2] - b[0], b[3] - b[1], size, bold or "title" in (sh.name or "")):
                    ok["fit"] = False
                    problems.append({"slide": si, "what": "too_much_text", "detail": (sh.name or "text")[5:] if head else "text"})
                # what is really behind this text: the topmost filled shape under its middle, or the slide
                mid = ((b[0] + b[2]) / 2, (b[1] + b[3]) / 2)
                ground = bg
                for under in shapes[:z]:
                    if _kind(under) in ("ground", "other") and _inside(mid, _box(under)):
                        ground = _rgb(under.fill) or ground
                for r in runs:
                    if r.font.name:
                        fonts.add(r.font.name)
                    if ARABIC.search(r.text):
                        has_arabic = True
                    col = str(r.font.color.rgb) if r.font.color and r.font.color.type is not None else "000000"
                    rs = r.font.size.pt if r.font.size else size
                    need = 3 if rs >= 24 or (r.font.bold and rs >= 18.66) else 4.5
                    if contrast(col, ground) < need:
                        ok["contrast"] = False
                        problems.append({"slide": si, "what": "contrast", "detail": f"{(sh.name or 'text')[5:]} {contrast(col, ground):.1f} : 1 (needs {need})"})
                        break
        # things may touch their own panel, but two texts, or a text and a chart or picture, must not overlap
        for a in range(len(content)):
            for c in range(a + 1, len(content)):
                ka, ba, na = content[a]
                kc, bc, nc = content[c]
                if "ground" in (ka, kc):
                    continue
                if _overlap(ba, bc):
                    ok["fit"] = False
                    problems.append({"slide": si, "what": "overlap", "detail": f"{na[:24]} / {nc[:24]}"})
        if words > MAX_WORDS:
            ok["words"] = False
            problems.append({"slide": si, "what": "too_many_words", "detail": f"{words} words (at most {MAX_WORDS})"})
            problems[-1]["hard"] = True  # over the 40-word rule: back to the AI to split or cut (10k run, 2026-12-06)
        s = tuple(sorted(set(x for x in sig if x)))
        if prev_sig is not None and s == prev_sig:
            ok["variety"] = False
            problems.append({"slide": si, "what": "same_layout", "detail": "looks like the slide before"})
        prev_sig = s
        ok["visuals"] = visual
        for k in per:
            per[k].append(ok[k])
    n = max(len(per["fit"]), 1)
    share = {k: (sum(v) / n if v else 1.0) for k, v in per.items()}
    share["visuals"] = min(1.0, share["visuals"] / 0.5)
    font_names = sorted(fonts)  # the Latin fonts; Arabic letters use the separate Arabic slot (Segoe UI)
    nfonts = len(font_names)
    share["fonts"] = 1.0 if nfonts <= 2 else 0.0
    if nfonts > 2:
        problems.append({"slide": 0, "what": "fonts", "detail": ", ".join(font_names)[:80]})
    score = round(sum(WEIGHTS[k] * share[k] for k in WEIGHTS))
    hard = []
    for m in pages.missing_words(expected, lines)[:30]:
        hard.append({"slide": 0, "what": "missing", "detail": m, "hard": True})
    for want, got in zip(charts, read_charts):
        if [round(v, 6) for v in want["values"]] != [round(v, 6) for v in got["values"]]:
            hard.append({"slide": want["slide"], "what": "chart_numbers", "detail": "the chart does not hold the numbers written", "hard": True})
    for p in problems:
        if p["what"] in HARD:
            p["hard"] = True
    hard += [p for p in problems if p.get("hard")]
    problems = [p for p in problems if not p.get("hard")]
    checks = [{"name": k, "ok": share[k] >= 0.999, "points": round(WEIGHTS[k] * share[k], 1), "of": WEIGHTS[k]} for k in WEIGHTS]
    return {"score": score, "pass": score >= PASS and not hard, "checks": checks,
            "problems": hard + problems[:40], "hard": len(hard), "slides": len(per["fit"]), "fonts": font_names}

