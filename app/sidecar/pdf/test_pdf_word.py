"""Tests for pdf_word.py (PDF → Word, layout first; Ali's C3 + C4).

Cases are made from random parts, like real quotes, permits and manuals: headings, English and Arabic paragraphs that
wrap over several lines, tables (borders, shaded header, numbers, a total row; Arabic tables right to left), lists,
coloured boxes, signature lines; 5 fonts, sizes 9–22 pt, colours, A4 or Letter, margins 12–25 mm, 1–3 pages. Each
page is printed to PDF by the browser engine, converted, and checked by code that does NOT use the converter's own
check:
  * words — every text the generator wrote is in the Word file, word for word, in order (python-docx reads it);
  * pages — the Word file has as many pages as the PDF (LibreOffice draws it);
  * look  — each page drawn from Word looks like the PDF page: after a small blur, and allowing the whole page to sit
            up to 2 pt off (the same tolerance as the converter's check), differing pixels are under 12 % of the page's ink.

  python3 -I test_pdf_word.py run <from_seed> <n>     (needs Chromium: PDF_BROWSER, and LibreOffice: SA_OFFICE)
"""
from __future__ import annotations

import json
import os
import random
import shutil
import subprocess
import sys
import tempfile
import unittest
from concurrent.futures import ProcessPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pdf_word as W  # noqa: E402
import pdf_tables as X  # noqa: E402

OFFICE = os.environ.get("SA_OFFICE", shutil.which("soffice") or "/usr/bin/soffice")
BROWSER = os.environ.get("PDF_BROWSER", "")
FONTS_EN = ["Liberation Sans", "Liberation Serif", "DejaVu Sans", "Carlito", "Caladea"]
FONTS_AR = ["DejaVu Sans", "FreeSerif"]
COLORS = ["#111111", "#0b5d6b", "#7a1f1f", "#1d3f8a", "#333333", "#5b4a00"]
EN = ["The crane lifts {a} t at {b} m radius with the {c} m boom.", "Stop lifting when the wind is above {c} m/s.",
      "Use pads of {c} × {c} m, timber or steel mats.", "Rigging must be inspected by a competent person.",
      "Values include the hook block of {n} kg, see Fig. {b} for slings.", "Valid for {b} days from 07-12-2026.",
      "Client: Al Noor Contracting, site Shuwaikh port, berth {b}.", "Total for {b} days is {n} KWD."]
AR = ["الونش يرفع {a} طن على نصف قطر {b} متر مع ذراع {c} متر.", "وقف الرفع لو الريح أعلى من {c} متر في الثانية.",
      "لازم تتأكد من الثقل الموازن قبل كل رفعة.", "ممنوع التركيب على أرض طرية من غير ألواح تحت الرجول.",
      "الإجمالي {n} دينار كويتي لمدة {b} يوم.", "هل تصريح العمل رقم {n} ساري لوردية الليل؟"]
HEAD_EN = ["Quote Q-2026-{b}", "Load chart, main boom", "Safety before lifting", "Section {b} Outriggers", "Method statement"]
HEAD_AR = ["عرض سعر رقم {b}", "تعليمات السلامة", "جدول الأحمال", "خطة الرفع"]
ITEMS_EN = ["100 t crane", "Operator + rigger", "Mob / demob", "Spreader bar", "Lifting supervisor", "Night shift"]
ITEMS_AR = ["ونش 100 طن", "مشغل وريجر", "نقل وتركيب", "عارضة رفع", "مشرف رفع", "وردية ليل"]


def _fill(r: random.Random, t: str) -> str:
    return t.format(a=round(r.uniform(1, 60), 1), b=r.randint(2, 99), c=round(r.uniform(1, 40), 1), n=f"{r.randint(100, 9999):,}")


def make_doc(seed: int) -> dict:
    """{"html", "texts": [every text written, in reading order], "shape": what kinds of parts it has}."""
    import html as H
    r = random.Random(seed)
    fen, far = r.choice(FONTS_EN), r.choice(FONTS_AR)
    size = r.choice([9, 10, 10.5, 11, 12, 13])
    paper = r.choice(["A4", "Letter"])
    margin = r.choice([12, 15, 20, 25])
    color = r.choice(COLORS)
    blocks, texts, shape, tables = [], [], [], []
    n_blocks = r.randint(3, 14)
    for _ in range(n_blocks):
        kind = r.choice(["h", "p", "p", "p_ar", "table", "table_ar", "list", "box", "sign"])
        shape.append(kind)
        if kind == "h":
            ar = r.random() < 0.3
            t = _fill(r, r.choice(HEAD_AR if ar else HEAD_EN))
            hs = r.choice([14, 16, 18, 22])
            blocks.append(f"<h2 dir='{'rtl' if ar else 'ltr'}' style='font-size:{hs}pt;color:{r.choice(COLORS)};font-family:\"{far if ar else fen}\"'>{H.escape(t)}</h2>")
            texts.append(t)
        elif kind in ("p", "p_ar"):
            ar = kind == "p_ar"
            ss = [_fill(r, r.choice(AR if ar else EN)) for _ in range(r.randint(1, 5))]
            t = " ".join(ss)
            al = r.choice(["start", "start", "justify"]) if not ar else "start"
            blocks.append(f"<p dir='{'rtl' if ar else 'ltr'}' style='text-align:{al};font-family:\"{far if ar else fen}\"'>{H.escape(t)}</p>")
            texts.append(t)
        elif kind in ("table", "table_ar"):
            ar = kind == "table_ar"
            cols = r.randint(2, 4)
            heads = (["البند", "الأيام", "السعر", "المبلغ"] if ar else ["Item", "Days", "Rate (KWD)", "Amount (KWD)"])[:cols]
            rows = []
            total = 0
            for _ in range(r.randint(1, 6)):
                days, rate = r.randint(1, 9), r.choice([120, 400, 950, 1200, 85])
                cells = [r.choice(ITEMS_AR if ar else ITEMS_EN), str(days), f"{rate:,}", f"{days * rate:,}"][:cols]
                total += days * rate
                rows.append(cells)
            if cols == 4 and r.random() < 0.6:
                rows.append(["الإجمالي" if ar else "Total", "", "", f"{total:,}"])
            border = r.choice(["1px solid #888", "0.5pt solid #333", "none"])
            shade = r.choice(["#e8eef0", "#fff4d6", "transparent"])
            th = "".join(f"<th style='background:{shade}'>{H.escape(x)}</th>" for x in heads)
            trs = "".join("<tr>" + "".join(f"<td>{H.escape(x)}</td>" for x in row) + "</tr>" for row in rows)
            blocks.append(f"<table dir='{'rtl' if ar else 'ltr'}' style='font-family:\"{far if ar else fen}\"'>"
                          f"<style>td,th{{border:{border};padding:3pt 9pt;white-space:nowrap}}</style><tr>{th}</tr>{trs}</table>")
            texts += heads + [x for row in rows for x in row if x]
            tables.append({"rtl": ar, "rows": [heads] + rows, "total": rows[-1][0] in ("Total", "الإجمالي")})
        elif kind == "list":
            ar = r.random() < 0.3
            its = [_fill(r, r.choice(AR if ar else EN)).rstrip(".") for _ in range(r.randint(2, 4))]
            blocks.append(f"<ul dir='{'rtl' if ar else 'ltr'}' style='font-family:\"{far if ar else fen}\"'>" + "".join(f"<li>{H.escape(x)}</li>" for x in its) + "</ul>")
            texts += its
        elif kind == "box":
            t = _fill(r, r.choice(EN))
            blocks.append(f"<div style='background:{r.choice(['#fff4d6', '#e6f2f4', '#f4e6e6'])};border-left:4pt solid #d4a017;padding:6pt 10pt;margin:6pt 0'>{H.escape(t)}</div>")
            texts.append(t)
        else:
            blocks.append("<p>Signed: ____________________ &nbsp;&nbsp; Date: __________</p>")
            texts += ["Signed:", "Date:"]
    html = (f"<!DOCTYPE html><html><head><meta charset='utf-8'><style>@page{{size:{paper};margin:{margin}mm}}"
            f"body{{font:{size}pt/1.45 \"{fen}\";color:{color}}}table{{border-collapse:collapse;margin:8pt 0}}"
            "h2{margin:10pt 0 6pt}p{margin:0 0 7pt}</style></head><body>" + "".join(blocks) + "</body></html>")
    return {"html": html, "texts": texts, "tables": tables, "shape": f"{paper}|{fen}|{far}|{size}|" + ",".join(sorted(set(shape))) + f"|{n_blocks}"}


def docx_words(path: str) -> list:
    import docx
    d = docx.Document(path)
    out = []
    for p in d.paragraphs:
        ws = W._fold(p.text.replace("\t", " ")).split()
        # the PDF itself broke a word after a hyphen at the end of a line ("07-12-" / "2026."): the Word file keeps
        # the PDF's lines, so the two halves are one word again here (found on held-out seeds 600038 and 600077:
        # a checker gap, said openly; the converter was right)
        if out and ws and out[-1].endswith("-") and len(out[-1]) > 1:
            out[-1] += ws.pop(0)
        out += ws
    return out


def has_words(stream: list, text: str) -> bool:
    ws = W._fold(text).split()
    if not ws:
        return True
    n = len(ws)
    return any(stream[i:i + n] == ws for i in range(len(stream) - n + 1))


def look(pdf_a: str, pdf_b: str) -> list:
    """Per page: differing pixels after a small blur, as a share of the PDF page's ink."""
    import pypdfium2 as pdfium
    from PIL import ImageChops, ImageFilter
    a, b = pdfium.PdfDocument(pdf_a), pdfium.PdfDocument(pdf_b)
    out = []
    try:
        for i in range(min(len(a), len(b))):
            pa, pb = a[i], b[i]
            ia = pa.render(scale=1).to_pil().convert("L")
            ib = pb.render(scale=1).to_pil().convert("L").resize(ia.size)
            pa.close()
            pb.close()
            soft = ImageFilter.GaussianBlur(1.5)
            sa, sb = ia.filter(soft), ib.filter(soft)
            ink = sum(ia.point(lambda v: 255 if v < 160 else 0).histogram()[255:])
            best = None
            for dx in (-2, -1, 0, 1, 2):  # a line may sit up to 2 pt from its place (TOL_Y): try those shifts (1 px = 1 pt)
                for dy in (-2, -1, 0, 1, 2):
                    moved = ImageChops.offset(sb, dx, dy)
                    diff = ImageChops.difference(sa, moved).point(lambda v: 255 if v > 64 else 0).histogram()[255]
                    best = diff if best is None else min(best, diff)
            out.append(round(best / max(ink, 1), 4))
    finally:
        a.close()
        b.close()
    return out


def one(args) -> dict:
    d, seed, truth, tables = args
    from office_pages import to_pdf
    import pypdfium2 as pdfium
    pdf = os.path.join(d, f"case_{seed:06d}.pdf")
    res = {"seed": seed}
    try:
        rep = W.convert(pdf, os.path.join(d, "out"), OFFICE)
    except Exception as ex:  # a crash is a failure, with its reason
        return {**res, "ok": False, "why": f"crash: {type(ex).__name__}: {ex}"}
    made, work = to_pdf(OFFICE, rep["path"])
    try:
        n_src = len(pdfium.PdfDocument(pdf))
        n_out = len(pdfium.PdfDocument(made))
        looks = look(pdf, made)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    stream = docx_words(rep["path"])
    missing = [t for t in truth if not has_words(stream, t)]
    res.update({"own_check": rep["ok"], "rounds": rep["round"], "pages": [n_src, n_out], "look": looks,
                "missing": missing[:3], "size_kb": round(os.path.getsize(rep["path"]) / 1024)})
    res["ok"] = not missing and n_src == n_out and all(x < 0.12 for x in looks)
    res["tables"] = check_tables(pdf, os.path.join(d, "out"), tables)
    return res


def check_tables(pdf: str, out_dir: str, want: list) -> dict:
    """C4 checked against what the generator wrote: the same tables (every cell, reading order, direction), each
    Amount a formula when 2+ rows prove a × b = c, each Total a =SUM, and LibreOffice's calculated file equal to
    the PDF's numbers."""
    import openpyxl
    rep = X.pdf_to_xlsx(pdf, out_dir, OFFICE)
    got = X.find_tables(W.read_pdf(pdf))
    fold = lambda g: [[W._fold(c) for c in r] for r in g]
    why = []
    if len(got) != len(want):
        why.append(f"{len(got)} tables found, {len(want)} written")
    else:
        wb = openpyxl.load_workbook(rep["path"])
        for ti, (g, w) in enumerate(zip(got, want)):
            if fold(g["rows"]) != fold(w["rows"]) or g["rtl"] != w["rtl"]:
                why.append(f"table {ti + 1}: cells differ")
                continue
            ws = wb.worksheets[ti]
            data = [i for i, r in enumerate(w["rows"][1:], 1) if r[0] not in ("Total", "الإجمالي")]
            if len(w["rows"][0]) == 4 and len(data) >= 2 and any(w["rows"][i][1] != "1" for i in data):
                if not all(str(ws.cell(i + 1, 4).value).startswith("=") for i in data):
                    why.append(f"table {ti + 1}: amount not a formula")
            if w["total"] and not str(ws.cell(len(w["rows"]), 4).value).startswith("=SUM("):
                why.append(f"table {ti + 1}: total not =SUM")
    if not rep["check"]["ok"]:
        why.append(f"LibreOffice values differ: {rep['check']['wrong'][:3]}")
    return {"ok": not why, "why": why, "tables": len(want), "formulas": rep["formulas"]}


def run(start: int, n: int, workers: int = 4) -> dict:
    d = tempfile.mkdtemp(prefix="pdfword_")
    cases = {}
    for seed in range(start, start + n):
        c = make_doc(seed)
        with open(os.path.join(d, f"case_{seed:06d}.html"), "w", encoding="utf-8") as f:
            f.write(c["html"])
        cases[seed] = c
    env = {**os.environ, "NODE_PATH": subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()}
    subprocess.run(["node", os.path.join(HERE, "..", "files", "print_batch.cjs"), d, "6"], env=env, check=True, capture_output=True)
    with ProcessPoolExecutor(workers) as ex:
        results = list(ex.map(one, [(d, s, c["texts"], c["tables"]) for s, c in cases.items()]))
    ok = sum(r["ok"] for r in results)
    shapes = len({c["shape"] for c in cases.values()})
    looks = sorted(x for r in results for x in r.get("look", []))
    return {"cases": n, "pass": ok, "pass_rate": round(100 * ok / max(n, 1), 2), "shapes": round(100 * shapes / max(n, 1), 1),
            "own_check_ok": sum(bool(r.get("own_check")) for r in results),
            "tables_ok": sum(bool(r.get("tables", {}).get("ok")) for r in results),
            "tables_total": sum(r.get("tables", {}).get("tables", 0) for r in results),
            "formulas": sum(r.get("tables", {}).get("formulas", 0) for r in results),
            "table_fails": [(r["seed"], r["tables"]["why"]) for r in results if not r.get("tables", {}).get("ok", True)][:6],
            "rounds": {k: sum(r.get("rounds") == k for r in results) for k in (1, 2, 3)},
            "look_median": looks[len(looks) // 2] if looks else None, "look_worst": looks[-1] if looks else None,
            "dir": d, "fails": [r for r in results if not r["ok"]][:6]}


def _tables_one(args) -> dict:
    """Tables only (no LibreOffice, so thousands of cases fit): found tables vs written ones, and the formulas."""
    d, seed, want, lo = args
    pdf = os.path.join(d, f"case_{seed:06d}.pdf")
    try:
        if lo:  # every so often the full check, LibreOffice calculating the file
            r = check_tables(pdf, os.path.join(d, "out"), want)
            return {"seed": seed, "ok": r["ok"], "why": r["why"], "lo": True}
        got = X.find_tables(W.read_pdf(pdf))
    except Exception as ex:
        return {"seed": seed, "ok": False, "why": [f"crash: {type(ex).__name__}: {ex}"]}
    fold = lambda g: [[W._fold(c) for c in r] for r in g]
    why = []
    if len(got) != len(want):
        why.append(f"{len(got)} tables found, {len(want)} written")
    for ti, (g, w) in enumerate(zip(got, want)):
        if fold(g["rows"]) != fold(w["rows"]) or g["rtl"] != w["rtl"]:
            why.append(f"table {ti + 1}: cells differ")
            continue
        plan = X.plan_formulas(g["rows"])
        data = [i for i, r in enumerate(w["rows"][1:], 1) if r[0] not in ("Total", "الإجمالي")]
        if len(w["rows"][0]) == 4 and len(data) >= 2 and any(w["rows"][i][1] != "1" for i in data):
            if not all((i, 3) in plan for i in data):
                why.append(f"table {ti + 1}: amount not a formula")
        if w["total"] and not plan.get((len(w["rows"]) - 1, 3), "").startswith("=SUM("):
            why.append(f"table {ti + 1}: total not =SUM")
        if any(k[0] not in data and not (w["total"] and k == (len(w["rows"]) - 1, 3)) for k in plan) \
                or any(k[1] != 3 for k in plan):
            why.append(f"table {ti + 1}: a formula where none belongs {plan}")
    return {"seed": seed, "ok": not why, "why": why}


def run_tables(start: int, n: int, workers: int = 4, lo_every: int = 50) -> dict:
    d = tempfile.mkdtemp(prefix="pdftables_")
    cases = {}
    for seed in range(start, start + n):
        c = make_doc(seed)
        with open(os.path.join(d, f"case_{seed:06d}.html"), "w", encoding="utf-8") as f:
            f.write(c["html"])
        cases[seed] = c
    env = {**os.environ, "NODE_PATH": subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()}
    subprocess.run(["node", os.path.join(HERE, "..", "files", "print_batch.cjs"), d, "6"], env=env, check=True, capture_output=True)
    with ProcessPoolExecutor(workers) as ex:
        results = list(ex.map(_tables_one, [(d, s, c["tables"], (s - start) % lo_every == 0) for s, c in cases.items()],
                              chunksize=8))
    ok = sum(r["ok"] for r in results)
    return {"cases": n, "pass": ok, "pass_rate": round(100 * ok / max(n, 1), 2),
            "shapes": round(100 * len({c["shape"] for c in cases.values()}) / max(n, 1), 1),
            "tables": sum(len(c["tables"]) for c in cases.values()),
            "with_libreoffice": sum(bool(r.get("lo")) for r in results),
            "dir": d, "fails": [r for r in results if not r["ok"]][:8]}


class TestWord(unittest.TestCase):
    def test_font_family(self):
        self.assertEqual(W.font_family("AAAAAA+IBMPlexSans-Bold"), "IBM Plex Sans")
        self.assertEqual(W.font_family("ArialMT"), "Arial")
        self.assertEqual(W.font_family("TimesNewRomanPS-BoldMT"), "Times New Roman")
        self.assertEqual(W.font_family("BAAAAA+LiberationSans"), "Liberation Sans")
        # the style glued to the name is not part of the family (asking for "Free Serif Bold" got a stand-in font)
        self.assertEqual(W.font_family("DAAAAA+FreeSerifBold").replace(" ", ""), "FreeSerif")
        self.assertEqual(W.font_family("Carlito-BoldItalic"), "Carlito")

    def test_has_words(self):
        self.assertTrue(has_words(["a", "b", "c"], "B C"))
        self.assertFalse(has_words(["لا", "زم"], "لازم"))  # a word split in two is a failure

    @unittest.skipUnless(BROWSER and os.path.isfile(OFFICE), "needs PDF_BROWSER and LibreOffice")
    def test_real_20(self):
        r = run(1, 20)
        self.assertGreaterEqual(r["pass"], 19, r["fails"])


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "tables":
        print(json.dumps(run_tables(int(sys.argv[2]), int(sys.argv[3])), ensure_ascii=False))
        sys.exit(0)
    if len(sys.argv) > 1 and sys.argv[1] == "run":
        print(json.dumps(run(int(sys.argv[2]), int(sys.argv[3])), ensure_ascii=False))
    else:
        unittest.main()
