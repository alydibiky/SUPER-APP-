"""PDF-U1 + DOC-U2 generator (Ali's ticks 2026-12-06): random documents → the app's real HTML page →
printed by the browser engine → read back by pages.check. Three kinds of case:
  clean   — a good PDF: must give NO problem (a false alarm is a bug);
  missing — one word taken out of the printed page: must be caught;
  cut     — a table too wide for the page (13–26 columns of big numbers): must be caught.
DS-W: two cases in three are DESIGNED (a theme, a mix, the brand kit or no brief, with a brand kit whose
name and contact are in the header band and the end line), one in three is the plain page of PDF-U1.
HARD mode (half the cases): extra spaces, line breaks, direction marks, Eastern digits, tatweel, emoji,
Egyptian vs formal Arabic, mixed Arabic/English, cut-off text, long tables over several pages.

  python3 -I test_pdf_pages.py run <dir> <from_seed> <n>     (prints with print_batch.cjs, then judges)
  python3 -m pytest -q test_pdf_pages.py                      (2,500-case sample; PDF_N to change)
"""
from __future__ import annotations

import json
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import maker  # noqa: E402
import pages  # noqa: E402

CLIENTS = ["مجموعة الساير", "Al-Sayer Group", "Adrighem and Aldibiki", "شركة النيل للمقاولات", "Kuwait Oil Co.", "الشركة المصرية للرافعات"]
CRANES = ["LTM 1100", "Grove GMK5250", "XCMG QY50", "ونش ٥٠ طن", "Sany STC250", "Liebherr LTM 1500", "Terex AC 100", "ونش زووم ليون ٧٥ طن"]
ITEMS = [("إيجار يومي", "Day rate"), ("نقل الونش للموقع والرجوع", "Transport to site and back"), ("مشغل", "Operator"),
         ("تأمين", "Insurance"), ("تصاريح", "Permits"), ("ساعات إضافية", "Overtime hours")]
CUR = ["KWD", "EGP", "USD", "SAR", "د.ك", "جنيه"]
PARA_AR_EG = ["الدفع بعد ٣٠ يوم من الفاتورة", "السعر شامل المشغل والسولار", "لو الشغل زاد عن ١٠ ساعات بنحسب ساعات إضافي", "العرض ساري لمدة أسبوعين"]
LOOKS = ["", "nile", "steel", "blueprint", "desert", "plain", "brand", "nile+steel", "desert+blueprint", "steel+nile"]
BRANDS = [{"name": "Adrighem and Aldibiki", "name_ar": "أدريجم والدبيكي", "contact": "Kuwait · +965 2222 3333", "colors": {"bg": "0B2A2E", "accent": "E9B949"}},
          {"name": "Nile Lifting <Co> & Sons", "name_ar": "", "contact": "info@example.com", "colors": {"bg": "FFFFFF", "accent": "C2410C"}},
          {"name": "", "name_ar": "", "contact": "", "colors": {}}]
PARA_AR_FORMAL = ["يرجى السداد خلال ثلاثين يومًا من تاريخ الفاتورة", "الأسعار شاملة للمشغل والوقود", "يسري هذا العرض لمدة أربعة عشر يومًا"]
PARA_EN = ["Payment within 30 days of the invoice.", "Prices include the operator and fuel.", "This offer is valid for 14 days.", "Overtime after 10 hours is charged per hour."]
FMTS = [None, "#,##0", "#,##0.00", "#,##0.000", "0.00"]
EAST = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")


def hard_text(r: random.Random, t: str) -> str:
    """Messy but realistic: what people really type."""
    k = r.randrange(9)
    if k == 0:
        return "  " + t.replace(" ", "   ") + "  "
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
        return t[: max(3, len(t) * 2 // 3)]
    if k == 7:
        return t + " / " + r.choice(PARA_EN)
    return t


def gen_spec(seed: int, hard: bool) -> tuple[dict, str]:
    r = random.Random(seed)
    lang = r.choice(["ar", "ar", "en", "mixed"])
    pick = (lambda ar, en: ar if lang == "ar" else en if lang == "en" else r.choice([ar, en]))
    H = (lambda t: hard_text(r, t)) if hard else (lambda t: t)
    client = r.choice(CLIENTS)
    blocks = []
    title = H(pick("عرض سعر — ", "Quote — ") + client)
    if r.random() < 0.5:
        blocks.append({"p": H(pick("التاريخ: ٦ ديسمبر ٢٠٢٦", "Date: 6 Dec 2026"))})
    ntab = r.choice([0, 1, 1, 1, 2])
    nrows_all = 0
    for _ in range(ntab):
        cur = r.choice(CUR)
        head = [pick("البند", "Item"), pick("الأيام", "Days"), pick("السعر", "Rate"), cur]
        rows = [head]
        n = r.choice([1, 2, 3, 5, 8]) if not hard or r.random() < 0.8 else r.choice([25, 40, 60])
        fmt = r.choice(FMTS)
        for i in range(n):
            item = pick(*r.choice(ITEMS)) + " " + r.choice(CRANES)
            days = r.choice([1, 2, 3, 5, 7, 10, 14, 30])
            rate = r.choice([350, 850.5, 1200, 1250, 2400, 15000, 99.999, 0.5])
            cell = {"v": f"=B{i + 2}*C{i + 2}", "fmt": fmt} if fmt else f"=B{i + 2}*C{i + 2}"
            rows.append([H(item), days, rate, cell])
        rows.append([{"v": pick("الإجمالي", "Total"), "bold": True}, "", "", {"v": f"=SUM(D2:D{n + 1})", "bold": True, "fmt": fmt or "#,##0.00"}])
        blocks.append({"table": {"header": True, "rows": rows}})
        nrows_all += n
    paras = PARA_AR_EG if r.random() < 0.5 else PARA_AR_FORMAL
    for _ in range(r.choice([0, 1, 2, 3])):
        blocks.append({"p": H(pick(r.choice(paras), r.choice(PARA_EN)))})
    if r.random() < 0.3:
        blocks.append({"bullets": [H(pick(r.choice(paras), r.choice(PARA_EN))) for _ in range(r.choice([2, 3, 4]))]})
    if hard and r.random() < 0.15:
        blocks.append({"p": " ".join(H(pick(r.choice(paras), r.choice(PARA_EN))) for _ in range(120))})
    spec = {"type": "pdf", "name": "case", "title": title, "blocks": blocks}
    shape = f"{lang}-t{ntab}-r{min(nrows_all, 9) // 3}-{'H' if hard else 'n'}-b{len(blocks)}"
    return spec, shape


WORD = re.compile(r">([^<>]*\S[^<>]*)<")


def mutate(html_text: str, kind: str, r: random.Random, expect=()) -> tuple[str, str]:
    """missing: one word of the body taken out of the printed page. Only a word the AI wrote (DS-W: the
    brand name and contact on a designed page come from the brand kit, not from the AI's spec)."""
    wrote = pages.letters(pages.norm(" ".join(expect)))
    body_at = html_text.index("<body>")
    head, body = html_text[:body_at], html_text[body_at:]
    if kind == "missing":
        spots = [m for m in WORD.finditer(body)]
        for _ in range(50):
            m = r.choice(spots)
            words = m.group(1).split()
            cand = [w for w in words if len(pages.letters(pages.norm(w))) >= 3 and (not expect or pages.letters(pages.norm(w)) in wrote)]
            if cand:
                w = r.choice(cand)
                text = m.group(1)
                gone = text.replace(w, "", 1)
                if pages.letters(pages.norm(w)) not in pages.letters(pages.norm(body.replace(text, gone, 1))):
                    return head + body[: m.start(1)] + gone + body[m.end(1):], w
        return html_text, ""
    raise ValueError(kind)


def prepare(d: str, start: int, n: int) -> dict:
    """Write case_*.html (clean, missing, cut) + what each should give."""
    meta = {}
    k = 0
    for seed in range(start, start + n):
        hard = seed % 2 == 1
        spec, shape = gen_spec(seed, hard)
        r = random.Random(seed * 7 + 3)
        kind = "clean" if seed % 4 else r.choice(["missing", "cut"])
        word = ""
        if kind == "cut":
            # what really overflows a page: a table too wide for it (big numbers never break)
            cols = r.choice([13, 16, 20, 26])
            head = [r.choice(["Month", "الشهر", "Crane", "الونش"])] + [f"C{i}" for i in range(cols)]
            row = [r.choice(CRANES)] + [r.choice([1234567890.125, 98765432.5, 15000000]) + i for i in range(cols)]
            spec["blocks"].insert(r.randrange(len(spec["blocks"]) + 1), {"table": {"rows": [head, row]}})
            word = f"{cols}-column table"
        look = None
        if seed % 3:
            # DS-W: the designed page, as make_pdf makes it (brand kit written where maker reads it)
            spec["design"] = {"theme": LOOKS[seed % len(LOOKS)]}
            b = BRANDS[(seed // 3) % len(BRANDS)]
            os.makedirs(os.path.join(d, "_brand"), exist_ok=True)
            with open(os.path.join(d, "_brand", "brand.json"), "w", encoding="utf-8") as f:
                json.dump(b, f)
            maker.ENGINE["brand"] = os.path.join(d, "_brand")
            look, _ = maker.paper(spec)
            shape += "-" + (spec["design"]["theme"] or "none") + ("-B" if b["name"] else "")
        html_text, expect, _ = maker.pdf_page(spec, look)
        maker.ENGINE.pop("brand", None)
        if kind == "missing":
            html_text, word = mutate(html_text, kind, r, expect)
            if not word:
                kind = "clean"
        with open(os.path.join(d, f"case_{k:06d}.html"), "w", encoding="utf-8") as f:
            f.write(html_text)
        meta[k] = {"seed": seed, "kind": kind, "word": word, "expect": expect, "shape": shape, "hard": hard}
        k += 1
    return meta


def judge(d: str, meta: dict) -> dict:
    out = {"clean": 0, "false_alarm": [], "missing": 0, "cut": 0, "not_caught": [], "unprinted": 0, "shapes": set(), "pages": 0}
    for k, m in meta.items():
        pdf = os.path.join(d, f"case_{int(k):06d}.pdf")
        if not os.path.isfile(pdf):
            out["unprinted"] += 1
            continue
        res = pages.check(pdf, m["expect"], pictures=1 if int(k) % 50 == 0 else 0)
        out["pages"] += res["pages"]
        out["shapes"].add(m["shape"])
        out[m["kind"]] += 1
        if m["kind"] == "clean" and res["problems"]:
            out["false_alarm"].append((m["seed"], res["problems"][:3]))
        if m["kind"] != "clean" and not res["problems"]:
            out["not_caught"].append((m["seed"], m["kind"], m["word"][:30]))
    out["shapes"] = len(out["shapes"])
    return out


def run(d: str, start: int, n: int, par: int = 8) -> dict:
    os.makedirs(d, exist_ok=True)
    meta = prepare(d, start, n)
    env = dict(os.environ)
    env.setdefault("NODE_PATH", subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip())
    subprocess.run(["node", os.path.join(HERE, "print_batch.cjs"), d, str(par)], env=env, check=True)
    return judge(d, meta)


def report(res: dict, n: int) -> str:
    return (f"{n} cases: clean {res['clean']} (false alarms {len(res['false_alarm'])}), missing {res['missing']}, cut {res['cut']} "
            f"(not caught {len(res['not_caught'])}), unprinted {res['unprinted']}, {res['pages']} pages, {res['shapes']} shapes")


class PdfPages(unittest.TestCase):
    def test_sample(self):
        n = int(os.environ.get("PDF_N", "2500"))
        d = tempfile.mkdtemp()
        try:
            res = run(d, 500_000, n)
            print("\npdf pages generator:", report(res, n))
            self.assertEqual(res["unprinted"], 0)
            self.assertEqual(res["false_alarm"][:3], [])
            self.assertEqual(res["not_caught"][:3], [])
        finally:
            shutil.rmtree(d, ignore_errors=True)


if __name__ == "__main__":
    if len(sys.argv) >= 5 and sys.argv[1] == "run":
        res = run(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]))
        print(report(res, int(sys.argv[4])))
        print("false alarms:", json.dumps(res["false_alarm"][:8], ensure_ascii=False))
        print("not caught:", json.dumps(res["not_caught"][:8], ensure_ascii=False))
    else:
        unittest.main()
