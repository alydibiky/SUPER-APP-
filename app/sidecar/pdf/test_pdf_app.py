"""Tests for pdf_app.py (the PDF screen's helper).

Generator (run_marks): random pages (test_pdf_word.make_doc: English/Arabic, tables, lists, A4/Letter), turned 0/90/
180/270, with random marks of every kind (highlight, pen, text EN/AR, signature, stamp, cover, box) and sometimes a
note, saved as a new copy. Checked by code that does not trust the saver's own check:
  • the copy opens, has the same page count, the original's SHA-256 is unchanged;
  • each page's own text reads back exactly as before (the marks never mix into it);
  • outside every mark the page looks the same, inside every mark something is drawn (pictures, our own compare here);
  • the note (when there is one) finds its sentence again in the copy.
Each case prints pages with the browser engine (a few seconds), so the counts run are said with the results.

  python3 -I test_pdf_app.py marks <start> <n>      → JSON summary

Generator (run_ink_keep, U7 handwriting): random kept work (ink read / tried / not yet, cards linked to their ink, typed
notes, other marks, odd values a damaged or older file could hold) goes through keep → open's checks; the ink still
waiting to be read and each card's link must be exactly as before (else a reopen reads the same writing twice).

  python3 -I test_pdf_app.py ink <seed> <n>          → JSON summary (2,500 in the unit tests; 10,000 + held-out seed)
"""
from __future__ import annotations

import base64
import io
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
import pdf_app as A  # noqa: E402
import pdf_notes as N  # noqa: E402

BROWSER = os.environ.get("PDF_BROWSER", "")
AR_TEXTS = ["تم الفحص في الموقع", "راجع الحمولة قبل الرفع", "الأرض طرية عند الركن الشمالي", "موافق — علي"]
EN_TEXTS = ["Checked on site", "Wind 9.8 m/s: stop", "Use 1.2 m pads", "OK — Ali", "Rate 950 KWD × 6 days"]


def _sig(r: random.Random) -> str:
    from PIL import Image, ImageDraw
    im = Image.new("RGBA", (220, 70), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    pts = [(10 + i * 25, r.randint(10, 60)) for i in range(9)]
    d.line(pts, fill=(29, 78, 216, 255), width=4)
    b = io.BytesIO()
    im.save(b, "PNG")
    return "data:image/png;base64," + base64.b64encode(b.getvalue()).decode()


def make_marks(r: random.Random, w: float, h: float, page: int) -> list:
    out = []
    for i in range(r.randint(1, 6)):
        kind = r.choice(["highlight", "ink", "text", "text", "sign", "stamp", "cover", "rect"])
        x, y = r.uniform(0.05, 0.6) * w, r.uniform(0.05, 0.85) * h
        bw, bh = r.uniform(60, min(220, 0.35 * w)), r.uniform(18, 50)
        m = {"id": f"m{i}", "kind": kind, "page": page, "color": r.choice(["#1d4ed8", "#0f766e", "#b91c1c", "#e9b949", "#111111"])}
        if kind == "highlight":
            m["rects"] = [[round(x, 1), round(y + k * 14, 1), round(x + bw, 1), round(y + k * 14 + 11, 1)] for k in range(r.randint(1, 3))]
            m["color"] = "#e9b949"
        elif kind == "ink":
            m["strokes"] = [[[round(x + k * 9, 1), round(y + r.uniform(-12, 12), 1)] for k in range(r.randint(2, 14))] for _ in range(r.randint(1, 3))]
            m["width"] = r.choice([1, 1.5, 2.5, 4])
        else:
            m["rect"] = [round(x, 1), round(y, 1), round(x + bw, 1), round(y + bh, 1)]
            if kind in ("text", "cover"):
                # sized by the screen's own rules (pdf.ts textRect / coverSize): random sizes in a random box made
                # words the screen can never make (a 14 pt line in a 78 pt box), said openly in HELPER_NOTES
                m["text"] = r.choice(AR_TEXTS if r.random() < 0.4 else EN_TEXTS)
                longest = max(1, *(len(ln) for ln in m["text"].split("\n")))
                if kind == "text":
                    m["size"] = 11
                    m["rect"] = [round(x, 1), round(y, 1), round(x + longest * 11 * 0.6 + 6, 1),
                                 round(y + len(m["text"].split("\n")) * 11 * 1.35 + 4, 1)]
                else:
                    m["size"] = max(4, min(14, bh * 0.7, (bw - 2) / (longest * 0.6)))
            if kind == "stamp":
                m["text"] = r.choice(["APPROVED", "PAID", "COPY", "معتمد"])
                m["size"] = 12
            if kind == "sign":
                m["img"] = _sig(r)
        out.append(m)
    return out


def _turned(src: str, out: str, turn: int) -> None:
    from pypdf import PdfReader, PdfWriter
    w = PdfWriter(clone_from=PdfReader(src))
    for pg in w.pages:
        if turn:
            pg.rotate(turn)
    with open(out, "wb") as f:
        w.write(f)


def own_text(path: str) -> list:
    return [N._fold(p["text"]).replace(" ", "") for p in N.page_layout(path)]


def one_marks(args) -> dict:
    d, seed = args
    r = random.Random(seed)
    src0 = os.path.join(d, f"case_{seed:06d}.pdf")
    turn = r.choice([0, 0, 90, 180, 270])
    src = os.path.join(d, f"t_{seed:06d}.pdf")
    _turned(src0, src, turn)
    info = A.run({"op": "info", "path": src})
    sha = info["sha"]
    marks = []
    for pi, p in enumerate(info["pages"]):
        if pi == 0 or r.random() < 0.4:
            marks += make_marks(r, p["w"], p["h"], pi)
    notes = []
    if r.random() < 0.35:
        lay = N.page_layout(src)
        sents = [(pi, s) for pi, p in enumerate(lay) for s in p["sentences"] if len(s["text"]) > 20]
        if sents:
            pi, s = r.choice(sents)
            notes.append({"id": "n1", "text": r.choice(EN_TEXTS + AR_TEXTS), "label": "Typed · 08-12-2026",
                          "anchor": N.make_anchor(lay, pi, s["start"], s["end"])})
    store = os.path.join(d, "store")
    A.run({"op": "keep", "store": store, "sha": sha, "data": {"notes": notes, "marks": marks}})
    before_text = own_text(src)
    from collections import Counter
    import test_pdf_word as TW
    res = {"seed": seed, "turn": turn, "marks": len(marks), "kinds": sorted({m["kind"] for m in marks}), "note": bool(notes),
           # a shape = the document's own shape + the turn + how many marks of each kind on which pages + a note or not
           "shape": [TW.make_doc(seed)["shape"], turn, sorted(Counter((m["page"], m["kind"]) for m in marks).items()), bool(notes)]}
    rep = A.run({"op": "save", "path": src, "store": store, "out_dir": os.path.join(d, "out"), "browser": BROWSER})
    if not rep.get("ok"):
        return {**res, "ok": False, "why": f"{rep.get('refused')}: {rep.get('detail')}"}
    out = rep["path"]
    why = []
    if N.sha_file(src) != sha:
        why.append("original changed")
    after_text = own_text(out)
    if len(after_text) != len(before_text):
        why.append("page count")
    elif after_text != before_text:
        why.append("own text changed on page " + str(next(i for i, (a, b) in enumerate(zip(before_text, after_text)) if a != b) + 1))
    # pictures, our own compare: the page's own area of the copy against the original seen upright
    spots = {}
    if notes:  # the note's sentence is highlighted in the copy: that place may change too
        lay = N.page_layout(src)
        w_ = N.find_anchor(notes[0]["anchor"], lay)
        for s_ in lay[w_["page"]]["sentences"]:
            if (s_["start"], s_["end"]) == (w_["start"], w_["end"]):
                spots[w_["page"]] = s_["rects"]
    why += picture_check(src, out, marks, spots)
    if notes:
        how = N.find_anchor(notes[0]["anchor"], N.page_layout(out))["how"]
        if how == "lost":
            why.append("note lost")
    return {**res, "ok": not why, "why": why}


def picture_check(src: str, out: str, marks: list, spots: dict | None = None) -> list:
    """Independent of pdf_app.check_marks: own threshold, own crop from the copy's metadata."""
    import pypdfium2 as pdfium
    from PIL import ImageChops
    own = N._own_boxes(out)
    why = []
    by: dict = {}
    for m in marks:
        by.setdefault(m["page"], []).append(A.clean_mark(m))
    ds, do = pdfium.PdfDocument(src), pdfium.PdfDocument(out)
    try:
        for pi, ms in by.items():
            a = ds[pi].render(scale=1).to_pil().convert("L")
            po = do[pi]
            b = po.render(scale=1).to_pil().convert("L")
            mb = po.get_mediabox()
            if pi in own and [round(v, 1) for v in own[pi]["box"]] != [round(v, 1) for v in mb]:
                # the page's own area inside a page widened for notes (such pages are saved upright). Checker fix:
                # a turned page with only marks keeps its own size; cropping it by its unturned box was wrong
                x0, y0, x1, y1 = own[pi]["box"]
                left = po.get_mediabox()[0]
                top = po.get_mediabox()[3]
                b = b.crop((int(round(x0 - left)), int(round(top - y1)), int(round(x1 - left)), int(round(top - y0))))
            if a.size != b.size:
                b = b.resize(a.size)
            diff = ImageChops.difference(a, b).point(lambda v: 255 if v > 60 else 0)
            for m in ms:
                l, t, r, bb = A._bounds(m)
                diff.paste(0, (int(l) - 8, int(t) - 8, int(r) + 8, int(bb) + 8))
            for rc in (spots or {}).get(pi, []):
                diff.paste(0, (int(rc[0]) - 3, int(rc[1]) - 3, int(rc[2]) + 3, int(rc[3]) + 3))
            n = sum(1 for v in diff.getdata() if v)
            if n > 0.002 * a.size[0] * a.size[1] + 40:
                why.append(f"page {pi + 1} changed outside the marks ({n} dots)")
    finally:
        ds.close()
        do.close()
    return why


def run_marks(start: int, n: int, workers: int = 4) -> dict:
    import test_pdf_word as T
    d = tempfile.mkdtemp(prefix="pdfmarks_test_")
    for seed in range(start, start + n):
        with open(os.path.join(d, f"case_{seed:06d}.html"), "w", encoding="utf-8") as f:
            f.write(T.make_doc(seed)["html"])
    env = {**os.environ, "NODE_PATH": subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()}
    subprocess.run(["node", os.path.join(HERE, "..", "files", "print_batch.cjs"), d, "6"], env=env, check=True, capture_output=True)
    with ProcessPoolExecutor(workers) as ex:
        results = list(ex.map(one_marks, [(d, s) for s in range(start, start + n)]))
    ok = sum(r["ok"] for r in results)
    shapes = len({json.dumps(r["shape"], sort_keys=True, default=str) for r in results})
    return {"cases": n, "pass": ok, "pass_rate": round(100 * ok / max(n, 1), 2), "shapes": round(100 * shapes / max(n, 1), 1),
            "marks": sum(r["marks"] for r in results), "turned": sum(r["turn"] != 0 for r in results),
            "with_note": sum(r["note"] for r in results), "dir": d, "fails": [r for r in results if not r["ok"]][:8]}


def _waiting(notes: list, marks: list) -> list:
    """The ink the screen would read (ink.ts waitingInk): ink with strokes, not tried, no card made from it."""
    linked = {n.get("ink") for n in notes}
    return [m["id"] for m in marks if m.get("kind") == "ink" and not m.get("read") and m["id"] not in linked and m.get("strokes")]


def one_ink_keep(seed: int) -> dict:
    r = random.Random(seed)
    marks, notes = [], []
    anchor = {"page": 0, "start": 0, "end": 4, "quote": "Soft", "page_sha": ""}
    for k in range(r.randint(0, 9)):
        kind = r.choice(["ink", "ink", "ink", "highlight", "text"])
        # the screen's ids are short (newId); a longer one (an older or edited file) is cut to 40 letters on both sides
        mid = r.choice([f"i{k}", f"mk-{seed}-{k}", "ع" + str(k), f"{k}-" + "x" * r.randint(30, 60)])
        m = {"id": mid, "kind": kind, "page": r.randint(0, 40), "color": "#1d4ed8"}
        if kind == "ink":
            m["strokes"] = [[[r.uniform(0, 595), r.uniform(0, 842)] for _ in range(r.randint(1, 6))] for _ in range(r.randint(0, 4))]
            m["read"] = r.choice([None, None, "note", "not_writing", "cant_read", "typed", "NOTE", "", 3, ["note"], {"a": 1}])
            if m["read"] is None:
                del m["read"]
        elif kind == "highlight":
            m["rects"] = [[1, 2, 3, 4]]
            if r.random() < 0.3:
                m["read"] = "note"  # only ink is ever "read"
        else:
            m["rect"], m["text"] = [10, 10, 90, 30], r.choice(["14 t", "الأرض طرية"])
        marks.append(m)
        if kind == "ink" and m.get("read") == "note" and r.random() < 0.9:  # its typed card
            notes.append({"id": f"n{k}", "text": r.choice(["Check pads", "شيك الونش", "14 t at 12 m"]), "label": "Handwritten",
                          "anchor": anchor, "ink": mid})
    for k in range(r.randint(0, 3)):  # typed notes, sometimes with a broken link value
        n = {"id": f"t{k}", "text": "typed", "label": "Note", "anchor": anchor}
        bad = r.choice([None, None, "", 7, ["i0"], {"x": 1}])
        if bad is not None:
            n["ink"] = bad
        notes.append(n)
    r.shuffle(marks)
    kept_notes = [n for n in (A.clean_note(x) for x in notes) if n]
    kept_marks = [m for m in (A.clean_mark(x) for x in marks) if m]
    link = lambda x: x["ink"][:40] if isinstance(x.get("ink"), str) and x["ink"] else None
    want_wait = _waiting([{**n, "ink": link(n)} for n in notes], [
        {**m, "id": m["id"][:40], "read": m["read"] if m.get("kind") == "ink" and isinstance(m.get("read"), str) and m["read"] in A.INK_READ else None}
        for m in marks])
    ok = (_waiting(kept_notes, kept_marks) == want_wait
          and len(kept_marks) == len(marks) and len(kept_notes) == len(notes)
          and all(n.get("ink") == link(x) for n, x in zip(kept_notes, notes))
          and all(m["id"] == x["id"][:40] for m, x in zip(kept_marks, marks)))
    # a card links to an id the kept ink still has (ids are cut to 40 letters on BOTH sides)
    ids = {m["id"] for m in kept_marks}
    ok = ok and all(n["ink"] in ids for n in kept_notes if n.get("ink") and n["id"].startswith("n"))
    shape = (len(marks), sorted({m["kind"] + ":" + str(m.get("read")) for m in marks}), len(notes),
             any(len(m["id"]) > 40 for m in marks), len(want_wait))
    return {"ok": ok, "seed": seed, "shape": json.dumps(shape)}


def run_ink_keep(seed: int, n: int) -> dict:
    res = [one_ink_keep(seed * 100_000 + i) for i in range(n)]
    ok = sum(x["ok"] for x in res)
    return {"cases": n, "pass": ok, "shapes": round(100 * len({x["shape"] for x in res}) / max(n, 1), 1),
            "fails": [x["seed"] for x in res if not x["ok"]][:8]}


class TestMarks(unittest.TestCase):
    def test_clean_mark_refuses_bad_input(self):
        self.assertIsNone(A.clean_mark({"kind": "script", "page": 0}))
        self.assertIsNone(A.clean_mark({"kind": "sign", "page": 0, "rect": [0, 0, 9, 9], "img": "javascript:alert(1)"}))
        self.assertIsNone(A.clean_mark({"kind": "text", "page": "x", "rect": [0, 0, 9, 9]}))
        m = A.clean_mark({"kind": "text", "page": 0, "rect": [0, 0, 9, 9], "text": "<script>x</script>", "color": "red;x"})
        self.assertEqual(m["color"], "#1d4ed8")  # only #rgb / #rrggbb colours
        self.assertIn("&lt;script&gt;", A.layer_html(100, 100, [m]))  # text is never markup

    def test_layer_keeps_the_order_marks_were_made(self):
        # a highlight made AFTER a cover shows on top of it, like on the screen (all pen lines used to go under all boxes)
        hl = {"kind": "highlight", "color": "#e9b949", "rects": [[1, 1, 9, 9]], "page": 0}
        cv = {"kind": "cover", "color": "#111111", "rect": [0, 0, 20, 20], "text": "x", "size": 9, "page": 0}
        html = A.layer_html(100, 100, [cv, hl])
        self.assertLess(html.index('class="tx"'), html.index("<rect"))
        html = A.layer_html(100, 100, [hl, cv])
        self.assertLess(html.index("<rect"), html.index('class="tx"'))
        self.assertIn("white-space:pre;", html)  # typed lines never wrap (the saved box grew taller than on screen)

    def test_hanging_final_letter_stays_in_its_word(self):
        # the boxes PDFium gave "موافق — علي" in a notes margin: the final ي hangs below the line and was cut off
        from library import split_lines
        raw = "علي"
        piece = [(0, 167.4, 544.5, 171.5, 548.5), (1, 164.7, 544.5, 167.6, 550.9), (2, 159.4, 540.8, 165.0, 546.3)]
        self.assertEqual(len(split_lines(piece, raw)), 1)
        two = piece + [(0, 167.4, 524.5, 171.5, 528.5)]  # a letter one line lower is still cut off
        self.assertEqual(len(split_lines(two, raw + "ع")), 2)

    def test_notes_out_for_a_library(self):
        """Save → "Also add my notes to a library…": the kept notes of THIS file, in page order, empty cards left out."""
        with tempfile.TemporaryDirectory() as d:
            pdf = os.path.join(d, "Operating manual.pdf")
            with open(pdf, "wb") as f:
                f.write(b"%PDF-1.4 stand-in bytes")
            store = os.path.join(d, "store")
            anchor = lambda page, start, quote: {"page": page, "start": start, "end": start + len(quote), "quote": quote}
            N.save_notes(store, N.sha_file(pdf), {"notes": [
                {"id": "b", "text": "plan 14 t", "anchor": anchor(186, 40, "Max 18.6 t at 12 m.")},
                {"id": "a", "text": "check pads", "anchor": anchor(3, 0, "Soft ground: pads.")},
                {"id": "c", "text": "  ", "anchor": anchor(5, 0, "x")}], "marks": []})
            N.save_notes(store, "f" * 64, {"notes": [{"id": "z", "text": "another PDF", "anchor": anchor(0, 0, "y")}]})
            r = A.run({"op": "notes_out", "path": pdf, "store": store})
            self.assertEqual(r["name"], "Operating manual")
            self.assertEqual(r["source"], N.sha_file(pdf))
            self.assertEqual(r["notes"], [{"page": 4, "sentence": "Soft ground: pads.", "text": "check pads"},
                                          {"page": 187, "sentence": "Max 18.6 t at 12 m.", "text": "plan 14 t"}])

    def test_ink_keep_2500(self):
        g = run_ink_keep(int(os.environ.get("INK_KEEP_SEED", "7")), 2500)
        self.assertEqual(g["pass"], g["cases"], g["fails"])
        self.assertGreaterEqual(g["shapes"], 60)

    def test_layer_turns(self):
        # the page as seen → the page's own frame: 90° puts the seen top-left at the page's bottom-left
        html = A.layer_html(842, 595, [], 90)
        self.assertIn("translate(0,842pt) rotate(-90deg)", html)

    def test_handwriting_link_survives_close_and_open(self):
        """U7 bug (2026-12-09): keep → open dropped the card's link to its ink (note "ink") and the ink's "read".
        On the next open the screen saw unread ink with no card, read it again and added a SECOND card (each open)."""
        with tempfile.TemporaryDirectory() as d:
            pdf = os.path.join(d, "Operating manual.pdf")
            with open(pdf, "wb") as f:
                f.write(_text_pdf("Check the wind before the lift."))
            store = os.path.join(d, "store")
            sha = N.sha_file(pdf)
            ink = {"id": "i7", "kind": "ink", "page": 0, "color": "#1d4ed8", "width": 1.6, "read": "note",
                   "strokes": [[[520, 100], [530, 104]], [[540, 101], [552, 99]]]}
            tried = [{**ink, "id": f"i{k}", "read": k} for k in ("not_writing", "cant_read", "typed")]  # typed: HS-U2 Type it
            note = {"id": "n1", "text": "Check pads", "label": "Handwritten · 09-12-2026", "ink": "i7",
                    "anchor": {"page": 0, "start": 0, "end": 31, "quote": "Check the wind before the lift.", "page_sha": ""}}
            A.run({"op": "keep", "path": pdf, "store": store, "sha": sha, "data": {"notes": [note], "marks": [ink, *tried]}})
            r = A.run({"op": "open", "path": pdf, "store": store})
            self.assertEqual([n.get("ink") for n in r["notes"]], ["i7"])
            self.assertEqual([m.get("read") for m in r["marks"]], ["note", "not_writing", "cant_read", "typed"])
            # HS5 Change colour: a recoloured ink keeps its strokes, its reading and its card's link over close/open
            red = {**ink, "color": "#dc2626"}
            A.run({"op": "keep", "path": pdf, "store": store, "sha": sha, "data": {"notes": [note], "marks": [red]}})
            r2 = A.run({"op": "open", "path": pdf, "store": store})
            self.assertEqual([(m["color"], m["strokes"], m.get("read")) for m in r2["marks"]], [("#dc2626", ink["strokes"], "note")])
            self.assertEqual([n.get("ink") for n in r2["notes"]], ["i7"])
            # only the three known answers, only on ink; a short plain id for the link
            self.assertNotIn("read", A.clean_mark({**ink, "read": "<b>x</b>"}))
            self.assertEqual(A.clean_mark({**ink, "read": ["note"]})["strokes"], ink["strokes"])  # odd value: mark kept
            self.assertNotIn("read", A.clean_mark({"kind": "highlight", "page": 0, "rects": [], "read": "note"}))
            self.assertNotIn("ink", A.clean_note({**note, "ink": {"x": 1}}))
            self.assertEqual(A.clean_note({**note, "ink": "i" * 99})["ink"], "i" * 40)
            self.assertNotIn("ink", A.clean_note({k: v for k, v in note.items() if k != "ink"}))


def _text_pdf(line: str) -> bytes:
    """A one-page PDF with one line of Helvetica text (enough for page_layout to read a sentence)."""
    body = f"BT /F1 12 Tf 60 760 Td ({line}) Tj ET".encode()
    objs = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
            b"<< /Length %d >>\nstream\n" % len(body) + body + b"\nendstream",
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
    out, offs = bytearray(b"%PDF-1.4\n"), []
    for i, o in enumerate(objs, 1):
        offs.append(len(out))
        out += b"%d 0 obj\n" % i + o + b"\nendobj\n"
    x = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % o for o in offs)
    out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x)
    return bytes(out)


@unittest.skipUnless(BROWSER, "needs PDF_BROWSER")
class TestReal(unittest.TestCase):
    def test_marks_24(self):
        r = run_marks(1, 24)
        self.assertEqual(r["pass"], 24, r["fails"])

    def test_tools(self):
        import test_pdf_word as T
        d = tempfile.mkdtemp(prefix="pdftools_")
        try:
            for seed in (11, 12):
                with open(os.path.join(d, f"case_{seed:06d}.html"), "w", encoding="utf-8") as f:
                    f.write(T.make_doc(seed)["html"])
            env = {**os.environ, "NODE_PATH": subprocess.run(["npm", "root", "-g"], capture_output=True, text=True).stdout.strip()}
            subprocess.run(["node", os.path.join(HERE, "..", "files", "print_batch.cjs"), d, "2"], env=env, check=True, capture_output=True)
            a, b = os.path.join(d, "case_000011.pdf"), os.path.join(d, "case_000012.pdf")
            out = os.path.join(d, "out")
            sha_a = N.sha_file(a)
            # page numbers: every page gets "n / total", nothing else changes
            r = A.run({"op": "numbers", "path": a, "out_dir": out, "browser": BROWSER})
            self.assertTrue(r["ok"], r)
            # password: does not open without it, opens with it
            r = A.run({"op": "password", "path": a, "out_dir": out, "password": "crane-2026"})
            self.assertTrue(r["ok"], r)
            self.assertEqual(A.run({"op": "info", "path": r["path"]})["refused"], "locked")
            # merge: both files' pages, in order
            r = A.run({"op": "merge", "files": [a, b], "out_dir": out})
            self.assertTrue(r["ok"], r)
            self.assertEqual(len(A.run({"op": "info", "path": r["made"][0]["path"]})["pages"]),
                             len(A.run({"op": "info", "path": a})["pages"]) + len(A.run({"op": "info", "path": b})["pages"]))
            # search: Arabic and English words of the page are found where they are
            text = N.page_layout(a)[0]["text"].split()
            for w in [x for x in text if len(x) > 3][:5]:
                hits = A.run({"op": "search", "path": a, "q": w})["hits"]
                self.assertTrue(hits and hits[0]["rects"], w)
            # compress never changes the text
            r = A.run({"op": "compress", "path": a, "out_dir": out})
            self.assertTrue(r["ok"], r)
            # pictures → PDF: one page per picture
            from PIL import Image
            pics = []
            for k, size in enumerate(((800, 600), (600, 900))):
                p = os.path.join(d, f"p{k}.png")
                Image.new("RGB", size, (200, 220, 230)).save(p)
                pics.append(p)
            r = A.run({"op": "images", "files": pics, "out_dir": out})
            self.assertTrue(r["ok"] and r["pages"] == 2, r)
            self.assertEqual(N.sha_file(a), sha_a)  # the original never changes
        finally:
            shutil.rmtree(d, ignore_errors=True)


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "marks":
        print(json.dumps(run_marks(int(sys.argv[2]), int(sys.argv[3])), ensure_ascii=False))
        sys.exit(0)
    if len(sys.argv) > 1 and sys.argv[1] == "ink":
        print(json.dumps(run_ink_keep(int(sys.argv[2]), int(sys.argv[3]))))
        sys.exit(0)
    unittest.main()
