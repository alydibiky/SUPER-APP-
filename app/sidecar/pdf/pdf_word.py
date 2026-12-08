"""PDF → Word with the layout kept (Ali's picks C3 + C4, 2026-12-07: "Most important thing is that the layout and
format is the same").

How a page is rebuilt (layout first):
  1. The page's drawing WITHOUT its text (lines, boxes, fills, logos, photos) becomes one picture behind the text, the
     size of the page: everything that is not text looks exactly as in the PDF.
  2. Every line of text becomes a real, editable Word line at the same place: same font, size, bold, colour, and the
     same left edge (right edge for Arabic), at the same height (exact line spacing + space before). Words far apart on
     a line (a table row, two columns) are placed with tab stops at their own places.
  3. Check, page by page (C3): the Word file is turned into pages by LibreOffice (files/office_pages.py) and read back
     like the PDF. Every line must be on the same page, at the same height (± 2 pt), with the same words. A line that
     came out wider or narrower (the font on this computer is not the PDF's) is scaled to the PDF's width, and the page
     is shifted if it sits too high or low; then checked again (up to 3 rounds).
  4. Tables (C4): rows of tab-separated cells that line up become an Excel sheet (tables_xlsx), with a total row
     written as =SUM(...) when the numbers above add up to it (checked by code), and a × b = c columns as formulas.

Reuses library.pdf_page_text (reading order, Arabic right to left). Libraries already in the app: pypdfium2
(Apache-2.0 / BSD-3), python-docx (MIT), openpyxl (MIT), Pillow (MIT-CMU). LibreOffice (MPL-2.0) is only RUN, as a
separate program, to check, like office_pages.py does. Nothing leaves the computer.
"""
from __future__ import annotations

import ctypes
import io
import os
import functools
import re
import shutil
import sys
import tempfile
import unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
for _p in (os.path.join(HERE, "..", "library"), os.path.join(HERE, "..", "files")):
    if _p not in sys.path:
        sys.path.insert(0, _p)

GAP_EM = 1.0         # words further apart than 1 × the font size are separate cells / columns (tab stops)
BG_SCALE = 200 / 72  # the background picture at 200 dpi
LINE = 1.2           # exact line height = 1.2 × font size
TOL_Y = 2.0          # points: a line may sit at most this far from its place in the PDF
TOL_W = 0.02         # a line's width may differ by 2 % before it is scaled
ROUNDS = 3


# ---------------------------------------------------------------- reading the PDF
def _font_info(tp, k: int) -> tuple:
    import pypdfium2.raw as pr
    buf = ctypes.create_string_buffer(256)
    flags = ctypes.c_int(0)
    n = pr.FPDFText_GetFontInfo(tp.raw, k, buf, 256, ctypes.byref(flags))
    name = buf.raw[: max(0, n - 1)].decode("utf-8", "replace") if n else ""
    return name, flags.value


def _size(tp, k: int) -> float:
    """The letter's size as printed: the font size times the scale it is drawn with (a browser's PDF draws 11 pt text
    as a 14.66 font scaled by 0.75)."""
    import math
    import pypdfium2.raw as pr
    fs = pr.FPDFText_GetFontSize(tp.raw, k)
    m = pr.FS_MATRIX()
    if pr.FPDFText_GetMatrix(tp.raw, k, ctypes.byref(m)):
        sc = math.sqrt(abs(m.a * m.d - m.b * m.c))
        if 0.05 < sc < 20:
            return fs * sc
    return fs


_STYLE = re.compile(r"(Bold|Italic|Oblique|Regular)+$")  # only these: "Arial Black", "Segoe UI Light" are families


@functools.lru_cache(maxsize=1)
def _installed() -> dict:
    """The font families this computer has, keyed without spaces or case ("freeserif" → "FreeSerif"). From fontconfig
    where it exists (Linux); on Windows the fonts folder's names are read by LibreOffice itself, so the plain guess
    is kept there (an empty map)."""
    import subprocess
    try:
        out = subprocess.run(["fc-list", ":", "family"], capture_output=True, text=True, timeout=20).stdout
    except (OSError, subprocess.SubprocessError):
        return {}
    fams = {}
    for line in out.splitlines():
        for f in line.split(","):
            f = f.strip()
            if f:
                fams.setdefault(f.replace(" ", "").lower(), f)
    return fams


def font_family(name: str) -> str:
    """'AAAAAA+IBMPlexSans-Bold' → 'IBM Plex Sans'; 'ArialMT' → 'Arial'; 'TimesNewRomanPS-BoldMT' → 'Times New Roman';
    'DAAAAA+FreeSerifBold' → 'FreeSerif' (the style is not part of the name, and the family is spelled the way this
    computer has it: asking for "Free Serif" got a stand-in font, 6 % wider)."""
    n = name.split("+", 1)[-1]
    n = re.split(r"[-,]", n)[0]
    n = re.sub(r"(PSMT|MT|PS)$", "", n)
    have = _installed().get(n.replace(" ", "").lower())  # the whole name first ("ArialBlack" is a family)
    if not have:
        n = _STYLE.sub("", n) or n
        have = _installed().get(n.replace(" ", "").lower())
    if have:
        return have
    n = re.sub(r"(?<=[a-z])(?=[A-Z])", " ", n)
    n = re.sub(r"(?<=[A-Z])(?=[A-Z][a-z])", " ", n)
    return n.strip() or "Arial"


def _arabic(s: str) -> bool:
    return any("؀" <= c <= "ۿ" or "ﭐ" <= c <= "﻿" for c in s)


def read_page(page) -> dict:
    """{"w", "h", "lines": [{text, rtl, x0, x1, base (from the top), size, bold, italic, font, color, segs}]}.
    segs: the line cut where words are far apart: [{text, x0, x1, rtl}] left to right on the page."""
    import pypdfium2.raw as pr
    from library import pdf_page_text
    w, h = page.get_size()
    tp = page.get_textpage()
    try:
        text, idx = pdf_page_text(tp)
        lines = []
        pos = 0
        for ln in text.split("\n"):
            a, b = pos, pos + len(ln)
            pos = b + 1
            ks = [idx[i] for i in range(a, b) if idx[i] >= 0 and not text[i].isspace()]
            if not ks:
                continue
            boxes = {k: tp.get_charbox(k, loose=False) for k in ks}
            sizes = sorted(round(_size(tp, k), 2) for k in ks)
            size = sizes[len(sizes) // 2]
            origins = []
            for k in ks:
                x, y = ctypes.c_double(), ctypes.c_double()
                if pr.FPDFText_GetCharOrigin(tp.raw, k, ctypes.byref(x), ctypes.byref(y)):
                    origins.append(y.value)
            origins.sort()
            base = h - (origins[len(origins) // 2] if origins else min(bx[1] for bx in boxes.values()))
            mid = ks[len(ks) // 2]
            fname, flags = _font_info(tp, mid)
            weight = pr.FPDFText_GetFontWeight(tp.raw, mid)
            r, g, bl, al = ctypes.c_uint(), ctypes.c_uint(), ctypes.c_uint(), ctypes.c_uint()
            color = "000000"
            if pr.FPDFText_GetFillColor(tp.raw, mid, ctypes.byref(r), ctypes.byref(g), ctypes.byref(bl), ctypes.byref(al)):
                color = f"{r.value:02X}{g.value:02X}{bl.value:02X}"
            # words with their places, then cut into segments where the gap is wide
            words, cur = [], []
            for i in range(a, b + 1):
                if i == b or text[i] == " ":
                    if cur:
                        bs = [boxes[idx[j]] for j in cur if idx[j] in boxes]
                        if bs:
                            words.append({"text": "".join(text[j] for j in cur), "x0": min(x[0] for x in bs), "x1": max(x[2] for x in bs), "order": len(words)})
                    cur = []
                else:
                    cur.append(i)
            vis = sorted(words, key=lambda wd: wd["x0"])
            groups = [[vis[0]]]
            for wd in vis[1:]:
                if wd["x0"] - max(x["x1"] for x in groups[-1]) > GAP_EM * size:
                    groups.append([wd])
                else:
                    groups[-1].append(wd)
            segs = []
            for gr in groups:
                st = " ".join(x["text"] for x in sorted(gr, key=lambda x: x["order"]))
                segs.append({"text": st, "x0": min(x["x0"] for x in gr), "x1": max(x["x1"] for x in gr), "rtl": _arabic(st)})
            full = text[a:b].strip()
            lines.append({"text": full, "rtl": sum(_arabic(x["text"]) for x in words) > len(words) / 2,
                          "x0": min(s["x0"] for s in segs), "x1": max(s["x1"] for s in segs), "base": base, "size": size,
                          "bold": weight >= 600 or "bold" in fname.lower(), "italic": bool(flags & 64) or "italic" in fname.lower(),
                          "font": font_family(fname), "color": color, "segs": segs})
        lines.sort(key=lambda L: (round(L["base"], 1), L["x0"]))
        return {"w": w, "h": h, "lines": lines}
    finally:
        tp.close()


def background(pdf_path: str, pi: int) -> bytes | None:
    """The page drawn without its text, as PNG bytes (None when nothing but text is on it)."""
    import pypdfium2 as pdfium
    import pypdfium2.raw as pr
    doc = pdfium.PdfDocument(pdf_path)
    try:
        page = doc[pi]
        objs = [o for o in page.get_objects(max_depth=1) if o.type == pr.FPDF_PAGEOBJ_TEXT]
        for o in objs:
            page.remove_obj(o)
            o.close()
        del objs
        img = page.render(scale=BG_SCALE).to_pil().convert("RGB")
        page.close()
        if img.convert("L").getextrema()[0] >= 250:  # white: nothing but text
            return None
        out = io.BytesIO()
        img.save(out, "PNG", optimize=True)
        return out.getvalue()
    finally:
        doc.close()


# ---------------------------------------------------------------- writing Word
def _anchor_behind(run, png: bytes, w_pt: float, h_pt: float) -> None:
    """A picture the size of the page, placed at the page's top-left corner, behind the text."""
    from docx.oxml import parse_xml
    from docx.shared import Pt
    inline_shape = run.add_picture(io.BytesIO(png), width=Pt(w_pt), height=Pt(h_pt))
    inline = inline_shape._inline
    cx, cy = inline.extent.cx, inline.extent.cy
    graphic = inline.graphic.xml
    docpr = inline.docPr
    anchor = parse_xml(
        '<wp:anchor xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" '
        'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" distT="0" distB="0" distL="0" distR="0" '
        'simplePos="0" relativeHeight="0" behindDoc="1" locked="1" layoutInCell="1" allowOverlap="1">'
        '<wp:simplePos x="0" y="0"/>'
        '<wp:positionH relativeFrom="page"><wp:posOffset>0</wp:posOffset></wp:positionH>'
        '<wp:positionV relativeFrom="page"><wp:posOffset>0</wp:posOffset></wp:positionV>'
        f'<wp:extent cx="{cx}" cy="{cy}"/><wp:effectExtent l="0" t="0" r="0" b="0"/><wp:wrapNone/>'
        f'<wp:docPr id="{docpr.id}" name="Page drawing"/><wp:cNvGraphicFramePr/>{graphic}</wp:anchor>')
    inline.getparent().replace(inline, anchor)


def _rtl_run(run) -> None:
    from docx.oxml import OxmlElement
    rpr = run._r.get_or_add_rPr()
    el = OxmlElement("w:rtl")
    rpr.append(el)


def _bidi(par) -> None:
    from docx.oxml import OxmlElement
    ppr = par._p.get_or_add_pPr()
    el = OxmlElement("w:bidi")
    ppr.insert(0, el)


# Word is strict about the ORDER of a paragraph's and a run's settings (the file's schema): out of order, Word can
# call the file damaged even when LibreOffice opens it. Every pPr / rPr is put in schema order before saving.
_PPR = ("pStyle keepNext keepLines pageBreakBefore framePr widowControl numPr suppressLineNumbers pBdr shd tabs "
        "suppressAutoHyphens kinsoku wordWrap overflowPunct topLinePunct autoSpaceDE autoSpaceDN bidi adjustRightInd "
        "snapToGrid spacing ind contextualSpacing mirrorIndents suppressOverlap jc textDirection textAlignment "
        "textboxTightWrap outlineLvl divId cnfStyle rPr sectPr pPrChange").split()
_RPR = ("rStyle rFonts b bCs i iCs caps smallCaps strike dstrike outline shadow emboss imprint noProof snapToGrid "
        "vanish webHidden color spacing w kern position sz szCs highlight u effect bdr shd fitText vertAlign rtl cs em "
        "lang eastAsianLayout specVanish oMath").split()


def _schema_order(root) -> None:
    W_ = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
    for tag, order in (("pPr", _PPR), ("rPr", _RPR)):
        rank = {W_ + n: i for i, n in enumerate(order)}
        for el in root.iter(W_ + tag):
            kids = list(el)
            kids.sort(key=lambda k: rank.get(k.tag, len(rank)))  # stable: unknown ones keep their place at the end
            for k in kids:
                el.append(k)


def _space_run(run, twips: int) -> None:
    """Letter spacing in 1/20 pt (negative = tighter). Used for Arabic, where LibreOffice ignores the width scale and
    a font size can only move in half points (4 % at 13 pt: too coarse to hit 2 %)."""
    from docx.oxml import OxmlElement
    from docx.oxml.ns import qn
    el = OxmlElement("w:spacing")
    el.set(qn("w:val"), str(int(twips)))
    run._r.get_or_add_rPr().append(el)


def _scale_run(run, pct: int) -> None:
    from docx.oxml import OxmlElement
    from docx.oxml.ns import qn
    rpr = run._r.get_or_add_rPr()
    el = OxmlElement("w:w")
    el.set(qn("w:val"), str(max(50, min(200, pct))))
    rpr.append(el)


def _run(par, text: str, L: dict, rtl: bool, scale: int, space: int = 0):
    """One run of text. scale: the width to make it, in % (the check measured it wider or narrower than in the PDF).
    English: the letters are made narrower or wider (Word's character scale). Arabic: LibreOffice ignores that scale
    for Arabic (measured), so `space` (letter spacing, 1/20 pt) is used instead."""
    from docx.shared import Pt, RGBColor
    r = par.add_run(text)
    f = r.font
    f.name = L["font"]
    size = L["size"]
    f.size = Pt(size)
    f.bold = L["bold"] or None
    f.italic = L["italic"] or None
    if L["color"] != "000000":
        f.color.rgb = RGBColor.from_string(L["color"])
    rpr = r._r.get_or_add_rPr()
    rfonts = rpr.find("{http://schemas.openxmlformats.org/wordprocessingml/2006/main}rFonts")
    if rfonts is not None:  # Arabic letters use the complex-script font slot
        from docx.oxml.ns import qn
        rfonts.set(qn("w:cs"), L["font"])
    if rtl:
        _rtl_run(r)
        from docx.oxml import OxmlElement
        from docx.oxml.ns import qn
        szcs = OxmlElement("w:szCs")
        szcs.set(qn("w:val"), str(int(round(size * 2))))
        rpr.append(szcs)
        if L["bold"]:
            rpr.append(OxmlElement("w:bCs"))
    if scale != 100 and not rtl:
        _scale_run(r, scale)
    if space:
        _space_run(r, space)
    return r


def build_docx(pdf_path: str, pages: list, out: str, fix: dict | None = None) -> None:
    """Write the Word file. fix: {page: {"dy": points to move the page's lines, "scale": {(line, cell): percent},
    "space": {(line, cell): letter spacing in 1/20 pt}}} (scale for English runs, space for Arabic ones)."""
    import docx
    from docx.enum.section import WD_SECTION
    from docx.enum.text import WD_ALIGN_PARAGRAPH, WD_LINE_SPACING, WD_TAB_ALIGNMENT
    from docx.shared import Pt
    fix = fix or {}
    d = docx.Document()
    body = d.element.body
    for p in list(d.paragraphs):
        body.remove(p._p)
    for pi, pg in enumerate(pages):
        if pi:
            sec = d.add_section(WD_SECTION.NEW_PAGE)
            brk = d.paragraphs[-1]  # the paragraph that ends the last page: make it tiny so it never adds a page
            brk.paragraph_format.space_before = brk.paragraph_format.space_after = Pt(0)
            brk.paragraph_format.line_spacing_rule = WD_LINE_SPACING.EXACTLY
            brk.paragraph_format.line_spacing = Pt(0.5)
        else:
            sec = d.sections[0]
        sec.page_width, sec.page_height = Pt(pg["w"]), Pt(pg["h"])
        sec.left_margin = sec.right_margin = sec.top_margin = sec.bottom_margin = Pt(0)
        sec.header_distance = sec.footer_distance = Pt(0)
        f = fix.get(pi, {})
        dy = f.get("dy", 0.0)
        y = 0.0  # where the last line's box ended, from the top of the page
        first = True
        bg = background(pdf_path, pi)
        if not pg["lines"]:
            par = d.add_paragraph()
            par.paragraph_format.space_before = par.paragraph_format.space_after = Pt(0)
            if bg:
                _anchor_behind(par.add_run(), bg, pg["w"], pg["h"])
            continue
        for li, L in enumerate(pg["lines"]):
            par = d.add_paragraph()
            pf = par.paragraph_format
            hgt = round(LINE * L["size"], 2)
            top = L["base"] + dy - 0.8 * hgt + 0.1 * L["size"]  # the line box's top for its baseline (checked, see TOL_Y)
            pf.line_spacing_rule = WD_LINE_SPACING.EXACTLY
            pf.line_spacing = Pt(hgt)
            pf.space_before = Pt(max(0.0, round(top - y, 2)))
            pf.space_after = Pt(0)
            pf.widow_control = False
            pf.keep_together = False
            y = max(y, top) + hgt
            if first and bg:
                _anchor_behind(par.add_run(), bg, pg["w"], pg["h"])
            first = False
            sc = f.get("scale", {})
            sp = f.get("space", {})
            segs = L["segs"]
            if len(segs) == 1 and L["rtl"]:
                _bidi(par)
                # In a right-to-left paragraph Word's "left" means the START side, which is the right edge: so the
                # line starts at the right and its gap to the page's right edge goes in the "left" indent (measured).
                pf.alignment = WD_ALIGN_PARAGRAPH.LEFT
                pf.left_indent = Pt(max(0.0, pg["w"] - segs[0]["x1"]))
                pf.right_indent = Pt(0)
                _run(par, segs[0]["text"], L, True, 100, sp.get((li, 0), 0))
            elif len(segs) == 1:
                pf.left_indent = Pt(max(0.0, segs[0]["x0"]))
                _run(par, segs[0]["text"], L, False, sc.get((li, 0), 100), sp.get((li, 0), 0))
            else:
                pf.left_indent = Pt(0)
                for si, sg in enumerate(segs):
                    if sg["rtl"]:  # an Arabic cell: aligned on its right edge
                        pf.tab_stops.add_tab_stop(Pt(sg["x1"]), WD_TAB_ALIGNMENT.RIGHT)
                    else:
                        pf.tab_stops.add_tab_stop(Pt(sg["x0"]), WD_TAB_ALIGNMENT.LEFT)
                    par.add_run("\t")
                    _run(par, sg["text"], L, sg["rtl"], sc.get((li, si), 100), sp.get((li, si), 0))
    _schema_order(body)
    d.save(out)


# ---------------------------------------------------------------- checking (C3) and fixing
def _fold(s: str) -> str:
    """Folded words with single spaces: a word split in two ("لا زم") or two words joined is a difference."""
    from library import fold
    return " ".join(fold(s).split())


def compare(src_pages: list, out_pages: list) -> dict:
    """Line by line, page by page. For each page: lines found (same words, same page), how far each sits from its
    place (dy, dx) and how much wider or narrower it came out (ratio). A line is found when its words (folded: أ=ا,
    Eastern digits…, but every space counts) are the same as a line on the same page of the Word file."""
    rep = {"pages_src": len(src_pages), "pages_out": len(out_pages), "pages": []}
    for pi, sp in enumerate(src_pages):
        op = out_pages[pi] if pi < len(out_pages) else {"lines": []}
        pool = {}
        for oj, OL in enumerate(op["lines"]):
            pool.setdefault(_fold(OL["text"]), []).append(oj)
        lines = []
        for li, L in enumerate(sp["lines"]):
            key = _fold(L["text"])
            cand = pool.get(key, [])
            if not cand:
                lines.append({"line": li, "found": False})
                continue
            oj = min(cand, key=lambda j: abs(op["lines"][j]["base"] - L["base"]))
            cand.remove(oj)
            OL = op["lines"][oj]
            wsrc, wout = L["x1"] - L["x0"], OL["x1"] - OL["x0"]
            edge = (OL["x1"] - L["x1"]) if L["rtl"] and len(L["segs"]) == 1 else (OL["x0"] - L["x0"])
            seg_r = []
            ratio = round(wout / wsrc, 4) if wsrc > 1 else 1.0
            if len(OL["segs"]) == len(L["segs"]):  # each cell's own width (a line of cells is fixed cell by cell)
                for a_, b_ in zip(L["segs"], OL["segs"]):
                    ws_, wo_ = a_["x1"] - a_["x0"], b_["x1"] - b_["x0"]
                    seg_r.append(round(wo_ / ws_, 4) if ws_ > 1 else 1.0)
                if len(seg_r) > 1:
                    # a line of cells: what must match is where EACH cell sits (its start, or its right edge for an
                    # Arabic cell) and each cell's width. The whole line's width also counts the gaps between cells,
                    # so a short line (a "1" and "ونش 100 طن", 87 pt) failed on 1.8 pt that no cell had.
                    edge = max((b_["x1"] - a_["x1"] if a_["rtl"] else b_["x0"] - a_["x0"]
                                for a_, b_ in zip(L["segs"], OL["segs"])), key=abs)
                    ratio = max(seg_r, key=lambda r_: abs(r_ - 1))
            lines.append({"line": li, "found": True, "dy": round(OL["base"] - L["base"], 2), "dx": round(edge, 2),
                          "ratio": ratio, "segs": seg_r})
        found = [x for x in lines if x["found"]]
        rep["pages"].append({"lines": len(lines), "found": len(found),
                             "max_dy": max((abs(x["dy"]) for x in found), default=0.0),
                             "max_dx": max((abs(x["dx"]) for x in found), default=0.0),
                             "max_width": max((abs(x["ratio"] - 1) for x in found), default=0.0),
                             "detail": lines})
    for p in rep["pages"]:
        p["ok"] = p["found"] == p["lines"] and p["max_dy"] <= TOL_Y and p["max_dx"] <= TOL_Y and p["max_width"] <= TOL_W
    rep["ok"] = rep["pages_src"] == rep["pages_out"] and all(p["ok"] for p in rep["pages"])
    return rep


def read_pdf(path: str) -> list:
    import pypdfium2 as pdfium
    doc = pdfium.PdfDocument(path)
    try:
        out = []
        for i in range(len(doc)):
            page = doc[i]
            try:
                out.append(read_page(page))
            finally:
                page.close()
        return out
    finally:
        doc.close()


def convert(pdf_path: str, out_dir: str, soffice: str, rounds: int = ROUNDS) -> dict:
    """PDF → "<name>.docx", checked page by page and fixed (up to `rounds` checks). Returns the report."""
    from office_pages import to_pdf
    pages = read_pdf(pdf_path)
    os.makedirs(out_dir, exist_ok=True)
    out = os.path.join(out_dir, os.path.splitext(os.path.basename(pdf_path))[0] + ".docx")
    fix: dict = {}
    rep = {}
    for rnd in range(rounds):
        build_docx(pdf_path, pages, out, fix)
        made, work = to_pdf(soffice, out)
        try:
            rep = compare(pages, read_pdf(made))
        finally:
            shutil.rmtree(work, ignore_errors=True)
        rep["round"] = rnd + 1
        if rep["ok"]:
            break
        for pi, p in enumerate(rep["pages"]):
            f = fix.setdefault(pi, {"dy": 0.0, "scale": {}, "space": {}})
            dys = sorted(x["dy"] for x in p["detail"] if x["found"])
            if dys:
                f["dy"] -= dys[len(dys) // 2]  # move the whole page by its usual error
            for x in p["detail"]:
                if not x["found"]:  # a line not found may have wrapped: make it a little narrower
                    LL = pages[pi]["lines"][x["line"]]
                    for si, sg in enumerate(LL["segs"]):
                        key = (x["line"], si)
                        if (LL["rtl"] if len(LL["segs"]) == 1 else sg["rtl"]):
                            f["space"][key] = f["space"].get(key, 0) - 4
                        else:
                            f["scale"][key] = int(round(f["scale"].get(key, 100) * 0.95))
                    continue
                segs = pages[pi]["lines"][x["line"]]["segs"]
                ratios = x["segs"] if x["segs"] else [x["ratio"]] * len(segs)
                for si, ra in enumerate(ratios):
                    if abs(ra - 1) > TOL_W / 2:
                        key = (x["line"], si)
                        if (pages[pi]["lines"][x["line"]]["rtl"] if len(segs) == 1 else segs[si]["rtl"]):  # Arabic: spread the missing (or extra) width over its letters
                            sg = segs[si]
                            miss = (sg["x1"] - sg["x0"]) * (1 - ra)  # points too narrow (+) or too wide (-)
                            n = max(1, len(sg["text"].replace(" ", "")))
                            f.setdefault("space", {})[key] = f.get("space", {}).get(key, 0) + int(round(20 * miss / n))
                        else:
                            f["scale"][key] = int(round(f["scale"].get(key, 100) / ra))
    rep["path"] = out
    return rep
