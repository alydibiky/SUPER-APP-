"""Library generator tests (CLAUDE.md: a generator of many varied, hard cases; the honest pass rate is reported).

Every case builds a small library of its own (2–8 books, 1–40 pages, Arabic and English, crane manuals / fiqh /
history words), plants a FACT on one page (3–4 of its own words + a number) and look-alike DECOYS on other pages
(the same words but one missing, or the same words in another book with another number). The right page is known
HERE, from what the generator wrote, never from library.py.

  find   — the question is the fact's words written another way (HARD: tashkeel added, أ/إ/آ swapped, ة↔ه, ى↔ي,
           Arabic-Indic digits, the PDF's letter shapes, ال/و/بال added or dropped, plural ↔ singular, UPPER case,
           hidden direction marks). Scored: the right book + page first (top-1) and in the first 3 (top-3).
  check  — an answer citing pages; half are right, half broken in one known way (wrong page, wrong book, page that
           doesn't exist, a quote changed by one word, a number changed). The checker must say EXACTLY that.
  pdf    — real PDFs printed by the browser engine (Arabic + English pages), added through `add`, then found by page.

  python3 -I test_library.py find <from_seed> <n>   |  check <from_seed> <n>  |  pdf <from_seed> <n>
  python3 -m pytest -q test_library.py   (LIB_N, default 2,000)
"""
from __future__ import annotations

import json
import os
import random
import re
import shutil
import sqlite3
import sys
import tempfile
import unicodedata
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "files"))
import library as L  # noqa: E402

BROWSER = os.environ.get("SA_BROWSER", "/opt/pw-browsers/chromium")

AR_FILL = ("قال المصنف رحمه الله في هذا الباب أن الحكم يختلف باختلاف الحال وذكر العلماء في ذلك أقوالا كثيرة "
           "والراجح ما عليه الجمهور من أهل العلم وقد سبق بيان ذلك في الفصل الأول من هذا الكتاب والله أعلم "
           "وفي سنة من السنين كتب المؤرخ عن أحوال الناس في مصر والشام والعراق وما جرى بينهم من الأحداث").split()
EN_FILL = ("the operator must check the load chart before every lift and confirm the outrigger position on firm "
           "ground the manufacturer recommends a daily inspection of the wire rope hook block and safety devices "
           "history records that the city grew along the river while traders came from many distant lands").split()
AR_FACT = ["الرافعة", "الزكاة", "الخراج", "القلعة", "الأمير", "المسجد", "الوقف", "الميراث", "الصلاة", "الحديد",
           "الذهب", "النيل", "الجيش", "المدرسة", "الكفارة", "الحبل", "الخطاف", "الثقل", "الصيانة", "الطريق",
           "المؤذن", "القاضي", "الديوان", "السلطان", "الوزير", "البحيرة", "الحصن", "الأسطول", "المنارة", "القافلة"]
EN_FACT = ["counterweight", "boom", "jib", "winch", "outrigger", "hydraulic", "pressure", "valve", "pump", "sheave",
           "luffing", "slewing", "radius", "tonnage", "anemometer", "derrick", "telescopic", "lattice", "ballast",
           "battery", "gearbox", "brake", "cylinder", "filter", "hose", "sensor", "inspection", "certificate"]
TASHKEEL = ["َ", "ُ", "ِ", "ْ", "ّ", "ً"]
MARKS = ["‏", "‎", "​", "ـ"]


def _shapes() -> dict:
    """Arabic letter → its 'presentation' shapes (how some PDFs store Arabic text)."""
    m: dict = {}
    for cp in list(range(0xFE70, 0xFEFD)) + list(range(0xFB50, 0xFDFF)):
        c = chr(cp)
        n = unicodedata.normalize("NFKC", c)
        if len(n) == 1 and "ء" <= n <= "ي":
            m.setdefault(n, []).append(c)
    return m


SHAPES = _shapes()
AR_DIG = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")


def ar_variant(w: str, r: random.Random) -> str:
    """The same Arabic word, written another way (a reader would call it the same word)."""
    k = r.random()
    if k < 0.15 and w.startswith("ال"):
        w = w[2:]                                           # الرافعة → رافعة
    elif k < 0.3 and w.startswith("ال"):
        w = r.choice(["و", "ب", "ف", "وب", "ك"]) + w        # وبالرافعة
    swaps = {"أ": "اإآ", "إ": "اأ", "ا": "أإ", "ة": "ه", "ه": "ة", "ي": "ى", "ى": "ي"}
    out = []
    for i, c in enumerate(w):
        if c in swaps and r.random() < 0.35 and not (c == "ه" and i < len(w) - 1) and not (c in "يى" and i < len(w) - 1):
            c = r.choice(swaps[c])
        out.append(c)
        if r.random() < 0.3:
            out.append(r.choice(TASHKEEL))
    w = "".join(out)
    if r.random() < 0.25:
        w = "".join(r.choice(SHAPES[c]) if c in SHAPES and r.random() < 0.7 else c for c in w)
    if r.random() < 0.15:
        w = w[: len(w) // 2] + r.choice(MARKS) + w[len(w) // 2:]
    return w


def en_variant(w: str, r: random.Random) -> str:
    k = r.random()
    if k < 0.3:
        w = w + ("es" if w.endswith(("ch", "sh", "x", "s")) else "s") if not w.endswith("y") else w[:-1] + "ies"
    if r.random() < 0.3:
        w = w.upper()
    elif r.random() < 0.3:
        w = w.capitalize()
    return w


def vowel(text: str, r: random.Random) -> str:
    """Arabic with tashkeel on about half the letters (how many fiqh texts are printed)."""
    return "".join(c + (r.choice(TASHKEEL[:5]) if "\u0621" <= c <= "\u064A" and r.random() < 0.5 else "") for c in text)


def fill(r: random.Random, ar: bool, n: int) -> str:
    src = AR_FILL if ar else EN_FILL
    return " ".join(r.choice(src) for _ in range(n))


def make_case(seed: int) -> dict:
    """A library (as page texts), the fact, its page and a question about it."""
    r = random.Random(seed)
    hard = seed % 2 == 0
    nb = r.randint(2, 8)
    books = []
    for b in range(nb):
        ar = r.random() < 0.55
        books.append({"title": f"{'كتاب' if ar else 'Manual'} {b + 1} {r.randint(100, 999)}", "ar": ar,
                      "pages": [fill(r, ar, r.randint(20, 400)) for _ in range(r.randint(1, 40))]})
    tb = r.randrange(nb)
    ar = books[tb]["ar"]
    vocab = AR_FACT if ar else EN_FACT
    fw = r.sample(vocab, r.randint(3, 4))
    num = str(r.randint(2, 99999))
    tp = r.randrange(len(books[tb]["pages"]))
    fact = " ".join(fw[:2]) + " " + num + " " + " ".join(fw[2:])

    def plant(b, p, text):
        ws = books[b]["pages"][p].split(" ")
        at = r.randint(0, len(ws))
        books[b]["pages"][p] = " ".join(ws[:at] + [text] + ws[at:])

    plant(tb, tp, fact)
    # decoys: the same words with one missing (anywhere), and all of them in the other language's book with no number
    for _ in range(r.randint(1, 6) if hard else r.randint(0, 2)):
        b = r.randrange(nb)
        p = r.randrange(len(books[b]["pages"]))
        if (b, p) == (tb, tp):
            continue
        miss = r.randrange(len(fw))
        plant(b, p, " ".join(w for i, w in enumerate(fw) if i != miss))
    if hard and r.random() < 0.5:   # one decoy word repeated many times (pure word-count ranking would pick it)
        b = r.randrange(nb)
        p = r.randrange(len(books[b]["pages"]))
        if (b, p) != (tb, tp):
            plant(b, p, " ".join([fw[0]] * r.randint(5, 15)))
    q = [ar_variant(w, r) if ar else en_variant(w, r) for w in fw] if hard else list(fw)
    r.shuffle(q)
    extra = (["ما", "حكم", "في", "كتاب"] if ar else ["what", "does", "the", "manual", "say", "about"])
    question = " ".join(r.sample(extra, r.randint(0, 3)) + q)
    if r.random() < 0.5:
        question += " " + (num.translate(AR_DIG) if hard and ar and r.random() < 0.5 else num)
    return {"books": books, "target": (tb, tp + 1), "question": question, "fact": fact, "num": num, "hard": hard}


def build(db, case: dict) -> list:
    ids = []
    for i, b in enumerate(case["books"]):
        bid, _ = L.insert_book(db, b["title"], f"/gen/{i}", f"sha-{i}", "pdf",
                               [(str(k + 1), t) for k, t in enumerate(b["pages"])])
        ids.append(bid)
    return ids


def mem_db():
    """The same tables in memory (the real file is tested in test_refusals_and_remove and the PDF test)."""
    return L.prepare(sqlite3.connect(":memory:")), ""


def run_find(start: int, n: int) -> dict:
    top1 = top3 = 0
    misses, shapes = [], set()
    for seed in range(start, start + n):
        c = make_case(seed)
        db, d = mem_db()
        try:
            ids = build(db, c)
            res = L.op_search(db, c["question"], limit=3)["results"]
            want = (ids[c["target"][0]], c["target"][1])
            got = [(x["book"], x["page"]) for x in res]
            shapes.add((c["hard"], len(c["books"]) // 3, c["books"][c["target"][0]]["ar"], len(c["question"].split()) // 3))
            if got[:1] == [want]:
                top1 += 1
            if want in got[:3]:
                top3 += 1
            else:
                misses.append(seed)
        finally:
            db.close()
    return {"n": n, "top1": top1, "top3": top3, "misses": misses[:20], "shapes": len(shapes)}


# ---------- check ----------

def make_answer(seed: int):
    """(case, answer text, expected problem kinds as a sorted list)."""
    c = make_case(seed)
    r = random.Random(seed * 7 + 1)
    tb, tp = c["target"]
    title = c["books"][tb]["title"]
    fact = c["fact"]
    mode = r.choice(["ok", "ok", "ok", "ok", "wrong_page", "no_book", "no_page", "quote", "number"])
    npages = len(c["books"][tb]["pages"])
    page = tp
    cite_title = title
    quote = fact
    num = c["num"]
    want: list = []
    if mode == "wrong_page" and npages > 1:
        page = r.choice([k for k in range(1, npages + 1) if k != tp])
        # the quote and the number are not on that page (the fact is planted only once with its number)
        want = ["number_not_on_page", "quote_not_on_page"]
        if num in L.numbers(c["books"][tb]["pages"][page - 1]):
            want = ["quote_not_on_page"]
    elif mode == "no_book":
        cite_title = title + " X"
        want = ["no_book"]
    elif mode == "no_page":
        page = npages + r.randint(1, 50)
        want = ["no_page"]
    elif mode == "quote":
        ws = fact.split(" ")
        i = r.choice([k for k, w in enumerate(ws) if not w.isdigit()])
        pool = AR_FACT if c["books"][tb]["ar"] else EN_FACT
        ws[i] = r.choice([w for w in pool if w not in ws])
        quote = " ".join(ws)
        want = ["quote_not_on_page"]
    elif mode == "number":
        new = str(int(num) + r.randint(1, 50))
        quote = fact.replace(num, new)  # the quote now holds a number that isn't there either
        num = new
        if num in L.numbers(c["books"][tb]["pages"][tp - 1]):
            want = ["quote_not_on_page"]
        else:
            want = ["number_not_on_page", "quote_not_on_page"]
    else:
        mode = "ok"
    pl = str(page).translate(AR_DIG) if c["hard"] and r.random() < 0.3 else str(page)
    pword = r.choice(["p.", "page", "ص"]) if c["hard"] else "p."
    lead = "يقول الكتاب" if c["books"][tb]["ar"] else "The book says"
    answer = f"{lead} “{quote}” [{cite_title}, {pword} {pl}]."
    if r.random() < 0.5:
        answer = ("Here is what I found.\n" if r.random() < 0.5 else "") + answer + "\nThat is all."
    return c, answer, sorted(set(want)), mode


def run_check(start: int, n: int) -> dict:
    wrong, modes = [], {}
    for seed in range(start, start + n):
        c, ans, want, mode = make_answer(seed)
        db, d = mem_db()
        try:
            build(db, c)
            res = L.op_check(db, ans)
            got = sorted({p["kind"] for p in res["problems"]})
            modes[mode] = modes.get(mode, 0) + 1
            if got != want or res["all_right"] != (not want) or (mode == "ok" and not res["cited"]):
                wrong.append((seed, mode, want, got))
        finally:
            db.close()
    return {"n": n, "wrong": len(wrong), "examples": wrong[:10], "modes": modes}


# ---------- real PDFs ----------

def run_pdf(start: int, n: int) -> dict:
    from pdf_html import print_pdf
    ok = 0
    fails = []
    for seed in range(start, start + n):
        r = random.Random(seed)
        d = tempfile.mkdtemp(prefix="libpdf_")
        try:
            books, facts = [], []
            for b in range(r.randint(1, 3)):
                ar = r.random() < 0.5
                pages = []
                for p in range(r.randint(1, 6)):
                    pages.append(fill(r, ar, r.randint(30, 180)))
                fw = r.sample(AR_FACT if ar else EN_FACT, 3)
                num = str(r.randint(10, 9999))
                tp = r.randrange(len(pages))
                pages[tp] = pages[tp] + " " + " ".join(fw) + " " + num
                facts.append((b, tp + 1, fw, num))
                shown = [vowel(t, r) if ar and seed % 2 == 0 else t for t in pages]  # HARD: full tashkeel
                body = "".join(f'<section style="page-break-after:always">{t}</section>' for t in shown)
                html = (f'<html dir="{"rtl" if ar else "ltr"}"><meta charset="utf-8"><body style="font-family:'
                        f'sans-serif;font-size:13px">{body}</body></html>')
                hp = os.path.join(d, f"b{b}.html")
                open(hp, "w", encoding="utf-8").write(html)
                pp = os.path.join(d, f"Book {b}.pdf")
                print_pdf(BROWSER, hp, pp)
                books.append(pp)
            lib = os.path.join(d, "lib")
            out = L.run({"op": "add", "files": books}, lib)
            assert len(out["added"]) == len(books), out
            for b, page, fw, num in facts:
                res = L.run({"op": "search", "question": " ".join(fw) + " " + num, "limit": 3}, lib)["results"]
                got = (res[0]["title"], res[0]["page"]) if res else None
                if got == (f"Book {b}", page):
                    ok += 1
                else:
                    fails.append((seed, b, page, got))
            # the books themselves are untouched, and a second add of the same file is "already"
            again = L.run({"op": "add", "files": books[:1]}, lib)
            assert again["added"] == [] and len(again["already"]) == 1
        finally:
            shutil.rmtree(d, ignore_errors=True)
    total = ok + len(fails)
    return {"facts": total, "found_on_right_page_first": ok, "fails": fails[:10]}


# ---------- the page picture with the cited words marked ----------

def run_picture(start: int, n: int) -> dict:
    """Real PDFs; the mark is the fact word-for-word, the fact reworded, or something NOT on that page.
    Checked apart from library.py: the text PDFium finds INSIDE the marked boxes must hold every fact word."""
    import pypdfium2 as pdfium
    from pdf_html import print_pdf
    wrong, kinds, shapes = [], {}, set()
    unsure_n = 0
    for seed in range(start, start + n):
        r = random.Random(seed)
        hard = seed % 2 == 0
        d = tempfile.mkdtemp(prefix="libpic_")
        try:
            ar = r.random() < 0.5
            pages = [fill(r, ar, r.randint(30, 260)) for _ in range(r.randint(1, 4))]
            # fact words that never appear in the filler (outrigger and inspection do): the check below finds the
            # fact's letters by its words, so a filler copy would be counted as "not marked" (generator fix)
            pool = [w for w in (AR_FACT if ar else EN_FACT) if L.stem(L.fold(w)) not in {L.stem(L.fold(x)) for x in (AR_FILL + EN_FILL)}]
            fw = r.sample(pool, r.randint(3, 5))
            num = str(r.randint(10, 99999))
            fact = " ".join(fw[:2] + [num] + fw[2:])
            tp = r.randrange(len(pages))
            ws = pages[tp].split(" ")
            at = r.randint(0, len(ws))
            pages[tp] = " ".join(ws[:at] + [fact] + ws[at:])
            size = r.choice([11, 13, 16, 20]) if hard else 13
            voweled = ar and hard and r.random() < 0.5
            shown = [vowel(t, r) if voweled else t for t in pages]  # HARD: full tashkeel
            body = "".join(f'<section style="page-break-after:always">{t}</section>' for t in shown)
            html = (f'<html dir="{"rtl" if ar else "ltr"}"><meta charset="utf-8"><body style="font-family:sans-serif;'
                    f'font-size:{size}px">{body}</body></html>')
            hp, pp = os.path.join(d, "b.html"), os.path.join(d, "Book.pdf")
            open(hp, "w", encoding="utf-8").write(html)
            print_pdf(BROWSER, hp, pp)
            lib = os.path.join(d, "lib")
            book = L.run({"op": "add", "files": [pp]}, lib)["added"][0]["book"]
            kind = r.choice(["exact", "exact", "reworded", "elsewhere"])
            kind_ = kind
            if kind == "exact":
                mark = fact if not (hard and ar) else T_variant(fact, r)
            elif kind == "reworded":
                extra = ["يجب", "أن", "تكون"] if ar else ["the", "manual", "says", "that"]
                mark = " ".join(r.sample(extra, 2) + fw + [num])
            else:
                other = [w for w in pool if w not in fw]
                mark = " ".join(r.sample(other, 4))
            # the page the AI's citation would name: the fact's page (a real PDF may flow onto one more page)
            pg = L.run({"op": "search", "question": fact, "limit": 1}, lib)["results"]
            label = pg[0]["label"] if pg else "1"
            res = L.run({"op": "picture", "book": book, "page": label, "mark": mark}, lib)
            kind = kind_ + ("+tashkeel" if voweled else "")
            kinds[kind] = kinds.get(kind, 0) + 1
            shapes.add((kind, ar, hard, size, len(pages)))
            if not os.path.isfile(res["picture"]):
                wrong.append((seed, kind, "no picture"))
                continue
            if res.get("unsure"):
                # an honest "can't mark this page" is right only where the page really is scrambled (vowelled)
                if not voweled:
                    wrong.append((seed, kind, "unsure on a normal page"))
                elif res["found"]:
                    wrong.append((seed, kind, "marked although unsure"))
                unsure_n += 1
                continue
            if kind_ == "elsewhere":
                if res["found"]:
                    wrong.append((seed, kind, "marked something"))
                continue
            # on fully vowelled pages PDFium's letters can be scrambled, so "word-for-word" can't be told there; the
            # place of the mark is still checked below (reported apart, said openly in Lesson 67)
            if not res["found"] or (res["exact"] != (kind_ == "exact") and not voweled):
                wrong.append((seed, kind, "not found" if not res["found"] else "exact flag"))
                continue
            # checked by position, apart from library.py: find the fact's letters in PDFium's own text (a word may
            # come out backwards there), then EVERY one of them must sit inside a mark, and the marks may hold
            # little else (at most 3 other letters for each fact letter)
            doc = pdfium.PdfDocument(pp)
            page = doc[int(label) - 1]
            tpg = page.get_textpage()
            h, sc = page.get_height(), L.PICTURE_SCALE
            nch = tpg.count_chars()
            raw = tpg.get_text_range(0, nch)
            need = set(L.words(" ".join(fw + [num])))
            fact_ix, k = set(), 0
            for m in re.finditer(r"\S+", raw):
                tok = m.group(0)
                if {L.stem(w) for w in L.words(tok)} & need or {L.stem(w) for w in L.words(tok[::-1])} & need:
                    fact_ix.update(range(m.start(), m.end()))
            def centre(i):
                l, b_, r_, t = tpg.get_charbox(i)
                return ((l + r_) / 2 * sc, (h - (b_ + t) / 2) * sc) if r_ > l else None
            def inside(c):
                return any(x0 - 1 <= c[0] <= x1 + 1 and y0 - 1 <= c[1] <= y1 + 1 for x0, y0, x1, y1 in res["marks"])
            out_ = [i for i in fact_ix if centre(i) and not inside(centre(i))]
            extra = [i for i in range(nch) if i not in fact_ix and not raw[i].isspace() and centre(i) and inside(centre(i))]
            for x0, y0, x1, y1 in res["marks"]:
                if x0 < 0 or y0 < 0 or x1 > res["width"] + 1 or y1 > res["height"] + 1:
                    wrong.append((seed, kind, "box outside the picture"))
            tpg.close(); page.close(); doc.close()
            if not fact_ix:
                wrong.append((seed, kind, "test found no fact letters"))
            elif out_:
                wrong.append((seed, kind, f"{len(out_)} fact letters not marked"))
            elif len(extra) > 3 * len(fact_ix):
                wrong.append((seed, kind, f"{len(extra)} other letters marked"))
            elif len(res["marks"]) > 4:
                wrong.append((seed, kind, f"{len(res['marks'])} boxes for one sentence"))
        finally:
            shutil.rmtree(d, ignore_errors=True)
    return {"n": n, "wrong": len(wrong), "examples": wrong[:40], "kinds": kinds, "shapes": len(shapes),
            "unsure": unsure_n}


def T_variant(text: str, r: random.Random) -> str:
    """The same Arabic sentence with tashkeel added here and there (still word-for-word for a reader)."""
    return " ".join(w + (r.choice(TASHKEEL) if r.random() < 0.3 and not w.isdigit() else "") for w in text.split(" "))



class LibraryTests(unittest.TestCase):
    N = int(os.environ.get("LIB_N", "2000"))

    def test_find(self):
        res = run_find(1, self.N)
        print("find", json.dumps(res))
        self.assertGreaterEqual(res["top3"] / res["n"], 0.97)

    def test_check(self):
        res = run_check(1, self.N)
        print("check", json.dumps(res, ensure_ascii=False)[:600])
        self.assertEqual(res["wrong"], 0)

    def test_text_rules(self):
        self.assertEqual(L.words("وَبِالرَّافِعَةِ"), L.words("الرافعه"))
        self.assertEqual(L.words("ﺍﻟﺮﺍﻓﻌﺔ"), L.words("رافعة"))
        self.assertEqual(L.numbers("١٬٢٥٠٫٥٠"), {"1250.5"})
        self.assertEqual(L.numbers("12,5 and 1,250"), {"12.5", "1250"})
        self.assertEqual(L.words("cranes CRANE"), ["crane", "crane"])

    def test_refusals_and_remove(self):
        d = tempfile.mkdtemp(prefix="lib_")
        try:
            fake = os.path.join(d, "fake.pdf")
            open(fake, "wb").write(b"not a pdf at all")
            out = L.run({"op": "add", "files": [fake, os.path.join(d, "missing.pdf")]}, os.path.join(d, "lib"))
            self.assertEqual([x["why"] for x in out["refused"]], ["not_a_book", "no_file"])
            txt = os.path.join(d, "notes.txt")
            open(txt, "w", encoding="utf-8").write("winch brake " * 600)
            before = L.sha(txt)
            out = L.run({"op": "add", "files": [txt, txt]}, os.path.join(d, "lib"))
            self.assertEqual(len(out["added"]), 1)
            self.assertEqual(len(out["already"]), 1)
            self.assertEqual(L.sha(txt), before)
            res = L.run({"op": "search", "question": "winch"}, os.path.join(d, "lib"))["results"]
            self.assertTrue(res and res[0]["label"].startswith("§"))
            bid = out["added"][0]["book"]
            L.run({"op": "remove", "book": bid}, os.path.join(d, "lib"))
            self.assertEqual(L.run({"op": "search", "question": "winch"}, os.path.join(d, "lib"))["results"], [])
            self.assertTrue(os.path.isfile(txt))  # the book file itself is never touched
            db = sqlite3.connect(os.path.join(d, "lib", L.DB_NAME))
            self.assertEqual(db.execute("SELECT COUNT(*) FROM passage_words").fetchone()[0], 0)
            db.close()
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_export_for_the_phone(self):
        """The phone's offline copy: every passage once, in order, in pieces, with the library's own words."""
        d = tempfile.mkdtemp(prefix="lib_")
        try:
            lib = os.path.join(d, "lib")
            for name, body in (("a.txt", "winch brake check. " * 900), ("b.txt", "الونش فرامل الرافعة. " * 700)):
                open(os.path.join(d, name), "w", encoding="utf-8").write(body)
                L.run({"op": "add", "files": [os.path.join(d, name)]}, lib)
            db = sqlite3.connect(os.path.join(lib, L.DB_NAME))
            want = [r[0] for r in db.execute("SELECT id FROM passages ORDER BY id")]
            db.close()
            got, after, pieces = [], 0, 0
            while True:
                r = L.run({"op": "export", "after": after, "limit": 7}, lib)
                got += r["passages"]
                pieces += 1
                self.assertEqual(r["total"], len(want))
                if r["next"] is None:
                    break
                after = r["next"]
            self.assertEqual([p["id"] for p in got], want)
            self.assertGreater(pieces, 1)
            for p in got:
                self.assertEqual(p["words"], L.words(p["text"]))
                self.assertTrue(p["book"] and p["page"])
            self.assertEqual(len({p["book"] for p in got}), 2)
            self.assertEqual(L.run({"op": "export", "after": want[-1]}, lib)["passages"], [])
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_offline_copy_for_the_phone(self):
        # Ali's F5 / U5: every passage, with the page as the book shows it and the index's own words
        d = tempfile.mkdtemp(prefix="lib_")
        try:
            lib = os.path.join(d, "lib")
            txt = os.path.join(d, "Rigging notes.txt")
            open(txt, "w", encoding="utf-8").write(("الونش 100 طن: افحص الشاكل قبل الرفع. Check the winch brake. " * 300).strip())
            L.run({"op": "add", "files": [txt]}, lib)
            out = L.run({"op": "offline"}, lib)["passages"]
            db = sqlite3.connect(os.path.join(lib, L.DB_NAME))
            self.assertEqual(len(out), db.execute("SELECT COUNT(*) FROM passages").fetchone()[0])
            db.close()
            self.assertTrue(len(out) > 1)
            for p in out:
                self.assertEqual(p["book"], "Rigging notes")
                self.assertEqual(p["words"], L.words(p["text"]))
            labels = {p["page"] for p in out}
            hit = L.run({"op": "search", "question": "winch brake", "limit": 1}, lib)["results"][0]
            self.assertIn(hit["label"], labels)  # the phone shows the same page names as the laptop
            self.assertEqual(L.run({"op": "offline"}, os.path.join(d, "empty"))["passages"], [])
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_screen_parts(self):
        """LIB-U2/U5/U6/U8/U9 + the page of a Word book: what the screens are drawn from."""
        import subprocess
        d = tempfile.mkdtemp(prefix="libscr_")
        try:
            watch = os.path.join(d, "Crane manuals")
            os.makedirs(os.path.join(watch, "2024"))
            a = os.path.join(watch, "Pads.txt")
            b = os.path.join(watch, "2024", "Rigging.md")
            open(a, "w", encoding="utf-8").write("The ground under each outrigger pad must be firm and level. "
                                                 "Keep at least 1 m between a pad and the edge of any excavation.")
            open(b, "w", encoding="utf-8").write("Spread the load with timber mats if the ground is doubtful.")
            open(os.path.join(watch, "notes.xlsx"), "w").write("not a book")
            lib = os.path.join(d, "lib")
            # LIB-U8: progress lines, then the answer on the last line (the real program, as the app runs it)
            p = subprocess.run([sys.executable, "-X", "utf8", "-I", os.path.join(HERE, "library.py"), lib],  # as the app starts it (code_tool::py_cmd)
                               input=json.dumps({"op": "add", "files": [a], "progress": True}),
                               capture_output=True, text=True, timeout=120)
            lines = [json.loads(x) for x in p.stdout.strip().split("\n")]
            self.assertEqual(lines[0], {"progress": {"file": "Pads.txt", "book": 1, "books": 1}})
            self.assertTrue(lines[-1]["ok"])
            self.assertEqual(lines[-1]["added"][0]["title"], "Pads")
            # LIB-U9: the watched folder: Rigging.md is new (sub-folder too), Pads.txt is known, a spreadsheet isn't a book
            sc = L.run({"op": "scan", "folder": watch}, lib)
            self.assertEqual(sc["new"], [b])
            self.assertEqual(sc["gone"], [])
            L.run({"op": "add", "files": [b]}, lib)
            shutil.copy(b, os.path.join(watch, "copy of Rigging.md"))  # the same book again: not new
            self.assertEqual(L.run({"op": "scan", "folder": watch}, lib)["new"], [])
            os.remove(a)  # a book taken out of the folder: listed, NOT removed (Ali says yes first)
            sc = L.run({"op": "scan", "folder": watch}, lib)
            self.assertEqual([g["title"] for g in sc["gone"]], ["Pads"])
            self.assertEqual(len(L.run({"op": "list"}, lib)["books"]), 2)
            self.assertEqual(L.run({"op": "scan", "folder": os.path.join(d, "nothing")}, lib)["folder"], False)
            # LIB-U2/U5: each citation on its own, in order, with why it failed
            ans = ("Firm and level ground [Pads, p. §1]. Mats if doubtful [Rigging, p. §1]. "
                   "Keep 3 m from a pad [Pads, p. §1]. Something [Nothing here, p. 2]. Other [Pads, p. §9].")
            cs = L.run({"op": "check", "answer": ans}, lib)["cites"]
            self.assertEqual([(c["title"], c["page"], c["ok"], c["problem"]) for c in cs],
                             [("Pads", "§1", True, ""), ("Rigging", "§1", True, ""),
                              ("Pads", "§1", False, "number_not_on_page"), ("", "", False, "no_book"),
                              ("Pads", "§9", False, "no_page")])
            self.assertEqual(cs[0]["mark"], "Firm and level ground .")
            # bug found 2026-12-07 by the chat test: check's own "ok" overwrote the program's "ok" (= it ran), so a
            # check that found wrong citations looked like a failed run and the chat showed no problem at all
            p = subprocess.run([sys.executable, "-X", "utf8", "-I", os.path.join(HERE, "library.py"), lib],  # as the app starts it (code_tool::py_cmd)
                               input=json.dumps({"op": "check", "answer": ans}), capture_output=True, text=True, timeout=120)
            out = json.loads(p.stdout)
            self.assertEqual((out["ok"], out["all_right"], len(out["cites"])), (True, False, 5))
            # LIB-U6: books with nothing are counted
            bb = L.run({"op": "by_book", "question": "timber mats"}, lib)
            self.assertEqual((len(bb["books"]), bb["books_in_library"], bb["books_with_nothing"]), (1, 2, 1))
            # a Word / text book: its section's text with the words marked (no picture to draw)
            pg = L.run({"op": "picture", "book": cs[1]["book"], "page": "§1", "mark": "timber mats"}, lib)
            self.assertEqual((pg["picture"], pg["text"][pg["span"][0]:pg["span"][1]], pg["exact"]), ("", "timber mats", True))
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_two_lines_in_one_piece_and_a_gap_inside_a_word(self):
        """Bugs found 2026-12-07 (picture run, 13 of 1,302): (1) PDFium handed two lines over as ONE piece with no
        line break, so their letters were mixed into one line and the page was called "unsure"; (2) at big sizes the
        gap after ا inside الصيانة looked like a space, so a word-for-word quote was called "reworded"."""
        raw = "ab" + "cd"
        piece = [(0, 0, 100, 5, 110), (1, 5, 100, 10, 110), (2, 0, 88, 5, 98), (3, 5, 88, 10, 98)]
        self.assertEqual([[c[0] for c in p] for p in L.split_lines(piece, raw)], [[0, 1], [2, 3]])
        self.assertEqual(len(L.split_lines(piece[:2], raw[:2])), 1)  # one line stays one piece
        # (3) a lower line handed over before a higher one (seed 9100207): read top to bottom inside a column;
        # two columns side by side keep PDFium's order (never mixed line by line)
        def ln(i, x0, x1, top):
            return [[(i, x0, top - 10, x1, top)], (top - 10, top)]
        raw4 = "abcd"
        order = [l[0][0][0] for l in L.column_order([ln(0, 0, 100, 100), ln(1, 0, 100, 80), ln(2, 0, 100, 90)], raw4)]
        self.assertEqual(order, [0, 2, 1])
        two = [ln(0, 0, 40, 100), ln(1, 0, 40, 90), ln(2, 60, 100, 100), ln(3, 60, 100, 90)]
        self.assertEqual([l[0][0][0] for l in L.column_order(two, raw4)], [0, 1, 2, 3])
        page = "وذكر العلماء الصيا نة الحصن 97700 الوقف"
        a, b, exact = L._find_span(page, "الصيانة الحصن 97700")
        self.assertTrue(exact)
        self.assertEqual(page[a:b + 1], "الصيا نة الحصن 97700")
        # …but only on a word's edges: letters inside a longer word are not "word-for-word"
        self.assertFalse((L._find_span("كتابالصيانة الحصن", "الصيانة الحصن") or (0, 0, False))[2])

    @unittest.skipUnless(os.path.isfile(BROWSER), "no browser engine")
    def test_arabic_quote_across_a_line_break(self):
        """Bug found 2026-12-07: PDFium hands over a wrapped Arabic line in the wrong word order, so a real quote
        was flagged "not on the page". Every quote of 6 words, at every place on the page, must pass the check."""
        from pdf_html import print_pdf
        d = tempfile.mkdtemp(prefix="libq_")
        try:
            r = random.Random(7)
            text = " ".join(r.choice(AR_FILL + [w for w in AR_FACT]) for _ in range(160)) + " 2,450 crane LTM 1100"
            open(os.path.join(d, "b.html"), "w", encoding="utf-8").write(
                f'<html dir="rtl"><meta charset="utf-8"><body style="font-family:sans-serif;font-size:15px">{text}</body></html>')
            print_pdf(BROWSER, os.path.join(d, "b.html"), os.path.join(d, "Book.pdf"))
            lib = os.path.join(d, "lib")
            L.run({"op": "add", "files": [os.path.join(d, "Book.pdf")]}, lib)
            ws = text.split(" ")
            bad = []
            for k in range(0, len(ws) - 6):
                q = " ".join(ws[k:k + 6])
                out = L.run({"op": "check", "answer": f"الكتاب يقول “{q}” [Book, ص 1]."}, lib)
                if not out["all_right"]:
                    bad.append((k, q, out["problems"]))
            self.assertEqual(bad, [], bad[:3])
        finally:
            shutil.rmtree(d, ignore_errors=True)

    @unittest.skipUnless(os.path.isfile(BROWSER), "no browser engine")
    def test_page_pictures(self):
        res = run_picture(1, int(os.environ.get("LIB_PIC_N", "20")))
        print("picture", json.dumps(res, ensure_ascii=False))
        self.assertEqual(res["wrong"], 0)

    @unittest.skipUnless(os.path.isfile(BROWSER), "no browser engine")
    def test_real_pdfs(self):
        res = run_pdf(1, int(os.environ.get("LIB_PDF_N", "20")))
        print("pdf", json.dumps(res, ensure_ascii=False))
        self.assertEqual(res["found_on_right_page_first"], res["facts"])


if __name__ == "__main__":
    what, a, b = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    print(json.dumps({"find": run_find, "check": run_check, "pdf": run_pdf, "picture": run_picture}[what](a, b), ensure_ascii=False))
