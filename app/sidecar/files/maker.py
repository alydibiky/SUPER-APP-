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
A cell may be a number, text, a formula ("=B2*C2"), null, or {"v": ..., "bold": true, "fmt": "#,##0"}.
Tables in Word, PDF and PowerPoint may use formulas too: A1 is the table's top-left cell. Code works
every formula out (formulas.py); the document shows code's value, and the report lists what failed.

Usage: python -I maker.py <out_dir> [templates_dir]   (writes <out_dir>/<safe name>, nothing else)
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
        out += [sl.get("title") or ""] + (sl.get("bullets") or [])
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


def make_docx(spec, path, template):
    import docx
    from docx.enum.text import WD_ALIGN_PARAGRAPH
    from docx.oxml import OxmlElement
    d = docx.Document(template) if template else docx.Document()
    rtl = bool(spec.get("rtl"))
    books = []

    def para(p):
        if rtl:
            _bidi_docx(p)
            p.alignment = WD_ALIGN_PARAGRAPH.RIGHT
        return p
    if spec.get("title"):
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
                    para(p)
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
    from pptx import Presentation
    from pptx.util import Inches, Pt
    prs = Presentation(template) if template else Presentation()
    rtl = bool(spec.get("rtl"))
    books = []

    def rtl_para(p):
        if rtl:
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


def make_pdf(spec, path, template):
    if any(ARABIC.search(t) for t in all_texts(spec)) or spec.get("rtl"):
        # Arabic in a PDF needs letter shaping and right-to-left order: waiting for Ali's choice
        raise Refused("arabic_pdf")
    from reportlab.lib import colors
    from reportlab.lib.pagesizes import A4
    from reportlab.lib.styles import getSampleStyleSheet
    from reportlab.platypus import ListFlowable, ListItem, Paragraph, SimpleDocTemplate, Spacer, Table, TableStyle
    from xml.sax.saxutils import escape
    st = getSampleStyleSheet()
    story, books = [], []
    if spec.get("title"):
        story.append(Paragraph(escape(str(spec["title"])[:300]), st["Title"]))
    for b in spec.get("blocks") or []:
        if "h1" in b:
            story.append(Paragraph(escape(str(b["h1"])[:300]), st["Heading1"]))
        elif "h2" in b:
            story.append(Paragraph(escape(str(b["h2"])[:300]), st["Heading2"]))
        elif "p" in b:
            story.append(Paragraph(escape(str(b["p"])), st["BodyText"]))
        elif "bullets" in b:
            story.append(ListFlowable([ListItem(Paragraph(escape(str(x)), st["BodyText"])) for x in b["bullets"][:500]], bulletType="bullet"))
        elif "table" in b:
            rows = b["table"].get("rows") or []
            if not rows:
                continue
            book = table_book(rows, f"Table{len(books) + 1}")
            books.append(book)
            sheet = list(book.sheets)[0]
            ncol = max(len(r) for r in rows)
            data = [[cell_text(book, sheet, r, c, *(cell_raw(row[c - 1]) if c <= len(row) else (None, {}))) for c in range(1, ncol + 1)] for r, row in enumerate(rows, 1)]
            t = Table(data, repeatRows=1)
            t.setStyle(TableStyle([("GRID", (0, 0), (-1, -1), 0.5, colors.grey), ("FONTNAME", (0, 0), (-1, 0), "Helvetica-Bold"),
                                   ("VALIGN", (0, 0), (-1, -1), "TOP")]))
            story.append(t)
        story.append(Spacer(1, 6))
    SimpleDocTemplate(path, pagesize=A4, title=str(spec.get("title") or "")[:200]).build(story or [Spacer(1, 1)])
    return merge_books(books)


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
        name = safe_name(spec.get("name") or spec.get("title") or "", kind)
        path = os.path.join(out_dir, name)
        book = MAKERS[kind](spec, path, template)
        ok, bad = check_all(book)
        texts = all_texts(spec)
        money = is_money(spec, texts)
        return {
            "ok": True, "type": kind, "name": name, "path": path, "size": os.path.getsize(path),
            "formulas": len(ok) + len(bad), "formulas_ok": len(ok),
            "failed": [{"where": (f["sheet"] + "!" if kind == "xlsx" else "") + f["cell"], "formula": f["formula"], "why": f["why"]} for f in bad][:50],
            "values": {(o["sheet"] + "!" if kind == "xlsx" else "") + o["cell"]: (money_text(o["value"]) if isinstance(o["value"], Fraction) else show(o["value"])) for o in ok[:200]},
            "money": money,
            "money_lines": money_view(book, ok) if money else [],
            "rtl": bool(spec.get("rtl")),
        }
    except Refused as r:
        return {"ok": False, "refused": r.code, "detail": r.detail}
    except Exception as ex:  # noqa: BLE001 — a library can fail on odd input: say so, never crash
        return {"ok": False, "refused": "failed", "detail": type(ex).__name__ + ": " + str(ex)[:200]}


def main() -> None:
    out_dir = sys.argv[1]
    templates = sys.argv[2] if len(sys.argv) > 2 else None
    try:
        spec = json.loads(sys.stdin.read())
    except ValueError:
        print(json.dumps({"ok": False, "refused": "bad_spec"}))
        return
    print(json.dumps(build(spec, out_dir, templates), ensure_ascii=False))


if __name__ == "__main__":
    main()
