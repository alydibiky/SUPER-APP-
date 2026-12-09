"""PDF notes (Ali's picks R5 + N5, 2026-12-07): a note belongs to its SENTENCE, sits beside it in a margin that grows so
it never covers the text, comes back in the same place when the PDF is opened again, and is saved into a NEW copy of
the PDF (the original is never changed).

  page_layout(pdf)            → per page: size, reading-order text, sentences with their boxes on the page
  split_sentences(text)       → (start, end) of every sentence (Arabic and English, numbers like 9.8 kept whole)
  make_anchor / find_anchor   → how a note remembers its sentence, and finds it again (same file, or a changed copy)
  load_notes / save_notes     → the notes file, keyed by the original PDF's SHA-256, written safely (old copy kept)
  save_version(pdf, notes)    → "<name> (notes).pdf": each page with notes made wider, the notes printed neatly in
                                the new margin beside their sentence, the sentences highlighted; checked after writing

Exact things are code: which sentence, where it is, where the card goes (notes_layout.js, shared with the screen).
Reuses library.pdf_page_text (letters in reading order, Arabic right to left) and files/pdf_html.print_pdf (Arabic
printed by the browser engine). Libraries: pypdfium2 (Apache-2.0 / BSD-3), pypdf (BSD-3).
"""
from __future__ import annotations

import datetime
import difflib
import hashlib
import html
import functools
import json
import os
import re
import shutil
import sys
import tempfile
import unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "library"))
sys.path.insert(0, os.path.join(HERE, "..", "files"))

ENDS = ".!?؟…"
ABBR = {"e.g", "i.e", "no", "fig", "vs", "mr", "mrs", "dr", "eng", "approx", "ref", "sec", "pp", "p", "etc", "max", "min"}
BULLET = re.compile(r"^\s*[•●▪◦\-–—*]\s+")                                      # always a list item
NUMBERED = re.compile(r"^\s*\(?(?:\d{1,3}|[a-zA-Z]|[٠-٩]{1,3})[.)]\s+")             # "1." "a)": only after an ended line
CLOSERS = "\"'”’»)]}"
MARGIN = 220          # points added beside a page that has notes ("given space")
CONTEXT = 32          # letters kept before and after a sentence to find it again
NOTES_V = 1
BOXES_KEY = "/SuperAppOwnBoxes"  # in a saved copy: each widened page's own area, so the notes beside it are not read as page text


# ---------------------------------------------------------------- sentences
def _line_spans(text: str) -> list:
    out, s = [], 0
    for ln in text.split("\n"):
        out.append((s, s + len(ln)))
        s += len(ln) + 1
    return out


def _marker(line: str):
    """A list marker at the start of a line as (kind, value): "3." → (0, 3), "٣)" → (0, 3), "b)" → (1, 2); else None."""
    m = NUMBERED.match(line)
    if not m:
        return None
    tok = m.group(0).strip().strip("().")
    if tok.isdigit():
        return (0, int(unicodedata.normalize("NFKC", tok)) if tok.isascii() else int("".join(str("٠١٢٣٤٥٦٧٨٩".index(c)) if c in "٠١٢٣٤٥٦٧٨٩" else c for c in tok)))
    return (1, ord(tok.lower()) - 96)


def split_sentences(text: str, breaks: set | None = None) -> list:
    """Every sentence as (start, end) into text, in reading order, without the spaces around it.
    A sentence ends at . ! ? ؟ … followed by a space, line break or the end (also after a closing quote or bracket),
    except inside a number (9.8, 1.200) and after a short abbreviation (e.g., No. 5, Fig. 3). A line that starts with a
    bullet or "1." starts a new sentence; so does the line after a short line without an end mark (a heading, a list
    item, the last line of a paragraph). breaks: places where a new block starts on the page (found by page_layout
    from the gaps between lines and the letters' height), which text alone can't show."""
    n = len(text)
    lines = _line_spans(text)
    lens = sorted(e - s for s, e in lines if text[s:e].strip())
    full = lens[int(0.8 * (len(lens) - 1))] if lens else 0
    cuts = set(breaks or ())
    last = None  # the number or letter of the last list item ("2." → (0, 2))
    for li, (s, e) in enumerate(lines):
        body = text[s:e]
        mk = _marker(body)
        if li and BULLET.match(body):
            cuts.add(s)
        elif mk:
            prev = text[lines[li - 1][0]:lines[li - 1][1]].rstrip() if li else ""
            # "t." at the start of a line is often a unit wrapped from the line before (22.0 / t.), not a list item;
            # it is one after an ended or short line, or when it is the NEXT number/letter after the last item (2. → 3.)
            if (not prev or prev[-1] in ENDS + ":;؛" + CLOSERS or (full and len(prev) < 0.6 * full)
                    or (last and last[0] == mk[0] and mk[1] == last[1] + 1)):
                cuts.add(s)
                last = mk
        if li + 1 < len(lines) and body.strip():
            st = body.rstrip()
            short = full and len(st) < 0.6 * full
            nxt = text[lines[li + 1][0]:lines[li + 1][1]]
            if short and st[-1:] not in ",،;؛:-–" and nxt.strip():
                cuts.add(lines[li + 1][0])
    for i, c in enumerate(text):
        if c not in ENDS:
            continue
        j = i + 1
        while j < n and text[j] in CLOSERS:
            j += 1
        if j < n and not text[j].isspace():
            continue  # 9.8 / www.x / "a.b"
        ls = text.rfind("\n", 0, i) + 1
        if c == "." and (ls == 0 or ls in cuts) and text[i + 1:i + 2] in " \t" and NUMBERED.match(text[ls:i + 2]):
            continue  # the "1." that starts a list item (not "t." wrapped from the line before)
        if c == ".":
            k = i
            while k > 0 and (text[k - 1].isalpha() or text[k - 1] == "."):
                k -= 1
            word = text[k:i].lower()
            if word in ABBR and j < n:
                continue
        cuts.add(j)
    cuts = sorted(x for x in cuts if 0 < x < n)
    out, s = [], 0
    for x in cuts + [n]:
        a, b = s, x
        while a < b and text[a].isspace():
            a += 1
        while b > a and text[b - 1].isspace():
            b -= 1
        if b > a and any(ch.isalnum() for ch in text[a:b]):
            out.append((a, b))
        s = x
    return out


# ---------------------------------------------------------------- pages
def block_starts(text: str, boxes: list, sizes: list | None = None) -> set:
    """Where a new block (paragraph, heading, list item) starts: the line after a gap clearly bigger than the usual
    distance between lines, or a line in a clearly bigger or smaller font than the line before (a heading).
    sizes: each letter's font size from the PDF. Without it the letters' heights are used, which is weaker: a short
    line like "steel mats." has no tall letters, so its letters look smaller than the line before."""
    rows = []
    for s, e in _line_spans(text):
        ks = [k for k in range(s, e) if boxes[k] and not text[k].isspace() and boxes[k][3] > boxes[k][1]]
        if ks:
            bs = [boxes[k] for k in ks]
            hs = sorted((sizes[k] if sizes and sizes[k] else b[3] - b[1]) for k, b in zip(ks, bs))
            tops = sorted(b[3] for b in bs)
            rows.append((s, tops[len(tops) // 2], min(b[1] for b in bs), hs[len(hs) // 2]))
    if len(rows) < 2:
        return set()
    pitches = sorted(rows[i][1] - rows[i + 1][1] for i in range(len(rows) - 1) if rows[i][1] - rows[i + 1][1] > 0)
    if not pitches:
        return set()
    usual = pitches[len(pitches) // 3]
    out = set()
    for i in range(1, len(rows)):
        pitch = rows[i - 1][1] - rows[i][1]
        h0, h1 = rows[i - 1][3], rows[i][3]
        if pitch <= 0 or pitch > 1.15 * usual or max(h0, h1) > 1.18 * min(h0, h1):
            out.add(rows[i][0])
    return out


def _char_count(pdf_path: str, pi: int) -> int:
    return _own_counts(pdf_path, pi)["chars"]


def _own_counts(pdf_path: str, pi: int) -> dict:
    """{"chars": PDFium letters, "objs": top-level drawings} of a page before anything is added to it."""
    import pypdfium2 as pdfium
    import pypdfium2.raw as pr
    doc = pdfium.PdfDocument(pdf_path)
    try:
        pg = doc[pi]
        return {"chars": pg.get_textpage().count_chars(), "objs": pr.FPDFPage_CountObjects(pg.raw)}
    finally:
        doc.close()


def _added_letters(tp, objs: int) -> list:
    """For each PDFium letter of the page: True when it comes from a drawing added after the page's first `objs`
    top-level drawings (our notes margin and mark layers are always added last, each as its own form). A letter
    PDFium makes up (a space or line break, no drawing of its own) goes with the letter before it."""
    import ctypes
    import pypdfium2.raw as pr
    page = tp.page.raw
    ours = set()

    def walk(obj):
        if pr.FPDFPageObj_GetType(obj) == pr.FPDF_PAGEOBJ_FORM:
            for j in range(pr.FPDFFormObj_CountObjects(obj)):
                walk(pr.FPDFFormObj_GetObject(obj, j))
        else:
            ours.add(ctypes.cast(obj, ctypes.c_void_p).value)
    for i in range(objs, pr.FPDFPage_CountObjects(page)):
        walk(pr.FPDFPage_GetObject(page, i))
    out, last = [], False
    for i in range(tp.count_chars()):
        o = pr.FPDFText_GetTextObject(tp.raw, i)
        v = ctypes.cast(o, ctypes.c_void_p).value if o else None
        last = (v in ours) if v else last
        out.append(last)
    return out


def _own_textpage(page, own: dict | None):
    """(textpage, letters to leave out) for reading a page's OWN text. In a copy we made (own has "objs"), the drawings
    we added (notes margin, mark layers: always the last ones) are taken off this loaded page first, in memory only:
    PDFium then reads exactly the original page, in the original order. Sorting letters by drawing was not enough:
    with our layers present PDFium handed over a sideways (turned) page's own letters in another order."""
    if own and "objs" in own:
        import pypdfium2.raw as pr
        k = int(own["objs"])
        for i in reversed(range(k, pr.FPDFPage_CountObjects(page.raw))):
            o = pr.FPDFPage_GetObject(page.raw, i)
            if pr.FPDFPage_RemoveObject(page.raw, o):
                pr.FPDFPageObj_Destroy(o)
        return page.get_textpage(), None
    tp = page.get_textpage()
    return tp, (_skip(tp, own) if own else None)


def _skip(tp, own: dict, margin: bool = False) -> set:
    """PDFium places the shared reader leaves out of a page of a saved copy. margin=False skips what we added (the
    page's own text); margin=True skips the page's own letters (only the notes).
    A copy stores own["objs"] (the page's top-level drawings before we added any): each letter is then sorted by the
    drawing it comes from. PDFium does NOT always hand over the page's own letters first: a typed Arabic mark on a
    page turned 270° came out in the middle of the page's own text. Older copies only have own["chars"]: the first
    that many letters are the page's own. By place on the page was tried first: PDFium gives some Arabic letters drawn
    inside a form the place they have in the form, not on the page."""
    n = tp.count_chars()
    if "objs" in own:
        added = _added_letters(tp, int(own["objs"]))
        return {i for i in range(n) if added[i] != margin}
    k = int(own.get("chars", 0))
    return set(range(0, min(k, n))) if margin else set(range(k, n))


def reader(pdf_path: str):
    """One pypdf reading of a file per call of the helper (reading a big PDF's index takes ~0.4 s each time; it
    was read three times on open). Keyed by the file's size and change time, so a changed file is read again."""
    st = os.stat(pdf_path)
    return _reader(os.path.abspath(pdf_path), st.st_size, st.st_mtime_ns)


@functools.lru_cache(maxsize=4)
def _reader(path: str, size: int, mtime: int):
    from pypdf import PdfReader
    return PdfReader(path)


def _own_boxes(pdf_path: str) -> dict:
    """{page: {"box": [x0, y0, x1, y1], "chars": n}}: each page's own area and its number of PDFium letters, stored by
    save_version in a copy it made (else {})."""
    try:
        info = reader(pdf_path).metadata or {}
        return {int(k): v for k, v in json.loads(str(info.get(BOXES_KEY, "{}"))).items()}
    except Exception:
        return {}


def _upright(pdf_path: str, work: str) -> str:
    """A PDF with turned pages (/Rotate) → a copy whose pages are drawn upright as SEEN (the turn moved into the
    drawing), so every place and every reading is the page as Ali sees it; the same file when nothing is turned.
    (Saving notes turned a page in the middle and its own text then read differently: refused as page_1_text.)"""
    from pypdf import PdfWriter
    r = reader(pdf_path)
    if r.is_encrypted or all(pg.rotation % 360 == 0 for pg in r.pages):
        return pdf_path
    from pypdf import Transformation
    w = PdfWriter(clone_from=r)
    own = _own_boxes(pdf_path)
    for pi, pg in enumerate(w.pages):
        if pg.rotation % 360:
            if pi in own:  # the page's own area turns with it (else the marks on a turned copy read as page text)
                mb = pg.mediabox  # the same turn pypdf gives the drawing in transfer_rotation_to_content
                t = Transformation().translate(-float(mb.left + mb.width / 2), -float(mb.bottom + mb.height / 2)).rotate(-pg.rotation)
                c1, c2 = t.apply_on(mb.lower_left), t.apply_on(mb.upper_right)
                t = t.translate(-min(c1[0], c2[0]), -min(c1[1], c2[1]))
                x0, y0, x1, y1 = own[pi]["box"]
                (a0, b0), (a1, b1) = t.apply_on((x0, y0)), t.apply_on((x1, y1))
                own[pi] = {**own[pi], "box": [min(a0, a1), min(b0, b1), max(a0, a1), max(b0, b1)]}
            pg.transfer_rotation_to_content()
    if own:
        w.add_metadata({BOXES_KEY: json.dumps({str(k): v for k, v in sorted(own.items())})})
    out = os.path.join(work, "upright.pdf")
    with open(out, "wb") as f:
        w.write(f)
    return out


def page_layout(pdf_path: str, want=None) -> list:
    """Each page as SEEN (a turned page is read upright). See _page_layout. want = the page numbers (0 = first) to
    read; the others are None (a large PDF opens with only the pages on screen read, Task 12)."""
    work = tempfile.mkdtemp(prefix="pdfup_")
    try:
        return _page_layout(_upright(pdf_path, work), want)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _page_layout(pdf_path: str, want=None) -> list:
    """Each page: {"w", "h", "text", "rtl", "sentences": [{"start", "end", "text", "rects": [[x0, top, x1, bottom], …]}]}
    in PDF points, top-left origin (what the screen and the margin use). One rect per line the sentence covers."""
    import pypdfium2 as pdfium
    from library import pdf_page_text, _arabic_letter
    own = _own_boxes(pdf_path)  # a copy with notes: read only each page's own area, not the notes in its margin
    doc = pdfium.PdfDocument(pdf_path)
    pages = []
    try:
        for pi in range(len(doc)):
            if want is not None and pi not in want:
                pages.append(None)  # not read now (each page is read on its own: reading it later gives the same)
                continue
            page = doc[pi]
            w, h = page.get_size()
            tp, skip = _own_textpage(page, own.get(pi))
            text, idx = pdf_page_text(tp, skip)
            boxes = [tp.get_charbox(k, loose=False) if k >= 0 else None for k in idx]
            sizes = [round(pdfium.raw.FPDFText_GetFontSize(tp.raw, k), 1) if k >= 0 else None for k in idx]
            sents = []
            for a, b in split_sentences(text, block_starts(text, boxes, sizes)):
                rects = []
                for k in range(a, b):
                    bx = boxes[k]
                    if not bx or text[k].isspace():
                        continue
                    l, bt, r, t = bx
                    if r <= l or t <= bt:
                        continue
                    top, bot = h - t, h - bt
                    if rects and min(rects[-1][3], bot) - max(rects[-1][1], top) > 0.4 * min(rects[-1][3] - rects[-1][1], bot - top):
                        rc = rects[-1]
                        rects[-1] = [min(rc[0], l), min(rc[1], top), max(rc[2], r), max(rc[3], bot)]
                    else:
                        rects.append([l, top, r, bot])
                sents.append({"start": a, "end": b, "text": text[a:b], "rects": [[round(v, 2) for v in rc] for rc in rects]})
            ar = sum(1 for c in text if _arabic_letter(c))
            lat = sum(1 for c in text if c.isascii() and c.isalpha())
            pages.append({"w": round(w, 2), "h": round(h, 2), "text": text, "rtl": ar > lat, "sentences": sents})
            tp.close()
            page.close()
    finally:
        doc.close()
    return pages


# ---------------------------------------------------------------- anchors
def _fold(s: str) -> str:
    from library import fold
    return " ".join(fold(s).split())


def _folded_map(text: str) -> tuple:
    """text folded letter by letter (same rules as search) with, for each folded letter, its place in text."""
    from library import fold
    out, where = [], []
    last_space = True
    for i, c in enumerate(text):
        f = fold(c) if not c.isspace() else " "
        for ch in f:
            if ch.isspace():
                if last_space:
                    continue
                ch, last_space = " ", True
            else:
                last_space = False
            out.append(ch)
            where.append(i)
    return "".join(out), where


def make_anchor(pages: list, page: int, start: int, end: int) -> dict:
    t = pages[page]["text"]
    return {"page": page, "start": start, "end": end, "quote": t[start:end],
            "prefix": t[max(0, start - CONTEXT):start], "suffix": t[end:end + CONTEXT],
            "page_sha": hashlib.sha256(t.encode("utf-8")).hexdigest()[:16]}


def find_anchor(anchor: dict, pages: list) -> dict:
    """Where the note's sentence is now: {"page", "start", "end", "how"}. how = "same" (page text unchanged),
    "moved" (the exact sentence found, maybe elsewhere), "fuzzy" (found with small changes: ≥ 85 % alike), or "lost"
    (shown in a list of notes that lost their sentence; never dropped).
    Every candidate gets a score: how alike its words are (×2) + how alike the text just before and after it is
    (0–2), + 0.5 when word for word, + 0.25 on the note's own page. So when a manual repeats a sentence ("Wear a helmet."), the note stays with ITS copy: the one with the same
    neighbours. Ties go to the nearest page, then the nearest place on it."""
    p0 = anchor.get("page", 0)
    if 0 <= p0 < len(pages):
        t = pages[p0]["text"]
        if hashlib.sha256(t.encode("utf-8")).hexdigest()[:16] == anchor.get("page_sha") and t[anchor["start"]:anchor["end"]] == anchor["quote"]:
            return {"page": p0, "start": anchor["start"], "end": anchor["end"], "how": "same"}
    q = _fold(anchor["quote"])
    if not q:
        return {"page": p0, "start": 0, "end": 0, "how": "lost"}
    pre, suf = _fold(anchor.get("prefix", "")), _fold(anchor.get("suffix", ""))

    def ctx(text: str, a: int, b: int) -> float:
        # An empty prefix means "the sentence started the page" (empty suffix: "ended it"). That is weaker evidence
        # than real neighbouring words, because text added later at the end of a page changes it: worth 0.5, not 1.
        if pre:
            sa = difflib.SequenceMatcher(None, _fold(text[max(0, a - 3 * CONTEXT):a])[-len(pre):], pre).ratio()
        else:
            sa = 0.5 if not _fold(text[:a]) else 0.0
        if suf:
            sb = difflib.SequenceMatcher(None, _fold(text[b:b + 3 * CONTEXT])[:len(suf)], suf).ratio()
        else:
            sb = 0.5 if not _fold(text[b:]) else 0.0
        return sa * sa + sb * sb  # squared: a chance likeness (0.4 → 0.16) counts little, real neighbours (1 → 1) fully

    # The note's page: where it was, or, if pages were added or removed before it, the page whose text is unchanged.
    same = [p for p in range(len(pages)) if hashlib.sha256(pages[p]["text"].encode("utf-8")).hexdigest()[:16] == anchor.get("page_sha")]
    if same:
        p0 = min(same, key=lambda p: (abs(p - p0), p))
    best = None  # (score, -page distance, -place distance, page, start, end, exact)
    for p in range(len(pages)):
        text = pages[p]["text"]
        ft, where = _folded_map(text)
        old = anchor["start"] if p == p0 else 0
        home = 0.25 if p == p0 else 0.0  # a sentence edited in place stays on its page: a small head start there
        spans = set()
        for m in re.finditer(re.escape(q), ft):
            a, b = where[m.start()], where[m.start() + len(q) - 1] + 1
            spans.add((a, b))
            cand = (2.5 + ctx(text, a, b) + home, -abs(p - p0), -abs(a - old), p, a, b, True)
            best = cand if best is None or cand[:3] > best[:3] else best
        for s in pages[p]["sentences"]:
            if (s["start"], s["end"]) in spans:
                continue
            fs = _fold(s["text"])
            sm = difflib.SequenceMatcher(None, fs, q)
            if sm.real_quick_ratio() < 0.85 or sm.quick_ratio() < 0.85:
                continue
            r = sm.ratio()
            if r < 0.85:
                continue
            cand = (2.0 * r + ctx(text, s["start"], s["end"]) + home, -abs(p - p0), -abs(s["start"] - old), p, s["start"], s["end"], fs == q)
            best = cand if best is None or cand[:3] > best[:3] else best
    if best is None:
        return {"page": p0, "start": 0, "end": 0, "how": "lost"}
    return {"page": best[3], "start": best[4], "end": best[5], "how": "moved" if best[6] else "fuzzy"}


# ---------------------------------------------------------------- the notes file
def sha_file(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def notes_path(store_dir: str, sha: str) -> str:
    if not re.fullmatch(r"[0-9a-f]{64}", sha or ""):
        raise ValueError("bad file id")
    return os.path.join(store_dir, sha + ".json")


def load_notes(store_dir: str, sha: str) -> dict:
    """The notes of one PDF (by its SHA-256). A damaged file falls back to the copy kept before the last save."""
    p = notes_path(store_dir, sha)
    for cand in (p, p + ".bak"):
        try:
            with open(cand, encoding="utf-8") as f:
                d = json.load(f)
            if isinstance(d, dict) and isinstance(d.get("notes"), list):
                return d
        except (OSError, ValueError):
            continue
    return {"v": NOTES_V, "sha": sha, "notes": []}


def save_notes(store_dir: str, sha: str, data: dict) -> None:
    """Written to a temporary file first, then swapped in; the previous file is kept as .bak."""
    os.makedirs(store_dir, exist_ok=True)
    p = notes_path(store_dir, sha)
    data = {**data, "v": NOTES_V, "sha": sha, "saved": datetime.datetime.now().isoformat(timespec="seconds")}
    fd, tmp = tempfile.mkstemp(dir=store_dir, suffix=".tmp")
    with os.fdopen(fd, "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False, indent=1)
    if os.path.exists(p):
        shutil.copyfile(p, p + ".bak")
    os.replace(tmp, p)


# ---------------------------------------------------------------- saving a new copy with the notes in the margin
def out_name(src: str, out_dir: str, tag: str = "notes") -> str:
    """A new name that is not taken yet: "<name> (<tag>).pdf", then "(<tag> 2)", "(<tag> 3)"… (never overwrites)."""
    base = os.path.splitext(os.path.basename(src))[0]
    k, cand = 1, os.path.join(out_dir, f"{base} ({tag}).pdf")
    while os.path.exists(cand):
        k += 1
        cand = os.path.join(out_dir, f"{base} ({tag} {k}).pdf")
    return cand


def _strip_html(w: float, h: float, cards: list, rtl: bool) -> str:
    """One margin page: the cards at their sentence's height, placed by notes_layout.js (the same code as the screen)."""
    with open(os.path.join(HERE, "notes_layout.js"), encoding="utf-8") as f:
        js = f.read().replace("export function", "function")
    items = [{"id": c["id"], "want": c["want"], "text": c["text"], "label": c.get("label", "")} for c in cards]
    font = "../files/fonts"
    data = json.dumps(items, ensure_ascii=False).replace("</", "<\\/")
    return f"""<!DOCTYPE html><html><head><meta charset="utf-8"><style>
@font-face{{font-family:Plex;src:url("{font}/ibm-plex-sans-latin-400-normal.woff2")}}
@font-face{{font-family:PlexAr;src:url("{font}/ibm-plex-sans-arabic-arabic-400-normal.woff2")}}
@page{{size:{w}pt {h}pt;margin:0}}html,body{{margin:0}}
.m{{position:relative;width:{w}pt;height:{h}pt;background:#f3efe4;border-{'right' if rtl else 'left'}:0.8pt dashed #c9bf9f;box-sizing:border-box}}
.c{{position:absolute;{'right' if rtl else 'left'}:10pt;width:{w - 22}pt;box-sizing:border-box;background:#fff;border:0.6pt solid #e2d6ab;
border-{'right' if rtl else 'left'}:2.4pt solid #c99a1d;border-radius:4pt;padding:4pt 6pt;font:8.5pt/1.35 Plex,PlexAr,sans-serif;color:#2b2a22;
unicode-bidi:plaintext;white-space:pre-wrap;overflow-wrap:anywhere}}
.c small{{display:block;color:#7a6f4f;font-size:6.5pt}}
.l{{position:absolute;{'right' if rtl else 'left'}:0;width:10pt;border-top:0.6pt dashed #c99a1d}}
</style></head><body><div class="m" id="m"></div><script>{js}
const items={data};const m=document.getElementById("m");const H={h};
for(const it of items){{const c=document.createElement("div");c.className="c";c.dataset.id=it.id;
const s=document.createElement("small");s.textContent=it.label;c.appendChild(s);c.appendChild(document.createTextNode(it.text));m.appendChild(c);it.el=c;}}
let placed;for(let fs=8.5;fs>=6;fs-=0.5){{for(const it of items)it.el.style.fontSize=fs+"pt";
placed=layOut(items.map(it=>({{id:it.id,want:it.want,height:it.el.getBoundingClientRect().height*0.75}})),H,6);if(placed.extra<=0)break;}}
for(const p of placed.cards){{const it=items.find(x=>x.id===p.id);it.el.style.top=p.top+"pt";
const l=document.createElement("div");l.className="l";l.style.top=(Math.min(it.want,H-1)+5)+"pt";m.appendChild(l);}}
</script></body></html>"""


def save_version(src: str, notes: list, out_dir: str, browser: str, pages: list | None = None) -> dict:
    """A NEW PDF with the notes: every page that has notes gets MARGIN points more room (on the right, or the left for an
    Arabic page), the notes printed there beside their sentence, and the sentence highlighted. The original is
    checked by SHA-256 before and after; the new copy is read back: the same page count, each page's own text still
    there, every note's words printed on its page. A copy that fails the check is deleted."""
    before = sha_file(src)
    original = src
    os.makedirs(out_dir, exist_ok=True)
    up_dir = tempfile.mkdtemp(prefix="pdfup_", dir=out_dir)
    try:
        src = _upright(src, up_dir)  # turned pages are saved upright, exactly as they are seen
        return _save_version(original, src, before, notes, out_dir, browser, pages)
    finally:
        shutil.rmtree(up_dir, ignore_errors=True)


def _save_version(original: str, src: str, before: str, notes: list, out_dir: str, browser: str, pages) -> dict:
    from pypdf import PdfReader, PdfWriter
    from pypdf.annotations import Highlight
    from pypdf.generic import ArrayObject, FloatObject
    from pdf_html import print_pdf
    pages = pages or _page_layout(src)
    by_page: dict = {}
    lost = []
    for nt in notes:
        where = find_anchor(nt["anchor"], pages)
        if where["how"] == "lost":
            lost.append(nt["id"])
            continue
        by_page.setdefault(where["page"], []).append((nt, where))
    os.makedirs(out_dir, exist_ok=True)
    work = tempfile.mkdtemp(prefix="pdfnotes_", dir=out_dir)
    try:
        reader = PdfReader(src)
        writer = PdfWriter(clone_from=reader)
        strips = {}
        own = dict(_own_boxes(src))  # notes added to a copy that already had notes: keep the areas it had
        for pi, items in sorted(by_page.items()):
            pg = pages[pi]
            sent = {(s["start"], s["end"]): s for s in pg["sentences"]}
            cards = []
            for nt, where in items:
                s = sent.get((where["start"], where["end"]))
                rects = s["rects"] if s else []
                top = min((r[1] for r in rects), default=0)
                cards.append({"id": nt["id"], "want": round(top, 2), "text": nt.get("text", ""), "label": nt.get("label", ""), "rects": rects})
            hp = os.path.join(work, f"m{pi}.html")
            with open(hp, "w", encoding="utf-8") as f:
                f.write(_strip_html(MARGIN, pg["h"], cards, pg["rtl"]).replace('url("../files/fonts', 'url("' + os.path.join(HERE, "..", "files", "fonts").replace("\\", "/")))
            mp = os.path.join(work, f"m{pi}.pdf")
            print_pdf(browser, hp, mp)
            strip = PdfReader(mp).pages[0]
            strips[pi] = mp
            page = writer.pages[pi]
            page.transfer_rotation_to_content()
            mb = page.mediabox
            x0, y0, x1, y1 = float(mb.left), float(mb.bottom), float(mb.right), float(mb.top)
            if pg["rtl"]:
                page.mediabox.left = x0 - MARGIN
                tx = x0 - MARGIN
            else:
                page.mediabox.right = x1 + MARGIN
                tx = x1
            page.cropbox = page.mediabox
            if pi not in own:  # a copy that already had notes keeps the counts of the true original
                own[pi] = {"box": [x0, y0, x1, y1], **_own_counts(src, pi)}
            _place_strip(writer, page, strip, tx, y0 + (y1 - y0) - float(strip.mediabox.top), f"/SANotes{pi}")
            for c in cards:
                for r in c["rects"]:
                    l, t, rr, b = r[0] + x0, y1 - r[1], r[2] + x0, y1 - r[3]
                    quad = ArrayObject([FloatObject(v) for v in (l, t, rr, t, l, b, rr, b)])
                    writer.add_annotation(pi, Highlight(rect=(l, b, rr, t), quad_points=quad, highlight_color="f5d76e"))
        writer.add_metadata({BOXES_KEY: json.dumps({str(k): {**b, "box": [round(v, 3) for v in b["box"]]} for k, b in sorted(own.items())})})
        out = out_name(original, out_dir)
        with open(out, "wb") as f:
            writer.write(f)
        problems = check_version(src, out, by_page, pages, strips)
        if sha_file(original) != before:
            problems.append("original_changed")
        if problems:
            os.remove(out)
            return {"ok": False, "problems": problems, "lost": lost}
        return {"ok": True, "path": out, "pages_with_notes": sorted(by_page), "lost": lost}
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _place_strip(writer, page, strip, tx: float, ty: float, name: str) -> None:
    """Put the notes strip on the page as its own drawing (a PDF "form": its own fonts and resources, drawn with one
    Do command). The page's own drawing is kept byte for byte, only wrapped in q … Q. An earlier version joined the
    strip's drawing into the page's (pypdf merge_transformed_page); PDFium then read the page's own letters each on
    their own line with the spaces lost, so a note could not find its sentence again in the saved copy."""
    from pypdf.generic import ArrayObject, ContentStream, DictionaryObject, FloatObject, NameObject, StreamObject
    form = StreamObject()
    form.set_data(strip.get_contents().get_data())
    form.update({NameObject("/Type"): NameObject("/XObject"), NameObject("/Subtype"): NameObject("/Form"),
                 NameObject("/BBox"): ArrayObject([FloatObject(v) for v in strip.mediabox]),
                 NameObject("/Resources"): strip["/Resources"].clone(writer)})
    ref = writer._add_object(form)
    res = page.get("/Resources")
    if res is None:
        page[NameObject("/Resources")] = res = DictionaryObject()
    res = res.get_object()
    if "/XObject" not in res:
        res[NameObject("/XObject")] = DictionaryObject()
    res["/XObject"].get_object()[NameObject(name)] = ref
    # An invisible dot far below the page, between the page's drawing and the notes: PDFium joins text drawn at the
    # same height into one line, and it once put a note's label INSIDE the page's last (Arabic) line. After the dot
    # the notes always start a new line, so the page's own letters stay first and unchanged.
    fonts = res.get("/Font")
    if fonts is None:
        res[NameObject("/Font")] = fonts = DictionaryObject()
    fonts = fonts.get_object()
    fonts[NameObject("/SASep")] = writer._add_object(DictionaryObject({
        NameObject("/Type"): NameObject("/Font"), NameObject("/Subtype"): NameObject("/Type1"),
        NameObject("/BaseFont"): NameObject("/Helvetica")}))
    old = page.get_contents()
    sep = "q BT /SASep 1 Tf 3 Tr 1 0 0 1 0 -9000 Tm (.) Tj ET Q\n"  # q … Q: "invisible" (3 Tr) must not reach the notes
    data = ((b"q\n" + old.get_data() + b"\nQ\n" if old is not None else b"") + sep.encode()
            + f"q 1 0 0 1 {tx:.3f} {ty:.3f} cm {name} Do Q\n".encode())
    cs = ContentStream(None, None)
    cs.set_data(data)
    page.replace_contents(cs)


def _strip_drawn(page, strip_pdf: str, own_box: list) -> bool:
    """The margin of the saved page, drawn, looks like the notes strip drawn on its own: fewer clearly different pixels
    than 25 % of the strip's ink (its dark pixels: the note text). Counted against the ink, not the whole strip,
    because a note's text is under 1 % of the strip (a first version counted the whole strip and let a blank note
    through). Reading the text back is not enough: a note can be in the file and still be invisible (it was
    once, when an "invisible text" setting leaked into the notes)."""
    import pypdfium2 as pdfium
    from PIL import ImageChops, ImageFilter
    sd = pdfium.PdfDocument(strip_pdf)
    try:
        want = sd[0].render(scale=2).to_pil().convert("L")
    finally:
        sd.close()
    w, h = page.get_size()
    x0 = page.get_mediabox()[0]
    left = own_box[0] - x0 < 0.5  # the margin is on the right (else on the left, Arabic pages)
    crop = (own_box[2] - x0, 0, 0, 0) if left else (0, 0, w - (own_box[0] - x0), 0)
    got = page.render(scale=2, crop=crop).to_pil().convert("L")
    if abs(got.size[0] - want.size[0]) > 3 or abs(got.size[1] - want.size[1]) > 3:
        return False
    size = (min(got.size[0], want.size[0]), min(got.size[1], want.size[1]))
    got, want = got.crop((0, 0) + size), want.crop((0, 0) + size)
    soft = ImageFilter.GaussianBlur(1.5)  # a half-pixel shift (the strip is 220.08 pt wide, the margin 220) is no difference
    diff = ImageChops.difference(got.filter(soft), want.filter(soft)).point(lambda v: 255 if v > 64 else 0).histogram()[255]
    ink = sum(want.point(lambda v: 255 if v < 160 else 0).histogram()[255:])
    return diff < 0.25 * max(ink, 1)


def check_version(src: str, out: str, by_page: dict, pages: list, strips: dict | None = None) -> list:
    """Read the new copy back: same page count; every page still has its own text, exactly; each page with notes has its
    notes strip placed on it, and each note's words are in that strip. (The words are read from the strip as printed:
    PDFium gives some Arabic letters inside a placed form their place in the form, so reading them on the page can
    scramble a note that is printed correctly.)"""
    import pypdfium2 as pdfium
    from pypdf import PdfReader
    from library import pdf_page_text
    probs = []
    doc = pdfium.PdfDocument(out)
    try:
        if len(doc) != len(pages):
            return ["page_count"]
        boxes = _own_boxes(out)
        for pi in range(len(doc)):
            box = boxes.get(pi)
            otp, oskip = _own_textpage(doc[pi], box)  # its own loaded page: our drawings taken off in memory
            t, _ = pdf_page_text(otp, oskip)
            tp = doc[pi].get_textpage()
            ft = _fold(t).replace(" ", "")
            own = _fold(pages[pi]["text"]).replace(" ", "")
            if own != ft:  # the page's own text reads back exactly as before (the margin is read apart)
                probs.append(f"page_{pi + 1}_text")
            if not by_page.get(pi):  # a page without notes has no margin to read (it crashed on such pages)
                continue
            if not box:
                probs.append(f"page_{pi + 1}_no_box")
                continue
            if strips and pi in strips:
                sd = pdfium.PdfDocument(strips[pi])
                try:
                    m, _ = pdf_page_text(sd[0].get_textpage())
                finally:
                    sd.close()
                pg_obj = PdfReader(out).pages[pi]
                if f"/SANotes{pi}" not in str(pg_obj.get("/Resources", {}).get("/XObject", {}).keys()):
                    probs.append(f"page_{pi + 1}_no_strip")
                elif not _strip_drawn(doc[pi], strips[pi], box["box"]):
                    probs.append(f"page_{pi + 1}_strip_not_drawn")
            else:
                m, _ = pdf_page_text(tp, _skip(tp, box, margin=True))
            fm = _fold(m).replace(" ", "")
            for nt, _w in by_page.get(pi, []):
                words = [x for x in _fold(nt.get("text", "")).split() if len(x) > 2][:6]
                if words and not all(x in fm or x[::-1] in fm for x in words):
                    probs.append(f"page_{pi + 1}_note_{nt['id']}")
    finally:
        doc.close()
    return probs


# ---------------------------------------------------------------- the app talks to this file with JSON
def run(spec: dict) -> dict:
    op = spec.get("op")
    if op == "layout":
        return {"pages": page_layout(spec["path"]), "sha": sha_file(spec["path"])}
    if op == "load":
        return load_notes(spec["store"], spec["sha"])
    if op == "save":
        save_notes(spec["store"], spec["sha"], spec["data"])
        return {"ok": True}
    if op == "reopen":  # every note with where its sentence is now
        pages = page_layout(spec["path"])
        data = load_notes(spec["store"], spec["sha"])
        return {"notes": [{**n, "where": find_anchor(n["anchor"], pages)} for n in data["notes"]], "pages": pages}
    if op == "save_version":
        data = load_notes(spec["store"], spec["sha"])
        return save_version(spec["path"], data["notes"], spec["out_dir"], spec["browser"])
    return {"error": "unknown op"}


if __name__ == "__main__":
    print(json.dumps(run(json.load(sys.stdin)), ensure_ascii=False))
