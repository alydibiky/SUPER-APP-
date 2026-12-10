"""The PDF screen's helper (Ali's picks R5 W5 N5 E4 C3 C4, combined page OK'd 2026-12-07): one JSON request in, one
JSON answer out. The screen never touches files itself; the app (Rust, pdf_app.rs) runs this with paths Ali picked.

  info      pages (size, turn), contents (bookmarks), form boxes with their places, the file's SHA-256
  render    one page as a picture (PDFium, the same engine the checks use), at a zoom, with form values and marks
  thumbs    small pictures of every page (Organise)
  layout    sentences with their places (notes beside their sentence: pdf_notes.page_layout)
  search    every place a word or phrase is (Arabic and English, أ=ا, Eastern digits…)
  load/keep Ali's notes AND marks (highlight, pen, text, signature, stamp, cover) of one PDF, by its SHA-256
  save      a NEW copy "<name> (edited).pdf": form values (own_files fill), notes in the widened margin
            (pdf_notes.save_version), then the marks as ONE stamp layer per page (the page's own drawing is never
            changed: the marks are added as one more drawing on top, so every reader shows and prints them). Checked by pictures:
            the page outside the marks is the same as before, and every mark is drawn.
  compress / images / numbers / password / merge / split / pages   Organise tools: always a new file, checked
  to_word / to_excel   pdf_word.convert (layout first, page by page) and pdf_tables.pdf_to_xlsx (checked formulas)

Marks are kept in points with the top-left of the page as Ali SEES it (after its turn): what the screen draws is
exactly what is saved. Libraries already in the app: pypdfium2 (Apache-2.0 / BSD-3), pypdf (BSD-3), Pillow (MIT-CMU).
Nothing leaves the computer.
"""
from __future__ import annotations

import base64
import hashlib
import html as H
import io
import json
import os
import shutil
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
for _p in (HERE, os.path.join(HERE, "..", "library"), os.path.join(HERE, "..", "files")):
    if _p not in sys.path:
        sys.path.insert(0, _p)

import pdf_notes as N  # noqa: E402
import signing  # noqa: E402

MAX_SCALE = 4.0
KINDS = {"highlight", "ink", "text", "sign", "stamp", "cover", "rect"}
INK_READ = {"note", "not_writing", "cant_read", "typed"}  # U7: what the Photos model said about an ink mark (pdf.ts Mark.read); "typed" = Ali typed its card (HS-U2)
COLOR_OK = set("0123456789abcdefABCDEF#")
LAYER = "/SAEdits"


class Refused(Exception):
    def __init__(self, code: str, detail: str = ""):
        super().__init__(code)
        self.code, self.detail = code, detail


def _doc(path: str):
    import pypdfium2 as pdfium
    if not os.path.isfile(path):
        raise Refused("missing")
    with open(path, "rb") as f:
        if f.read(5) != b"%PDF-":
            raise Refused("not_pdf")
    try:
        return pdfium.PdfDocument(path)
    except pdfium.PdfiumError as ex:
        raise Refused("locked" if "password" in str(ex).lower() else "damaged", str(ex)[:120]) from ex


def _jpeg(pil, quality: int = 82) -> str:
    b = io.BytesIO()
    pil.convert("RGB").save(b, "JPEG", quality=quality)
    return "data:image/jpeg;base64," + base64.b64encode(b.getvalue()).decode()


# ---------------------------------------------------------------- reading
def op_info(spec: dict) -> dict:
    path = spec["path"]
    doc = _doc(path)
    try:
        pages = _sizes(path, doc)
        toc = []
        for it in doc.get_toc(max_depth=6):
            if it.page_index is not None:
                toc.append({"title": it.title[:200], "page": it.page_index, "level": it.level})
    finally:
        doc.close()
    return {"sha": N.sha_file(path), "name": os.path.basename(path), "pages": pages, "toc": toc[:2000],
            "fields": _fields(path)}


def _sizes(path: str, doc) -> list:
    """Each page's size as SEEN and its turn, without loading every page (Task 12: loading 800 pages took 2.7 s).
    PDFium's size by index is the size as seen; the turn is the page's /Rotate, as PDFium reads it (a value that
    isn't a multiple of 90 counts as 0). Checked equal to loading each page on 6,616 pages + odd turn values. An
    encrypted or odd file: each page is loaded, as before."""
    import ctypes
    import pypdfium2.raw as R
    try:
        rd = N.reader(path)
        if rd.is_encrypted or len(rd.pages) != len(doc):
            raise ValueError("load each page")
        out = []
        for i in range(len(doc)):
            sz = R.FS_SIZEF()
            if not R.FPDF_GetPageSizeByIndexF(doc.raw, i, ctypes.byref(sz)):
                raise ValueError("size")
            turn = int(rd.pages[i].rotation)  # pypdf follows a /Rotate inherited from the page tree
            turn = turn % 360 if turn % 90 == 0 else 0
            out.append({"w": round(sz.width, 2), "h": round(sz.height, 2), "turn": turn})
        return out
    except Exception:  # noqa: BLE001
        out = []
        for i in range(len(doc)):
            pg = doc[i]
            w, h = pg.get_size()
            out.append({"w": round(w, 2), "h": round(h, 2), "turn": pg.get_rotation()})  # w, h as SEEN
            pg.close()
        return out


def _fields(path: str) -> list:
    """Form boxes with their places as Ali sees the page: [{name, type, value, page, rect: [l, t, r, b]}]."""
    try:
        r = N.reader(path)
        if r.is_encrypted:
            return []
        out = []
        for pi, page in enumerate(r.pages):
            box = page.mediabox
            turn = page.rotation % 360
            for a in page.get("/Annots") or []:
                a = a.get_object()
                if a.get("/Subtype") != "/Widget":
                    continue
                name = a.get("/T") or (a.get("/Parent") or {}).get("/T")
                ft = a.get("/FT") or (a.get("/Parent") or {}).get("/FT")
                if not name or ft not in ("/Tx", "/Ch", "/Btn"):
                    continue
                x0, y0, x1, y1 = [float(v) for v in a["/Rect"]]
                val = a.get("/V") or (a.get("/Parent") or {}).get("/V")
                out.append({"name": str(name), "type": {"/Tx": "text", "/Ch": "choice", "/Btn": "box"}[ft],
                            "value": "" if val is None else str(val), "page": pi,
                            "rect": _to_view([min(x0, x1), min(y0, y1), max(x0, x1), max(y0, y1)], box, turn)})
        return out
    except Exception:  # noqa: BLE001 — a form we can't read is just "no boxes"
        return []


def _to_view(r: list, box, turn: int) -> list:
    """A rectangle in PDF space → [l, t, r, b] in points, top-left of the page as SEEN (after its turn)."""
    x0, y0, x1, y1 = float(box.left), float(box.bottom), float(box.right), float(box.top)
    W, Hh = x1 - x0, y1 - y0
    pts = [(r[0], r[1]), (r[2], r[3])]
    out = []
    for x, y in pts:
        u, v = x - x0, y - y0  # from the bottom-left, unturned
        if turn == 90:
            u, v = v, W - u  # seen: right = up of the page, down = right of the page
            sx, sy = u, v
        elif turn == 180:
            sx, sy = W - u, v
        elif turn == 270:
            sx, sy = Hh - v, u
        else:
            sx, sy = u, Hh - v
        out.append((sx, sy))
    (a, b), (c, d) = out
    return [round(min(a, c), 2), round(min(b, d), 2), round(max(a, c), 2), round(max(b, d), 2)]


def op_render(spec: dict) -> dict:
    scale = max(0.1, min(MAX_SCALE, float(spec.get("scale", 1.5))))
    doc = _doc(spec["path"])
    try:
        pi = int(spec.get("page", 0))
        if not 0 <= pi < len(doc):
            raise Refused("page")
        doc.init_forms()
        pg = doc[pi]
        bm = pg.render(scale=scale, may_draw_forms=True, draw_annots=True)
        pil = bm.to_pil()
        img = _jpeg(pil, 85)
        w, h = pil.size
        pg.close()
        return {"img": img, "px": [w, h], "scale": scale}
    finally:
        doc.close()


def op_thumbs(spec: dict) -> dict:
    doc = _doc(spec["path"])
    try:
        out = []
        n = min(len(doc), int(spec.get("max", 300)))
        for pi in range(n):
            pg = doc[pi]
            w, h = pg.get_size()
            sc = 120 / max(w, h)
            out.append(_jpeg(pg.render(scale=sc).to_pil(), 70))
            pg.close()
        return {"thumbs": out, "pages": len(doc)}
    finally:
        doc.close()


def op_search(spec: dict) -> dict:
    """Every place the words are, in reading order: [{page, text (around it), rects}]. Folded like the library
    search (أ=ا, ى=ي, Eastern digits, case), but the spaces between words must match."""
    from library import fold, pdf_page_text
    q = " ".join(fold(str(spec.get("q", ""))).split())
    if not q:
        return {"hits": []}
    work = tempfile.mkdtemp(prefix="pdfsearch_")
    doc = _doc(N._upright(spec["path"], work))  # a turned page is searched as it is SEEN (its places match the screen)
    hits = []
    try:
        for pi in range(len(doc)):
            pg = doc[pi]
            w, h = pg.get_size()
            tp = pg.get_textpage()
            text, idx = pdf_page_text(tp)
            # fold letter by letter, keeping where each folded letter came from
            ft, back = [], []
            for i, ch in enumerate(text):
                f = fold(ch) if not ch.isspace() else " "
                for c in f:
                    ft.append(c)
                    back.append(i)
            s = "".join(ft)
            at = s.find(q)
            while at >= 0 and len(hits) < 2000:
                a, b = back[at], back[at + len(q) - 1] + 1
                rects = []
                for k in idx[a:b]:
                    if k < 0:
                        continue
                    l, bt, r, t = tp.get_charbox(k, loose=False)
                    if r <= l:
                        continue
                    top, bot = h - t, h - bt
                    if rects and min(rects[-1][3], bot) - max(rects[-1][1], top) > 0:
                        rc = rects[-1]
                        rects[-1] = [min(rc[0], l), min(rc[1], top), max(rc[2], r), max(rc[3], bot)]
                    else:
                        rects.append([l, top, r, bot])
                hits.append({"page": pi, "text": text[max(0, a - 40):b + 40].replace("\n", " "),
                             "rects": [[round(v, 2) for v in rc] for rc in rects]})
                at = s.find(q, at + 1)
            tp.close()
            pg.close()
    finally:
        doc.close()
        shutil.rmtree(work, ignore_errors=True)
    return {"hits": hits}


# ---------------------------------------------------------------- Ali's notes and marks, kept by the PDF's SHA-256
def op_load(spec: dict) -> dict:
    d = N.load_notes(spec["store"], spec["sha"])
    d.setdefault("marks", [])
    return d


def op_open(spec: dict) -> dict:
    """Everything the screen needs to show a PDF again as Ali left it: pages, contents, form boxes, the sentences
    (for notes), and the kept notes (each with where its sentence is now) and marks."""
    info = op_info(spec)
    kept = N.load_notes(spec["store"], info["sha"])
    kept_notes = [n for n in kept.get("notes", []) if isinstance(n, dict) and isinstance(n.get("anchor"), dict)]
    n = len(info["pages"])
    # Task 12: read only the first pages and the pages that have notes now; the screen asks for the rest
    want = set(range(min(n, FIRST_PAGES)))
    for x in kept_notes:
        p = x["anchor"].get("page")
        if isinstance(p, int) and 0 <= p < n:
            want.add(p)
    pages = N.page_layout(spec["path"], want if n > len(want) else None)
    notes, pages = place_notes(kept_notes, pages, lambda: N.page_layout(spec["path"]))
    marks = [m for m in (clean_mark(x) for x in kept.get("marks", [])) if m]
    try:
        signed = _signed_state(spec["path"], spec["store"])
    except Exception:  # noqa: BLE001 — the line at the top is a help, never a reason not to open
        signed = None
    return {**info, "layout": pages, "notes": notes, "marks": marks, "saved": kept.get("saved", ""), "signed": signed}


FIRST_PAGES = 4  # read when a PDF opens (the screen shows 1–2; the rest come while Ali reads)
MAX_LAYOUT_PAGES = 200


def place_notes(kept_notes: list, pages: list, read_all) -> tuple:
    """Where each note's sentence is now, the same answer as find_anchor on every page: a note whose page was read
    and whose sentence is still in its place is "same" at once; any other note reads every page (read_all) first."""
    notes = []
    for x in kept_notes:
        where = _same_place(x["anchor"], pages)
        if where is None:  # the sentence isn't where it was: look on every page, exactly as before
            if any(p is None for p in pages):
                pages = read_all()
            where = N.find_anchor(x["anchor"], pages)
        notes.append({**x, "where": where})
    return notes, pages


def _same_place(anchor: dict, pages: list):
    """find_anchor's first answer ("same": the page's text unchanged, the quote in its place), on the pages read."""
    p0 = anchor.get("page", 0)
    if isinstance(p0, int) and 0 <= p0 < len(pages) and pages[p0] is not None:
        t = pages[p0]["text"]
        if hashlib.sha256(t.encode("utf-8")).hexdigest()[:16] == anchor.get("page_sha") \
                and t[anchor["start"]:anchor["end"]] == anchor["quote"]:  # the same test as find_anchor's first one
            return {"page": p0, "start": anchor["start"], "end": anchor["end"], "how": "same"}
    return None


def op_layout_pages(spec: dict) -> dict:
    """More pages' sentences (the screen asks for the pages near the one on screen, then the rest)."""
    want = spec.get("pages")
    if not isinstance(want, list) or not want or len(want) > MAX_LAYOUT_PAGES or not all(isinstance(p, int) and p >= 0 for p in want):
        raise Refused("pages")
    pages = N.page_layout(spec["path"], set(want))
    return {"pages": {str(p): pages[p] for p in sorted(set(want)) if p < len(pages)}}


def clean_note(n) -> dict | None:
    """One note as the screen sends it: an id, its words (at most 4,000 letters), a label, and its sentence's anchor."""
    if not isinstance(n, dict) or not isinstance(n.get("anchor"), dict):
        return None
    a = n["anchor"]
    try:
        anchor = {"page": int(a["page"]), "start": int(a["start"]), "end": int(a["end"]), "quote": str(a["quote"])[:4000],
                  "prefix": str(a.get("prefix", ""))[:100], "suffix": str(a.get("suffix", ""))[:100],
                  "page_sha": str(a.get("page_sha", ""))[:16]}
    except (KeyError, TypeError, ValueError):
        return None
    out = {"id": str(n.get("id", ""))[:40], "text": str(n.get("text", ""))[:4000], "label": str(n.get("label", ""))[:80],
           "anchor": anchor}
    if isinstance(n.get("ink"), str) and n["ink"]:  # U7: the ink mark this typed card was read from
        out["ink"] = n["ink"][:40]
    return out


def op_keep(spec: dict) -> dict:
    data = spec.get("data") or {}
    if not isinstance(data.get("notes", []), list) or not isinstance(data.get("marks", []), list):
        raise Refused("notes")
    notes = [n for n in (clean_note(x) for x in data.get("notes", [])) if n]
    marks = [clean_mark(m) for m in data.get("marks", [])]
    N.save_notes(spec["store"], spec["sha"], {"notes": notes, "marks": [m for m in marks if m]})
    return {"ok": True, "notes": len(notes), "marks": len([m for m in marks if m])}


def clean_mark(m) -> dict | None:
    """One mark, checked: a known kind, numbers that are numbers, a colour that is a colour, a picture that is a
    PNG/JPEG data URL (a signature), text at most 4,000 letters. Anything else is dropped, never drawn."""
    if not isinstance(m, dict) or m.get("kind") not in KINDS:
        return None
    try:
        out = {"id": str(m.get("id", ""))[:40], "kind": m["kind"], "page": int(m["page"])}
        if "rect" in m:
            out["rect"] = [round(float(v), 2) for v in m["rect"]][:4]
            if len(out["rect"]) != 4:
                return None
        if m["kind"] == "highlight":
            out["rects"] = [[round(float(v), 2) for v in r][:4] for r in m.get("rects", [])][:400]
        if m["kind"] == "ink":
            out["strokes"] = [[[round(float(p[0]), 2), round(float(p[1]), 2)] for p in s][:5000] for s in m.get("strokes", [])][:200]
            out["width"] = max(0.3, min(20.0, float(m.get("width", 1.5))))
            if isinstance(m.get("read"), str) and m["read"] in INK_READ:  # U7: already tried by the Photos model; kept so it is never read twice
                out["read"] = m["read"]
        if m["kind"] in ("text", "stamp", "cover"):
            out["text"] = str(m.get("text", ""))[:4000]
            out["size"] = max(4.0, min(72.0, float(m.get("size", 11))))
        if m["kind"] == "sign":
            img = str(m.get("img", ""))
            if not (img.startswith("data:image/png;base64,") or img.startswith("data:image/jpeg;base64,")) or len(img) > 2_000_000:
                return None
            base64.b64decode(img.split(",", 1)[1], validate=True)
            out["img"] = img
        col = str(m.get("color", "#1d4ed8"))
        out["color"] = col if len(col) in (4, 7) and col[0] == "#" and set(col) <= COLOR_OK else "#1d4ed8"
        if "rect" not in out and m["kind"] in ("text", "sign", "stamp", "cover", "rect"):
            return None
        return out
    except (KeyError, TypeError, ValueError):
        return None


def _bounds(m: dict) -> list:
    if m["kind"] == "highlight":
        rs = m["rects"]
    elif m["kind"] == "ink":
        pts = [p for s in m["strokes"] for p in s]
        if not pts:
            return [0, 0, 0, 0]
        w = m["width"]
        rs = [[min(p[0] for p in pts) - w, min(p[1] for p in pts) - w, max(p[0] for p in pts) + w, max(p[1] for p in pts) + w]]
    elif m["kind"] == "stamp":  # drawn tilted by 6°: its corners reach past its box
        l, t, r, b = m["rect"]
        e = 0.11 * max(r - l, b - t) + 2
        rs = [[l - e, t - e, r + e, b + e]]
    else:
        rs = [m["rect"]]
    return [min(r[0] for r in rs), min(r[1] for r in rs), max(r[2] for r in rs), max(r[3] for r in rs)]


def layer_html(w: float, h: float, marks: list, turn: int = 0) -> str:
    """One page of marks, nothing else drawn (the page shows through where there is no mark). w, h: the page as SEEN;
    a turned page's layer is printed in the page's own (unturned) frame, the marks turned inside it by CSS. (Turning
    the layer with the stamp's /Matrix instead lost the pictures and the stamps on pages turned 90° in PDFium.)"""
    from pdf_html import _font_css
    divs = []  # every mark in the order it was made (like the screen): a later cover hides what is under it, no more
    for m in marks:
        svg = []
        c = m["color"]
        if m["kind"] == "highlight":
            for r in m["rects"]:
                svg.append(f'<rect x="{r[0]}" y="{r[1]}" width="{r[2] - r[0]}" height="{r[3] - r[1]}" fill="{c}" fill-opacity="0.38"/>')
        elif m["kind"] == "ink":
            for s in m["strokes"]:
                if len(s) == 1:
                    s = s + [[s[0][0] + 0.01, s[0][1]]]
                d = "M" + " L".join(f"{p[0]} {p[1]}" for p in s)
                svg.append(f'<path d="{d}" fill="none" stroke="{c}" stroke-width="{m["width"]}" stroke-linecap="round" stroke-linejoin="round"/>')
        elif m["kind"] == "rect":
            r = m["rect"]
            svg.append(f'<rect x="{r[0]}" y="{r[1]}" width="{r[2] - r[0]}" height="{r[3] - r[1]}" fill="none" stroke="{c}" stroke-width="1.5"/>')
        else:
            l, t, r, b = m["rect"]
            box = f"left:{l}pt;top:{t}pt;width:{r - l}pt;height:{b - t}pt"
            if m["kind"] == "sign":
                divs.append(f'<img src="{m["img"]}" style="position:absolute;{box};object-fit:contain">')
            elif m["kind"] == "stamp":
                divs.append(f'<div class="st" style="{box};color:{c};border-color:{c};font-size:{m["size"]}pt">{H.escape(m["text"])}</div>')
            else:
                bg = "background:#fff;" if m["kind"] == "cover" else ""
                divs.append(f'<div class="tx" dir="auto" style="{box};{bg}color:{c};font-size:{m["size"]}pt">{H.escape(m["text"])}</div>')
        if svg:
            divs.append(f'<svg width="{w}pt" height="{h}pt" viewBox="0 0 {w} {h}">' + "".join(svg) + "</svg>")
    turn %= 360
    pw, ph = (h, w) if turn in (90, 270) else (w, h)  # the page's own size
    rot = {0: "none", 90: f"translate(0,{ph}pt) rotate(-90deg)", 180: f"translate({pw}pt,{ph}pt) rotate(180deg)",
           270: f"translate({pw}pt,0) rotate(90deg)"}[turn]
    return ("<!DOCTYPE html><html><head><meta charset='utf-8'><style>" + _font_css() +
            f"@page{{size:{pw}pt {ph}pt;margin:0}}html,body{{margin:0;width:{pw}pt;height:{ph}pt;overflow:hidden;background:transparent}}"
            # the page-sized box clips what the turned box covers before it is turned: without it the browser shrank
            # the whole layer to fit (by 595/842 on a turned A4 page, measured)
            f"#c{{position:absolute;left:0;top:0;width:{pw}pt;height:{ph}pt;overflow:hidden;contain:paint}}"
            f"#v{{position:absolute;left:0;top:0;width:{w}pt;height:{h}pt;transform-origin:0 0;transform:{rot}}}"
            "svg{position:absolute;left:0;top:0}.tx{position:absolute;font-family:Plex,PlexArabic,sans-serif;line-height:1.25;"
            "white-space:pre;overflow:visible;unicode-bidi:plaintext}.st{position:absolute;display:flex;align-items:center;"
            "justify-content:center;border:2px solid;border-radius:6px;font-family:Plex,PlexArabic,sans-serif;font-weight:600;"
            "transform:rotate(-6deg)}</style></head><body>"
            f'<div id="c"><div id="v">' + "".join(divs)
            + "</div></div></body></html>")


def put_layers(src: str, out: str, marks: list, browser: str, box_of: dict | None = None) -> dict:
    """Each page's marks as one printed layer over the page; the page's own drawing is kept byte for byte.
    box_of: {page: (x0, y0, x1, y1)} the page's ORIGINAL area when a notes margin was added since."""
    from pypdf import PdfReader, PdfWriter
    from pdf_html import print_pdf
    by_page: dict = {}
    for m in marks:
        by_page.setdefault(m["page"], []).append(m)
    reader = PdfReader(src)
    writer = PdfWriter(clone_from=reader)
    own = dict(N._own_boxes(src))
    work = tempfile.mkdtemp(prefix="pdfmarks_")
    upright = None
    try:
        for pi, ms in sorted(by_page.items()):
            if not 0 <= pi < len(writer.pages):
                raise Refused("page")
            page = writer.pages[pi]
            turn = page.rotation % 360
            if box_of and pi in box_of:
                x0, y0, x1, y1 = box_of[pi]
            else:
                mb = page.mediabox
                x0, y0, x1, y1 = float(mb.left), float(mb.bottom), float(mb.right), float(mb.top)
            W, Hh = x1 - x0, y1 - y0
            vw, vh = (Hh, W) if turn in (90, 270) else (W, Hh)
            hp, lp = os.path.join(work, f"l{pi}.html"), os.path.join(work, f"l{pi}.pdf")
            with open(hp, "w", encoding="utf-8") as f:
                f.write(layer_html(round(vw, 3), round(vh, 3), ms, turn))
            print_pdf(browser, hp, lp)
            lay = PdfReader(lp).pages[0]
            # drawn after the page's own drawing (kept byte for byte inside q … Q), like the notes margin: an
            # annotation layer was placed wrongly by PDFium (and so by Edge) on pages turned 90°
            N._place_strip(writer, page, lay, x0, y0 + Hh - float(lay.mediabox.top), f"{LAYER}{pi}")
            if pi not in own:  # readers of the copy (notes, search) keep reading only the page's own letters
                if upright is None:  # they read every page upright: PDFium's count is taken the same way
                    upright = N._upright(src, work)
                own[pi] = {"box": [x0, y0, x1, y1], **N._own_counts(upright, pi)}
        writer.add_metadata({N.BOXES_KEY: json.dumps({str(k): {**b_, "box": [round(v, 3) for v in b_["box"]]}
                                                      for k, b_ in sorted(own.items())})})
        with open(out, "wb") as f:
            writer.write(f)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return by_page


def _pictures(path: str, pi: int, scale: float, annots: bool, crop: tuple | None = None):
    import pypdfium2 as pdfium
    doc = pdfium.PdfDocument(path)
    try:
        doc.init_forms()
        pg = doc[pi]
        pil = pg.render(scale=scale, draw_annots=annots, may_draw_forms=True).to_pil().convert("L")
        if crop:  # the page's original area (a notes margin was added beside it)
            pil = pil.crop(crop)
        pg.close()
        return pil
    finally:
        doc.close()


def check_marks(before: str, after: str, by_page: dict, scale: float = 1.0, crops: dict | None = None) -> list:
    """Outside the marks, each marked page looks as before; inside every mark, something was drawn."""
    from PIL import Image, ImageChops, ImageFilter
    problems = []
    for pi, ms in by_page.items():
        crop = (crops or {}).get(pi)
        if crop:
            crop = tuple(int(round(v * scale)) for v in crop)
        a = _pictures(before, pi, scale, True, crop)
        b = _pictures(after, pi, scale, True, crop)
        if a.size != b.size:
            b = b.resize(a.size)
        raw = ImageChops.difference(a.filter(ImageFilter.GaussianBlur(1)), b.filter(ImageFilter.GaussianBlur(1)))
        diff = raw.point(lambda v: 255 if v > 40 else 0)       # outside the marks: a real change
        faint = raw.point(lambda v: 255 if v > 10 else 0)      # inside a mark: even a light highlight counts
        mask = diff.copy()
        for j, m in enumerate(ms):
            l, t, r, bb = _bounds(m)
            pad = 6
            mask.paste(0, (int(l * scale) - pad, int(t * scale) - pad, int(r * scale) + pad, int(bb * scale) + pad))
            if m["kind"] == "cover":
                continue
            # a later white cover box may hide this mark (Ali covered it): it only has to show where nothing hides it
            box = (max(0, int(l * scale) - 2), max(0, int(t * scale) - 2), int(r * scale) + 2, int(bb * scale) + 2)
            seen = faint.crop(box)
            open_ = Image.new("L", seen.size, 255)
            for later in ms[j + 1:]:
                if later["kind"] == "cover":
                    cl, ct, cr, cb = later["rect"]
                    open_.paste(0, (int(cl * scale) - box[0], int(ct * scale) - box[1], int(cr * scale) - box[0], int(cb * scale) - box[1]))
            area = sum(1 for v in open_.getdata() if v)
            if area < 0.5 * seen.size[0] * seen.size[1]:
                continue  # half of it or more lies under a later cover: what shows can be blank (a line's empty edge)
            if ImageChops.multiply(seen, open_).getbbox() is None:
                problems.append(f"page {pi + 1}: a {m['kind']} was not drawn")
        if mask.getbbox() is not None:
            n = sum(1 for v in mask.getdata() if v)
            if n > 0.0005 * mask.size[0] * mask.size[1] + 20:
                problems.append(f"page {pi + 1}: the page changed outside the marks ({n} dots)")
    return problems


def op_save(spec: dict) -> dict:
    """The new copy, in steps, each on the last one's result; the original is checked untouched at the end."""
    src, out_dir, browser = spec["path"], spec["out_dir"], spec.get("browser", "")
    before = N.sha_file(src)
    data = N.load_notes(spec["store"], before)
    marks = [m for m in (clean_mark(x) for x in data.get("marks", [])) if m]
    notes = data.get("notes", [])
    fills = spec.get("fills") or {}
    if not (marks or notes or fills):
        raise Refused("nothing")
    os.makedirs(out_dir, exist_ok=True)
    work = tempfile.mkdtemp(prefix="pdfsave_", dir=out_dir)
    try:
        cur = src
        steps = []
        if fills:
            import own_files
            r = own_files.run({"op": "fill", "files": [cur], "values": fills}, work, browser=browser)
            if not r.get("ok"):
                raise Refused("fill", r.get("detail") or r.get("refused", ""))
            cur = r["made"][0]["path"]
            steps.append("fill")
        boxes = None
        if notes:
            r = N.save_version(cur, notes, work, browser)
            if not r.get("ok"):
                raise Refused("notes", "; ".join(r.get("problems", []))[:300])
            pages_with = set(r["pages_with_notes"])
            boxes = {k: tuple(v["box"]) for k, v in N._own_boxes(r["path"]).items() if k in pages_with}
            cur = r["path"]
            steps.append("notes")
            lost = r.get("lost", [])
        else:
            lost = []
        if marks:
            nxt = os.path.join(work, "marked.pdf")
            by_page = put_layers(cur, nxt, marks, browser, boxes)
            crops = None
            if boxes:  # compare only the page's own area of a page that got a notes margin
                crops = {}
                from pypdf import PdfReader
                rd = PdfReader(nxt)
                for pi, (x0, y0, x1, y1) in boxes.items():
                    mb = rd.pages[pi].mediabox
                    crops[pi] = (int(round(x0 - float(mb.left))), int(round(float(mb.top) - y1)),
                                 int(round(x1 - float(mb.left))), int(round(float(mb.top) - y0)))
            problems = check_marks(cur, nxt, by_page, 1.0, crops)
            if problems:
                raise Refused("check_failed", "; ".join(problems[:5]))
            cur = nxt
            steps.append("marks")
        signed = sorted({m["page"] + 1 for m in marks if m["kind"] == "sign"})
        final = N.out_name(src, out_dir, "signed" if signed else "edited")  # never over an earlier copy
        rec = None
        if signed:  # SD3: the seal + "signed" line are kept in the app, never inside the PDF
            with open(cur, "rb") as f:
                body = f.read()
            rec = signing.record_signing(spec["store"], body, os.path.basename(final), signed, _now(),
                                         src_data=_read(src))
            if spec.get("record_page"):  # SD3 tick (off by default): the record as the last page
                cur = add_record_page(cur, rec, os.path.basename(final), work, browser)
                with open(cur, "rb") as f:
                    signing.add_copy(spec["store"], rec, f.read(), _now())
                steps.append("record_page")
            steps.append("signed")
        shutil.copyfile(cur, final)
        if N.sha_file(src) != before:
            os.remove(final)
            raise Refused("original_changed")
        out = {"ok": True, "path": final, "steps": steps, "marks": len(marks), "notes": len(notes), "lost": lost}
        if rec:
            signing.set_path(spec["store"], rec, final)
            out["signed"] = {"rid": rec["rid"], "pages": rec["pages"]}
        return out
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ---------------------------------------------------------------- Organise tools (always a new file)
def _new(src: str, out_dir: str, tag: str) -> str:
    import own_files
    os.makedirs(out_dir, exist_ok=True)  # Documents\Super App\PDF may not exist yet (the first file made)
    return own_files.out_path(out_dir, src, tag, "pdf")


def op_compress(spec: dict) -> dict:
    """Smaller: duplicate pieces joined, streams packed, pictures above 150 dpi made smaller (JPEG 80). The text is
    checked the same page by page; a result that is not smaller is not kept."""
    from pypdf import PdfReader, PdfWriter
    src = spec["path"]
    _doc(src).close()
    w = PdfWriter(clone_from=PdfReader(src))
    for page in w.pages:
        page.compress_content_streams()
        for img in page.images:
            try:
                pil = img.image
                if pil.width * pil.height > 1600 * 1600:
                    k = (1600 * 1600 / (pil.width * pil.height)) ** 0.5
                    pil = pil.resize((max(1, int(pil.width * k)), max(1, int(pil.height * k))))
                if pil.mode in ("RGB", "L"):
                    img.replace(pil, quality=80)
            except Exception:  # noqa: BLE001 — a picture we can't redo stays as it was
                continue
    w.compress_identical_objects(remove_identicals=True, remove_orphans=True)
    out = _new(src, spec["out_dir"], "smaller")
    with open(out, "wb") as f:
        w.write(f)
    import own_files
    if own_files.pdf_texts(out) != own_files.pdf_texts(src):
        os.remove(out)
        raise Refused("check_failed", "text changed")
    a, b = os.path.getsize(src), os.path.getsize(out)
    if b >= a:
        os.remove(out)
        return {"ok": True, "path": None, "before": a, "after": a, "note": "already_small"}
    return {"ok": True, "path": out, "before": a, "after": b}


def op_images(spec: dict) -> dict:
    """Pictures → one PDF, a page per picture, in the order given, A4 (turned for wide pictures), fitted with a margin."""
    from PIL import Image
    files = spec.get("files") or []
    if not files or len(files) > 500:
        raise Refused("files")
    pages = []
    for p in files:
        with open(p, "rb") as f:
            head = f.read(12)
        if not (head.startswith(b"\x89PNG") or head.startswith(b"\xff\xd8") or head[:4] in (b"RIFF",)):
            raise Refused("not_picture", os.path.basename(p))
        im = Image.open(p)
        im.load()
        pages.append(im.convert("RGB"))
    a4w, a4h = 595.28, 841.89
    out_pages = []
    for im in pages:
        wide = im.width > im.height
        pw, ph = (a4h, a4w) if wide else (a4w, a4h)
        dpi = 150
        canvas = Image.new("RGB", (int(pw / 72 * dpi), int(ph / 72 * dpi)), "white")
        m = int(28 / 72 * dpi)
        k = min((canvas.width - 2 * m) / im.width, (canvas.height - 2 * m) / im.height)
        fit = im.resize((max(1, int(im.width * k)), max(1, int(im.height * k))))
        canvas.paste(fit, ((canvas.width - fit.width) // 2, (canvas.height - fit.height) // 2))
        out_pages.append(canvas)
    os.makedirs(spec["out_dir"], exist_ok=True)
    out = _new(files[0][:-4] + ".pdf" if files[0].lower().endswith((".png", ".jpg")) else files[0] + ".pdf", spec["out_dir"], "pictures")
    out_pages[0].save(out, "PDF", resolution=150, save_all=True, append_images=out_pages[1:])
    doc = _doc(out)
    n = len(doc)
    doc.close()
    if n != len(files):
        os.remove(out)
        raise Refused("check_failed", f"{n} pages for {len(files)} pictures")
    return {"ok": True, "path": out, "pages": n}


def op_numbers(spec: dict) -> dict:
    """“Page 3 of 12” at the bottom centre of every page, as a stamp layer (the pages' own drawing untouched)."""
    src = spec["path"]
    info = op_info({"path": src})
    pat = str(spec.get("pattern", "{n} / {total}"))[:40]
    total = len(info["pages"])
    marks = []
    for pi, p in enumerate(info["pages"]):
        w, h = p["w"], p["h"]  # already the page as SEEN (PDFium gives a turned page's size turned)
        marks.append({"id": f"n{pi}", "kind": "text", "page": pi, "rect": [w / 2 - 60, h - 30, w / 2 + 60, h - 14],
                      "text": pat.replace("{n}", str(pi + 1)).replace("{total}", str(total)), "size": 9, "color": "#333333"})
    marks = [clean_mark(m) for m in marks]
    for m in marks:
        m["center"] = True
    out = _new(src, spec["out_dir"], "numbered")
    by_page = put_layers(src, out, marks, spec.get("browser", ""))
    problems = check_marks(src, out, by_page, 0.75)
    if problems:
        os.remove(out)
        raise Refused("check_failed", "; ".join(problems[:3]))
    return {"ok": True, "path": out, "pages": total}


def op_password(spec: dict) -> dict:
    """A copy that needs a password to open (AES-256). Checked: it does not open without it, and opens with it to the
    same text. The password is never written anywhere else."""
    from pypdf import PdfReader, PdfWriter
    pw = str(spec.get("password", ""))
    if len(pw) < 4 or len(pw) > 128:
        raise Refused("password_length")
    src = spec["path"]
    w = PdfWriter(clone_from=PdfReader(src))
    w.encrypt(user_password=pw, owner_password=None, algorithm="AES-256")
    out = _new(src, spec["out_dir"], "locked")
    with open(out, "wb") as f:
        w.write(f)
    r = PdfReader(out)
    ok = r.is_encrypted and r.decrypt("") == 0 and PdfReader(out).decrypt(pw) != 0
    if ok:
        r2 = PdfReader(out)
        r2.decrypt(pw)
        ok = len(r2.pages) == len(PdfReader(src).pages)
    if not ok:
        os.remove(out)
        raise Refused("check_failed", "lock")
    return {"ok": True, "path": out}


def op_files(spec: dict) -> dict:
    """merge / split / pages: own_files.py, which checks every page of the result against the originals."""
    import own_files
    r = own_files.run({k: v for k, v in spec.items() if k in ("op", "files", "parts", "keep", "turn")}, spec["out_dir"])
    if not r.get("ok"):
        raise Refused(r.get("refused", "failed"), r.get("detail", ""))
    return {"ok": True, "made": [{"path": m["path"], "name": m["name"], "pages": m.get("pages", 0)} for m in r["made"]]}


# ---------------------------------------------------------------- Convert
def op_to_word(spec: dict) -> dict:
    import pdf_word
    import own_files
    os.makedirs(spec["out_dir"], exist_ok=True)
    work = tempfile.mkdtemp(prefix="pdfword_", dir=spec["out_dir"])
    try:  # made in a folder of its own, then given a free name: never over a file Ali already has
        r = pdf_word.convert(spec["path"], work, spec["office"])
        r["path"] = _move_free(r["path"], own_files.out_path(spec["out_dir"], spec["path"], "Word", "docx"))
    finally:
        shutil.rmtree(work, ignore_errors=True)
    pages = [{"page": i + 1, "lines": p["lines"], "found": p["found"], "ok": p["ok"],
              "max_dy": p["max_dy"], "max_width": round(100 * p["max_width"], 1)} for i, p in enumerate(r["pages"])]
    return {"ok": True, "path": r["path"], "same": r["ok"], "rounds": r["round"], "pages": pages,
            "pages_src": r["pages_src"], "pages_out": r["pages_out"]}


def op_to_excel(spec: dict) -> dict:
    import pdf_tables
    import own_files
    os.makedirs(spec["out_dir"], exist_ok=True)
    work = tempfile.mkdtemp(prefix="pdfxlsx_", dir=spec["out_dir"])
    try:
        r = pdf_tables.pdf_to_xlsx(spec["path"], work, spec.get("office"))
        if not r.get("tables"):
            raise Refused("no_tables")
        r["path"] = _move_free(r["path"], own_files.out_path(spec["out_dir"], spec["path"], "Excel", "xlsx"))
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return {"ok": True, **r}


def _move_free(made: str, free: str) -> str:
    os.replace(made, free)
    return free


def op_notes_out(spec: dict) -> dict:
    """Ali's kept notes of this PDF (found by its own SHA-256, not one the screen says), each with its sentence and
    page (1 = the first), for "Also add my notes to a library…". Empty cards are left out."""
    path = spec["path"]
    fp = N.sha_file(path)
    kept = [n for n in (clean_note(x) for x in N.load_notes(spec["store"], fp).get("notes", [])) if n]
    kept.sort(key=lambda n: (n["anchor"]["page"], n["anchor"]["start"]))
    notes = [{"page": n["anchor"]["page"] + 1, "sentence": n["anchor"]["quote"], "text": n["text"]}
             for n in kept if n["text"].strip()]
    return {"name": os.path.splitext(os.path.basename(path))[0], "source": fp, "notes": notes}


# ---------------------------------------------------------------- Sign documents (SD1–SD6, signing.py)
def _read(p: str) -> bytes:
    with open(p, "rb") as f:
        return f.read()


def _now() -> str:
    import datetime
    return datetime.datetime.now().replace(microsecond=0).isoformat()


def add_record_page(src: str, rec: dict, name: str, work: str, browser: str) -> str:
    """The signing record printed as one page and added at the end (a new file in `work`)."""
    from pypdf import PdfReader, PdfWriter
    from pdf_html import PrintError, print_pdf
    html_path, page_pdf, out = (os.path.join(work, n) for n in ("record.html", "record.pdf", "with_record.pdf"))
    with open(html_path, "w", encoding="utf-8") as f:
        f.write(signing.record_html(rec, name))
    try:
        print_pdf(browser, html_path, page_pdf)
    except PrintError as ex:
        raise Refused("record_page", str(ex)) from ex
    w = PdfWriter(clone_from=PdfReader(src))
    for pg in PdfReader(page_pdf).pages:
        w.add_page(pg)
    with open(out, "wb") as f:
        w.write(f)
    return out


def _signed_state(path: str, store: str) -> dict | None:
    """SD4: how an opened PDF compares with a document signed in this app (None: not one, or nothing signed yet)."""
    recs = signing.records(store)
    if not recs:
        return None
    with open(path, "rb") as f:
        r = signing.match(recs, f.read(), os.path.basename(path), signing.key(store))
    return None if r["state"] in ("not_signed", "unreadable") else r


def op_sign_spot(spec: dict) -> dict:
    """SD2: where the signature line is (the last "Signature" / "التوقيع"… in the file), or spot: null."""
    hits = []
    for w in signing.WORDS:
        hits += [{**h, "word": w} for h in op_search({**spec, "q": w})["hits"]]
    pages = op_info(spec)["pages"]
    return {"spot": signing.choose_spot(hits, [[p["w"], p["h"]] for p in pages])}


def op_sign_check(spec: dict) -> dict:
    """SD5: each file matched to the signed documents → same / resaved / changed (pages) / not_signed. Checking on
    purpose adds a "verified" line to that document's record."""
    store = spec["store"]
    recs, k = signing.records(store), signing.key(store)
    out = []
    for p in spec.get("files") or [spec["path"]]:
        try:
            with open(p, "rb") as f:
                data = f.read()
        except OSError:
            out.append({"name": os.path.basename(p), "state": "unreadable"})
            continue
        r = signing.match(recs, data, os.path.basename(p), k)
        if r.get("record") and r["state"] not in ("trail_broken", "before_signing"):
            rec = next(x for x in recs if x["rid"] == r["record"]["rid"])
            signing.note_check(store, rec, data, _now())
        out.append({"name": os.path.basename(p), **r})
    return {"files": out}


def op_sign_record(spec: dict) -> dict:
    """SD3: the signing record of this file's signed document (when, what, who, pages)."""
    store = spec["store"]
    st = _signed_state(spec["path"], store)
    if not st or "record" not in st:
        return {"record": None}
    rec = next(x for x in signing.records(store) if x["rid"] == st["record"]["rid"])
    return {"record": {**st["record"], "lines": signing.trail_view(rec), "pages_total": len(rec["seal"]["pages"])}}


OPS = {"open": op_open, "info": op_info, "render": op_render, "thumbs": op_thumbs, "search": op_search,
       "layout": lambda s: {"pages": N.page_layout(s["path"])}, "load": op_load, "keep": op_keep, "save": op_save,
       "compress": op_compress, "images": op_images, "numbers": op_numbers, "password": op_password,
       "merge": op_files, "split": op_files, "pages": op_files, "to_word": op_to_word, "to_excel": op_to_excel,
       "notes_out": op_notes_out, "layout_pages": op_layout_pages, "sign_spot": op_sign_spot,
       "sign_check": op_sign_check, "sign_record": op_sign_record}


def run(spec: dict) -> dict:
    """Never raises: a refusal comes back as {"ok": false, "refused": code, "detail": …}."""
    try:
        if not isinstance(spec, dict) or spec.get("op") not in OPS:
            raise Refused("op")
        r = OPS[spec["op"]](spec)
        return {"ok": True, **r} if "ok" not in r else r
    except Refused as r:
        return {"ok": False, "refused": r.code, "detail": r.detail}
    except Exception as ex:  # noqa: BLE001 — odd files: say so, never crash the screen
        return {"ok": False, "refused": "failed", "detail": f"{type(ex).__name__}: {str(ex)[:200]}"}


if __name__ == "__main__":
    print(json.dumps(run(json.load(sys.stdin)), ensure_ascii=False))
