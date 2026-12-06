"""DOC-U2 + DOC-U3 (Ali's ticks 2026-12-06): like Claude, every made page is turned into a picture and
checked before Ali sees the file.

Code checks (pypdfium2: PDFium, BSD-3 / Apache-2.0):
  * missing  — every word and number the AI wrote must be in the file's text. Text that is cut off at the
               page edge is dropped by the engine, so this also catches cut-off tables and lines.
  * edge     — no letter may touch the outer 3 mm of the page.
  * empty    — no page without text or pictures.
Lines are rebuilt from where each letter sits on the page, then read both ways (Arabic right to left,
English and numbers left to right); numbers must match exactly.
Small pictures of the first pages go on the file card; the AI can look at them too when its model can
see images (to be measured on the PX13).
"""
from __future__ import annotations

import base64
import io
import re
import unicodedata

EDGE_PT = 3 / 25.4 * 72          # 3 mm in PDF points
MAX_PAGES = 200
MAX_PICTURES = 4
PICTURE_WIDTH = 200
BIDI = re.compile("[‎‏‪-‮⁦-⁩؜ـ﻿­]")
EAST = str.maketrans("٠١٢٣٤٥٦٧٨٩۰۱۲۳۴۵۶۷۸۹٫٬", "01234567890123456789.,")
NUM = re.compile(r"\d[\d.,]*\d|\d")
SCRIPT = re.compile(r"[\u0600-\u06ff\u0750-\u077f\ufb50-\ufdff\ufe70-\ufeff]+|[^\u0600-\u06ff\u0750-\u077f\ufb50-\ufdff\ufe70-\ufeff]+")


def norm(s: str, lower: bool = True) -> str:
    s = BIDI.sub("", unicodedata.normalize("NFKC", str(s)).translate(EAST))
    return s.lower() if lower else s


def letters(s: str) -> str:
    """Letters and digits only (no spaces, no punctuation): what must survive into the file."""
    return "".join(ch for ch in s if ch.isalnum())


def tokens(texts) -> list:
    """(what is compared, the word as written) for every word of the spec."""
    out = []
    for t in texts:
        for w in norm(t, lower=False).split():
            core = letters(w)
            if core:
                out.append((core.lower(), w.strip(".,:;()[]«»\"'")))
    return out


def page_lines(tp) -> tuple[list, int]:
    """Every letter with its place on the page → lines (top to bottom), each read left→right.
    PDF readers can return the pieces of an Arabic word out of order; positions never lie. Letters
    are grouped by their baseline (the line they sit on), which is the same for tall and short letters."""
    import ctypes
    import pypdfium2.raw as pdfium_c
    chars = []
    x, y = ctypes.c_double(), ctypes.c_double()
    box = pdfium_c.FS_RECTF()
    for i in range(tp.count_chars()):
        ch = tp.get_text_range(i, 1)
        if not ch.strip():
            continue  # the reader's own spaces sit in wrong places inside Arabic: gaps decide instead
        pdfium_c.FPDFText_GetCharOrigin(tp.raw, i, x, y)
        size = max(pdfium_c.FPDFText_GetFontSize(tp.raw, i), 1.0)
        pdfium_c.FPDFText_GetLooseCharBox(tp.raw, i, box)  # the letter's full width: letters of a word touch
        chars.append((ch, y.value, size, (box.left + box.right) / 2, box.left, box.right))
    lines: list = []
    for ch in sorted(chars, key=lambda c: -c[1]):
        if lines and abs(lines[-1][0] - ch[1]) < max(ch[2], lines[-1][2]) * 0.3:
            lines[-1][1].append(ch)
        else:
            lines.append([ch[1], [ch], ch[2]])
    out = []
    for ln in lines:
        text, last = "", None
        for c in sorted(ln[1], key=lambda c: c[3]):
            if last is not None and c[4] - last[5] > min(c[2], last[2]) * 0.1:
                text += " "  # a gap: a space between words, or between table cells
            text += c[0]
            last = c
        out.append(text)
    return out, len(chars)


LONG = 12  # only a word this long can be broken over two lines by the page (overflow-wrap)


def missing_words(expected: list, found_lines: list) -> list:
    """Words of the spec not in the file, compared as WHOLE words on each line, read both ways (right
    to left finds Arabic words, left to right English words and numbers). Two letters swapped by a
    ligature still match (same letters). Only long words are also looked for across line breaks."""
    words, bag, nums = set(), set(), set()
    for ln in found_lines:
        nums.update(NUM.findall(norm(ln)))
        parts = []
        for w in norm(ln).split():
            # where Arabic meets Latin letters or digits there may be no gap: split there too
            parts += [p for p in SCRIPT.findall(letters(w)) if p]
        # one word, or two neighbours: an Arabic letter that never joins (ا د ر و) can leave a gap
        # inside a word that looks like a space
        for core in parts + [a + b for a, b in zip(parts, parts[1:])]:
            words.update((core, core[::-1]))
            bag.add("".join(sorted(core)))
    joined = letters(norm("\n".join(found_lines)))
    joined_rev = letters(norm("\n".join(ln[::-1] for ln in found_lines)))
    miss, seen = [], set()
    for w, shown in tokens(expected):
        if w in seen:
            continue
        seen.add(w)
        n = norm(shown)
        if NUM.fullmatch(n):
            # a number must be there whole and exactly as written (100.00 is not inside 2,100.00)
            if n not in nums:
                miss.append(shown)
            continue
        if w in words or "".join(sorted(w)) in bag:
            continue
        if len(w) >= LONG and (w in joined or w in joined_rev):
            continue
        miss.append(shown or w)
    return miss


def check(pdf_path: str, expected: list, pictures: int = MAX_PICTURES) -> dict:
    import pypdfium2 as pdfium
    doc = pdfium.PdfDocument(pdf_path)
    try:
        n = len(doc)
        problems, all_lines, pics = [], [], []
        for i in range(min(n, MAX_PAGES)):
            page = doc[i]
            w, h = page.get_size()
            tp = page.get_textpage()
            lines, nchars = page_lines(tp)
            all_lines += lines
            ink = sum(1 for _ in page.get_objects(max_depth=1))
            if nchars == 0 and ink == 0:
                problems.append({"page": i + 1, "what": "empty", "detail": ""})
            near = 0
            for c in range(tp.count_chars()):
                if not tp.get_text_range(c, 1).strip():
                    continue
                l, b, r, t = tp.get_charbox(c)
                if l < EDGE_PT or r > w - EDGE_PT or b < EDGE_PT or t > h - EDGE_PT:
                    near += 1
            if near:
                problems.append({"page": i + 1, "what": "edge", "detail": f"{near} letters at the page edge"})
            if i < pictures:
                img = page.render(scale=PICTURE_WIDTH / w).to_pil()
                buf = io.BytesIO()
                img.convert("RGB").save(buf, "JPEG", quality=70)
                pics.append("data:image/jpeg;base64," + base64.b64encode(buf.getvalue()).decode())
        for m in missing_words(expected, all_lines)[:30]:
            problems.append({"page": 0, "what": "missing", "detail": m})
        return {"pages": n, "pictures": pics, "problems": problems,
                "checked": ["words", "numbers", "edges", "empty pages"]}
    finally:
        doc.close()
