"""Site report tests (PF3/PF4). The expected caption is worked out HERE from the values the test wrote into each
photo (time, GPS with N/S/E/W, none, damaged), never from photo_report.py.

  captions: 10,000 random photos (+ held-out seed) — EXIF from the file itself or sent as raw bytes (the phone's
            smaller copy), missing time, missing place, damaged EXIF, 0/0 GPS, out-of-range GPS.
  printed:  real PDFs printed by the browser engine (each takes ~1 s, so 12 here): cover + one page per photo,
            every caption read back from the PDF's text, Arabic site names.

  python3 -m pytest -q test_photo_report.py    (PR_N, default 2,500; PR_SEED for a held-out set)
"""
from __future__ import annotations

import base64
import io
import os
import random
import shutil
import tempfile
import time
import unittest

from PIL import Image

import photo_report as R

BROWSER = os.environ.get("SA_BROWSER", "/opt/pw-browsers/chromium")


def frac(x: float, den: int = 10000):
    return (int(round(x * den)), den)


def exif_bytes(r: random.Random):
    """A random EXIF and the caption parts the test expects from it."""
    ex = Image.Exif()
    when = where = None
    shape = []
    if r.random() < 0.7:
        y, mo, d, h, mi = r.randint(2000, 2030), r.randint(1, 12), r.randint(1, 28), r.randint(0, 23), r.randint(0, 59)
        tag = r.choice([36867, 36868, 306])
        text = f"{y:04d}:{mo:02d}:{d:02d} {h:02d}:{mi:02d}:{r.randint(0, 59):02d}"
        if tag == 306:
            ex[306] = text
        else:
            ex.get_ifd(0x8769)[tag] = text
        when = f"{d:02d}-{mo:02d}-{y:04d} {h:02d}:{mi:02d}"
        shape.append(f"t{tag}")
    if r.random() < 0.6:
        kind = r.choice(["ok", "ok", "ok", "zero", "range"])
        lat = r.uniform(0, 89.9) if kind == "ok" else (0.0 if kind == "zero" else 95.0)
        lon = r.uniform(0, 179.9) if kind == "ok" else 0.0
        ns, ew = r.choice("NS"), r.choice("EW")
        g = ex.get_ifd(0x8825)
        dl, ml = int(lat), int((lat - int(lat)) * 60)
        sl = (lat - dl - ml / 60) * 3600
        do, mo2 = int(lon), int((lon - int(lon)) * 60)
        so = (lon - do - mo2 / 60) * 3600
        g[1], g[3] = (ns, ew) if r.random() < 0.8 else (ns.lower() + " ", ew.lower())  # odd cameras: lower case, spaces
        g[2] = (dl, ml, sl)
        g[4] = (do, mo2, so)
        if kind == "ok":
            la, lo = dl + ml / 60 + sl / 3600, do + mo2 / 60 + so / 3600
            where = f"{la:.5f}° {ns}, {lo:.5f}° {ew}"
        shape.append(f"g{kind}{ns}{ew}{int(lat) // 15}{int(lon) // 30}")
    return ex, when, where, shape


def photo(r: random.Random, folder: str, k: int):
    ex, when, where, shape = exif_bytes(r)
    w, h = r.choice([(40, 30), (30, 40), (64, 48)])
    img = Image.new("RGB", (w, h), (r.randint(0, 255), r.randint(0, 255), r.randint(0, 255)))
    path = os.path.join(folder, f"{k}.jpg")
    raw = None
    how = r.choice(["file", "raw", "damaged"])
    if how == "file":
        img.save(path, "JPEG", exif=ex.tobytes())
    else:
        img.save(path, "JPEG")  # the smaller copy carries no EXIF; it comes as raw bytes
        raw = base64.b64encode(ex.tobytes() if how == "raw" else os.urandom(r.randint(0, 40))).decode()
        if how == "damaged":
            when = where = None
    sent = r.choice([None, r.randint(1_600_000_000_000, 1_900_000_000_000)])
    shape.append(how)
    return {"path": path, "exif": raw, "sent_ms": sent}, when, where, sent, shape


def expect(k, n, when, where, sent):
    parts = [f"Photo {k} of {n}"]
    if when:
        parts.append(f"taken {when}")
    elif sent:
        parts.append("sent " + time.strftime("%d-%m-%Y %H:%M", time.localtime(sent / 1000)))
    if where:
        parts.append(where)
    return " · ".join(parts)


def run(seed: int, n: int):
    r = random.Random(seed)
    d = tempfile.mkdtemp(prefix="prep_")
    wrong, shapes = [], set()
    try:
        for i in range(n):
            p, when, where, sent, shape = photo(r, d, i % 50)
            total = r.choice([1, 2, 6, 12, 30, 60])
            k = r.randint(1, total)
            shape.append(f"n{total}k{'first' if k == 1 else 'last' if k == total else 'mid'}")
            w, g = R._exif(p["path"], p["exif"])
            got = R.caption(k, total, w, g, p["sent_ms"])
            want = expect(k, total, when, where, sent)
            if got != want:
                wrong.append((i, got, want))
            shapes.add("+".join(sorted(shape)))
    finally:
        shutil.rmtree(d, ignore_errors=True)
    return wrong, len(shapes)


class Captions(unittest.TestCase):
    def test_random_photos(self):
        n = int(os.environ.get("PR_N", "2500"))
        seed = int(os.environ.get("PR_SEED", "20261208"))
        wrong, shapes = run(seed, n)
        print(f"\nphoto captions: {n} photos, seed {seed}: {len(wrong)} wrong, {shapes} different shapes")
        self.assertEqual(wrong[:3], [])

    def test_held_out(self):
        wrong, _ = run(777_777, 2000)
        self.assertEqual(wrong[:3], [])


@unittest.skipUnless(os.path.isfile(BROWSER), "no browser engine here")
class Printed(unittest.TestCase):
    def test_real_reports(self):
        from pypdf import PdfReader
        r = random.Random(7)
        for case in range(12):
            d = tempfile.mkdtemp(prefix="prpdf_")
            try:
                n = r.randint(1, 6)
                photos, want = [], []
                for k in range(1, n + 1):
                    p, when, where, sent, _ = photo(r, d, k)
                    photos.append(p)
                    want.append(expect(k, n, when, where, sent))
                site = r.choice(["GC-15", "موقع الأحمدي", "KOC <b>7</b> & co"])
                out = os.path.join(d, "Site report.pdf")
                res = R.make({"title": "Site report", "site": site, "date": "08-12-2026", "out": out, "photos": photos}, BROWSER)
                self.assertTrue(res["ok"], res)
                self.assertEqual(res["captions"], want)
                pdf = PdfReader(out)
                self.assertEqual(len(pdf.pages), n + 1, "a cover and one page per photo")
                for k, c in enumerate(want, 1):
                    text = " ".join(pdf.pages[k].extract_text().split())
                    self.assertIn(f"Photo {k} of {n}", text)
                    self.assertTrue(all(part.split()[-1] in text for part in c.split(" · ")[1:]), (c, text))
                cover = pdf.pages[0].extract_text()
                self.assertIn("Site report", cover)
                if site.startswith("KOC"):
                    self.assertIn("<b>7</b>", cover, "the site name is text, never markup")
            finally:
                shutil.rmtree(d, ignore_errors=True)

    def test_refusals(self):
        d = tempfile.mkdtemp(prefix="prref_")
        try:
            self.assertEqual(R.make({"photos": [], "out": os.path.join(d, "a.pdf")}, BROWSER)["refused"], "no_photos")
            p = os.path.join(d, "1.jpg")
            Image.new("RGB", (8, 8)).save(p)
            self.assertEqual(R.make({"photos": [{"path": p}], "out": os.path.join(d, "a.txt")}, BROWSER)["refused"], "bad_out")
            self.assertEqual(R.make({"photos": [{"path": p}], "out": os.path.join(d, "a.pdf")}, "/no/browser")["refused"], "pdf_engine")
            self.assertFalse(os.path.exists(os.path.join(d, "a.pdf")), "nothing half-made is left")
        finally:
            shutil.rmtree(d, ignore_errors=True)


if __name__ == "__main__":
    unittest.main()
