"""Large PDFs open fast (helper Task 12) without changing any result.

1. Notes: 10,000 generated cases (+ held-out seeds): the anchor cases of test_pdf_notes (a note, then the PDF
   changed in one of 8 ways: same, text before, page before, sentence twice, letters folded, rewrapped, a word changed,
   deleted) placed inside a longer PDF (5–80 pages), with 0–6 more notes. Opening reads only the first pages and the
   notes' pages; every note must land exactly where find_anchor on EVERY page puts it.
2. Real printed PDFs: the pages read at open and the pages read later (layout_pages) are exactly the pages read all
   at once; the page sizes and turns are the same as loading each page; kept notes land in the same place.

  python3 -I test_pdf_open.py notes <first_seed> <n>
  python3 -I test_pdf_open.py real <pdf_glob> <max_files>
  python3 -m pytest test_pdf_open.py                      (a 2,500 sample + a small real check)
"""
from __future__ import annotations

import glob
import json
import os
import random
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "library"))
import pdf_app as A  # noqa: E402
import pdf_notes as P  # noqa: E402
import test_pdf_notes as T  # noqa: E402


def make_case(seed: int) -> dict:
    c = T.make_anchor_case(seed)
    if not c:
        return {}
    r = random.Random(seed * 7 + 1)
    before = r.choice((0, r.randint(1, 8), r.randint(9, 70)))
    after = r.choice((0, r.randint(1, 6), r.randint(7, 30)))
    filler = [T.pages_of([T.make_page(10_000_000 + seed * 100 + k)["text"]])[0] for k in range(before + after)]
    full = filler[:before] + c["pages"] + filler[before:]
    notes = [{"id": "n0", "anchor": {**c["anchor"], "page": c["anchor"]["page"] + before}}]
    extra = r.choice((0, r.randint(1, 6)))
    for k in range(extra):  # more notes on sentences that are still there (most of a real PDF's notes)
        pi = r.randrange(len(full))
        if full[pi]["sentences"]:
            s = r.choice(full[pi]["sentences"])
            notes.append({"id": f"n{k + 1}", "anchor": P.make_anchor(full, pi, s["start"], s["end"])})
    shape = (c["kind"], len(c["pages"]), before, after, extra)
    return {"seed": seed, "full": full, "notes": notes, "shape": shape}


def run_notes(start: int, n: int) -> dict:
    ok = done = lazy = 0
    fails, shapes = [], set()
    for seed in range(start, start + n):
        c = make_case(seed)
        if not c:
            continue
        done += 1
        shapes.add(c["shape"])
        full = c["full"]
        want_pages = set(range(min(len(full), A.FIRST_PAGES))) | {x["anchor"]["page"] for x in c["notes"]
                                                                  if 0 <= x["anchor"]["page"] < len(full)}
        part = [pg if i in want_pages else None for i, pg in enumerate(full)]
        read_all = []
        got, pages = A.place_notes(c["notes"], part, lambda: read_all.append(1) or full)
        want = [P.find_anchor(x["anchor"], full) for x in c["notes"]]
        same_pages = all(a is None or a == b for a, b in zip(pages, full))
        if [g["where"] for g in got] == want and same_pages and [g["id"] for g in got] == [x["id"] for x in c["notes"]]:
            ok += 1
        elif len(fails) < 8:
            fails.append({"seed": seed, "got": [g["where"] for g in got], "want": want})
        lazy += not read_all
    return {"cases": done, "pass": ok, "pass_rate": round(100 * ok / max(done, 1), 2),
            "shapes": round(100 * len(shapes) / max(done, 1), 1), "opened_without_reading_all": lazy, "fails": fails}


def check_real(pdf: str, rng: random.Random) -> list:
    why = []
    full = P.page_layout(pdf)
    with tempfile.TemporaryDirectory() as store:
        # kept notes on random sentences (some on later pages), as Ali left them
        alls = [(pi, s) for pi, pg in enumerate(full) for s in pg["sentences"]]
        picks = rng.sample(alls, min(len(alls), rng.randint(0, 4)))
        notes = [{"id": f"n{k}", "text": "note", "label": "", "anchor": P.make_anchor(full, pi, s["start"], s["end"])}
                 for k, (pi, s) in enumerate(picks)]
        if rng.random() < 0.2 and notes:  # a note whose page text no longer matches: must search every page
            notes[0]["anchor"]["page_sha"] = "0" * 16
        if notes:
            P.save_notes(store, P.sha_file(pdf), {"notes": notes, "marks": []})
        r = A.run({"op": "open", "path": pdf, "store": store})
        if not r.get("ok"):
            return [f"open refused {r}"]
        lay = r["layout"]
        if len(lay) != len(full):
            why.append(f"{len(lay)} pages, want {len(full)}")
        for i, pg in enumerate(lay):
            if pg is not None and pg != full[i]:
                why.append(f"page {i} read at open differs")
        rest = [i for i, pg in enumerate(lay) if pg is None]
        for k in range(0, len(rest), A.MAX_LAYOUT_PAGES):
            got = A.run({"op": "layout_pages", "path": pdf, "store": store, "pages": rest[k:k + A.MAX_LAYOUT_PAGES]})
            for i in rest[k:k + A.MAX_LAYOUT_PAGES]:
                if got["pages"].get(str(i)) != full[i]:
                    why.append(f"page {i} read later differs")
        for nt, got in zip(notes, r["notes"]):
            if got["where"] != P.find_anchor(nt["anchor"], full):
                why.append(f"note {nt['id']} placed differently")
    return why[:4]


def run_real(pattern: str, most: int) -> dict:
    files = sorted(glob.glob(pattern))[:most]
    rng = random.Random(12)
    fails, pages = [], 0
    for f in files:
        why = check_real(f, rng)
        pages += len(P.page_layout(f, set()))
        if why:
            fails.append({"file": f, "why": why})
    return {"files": len(files), "pages": pages, "pass": len(files) - len(fails), "fails": fails[:8]}


class TestOpen(unittest.TestCase):
    def test_notes_sample_2500(self):
        r = run_notes(5_000_021, 2_500)
        self.assertEqual(r["pass"], r["cases"], r["fails"][:2])

    def test_layout_pages_refuses_bad_input(self):
        for bad in (None, [], ["1"], [-1], list(range(A.MAX_LAYOUT_PAGES + 1))):
            r = A.run({"op": "layout_pages", "path": __file__, "store": "", "pages": bad})
            self.assertFalse(r["ok"])

    def test_real_files(self):
        # no big PDFs in the repo: make one here (12 blank pages)
        with tempfile.TemporaryDirectory() as d:
            from pypdf import PdfWriter
            w = PdfWriter()
            for k in range(12):
                w.add_blank_page(width=595, height=842)
            src = os.path.join(d, "blank12.pdf")
            with open(src, "wb") as f:
                w.write(f)
            r = A.run({"op": "open", "path": src, "store": d})
            self.assertTrue(r["ok"], r)
            self.assertEqual(len(r["layout"]), 12)
            self.assertEqual(sum(p is not None for p in r["layout"]), A.FIRST_PAGES)
            self.assertEqual(check_real(src, random.Random(1)), [])


if __name__ == "__main__":
    a = sys.argv
    if len(a) > 1 and a[1] == "notes":
        print(json.dumps(run_notes(int(a[2]), int(a[3])), ensure_ascii=False))
    elif len(a) > 1 and a[1] == "real":
        print(json.dumps(run_real(a[2], int(a[3])), ensure_ascii=False))
    else:
        unittest.main()
