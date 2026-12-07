"""Reading scanned pages (OCR, Lesson 70), measured on REAL scans made here: real pages printed by the browser engine
(Arabic, English, mixed; text from meaning_fixtures.json plus facts with numbers), drawn as pictures at 150–300 dpi with
scan damage (grey, noise, a small tilt, blur, JPEG, low contrast), then saved as a picture-only PDF — a PDF with no text,
like a scanner makes. The book goes through `add` (its pages are counted as scanned) and `ocr`, then:

  - words read right: the share of the page's words (folded) found by OCR;
  - numbers read right: every number of the page, exactly;
  - found: the planted fact's words + number → the right page first (search, as the AI does).

The OCR pack (RapidOCR + the Arabic PP-OCRv5 model) is SA_OCR_PACK (lib/ + models/); without it: SKIPPED.

  SA_OCR_PACK=… python3 -I test_ocr.py <from_seed> <n>
"""
from __future__ import annotations

import io
import json
import os
import random
import shutil
import sys
import tempfile
import unittest
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "files"))
import library as L  # noqa: E402

FX = json.load(open(os.path.join(HERE, "meaning_fixtures.json"), encoding="utf-8"))
BROWSER = os.environ.get("SA_BROWSER", "/opt/pw-browsers/chromium")
FONTS = {"ar": ["serif", "sans-serif", "'Noto Naskh Arabic', serif", "'Noto Kufi Arabic', sans-serif"], "en": ["serif", "sans-serif", "monospace"]}


def page_text(r: random.Random, lang: str) -> tuple:
    """(paragraphs, the fact sentence with its number)."""
    golds = [t["gold"][1 if lang == "ar" else 0] for t in FX["topics"]]
    fills = [f for f in FX["fill"] if any("؀" <= c <= "ۿ" for c in f) == (lang == "ar")]
    paras = r.sample(golds, r.randint(1, 3)) + r.sample(fills, r.randint(0, 3))
    r.shuffle(paras)
    num = str(r.randint(12, 98765))
    fact = (f"رقم الطلب {num} مسجل في دفتر الموقع." if lang == "ar" else f"Order number {num} is written in the site book.")
    paras.insert(r.randrange(len(paras) + 1), fact)
    return paras, fact, num


def damage(img, r: random.Random, kinds: list):
    from PIL import Image, ImageEnhance, ImageFilter
    img = img.convert("L")
    if r.random() < 0.5:
        kinds.append("tilt")
        img = img.rotate(r.uniform(-1.5, 1.5), expand=True, fillcolor=255, resample=Image.BICUBIC)
    if r.random() < 0.4:
        kinds.append("blur")
        img = img.filter(ImageFilter.GaussianBlur(r.uniform(0.4, 1.0)))
    if r.random() < 0.4:
        kinds.append("contrast")
        img = ImageEnhance.Contrast(img).enhance(r.uniform(0.5, 0.8))
    if r.random() < 0.4:
        kinds.append("noise")
        px = img.load()
        w, h = img.size
        for _ in range(w * h // 60):
            x, y = r.randrange(w), r.randrange(h)
            px[x, y] = r.choice((0, 90, 200, 255))
    if r.random() < 0.5:
        kinds.append("jpeg")
        b = io.BytesIO()
        img.save(b, "JPEG", quality=r.randint(35, 85))
        img = Image.open(io.BytesIO(b.getvalue()))
    return img.convert("RGB")


def make_scan(seed: int, d: str) -> dict:
    from pdf_html import print_pdf
    import pypdfium2 as pdfium
    r = random.Random(seed)
    n = r.randint(1, 3)
    pages, kinds = [], []
    for _ in range(n):
        lang = r.choice(["ar", "ar", "en", "mixed"])
        if lang == "mixed":
            a, f, num = page_text(r, "ar")
            e, _, _ = page_text(r, "en")
            paras, lang_shown = a[:2] + e[:1] + [f], "mixed"
        else:
            paras, f, num = page_text(r, lang)
            lang_shown = lang
        pages.append({"paras": paras, "fact": f, "num": num, "lang": lang_shown})
    font_lang = lambda p: "en" if p["lang"] == "en" else "ar"  # noqa: E731
    body = "".join(f'<section dir="{"ltr" if p["lang"] == "en" else "rtl"}" style="page-break-after:always;font-family:{r.choice(FONTS[font_lang(p)])};'
                   f'font-size:{r.choice([12, 13, 14, 16])}px;line-height:1.6">' + "".join(f"<p>{x}</p>" for x in p["paras"]) + "</section>" for p in pages)
    hp = os.path.join(d, "b.html")
    open(hp, "w", encoding="utf-8").write(f'<html><meta charset="utf-8"><body>{body}</body></html>')
    printed = os.path.join(d, "printed.pdf")
    print_pdf(BROWSER, hp, printed)
    doc = pdfium.PdfDocument(printed)
    dpi = r.choice([150, 200, 300])
    imgs = [damage(doc[i].render(scale=dpi / 72).to_pil(), r, kinds) for i in range(len(doc))]
    doc.close()
    scan = os.path.join(d, "Scanned book.pdf")
    imgs[0].save(scan, "PDF", resolution=dpi, save_all=True, append_images=imgs[1:])
    return {"path": scan, "pages": pages, "dpi": dpi, "kinds": sorted(set(kinds)), "printed_pages": len(imgs)}


def run(start: int, n: int, pack: str) -> dict:
    engine = L._ocr_engine(pack)
    tot_w = got_w = tot_n = got_n = found = facts = 0
    by = {}
    fails = []
    shapes = set()
    for seed in range(start, start + n):
        d = tempfile.mkdtemp(prefix="libocr_")
        try:
            s = make_scan(seed, d)
            if s["printed_pages"] != len(s["pages"]):
                fails.append((seed, "a page did not fit on one printed page"))  # generator limit, said openly
                continue
            lib = os.path.join(d, "lib")
            add = L.run({"op": "add", "files": [s["path"]]}, lib)
            book = add["added"][0]["book"]
            assert add["added"][0]["empty_pages"] == len(s["pages"]), add  # a picture-only PDF: every page counted
            db = L.open_db(lib)
            try:
                out = L.op_ocr(db, book, True, pack, engine)
                for i, p in enumerate(s["pages"], start=1):
                    text = db.execute("SELECT text FROM pages WHERE book = ? AND page = ?", (book, i)).fetchone()[0]
                    want = Counter(w for x in p["paras"] for w in L.words(x))
                    have = Counter(L.words(text))
                    ok_w = sum(min(c, have[w]) for w, c in want.items())
                    nums = [w for w in want.elements() if w.isdigit()]
                    ok_n = sum(min(c, have[w]) for w, c in Counter(nums).items())
                    tot_w += sum(want.values()); got_w += ok_w; tot_n += len(nums); got_n += ok_n
                    b = by.setdefault(f"{p['lang']}@{s['dpi']}", [0, 0])
                    b[0] += sum(want.values()); b[1] += ok_w
                    shapes.add((p["lang"], s["dpi"], tuple(s["kinds"]), len(s["pages"])))
                    res = L.op_search(db, p["fact"], 3)["results"]
                    facts += 1
                    if res and (res[0]["book"], res[0]["page"]) == (book, i):
                        found += 1
                    else:
                        fails.append((seed, i, p["lang"], s["dpi"], s["kinds"], text[:120]))
                assert out["read"] == len(s["pages"])
                assert L.op_ocr(db, book, True, pack, engine)["read"] == 0  # read once: a second run has nothing to do
            finally:
                db.close()
        finally:
            shutil.rmtree(d, ignore_errors=True)
    pct = lambda a, b: round(100.0 * a / b, 1) if b else None  # noqa: E731
    return {"books": n, "pages": facts, "words_read_right": pct(got_w, tot_w), "numbers_read_right": pct(got_n, tot_n),
            "fact_found_first": pct(found, facts), "by_lang_dpi": {k: pct(v[1], v[0]) for k, v in sorted(by.items())},
            "shapes": len(shapes), "fails": fails[:8]}


class Always(unittest.TestCase):
    def test_line_order(self):
        self.assertEqual(L.ocr_line("ضرألا لبقت الو"), "ولا تقبل الأرض")
        self.assertEqual(L.ocr_line("ةعاس 2000 لك"), "كل 2000 ساعة")
        self.assertEqual(L.ocr_line("Order number 4521 is written"), "Order number 4521 is written")
        self.assertEqual(L.ocr_line("LTM 1100 جنوا LTM"), "LTM 1100 اونج LTM")
        # a letter o read for a zero comes back as 0, only inside numbers (a mistake found in the measurement)
        self.assertEqual(L.ocr_line("Order number 85o74, allow 30o kN of 1,o00 kg"), "Order number 85074, allow 300 kN of 1,000 kg")
        self.assertEqual(L.ocr_line("go to No. 5 on top"), "go to No. 5 on top")
        # a number glued to an Arabic word keeps its digits in order (held-out OCR run: "487مسجل")
        self.assertEqual(L.ocr_line("عقوملا لجسم487 بلطلا مقر"), "رقم الطلب 487 مسجل الموقع")

    def test_lines_put_together(self):
        class R:  # what RapidOCR returns: boxes (4 corners) and texts, in any order
            boxes = [[(300, 10), (500, 10), (500, 30), (300, 30)], [(10, 12), (250, 12), (250, 30), (10, 30)], [(10, 60), (500, 60), (500, 80), (10, 80)]]
            txts = ["ضرألا", "لبقت الو", "Line two"]
        self.assertEqual(L.ocr_image(lambda img: R, None), "الأرض ولا تقبل\nLine two")

    def test_refusals(self):
        import sqlite3
        db = L.prepare(sqlite3.connect(":memory:"))
        with self.assertRaises(L.Refused):
            L.op_ocr(db, 99, False, "/nowhere")
        bid, _ = L.insert_book(db, "Notes", "/n.txt", "s", "text", [("§1", "")])
        self.assertEqual(L.op_ocr(db, bid, False, "/nowhere")["read"], 0)  # only PDFs have page pictures
        with self.assertRaises(L.Refused) as e:
            L._ocr_engine("/nowhere")
        self.assertEqual(e.exception.code, "no_ocr_pack")


class WithFakeReader(unittest.TestCase):
    def test_scanned_book_is_read_once_and_marked(self):
        from PIL import Image
        d = tempfile.mkdtemp(prefix="libocr_")
        try:
            pdf = os.path.join(d, "Scan.pdf")
            pics = [Image.new("RGB", (400, 500), "white") for _ in range(2)]
            pics[0].save(pdf, "PDF", save_all=True, append_images=pics[1:])
            add = L.run({"op": "add", "files": [pdf]}, os.path.join(d, "lib"))
            book = add["added"][0]["book"]
            self.assertEqual(add["added"][0]["empty_pages"], 2)
            calls = []

            class R:
                boxes = [[(10, 10), (390, 10), (390, 30), (10, 30)]]
                txts = ["Order number 85o74 is written in the site book"]

            def fake(img):
                calls.append(img.shape)
                return R
            db = L.open_db(os.path.join(d, "lib"))
            out = L.op_ocr(db, book, True, "/no-pack-needed", fake)
            self.assertEqual(out["read"], 2)
            self.assertEqual(len(calls), 2)
            res = L.op_search(db, "order number 85074", 3)["results"]
            self.assertTrue(res and res[0]["scanned"], res)  # the AI is told this text came from a picture
            self.assertEqual(L.op_ocr(db, book, True, "/no-pack-needed", fake)["read"], 0)  # read once
            self.assertEqual(len(calls), 2)
            self.assertEqual(db.execute("SELECT empty_pages FROM books WHERE id = ?", (book,)).fetchone()[0], 0)
            db.close()
            open(pdf, "ab").write(b"%changed")  # the file changed since it was added: refused, nothing read
            db = L.open_db(os.path.join(d, "lib"))
            db.execute("UPDATE pages SET ocr = 0, text = '' WHERE book = ?", (book,))
            with self.assertRaises(L.Refused) as e:
                L.op_ocr(db, book, True, "/no-pack-needed", fake)
            self.assertEqual(e.exception.code, "book_changed")
            db.close()
        finally:
            shutil.rmtree(d, ignore_errors=True)

    def test_an_old_library_opens_and_keeps_its_pages(self):
        import sqlite3
        db = sqlite3.connect(":memory:")
        db.executescript("""CREATE TABLE books(id INTEGER PRIMARY KEY, title TEXT NOT NULL, path TEXT NOT NULL,
            sha256 TEXT NOT NULL UNIQUE, kind TEXT NOT NULL, pages INTEGER NOT NULL, empty_pages INTEGER NOT NULL, added TEXT NOT NULL);
            CREATE TABLE pages(book INTEGER NOT NULL, page INTEGER NOT NULL, label TEXT NOT NULL, text TEXT NOT NULL,
            PRIMARY KEY(book, page));
            INSERT INTO books VALUES (1, 'Old', '/o.pdf', 'x', 'pdf', 1, 0, 'then');
            INSERT INTO pages VALUES (1, 1, '1', 'kept text');""")  # a library from before schema 2 and 3
        L.prepare(db)
        self.assertEqual(db.execute("SELECT text, alt, ocr FROM pages").fetchall(), [("kept text", "", 0)])

    def test_text_pages_are_never_marked_scanned(self):
        import sqlite3
        db = L.prepare(sqlite3.connect(":memory:"))
        L.insert_book(db, "Notes", "/n.txt", "s", "text", [("1", "the boom angle indicator is checked daily")])
        self.assertNotIn("scanned", L.op_search(db, "boom angle indicator", 3)["results"][0])


@unittest.skipUnless(os.environ.get("SA_OCR_PACK"), "SKIPPED: set SA_OCR_PACK to the OCR pack (lib/ + models/)")
class Real(unittest.TestCase):
    def test_scans(self):
        r = run(1, int(os.environ.get("SA_OCR_N", "6")), os.environ["SA_OCR_PACK"])
        self.assertGreaterEqual(r["fact_found_first"], 80.0, r)


if __name__ == "__main__":
    print(json.dumps(run(int(sys.argv[1]), int(sys.argv[2]), os.environ["SA_OCR_PACK"]), ensure_ascii=False))
