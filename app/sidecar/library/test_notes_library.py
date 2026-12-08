"""PDF notes → a library (helper Task 11): 10,000 generated cases + a held-out set + a 2,500 sample in every run.

Each case: a library (sometimes with other books, sometimes one with the same title), a PDF name and 0–14 notes
(Arabic, English, mixed; HARD mode: extra spaces, line breaks, direction marks, Eastern digits, tashkeel, emoji, cut
text, empty cards, very long notes). Checked for every note: the page cited is the PDF's page, the sentence and the
note text are kept exactly (cleaned the way the library shows text), a search with the note's words finds that page,
the page opens with the note marked, and an answer quoting it with its citation passes the library's citation check.
Adding the same PDF again replaces its notes (none of the old ones left); a notes book never counts as "file changed"
or "gone" from a watched folder.

  python3 -I test_notes_library.py run <first_seed> <n>   → JSON summary
  python3 -m pytest test_notes_library.py                 → unit tests + the 2,500 sample
"""
from __future__ import annotations

import json
import os
import random
import re
import sqlite3
import sys
import tempfile
import unicodedata
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import library as L  # noqa: E402

EN = ("load chart boom radius outrigger counterweight crane lift tonnes check pads soft ground wind speed hook block "
      "operator signal inspection daily weekly cable sheave brake slew limit switch display alarm manual section "
      "permit site safety rigging sling shackle angle capacity plan meeting supervisor drawing revision steel beam "
      "column foundation concrete curing schedule delivery quote price invoice payment client approval").split()
AR = ("الحمولة الرافعة نصف القطر الأوزان الموازنة الذراع الأرض اللينة الرياح السرعة الخطاف الحبل الفحص اليومي "
      "الأسبوعي المشغل الإشارة التصريح الموقع السلامة الحزام الزاوية القدرة الخطة الاجتماع المشرف الرسمة الحديد "
      "الخرسانة الأساس التسليم السعر الفاتورة العميل الموافقة لازم نراجع بكرة الصبح مع المهندس كويس تمام").split()
EG = ("خلي بالك", "ده مهم", "اسأل علي", "مش متأكد", "نتأكد بكرة", "كلم المورد")
EMOJI = ("✅", "⚠️", "🏗️", "👍", "📌", "🔧")
MARKS = ("‏", "‎", "‫", "⁦", "​", "﻿", "­")
EASTERN = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")
NAMES = ("Operating manual", "KOC permit", "Q-2026-114", "Liebherr LTM 1100 load chart", "دليل التشغيل",
         "عرض سعر الحديد", "Site rules 2024", "Crane manual (100 t)", "Meeting notes 07-12", "تقرير الفحص اليومي")


def norm(s: str) -> str:
    """The test's own idea of 'as a reader sees it' (written separately from library.clean)."""
    s = unicodedata.normalize("NFKC", s)
    s = "".join(c for c in s if not (unicodedata.category(c) in ("Cf", "Cc") and c not in "\n\t\r "))
    return " ".join(s.split())


def phrase(rng: random.Random, lang: str, n: int) -> str:
    out = []
    for _ in range(n):
        k = lang if lang != "mix" else rng.choice(("en", "ar"))
        w = rng.choice(EN if k == "en" else AR)
        if k == "ar" and rng.random() < 0.08:
            w = rng.choice(EG)
        out.append(w)
        if rng.random() < 0.15:
            num = str(rng.choice((rng.randint(1, 999), rng.randint(1, 99) + rng.randint(0, 9) / 10)))
            out.append(num.translate(EASTERN) if k == "ar" and rng.random() < 0.5 else num)
    return " ".join(out)


def hard(rng: random.Random, s: str, feats: set) -> str:
    if rng.random() < 0.25:
        s = s.replace(" ", "  " if rng.random() < 0.5 else " \n ", rng.randint(1, 3)); feats.add("spaces")
    if rng.random() < 0.2:
        k = rng.randint(0, len(s)); s = s[:k] + rng.choice(MARKS) + s[k:]; feats.add("marks")
    if rng.random() < 0.1:
        s = s + " " + rng.choice(EMOJI); feats.add("emoji")
    if rng.random() < 0.08:
        s = s.replace("ا", "اً", 1).replace("ل", "لَ", 1); feats.add("tashkeel")
    if rng.random() < 0.05:
        s = s[: max(3, len(s) * 2 // 3)]; feats.add("cut")
    if rng.random() < 0.1:
        s = "\t" + s + "\n"; feats.add("edges")
    return s


def make_case(seed: int) -> dict:
    rng = random.Random(seed)
    feats: set = set()
    lang = rng.choice(("en", "ar", "mix"))
    name = rng.choice(NAMES)
    if rng.random() < 0.15:
        name = name + rng.choice((" [draft]", " (2)", " – final", "  v3 ")); feats.add("name_odd")
    pages = rng.choice((3, 12, 60, 400, 5000))
    notes = []
    for _ in range(rng.choice((0, 1, 1, 2, 3, 5, 8, 14))):
        sentence = hard(rng, phrase(rng, lang, rng.randint(4, 24)) + rng.choice((".", "", ":", "؟")), feats)
        if rng.random() < 0.03:
            sentence = sentence * 40; feats.add("long_sentence")
        text = hard(rng, phrase(rng, lang, rng.randint(2, 30)), feats)
        if rng.random() < 0.15:
            text = text + "\n" + phrase(rng, lang, rng.randint(2, 10)); feats.add("two_lines")
        if rng.random() < 0.04:
            text = rng.choice(("", "   ", "\n", "‏")); feats.add("empty_card")
        if rng.random() < 0.02:
            text = (text + " ") * 300; feats.add("long_note")
        notes.append({"page": rng.randint(1, pages), "sentence": sentence, "text": text})
    same_title = rng.random() < 0.1
    others = rng.choice((0, 0, 1, 3))
    again = rng.random() < 0.2  # Ali saves again later with changed notes
    later = [dict(n, text=n["text"] + " " + phrase(rng, lang, 3)) for n in notes[: rng.randint(1, max(1, len(notes)))]] if again else []
    shape = (lang, min(len(notes), 6), others, same_title, again, tuple(sorted(feats)), name, pages)
    return {"seed": seed, "name": name, "source": "%064x" % rng.getrandbits(256), "notes": notes, "others": others,
            "same_title": same_title, "later": later, "shape": shape, "rng": rng}


def _library(case: dict) -> sqlite3.Connection:
    db = L.prepare(sqlite3.connect(":memory:"))
    rng = case["rng"]
    for k in range(case["others"]):
        pages = [(str(i), phrase(rng, rng.choice(("en", "ar")), 60)) for i in range(1, rng.randint(2, 6))]
        L.insert_book(db, f"Book {k}", f"/nowhere/b{k}.pdf", "%064x" % rng.getrandbits(256), "pdf", pages)
    if case["same_title"]:
        L.insert_book(db, L.notes_title(case["name"]), "/nowhere/same.pdf", "%064x" % rng.getrandbits(256), "pdf",
                      [("1", "unrelated page text about something else entirely")])
    return db


def check_add(db, case: dict, notes: list, why: list, tag: str) -> dict | None:
    kept = [n for n in notes if norm(n["text"])]
    try:
        r = L.op_add_notes(db, case["name"], case["source"], notes)
    except L.Refused as ex:
        if not kept and ex.code == "no_notes":
            return None
        why.append(f"{tag}: refused {ex.code} {ex.detail}")
        return None
    if not kept:
        why.append(f"{tag}: added though no note has words"); return None
    if r["notes"] != len(kept) or r["pages"] != len({n["page"] for n in kept}):
        why.append(f"{tag}: counts {r['notes']}/{r['pages']} want {len(kept)}/{len({n['page'] for n in kept})}")
    title = r["title"]
    want_title = norm(case["name"]).replace("[", "(").replace("]", ")")[:180] + " (my notes)"
    if title != want_title and not (case["same_title"] and title.startswith(want_title + " (")):
        why.append(f"{tag}: title {title!r} want {want_title!r}")
    rows = db.execute("SELECT pg.label, p.text FROM passages p JOIN pages pg ON pg.book=p.book AND pg.page=p.page "
                      "WHERE p.book=?", (r["book"],)).fetchall()
    have = {}
    for lab, t in rows:
        have.setdefault(lab, []).append(t)
    for i, n in enumerate(kept):
        want = f"“{norm(n['sentence'])[:600]}” — my note: {norm(n['text'])[:4000]}"
        if want not in have.get(str(n["page"]), []):
            why.append(f"{tag}: note {i} not on page {n['page']} exactly"); continue
        # the chat finds it by its words …
        q = norm(n["text"])[:300]
        if L.words(q):
            res = L.op_search(db, q, limit=8)["results"]
            if not any(x["book"] == r["book"] and x["label"] == str(n["page"]) and x["cite"] == f"[{title}, p. {n['page']}]"
                       for x in res):
                why.append(f"{tag}: search for note {i} misses p. {n['page']}")
        # … opens the page with the note marked …
        pic = L.op_picture(db, "", r["book"], str(n["page"]), " ".join(norm(n["text"]).split()[:30]))  # whole words, as the chat marks
        if not pic["found"]:
            why.append(f"{tag}: page {n['page']} opened without the note marked")
        # … and a quote of it with its citation passes the citation check
        qw = norm(n["text"]).split()[:8]
        quote = " ".join(qw).replace('"', "")
        if quote and L.words(quote):
            ans = f'Your note says "{quote}" [{title}, p. {n["page"]}].'
            c = L.op_check(db, ans)
            if not c["all_right"]:
                why.append(f"{tag}: citation check {c['problems'][:2]}")
    return r


def run_case(case: dict) -> dict:
    why: list = []
    db = _library(case)
    books_before = db.execute("SELECT COUNT(*) FROM books").fetchone()[0]
    try:
        r = check_add(db, case, case["notes"], why, "first")
        if case["later"] and r:
            r2 = check_add(db, case, case["later"], why, "again")
            n_books = db.execute("SELECT COUNT(*) FROM books").fetchone()[0]
            if n_books != books_before + 1:
                why.append(f"again: {n_books} books, want {books_before + 1}")
            if r2 and not r2["replaced"]:
                why.append("again: not marked replaced")
            if r2 and r2["title"] != r["title"]:
                why.append(f"again: title changed {r['title']!r} → {r2['title']!r}")
            # the notes book now holds exactly the new notes (the number of a removed book can be used again, so
            # this compares the passages themselves)
            want = sorted(f"“{norm(n['sentence'])[:600]}” — my note: {norm(n['text'])[:4000]}" for n in case["later"] if norm(n["text"]))
            got = sorted(t for (t,) in db.execute("SELECT p.text FROM passages p JOIN books b ON b.id=p.book WHERE b.kind='notes'"))
            if got != want:
                why.append(f"again: notes book holds {len(got)} passages, want the {len(want)} new ones")
            fts = db.execute("SELECT COUNT(*) FROM passage_words").fetchone()[0]
            pas = db.execute("SELECT COUNT(*) FROM passages").fetchone()[0]
            if fts != pas:
                why.append(f"again: search index {fts} ≠ passages {pas}")
        if r:
            lst = {b["book"]: b for b in L.op_list(db)["books"]}
            nb = db.execute("SELECT id FROM books WHERE kind='notes'").fetchone()
            if not nb or lst[nb[0]]["kind"] != "notes" or not lst[nb[0]]["file_ok"]:
                why.append("list: notes book missing or 'file changed'")
            if case["seed"] % 40 == 0:
                with tempfile.TemporaryDirectory() as d:
                    sc = L.op_scan(db, d)
                    if any(g["book"] == nb[0] for g in sc["gone"]):
                        why.append("scan: notes book counted as gone")
    except Exception as ex:  # a crash is a failure, never a skip
        why.append(f"crash: {type(ex).__name__}: {ex}")
    finally:
        db.close()
    return {"seed": case["seed"], "ok": not why, "why": why[:4]}


def run(start: int, n: int) -> dict:
    results, shapes, notes = [], set(), 0
    for seed in range(start, start + n):
        c = make_case(seed)
        shapes.add(c["shape"])
        notes += len(c["notes"]) + len(c["later"])
        results.append(run_case(c))
    ok = sum(r["ok"] for r in results)
    return {"cases": n, "pass": ok, "pass_rate": round(100 * ok / max(n, 1), 2),
            "shapes": round(100 * len(shapes) / max(n, 1), 1), "notes": notes,
            "fails": [r for r in results if not r["ok"]][:8]}


class TestNotesLibrary(unittest.TestCase):
    def setUp(self):
        self.db = L.prepare(sqlite3.connect(":memory:"))

    def tearDown(self):
        self.db.close()

    def test_one_note_is_cited_like_a_book_page(self):
        r = L.op_add_notes(self.db, "Operating manual", "a" * 64,
                           [{"page": 187, "sentence": "Max 18.6 t at 12 m.", "text": "We plan 14 t at GC-15"}])
        self.assertEqual((r["title"], r["notes"], r["pages"], r["replaced"]), ("Operating manual (my notes)", 1, 1, False))
        hit = L.op_search(self.db, "plan 14 t GC-15")["results"][0]
        self.assertEqual((hit["label"], hit["cite"]), ("187", "[Operating manual (my notes), p. 187]"))
        self.assertEqual(hit["passage"], "“Max 18.6 t at 12 m.” — my note: We plan 14 t at GC-15")

    def test_refusals_change_nothing(self):
        for bad in ({"source": "../x"}, {"notes": "x"}, {"notes": [{"page": 0, "text": "a"}]},
                    {"notes": [{"page": "x", "text": "a"}]}, {"notes": [{"page": 1, "text": 5}]},
                    {"notes": [{"page": 1, "text": "  "}]}):
            spec = {"source": "b" * 64, "notes": [{"page": 1, "text": "x"}], **bad}
            with self.assertRaises(L.Refused):
                L.op_add_notes(self.db, "P", spec["source"], spec["notes"])
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM books").fetchone()[0], 0)

    def test_adding_again_replaces(self):
        L.op_add_notes(self.db, "P", "c" * 64, [{"page": 1, "sentence": "s", "text": "old words alpha"}])
        r = L.op_add_notes(self.db, "P", "c" * 64, [{"page": 2, "sentence": "s", "text": "new words beta"}])
        self.assertTrue(r["replaced"])
        self.assertEqual(L.op_search(self.db, "alpha")["results"], [])
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM books").fetchone()[0], 1)

    def test_sample_2500(self):
        r = run(5_000_011, 2_500)
        self.assertGreaterEqual(r["pass_rate"], 99.9, r["fails"])
        self.assertGreaterEqual(r["shapes"], 60, r)


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "run":
        print(json.dumps(run(int(sys.argv[2]), int(sys.argv[3])), ensure_ascii=False))
    else:
        unittest.main()
