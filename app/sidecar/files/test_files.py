"""Files tests (F-AI, F-U1–U4). Run: python -I test_files.py   (env FILES_N / FILES_FROM for bigger runs)

Answers come from how each case was BUILT, never from formulas.py: a random quote (items, days, rates
with 0–2 decimals, discount %, VAT %) → the expected line totals, subtotal, discount, VAT and total are
worked out here with Fraction; the formulas are written in many shapes (HARD: spaces, lower case, $A$1,
";" separators, 'Sheet'!A1, nested ROUND/IF/SUM, ranges written backwards); the file is built for real
and opened again with its own library.
"""
import json
import os
import random
import re
import sys
import tempfile
import unittest
from fractions import Fraction

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import formulas as F  # noqa: E402
import maker  # noqa: E402

# PDF-U1: PDFs are printed by a browser engine (Edge on Windows; Chromium while developing)
BROWSER = os.environ.get("SA_BROWSER", "/opt/pw-browsers/chromium")
maker.ENGINE["browser"] = BROWSER

N = int(os.environ.get("FILES_N", "2500"))
FROM = int(os.environ.get("FILES_FROM", "1"))


def money(r):
    whole = r.randint(50, 25000)
    return Fraction(whole) + r.choice([Fraction(0), Fraction(0), Fraction(1, 2), Fraction(1, 4), Fraction(r.randint(1, 99), 100)])


def num_text(v: Fraction):
    """How the AI writes a number in the spec: an int, a float, or text with commas."""
    if v.denominator == 1:
        return int(v)
    return float(v) if v.denominator in (2, 4, 5, 10, 20, 25, 50, 100) else str(float(v))


def xround(x: Fraction, d=2):
    q = Fraction(10) ** d
    y = abs(x) * q
    n = y.numerator // y.denominator + (1 if y - y.numerator // y.denominator >= Fraction(1, 2) else 0)
    return (1 if x >= 0 else -1) * Fraction(n) / q


def ref(r, col, row, hard, sheet=None):
    a = f"{col}{row}"
    if hard and r.random() < 0.25:
        a = r.choice([f"${col}${row}", f"${col}{row}", f"{col}${row}"])
    if hard and r.random() < 0.15:
        a = a.lower()
    if sheet and r.random() < 0.3:
        a = (f"'{sheet}'!" if " " in sheet or r.random() < 0.5 else f"{sheet}!") + a
    return a


def fn(r, name, hard):
    return name.lower() if hard and r.random() < 0.2 else name


def sep(r, hard):
    return r.choice([",", ";", ", ", " ; "]) if hard else ","


def sp(r, hard):
    return r.choice(["", " ", "  "]) if hard else ""


def make_case(seed, hard):
    r = random.Random(seed)
    sheet = r.choice(["Quote", "Sheet1", "Al Sayer", "عرض"])
    n = r.randint(1, 8)
    rows = [["Item", "Days", "Rate", "Total"]]
    want = {}
    subtotal = Fraction(0)
    for i in range(n):
        days, rate = r.randint(1, 30), money(r)
        row = i + 2
        kind = r.randrange(3)
        if kind == 0:
            f = f"={ref(r, 'B', row, hard, sheet)}{sp(r, hard)}*{sp(r, hard)}{ref(r, 'C', row, hard, sheet)}"
        elif kind == 1:
            f = f"={fn(r, 'PRODUCT', hard)}({ref(r, 'B', row, hard)}{sep(r, hard)}{ref(r, 'C', row, hard)})"
        else:
            f = f"={fn(r, 'ROUND', hard)}({ref(r, 'B', row, hard)}*{ref(r, 'C', row, hard)}{sep(r, hard)}2)"
        total = days * rate if kind < 2 else xround(days * rate)
        rows.append([r.choice(["LTM 1100", "Grove GMK5250", "ونش 50 طن", "Demag AC 300", "Sany STC500"]), days, num_text(rate), f])
        want[f"D{row}"] = total
        subtotal += total
    last = n + 1
    a, b = ("D2", f"D{last}") if not (hard and r.random() < 0.2) else (f"D{last}", "D2")  # backwards range
    rows.append(["Subtotal", None, None, f"={fn(r, 'SUM', hard)}({a}:{b})"])
    sub_row = last + 1
    want[f"D{sub_row}"] = subtotal
    disc = Fraction(r.choice([0, 5, 10, 12.5]))
    vat = Fraction(r.choice([0, 5, 14, 15]))
    rows.append(["Discount", None, num_text(disc / 100) if r.random() < 0.5 else f"{float(disc):g}%", f"=-{fn(r, 'ROUND', hard)}(D{sub_row}*C{sub_row + 1}{sep(r, hard)}2)"])
    want[f"D{sub_row + 1}"] = -xround(subtotal * disc / 100)
    after = subtotal - xround(subtotal * disc / 100)
    rows.append(["VAT", None, float(vat / 100), f"={fn(r, 'ROUND', hard)}((D{sub_row}+D{sub_row + 1})*C{sub_row + 2}{sep(r, hard)}2)"])
    want[f"D{sub_row + 2}"] = xround(after * vat / 100)
    total = after + xround(after * vat / 100)
    rows.append(["Total", None, None, f"={fn(r, 'SUM', hard)}(D{sub_row}{sep(r, hard)}D{sub_row + 1}{sep(r, hard)}D{sub_row + 2})"])
    want[f"D{sub_row + 3}"] = total
    big = sub_row + 4
    rows.append(["Big job?", None, None, f'={fn(r, "IF", hard)}(D{sub_row + 3}>=10000{sep(r, hard)}"yes"{sep(r, hard)}"no")'])
    want[f"D{big}"] = "yes" if total >= 10000 else "no"
    return sheet, rows, want


def evaluator_case(seed, hard):
    """formulas.py alone: every cell's value equals the built answer."""
    sheet, rows, want = make_case(seed, hard)
    cells = {}
    for i, row in enumerate(rows, 1):
        for j, v in enumerate(row, 1):
            if v is not None:
                cells[(i, j)] = v
    book = F.Book({sheet: cells})
    ok, bad = F.check_all(book)
    if bad:
        return f"seed {seed}: failed {bad[:2]}"
    got = {o["cell"]: o["value"] for o in ok}
    for k, v in want.items():
        if got.get(k) != v:
            return f"seed {seed} {k}: got {got.get(k)} want {v} ({rows})"
    return None


def file_case(seed, hard, out):
    """The whole maker: build the real file, open it again, compare."""
    sheet, rows, want = make_case(seed, hard)
    r = random.Random(seed * 7)
    kind = r.choice(["xlsx", "xlsx", "docx", "pptx", "pdf"])
    spec = {"type": kind, "name": f"Quote {seed}", "money": True}
    if kind == "xlsx":
        spec["sheets"] = [{"name": sheet, "rows": rows}]
    elif kind == "pptx":
        spec["slides"] = [{"title": "Quote", "table": {"rows": rows}}]
    else:
        spec["blocks"] = [{"h1": "Quote"}, {"table": {"rows": rows}}]
    if kind == "pdf":  # English only in a PDF for now (Arabic waits for Ali's choice)
        for row in rows:
            if isinstance(row[0], str) and maker.ARABIC.search(row[0]):
                row[0] = "Crane 50 t"
    if kind != "xlsx":  # a table: references are to the table itself, so drop sheet names
        for row in rows:
            if isinstance(row[3], str):
                row[3] = re.sub(r"(?:'[^']+'|[^\s(=,;*+]+)!", "", row[3])
    res = maker.build(json.loads(json.dumps(spec)), out)
    if not res.get("ok"):
        return f"seed {seed} {kind}: {res}"
    if res["formulas"] != len(want) or res["formulas_ok"] != len(want) or res["failed"]:
        return f"seed {seed} {kind}: {res['formulas_ok']}/{res['formulas']} {res['failed'][:2]}"
    total_cell = max((k for k in want if isinstance(want[k], Fraction)), key=lambda k: int(k[1:]))
    if res["money_lines"][-1][0] != "Total" or res["money_lines"][-1][1] != maker.money_text(want[total_cell]):
        return f"seed {seed} {kind}: money lines end {res['money_lines'][-1]} want Total {maker.money_text(want[total_cell])}"
    path = res["path"]
    if kind == "xlsx":
        import openpyxl
        wb = openpyxl.load_workbook(path)
        ws = wb.worksheets[0]
        for k in want:
            if ws[k].value != rows[int(k[1:]) - 1][3]:
                return f"seed {seed}: formula not kept in {k}"
        if not wb.calculation.fullCalcOnLoad:
            return f"seed {seed}: Excel won't recalculate on open"
    elif kind == "docx":
        import docx
        t = docx.Document(path).tables[0]
        got = t.cell(len(rows) - 2, 3).text
        if got != maker.money_text(want[total_cell]):
            return f"seed {seed} docx total {got} want {maker.money_text(want[total_cell])}"
    elif kind == "pptx":
        from pptx import Presentation
        tbl = next(s for s in Presentation(path).slides[0].shapes if s.has_table).table
        if tbl.cell(len(rows) - 2, 3).text != maker.money_text(want[total_cell]):
            return f"seed {seed} pptx total wrong"
    else:
        with open(path, "rb") as f:
            if not f.read(5) == b"%PDF-":
                return f"seed {seed}: not a PDF"
    os.remove(path)
    return None


class Files(unittest.TestCase):
    def test_alis_quote(self):
        """Ali's example: LTM 1100 for 5 days at 1,200 KWD + Grove 3 days at 850.5, VAT 15 %."""
        out = tempfile.mkdtemp()
        res = maker.build({"type": "xlsx", "name": "Quote Al-Sayer", "money": True, "sheets": [{"name": "Quote", "rows": [
            ["Item", "Days", "Rate (KWD)", "Total"], ["LTM 1100", 5, 1200, "=B2*C2"], ["Grove GMK", 3, 850.5, "=B3*C3"],
            ["Subtotal", None, None, "=SUM(D2:D3)"], ["VAT 15%", None, None, "=ROUND(D4*0.15,2)"], ["Total", None, None, "=D4+D5"]]}]}, out)
        self.assertEqual((res["formulas"], res["formulas_ok"], res["failed"]), (5, 5, []))
        self.assertEqual(res["money_lines"][-1][:2], ["Total", "9,834.23"])
        self.assertEqual(res["values"]["Quote!D5"], "1,282.73")

    def test_failures_are_named(self):
        out = tempfile.mkdtemp()
        res = maker.build({"type": "xlsx", "name": "x", "sheets": [{"rows": [[1, "=A1/0", "=XLOOKUP(1,A1,A1)", "=D1", "=C1"]]}]}, out)
        why = {f["where"].split("!")[1]: f["why"] for f in res["failed"]}
        self.assertEqual(why["B1"], "#DIV/0!")
        self.assertTrue(why["C1"].startswith("#UNCHECKED XLOOKUP"))
        self.assertTrue(why["D1"].startswith("#CIRCULAR!") or why["E1"].startswith("#CIRCULAR!"))
        self.assertEqual(res["formulas_ok"], 0)

    def test_excel_rules(self):
        b = F.Book({"S": {(1, 1): "=-2^2", (1, 2): "=ROUND(2.5,0)", (1, 3): "=ROUND(-2.5,0)", (1, 4): "=0.1+0.2",
                          (1, 5): "=SUM(A2:B2)", (2, 1): "7", (2, 2): 3, (1, 6): '=SUM(1,"2")', (1, 7): "=ROUNDUP(1.201,2)",
                          (1, 8): "=ROUNDDOWN(-1.209,2)", (1, 9): "=50%", (1, 10): '="LTM "&1100', (1, 11): "=MOD(-7,3)",
                          (1, 12): "=AVERAGE(B2,4)", (1, 13): "=IF(AND(1,0),1,2)", (1, 14): "=COUNTA(A2:C2)"}})
        v = {o["cell"]: o["value"] for o in F.check_all(b)[0]}
        self.assertEqual(v["A1"], 4)                      # Excel: unary minus before ^
        self.assertEqual((v["B1"], v["C1"]), (3, -3))     # half away from zero
        self.assertEqual(v["D1"], Fraction(3, 10))        # exact, no 0.30000000000000004
        self.assertEqual(v["E1"], 3)                      # text "7" in a range is not counted (Excel)
        self.assertEqual(v["F1"], 3)                      # text typed in the formula is
        self.assertEqual((v["G1"], v["H1"]), (Fraction("1.21"), Fraction("-1.2")))
        self.assertEqual((v["I1"], v["J1"], v["K1"]), (Fraction(1, 2), "LTM 1100", 2))
        self.assertEqual((v["L1"], v["M1"], v["N1"]), (Fraction(7, 2), 2, 2))
        self.assertEqual([F.text_number(t) for t in ["10%", "12.5 %", "1,200.50", "-3", "1,20", "abc", "10%%"]],
                         [Fraction(1, 10), Fraction(1, 8), Fraction("1200.5"), -3, None, None, None])

    def test_names_and_templates_are_safe(self):
        out = tempfile.mkdtemp()
        tpl = tempfile.mkdtemp()
        for bad in ["../../etc/passwd", "C:\\Windows\\system32\\x", ".hidden", "CON", "a<b>c|d?.xlsx", ""]:
            res = maker.build({"type": "pdf", "name": bad, "blocks": [{"p": "x"}]}, out)
            self.assertTrue(res["ok"], res)
            self.assertEqual(os.path.dirname(res["path"]), out)
            self.assertFalse(os.path.basename(res["path"]).startswith("."))
        for t in ["../x.docx", "/etc/x.docx", "missing.docx", "a.xlsx"]:
            self.assertEqual(maker.build({"type": "docx", "template": t, "blocks": [{"p": "x"}]}, out, tpl).get("refused"), "template", t)
        self.assertEqual(maker.build({"type": "exe"}, out)["refused"], "type")
        # PDF-U1 (Ali 2026-12-06): Arabic PDFs are made now (they were refused before his pick)
        res = maker.build({"type": "pdf", "title": "عرض سعر"}, out)
        self.assertTrue(res["ok"], res)
        self.assertTrue(res["rtl"])
        self.assertEqual(res["problems"], [])
        # no browser engine on the laptop: refused with a reason, nothing made
        maker.ENGINE["browser"] = "/no/such/browser"
        try:
            self.assertEqual(maker.build({"type": "pdf", "title": "x"}, tempfile.mkdtemp())["refused"], "pdf_engine")
        finally:
            maker.ENGINE["browser"] = BROWSER

    def test_template_is_used(self):
        import docx
        tpl = tempfile.mkdtemp()
        d = docx.Document()
        d.sections[0].header.paragraphs[0].text = "Adrighem and Aldibiki · letterhead"
        d.save(os.path.join(tpl, "Letter.docx"))
        res = maker.build({"type": "docx", "template": "Letter.docx", "name": "Offer", "blocks": [{"p": "Dear Al-Sayer Group"}]}, tempfile.mkdtemp(), tpl)
        self.assertTrue(res["ok"], res)
        self.assertEqual(docx.Document(res["path"]).sections[0].header.paragraphs[0].text, "Adrighem and Aldibiki · letterhead")

    def test_rtl(self):
        import docx
        import openpyxl
        out = tempfile.mkdtemp()
        r = maker.build({"type": "docx", "rtl": True, "name": "عرض", "blocks": [{"p": "السادة مجموعة الساير"}, {"table": {"rows": [["البند", "الإجمالي"], ["ونش", 1200]]}}]}, out)
        xml = docx.Document(r["path"]).element.xml
        self.assertIn("w:bidi", xml)
        self.assertIn("w:bidiVisual", xml)
        r = maker.build({"type": "xlsx", "rtl": True, "name": "عرض", "sheets": [{"rows": [["البند", "الإجمالي"]]}]}, out)
        self.assertTrue(openpyxl.load_workbook(r["path"]).worksheets[0].sheet_view.rightToLeft)

    def test_money_safety_net(self):
        """The AI forgot money:true, but the file has KWD in it: Ali still sees the numbers first (F-U3)."""
        out = tempfile.mkdtemp()
        r = maker.build({"type": "xlsx", "name": "q", "sheets": [{"rows": [["Rate (KWD)", 1200, "=B1*5"]]}]}, out)
        self.assertTrue(r["money"])
        self.assertEqual(r["money_lines"], [["Rate (KWD)", "6,000", "C1"]])

    def run_gen(self, fn, n, *args):
        bad, start = [], FROM * 1_000_003
        for s in range(n):
            m = fn(start + s, s % 2 == 1, *args)
            if m:
                bad.append(m)
        print(f"{fn.__name__}: {n - len(bad)}/{n} (half HARD)")
        self.assertEqual(bad[:3], [])

    def test_evaluator_generator(self):
        self.run_gen(evaluator_case, N)

    def test_files_generator(self):
        out = tempfile.mkdtemp()
        self.run_gen(file_case, max(N // 5, 50), out)


if __name__ == "__main__":
    unittest.main()
