"""Cutting list (cutlist.py) against a separate simple calculation.

Random kitchens (1-12 units: base/wall/tall, widths 250-1200 mm incl. half millimetres, own heights/depths, shelves,
doors or drawers), sizes typed the HARD way ("60 cm", "0.6 m", "600mm", "٦٠٠", "٠٫٦ م", "60 سم", "60,5 cm", "1,200 mm",
extra spaces, an invisible mark). Some units are impossible (doors and drawers together, too narrow, "60 inch", "6o0")
and must be refused. The model works in whole tenths of a millimetre with integer division (a different way from
cutlist.py's fractions) and must give the same parts, counts, edge banding, areas and sheets. Every 25th kitchen the
Excel file is written and its formulas recalculated by the app's own formula checker (files/formulas.py), and the CSV
is read back.
  python3 -I test_cutlist.py <seed> <n>        (pytest: 2,500 kitchens + broken versions caught)
"""
from __future__ import annotations

import csv
import io
import math
import os
import random
import sys
import tempfile
import unittest
from collections import Counter
from fractions import Fraction as F

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "files"))
import cutlist as CL  # noqa: E402
import formulas  # noqa: E402

AR = str.maketrans("0123456789.", "٠١٢٣٤٥٦٧٨٩٫")


def typed(r: random.Random, tenths: int) -> str | int:
    """A size in tenths of a mm, typed one of many ways (always exactly that size)."""
    mm = F(tenths, 10)
    s = str(mm.numerator // mm.denominator) if mm.denominator == 1 else f"{float(mm):.1f}"
    k = r.randrange(11)
    if k == 0 and mm.denominator == 1:
        return int(mm)
    if k == 1:
        return s + "mm"
    if k == 2:
        return s + " mm"
    if k == 3 and (mm * 10) % 10 == 0 or k == 3 and tenths % 10 == 0:
        cm = F(tenths, 100)
        return (str(int(cm)) if cm.denominator == 1 else f"{float(cm):g}") + " cm"
    if k == 4 and tenths % 100 == 0:
        return f"{float(F(tenths, 10000)):g} m"
    if k == 5:
        return s.translate(AR)
    if k == 6 and tenths % 100 == 0:
        return f"{float(F(tenths, 10000)):g}".translate(AR) + " م"
    if k == 7 and tenths % 10 == 0:
        cm = F(tenths, 100)
        return (str(int(cm)) if cm.denominator == 1 else f"{float(cm):g}").replace(".", ",") + " سم"
    if k == 8 and mm >= 1000 and mm.denominator == 1:
        return f"{int(mm):,} mm"
    if k == 9:
        return "  " + s + " ‏"
    return s


# ---- the model, in integer tenths of a millimetre
def hd(num: int, den: int = 1) -> int:
    """(num/den) tenths → rounded DOWN to 0.5 mm (5 tenths), result in tenths."""
    return (num // (5 * den)) * 5 if num >= 0 else -((-num + 5 * den - 1) // (5 * den)) * 5


def model_parts(kind, w, h, d, shelves, doors, drawers):
    t, back_t = 180, 30
    inner = w - 2 * t
    B, K = "Board 18 mm", "Back 3 mm"
    out = [("side", B, h, d, 2, 1, 0), ("bottom", B, inner, d, 1, 1, 0)]
    if kind == "base":
        out += [("top rail (front)", B, inner, 1000, 1, 1, 0), ("top rail (back)", B, inner, 1000, 1, 0, 0)]
    else:
        out += [("top", B, inner, d, 1, 1, 0)]
    if shelves:
        out.append(("shelf", B, inner - 20, d - 200, shelves, 1, 0))
    out.append(("back", K, w - 20, h - 20, 1, 0, 0))
    if doors:
        out.append(("door", B, h - 30, hd(w - 30 * doors, doors), doors, 2, 2))
    if drawers:
        fh_num, fh_den = h - 30 * drawers, drawers
        fh = hd(fh_num, fh_den)
        depth = ((d - 500) // 500) * 500
        bh = hd(fh_num - 600 * fh_den, fh_den)
        out += [("drawer front", B, fh, w - 30, drawers, 2, 2), ("drawer side", B, depth, bh, 2 * drawers, 1, 0),
                ("drawer front/back", B, inner - 260 - 2 * t, bh, 2 * drawers, 1, 0),
                ("drawer bottom", K, inner - 260, depth, drawers, 0, 0)]
    return [(p, m, hd(L), hd(W), c, bl, bw) for p, m, L, W, c, bl, bw in out]


def model(units):
    rows = Counter()
    for u in units:
        for p, m, L, W, c, bl, bw in model_parts(*u):
            rows[(p, m, L, W, bl, bw)] += c
    tot = {}
    for (p, m, L, W, bl, bw), c in rows.items():
        t = tot.setdefault(m, [0, 0, 0])
        t[0] += L * W * c            # area in tenths²
        t[1] += (bl * L + bw * W) * c  # banding in tenths
        t[2] += (bl + bw) * c
    out = {}
    for m, (a, b, e) in tot.items():
        sheets = -(-(a * 115) // (100 * 24400 * 12200))
        out[m] = {"area_m2": F(a, 100_000_000), "band_m": F(b, 10_000), "sheets": sheets, "band_buy_m": F(b + e * 200, 10_000)}
    return rows, out


def make(r: random.Random):
    units, typed_units, bad = [], [], False
    for _ in range(r.randint(1, 12)):
        kind = r.choice(["base", "base", "wall", "tall"])
        w = r.choice([3000, 4000, 4500, 5000, 6000, 8000, 9000, 10000, 12000, r.randint(500, 2400) * 5])
        dh, dd = {"base": (7200, 5600), "wall": (7200, 3200), "tall": (21000, 5600)}[kind]
        h = dh if r.random() < 0.6 else r.choice([dh, 6800, 7600, 9000, 18000, 22000]) if kind != "wall" else r.choice([3600, 7200, 9000])
        d = dd if r.random() < 0.6 else r.choice([3000, 3500, 5000, 5800, 6000])
        shelves = r.randint(0, 4)
        doors = drawers = 0
        if r.random() < 0.6:
            doors = r.randint(1, 2)
        elif kind == "base":
            drawers = r.randint(1, 4)
        args = dict(w=typed(r, w), h=typed(r, h) if r.random() < 0.7 else None, d=typed(r, d) if r.random() < 0.7 else None,
                    shelves=shelves, doors=doors, drawers=drawers)
        if args["h"] is None:
            h = dh
        if args["d"] is None:
            d = dd
        k = r.random()
        if k < 0.03:
            args["doors"], args["drawers"] = 1, 2
            bad = True
        elif k < 0.05:
            args["w"] = r.choice(["60 inch", "6o0", "60..5 cm", "", "cm"])
            bad = True
        elif k < 0.06 and drawers:
            args["w"] = typed(r, 900)
            bad = True
        units.append((kind, w, h, d, shelves, doors, drawers))
        typed_units.append((kind, args))
    return units, typed_units, bad


def run(seed: int, n: int, mod=CL):
    r = random.Random(seed)
    wrong, shapes = [], set()
    for i in range(n):
        units, tu, bad = make(r)
        shapes.add((len(units) > 6, bad, tuple(sorted({u[0] for u in units})), any(u[6] for u in units), any(u[5] == 2 for u in units)))
        try:
            got = mod.cutlist([mod.unit(k, **a) for k, a in tu])
        except ValueError as e:
            if not bad:
                wrong.append(f"#{i} refused a good kitchen: {e}  {tu}")
            continue
        if bad:
            wrong.append(f"#{i} accepted an impossible kitchen {tu}")
            continue
        rows, tot = model(units)
        g = Counter()
        for p in got["rows"]:
            g[(p["part"], p["material"], int(p["length"] * 10), int(p["width"] * 10), p["band_l"], p["band_w"])] += p["count"]
            if p["length"] * 10 != int(p["length"] * 10) or p["length"] * 2 != int(p["length"] * 2):
                wrong.append(f"#{i} size not on 0.5 mm: {p}")
        if g != rows:
            wrong.append(f"#{i} parts differ: {sorted((g - rows).items())[:3]} / {sorted((rows - g).items())[:3]}")
            continue
        for m, t in tot.items():
            gt = got["totals"][m]
            for k in ("area_m2", "band_m", "sheets", "band_buy_m"):
                if gt[k] != t[k]:
                    wrong.append(f"#{i} {m} {k}: {gt[k]} want {t[k]}")
        if i % 25 == 0:
            with tempfile.TemporaryDirectory() as tmp:
                cells = mod.to_xlsx(got, os.path.join(tmp, "k.xlsx"))
            book = formulas.Book(cells)
            for sheet, cs in cells.items():
                last = max(rr for rr, cc in cs)
                total_row = last - 2
                area, band = book.value(sheet, total_row, 5), book.value(sheet, total_row, 8)
                sheets, buy = book.value(sheet, last - 1, 5), book.value(sheet, last, 8)
                t = tot[sheet]
                if (area, band, sheets, buy) != (t["area_m2"], t["band_m"], t["sheets"], t["band_buy_m"]):
                    wrong.append(f"#{i} Excel {sheet}: {area} {band} {sheets} {buy} vs {t}")
            back = list(csv.reader(io.StringIO(mod.to_csv(got))))
            if sum(int(x[4]) for x in back[1:]) != sum(rows.values()):
                wrong.append(f"#{i} CSV count differs")
    return wrong, shapes


class CutlistTest(unittest.TestCase):
    def test_kitchens(self):
        wrong, shapes = run(20261209, int(os.environ.get("CUT_N", 2500)))
        self.assertEqual(wrong[:5], [])

    def test_sizes_typed_many_ways(self):
        for s, want in [("600", 600), ("600mm", 600), ("60 cm", 600), ("0.6 m", 600), ("٦٠٠", 600), ("٠٫٦ م", 600),
                        ("60 سم", 600), ("60,5 cm", 605), ("1,200 mm", 1200), ("  600.5 ‏", F(1201, 2)), (600, 600)]:
            self.assertEqual(CL.to_mm(s), want, s)
        for s in ["60 inch", "6o0", "1,20,0", "", "m", "0.6.0 m"]:
            with self.assertRaises(ValueError, msg=s):
                CL.to_mm(s)

    def test_broken_versions_are_caught(self):
        import importlib
        for name, change in [("rounds half up", lambda m: setattr(m, "half_down", lambda x: F(round(x * 2), 2))),
                             ("no shelf play", lambda m: setattr(m, "SHELF_PLAY", F(0))),
                             ("no waste in sheets", lambda m: setattr(m, "WASTE", F(1)))]:
            m = importlib.reload(importlib.import_module("cutlist"))
            change(m)
            wrong, _ = run(11, 400, m)
            self.assertTrue(wrong, f"broken version '{name}' was not caught")
        importlib.reload(CL)


if __name__ == "__main__":
    if len(sys.argv) == 3:
        wrong, shapes = run(int(sys.argv[1]), int(sys.argv[2]))
        print(f"cutting list: {sys.argv[2]} kitchens, seed {sys.argv[1]}: {len(wrong)} wrong, {len(shapes)} shapes")
        print("\n".join(wrong[:10]))
    else:
        unittest.main()
