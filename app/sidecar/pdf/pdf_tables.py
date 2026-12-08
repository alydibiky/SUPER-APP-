"""Tables in a PDF → an Excel file (Ali's pick C4, 2026-12-07), with the sums and products as real formulas.

How a table is found (on the lines pdf_word.read_page gives, each already cut into cells where words are far apart):
  1. Rows: lines next to each other that have 2 or more cells. A gap much bigger than the rows' own spacing (the
     space between two tables) starts a new table.
  2. Columns: cells that overlap left-right across the rows belong to one column ("Amount (KWD)" over "1,200").
     A row with two cells in one column, or a "column" of only list bullets, means it is not a table.
  3. A table cut by a page break continues on the next page when the columns line up.
Numbers become numbers ("1,200" → 1200, shown as 1,200; Arabic digits too). Formulas are written ONLY when code
checks them on the PDF's own numbers (the AI-does-the-work / code-checks-the-exact-things rule):
  • a column where EVERY row with numbers has a × b = c (2 rows or more) → c is written as =A2*B2;
  • a "Total / الإجمالي" row whose number is exactly the sum of the numbers above it → =SUM(D2:D5).
check_xlsx then asks LibreOffice (run as a separate program, nothing leaves the computer) to calculate the file and
compares every cell with the PDF: a formula that gives another number than the PDF is a failure.

Libraries already in the app: openpyxl (MIT). LibreOffice (MPL-2.0) is only RUN, like office_pages.py.
"""
from __future__ import annotations

import csv
import glob
import os
import re
import shutil
import subprocess
import tempfile

TOTAL_WORDS = ("total", "grand total", "subtotal", "sub-total", "sum", "الإجمالي", "الاجمالي", "إجمالي", "اجمالي",
               "المجموع", "مجموع", "الإجمالى", "الاجمالى")
_MARK = re.compile(r"^([•◦▪●○■□\-–*]|\d{1,3}[.)]|[A-Za-z][.)]|[٠-٩]{1,3}[.)])$")
_EAST = str.maketrans("٠١٢٣٤٥٦٧٨٩۰۱۲۳۴۵۶۷۸۹٫٬", "01234567890123456789.,")
_NUM = re.compile(r"^[-−]?(\d{1,3}(,\d{3})+|\d+)(\.\d+)?$")


def number(s: str):
    """'1,200' → (1200, '#,##0'); '12.5' → (12.5, '0.0'); '٣٠' → (30, '0'); anything else → None."""
    t = s.strip().translate(_EAST).replace("−", "-")
    if not _NUM.match(t):
        return None
    dec = len(t.split(".")[1]) if "." in t else 0
    v = float(t.replace(",", ""))
    if dec == 0:
        v = int(v)
    fmt = ("#,##0" if "," in t else "0") + ("." + "0" * dec if dec else "")
    return v, fmt


def _is_total(label: str) -> bool:
    t = " ".join(label.lower().replace(":", " ").split())
    return t in TOTAL_WORDS or any(t.startswith(w + " ") for w in TOTAL_WORDS)


def _columns(rows: list) -> list | None:
    """rows: [[seg, …], …] → [(x0, x1) per column, left to right], or None when the cells don't make clean columns."""
    spans = sorted((s["x0"], s["x1"]) for r in rows for s in r)
    cols = []
    for a, b in spans:
        if cols and a <= cols[-1][1]:  # overlaps the column so far
            cols[-1][1] = max(cols[-1][1], b)
        else:
            cols.append([a, b])
    for r in rows:  # each row: at most one cell per column
        hit = [next(i for i, c in enumerate(cols) if c[0] <= (s["x0"] + s["x1"]) / 2 <= c[1]) for s in r]
        if len(set(hit)) != len(hit):
            return None
    return [tuple(c) for c in cols]


def _grid(rows: list, cols: list) -> list:
    out = []
    for r in rows:
        cells = [""] * len(cols)
        for s in r:
            i = next(i for i, c in enumerate(cols) if c[0] <= (s["x0"] + s["x1"]) / 2 <= c[1])
            cells[i] = s["text"]
        out.append(cells)
    return out


def _table_ok(grid: list) -> bool:
    if len(grid) < 2 or len(grid[0]) < 2:
        return False
    if all(r == grid[0] for r in grid):  # the same row again and again ("Signed: ____  Date: ____" twice): not a table
        return False
    real = 0
    for c in range(len(grid[0])):
        vals = [r[c] for r in grid if r[c]]
        if vals and not all(_MARK.match(v) for v in vals) and len(vals) >= 2:
            real += 1
    return real >= 2


def _parts(pg: dict) -> list:
    """A page's runs of lines with 2+ cells, cut into tables: [{"lines": [...], "start", "end"}] (start / end: the
    run is the first / last text on the page, so it may go on from the page before / to the next page)."""
    lines = []
    for L in pg["lines"]:  # two pieces on the same baseline are one line (a browser cut a header at "الأ|يام")
        if lines and abs(L["base"] - lines[-1]["base"]) < 0.2 * L["size"] and len(L["segs"]) and len(lines[-1]["segs"]):
            segs = []
            for sg in sorted(lines[-1]["segs"] + L["segs"], key=lambda s: s["x0"]):
                if segs and sg["x0"] - segs[-1]["x1"] < 0.15 * L["size"]:  # touching: one word cut in two
                    a_, rtl = segs[-1], sg.get("rtl") or segs[-1].get("rtl")
                    segs[-1] = {**a_, "text": sg["text"] + a_["text"] if rtl else a_["text"] + sg["text"],
                                "x1": max(a_["x1"], sg["x1"])}
                else:
                    segs.append(sg)
            lines[-1] = {**lines[-1], "segs": segs}
        else:
            lines.append(L)
    groups, cur = [], []
    for L in lines:
        if len(L["segs"]) < 2:
            if cur:
                groups.append(cur)
            cur = []
            continue
        if cur and L["base"] - cur[-1]["base"] > 3 * L["size"]:  # far below: a new table
            groups.append(cur)
            cur = []
        cur.append(L)
    if cur:
        groups.append(cur)
    out, todo = [], groups[::-1]
    while todo:
        g = todo.pop()
        gaps = [b_["base"] - a_["base"] for a_, b_ in zip(g, g[1:])]
        med = sorted(gaps)[(len(gaps) - 1) // 2] if gaps else 0  # the lower middle: of 2 gaps, the smaller
        # two tables one under the other: the space between them is bigger than the rows' own spacing
        # (a table's margin added to a row's height: 1.36 x at 13 pt, 1.45 x at 9 pt, measured on printed pages)
        cut = max(range(len(gaps)), key=lambda i: gaps[i]) if gaps else None
        if cut is not None and len(gaps) >= 2 and gaps[cut] > 1.25 * med:
            todo += [g[cut + 1:], g[:cut + 1]]
            continue
        cols = _columns([L["segs"] for L in g])
        if cols and not _lined_up([L["segs"] for L in g], cols):
            cols = None
        texts = [[x["text"] for x in L["segs"]] for L in g]
        same_rows = cols and g[0] is lines[0] and len(g) >= 2 and all(r == texts[0] for r in texts)
        # rows that are all the same at the TOP of a page may be the end of a table from the page before ("مشرف رفع 1"
        # twice): kept whole here; alone they are still no table (find_tables checks again after joining)
        if cut is not None and len(g) >= 2 and not same_rows and (not cols or not _table_ok(_grid([L["segs"] for L in g], cols))):
            todo += [g[cut + 1:], g[:cut + 1]]  # not clean as one: try it as two at its widest gap
            continue
        if cols:
            out.append({"lines": g, "start": g[0] is lines[0], "end": g[-1] is lines[-1]})
    return out


def _lined_up(rows: list, cols: list, tol: float = 3.0) -> bool:
    """Below the first row (a header may be centred), the cells of each column share their left edge, their right
    edge or their middle: a "Signed: ____  Date: ____" line under a "Total" row only overlaps it, it is no row of it."""
    head = all(number(s["text"]) is None for s in rows[0])  # a header has no numbers ("Total 3,200" is no header)
    body = rows[1:] if head else rows
    for c in cols:
        cells = [s for r in body for s in r if c[0] <= (s["x0"] + s["x1"]) / 2 <= c[1]]
        if len(cells) < 2:
            continue
        if not any(max(f(s) for s in cells) - min(f(s) for s in cells) <= tol
                   for f in (lambda s: s["x0"], lambda s: s["x1"], lambda s: (s["x0"] + s["x1"]) / 2)):
            return False
    return True


def _aligned(row: list, rows: list, tol: float = 3.0) -> bool:
    """A part of one row joins a table only if each of its cells lines up with a cell of that table: a 2-column
    table's last row is not the first row of the 4-column table after it."""
    mid = lambda c: (c["x0"] + c["x1"]) / 2  # noqa: E731
    for s in row:  # its left edge, right edge or middle (a number in an Arabic table sits on the right)
        if not any(abs(s["x0"] - o["x0"]) <= tol or abs(s["x1"] - o["x1"]) <= tol or abs(mid(s) - mid(o)) <= tol
                   for r in rows for o in r):
            return False
    return True


def find_tables(pages: list) -> list:
    """[{"page", "rows": [[cell text, …]] in READING order (an Arabic table's first column is its right-most),
    "rtl", "cols": [(x0, x1)]}] for every table on the pages (pdf_word.read_page / read_pdf output)."""
    parts = []
    for pi, pg in enumerate(pages):
        for t in _parts(pg):
            parts.append({**t, "page": pi, "page_last": pi, "rows": [L["segs"] for L in t["lines"]]})
    # a table cut by a page break: it is the last text on its page, the next page starts with its other part, and
    # the two parts' cells still make clean columns together (the same page layout puts them at the same places).
    # Even a part of ONE row (a header left alone at the bottom, a last row alone at the top) is joined.
    merged = []
    for t in parts:
        p = merged[-1] if merged else None
        # (a next part that starts with the same first row is a NEW table with the same header, not the rest: kept
        # apart; a header Word repeats on each page then gives two sheets, each whole, nothing lost)
        if p and p["end"] and t["start"] and t["page"] == p["page_last"] + 1 \
                and [x["text"] for x in t["rows"][0]] != [x["text"] for x in p["rows"][0]]:
            both = p["rows"] + t["rows"]
            cols = _columns(both)
            na, nb = len(_columns(p["rows"])), len(_columns(t["rows"]))
            # the same number of columns on both sides (a 2-column table ending a page and a 4-column one starting
            # the next are two tables); only a part of one row may have fewer (its empty cells: a "Total" row)
            one = p["rows"] if len(p["rows"]) == 1 else t["rows"] if len(t["rows"]) == 1 else None
            other = t["rows"] if one is p["rows"] else p["rows"]
            if cols and (na == nb == len(cols) or (one is not None and max(na, nb) == len(cols) and _aligned(one[0], other))):
                p["rows"], p["page_last"], p["end"] = both, t["page"], t["end"]
                continue
        merged.append(dict(t))
    found = []
    for t in merged:
        cols = _columns(t["rows"])
        grid = _grid(t["rows"], cols)
        if not _table_ok(grid):
            continue
        # which way the table reads: decided by its cells with letters (numbers are drawn left to right in
        # both, so "85", "9" outvoted "وردية ليل" and turned an Arabic table's columns around)
        cells = [s for r in t["rows"] for s in r if any(ch.isalpha() for ch in s["text"])]
        rtl = sum(s["rtl"] for s in cells) > len(cells) / 2
        if rtl:
            grid = [r[::-1] for r in grid]
        found.append({"page": t["page"], "rows": grid, "rtl": rtl, "cols": cols})
    return found


def plan_formulas(rows: list) -> dict:
    """{(row, col): formula} for the products and totals that the PDF's own numbers prove (row/col from 0)."""
    from openpyxl.utils import get_column_letter as L_
    nums = [[number(c) for c in r] for r in rows]
    val = [[n[0] if n else None for n in r] for r in nums]
    ncol = len(rows[0])
    out = {}
    totals = {i for i, r in enumerate(rows) if any(c and number(c) is None and _is_total(c) for c in r)}
    data = [i for i in range(len(rows)) if i not in totals]
    # a × b = c in every data row that has all three (2 rows or more), and no data row where it fails. One product
    # per column; a column that is a product is never an input of another (that could loop: C=B*D while D=B*C),
    # and a column of only 1s proves nothing (1 × 400 = 400 in every row).
    made, used = set(), set()
    ones = {c for c in range(ncol) if all(val[i][c] in (None, 1) for i in data)}
    for c in range(ncol - 1, -1, -1):
        if c in used:
            continue
        for a in range(ncol):
            for b in range(a + 1, ncol):
                if c in made or c in (a, b) or {a, b} & made or {a, b} & ones:
                    continue
                have = [i for i in data if None not in (val[i][a], val[i][b], val[i][c])]
                if len(have) < 2 or any(val[i][c] is not None and (val[i][a] is None or val[i][b] is None) for i in data):
                    continue
                if all(abs(val[i][a] * val[i][b] - val[i][c]) < 0.005 for i in have):
                    for i in have:
                        out[(i, c)] = f"={L_(a + 1)}{i + 1}*{L_(b + 1)}{i + 1}"
                    made.add(c)
                    used.update((a, b))
    # totals (a row labelled Total / الإجمالي): the number is exactly the sum of the column's numbers above it,
    # since the last total
    start = 0
    for t in sorted(totals):
        for c in range(ncol):
            if val[t][c] is None:
                continue
            above = [i for i in range(start, t) if i not in totals and val[i][c] is not None]
            if above and abs(sum(val[i][c] for i in above) - val[t][c]) < 0.005 \
                    and above == list(range(above[0], above[-1] + 1)):
                out[(t, c)] = f"=SUM({L_(c + 1)}{above[0] + 1}:{L_(c + 1)}{above[-1] + 1})"
        start = t + 1
    return out


def write_xlsx(tables: list, out: str) -> list:
    """One sheet per table. Returns, per table, the formulas written {(row, col): formula}."""
    from openpyxl import Workbook
    from openpyxl.styles import Font
    from openpyxl.utils import get_column_letter
    wb = Workbook()
    wb.remove(wb.active)
    plans = []
    if not tables:
        ws = wb.create_sheet("No tables")
        ws["A1"] = "No tables were found in this PDF."
    for ti, t in enumerate(tables):
        ws = wb.create_sheet(f"Table {ti + 1} (p{t['page'] + 1})")
        ws.sheet_view.rightToLeft = t["rtl"]
        plan = plan_formulas(t["rows"])
        plans.append(plan)
        head = all(number(c) is None for c in t["rows"][0] if c)
        for ri, r in enumerate(t["rows"]):
            for ci, txt in enumerate(r):
                cell = ws.cell(row=ri + 1, column=ci + 1)
                n = number(txt) if txt else None
                if (ri, ci) in plan:
                    cell.value = plan[(ri, ci)]
                    cell.number_format = n[1] if n else "General"
                elif n:
                    cell.value, cell.number_format = n
                elif txt:
                    cell.value = txt
                if ri == 0 and head or any(_is_total(x) for x in r if x and number(x) is None):
                    cell.font = Font(bold=True)
        for ci in range(len(t["rows"][0])):
            w = max(len(r[ci]) for r in t["rows"])
            ws.column_dimensions[get_column_letter(ci + 1)].width = min(60, max(8, w + 3))
    wb.save(out)
    return plans


def check_xlsx(path: str, tables: list, soffice: str) -> dict:
    """LibreOffice calculates the file (every formula) and saves each sheet as text; every cell must read as the PDF
    has it (numbers compared as numbers). {"ok", "cells", "wrong": [(table, row, col, pdf, excel)]}."""
    work = tempfile.mkdtemp(prefix="xlsxchk_")
    try:
        # CSV, UTF-8 (76), formatted as shown off, every sheet to its own file (-1)
        flt = 'csv:Text - txt - csv (StarCalc):44,34,76,1,,0,false,true,false,false,false,-1'
        subprocess.run([soffice, "--headless", "--norestore", f"-env:UserInstallation=file://{work}/profile",
                        "--convert-to", flt, "--outdir", work, path], capture_output=True, timeout=180, check=False)
        base = os.path.splitext(os.path.basename(path))[0]
        files = glob.glob(os.path.join(work, base + "*.csv"))
        wrong, n = [], 0
        for ti, t in enumerate(tables):
            name = f"Table {ti + 1} (p{t['page'] + 1})"
            f = next((x for x in files if x.endswith(f"-{name}.csv")), None)
            if f is None and len(tables) == 1 and len(files) == 1:
                f = files[0]
            if f is None:
                wrong.append((ti, -1, -1, name, "sheet missing"))
                continue
            with open(f, encoding="utf-8") as fh:
                got = list(csv.reader(fh))
            for ri, r in enumerate(t["rows"]):
                for ci, want in enumerate(r):
                    n += 1
                    have = got[ri][ci] if ri < len(got) and ci < len(got[ri]) else ""
                    a, b = number(want) if want else None, number(have) if have else None
                    same = (abs(a[0] - b[0]) < 0.005) if (a and b) else (" ".join(want.split()) == " ".join(have.split()))
                    if not same:
                        wrong.append((ti, ri, ci, want, have))
        return {"ok": not wrong, "cells": n, "wrong": wrong[:10]}
    finally:
        shutil.rmtree(work, ignore_errors=True)


def pdf_to_xlsx(pdf_path: str, out_dir: str, soffice: str | None = None) -> dict:
    """PDF → "<name>.xlsx" with its tables; checked by LibreOffice when soffice is given."""
    from pdf_word import read_pdf
    tables = find_tables(read_pdf(pdf_path))
    os.makedirs(out_dir, exist_ok=True)
    out = os.path.join(out_dir, os.path.splitext(os.path.basename(pdf_path))[0] + ".xlsx")
    plans = write_xlsx(tables, out)
    rep = {"path": out, "tables": len(tables), "formulas": sum(len(p) for p in plans)}
    if soffice:
        rep["check"] = check_xlsx(out, tables, soffice)
    return rep
