"""F-AI: the AI writes a file's content; this code builds the file (Ali's picks F-AI + F-U1–U4, 2026-12-05).

One JSON spec in (stdin), one JSON report out (stdout). The spec is DATA, never run as code:
  {"type": "xlsx" | "docx" | "pptx" | "pdf", "name": "Quote Al-Sayer.xlsx", "rtl": false, "title": "...",
   "money": true,                       # quotes, invoices, prices: Ali sees the numbers first (F-U3)
   "template": "Adrighem letter.docx",  # optional, from Documents/Super App/Templates (the app resolves it)
   "sheets": [{"name": "Quote", "rows": [["Item", "Days", "Rate", "Total"], ["LTM 1100", 5, 1200, "=B2*C2"]],
               "widths": [30, 8, 10, 12], "formats": {"C": "#,##0", "D": "#,##0.00"}}],      # xlsx
   "blocks": [{"h1": "..."}, {"h2": "..."}, {"p": "..."}, {"bullets": ["..."]},
              {"table": {"rows": [[...]], "header": true}}],                                 # docx, pdf
   "slides": [{"title": "...", "bullets": ["..."], "table": {"rows": [[...]]}, "notes": "..."}]}  # pptx
   pptx design (DS1, design.py): "design": {"theme": "nile|steel|blueprint|desert|plain|brand", "mood", "motif",
   "colors": {"bg", "ink", "accent", "second"}}; each slide may set "layout" (title, big, chart, process, three,
   bullets, table, compare, closing) with its parts: kicker, sub, big + parts, chart {type, rows}, steps,
   items [{value, label, icon}], left/right {title, bullets}.
A cell may be a number, text, a formula ("=B2*C2"), null, or {"v": ..., "bold": true, "fmt": "#,##0"}.
Tables in Word, PDF and PowerPoint may use formulas too: A1 is the table's top-left cell. Code works
every formula out (formulas.py); the document shows code's value, and the report lists what failed.

Usage: python -I maker.py <out_dir> [templates_dir] [--browser=<Edge/Chromium exe>] [--office=<LibreOffice soffice>]
       (writes <out_dir>/<safe name>, nothing else; PDFs are printed by that browser engine)
"""
from __future__ import annotations

import json
import os
import re
import sys
from fractions import Fraction

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from formulas import Book, FormulaError, cell_name, check_all, col_name, is_formula, show, text_number  # noqa: E402

TYPES = ("xlsx", "docx", "pptx", "pdf")
MAX_CELLS = 50_000
MAX_TEXT = 200_000
CURRENCY = re.compile(r"\b(KWD|EGP|USD|SAR|AED|QAR|BHD|OMR|EUR|GBP|LE|KD)\b|[$€£]|دينار|جنيه|ريال|درهم|دولار|يورو", re.I)
ARABIC = re.compile(r"[؀-ۿݐ-ݿﭐ-﷿ﹰ-﻿]")


class Refused(Exception):
    def __init__(self, code: str, detail: str = ""):
        super().__init__(code)
        self.code, self.detail = code, detail


# ---------- reading the spec safely ----------

def safe_name(name: str, kind: str) -> str:
    """Only a plain file name: no folders, no hidden names, no odd characters; the right extension."""
    base = re.split(r"[\\/]", str(name or ""))[-1]
    base = re.sub(r'[<>:"|?*\x00-\x1f]', "", base).strip().strip(".")
    stem = re.sub(r"\.(xlsx|docx|pptx|pdf|xls|doc|ppt)$", "", base, flags=re.I).strip() or "Super App file"
    if stem.upper() in {"CON", "PRN", "AUX", "NUL"} or re.fullmatch(r"(COM|LPT)\d", stem.upper()):
        stem = "file " + stem
    return stem[:120] + "." + kind


def cell_raw(c):
    """The value a cell holds (number, text, formula or None) and its style hints."""
    style = {}
    if isinstance(c, dict):
        style = {k: c[k] for k in ("bold", "fmt") if k in c}
        c = c.get("v")
    if isinstance(c, bool):
        return c, style
    if isinstance(c, (int, float)):
        if c != c or c in (float("inf"), float("-inf")):
            raise Refused("bad_number")
        return c, style
    if c is None:
        return None, style
    return str(c)[:5000], style


def table_book(rows, name="T"):
    cells = {}
    for r, row in enumerate(rows, 1):
        for c, v in enumerate(row, 1):
            raw, _ = cell_raw(v)
            if raw is not None:
                cells[(r, c)] = raw
    return Book({name: cells})


LIST_FIELDS = ("parts", "steps", "bullets")


def tidy_slides(spec: dict) -> None:
    """A list field given as one text ("parts": "1,200.000 × 5 + 350.000") becomes a one-item list, word
    for word. It crashed the maker and would have drawn one letter per box (found 2026-12-06)."""
    for sl in spec.get("slides") or []:
        if isinstance(sl, dict):
            for k in LIST_FIELDS:
                if isinstance(sl.get(k), (str, int, float)) and str(sl[k]).strip():
                    sl[k] = [str(sl[k])]
                elif sl.get(k) is not None and not isinstance(sl.get(k), list):
                    sl[k] = []


def size_check(spec):
    n = 0
    for s in spec.get("sheets") or []:
        n += sum(len(r) for r in s.get("rows") or [])
    for b in spec.get("blocks") or []:
        if "table" in b:
            n += sum(len(r) for r in b["table"].get("rows") or [])
    if n > MAX_CELLS:
        raise Refused("too_big", f"{n} cells")
    if len(json.dumps(spec, ensure_ascii=False)) > MAX_TEXT * 5:
        raise Refused("too_big", "text")


# ---------- the numbers (F-U2, F-U3) ----------

def label_of(cells: dict, r: int, c: int) -> str:
    """A formula's row label: the nearest text cell to its left in the same row (e.g. "Total")."""
    for cc in range(c - 1, 0, -1):
        v = cells.get((r, cc))
        if isinstance(v, str) and not is_formula(v) and v.strip() and not re.fullmatch(r"[\d.,\s]+", v):
            return v.strip()[:60]
    return cell_name(r, c)


def money_view(book: Book, ok: list) -> list:
    """F-U3: what Ali checks before a money file is made: each worked-out number with its label."""
    out = []
    for o in ok:
        if not isinstance(o["value"], Fraction):
            continue
        r, c = int(re.sub(r"\D", "", o["cell"])), 0
        letters = re.sub(r"\d", "", o["cell"])
        for ch in letters:
            c = c * 26 + ord(ch) - 64
        label = label_of(book.sheets[o["sheet"]], r, c)
        out.append([label, money_text(o["value"]), (o["sheet"] + "!" if len(book.sheets) > 1 else "") + o["cell"]])
    return out[-40:]


def money_text(v: Fraction) -> str:
    """1234567.5 → 1,234,567.50 (two decimals when there is a fraction; whole numbers stay whole)."""
    from formulas import excel_round
    if v.denominator == 1:
        return f"{v.numerator:,}"
    x = excel_round(v, 2)
    sign = "-" if x < 0 else ""
    x = abs(x)
    whole = x.numerator // x.denominator
    cents = int((x - whole) * 100)
    return f"{sign}{whole:,}.{cents:02d}"


def display(v, fmt: str | None = None) -> str:
    """A worked-out value as text in a Word/PDF/PowerPoint table."""
    if isinstance(v, Fraction):
        m = re.fullmatch(r"(#,##0|0)(?:\.(0+))?", (fmt or "").strip())
        if m:
            # exactly as Excel shows this format: that many decimals (KWD has 3), thousands only with ","
            from formulas import excel_round
            places = len(m.group(2) or "")
            x = excel_round(v, places)
            sign = "-" if x < 0 else ""
            x = abs(x)
            whole = x.numerator // x.denominator
            frac = x - whole
            text = f"{whole:,}" if m.group(1) == "#,##0" else str(whole)
            if places:
                text += "." + str(int(frac * 10 ** places)).rjust(places, "0")
            return sign + text
        if fmt and "0.00" in fmt:
            return money_text(v) if v.denominator != 1 else f"{v.numerator:,}.00"
        return money_text(v) if (abs(v) >= 1000 or v.denominator != 1) else show(v)
    if v is None:
        return ""
    return show(v)


def is_money(spec, texts) -> bool:
    return bool(spec.get("money")) or any(CURRENCY.search(t) for t in texts if isinstance(t, str))


def all_texts(spec) -> list:
    out = [spec.get("title") or ""]
    for s in spec.get("sheets") or []:
        out += [cell_raw(c)[0] for r in s.get("rows") or [] for c in r]
    for b in spec.get("blocks") or []:
        for k in ("h1", "h2", "p"):
            out.append(b.get(k) or "")
        out += b.get("bullets") or []
        if "table" in b:
            out += [cell_raw(c)[0] for r in b["table"].get("rows") or [] for c in r]
    for sl in spec.get("slides") or []:
        if not isinstance(sl, dict):
            continue
        out += [sl.get(k) or "" for k in ("title", "kicker", "sub", "big")] + (sl.get("bullets") or [])
        out += [str(x) for x in (sl.get("parts") or []) + (sl.get("steps") or [])]
        for it in sl.get("items") or []:
            if isinstance(it, dict):
                out += [str(it.get("value") or ""), str(it.get("label") or "")]
        for side in ("left", "right"):
            if isinstance(sl.get(side), dict):
                out += [sl[side].get("title") or ""] + [str(x) for x in (sl[side].get("bullets") or [])]
        ch = sl.get("chart") if isinstance(sl.get("chart"), dict) else {}
        out += [str(r[0]) for r in (ch.get("rows") or []) if isinstance(r, (list, tuple)) and r]
        if sl.get("table"):
            out += [cell_raw(c)[0] for r in sl["table"].get("rows") or [] for c in r]
    return [t for t in out if isinstance(t, str)]


# ---------- the files ----------

def make_xlsx(spec, path, template):
    import openpyxl
    from openpyxl.styles import Alignment, Font
    wb = openpyxl.load_workbook(template) if template else openpyxl.Workbook()
    if not template:
        wb.remove(wb.active)
    sheets, book_cells = spec.get("sheets") or [], {}
    if not sheets:
        raise Refused("empty")
    for i, s in enumerate(sheets):
        title = re.sub(r"[\[\]:*?/\\]", "", str(s.get("name") or f"Sheet{i + 1}"))[:31] or f"Sheet{i + 1}"
        ws = wb.create_sheet(title)
        if spec.get("rtl"):
            ws.sheet_view.rightToLeft = True
        cells = {}
        fmts = {str(k).upper(): v for k, v in (s.get("formats") or {}).items()}
        for r, row in enumerate(s.get("rows") or [], 1):
            for c, v in enumerate(row, 1):
                raw, style = cell_raw(v)
                if raw is None:
                    continue
                pct = isinstance(raw, str) and raw.strip().endswith("%") and not is_formula(raw) and text_number(raw)
                if pct is not None and pct is not False:
                    raw = float(pct)  # "10%" typed by the AI becomes 0.1 shown as 10 %, as Excel does when typed
                    style.setdefault("fmt", "0%" if (pct * 100).denominator == 1 else "0.0#%")
                cells[(r, c)] = raw
                cell = ws.cell(row=r, column=c, value=raw)
                if style.get("bold") or (r == 1 and s.get("header", True)):
                    cell.font = Font(bold=True)
                fmt = style.get("fmt") or fmts.get(col_name(c))
                if fmt:
                    cell.number_format = str(fmt)[:40]
                if spec.get("rtl"):
                    cell.alignment = Alignment(horizontal="right", readingOrder=2)
        for c, w in enumerate(s.get("widths") or [], 1):
            if isinstance(w, (int, float)) and 1 <= w <= 120:
                ws.column_dimensions[col_name(c)].width = w
        book_cells[title] = cells
    # Excel works every formula out again when Ali opens the file
    wb.calculation.fullCalcOnLoad = True
    wb.save(path)
    return Book(book_cells)


def _bidi_docx(paragraph):
    from docx.oxml.ns import qn
    from docx.oxml import OxmlElement
    ppr = paragraph._p.get_or_add_pPr()
    b = OxmlElement("w:bidi")
    ppr.append(b)
    for run in paragraph.runs:
        rpr = run._r.get_or_add_rPr()
        rtl = OxmlElement("w:rtl")
        rpr.append(rtl)


def _shade(el, fill: str):
    from docx.oxml import OxmlElement
    from docx.oxml.ns import qn
    pr = el.get_or_add_tcPr() if el.tag.endswith("}tc") else el.get_or_add_pPr()
    sh = OxmlElement("w:shd")
    sh.set(qn("w:val"), "clear")
    sh.set(qn("w:color"), "auto")
    sh.set(qn("w:fill"), fill)
    pr.append(sh)


def _docx_rule(p, color: str, side: str, size: int = 18):
    """A coloured line on one side of a paragraph (the accent line of the mock-up)."""
    from docx.oxml import OxmlElement
    from docx.oxml.ns import qn
    ppr = p._p.get_or_add_pPr()
    bdr = OxmlElement("w:pBdr")
    ln = OxmlElement(f"w:{side}")
    for k, v in (("val", "single"), ("sz", str(size)), ("space", "4"), ("color", color)):
        ln.set(qn(f"w:{k}"), v)
    bdr.append(ln)
    ppr.append(bdr)
    return p


def _cs(run, size=None, bold=None):
    """Word keeps a second size and bold for Arabic letters (szCs, bCs): set both, or Arabic stays 11 pt, not bold."""
    from docx.oxml import OxmlElement
    from docx.oxml.ns import qn
    rpr = run._r.get_or_add_rPr()
    if bold:
        rpr.append(OxmlElement("w:bCs"))
    if size is not None:
        el = OxmlElement("w:szCs")
        el.set(qn("w:val"), str(int(size.pt * 2)))
        rpr.append(el)
    return run


def _docx_look(d, look):
    """DS-W: the look's fonts and heading colours in the document's own styles (Word keeps them editable)."""
    from docx.shared import RGBColor
    from docx.oxml.ns import qn
    for name, font in (("Normal", look["body_font"]), ("Heading 1", look["head_font"]), ("Heading 2", look["head_font"]), ("Title", look["head_font"])):
        try:
            st = d.styles[name]
        except KeyError:
            continue
        st.font.name = font
        rpr = st.element.get_or_add_rPr()
        rpr.get_or_add_rFonts().set(qn("w:cs"), "Segoe UI")  # Arabic letters: a font Windows always has
        if name.startswith("Heading"):
            st.font.color.rgb = RGBColor.from_string(look["head"])


def _docx_band(d, spec, look, logo, para):
    """The header band of the approved mock-up: a one-cell table in the look's ground colour holding the
    logo, the brand name (small, in the accent) and the title (in the band's text colour)."""
    from docx.shared import Inches, Pt, RGBColor
    name = look.get("name_ar") if spec.get("rtl") and look.get("name_ar") else look.get("name")
    if not (name or spec.get("title") or logo):
        return
    t = d.add_table(rows=1, cols=1)
    cell = t.cell(0, 0)
    _shade(cell._tc, look["band"])
    p = cell.paragraphs[0]
    if logo:
        p.add_run().add_picture(logo[0], height=Inches(0.45))
        p = cell.add_paragraph()
    if name:
        r = p.add_run(str(name)[:80])
        r.font.size, r.font.color.rgb = Pt(9), RGBColor.from_string(look["small"])
        _cs(r, Pt(9))
        para(p)
        p = cell.add_paragraph()
    if spec.get("title"):
        r = p.add_run(str(spec["title"])[:300])
        r.bold, r.font.size, r.font.name = True, Pt(20), look["head_font"]
        r.font.color.rgb = RGBColor.from_string(look["band_ink"])
        _cs(r, Pt(20), True)
        para(p)
    d.add_paragraph()


def _borders(pr, tag: str, sides: dict):
    """Table or cell borders: side → (colour, eighths of a point) or None for no line."""
    from docx.oxml import OxmlElement
    from docx.oxml.ns import qn
    for old in pr.findall(qn(f"w:{tag}")):
        pr.remove(old)
    box = OxmlElement(f"w:{tag}")
    for side in ("top", "left", "bottom", "right", "insideH", "insideV"):
        if side not in sides:
            continue
        el = OxmlElement(f"w:{side}")
        v = sides[side]
        el.set(qn("w:val"), "single" if v else "nil")
        if v:
            el.set(qn("w:sz"), str(v[1]))
            el.set(qn("w:color"), v[0])
            el.set(qn("w:space"), "0")
        box.append(el)
    pr.append(box)


def _docx_widths(d, t):
    """Column widths from the text in them, like a browser's table: a column gets at least its longest word
    (so a number like 1,200.000 or ١٠٠ is never broken across lines) and the rest is shared by how much text
    each column holds. Found by the page pictures (DOC-U4): equal widths broke "١٠٠" in two."""
    from docx.shared import Emu
    sec = d.sections[-1]
    room = int(sec.page_width - sec.left_margin - sec.right_margin)
    rows = [[c.text for c in r.cells] for r in t.rows]
    n = max(len(r) for r in rows)
    def wide(w: str) -> float:
        # bold 11 pt, in characters of 7 pt: capitals and W/M are wider ("KWD" in a header broke as "KW / D")
        return sum(1.6 if ch in "MWmw@%" else 1.35 if ch.isupper() else 1.0 for ch in w)
    word = [max((wide(w) for r in rows if i < len(r) for w in r[i].split()), default=1) for i in range(n)]
    text = [max((len(r[i]) for r in rows if i < len(r)), default=1) for i in range(n)]
    char = 7 * 12700                                  # about one character at 11 pt, in EMU
    least = [int((w + 3) * char) for w in word]       # the longest word on one line, plus the cell's padding
    want = [max(lo, (min(tx, 40) + 2) * char) for lo, tx in zip(least, text)]
    if sum(least) >= room:                            # too many columns: share the page by the least widths
        widths = [int(lo * room / sum(least)) for lo in least]
    else:                                             # each column its longest word, the rest by how much text it has
        spare, extra = room - sum(least), [w - lo for w, lo in zip(want, least)]
        widths = [int(lo + (spare * e / sum(extra) if sum(extra) else spare / n)) for lo, e in zip(least, extra)]
    t.autofit = False
    for r in t.rows:
        for i, c in enumerate(r.cells):
            if i < len(widths):
                c.width = Emu(widths[i])
    for i, col in enumerate(t.columns):
        if i < len(widths):
            col.width = Emu(widths[i])


def _docx_table_look(t, look, header: bool):
    """Table header underlined in the accent, total rows on the look's panel colour (as on the mock-up)."""
    from docx.shared import RGBColor
    from pdf_html import TOTAL
    # thin light lines between rows, none at the sides (as on the PDF), instead of Word's black grid
    _borders(t._tbl.tblPr, "tblBorders", {"top": None, "left": None, "right": None, "insideV": None,
                                           "bottom": ("D5DBDD", 4), "insideH": ("D5DBDD", 4)})
    for i, row in enumerate(t.rows):
        texts = [c.text for c in row.cells if c.text.strip()]
        if i == 0 and header:
            for c in row.cells:
                _borders(c._tc.get_or_add_tcPr(), "tcBorders", {"bottom": (look["rule"], 12)})
            continue
        bold = all(r.bold for c in row.cells if c.text.strip() for r in c.paragraphs[0].runs)
        if texts and (TOTAL.match(texts[0]) or bold):
            for c in row.cells:
                _shade(c._tc, look["total"])
                for r in c.paragraphs[0].runs:
                    r.bold, r.font.color.rgb = True, RGBColor.from_string(look["total_ink"])
                    _cs(r, bold=True)


def make_docx(spec, path, template):
    import docx
    from docx.oxml import OxmlElement
    d = docx.Document(template) if template else docx.Document()
    rtl = bool(spec.get("rtl"))
    books = []
    look, logo = paper(spec) if not template else (None, None)  # DS-W: a company template keeps its own look
    if look:
        _docx_look(d, look)
        from docx.shared import Mm
        for sec in d.sections:  # A4 with 2 cm margins, as the PDFs (Egypt and the Gulf print on A4)
            sec.page_width, sec.page_height = Mm(210), Mm(297)
            sec.left_margin = sec.right_margin = Mm(20)
            sec.top_margin = sec.bottom_margin = Mm(18)

    def para(p):
        if rtl:
            # Right to left. No alignment is set on purpose: in a right-to-left paragraph Word and LibreOffice
            # read "right" as "end", which put Arabic text on the LEFT (found by the page pictures, DOC-U4).
            # Left unset, the paragraph starts at the right edge, as Arabic should.
            _bidi_docx(p)
        return p
    if look:
        _docx_band(d, spec, look, logo, para)
    elif spec.get("title"):
        para(d.add_heading(str(spec["title"])[:300], level=0))
    for b in spec.get("blocks") or []:
        if "h1" in b:
            para(d.add_heading(str(b["h1"])[:300], level=1))
        elif "h2" in b:
            para(d.add_heading(str(b["h2"])[:300], level=2))
        elif "p" in b:
            para(d.add_paragraph(str(b["p"])))
        elif "bullets" in b:
            for x in b["bullets"][:500]:
                para(d.add_paragraph(str(x), style="List Bullet"))
        elif "table" in b:
            rows = b["table"].get("rows") or []
            if not rows:
                continue
            book = table_book(rows, f"Table{len(books) + 1}")
            books.append(book)
            sheet = list(book.sheets)[0]
            ncol = max(len(r) for r in rows)
            t = d.add_table(rows=len(rows), cols=ncol)
            t.style = "Table Grid"
            if rtl:
                tblpr = t._tbl.tblPr
                tblpr.append(OxmlElement("w:bidiVisual"))
            for r, row in enumerate(rows, 1):
                for c in range(1, ncol + 1):
                    raw, style = cell_raw(row[c - 1]) if c <= len(row) else (None, {})
                    txt = cell_text(book, sheet, r, c, raw, style)
                    cell = t.cell(r - 1, c - 1)
                    cell.text = txt
                    p = cell.paragraphs[0]
                    if style.get("bold") or (r == 1 and b["table"].get("header", True)):
                        for run in p.runs:
                            run.bold = True
                            _cs(run, bold=True)
                    para(p)
            _docx_widths(d, t)  # every table: columns sized by their content (equal widths split numbers)
            if look:
                _docx_table_look(t, look, bool(b["table"].get("header", True)))
    if look and look.get("contact"):
        _docx_rule(para(d.add_paragraph(str(look["contact"])[:160])), look["rule"], "top")
    elif look:
        _docx_rule(d.add_paragraph(), look["rule"], "top")
    d.save(path)
    return merge_books(books)


def cell_text(book, sheet, r, c, raw, style):
    if is_formula(raw):
        try:
            return display(book.value(sheet, r, c), style.get("fmt"))
        except FormulaError as e:
            return e.code
    if isinstance(raw, (int, float)) and not isinstance(raw, bool):
        return display(Fraction(str(raw)), style.get("fmt"))
    return "" if raw is None else str(raw)


def merge_books(books):
    cells = {}
    for b in books:
        cells.update(b.sheets)
    return Book(cells)


def make_pptx(spec, path, template):
    """DS1/DS4: without a template of Ali's, the design engine draws every slide (design.py)."""
    if not template:
        return make_designed_pptx(spec, path)
    return make_template_pptx(spec, path, template)


def make_designed_pptx(spec, path):
    import design
    if not [x for x in (spec.get("slides") or []) if isinstance(x, dict)]:
        raise Refused("empty")
    books = []

    def table_cells(i, rows):
        if not rows:
            return []
        book = table_book(rows, f"Slide{i + 1}")
        books.append(book)
        sheet = list(book.sheets)[0]
        ncol = max(len(r) for r in rows)
        out = []
        for r, row in enumerate(rows, 1):
            line = []
            for c in range(1, ncol + 1):
                raw, style = cell_raw(row[c - 1]) if c <= len(row) else (None, {})
                line.append(cell_text(book, sheet, r, c, raw, style))
            out.append(line)
        spec.setdefault("_cells", []).extend(x for ln in out for x in ln)
        return out
    made = design.build_deck(spec, path, table_cells, ENGINE.get("brand"))
    spec["_design"] = made
    return merge_books(books)


def make_template_pptx(spec, path, template):
    from pptx import Presentation
    from pptx.util import Inches, Pt
    prs = Presentation(template) if template else Presentation()
    rtl = bool(spec.get("rtl"))
    books = []

    def rtl_para(p):
        if rtl:
            # right to left only where there are Arabic letters; "500 t" stays readable, on the right
            if ARABIC.search("".join(r.text for r in p.runs)):
                p._p.get_or_add_pPr().set("rtl", "1")
            p._p.get_or_add_pPr().set("algn", "r")
    slides = spec.get("slides") or []
    if not slides:
        raise Refused("empty")
    for sl in slides[:200]:
        layout = prs.slide_layouts[1] if len(prs.slide_layouts) > 1 else prs.slide_layouts[0]
        s = prs.slides.add_slide(layout)
        if s.shapes.title is not None:
            s.shapes.title.text = str(sl.get("title") or "")[:300]
            for p in s.shapes.title.text_frame.paragraphs:
                rtl_para(p)
        body = next((ph for ph in s.placeholders if ph.placeholder_format.idx == 1), None)
        bullets = [str(x) for x in (sl.get("bullets") or [])][:40]
        if body is not None:
            if bullets and not sl.get("table"):
                tf = body.text_frame
                tf.text = bullets[0]
                for x in bullets[1:]:
                    tf.add_paragraph().text = x
                for p in tf.paragraphs:
                    rtl_para(p)
            else:
                body._element.getparent().remove(body._element)
        if sl.get("table"):
            rows = sl["table"].get("rows") or []
            if rows:
                book = table_book(rows, f"Slide{len(books) + 1}")
                books.append(book)
                sheet = list(book.sheets)[0]
                ncol = max(len(r) for r in rows)
                shape = s.shapes.add_table(len(rows), ncol, Inches(0.5), Inches(1.6), prs.slide_width - Inches(1), Inches(0.4) * len(rows))
                for r, row in enumerate(rows, 1):
                    for c in range(1, ncol + 1):
                        raw, style = cell_raw(row[c - 1]) if c <= len(row) else (None, {})
                        cell = shape.table.cell(r - 1, c - 1)
                        cell.text = cell_text(book, sheet, r, c, raw, style)
                        for p in cell.text_frame.paragraphs:
                            rtl_para(p)
                            for run in p.runs:
                                run.font.size = Pt(14)
        if sl.get("notes"):
            s.notes_slide.notes_text_frame.text = str(sl["notes"])[:5000]
    prs.save(path)
    return merge_books(books)


def paper(spec):
    """DS-W: the look of a Word or PDF made without a company template (design.paper_look), and the brand
    kit's checked logo. Also kept in spec["_paper"] for the file card."""
    import design
    brand_dir = ENGINE.get("brand")
    brand = design.load_brand(brand_dir)
    look = design.paper_look(spec, brand)
    logo = design.logo_file(brand, brand_dir)
    spec["_paper"] = {"theme": look["label"], "colors": ["#" + look[k] for k in ("band", "head", "rule", "total")],
                      "fonts": [look["head_font"], look["body_font"]], "logo": bool(logo), "changed": look["changed"]}
    return look, logo


def pdf_page(spec, look=None, logo_url=""):
    """PDF-U1: the AI's spec → (one HTML page, words that must be in the PDF, formula books)."""
    from pdf_html import html_doc, is_rtl
    books, tables = [], []
    for b in spec.get("blocks") or []:
        if isinstance(b, dict) and "table" in b:
            rows = (b["table"] or {}).get("rows") or []
            if not rows:
                tables.append([])
                continue
            book = table_book(rows, f"Table{len(books) + 1}")
            books.append(book)
            sheet = list(book.sheets)[0]
            ncol = max(len(r) for r in rows)

            def shown(r, row, c):
                raw, style = cell_raw(row[c - 1]) if c <= len(row) else (None, {})
                return (cell_text(book, sheet, r, c, raw, style), bool(style.get("bold")))
            tables.append([[shown(r, row, c) for c in range(1, ncol + 1)] for r, row in enumerate(rows, 1)])
    texts = all_texts(spec)
    rtl = is_rtl(spec, texts)
    spec["rtl"] = rtl
    expect = [t for t in texts if not is_formula(t)] + [str(c[0]) for t in tables for row in t for c in row]
    return html_doc(spec, tables, rtl, look, logo_url), expect, books


def make_pdf(spec, path, template):
    """Printed by the browser engine (Arabic shaped, right to left); read back by pages.py in build()."""
    from pdf_html import PrintError, print_pdf
    look, logo_url = None, ""
    if not template:
        import base64
        look, logo = paper(spec)
        spec["_paper"]["fonts"] = ["IBM Plex Sans", "IBM Plex Sans Arabic"]  # the page is printed with the app's own fonts
        if logo:
            with open(logo[0], "rb") as f:
                logo_url = f"data:image/{logo[2]};base64," + base64.b64encode(f.read()).decode()
    page_html, expect, books = pdf_page(spec, look, logo_url)
    spec["_expect"] = expect
    page = os.path.join(os.path.dirname(path), "_page.html")
    with open(page, "w", encoding="utf-8") as f:
        f.write(page_html)
    try:
        print_pdf(ENGINE.get("browser", ""), page, path)
    except PrintError as ex:
        raise Refused(str(ex)) from ex
    finally:
        try:
            os.remove(page)
        except OSError:
            pass
    return merge_books(books)


ENGINE: dict = {}


MAKERS = {"xlsx": make_xlsx, "docx": make_docx, "pptx": make_pptx, "pdf": make_pdf}


def build(spec: dict, out_dir: str, templates_dir: str | None = None) -> dict:
    """Never raises: a refusal or error comes back as {"ok": false, ...}."""
    try:
        if not isinstance(spec, dict):
            raise Refused("bad_spec")
        kind = str(spec.get("type") or "").lower().lstrip(".")
        if kind not in TYPES:
            raise Refused("type", kind)
        size_check(spec)
        tidy_slides(spec)
        template = None
        if spec.get("template"):
            # only a plain file name inside the templates folder (no path can reach elsewhere)
            t = os.path.basename(str(spec["template"]))
            if not templates_dir or t != str(spec["template"]) or not t.lower().endswith("." + kind):
                raise Refused("template", str(spec["template"]))
            cand = os.path.join(templates_dir, t)
            if not os.path.isfile(cand) or os.path.islink(cand):
                raise Refused("template", t)
            template = cand
        if spec.get("_look") is not None and kind == "pptx" and not template:
            # DS3: the look Ali picked from the three pictures (code checks it is a real look)
            import design
            look = str(spec.get("_look"))
            if not design.valid_look(look, design.load_brand(ENGINE.get("brand"))) and look != "custom":
                raise Refused("look", look[:40])
            spec = design.apply_look(spec, look)
        name = safe_name(spec.get("name") or spec.get("title") or "", kind)
        path = os.path.join(out_dir, name)
        book = MAKERS[kind](spec, path, template)
        ok, bad = check_all(book)
        texts = all_texts(spec)
        money = is_money(spec, texts)
        look = {}
        if kind == "pdf":
            # DOC-U2/U3: read the made PDF back, page by page, before Ali sees it
            import pages as page_check
            look = page_check.check(path, spec.get("_expect") or [])
        if kind == "docx":
            # DOC-U4: the saved Word file's pages, drawn by LibreOffice and read back like a PDF
            if ENGINE.get("office"):
                import office_pages
                try:
                    look = office_pages.check_docx(ENGINE["office"], path)
                except office_pages.OfficeError as ex:
                    look = {"office": str(ex)}
            else:
                look = {"office": "office_missing"}  # the card offers LibreOffice (asks before any download)
        if kind == "pptx" and template:
            try:
                import slide_svg
                look["pictures"] = slide_svg.svg_data_urls(path, 4)  # a company-template deck is pictured too
            except Exception:  # noqa: BLE001 — no pictures is never a reason to lose the file
                pass
        if kind in ("docx", "pdf") and spec.get("_paper"):
            look["paper"] = spec["_paper"]  # DS-W: the look the page got, for the file card
        if kind == "pptx" and spec.get("_design"):
            # DS5: the saved deck is read back and scored before Ali sees it
            import design_check
            made = spec["_design"]
            expect = [t for t in texts if not is_formula(t)] + [str(x) for x in spec.get("_cells") or []]
            res = design_check.check_deck(path, expect, made["charts"])
            for pr in made["problems"]:
                pr["hard"] = True  # the engine could not draw something as written
            res["problems"] = made["problems"] + res["problems"]
            if made["problems"]:
                res["pass"] = False
                res["hard"] += len(made["problems"])
            look = {"design": {**res, "brief": made["brief"]}}
            try:
                import slide_svg
                look["pictures"] = slide_svg.svg_data_urls(path, 4)  # DS6: the card shows the real slides
            except Exception:  # noqa: BLE001 — no pictures is never a reason to lose the file
                look["pictures"] = []
        return {
            "ok": True, "type": kind, "name": name, "path": path, "size": os.path.getsize(path),
            "formulas": len(ok) + len(bad), "formulas_ok": len(ok),
            "failed": [{"where": (f["sheet"] + "!" if kind == "xlsx" else "") + f["cell"], "formula": f["formula"], "why": f["why"]} for f in bad][:50],
            "values": {(o["sheet"] + "!" if kind == "xlsx" else "") + o["cell"]: (money_text(o["value"]) if isinstance(o["value"], Fraction) else show(o["value"])) for o in ok[:200]},
            "money": money,
            "money_lines": money_view(book, ok) if money else [],
            "rtl": bool(spec.get("rtl")),
            **look,
        }
    except Refused as r:
        return {"ok": False, "refused": r.code, "detail": r.detail}
    except Exception as ex:  # noqa: BLE001 — a library can fail on odd input: say so, never crash
        return {"ok": False, "refused": "failed", "detail": type(ex).__name__ + ": " + str(ex)[:200]}


def looks(spec: dict, out_dir: str, shown: list, first: list) -> dict:
    """DS3/DS3b: the first slide made in three looks, as pictures of the real saved slides. Nothing is
    saved for Ali: each try is built in out_dir and removed by the caller."""
    try:
        if not isinstance(spec, dict) or str(spec.get("type") or "").lower() != "pptx":
            raise Refused("type")
        size_check(spec)
        tidy_slides(spec)
        import design
        import slide_svg
        brand = design.load_brand(ENGINE.get("brand"))
        picks, more = design.looks_for(spec, brand, shown, first)
        slides = [x for x in (spec.get("slides") or []) if isinstance(x, dict)][:1]
        if not slides:
            raise Refused("no_slides")
        out = []
        for k, lk in enumerate(picks):
            one = design.apply_look({**spec, "slides": slides}, lk)
            path = os.path.join(out_dir, f"look{k}.pptx")
            make_designed_pptx(one, path)  # the same drawing as the real deck (tables worked out the same way)
            made = one["_design"]
            out.append({"look": lk, "label": made["brief"]["theme"] if lk in design.THEMES or lk == "brand" else design.look_label(lk),
                        "colors": made["brief"]["colors"], "fonts": made["brief"]["fonts"][:2],
                        "picture": slide_svg.svg_data_urls(path, 1)[0]})
        return {"ok": True, "looks": out, "more": more}
    except Refused as r:
        return {"ok": False, "refused": r.code, "detail": r.detail}
    except Exception as ex:  # noqa: BLE001
        return {"ok": False, "refused": "failed", "detail": type(ex).__name__ + ": " + str(ex)[:200]}


def main() -> None:
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    for a in sys.argv[1:]:
        if a.startswith("--browser="):
            ENGINE["browser"] = a.split("=", 1)[1]
        if a.startswith("--office="):
            ENGINE["office"] = a.split("=", 1)[1]
        if a.startswith("--brand="):
            ENGINE["brand"] = a.split("=", 1)[1]
    out_dir = args[0]
    templates = args[1] if len(args) > 1 else None
    try:
        spec = json.loads(sys.stdin.read())
    except ValueError:
        print(json.dumps({"ok": False, "refused": "bad_spec"}))
        return
    lk = [a for a in sys.argv[1:] if a.startswith("--looks=")]
    if lk:
        # --looks=<shown,...>[;<first,...>]
        shown, _, first = lk[0].split("=", 1)[1].partition(";")
        print(json.dumps(looks(spec, out_dir, [x for x in shown.split(",") if x], [x for x in first.split(",") if x]), ensure_ascii=False))
        return
    print(json.dumps(build(spec, out_dir, templates), ensure_ascii=False))


if __name__ == "__main__":
    main()
