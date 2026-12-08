"""DOC-U5 (Ali's tick 2026-12-06): your own files, like Claude — read, change, fill, merge or split a PDF or Word file.

The AI decides WHAT to do (which pages, which words, which values); this code does it and then checks the exact
result against the originals before Ali sees it (CLAUDE.md, AI1):
  read     — the text of each page / paragraph and the form fields or {{placeholders}}, so the AI can plan;
  merge    — PDFs or Word files into one: every page / paragraph of every file, in order, nothing else;
  split    — a PDF into parts by page ranges (or one file per page); a Word file at its Heading 1s;
  pages    — a PDF with pages kept, dropped, re-ordered or turned;
  fill     — a PDF form's fields, or a Word file's {{name}} / «name» blanks; every value read back;
  replace  — words in a Word file changed (find → new), keeping the formatting; everything else read back the same.
Safety: ALWAYS a new copy ("Quote (edited).docx", never replacing a file); the original's fingerprint (SHA-256) is
checked before and after; only real PDF / Word files (by their first bytes), no links, at most 100 MB, no locked
(password) PDFs; nothing is fetched; Word files with parts this code can't copy safely (charts, embedded files,
footnotes, comments) are refused for merge/split with the reason, never half-copied.
Libraries: pypdf (BSD-3-Clause), python-docx (MIT), pypdfium2 (BSD-3/Apache-2.0) for reading pages back.

  python3 -I own_files.py <out_dir>   < {"op": ..., "files": [...], ...}   → JSON result on stdout
"""
from __future__ import annotations

import copy
import hashlib
import json
import os
import re
import sys
import unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)  # python3 -I doesn't look next to the script: pages.py, pdf_html.py, office_pages.py live here

MAX_BYTES = 100 * 1024 * 1024
MAX_FILES = 200  # a folder of up to 200 files (Ali's OK U2)
MAX_PAGES = 2000
OPS = ("read", "merge", "split", "pages", "fill", "replace", "count")


class Refused(Exception):
    def __init__(self, code: str, detail: str = ""):
        super().__init__(code)
        self.code, self.detail = code, detail


# ---------- inputs ----------

def sha(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def kind_of(path: str) -> str:
    """'pdf' / 'docx' by the file's first bytes (a renamed file is not trusted by its name)."""
    if not isinstance(path, str) or not os.path.isfile(path) or os.path.islink(path):
        raise Refused("no_file", os.path.basename(str(path))[:80])
    if os.path.getsize(path) > MAX_BYTES:
        raise Refused("too_big", os.path.basename(path)[:80])
    with open(path, "rb") as f:
        head = f.read(1024)
    ext = os.path.splitext(path)[1].lower()
    if head.startswith(b"%PDF-") and ext == ".pdf":
        return "pdf"
    if head.startswith(b"PK\x03\x04") and ext == ".docx":
        import zipfile
        try:
            with zipfile.ZipFile(path) as z:
                if "word/document.xml" in z.namelist():
                    return "docx"
        except zipfile.BadZipFile:
            pass
    raise Refused("not_supported", os.path.basename(path)[:80])


TEXT_EXT = {".txt", ".md", ".json", ".csv", ".tsv", ".log", ".xml", ".html", ".htm", ".yaml", ".yml", ".ini", ".py", ".js",
            ".ts", ".tsx", ".rs", ".java", ".c", ".cpp", ".h", ".cs", ".sql", ".css", ".bat", ".ps1", ".sh"}
IMAGE_EXT = {".jpg", ".jpeg", ".png", ".gif", ".bmp", ".webp", ".tif", ".tiff", ".heic"}


def any_kind(path: str) -> str:
    """For reading (U3: any type is accepted): pdf, docx, xlsx, pptx, csv, text, image or other."""
    if not isinstance(path, str) or not os.path.isfile(path) or os.path.islink(path):
        raise Refused("no_file", os.path.basename(str(path))[:80])
    if os.path.getsize(path) > MAX_BYTES:
        raise Refused("too_big", os.path.basename(path)[:80])
    ext = os.path.splitext(path)[1].lower()
    try:
        return kind_of(path)
    except Refused:
        pass
    with open(path, "rb") as f:
        head = f.read(1024)
    if ext in (".xlsx", ".pptx") and head.startswith(b"PK\x03\x04"):
        return ext[1:]
    if ext in (".csv", ".tsv"):
        return "csv"
    if ext in TEXT_EXT and b"\x00" not in head:
        return "text"
    if ext in IMAGE_EXT:
        return "image"
    return "other"


def out_path(out_dir: str, src: str, tag: str, ext: str) -> str:
    """'<name> (<tag>).<ext>' in out_dir, never an existing file (… 2, … 3)."""
    stem = os.path.splitext(os.path.basename(src))[0]
    stem = re.sub(r'[<>:"|?*\x00-\x1f\\/]', "", stem).strip().strip(".")[:100] or "file"
    base = f"{stem} ({tag})"
    p = os.path.join(out_dir, base + "." + ext)
    n = 2
    while os.path.exists(p):
        p = os.path.join(out_dir, f"{base} {n}.{ext}")
        n += 1
    return p


def norm(s: str) -> str:
    """Text compared the way a reader sees it: NFKC, no direction marks, spaces folded."""
    s = unicodedata.normalize("NFKC", str(s))
    s = re.sub(r"[​-‏‪-‮⁦-⁩﻿]", "", s)
    return re.sub(r"\s+", " ", s).strip()


# ---------- PDF ----------

def pdf_reader(path: str):
    import pypdf
    r = pypdf.PdfReader(path)
    if r.is_encrypted:
        raise Refused("locked", os.path.basename(path)[:80])
    if len(r.pages) > MAX_PAGES:
        raise Refused("too_many_pages", str(len(r.pages)))
    return r


def pdf_texts(path: str) -> list:
    """Each page's text as PDFium reads it (the same reader as the page check)."""
    import pypdfium2 as pdfium
    doc = pdfium.PdfDocument(path)
    try:
        out = []
        for i in range(len(doc)):
            tp = doc[i].get_textpage()
            out.append(norm(tp.get_text_range()))
        return out
    finally:
        doc.close()


def pdf_fields(path: str) -> dict:
    r = pdf_reader(path)
    f = r.get_fields() or {}
    out = {}
    for k, v in f.items():
        if v.get("/FT") in ("/Tx", "/Ch", "/Btn"):
            val = v.get("/V")
            out[str(k)] = {"type": {"/Tx": "text", "/Ch": "choice", "/Btn": "box"}[v.get("/FT")], "value": "" if val is None else str(val)}
    return out


def latin_ok(v: str) -> bool:
    """Can the form's own font (WinAnsi) show this value? Arabic, Eastern digits, emoji: no."""
    try:
        v.encode("cp1252")
        return True
    except UnicodeEncodeError:
        return False


def draw_values(writer, todo: dict, browser: str, work: str) -> None:
    """Values the form's font can't show (Arabic…) are printed onto the page by the browser engine, which joins
    Arabic letters and puts them right to left, exactly in the field's box; that field is then removed (the value is
    part of the page, like a form filled in by hand). todo = {field name: value}."""
    import html as H
    import pdf_html
    from pypdf import PdfReader
    from pypdf.generic import ArrayObject, NameObject
    sheets, boxes = [], 0
    for page in writer.pages:
        w, h = float(page.mediabox.width), float(page.mediabox.height)
        divs = []
        for a in page.get("/Annots") or []:
            a = a.get_object()
            name = str(a.get("/T") or a.get("/Parent", {}).get("/T") or "")
            if name in todo:
                x1, y1, x2, y2 = [float(v) for v in a["/Rect"]]
                x1, x2 = min(x1, x2), max(x1, x2)
                y1, y2 = min(y1, y2), max(y1, y2)
                size = max(6.0, min(12.0, (y2 - y1) * 0.62))
                divs.append(f'<div dir="auto" style="position:absolute;left:{x1 + 2:.2f}pt;top:{h - y2:.2f}pt;width:{x2 - x1 - 4:.2f}pt;'
                            f'height:{y2 - y1:.2f}pt;line-height:{y2 - y1:.2f}pt;font-size:{size:.1f}pt;white-space:nowrap;overflow:hidden;'
                            f'text-align:start">{H.escape(todo[name])}</div>')
                boxes += 1
        sheets.append(f'<section style="position:relative;width:{w:.2f}pt;height:{h:.2f}pt;page-break-after:always;overflow:hidden">{"".join(divs)}</section>')
        size_css = f"@page{{size:{w:.2f}pt {h:.2f}pt;margin:0}}"
    if not boxes:
        return
    doc = (f"<!doctype html><html><head><meta charset='utf-8'><meta http-equiv='Content-Security-Policy' content=\"default-src 'none'; font-src file:; style-src 'unsafe-inline'\">"
           f"<style>{pdf_html._font_css()}{size_css}html,body{{margin:0;padding:0}}body{{font-family:Plex,PlexArabic,sans-serif;color:#000}}"
           f"section:last-child{{page-break-after:auto}}</style></head><body>{''.join(sheets)}</body></html>")
    page_html = os.path.join(work, "_fill.html")
    over_pdf = os.path.join(work, "_fill.pdf")
    with open(page_html, "w", encoding="utf-8") as f:
        f.write(doc)
    try:
        pdf_html.print_pdf(browser, page_html, over_pdf)
        over = PdfReader(over_pdf)
        if len(over.pages) != len(writer.pages):
            raise Refused("draw_failed", f"{len(over.pages)} of {len(writer.pages)} pages")
        for page, op in zip(writer.pages, over.pages):
            page.merge_page(op)
            keep = ArrayObject([a for a in (page.get("/Annots") or []) if str(a.get_object().get("/T") or "") not in todo])
            page[NameObject("/Annots")] = keep
        af = writer._root_object.get("/AcroForm")
        af = af.get_object() if af is not None else None
        if af is not None and "/Fields" in af:
            af[NameObject("/Fields")] = ArrayObject([x for x in af["/Fields"] if str(x.get_object().get("/T") or "") not in todo])
    except pdf_html.PrintError as ex:
        raise Refused(str(ex)) from ex
    finally:
        for x in (page_html, over_pdf):
            try:
                os.remove(x)
            except OSError:
                pass


def page_list(spec_pages, n: int) -> list:
    """[1, 3, [5, 7]] (1-based, ranges inclusive) → [0, 2, 4, 5, 6]; anything out of 1…n is refused."""
    if not isinstance(spec_pages, list) or not spec_pages:
        raise Refused("pages", "no pages")
    out = []
    for x in spec_pages:
        if isinstance(x, list) and len(x) == 2 and all(isinstance(v, int) and not isinstance(v, bool) for v in x):
            a, b = x
            if not (1 <= a <= b <= n):
                raise Refused("pages", f"{a}-{b} of {n}")
            out += list(range(a - 1, b))
        elif isinstance(x, int) and not isinstance(x, bool) and 1 <= x <= n:
            out.append(x - 1)
        else:
            raise Refused("pages", f"{str(x)[:20]} of {n}")
    return out


def pdf_write(reader_pages: list, path: str, turns: dict | None = None) -> None:
    import pypdf
    w = pypdf.PdfWriter()
    for i, (r, idx) in enumerate(reader_pages):
        p = w.add_page(r.pages[idx])
        t = (turns or {}).get(i)
        if t:
            p.rotate(t)
    with open(path, "wb") as f:
        w.write(f)


def check_pdf_pages(path: str, want: list) -> list:
    """The made PDF has exactly the wanted pages: same count, each page's text the same as its source page."""
    got = pdf_texts(path)
    if len(got) != len(want):
        return [f"{len(got)} pages made, {len(want)} wanted"]
    # the same words, in any order: a turned page is read in a different order (sideways lines)
    return [f"page {i + 1} is not the right page" for i, (g, w) in enumerate(zip(got, want)) if sorted(g.split()) != sorted(w.split())][:5]


# ---------- Word ----------

W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
R = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}"
BLANK = re.compile(r"\{\{\s*([^{}\n]{1,60}?)\s*\}\}|«\s*([^«»\n]{1,60}?)\s*»")
NOT_COPIED = ("chart", "oleObject", "object", "footnoteReference", "endnoteReference", "commentReference", "commentRangeStart", "altChunk", "subDoc")


def all_paragraphs(d):
    """Every paragraph: body, tables (nested), headers and footers."""
    def walk(container):
        for p in container.paragraphs:
            yield p
        for t in getattr(container, "tables", []):
            for row in t.rows:
                for c in row.cells:
                    yield from walk(c)
    yield from walk(d)
    for s in d.sections:
        for part in (s.header, s.footer, s.first_page_header, s.first_page_footer, s.even_page_header, s.even_page_footer):
            if part is not None and not part.is_linked_to_previous:
                yield from walk(part)


def docx_texts(path: str) -> list:
    import docx
    return [norm(p.text) for p in all_paragraphs(docx.Document(path)) if norm(p.text)]


def body_texts(d) -> list:
    """Body paragraphs and table cells in order (what merge/split must keep)."""
    out = []
    for el in d.element.body.iterchildren():
        if el.tag in (W + "p", W + "tbl"):
            t = norm("".join(x.text or "" for x in el.iter(W + "t")))
            if t:
                out.append(t)
    return out


def blanks(path: str) -> list:
    import docx
    seen = []
    for p in all_paragraphs(docx.Document(path)):
        for m in BLANK.finditer(p.text):
            k = (m.group(1) or m.group(2)).strip()
            if k not in seen:
                seen.append(k)
    return seen


def para_runs(p) -> list:
    """The runs whose text makes up p.text: plain runs and those inside links, inserts and smart tags."""
    from docx.text.run import Run
    return [Run(r, p) for r in p._p.xpath("./w:r | ./w:hyperlink/w:r | ./w:ins/w:r | ./w:smartTag/w:r")]


def replace_text(text: str, pairs: list) -> tuple:
    """All pairs in ONE pass, left to right; where two start at the same place the longer old text wins; what was
    just written is never read again. So the order the AI lists the pairs in never matters ("day" can't eat
    "Monday"). → (new text, count per pair)"""
    counts = [0] * len(pairs)
    order = sorted((i for i, (o, _) in enumerate(pairs) if o), key=lambda i: -len(pairs[i][0]))
    out, pos = [], 0
    while True:
        best = None
        for i in order:
            j = text.find(pairs[i][0], pos)
            if j >= 0 and (best is None or j < best[0]):
                best = (j, i)
        if best is None:
            out.append(text[pos:])
            return "".join(out), counts
        j, i = best
        out.append(text[pos:j] + pairs[i][1])
        counts[i] += 1
        pos = j + len(pairs[i][0])


def replace_in_paragraph(p, pairs: list) -> list:
    """The same one-pass replace as `replace_text`, on the paragraph's runs: an old text Word split over several
    runs is still found, and the new text keeps the first run's formatting. → count per pair."""
    counts = [0] * len(pairs)
    order = sorted((i for i, (o, _) in enumerate(pairs) if o), key=lambda i: -len(pairs[i][0]))
    pos = 0
    while True:
        runs = para_runs(p)
        text = "".join(r.text for r in runs)
        best = None
        for i in order:
            j = text.find(pairs[i][0], pos)
            if j >= 0 and (best is None or j < best[0]):
                best = (j, i)
        if best is None:
            return counts
        j, i = best
        old, new = pairs[i]
        end = j + len(old)
        at, first = 0, True
        for r in runs:
            t = r.text
            a, b = at, at + len(t)
            at = b
            if b <= j or a >= end or (a == b):
                continue
            if first:
                r.text = t[:j - a] + new + (t[end - a:] if end < b else "")
                first = False
            else:
                r.text = t[end - a:] if end < b else ""
        counts[i] += 1
        pos = j + len(new)


def blank_pairs(p_text: str, values: dict) -> list:
    pairs = []
    for m in BLANK.finditer(p_text):
        k = (m.group(1) or m.group(2)).strip()
        if k in values:
            pairs.append((m.group(0), str(values[k])))
    return pairs


def docx_unsupported(d) -> list:
    found = set()
    for el in d.element.body.iter():
        tag = el.tag.split("}")[-1]
        if tag in NOT_COPIED:
            found.add(tag)
    return sorted(found)


def copy_into(dst, src, elements: list) -> None:
    """Body elements of src appended to dst: pictures, links, styles and list numbering come along."""
    from docx.opc.constants import RELATIONSHIP_TYPE as RT
    import io
    # styles the elements use that dst lacks
    used = {el.get(W + "val") for e in elements for el in e.iter() if el.tag in (W + "pStyle", W + "rStyle", W + "tblStyle")}
    dst_ids = {s.style_id for s in dst.styles}
    for s in src.styles:
        if s.style_id in used and s.style_id not in dst_ids:
            dst.styles.element.append(copy.deepcopy(s.element))
    # list numbering: src numId → a new numId in dst (with its own copy of the list's definition)
    num_map = {}
    nums = {el.get(W + "val") for e in elements for el in e.iter(W + "numId")} - {"0", None}
    if nums:
        src_np = src.part.numbering_part.element
        dst_np = dst.part.numbering_part.element
        next_abs = 1 + max([int(a.get(W + "abstractNumId")) for a in dst_np.iter(W + "abstractNum")] or [0])
        next_num = 1 + max([int(n.get(W + "numId")) for n in dst_np.iter(W + "num")] or [0])
        for nid in sorted(nums):
            num = next((n for n in src_np.iter(W + "num") if n.get(W + "numId") == nid), None)
            if num is None:
                continue
            aid = num.find(W + "abstractNumId").get(W + "val")
            absn = next((a for a in src_np.iter(W + "abstractNum") if a.get(W + "abstractNumId") == aid), None)
            if absn is None:
                continue
            a2 = copy.deepcopy(absn)
            a2.set(W + "abstractNumId", str(next_abs))
            for x in list(a2):
                if x.tag == W + "nsid":
                    a2.remove(x)  # a new list, not the same one continued
            first_num = next(iter(dst_np.iter(W + "num")), None)
            if first_num is not None:
                first_num.addprevious(a2)  # abstractNums must come before nums
            else:
                dst_np.append(a2)
            n2 = copy.deepcopy(num)
            n2.set(W + "numId", str(next_num))
            n2.find(W + "abstractNumId").set(W + "val", str(next_abs))
            dst_np.append(n2)
            num_map[nid] = str(next_num)
            next_abs += 1
            next_num += 1
    body = dst.element.body
    sect = body.find(W + "sectPr")
    for e in elements:
        e2 = copy.deepcopy(e)
        for el in e2.iter(W + "numId"):
            if el.get(W + "val") in num_map:
                el.set(W + "val", num_map[el.get(W + "val")])
        for el in e2.iter():
            for attr in (R + "embed", R + "link", R + "id"):
                rid = el.get(attr)
                if not rid:
                    continue
                rel = src.part.rels.get(rid)
                if rel is None:
                    el.attrib.pop(attr)
                elif rel.is_external:
                    el.set(attr, dst.part.relate_to(rel.target_ref, rel.reltype, is_external=True))
                elif rel.reltype == RT.IMAGE:
                    new_rid, _ = dst.part.get_or_add_image(io.BytesIO(rel.target_part.blob))
                    el.set(attr, new_rid)
                else:
                    raise Refused("cant_copy", rel.reltype.rsplit("/", 1)[-1])
        if e2.tag == W + "sectPr":
            continue
        if sect is not None:
            sect.addprevious(e2)
        else:
            body.append(e2)


def page_break():
    from docx.oxml import OxmlElement
    from docx.oxml.ns import qn
    p = OxmlElement("w:p")
    r = OxmlElement("w:r")
    br = OxmlElement("w:br")
    br.set(qn("w:type"), "page")
    r.append(br)
    p.append(r)
    return p


def body_elements(d) -> list:
    return [el for el in d.element.body.iterchildren() if el.tag != W + "sectPr"]


# ---------- the operations ----------

def op_read(files: list) -> dict:
    out = []
    for path in files:
        k = any_kind(path)
        item = {"name": os.path.basename(path), "type": k, "size": os.path.getsize(path)}
        if k == "pdf":
            pdf_reader(path)
            t = pdf_texts(path)
            item.update(pages=len(t), text=[x[:1500] for x in t[:50]], fields=pdf_fields(path))
        elif k == "docx":
            import docx
            d = docx.Document(path)
            item.update(paragraphs=[x[:500] for x in body_texts(d)[:400]], blanks=blanks(path),
                        headings=[norm(p.text) for p in d.paragraphs if p.style is not None and p.style.name == "Heading 1" and norm(p.text)][:100])
        elif k == "xlsx":
            import openpyxl
            wb = openpyxl.load_workbook(path, read_only=True, data_only=True)  # the saved values, never running anything
            sheets = []
            for ws in wb.worksheets[:10]:
                rows = []
                for row in ws.iter_rows(max_row=300, values_only=True):
                    if any(v is not None for v in row):
                        rows.append(["" if v is None else str(v)[:100] for v in row[:30]])
                sheets.append({"sheet": ws.title, "rows": rows})
            wb.close()
            item["sheets"] = sheets
        elif k == "pptx":
            import pptx
            item["slides"] = [[norm(sh.text_frame.text)[:500] for sh in sl.shapes if sh.has_text_frame and norm(sh.text_frame.text)]
                              for sl in pptx.Presentation(path).slides][:100]
        elif k == "csv":
            import csv
            with open(path, encoding="utf-8-sig", errors="replace", newline="") as f:
                dialect = "excel-tab" if path.lower().endswith(".tsv") else "excel"
                item["rows"] = [[c[:100] for c in r[:30]] for _, r in zip(range(300), csv.reader(f, dialect))]
        elif k == "text":
            with open(path, encoding="utf-8", errors="replace") as f:
                item["text"] = f.read(20000)
        else:
            item["note"] = "cant_open_yet"  # pictures need a model that sees images; other kinds are listed only
        out.append(item)
    return {"files": out}


def op_count(files: list) -> dict:
    """For a folder chip: each file's type and, for PDFs, its pages (a locked or broken PDF counts as 0)."""
    out = []
    for path in files:
        try:
            k = any_kind(path)
        except Refused:
            k = "other"
        pages = 0
        if k == "pdf":
            try:
                pages = len(pdf_reader(path).pages)
            except Exception:  # noqa: BLE001 — a chip never fails because of one odd file
                pages = 0
        out.append({"name": os.path.basename(path), "type": k, "pages": pages})
    return {"files": out}


def op_merge(files: list, out_dir: str) -> list:
    if len(files) < 2:
        raise Refused("merge_one")
    kinds = {kind_of(p) for p in files}
    if len(kinds) != 1:
        raise Refused("merge_mixed")
    k = kinds.pop()
    path = out_path(out_dir, files[0], "merged", k)
    if k == "pdf":
        readers = [pdf_reader(p) for p in files]
        pages = [(r, i) for r in readers for i in range(len(r.pages))]
        if len(pages) > MAX_PAGES:
            raise Refused("too_many_pages", str(len(pages)))
        pdf_write(pages, path)
        want = [t for p in files for t in pdf_texts(p)]
        return [(path, check_pdf_pages(path, want))]
    import docx
    docs = [docx.Document(p) for p in files]
    for p, d in zip(files, docs):
        bad = docx_unsupported(d)
        if bad:
            raise Refused("cant_copy", os.path.basename(p)[:60] + ": " + ", ".join(bad))
    dst = docs[0]
    for d in docs[1:]:
        dst.element.body.find(W + "sectPr").addprevious(page_break()) if dst.element.body.find(W + "sectPr") is not None else dst.element.body.append(page_break())
        copy_into(dst, d, body_elements(d))
    dst.save(path)
    want = [t for d in [docx.Document(p) for p in files] for t in body_texts(d)]
    got = body_texts(docx.Document(path))
    return [(path, [] if got == want else [f"merged text differs ({len(got)} parts, {len(want)} wanted)"])]


def op_split(files: list, out_dir: str, parts) -> list:
    if len(files) != 1:
        raise Refused("split_one")
    src = files[0]
    k = kind_of(src)
    if k == "pdf":
        r = pdf_reader(src)
        n = len(r.pages)
        groups = [[i] for i in range(n)] if not parts else [page_list(g if isinstance(g, list) else [g], n) for g in parts]
        if len(groups) > 200:
            raise Refused("too_many_parts", str(len(groups)))
        texts = pdf_texts(src)
        made = []
        for gi, g in enumerate(groups):
            path = out_path(out_dir, src, f"part {gi + 1}", "pdf")
            pdf_write([(r, i) for i in g], path)
            made.append((path, check_pdf_pages(path, [texts[i] for i in g])))
        return made
    import docx
    d = docx.Document(src)
    bad = docx_unsupported(d)
    if bad:
        raise Refused("cant_copy", ", ".join(bad))
    els = body_elements(d)
    starts = [i for i, el in enumerate(els) if el.tag == W + "p" and any(s.get(W + "val") in ("Heading1", "heading1", "Heading 1") for s in el.iter(W + "pStyle"))]
    if not starts:
        raise Refused("no_headings")
    if starts[0] != 0:
        starts = [0] + starts
    bounds = list(zip(starts, starts[1:] + [len(els)]))
    if len(bounds) > 200:
        raise Refused("too_many_parts", str(len(bounds)))
    made = []
    for gi, (a, b) in enumerate(bounds):
        part = docx.Document(src)  # the original as the base: its page setup, header, footer, styles
        for el in body_elements(part)[:a] + body_elements(part)[b:]:
            el.getparent().remove(el)
        path = out_path(out_dir, src, f"part {gi + 1}", "docx")
        part.save(path)
        want = [t for t in body_texts_of(els[a:b])]
        got = body_texts(docx.Document(path))
        made.append((path, [] if got == want else [f"part {gi + 1} text differs"]))
    return made


def body_texts_of(els: list) -> list:
    out = []
    for el in els:
        t = norm("".join(x.text or "" for x in el.iter(W + "t")))
        if t:
            out.append(t)
    return out


def op_pages(files: list, out_dir: str, keep, turn) -> list:
    if len(files) != 1 or kind_of(files[0]) != "pdf":
        raise Refused("pages_pdf_only")
    src = files[0]
    r = pdf_reader(src)
    n = len(r.pages)
    order = page_list(keep, n) if keep else list(range(n))
    turns = {}
    for k, v in (turn or {}).items():
        if not str(k).isdigit() or int(k) not in range(1, n + 1) or v not in (90, 180, 270, -90):
            raise Refused("turn", f"{str(k)[:10]}:{str(v)[:10]}")
        for pos, idx in enumerate(order):
            if idx == int(k) - 1:
                turns[pos] = v
    path = out_path(out_dir, src, "edited", "pdf")
    pdf_write([(r, i) for i in order], path, turns)
    texts = pdf_texts(src)
    bad = check_pdf_pages(path, [texts[i] for i in order])
    import pypdf
    made = pypdf.PdfReader(path)
    for pos, v in turns.items():
        if (made.pages[pos].rotation - r.pages[order[pos]].rotation) % 360 != v % 360:
            bad.append(f"page {pos + 1} not turned")
    return [(path, bad)]


def op_fill(files: list, out_dir: str, values, browser: str = "") -> list:
    if len(files) != 1 or not isinstance(values, dict) or not values:
        raise Refused("fill_what")
    values = {str(k): ("" if v is None else str(v))[:2000] for k, v in values.items()}
    src = files[0]
    k = kind_of(src)
    if k == "pdf":
        import pypdf
        from pypdf.generic import NameObject, BooleanObject
        fields = pdf_fields(src)
        if not fields:
            raise Refused("no_fields")
        unknown = [x for x in values if x not in fields]
        if unknown:
            raise Refused("unknown_fields", "; ".join(unknown[:10]) + " | known: " + "; ".join(list(fields)[:40]))
        r = pdf_reader(src)
        w = pypdf.PdfWriter(clone_from=r)
        drawn = {k2: v for k2, v in values.items() if fields[k2]["type"] != "box" and not latin_ok(v)}
        typed = {k2: v for k2, v in values.items() if fields[k2]["type"] != "box" and k2 not in drawn}
        for page in w.pages:
            if typed:
                w.update_page_form_field_values(page, typed, auto_regenerate=False)
        for page in w.pages:
            for a in page.get("/Annots") or []:
                a = a.get_object()
                name = a.get("/T")
                if name in values and fields.get(str(name), {}).get("type") == "box":
                    on = [x for x in (a.get("/AP", {}).get("/N", {}) or {}).keys() if x != "/Off"]
                    state = on[0] if on and values[str(name)].strip().lower() in ("1", "yes", "true", "on", "x", "✓", "نعم") else "/Off"
                    a[NameObject("/V")] = NameObject(state)
                    a[NameObject("/AS")] = NameObject(state)
        if "/AcroForm" in w._root_object:
            w._root_object["/AcroForm"][NameObject("/NeedAppearances")] = BooleanObject(True)  # readers redraw the boxes
        if drawn:
            if not browser:
                raise Refused("pdf_engine")
            import shutil
            import tempfile
            work = tempfile.mkdtemp(prefix="sa_fill_")  # nothing extra ever appears in Ali's folder
            try:
                draw_values(w, drawn, browser, work)
            finally:
                shutil.rmtree(work, ignore_errors=True)
        path = out_path(out_dir, src, "filled", "pdf")
        with open(path, "wb") as f:
            w.write(f)
        got = pdf_fields(path)
        bad = []
        for k2, v in values.items():
            g = got.get(k2, {}).get("value", "")
            if k2 in drawn:
                # printed on the page: the page's own text must hold every word of it, and the field must be gone
                if k2 in got:
                    bad.append(f"field {k2!r} still there")
                import pages
                miss = pages.missing_words([v], pdf_texts(path))  # Arabic is read back right to left too
                if miss:
                    bad.append(f"{k2!r} not printed on the page: {', '.join(miss[:3])}")
            elif fields[k2]["type"] == "box":
                if (g not in ("", "/Off")) != (v.strip().lower() in ("1", "yes", "true", "on", "x", "✓", "نعم")):
                    bad.append(f"box {k2!r} not set")
            elif g != v:
                bad.append(f"field {k2!r} reads {g[:30]!r}")
        if len(pdf_texts(path)) != len(r.pages):
            bad.append("pages changed")
        return [(path, bad)]
    import docx
    d = docx.Document(src)
    have = blanks(src)
    if not have:
        raise Refused("no_blanks")
    unknown = [x for x in values if x not in have]
    if unknown:
        raise Refused("unknown_fields", "; ".join(unknown[:10]) + " | known: " + "; ".join(have[:40]))
    want = []
    for p in all_paragraphs(d):
        text = p.text
        pairs = list(dict.fromkeys(blank_pairs(text, values)))  # the same blank twice is one pair
        want.append(norm(replace_text(text, pairs)[0]))
        if pairs:
            replace_in_paragraph(p, pairs)
    path = out_path(out_dir, src, "filled", "docx")
    d.save(path)
    got = [norm(p.text) for p in all_paragraphs(docx.Document(path))]
    bad = [] if got == want else [f"text differs after filling ({sum(a != b for a, b in zip(got, want))} paragraphs)"]
    left = [x for x in blanks(path) if x in values]
    if left:
        bad.append("still blank: " + ", ".join(left[:5]))
    return [(path, bad)]


def op_replace(files: list, out_dir: str, pairs) -> tuple:
    if len(files) != 1:
        raise Refused("replace_one")
    if kind_of(files[0]) != "docx":
        raise Refused("pdf_text")  # a PDF's words can't be changed safely: the AI makes a new PDF instead
    if not isinstance(pairs, list) or not pairs or len(pairs) > 200:
        raise Refused("replace_what")
    clean = []
    for x in pairs:
        if not (isinstance(x, list) and len(x) == 2 and all(isinstance(v, str) for v in x)) or not x[0] or "\n" in x[0]:
            raise Refused("replace_what", str(x)[:60])
        clean.append((x[0], x[1]))
    if len({o for o, _ in clean}) != len(clean):
        raise Refused("replace_what", "the same old text twice")
    import docx
    src = files[0]
    d = docx.Document(src)
    counts = [0] * len(clean)
    want = []
    for p in all_paragraphs(d):
        want.append(norm(replace_text(p.text, clean)[0]))
        c = replace_in_paragraph(p, clean)
        counts = [a + b for a, b in zip(counts, c)]
    missing = [old for (old, _), c in zip(clean, counts) if c == 0]
    if missing:
        raise Refused("not_found", "; ".join(m[:40] for m in missing[:10]))
    path = out_path(out_dir, src, "edited", "docx")
    d.save(path)
    got = [norm(p.text) for p in all_paragraphs(docx.Document(path))]
    bad = [] if got == want else [f"text differs after the change ({sum(a != b for a, b in zip(got, want))} paragraphs)"]
    return [(path, bad)], counts


def run(spec: dict, out_dir: str, office: str | None = None, browser: str = "") -> dict:
    """Never raises: a refusal comes back as {"ok": false, "refused": code, "detail": …}."""
    try:
        if not isinstance(spec, dict) or spec.get("op") not in OPS:
            raise Refused("op", str((spec or {}).get("op") if isinstance(spec, dict) else "")[:20])
        files = spec.get("files")
        if not isinstance(files, list) or not files or len(files) > MAX_FILES or not all(isinstance(f, str) for f in files):
            raise Refused("files")
        op = spec["op"]
        if op == "count":
            return {"ok": True, "op": op, **op_count(files)}
        for f in files:
            if (any_kind(f) if op == "read" else kind_of(f)) == "pdf":
                pdf_reader(f)  # a locked PDF is refused as "locked" before any job opens it
        before = {f: sha(f) for f in files}
        counts = None
        if op == "read":
            return {"ok": True, "op": op, **op_read(files)}
        if op == "merge":
            made = op_merge(files, out_dir)
        elif op == "split":
            made = op_split(files, out_dir, spec.get("parts"))
        elif op == "pages":
            made = op_pages(files, out_dir, spec.get("keep"), spec.get("turn"))
        elif op == "fill":
            made = op_fill(files, out_dir, spec.get("values"), browser)
        else:
            made, counts = op_replace(files, out_dir, spec.get("pairs"))
        untouched = all(sha(f) == h for f, h in before.items())
        problems = [p for _, bad in made for p in bad] + ([] if untouched else ["the original changed"])
        out = []
        for path, bad in made:
            item = {"name": os.path.basename(path), "path": path, "size": os.path.getsize(path), "type": path.rsplit(".", 1)[-1], "problems": bad}
            try:
                if item["type"] == "pdf":
                    import pages
                    look = pages.check(path, pdf_texts(path))
                    item.update(pages=look["pages"], pictures=look["pictures"])
                elif office:
                    import office_pages
                    look = office_pages.check_docx(office, path)
                    item.update(pages=look["pages"], pictures=look["pictures"])
                else:
                    item["office"] = "office_missing"
            except Exception as ex:  # noqa: BLE001 — no pictures is never a reason to lose the file
                import traceback
                traceback.print_exc(file=sys.stderr)  # for the developer; the app reads only stdout
                item["office"] = getattr(ex, "args", ["office_failed"])[0] if item["type"] == "docx" else ""
            out.append(item)
        if problems:
            for it in out:  # a wrong result is never left behind for Ali to open by mistake
                try:
                    os.remove(it["path"])
                except OSError:
                    pass
            return {"ok": False, "refused": "check_failed", "detail": "; ".join(problems[:5]), "original_unchanged": untouched}
        info = {}
        if op == "fill":
            names = list(pdf_fields(files[0])) if kind_of(files[0]) == "pdf" else blanks(files[0])
            vals = spec.get("values") or {}
            info = {"filled": [n for n in names if n in vals], "left_empty": [n for n in names if n not in vals]}
        if op in ("merge", "split", "pages"):
            info = {"from": [{"name": os.path.basename(f), "pages": len(pdf_reader(f).pages) if kind_of(f) == "pdf" else 0} for f in files]}
        return {"ok": True, "op": op, "made": out, "counts": counts, "original_unchanged": untouched, **info}
    except Refused as r:
        return {"ok": False, "refused": r.code, "detail": r.detail}
    except Exception as ex:  # noqa: BLE001 — a library can fail on odd input: say so, never crash
        return {"ok": False, "refused": "failed", "detail": type(ex).__name__ + ": " + str(ex)[:200]}


def main() -> None:
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    office = next((a.split("=", 1)[1] for a in sys.argv[1:] if a.startswith("--office=")), None)
    browser = next((a.split("=", 1)[1] for a in sys.argv[1:] if a.startswith("--browser=")), "")
    try:
        spec = json.loads(sys.stdin.read())
    except ValueError:
        print(json.dumps({"ok": False, "refused": "bad_spec"}))
        return
    print(json.dumps(run(spec, args[0], office, browser), ensure_ascii=False))


if __name__ == "__main__":
    main()
