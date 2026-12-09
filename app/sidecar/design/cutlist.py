"""Kitchen builder: the cutting list by code (helper Task 45; FULL_PLAN §9.7 A, PRINCIPLES §6: "100 % exact, because real
wood is cut from it"). Engine only; the 3D view and the AI layout come later.

Units in, parts out. Every size is worked out with exact fractions (no rounding drift) from the rules below, which are
named constants so they can be changed in one place (Ali, as the designer, may want other ones):

  carcass   sides run full height; bottom (and the top) fit BETWEEN the sides
            side        2 × (h × d)                   front edge banded
            bottom      1 × ((w − 2t) × d)            front edge banded
            top         wall/tall: 1 × ((w − 2t) × d), front banded; base: 2 rails ((w − 2t) × 100), the front one banded
            shelf       n × ((w − 2t − 2) × (d − 20)) front edge banded (2 mm play, set back 20 mm)
            back        1 × ((w − 2) × (h − 2))       in back board (3 mm), no banding
  fronts    3 mm gaps; all four edges banded
            doors       n × ((h − 3) × ((w − 3n) / n))
            drawers     n × (((h − 3n) / n) × (w − 3))
  drawer    box depth = d − 50 rounded DOWN to a 50 mm runner length; box height = front height − 60;
  boxes     sides 2 × (depth × box h), front+back 2 × ((w − 2t − 26 − 2t) × box h), top edges banded;
            bottom 1 × ((w − 2t − 26) × depth) in back board. (26 mm = the two runners.)
  rounding  a part size that isn't a whole 0.5 mm is rounded DOWN to 0.5 mm (only fronts and drawer parts can be:
            the gaps take the difference). Inputs are kept exact.
  sheets    an honest simple rule, NOT a nesting plan: sheets = ROUNDUP(parts area × 1.15 / sheet area), sheet
            2440 × 1220 mm; every part must fit a sheet (turned if needed), else it is refused.
  banding   metres = exact edge lengths; "to buy" adds 20 mm per banded edge for trimming.

Sizes can be typed in any usual way: 600, "600mm", "60 cm", "0.6 m", "٦٠٠", "٠٫٦ م", "60 سم", "1,200 mm" (a plain number
is millimetres; "0,6 m" is a decimal comma, "1,200" with three digits after the comma is a thousands comma).
"""
from __future__ import annotations

import csv
import io
import math
import re
from fractions import Fraction as F

T = F(18)              # carcass board thickness, mm
BACK_T = F(3)          # back board (HDF) thickness, mm
GAP = F(3)             # gap around fronts, mm
SHELF_PLAY = F(2)
SHELF_BACK = F(20)
RAIL = F(100)
RUNNERS = F(26)
BOX_LOSS = F(60)       # drawer box is lower than its front
RUNNER_STEP = F(50)
EDGE_TRIM = F(20)      # extra banding per edge for trimming
SHEET = (F(2440), F(1220))
WASTE = F(115, 100)
DEFAULTS = {"base": (F(720), F(560)), "wall": (F(720), F(320)), "tall": (F(2100), F(560))}

_AR = str.maketrans("٠١٢٣٤٥٦٧٨٩۰۱۲۳۴۵۶۷۸۹٫٬", "01234567890123456789.,")
_UNITS = {"mm": 1, "مم": 1, "ملم": 1, "cm": 10, "سم": 10, "m": 1000, "م": 1000, "متر": 1000, "": 1}


def to_mm(v) -> F:
    """A size typed any usual way → exact millimetres. Refuses what it can't read for sure."""
    if isinstance(v, (int, F)):
        return F(v)
    if isinstance(v, float):
        return F(str(v))
    s = re.sub(r"[​-‏‪-‮⁦-⁩﻿]", "", str(v)).translate(_AR).strip().lower()
    m = re.fullmatch(r"([0-9][0-9.,\s]*)\s*([a-z؀-ۿ]*)\.?", s)
    if not m or m.group(2) not in _UNITS:
        raise ValueError(f"can't read the size {v!r}")
    num = m.group(1).replace(" ", "")
    if "," in num:
        if re.fullmatch(r"\d{1,3}(,\d{3})+(\.\d+)?", num):
            num = num.replace(",", "")
        elif num.count(",") == 1 and "." not in num:
            num = num.replace(",", ".")
        else:
            raise ValueError(f"can't read the size {v!r}")
    if num.count(".") > 1 or num.endswith("."):
        raise ValueError(f"can't read the size {v!r}")
    return F(num) * _UNITS[m.group(2)]


def half_down(x: F) -> F:
    return F(math.floor(x * 2), 2)


def unit(kind: str, w, h=None, d=None, shelves: int = 0, doors: int = 0, drawers: int = 0, name: str = "") -> dict:
    if kind not in DEFAULTS:
        raise ValueError("unit kind must be base, wall or tall")
    dh, dd = DEFAULTS[kind]
    u = {"kind": kind, "w": to_mm(w), "h": dh if h is None else to_mm(h), "d": dd if d is None else to_mm(d),
         "shelves": int(shelves), "doors": int(doors), "drawers": int(drawers), "name": name}
    if doors and drawers:
        raise ValueError("a unit has doors or drawers, not both (stack two units instead)")
    if u["w"] <= 2 * T + RUNNERS + 2 * T + 50 and drawers:
        raise ValueError("too narrow for drawers")
    if u["w"] <= 2 * T + 50 or u["h"] <= 100 or u["d"] <= 100 or min(shelves, doors, drawers) < 0 or doors > 4 or drawers > 6:
        raise ValueError("unit size or counts out of range")
    if drawers and u["d"] - 50 < RUNNER_STEP:
        raise ValueError("too shallow for drawers")
    return u


def parts(u: dict) -> list[dict]:
    """The parts of one unit. Each: part, material, length, width, count, band_l (edges along the length banded),
    band_w (edges along the width banded)."""
    w, h, d, k = u["w"], u["h"], u["d"], u["kind"]
    inner = w - 2 * T
    board, back = f"Board {T} mm", f"Back {BACK_T} mm"
    out = []

    def add(part, mat, length, width, count, bl, bw):
        if count:
            out.append({"unit": u.get("name") or k, "part": part, "material": mat, "length": half_down(length),
                        "width": half_down(width), "count": count, "band_l": bl, "band_w": bw})

    add("side", board, h, d, 2, 1, 0)
    add("bottom", board, inner, d, 1, 1, 0)
    if k == "base":
        add("top rail (front)", board, inner, RAIL, 1, 1, 0)
        add("top rail (back)", board, inner, RAIL, 1, 0, 0)
    else:
        add("top", board, inner, d, 1, 1, 0)
    add("shelf", board, inner - SHELF_PLAY, d - SHELF_BACK, u["shelves"], 1, 0)
    add("back", back, w - 2, h - 2, 1, 0, 0)
    if u["doors"]:
        n = u["doors"]
        add("door", board, h - GAP, (w - GAP * n) / n, n, 2, 2)
    if u["drawers"]:
        n = u["drawers"]
        fh = (h - GAP * n) / n
        add("drawer front", board, fh, w - GAP, n, 2, 2)
        depth = math.floor((d - 50) / RUNNER_STEP) * RUNNER_STEP
        bh = fh - BOX_LOSS
        if bh <= 0:
            raise ValueError("drawers too low for a box")
        add("drawer side", board, depth, bh, 2 * n, 1, 0)
        add("drawer front/back", board, inner - RUNNERS - 2 * T, bh, 2 * n, 1, 0)
        add("drawer bottom", back, inner - RUNNERS, depth, n, 0, 0)
    for p in out:
        if p["length"] <= 0 or p["width"] <= 0:
            raise ValueError(f"{p['part']} has no size")
        L, W = sorted((p["length"], p["width"]), reverse=True)
        if not (L <= SHEET[0] and W <= SHEET[1]):
            raise ValueError(f"{p['part']} {p['length']} × {p['width']} mm is bigger than a sheet")
    return out


def cutlist(units: list[dict]) -> dict:
    """All parts of a kitchen, same parts joined, and the totals per material."""
    joined: dict[tuple, dict] = {}
    for u in units:
        for p in parts(u):
            key = (p["part"], p["material"], p["length"], p["width"], p["band_l"], p["band_w"])
            if key in joined:
                joined[key]["count"] += p["count"]
                joined[key]["units"].append(p["unit"])
            else:
                joined[key] = {**p, "units": [p["unit"]]}
    rows = sorted(joined.values(), key=lambda p: (p["material"], -p["length"], -p["width"], p["part"]))
    totals = {}
    for p in rows:
        t = totals.setdefault(p["material"], {"area_m2": F(0), "band_m": F(0), "edges": 0, "pieces": 0})
        t["area_m2"] += p["length"] * p["width"] * p["count"] / 1_000_000
        t["band_m"] += (p["band_l"] * p["length"] + p["band_w"] * p["width"]) * p["count"] / 1000
        t["edges"] += (p["band_l"] + p["band_w"]) * p["count"]
        t["pieces"] += p["count"]
    for t in totals.values():
        t["sheets"] = math.ceil(t["area_m2"] * WASTE / (SHEET[0] * SHEET[1] / 1_000_000))
        t["band_buy_m"] = t["band_m"] + t["edges"] * EDGE_TRIM / 1000
    return {"rows": rows, "totals": totals}


def mm(x: F) -> str:
    return str(int(x)) if x == int(x) else f"{float(x):.1f}"


def to_csv(c: dict) -> str:
    out = io.StringIO()
    w = csv.writer(out, lineterminator="\r\n")
    w.writerow(["Part", "Material", "Length mm", "Width mm", "Count", "Long edges banded", "Short edges banded", "Units"])
    for p in c["rows"]:
        w.writerow([p["part"], p["material"], mm(p["length"]), mm(p["width"]), p["count"], p["band_l"], p["band_w"], " + ".join(p["units"])])
    return out.getvalue()


def to_xlsx(c: dict, path: str) -> dict:
    """One sheet per material, real formulas: area = L × W × count / 1,000,000, banding = (edges × length) × count /
    1000, totals with SUM, sheets with ROUNDUP. Returns the cells (for the formula check)."""
    from openpyxl import Workbook
    wb = Workbook()
    wb.remove(wb.active)
    cells: dict[str, dict] = {}
    for mat in sorted(c["totals"]):
        ws = wb.create_sheet(mat[:31])
        sheet = {}

        def put(r, col, v):
            ws.cell(r, col, v)
            sheet[(r, col)] = v
        for i, h in enumerate(["Part", "Length mm", "Width mm", "Count", "Area m²", "Long edges", "Short edges", "Banding m"], 1):
            put(1, i, h)
        r = 2
        for p in [p for p in c["rows"] if p["material"] == mat]:
            put(r, 1, p["part"])
            put(r, 2, float(p["length"]))
            put(r, 3, float(p["width"]))
            put(r, 4, p["count"])
            put(r, 5, f"=B{r}*C{r}*D{r}/1000000")
            put(r, 6, p["band_l"])
            put(r, 7, p["band_w"])
            put(r, 8, f"=(F{r}*B{r}+G{r}*C{r})*D{r}/1000")
            r += 1
        last = r - 1
        put(r, 1, "Total")
        put(r, 4, f"=SUM(D2:D{last})")
        put(r, 5, f"=SUM(E2:E{last})")
        put(r, 8, f"=SUM(H2:H{last})")
        put(r + 1, 1, "Sheets 2440 × 1220 (+15 %)")
        put(r + 1, 5, f"=ROUNDUP(E{r}*1.15/(2.44*1.22),0)")
        put(r + 2, 1, "Banding to buy m (+20 mm per edge)")
        put(r + 2, 8, f"=H{r}+(SUMPRODUCT(F2:F{last},D2:D{last})+SUMPRODUCT(G2:G{last},D2:D{last}))*0.02")
        cells[ws.title] = sheet
    wb.save(path)
    return cells
