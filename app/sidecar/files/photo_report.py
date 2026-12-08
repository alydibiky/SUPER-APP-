"""Site report from the phone's photos (Ali's S5 + PF3/PF4, OK 2026-12-08).

One PDF: a cover with the site name, the date and how many photos, then one page per photo with what the photo
itself says under it: when it was taken and where (its EXIF time and GPS), or, when the photo has none, the time
the phone sent it ("sent", never passed off as "taken"). Printed by the browser engine like every PDF the app
makes (pdf_html.py: Arabic shaped, the app's own fonts); every text is escaped; the page loads nothing but the
photos and fonts on this laptop. The same PDF goes into a library for "Library" (its pages are read by the
scanned-pages reader).

    stdin:  {"title", "site", "date", "out", "photos": [{"path", "exif"?: base64, "sent_ms"?}]}
    argv:   --browser=<Edge or Chromium>
    stdout: {"ok": true, "path", "pages", "captions": [...]} | {"ok": false, "refused": code}
"""
from __future__ import annotations

import base64
import html
import json
import os
import pathlib
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pdf_html import ARABIC, PrintError, _font_css, print_pdf  # noqa: E402

MAX_PHOTOS = 60


def _exif(path: str, raw_b64: str | None):
    """(taken 'DD-MM-YYYY HH:MM' or None, (lat, lon) or None). The phone's smaller copy has no EXIF of its own:
    the original's EXIF comes with it (raw_b64). Anything unreadable gives (None, None)."""
    from PIL import Image
    try:
        ex = Image.Exif()
        if raw_b64:
            ex.load(base64.b64decode(raw_b64))
        else:
            with Image.open(path) as im:
                ex = im.getexif()
        when = None
        sub = ex.get_ifd(0x8769)
        t = sub.get(36867) or sub.get(36868) or ex.get(306)
        if isinstance(t, bytes):
            t = t.decode("ascii", "ignore")
        if isinstance(t, str) and len(t) >= 16 and t[4] == ":" and t[7] == ":":
            when = f"{t[8:10]}-{t[5:7]}-{t[0:4]} {t[11:16]}"
        gps = ex.get_ifd(0x8825)
        where = None
        if 2 in gps and 4 in gps:
            def deg(v):
                d, m, s = (float(x) for x in v)
                return d + m / 60 + s / 3600
            lat, lon = deg(gps[2]), deg(gps[4])
            if str(gps.get(1, "N")).upper().startswith("S"):
                lat = -lat
            if str(gps.get(3, "E")).upper().startswith("W"):
                lon = -lon
            if -90 <= lat <= 90 and -180 <= lon <= 180 and (lat, lon) != (0.0, 0.0):
                where = (lat, lon)
        return when, where
    except Exception:  # a damaged EXIF never stops the report
        return None, None


def place_text(where) -> str:
    lat, lon = where
    return f"{abs(lat):.5f}° {'N' if lat >= 0 else 'S'}, {abs(lon):.5f}° {'E' if lon >= 0 else 'W'}"


def caption(k: int, n: int, when, where, sent_ms) -> str:
    parts = [f"Photo {k} of {n}"]
    if when:
        parts.append(f"taken {when}")
    elif sent_ms:
        parts.append("sent " + time.strftime("%d-%m-%Y %H:%M", time.localtime(sent_ms / 1000)))
    if where:
        parts.append(place_text(where))
    return " · ".join(parts)


def page_html(title: str, site: str, date: str, photos: list, captions: list) -> str:
    e = html.escape
    rtl_site = bool(ARABIC.search(site))
    pages = [f'<section class="cover"><h1>{e(title)}</h1><p class="site" dir="{"rtl" if rtl_site else "ltr"}">{e(site)}</p>'
             f'<p>{e(date)} · {len(photos)} photo{"s" if len(photos) != 1 else ""} from the phone</p></section>']
    for p, c in zip(photos, captions):
        pages.append(f'<section class="ph"><img src="{e(pathlib.Path(p["path"]).resolve().as_uri())}" alt=""><p>{e(c)}</p></section>')
    css = (_font_css() + "@page{size:A4;margin:14mm}body{margin:0;font-family:Plex,PlexArabic,sans-serif;color:#10262b}"
           "section{page-break-after:always;height:265mm;display:flex;flex-direction:column}section:last-child{page-break-after:auto}"
           ".cover{justify-content:center;gap:4mm}.cover h1{font-size:34pt;margin:0;font-weight:600}.cover .site{font-size:22pt;margin:0;color:#946b00}"
           ".cover p{font-size:13pt;margin:0}.ph img{flex:1;min-height:0;object-fit:contain;width:100%}"
           ".ph p{font-size:12pt;margin:4mm 0 0;text-align:center}")
    csp = "default-src 'none'; img-src file:; font-src file:; style-src 'unsafe-inline'"
    return (f'<!DOCTYPE html><html><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="{csp}">'
            f"<title>{e(title)}</title><style>{css}</style></head><body>{''.join(pages)}</body></html>")


def make(spec: dict, browser: str) -> dict:
    photos = [p for p in spec.get("photos", []) if isinstance(p, dict) and os.path.isfile(str(p.get("path", "")))]
    if not photos:
        return {"ok": False, "refused": "no_photos"}
    if len(photos) > MAX_PHOTOS:
        return {"ok": False, "refused": "too_many"}
    out = str(spec.get("out", ""))
    if not out.lower().endswith(".pdf") or not os.path.isdir(os.path.dirname(out) or "."):
        return {"ok": False, "refused": "bad_out"}
    n = len(photos)
    captions = []
    for k, p in enumerate(photos, 1):
        when, where = _exif(p["path"], p.get("exif"))
        captions.append(caption(k, n, when, where, p.get("sent_ms")))
    doc = page_html(str(spec.get("title") or "Site report"), str(spec.get("site") or ""), str(spec.get("date") or ""), photos, captions)
    tmp_html = out[:-4] + "._page.html"
    tmp_pdf = out[:-4] + "._new.pdf"
    with open(tmp_html, "w", encoding="utf-8") as f:
        f.write(doc)
    try:
        print_pdf(browser, tmp_html, tmp_pdf)
    except PrintError as ex:
        return {"ok": False, "refused": str(ex)}
    finally:
        try:
            os.remove(tmp_html)
        except OSError:
            pass
    from pypdf import PdfReader
    pages = len(PdfReader(tmp_pdf).pages)
    if pages != n + 1:  # read back: a cover and one page per photo, or it is not handed over
        os.remove(tmp_pdf)
        return {"ok": False, "refused": "pages", "detail": f"{pages} pages for {n} photos"}
    os.replace(tmp_pdf, out)  # the app's own report file: a newer one (originals arrived) replaces it
    return {"ok": True, "path": out, "pages": pages, "captions": captions}


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    browser = next((a.split("=", 1)[1] for a in sys.argv[1:] if a.startswith("--browser=")), "")
    try:
        spec = json.loads(sys.stdin.read() or "{}")
        print(json.dumps(make(spec, browser), ensure_ascii=False))
    except Exception as ex:  # never a crash without an answer
        print(json.dumps({"ok": False, "refused": "failed", "detail": str(ex)[:200]}))
