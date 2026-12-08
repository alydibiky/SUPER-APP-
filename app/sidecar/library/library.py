"""Phase 2, item 1: Libraries with book + page citations (FULL_PLAN §9.1). The ENGINE only; its screens wait for
Ali's pick from the mock-ups (CLAUDE.md: mock-ups before building).

What it does (code decides exact things, the model decides fuzzy things):
  add      — read a book (PDF, Word, or text) page by page and keep every page's text in the library's own file
             (SQLite + FTS5). The book itself is never changed (its SHA-256 fingerprint is kept and checked).
             Pages with no text (a scanned page) are counted as "needs reading from the picture" (OCR comes later).
  search   — a question → the best passages, each with its book + page. Arabic in any spelling: with or without
             tashkeel, أ/إ/آ/ا, ة/ه, ى/ي, Arabic-Indic digits, the PDF's "presentation" letter shapes, ال/و/ب/ف/ك/ل in front.
  by_book  — "each book, then combine": the best passages of EACH book that has something, so a complete answer
             doesn't miss a book just because another book uses the words more often.
  check    — the AI's answer is read back by code: every citation [Book, p. N] must be a real page of a real book in
             this library, every “quote” must be word-for-word on the page it cites, and every number in a cited
             sentence must be on one of the pages it cites. Anything that fails is listed; nothing is fixed silently.
  picture  — the real page drawn as a picture, with the cited words marked (boxes in the picture's pixels).
  list / remove — the books in a library; remove takes a book out of the index (the book file itself is never touched).

Libraries are kept apart: each library is its own folder with its own `library.sqlite` (history, fiqh, crane
manuals… never mixed). Nothing goes on the internet.

  python3 -I library.py <library_dir>   < {"op": ..., ...}   → JSON result on stdout
Libraries: Python's own sqlite3 (FTS5), pypdfium2 (BSD-3/Apache-2.0) for PDF pages, python-docx (MIT) for Word.
"""
from __future__ import annotations

import functools
import hashlib
import json
import zlib
import math
import os
import re
import sqlite3
import sys
import unicodedata

MAX_BYTES = 500 * 1024 * 1024   # a big scanned book can be large
MAX_PAGES = 5000
MAX_BOOKS = 500                 # the plan says ~50 books per library; 10x room
PASSAGE_WORDS = 120             # a passage: about one paragraph; never crosses a page (its page is its citation)
OVERLAP_WORDS = 30
DB_NAME = "library.sqlite"
SCHEMA = 3


class Refused(Exception):
    def __init__(self, code: str, detail: str = ""):
        super().__init__(code)
        self.code, self.detail = code, detail


# ---------- reading the way a reader sees it ----------

_TASHKEEL = re.compile("[ؐ-ًؚ-ٰٟۖ-ۭـ]")  # harakat, Quranic marks, tatweel
_MARKS = re.compile("[\u200B-\u200F\u202A-\u202E\u2066-\u2069\uFEFF\u00AD\x00-\x08\x0B\x0C\x0E-\x1F]")  # direction marks, zero-width, soft hyphen, control letters
_AR_FOLD = str.maketrans({"أ": "ا", "إ": "ا", "آ": "ا", "ٱ": "ا", "ى": "ي", "ة": "ه", "ؤ": "و", "ئ": "ي",
                          "ک": "ك", "ی": "ي", "ھ": "ه"})
_DIGITS = str.maketrans("٠١٢٣٤٥٦٧٨٩۰۱۲۳۴۵۶۷۸۹", "01234567890123456789")
_PREFIXES = ("وبال", "وكال", "وال", "بال", "كال", "فال", "لل", "ال")
_WORD = re.compile(r"[0-9]+(?:[.,][0-9]+)*|[^\W\d_]+", re.UNICODE)


def clean(s: str) -> str:
    """Text as a reader sees it: NFKC (turns the PDF's Arabic letter shapes back into letters), no hidden marks,
    spaces folded. Used for quotes and what is shown."""
    s = unicodedata.normalize("NFKC", str(s))
    s = _MARKS.sub("", s)
    return re.sub(r"\s+", " ", s).strip()


def fold(s: str) -> str:
    """Text for comparing: clean + no tashkeel, one shape per letter, Western digits, lower case."""
    s = clean(s)
    s = _TASHKEEL.sub("", s).translate(_AR_FOLD).translate(_DIGITS)
    return s.casefold()


def _is_arabic(w: str) -> bool:
    return any("؀" <= c <= "ۿ" for c in w)


@functools.lru_cache(maxsize=200_000)  # a book repeats its words: each is worked out once
def stem(w: str) -> str:
    """A light stem: Arabic loses one joined prefix (وال، بال، ال، لل…) if at least 3 letters stay; English loses a
    plural/verb ending. Light on purpose: a wrong cut would join different words."""
    if _is_arabic(w):
        for p in _PREFIXES:
            if w.startswith(p) and len(w) - len(p) >= 3:
                return w[len(p):]
        return w  # و/ف/ب alone are too often part of the word (وزن، فرق، بيت): never cut
    if w.isdigit():
        return w
    if len(w) >= 5 and w.endswith("ies"):
        return w[:-3] + "y"                      # batteries → battery
    if len(w) >= 5 and re.search(r"(?:x|z|ch|sh|ss)es$", w):
        w = w[:-2]                               # boxes → box, winches → winch, passes → pass
    elif len(w) >= 4 and w.endswith("s") and not w.endswith(("ss", "us", "is")):
        w = w[:-1]                               # cranes → crane, hoses → hose (but not "class", "status", "axis")
    if len(w) >= 6 and w.endswith("ing"):
        w = w[:-3]                               # lifting → lift, luffings → luff
    return w


def words(s: str) -> list:
    """The folded, stemmed words of a text (what the index stores and what a question is matched with)."""
    out = []
    for w in _WORD.findall(fold(s)):
        w = w.replace(",", "")
        out.append(stem(w))
    return out


def numbers(s: str) -> set:
    """Every number in a text, folded: 1,250.50 → 1250.5; ٣٠٠ → 300; ١٢٫٥ → 12.5; 007 → 7."""
    s = fold(s).replace("\u066B", ".").replace("\u066C", ",")
    out = set()
    for m in re.findall(r"\d+(?:[.,]\d+)*", s):
        if re.fullmatch(r"\d{1,3}(?:,\d{3})+(?:\.\d+)?", m):
            m = m.replace(",", "")          # 1,250.50: commas group thousands
        elif re.fullmatch(r"\d+,\d{1,2}", m):
            m = m.replace(",", ".")         # 12,5: a decimal comma
        else:
            m = m.replace(",", " ")         # a list like 3,4,5 → three numbers
        for n in m.split():
            if "." in n:
                n = n.rstrip("0").rstrip(".")
            out.add(n.lstrip("0") or "0")
    return out


# ---------- the library file ----------

def open_db(lib_dir: str) -> sqlite3.Connection:
    os.makedirs(lib_dir, exist_ok=True)
    db = sqlite3.connect(os.path.join(lib_dir, DB_NAME))
    db.execute("PRAGMA journal_mode=WAL")
    return prepare(db)


def prepare(db: sqlite3.Connection) -> sqlite3.Connection:
    db.execute("PRAGMA foreign_keys=ON")
    db.executescript(f"""
        CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT);
        INSERT OR IGNORE INTO meta VALUES ('schema', '{SCHEMA}');
        CREATE TABLE IF NOT EXISTS books(id INTEGER PRIMARY KEY, title TEXT NOT NULL, path TEXT NOT NULL,
            sha256 TEXT NOT NULL UNIQUE, kind TEXT NOT NULL, pages INTEGER NOT NULL, empty_pages INTEGER NOT NULL,
            added TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS pages(book INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE,
            page INTEGER NOT NULL, label TEXT NOT NULL, text TEXT NOT NULL, alt TEXT NOT NULL DEFAULT '',
            PRIMARY KEY(book, page));
        CREATE TABLE IF NOT EXISTS passages(id INTEGER PRIMARY KEY, book INTEGER NOT NULL REFERENCES books(id)
            ON DELETE CASCADE, page INTEGER NOT NULL, text TEXT NOT NULL);
        CREATE VIRTUAL TABLE IF NOT EXISTS passage_words USING fts5(words, tokenize='unicode61 remove_diacritics 0');
    """)
    cols = [r[1] for r in db.execute("PRAGMA table_info(pages)")]
    if "alt" not in cols:  # a library made before schema 2
        db.execute("ALTER TABLE pages ADD COLUMN alt TEXT NOT NULL DEFAULT ''")
    if "ocr" not in cols:  # schema 3 (Lesson 70): 1 = the page's text was read from its picture (OCR)
        db.execute("ALTER TABLE pages ADD COLUMN ocr INTEGER NOT NULL DEFAULT 0")
    return db


def sha(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def kind_of(path: str) -> str:
    if not isinstance(path, str) or not os.path.isfile(path) or os.path.islink(path):
        raise Refused("no_file", os.path.basename(str(path))[:80])
    if os.path.getsize(path) > MAX_BYTES:
        raise Refused("too_big", os.path.basename(path)[:80])
    with open(path, "rb") as f:
        head = f.read(8)
    if head.startswith(b"%PDF-"):
        return "pdf"
    if head.startswith(b"PK\x03\x04") and path.lower().endswith(".docx"):
        return "docx"
    if path.lower().endswith((".txt", ".md")):
        return "text"
    raise Refused("not_a_book", os.path.basename(path)[:80])


def _arabic_letter(c: str) -> bool:
    o = ord(c)
    return 0x0600 <= o <= 0x06FF or 0x0750 <= o <= 0x077F or 0xFB50 <= o <= 0xFDFF or 0xFE70 <= o <= 0xFEFF


def split_lines(piece: list, raw: str) -> list:
    """PDFium can hand over two lines as ONE piece, with no line break between them (seen with small Arabic text).
    Cut the piece where its letters jump to another line: a letter whose middle is more than ~0.6 of a letter's
    height above or below the letter before it AND the two letters' heights hardly overlap (under a fifth of the
    smaller one). A letter that hangs below the line (a final ي ر و ن ق) jumps as far but still overlaps its neighbour:
    "علي" was cut into "عل" + "ي". Two lines' letters never overlap. Marks, spaces and letters with no place stay put."""
    hs = sorted(c[4] - c[2] for c in piece if c[1] is not None and c[4] > c[2] and not raw[c[0]].isspace())
    if not hs:
        return [piece]
    jump = 0.6 * hs[len(hs) // 2]
    out, cur, last = [], [], None
    for c in piece:
        base = c[1] is not None and c[3] - c[1] > 0.01 and not raw[c[0]].isspace() and not unicodedata.combining(raw[c[0]])
        if base:
            mid = (c[2] + c[4]) / 2
            if last is not None and abs(mid - (last[2] + last[4]) / 2) > jump and cur:
                over = min(c[4], last[4]) - max(c[2], last[2])
                if over < 0.2 * min(c[4] - c[2], last[4] - last[2]):
                    out.append(cur)
                    cur = []
            last = c
        cur.append(c)
    if cur:
        out.append(cur)
    return out


def column_order(lines: list, raw: str) -> list:
    """PDFium's line order is kept between columns (a two-column page is not mixed), but inside one column the lines
    are read top to bottom by where they sit: PDFium can hand over a lower line before a higher one (seen when it
    joined two lines into one piece). A column = lines in a row whose left-right extents overlap by half."""
    def ext(pc):
        xs = [(c[1], c[3]) for c in pc if c[1] is not None and c[3] > c[1] and not raw[c[0]].isspace()]
        return (min(a for a, _ in xs), max(b for _, b in xs)) if xs else None
    out, block, span = [], [], None
    for ln in lines:
        e = ext(ln[0]) if ln[1] else None
        same = e and span and min(e[1], span[1]) - max(e[0], span[0]) >= 0.5 * min(e[1] - e[0], span[1] - span[0])
        if block and not same:
            out += sorted(block, key=lambda x: -x[1][1] if x[1] else 0)
            block, span = [], None
        block.append(ln)
        if e:
            span = (min(span[0], e[0]), max(span[1], e[1])) if span else e
    out += sorted(block, key=lambda x: -x[1][1] if x[1] else 0)
    return out


def _page_letters(tp, n: int) -> list:
    """Each of PDFium's n letters as text. A letter outside the basic set (an emoji 👍, some symbols) takes TWO of
    PDFium's places (UTF-16), while its text gives it ONE: the whole letter goes at the first place, None at the second."""
    import pypdfium2.raw as pr
    out, k = [], 0
    while k < n:
        u = pr.FPDFText_GetUnicode(tp.raw, k)
        if 0xD800 <= u <= 0xDFFF and k + 1 < n:  # its two halves, in either order (seen both ways)
            v = pr.FPDFText_GetUnicode(tp.raw, k + 1)
            hi, lo = (u, v) if u <= 0xDBFF else (v, u)
            if 0xD800 <= hi <= 0xDBFF and 0xDC00 <= lo <= 0xDFFF:
                out += [chr(0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)), None]
                k += 2
                continue
        out.append(chr(u) if u and not 0xD800 <= u <= 0xDFFF else "\ufffd")
        k += 1
    return out


_NO_JOIN_NEXT = set("اأإآٱدذرزژوؤةءى") | {"\ufefb", "\ufef5", "\ufef7", "\ufef9"}  # ى: some fonts end it


def _joins_next(ch: str) -> bool:
    """An Arabic letter that joins the letter after it in the same word (ب ف م …), so it never has a gap after it."""
    return len(ch) == 1 and ("\u0626" <= ch <= "\u064a" or "\u066e" <= ch <= "\u06d3") and ch not in _NO_JOIN_NEXT \
        and ch != "\u0640"


def _printed_size(tp, k: int) -> float:
    """A letter's size as printed: its font size times the scale it is drawn with (0 if PDFium can't say)."""
    try:
        import ctypes
        import math
        import pypdfium2.raw as pr
        fs = pr.FPDFText_GetFontSize(tp.raw, k)
        m = pr.FS_MATRIX()
        if pr.FPDFText_GetMatrix(tp.raw, k, ctypes.byref(m)):
            sc = math.sqrt(abs(m.a * m.d - m.b * m.c))
            if 0.05 < sc < 20:
                return fs * sc
        return fs
    except Exception:
        return 0.0


def _rtl_word(w: list, raw) -> list:
    """An Arabic 'word' as drawn (left to right) in reading order. Usually just backwards, but a number or English
    letters drawn touching it (17.3متر, no space in the PDF) still read left to right: only the Arabic part is turned.
    A dot or comma between two digits belongs to the number."""
    def ltr(i):
        ch = raw[w[i][0]]
        if ch.isdigit() or (ch.isascii() and ch.isalpha()):
            return True
        if ch in ".,٫٬:/%" and 0 < i < len(w) - 1:
            a, b = raw[w[i - 1][0]], raw[w[i + 1][0]]
            return (a.isdigit() or a.isascii() and a.isalpha()) and (b.isdigit() or b.isascii() and b.isalpha())
        return False
    runs = []
    for i, c in enumerate(w):
        k = ltr(i)
        if runs and runs[-1][0] == k:
            runs[-1][1].append(c)
        else:
            runs.append([k, [c]])
    out = []
    for k, cs in runs[::-1]:
        if k:
            out += cs
            continue
        # turn the Arabic part around, but letters drawn as ONE shape (a ligature: لإ, لا, both with the same box)
        # keep their order (it was reversed to "إل": "الإجمالي" read as "اإلجمالي")
        groups = []
        for c in cs:
            if groups and len(c) > 3 and len(groups[-1][-1]) > 3 and c[1] is not None and groups[-1][-1][1] is not None \
                    and abs(c[1] - groups[-1][-1][1]) < 0.01 and abs(c[3] - groups[-1][-1][3]) < 0.01:
                groups[-1].append(c)
            else:
                groups.append([c])
        # inside a ligature the letters are stored against the word's own storage order: Chrome stores words left to
        # right but a ligature's letters in reading order; LibreOffice stores words in reading order but a ligature's
        # letters left to right ("متر" came out "مرت"). So: word stored backwards (indices fall as x grows) -> turn it.
        steps = [b[0][0] - a[-1][0] for a, b in zip(groups, groups[1:])]
        backwards = sum(d < 0 for d in steps) > sum(d > 0 for d in steps)
        for g in groups[::-1]:
            g = sorted(g, key=lambda x: x[0], reverse=backwards and len(g) > 1)
            if len(g) == 2 and {raw[x[0]] for x in g} & {"ل"} and {raw[x[0]] for x in g} & set("اأإآ"):
                g.sort(key=lambda x: raw[x[0]] != "ل")  # لا / لأ / لإ / لآ: the ل is always first (fonts store it either way)
            out += g
    return out


def pdf_page_text(tp, skip=None) -> tuple:
    """A PDF page's text in READING order, and for each letter the index PDFium gave it (-1 for a space we add).

    PDFium's own order can't be trusted for Arabic: some PDFs (Chrome's and Edge's among them) store Arabic left to
    right, so it hands over words backwards (المصنف → فنصملا), mixes the order of words in a line, and can even cut
    one line into pieces with false line breaks. Where each letter sits on the page is the truth, so code rebuilds
    every line from the letters' places:
      1. PDFium's pieces that sit on the same line (their heights overlap) are joined: one line;
      2. words are split where there is a real gap (a space, or a gap wider than a fifth of the line's height);
      3. a line with more Arabic words than English ones reads right to left; English words and numbers that sit
         together inside it keep reading left to right (LTM 1100 stays LTM 1100). An English line reads left to right.
    PDFium's order is kept BETWEEN lines and blocks, so two-column pages are not mixed together.
    skip: PDFium places to leave out (the notes printed in a saved copy's margin are read apart from the page)."""
    n = tp.count_chars()
    raw = tp.get_text_range(0, n) if n else ""
    if len(raw) != n:  # an emoji takes two of PDFium's places: read letter by letter (an emoji once sent the whole
        try:           # page down the "keep PDFium's order" path below, with Arabic words backwards)
            raw = _page_letters(tp, n)
        except Exception:
            return raw, list(range(len(raw)))
        if len(raw) != n:  # PDFium's letters and its text don't line up: keep the text as it is
            return "".join(c for c in raw if c), list(range(len(raw)))
    chars = []  # (index, left, bottom, right, top) of every letter with a place on the page; None for a break
    for k in range(n):
        c = raw[k]
        if c is None or (skip and k in skip):
            continue
        if c in "\r\n":
            chars.append(None)
            continue
        l, b, r, t = tp.get_charbox(k, loose=True)
        if c == " " and r >= l:
            chars.append((k, l, b, r, t))  # a space has no width, but its place marks a gap between words
        else:
            chars.append((k, l, b, r, t) if r > l and t > b else (k, None, None, None, None))
    # 1. pieces between PDFium's breaks, joined while they sit on the same line
    pieces, cur = [], []
    for ch in chars + [None]:
        if ch is None:
            if cur:
                pieces += split_lines(cur, raw)
            cur = []
        else:
            cur.append(ch)
    lines = []
    for pc in pieces:
        placed = [c for c in pc if c[1] is not None and not raw[c[0]].isspace() and not unicodedata.combining(raw[c[0]])]
        band = (min(c[2] for c in placed), max(c[4] for c in placed)) if placed else None
        joined = False
        for back in (1, 2, 3):
            if not (band and len(lines) >= back and lines[-back][1]):
                continue
            lb, lt = lines[-back][1]
            over = min(lt, band[1]) - max(lb, band[0])
            mid_in = lb <= (band[0] + band[1]) / 2 <= lt
            # the same line: their heights overlap by half, or this piece's middle is inside the line (a lone letter
            # with a mark can get a tiny box). Up to 2 lines BACK only when they clearly share the line: a browser's
            # page 2 handed over a table's header in pieces mixed with the next row ("الأ" + "يام" came out in two
            # lines); never further back, so a second column's line at the same height is not pulled in
            if (back == 1 and (over >= 0.5 * min(lt - lb, band[1] - band[0]) or mid_in)) \
                    or (back > 1 and over >= 0.7 * min(lt - lb, band[1] - band[0]) and mid_in):
                lines[-back][0].extend(pc)
                lines[-back][1] = (min(lb, band[0]), max(lt, band[1]))
                joined = True
                break
        if not joined:
            lines.append([list(pc), band])
    lines = column_order(lines, raw)
    out_t, out_i = [], []
    for li, (pc, band) in enumerate(lines):
        if li:
            out_t.append("\n")
            out_i.append(-1)
        if band is None:
            continue
        hs = sorted(c[4] - c[2] for c in pc if c[1] is not None and c[3] > c[1] and not raw[c[0]].isspace())
        height = hs[len(hs) // 2] if hs else band[1] - band[0]  # a letter's height (a joined line can be taller)
        # PDFium's "loose" boxes are tight for some Arabic fonts (ي 5 pt high in 12 pt text): then every natural gap
        # after ا looked like a word gap ("الإجما لي"). The font size the letters are printed at is the floor.
        fs = sorted(_printed_size(tp, c[0]) for c in pc if c[1] is not None and not raw[c[0]].isspace())
        if fs:
            height = max(height, 0.9 * fs[len(fs) // 2])
        # letters with a width are placed by where they sit; a mark (tashkeel) or a letter with no width goes
        # with the letter drawn nearest to it (PDFium can share one letter-and-mark space between them)
        bases = [c for c in pc if c[1] is not None and c[3] - c[1] > 0.01 and not raw[c[0]].isspace()
                 and not unicodedata.combining(raw[c[0]])]
        if not bases:
            continue
        rides: dict = {}
        prev = None
        for c in pc:
            if c in bases:
                prev = c
                continue
            if raw[c[0]].isspace():
                continue
            home = prev or bases[0]
            if c[1] is not None and c[3] > c[1]:  # the letter drawn nearest to it (search ignores marks anyway)
                mid = (c[1] + c[3]) / 2
                home = min(bases, key=lambda bb: abs((bb[1] + bb[3]) / 2 - mid))
            rides.setdefault(home[0], []).append(c)
        # words by place, left to right as drawn: the ink of every letter AND mark makes stretches; a new word
        # starts at a clear gap (over 30 % of the line's height), or at a smaller gap where the PDF put a space
        # (a gap after ا د ر و inside a word has no space)
        ink = sorted((c[1], c[3]) for c in pc if c[1] is not None and c[3] - c[1] > 0.01 and not raw[c[0]].isspace())
        # where the PDF put its spaces, with the middles of the letters stored just before and after each one
        mids = {c[0]: (c[1] + c[3]) / 2 for c in pc if c[1] is not None and c[3] > c[1] and not raw[c[0]].isspace()}
        gaps_x = [(c[1], mids.get(c[0] - 1), mids.get(c[0] + 1)) for c in pc if c[1] is not None and raw[c[0]] == " "]

        # the gaps between the line's ink, exactly as the spans below are built, and for each PDF space the widest of
        # them between the space's two neighbours: that is the gap the space stands for, wherever the PDF drew it (a
        # browser drew the space in "ونش 100 طن" at the far edge of طن, so 100 and طن were joined)
        raw_gaps, reach = [], None
        for l, r in ink:
            if reach is not None and l > reach:
                raw_gaps.append((reach, l))
            reach = r if reach is None else max(reach, r)
        forced = set()
        for _x, a, b in gaps_x:
            if a is None or b is None:
                continue
            # only a real gap (over 12 % of the line's height): a browser also writes a space where it cut one word
            # into two drawing runs ("الأيام" at its لأ), and the small natural gap after ا is never a word break
            inside = [g for g in raw_gaps if min(a, b) <= g[0] and g[1] <= max(a, b) and g[1] - g[0] > 0.12 * height]
            if inside:
                forced.add(max(inside, key=lambda g: g[1] - g[0]))
        def _digit(k):
            return 0 <= k < len(raw) and raw[k] is not None and raw[k].isdigit()
        edge_r = {round(c[3], 3): raw[c[0]] for c in pc if c[1] is not None and not raw[c[0]].isspace()}
        edge_l = {round(c[1], 3): raw[c[0]] for c in pc if c[1] is not None and not raw[c[0]].isspace()}
        punct = [(c[3], c[1]) for c in pc if c[1] is not None and raw[c[0]] in ".,;:!?،؛؟"
                 and not (_digit(c[0] - 1) and _digit(c[0] + 1))]  # never inside a number (1,200 / 9.8)

        def word_gap(lft: float, rgt: float) -> bool:
            if rgt - lft > 0.3 * height:
                return True  # a clear gap is always between two words
            if (lft, rgt) in forced:
                return True
            near = 0.25 * height  # the PDF puts a space at the edge of the next letter, not always inside the gap
            if rgt - lft <= 0.03 * height:
                return False
            if rgt - lft > 0.12 * height and any(abs(r - lft) < 0.01 or abs(l - rgt) < 0.01 for r, l in punct):
                return True  # a gap next to a comma or full stop with no space stored ("Contracting,site")
            a_, b_ = edge_r.get(round(lft, 3), ""), edge_l.get(round(rgt, 3), "")
            if rgt - lft > 0.12 * height and _joins_next(b_):
                # Arabic reads right to left: the letter on the gap's RIGHT comes first. If it is one that joins the
                # letter after it (ف م ب …, not ا د ر و), inside a word there would be no gap at all: so a gap there is
                # between two words, stored space or not ("مشرف رفع" read as "مشرفرفع" on a browser's page 2)
                return True
            if rgt - lft > 0.12 * height and b_ == "ة":
                return True  # ة only ever ends a word ("عارضة رفع" read as "عارضةرفع")
            if rgt - lft > 0.12 * height and ((a_.isdigit() and _arabic_letter(b_)) or (b_.isdigit() and _arabic_letter(a_))):
                return True  # a number and an Arabic word with a real gap between them ("100طن")
            if rgt - lft > 0.12 * height and a_.isascii() and a_.isprintable() and b_.isascii() and b_.isprintable():
                return True  # two English letters / signs with a real gap and no space stored ("Nightshift", "Mob/demob")
            for x, a, b in gaps_x:
                if not lft - near <= x <= rgt + near:
                    continue
                # the space's own neighbours must sit on the two sides of this gap. A browser's PDF can put the space
                # before an Arabic word at the small natural gap INSIDE it (after ا, which never joins the next
                # letter), and "لازم" was read as "لا زم".
                if a is None and b is None:
                    return True
                if a is None or b is None:
                    # a space with one neighbour (the end of a stored piece): it only counts when that neighbour is
                    # next to this gap. A browser left one after a far piece, and "عارضة" was read as "عار ضة".
                    v = a if b is None else b
                    if min(abs(v - lft), abs(v - rgt)) < 3 * height:
                        return True
                    continue
                if min(a, b) <= lft + 0.01 and max(a, b) >= rgt - 0.01:
                    return True
            return False

        spans = []
        for l, r in ink:
            if spans and not word_gap(spans[-1][1], l):
                spans[-1][1] = max(spans[-1][1], r)
            else:
                spans.append([l, r])
        words_ = [[] for _ in spans]
        for c in sorted(bases, key=lambda c: (c[1] + c[3]) / 2):
            mid = (c[1] + c[3]) / 2
            k = next((i for i, (l, r) in enumerate(spans) if l - 0.01 <= mid <= r + 0.01), len(spans) - 1)
            words_[k].append(c)
        words_ = [w for w in words_ if w]
        ar = [any(_arabic_letter(raw[c[0]]) for c in w) for w in words_]
        latin = [any(raw[c[0]].isascii() and raw[c[0]].isalpha() for c in w) and not a for w, a in zip(words_, ar)]
        if sum(ar) > sum(latin):  # an Arabic line reads right to left…
            seq, run = [], []
            for w, a in list(zip(words_, ar))[::-1] + [(None, True)]:
                if w is not None and not a:
                    run.append(w)           # …English words / numbers together inside it read left to right
                    continue
                seq += run[::-1]
                run = []
                if w is not None:
                    seq.append(_rtl_word(w, raw))  # an Arabic word reads right to left
            # a list number or letter starting an Arabic line ("1." / "b)") is drawn with its dot or bracket on the
            # far side of it, so letter by letter it comes out ".1" / ")b": put the mark back after it
            if seq and re.fullmatch(r"[.)\]]([0-9٠-٩]{1,3}|[A-Za-z])", "".join(raw[c[0]] for c in seq[0])):
                seq[0] = seq[0][1:] + seq[0][:1]
            words_ = seq
        for wi, w in enumerate(words_):
            if wi:
                out_t.append(" ")
                out_i.append(-1)
            for c in w:
                for x in [c] + rides.get(c[0], []):
                    out_t.append(raw[x[0]])
                    out_i.append(x[0])
    return "".join(out_t), out_i


def rtl_lines(text: str) -> str:
    """A text whose Arabic lines come word by word from LEFT to right (as drawn) put in reading order: each mostly-
    Arabic line is read right to left, English words and numbers together inside it stay left to right."""
    out = []
    for line in text.split("\n"):
        toks = line.split()
        ar = [any(_arabic_letter(c) for c in t) for t in toks]
        lat = [any(c.isascii() and c.isalpha() for c in t) and not a for t, a in zip(toks, ar)]
        if sum(ar) > sum(lat):
            seq, run = [], []
            for t, a in list(zip(toks, ar))[::-1] + [(None, True)]:
                if t is not None and not a:
                    run.append(t)
                    continue
                seq += run[::-1]
                run = []
                if t is not None:
                    seq.append(t)
            toks = seq
        out.append(" ".join(toks))
    return "\n".join(out)


def pypdf_texts(path: str) -> list:
    """A second reading of every page (pypdf, BSD-3-Clause): it keeps the letters of each word right even with full
    tashkeel, where PDFium's letter places can be wrong, but gives Arabic lines word by word left to right."""
    try:
        import pypdf
        return [rtl_lines(clean_lines(p.extract_text() or "")) for p in pypdf.PdfReader(path).pages]
    except Exception:  # a PDF pypdf can't read: the first reading is still there
        return []


def clean_lines(s: str) -> str:
    return "\n".join(clean(x) for x in str(s).split("\n"))


def readings(text: str) -> list:
    """The ways a page can honestly be read. In an Arabic line, a number between an Arabic word and English words
    ("المدرسة 2,450 crane LTM") is drawn EXACTLY where a number after the English words is drawn ("المدرسة crane
    LTM 2,450"): the number(s) at the end of the English stretch may belong to either side. Both are real readings
    of that page, so both are given; nothing else is ever moved."""
    num = re.compile(r"[\d.,:/%-]*\d[\d.,:/%-]*")
    variants = [[], []]  # one number moved, all end numbers moved
    changed = False
    for line in text.split("\n"):
        toks = line.split(" ")
        ar = [any(_arabic_letter(c) for c in t) for t in toks]
        lat = [any(c.isascii() and c.isalpha() for c in t) and not a for t, a in zip(toks, ar)]
        if sum(ar) <= sum(lat):  # an English line: read left to right, nothing can be on the other side
            for v in variants:
                v.append(line)
            continue
        news = [[], []]
        k = 0
        while k < len(toks):
            if ar[k]:
                for nw in news:
                    nw.append(toks[k])
                k += 1
                continue
            e = k
            while e < len(toks) and not ar[e]:
                e += 1
            run = toks[k:e]
            tail = 0
            while tail < len(run) and num.fullmatch(run[-1 - tail]):
                tail += 1
            if 0 < tail < len(run):
                news[0] += run[-1:] + run[:-1]
                news[1] += run[len(run) - tail:] + run[:len(run) - tail]
                changed = True
            else:
                for nw in news:
                    nw += run
            k = e
        for v, nw in zip(variants, news):
            v.append(" ".join(nw))
    out = [text]
    if changed:
        for v in variants:
            t = "\n".join(v)
            if t not in out:
                out.append(t)
    return out


PROGRESS = None  # LIB-U8: set by main() when the app asked for progress lines: progress(page, pages)


def read_pages(path: str, kind: str) -> list:
    """[(label, text, second reading)] — one entry per page. Word and text files have no pages: every ~500 words is
    called a 'section' and labelled §1, §2… so a citation still points to one place (no second reading)."""
    if kind == "pdf":
        import pypdfium2 as pdfium
        doc = pdfium.PdfDocument(path)
        try:
            n = len(doc)
            if n > MAX_PAGES:
                raise Refused("too_many_pages", str(n))
            second = pypdf_texts(path)
            if len(second) != n:
                second = [""] * n
            out = []
            for i in range(n):
                if PROGRESS and (i % 5 == 0 or i == n - 1):
                    PROGRESS(i + 1, n)
                p = doc[i]
                tp = p.get_textpage()
                out.append((str(i + 1), pdf_page_text(tp)[0], second[i]))
                tp.close()
                p.close()
            return out
        finally:
            doc.close()
    if kind == "docx":
        import docx
        paras = [p.text for p in docx.Document(path).paragraphs]
        text = "\n".join(paras)
    else:
        with open(path, "rb") as f:
            text = f.read().decode("utf-8", errors="replace")
    ws = text.split()
    if not ws:
        return [("§1", "", "")]
    return [(f"§{k // 500 + 1}", " ".join(ws[k:k + 500]), "") for k in range(0, len(ws), 500)]


def passages_of(text: str) -> list:
    ws = clean(text).split(" ")
    if not ws or ws == [""]:
        return []
    if len(ws) <= PASSAGE_WORDS:
        return [" ".join(ws)]
    out, k = [], 0
    while k < len(ws):
        out.append(" ".join(ws[k:k + PASSAGE_WORDS]))
        if k + PASSAGE_WORDS >= len(ws):
            break
        k += PASSAGE_WORDS - OVERLAP_WORDS
    return out


def unique_title(db, title: str) -> str:
    """Two books never share a title (a citation names the book by its title): "Title (2)", "Title (3)"…"""
    have = {fold(r[0]) for r in db.execute("SELECT title FROM books")}
    t, n = title, 2
    while fold(t) in have:
        t, n = f"{title} ({n})", n + 1
    return t


def insert_book(db, title: str, path: str, fp: str, kind: str, pages: list) -> tuple:
    """One book in one step (all or nothing): its pages, its passages and their words."""
    pages = [tuple(p) + ("",) * (3 - len(p)) for p in pages]
    empty = sum(1 for _, t, a in pages if len(words(t)) < 3 and len(words(a)) < 3)
    with db:
        cur = db.execute("INSERT INTO books(title, path, sha256, kind, pages, empty_pages, added) "
                         "VALUES (?,?,?,?,?,?,datetime('now'))", (title, path, fp, kind, len(pages), empty))
        bid = cur.lastrowid
        for i, (label, t, alt) in enumerate(pages, start=1):
            db.execute("INSERT INTO pages(book, page, label, text, alt) VALUES (?,?,?,?,?)",
                       (bid, i, label, clean_lines(t), clean_lines(alt)))
            # words only the second reading has (a word PDFium cut wrongly) are found on every passage of the page
            have = set(words(t))
            extra = " ".join(w for w in dict.fromkeys(words(alt)) if w not in have)
            for ptxt in passages_of(t) or ([alt] if alt.strip() else []):
                pc = db.execute("INSERT INTO passages(book, page, text) VALUES (?,?,?)", (bid, i, ptxt))
                db.execute("INSERT INTO passage_words(rowid, words) VALUES (?,?)",
                           (pc.lastrowid, " ".join(words(ptxt)) + (" " + extra if extra else "")))
    return bid, empty


def op_add(db, files: list, titles: dict) -> dict:
    added, same, refused = [], [], []
    for k, path in enumerate(files):
        if PROGRESS:
            PROGRESS(0, 0, os.path.basename(str(path))[:120], k + 1, len(files))
        try:
            kind = kind_of(path)
            fp = sha(path)
            row = db.execute("SELECT id, title FROM books WHERE sha256=?", (fp,)).fetchone()
            if row:
                same.append({"book": row[0], "title": row[1], "file": os.path.basename(path)})
                continue
            if db.execute("SELECT COUNT(*) FROM books").fetchone()[0] >= MAX_BOOKS:
                raise Refused("library_full", str(MAX_BOOKS))
            pages = read_pages(path, kind)
            if sha(path) != fp:
                raise Refused("changed_while_reading", os.path.basename(path)[:80])
            title = clean(titles.get(path) or os.path.splitext(os.path.basename(path))[0])[:200] or "Book"
            title = unique_title(db, title)
            bid, empty = insert_book(db, title, os.path.abspath(path), fp, kind, pages)
            added.append({"book": bid, "title": title, "pages": len(pages), "empty_pages": empty, "kind": kind})
        except Refused as ex:
            refused.append({"file": os.path.basename(str(path))[:80], "why": ex.code, "detail": ex.detail})
    return {"added": added, "already": same, "refused": refused}


# ---------- Ali's PDF notes in a library (helper Task 11; the OK'd PDF page, S4/U8) ----------
# Each note goes in with its sentence and the PDF page it is on, so the chat finds it and cites it like a book page:
# "[Operating manual (my notes), p. 187]". One notes book per PDF (by the PDF's SHA-256): adding again replaces it.

NOTES_KIND = "notes"
MAX_NOTES = 5000
NOTE_SAYS = " — my note: "


def notes_title(name: str) -> str:
    t = clean(name).replace("[", "(").replace("]", ")")[:180] or "PDF"  # [ ] would break a citation
    return f"{t} (my notes)"


def note_passage(sentence: str, text: str) -> str:
    """What the library keeps (and the chat reads) for one note: its sentence in quotes, then Ali's words."""
    return f"“{clean(sentence)[:600]}”{NOTE_SAYS}{clean(text)[:4000]}"


def op_add_notes(db, name: str, source: str, notes) -> dict:
    if not (isinstance(source, str) and re.fullmatch(r"[0-9a-f]{64}", source)):
        raise Refused("bad_request", "source")
    if not isinstance(notes, list) or len(notes) > MAX_NOTES:
        raise Refused("bad_request", "notes")
    pages: dict = {}
    for n in notes:
        if not isinstance(n, dict):
            raise Refused("bad_request", "note")
        try:
            page = int(n.get("page"))
        except (TypeError, ValueError):
            raise Refused("bad_request", "page")
        if not 1 <= page <= MAX_PAGES or not isinstance(n.get("sentence", ""), str) or not isinstance(n.get("text"), str):
            raise Refused("bad_request", "note")
        if clean(n["text"]):  # an empty note card adds nothing
            pages.setdefault(page, []).append(note_passage(n.get("sentence", ""), n["text"]))
    if not pages:
        raise Refused("no_notes")
    fp = f"{NOTES_KIND}:{source}"
    old = db.execute("SELECT id FROM books WHERE sha256=?", (fp,)).fetchone()
    with db:  # all or nothing: the old notes of this PDF go only if the new ones go in
        if old:
            ids = [r[0] for r in db.execute("SELECT id FROM passages WHERE book=?", (old[0],))]
            db.executemany("DELETE FROM passage_words WHERE rowid=?", [(i,) for i in ids])
            db.execute("DELETE FROM books WHERE id=?", (old[0],))
        elif db.execute("SELECT COUNT(*) FROM books").fetchone()[0] >= MAX_BOOKS:
            raise Refused("library_full", str(MAX_BOOKS))
        title = unique_title(db, notes_title(name))
        cur = db.execute("INSERT INTO books(title, path, sha256, kind, pages, empty_pages, added) "
                         "VALUES (?,?,?,?,?,0,datetime('now'))", (title, "", fp, NOTES_KIND, len(pages)))
        bid = cur.lastrowid
        for i, page in enumerate(sorted(pages), start=1):
            db.execute("INSERT INTO pages(book, page, label, text) VALUES (?,?,?,?)",
                       (bid, i, str(page), "\n".join(pages[page])))  # label = the PDF's page: what is cited
            for ptxt in pages[page]:  # one passage per note: a search finds the note itself
                pc = db.execute("INSERT INTO passages(book, page, text) VALUES (?,?,?)", (bid, i, ptxt))
                db.execute("INSERT INTO passage_words(rowid, words) VALUES (?,?)", (pc.lastrowid, " ".join(words(ptxt))))
    return {"book": bid, "title": title, "notes": sum(len(v) for v in pages.values()), "pages": len(pages),
            "replaced": bool(old)}


# ---------- reading scanned pages (OCR, Lesson 70) ----------
# A scanned page is a picture: its text is read with RapidOCR (Apache-2.0) and PaddleOCR's Arabic PP-OCRv5 model
# (Apache-2.0; it reads English too), from the OCR pack Ali downloads after he says yes. Nothing is sent away.

OCR_SCALE = 3.0  # the page drawn at 216 dpi for reading (small Arabic print needs it)


def ocr_line(s: str) -> str:
    """One OCR line in reading order. The Arabic model gives a line's letters in the order they are drawn (left to
    right), so each Arabic word is turned around and the words of a mostly-Arabic line are read right to left;
    English words and numbers stay as they are (rtl_lines)."""
    # a number glued to an Arabic word ("لجسم487") is split off first: turning the word around must never turn
    # the number around too (487 → 784)
    s = _OCR_GLUE.sub(" ", s)
    toks = [t[::-1] if any(_arabic_letter(c) for c in t) else _ocr_number(t) for t in s.split()]
    return rtl_lines(" ".join(toks))


_OCR_GLUE = re.compile(r"(?<=[0-9\u0660-\u0669])(?=[\u0621-\u064A])|(?<=[\u0621-\u064A])(?=[0-9\u0660-\u0669])")


def _ocr_number(t: str) -> str:
    """A number with a letter o for a zero ("85o74", "30o", "1,o00") gets its zeros back. Only a word that has a
    digit and otherwise only o/O and , . % is changed, so real words ("to", "on") are never touched."""
    if any(c.isdigit() for c in t) and all(c.isdigit() or c in "oO,.%:;" for c in t):
        return t.replace("o", "0").replace("O", "0")
    return t


def _ocr_engine(ocr_dir: str):
    """RapidOCR from the OCR pack (`ocr_dir`: its Python libraries in lib/, its models in models/)."""
    lib = os.path.join(ocr_dir, "lib")
    if not os.path.isdir(lib):
        raise Refused("no_ocr_pack", ocr_dir)
    if lib not in sys.path:
        sys.path.insert(0, lib)
    m = os.path.join(ocr_dir, "models")
    keys = os.path.join(m, "arabic_PP-OCRv5_mobile_rec.keys.txt")
    if not os.path.isfile(keys):  # the letter list comes inside the model's own inference.yml (one per line here)
        import yaml  # comes with the OCR pack (PyYAML, MIT)
        with open(os.path.join(m, "inference.yml"), encoding="utf-8") as f:
            letters = yaml.safe_load(f)["PostProcess"]["character_dict"]
        with open(keys + ".new", "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(letters) + "\n")
        os.replace(keys + ".new", keys)
    # RapidOCR imports requests and tqdm only to download models from the internet: the pack has its models already,
    # so those two (and requests' parts, one of them MPL-2.0) are not shipped; empty stand-ins let it start, and any
    # attempt to download would fail instead of reaching the internet
    import types
    for name in ("requests", "tqdm"):
        try:
            __import__(name)
        except ImportError:
            stub = types.ModuleType(name)
            stub.tqdm = lambda *a, **k: None
            stub.get = stub.head = lambda *a, **k: (_ for _ in ()).throw(OSError("no downloads in the OCR pack"))
            sys.modules[name] = stub
    import rapidocr.ch_ppocr_rec.main as recm
    # RapidOCR turns Arabic lines around with python-bidi (LGPL, not shipped): ocr_line does it here instead
    recm.validate_rtl_dependency = lambda: None
    recm.reorder_bidi_for_display = lambda t: tuple(t)
    from rapidocr import LangRec, RapidOCR
    return RapidOCR(params={"Rec.lang_type": LangRec.ARABIC, "Rec.model_path": os.path.join(m, "arabic_PP-OCRv5_mobile_rec.onnx"),
                            "Rec.rec_keys_path": os.path.join(m, "arabic_PP-OCRv5_mobile_rec.keys.txt"), "Global.log_level": "error"})


def ocr_image(engine, img) -> str:
    """The text of one page picture, line by line, top to bottom (lines side by side: right one first if Arabic)."""
    r = engine(img)
    if not r.txts:
        return ""
    lines = []
    for box, txt in zip(r.boxes, r.txts):
        ys = [p[1] for p in box]
        xs = [p[0] for p in box]
        lines.append(((min(ys) + max(ys)) / 2, max(ys) - min(ys), min(xs), max(xs), ocr_line(txt)))
    lines.sort(key=lambda x: x[0])
    out, row = [], []
    for ln in lines:  # pieces whose middles are within half a line height are one line
        if row and abs(ln[0] - row[-1][0]) > 0.5 * max(ln[1], row[-1][1]):
            out.append(row)
            row = []
        row.append(ln)
    if row:
        out.append(row)
    text = []
    for row in out:
        ar = sum(1 for x in row if any(_arabic_letter(c) for c in x[4])) * 2 >= len(row)
        row.sort(key=lambda x: -x[3] if ar else x[2])
        text.append(" ".join(x[4] for x in row))
    return "\n".join(text)


def op_ocr(db, book: int, path_check: bool, ocr_dir: str, engine=None) -> dict:
    """Read the book's scanned pages (pages with almost no text) and index what they say. The book file must be the
    one that was added (same fingerprint); it is only read, never changed."""
    row = db.execute("SELECT path, sha256, kind FROM books WHERE id = ?", (book,)).fetchone()
    if not row:
        raise Refused("no_book", str(book))
    path, fp, kind = row
    if kind != "pdf":
        return {"book": book, "read": 0, "pages": []}
    if path_check and (not os.path.exists(path) or sha(path) != fp):
        raise Refused("book_changed", path)
    todo = [(pg, label) for pg, label, t, a in db.execute("SELECT page, label, text, alt FROM pages WHERE book = ? AND ocr = 0 ORDER BY page", (book,))
            if len(words(t)) < 3 and len(words(a)) < 3]
    if not todo:
        return {"book": book, "read": 0, "pages": []}
    engine = engine or _ocr_engine(ocr_dir)
    import pypdfium2 as pdfium
    doc = pdfium.PdfDocument(path)
    done = []
    try:
        for k, (pg, label) in enumerate(todo):
            if PROGRESS:
                PROGRESS(k + 1, len(todo))
            img = doc[pg - 1].render(scale=OCR_SCALE).to_pil().convert("RGB")
            import numpy as np  # comes with the OCR pack
            text = clean_lines(ocr_image(engine, np.array(img)[:, :, ::-1]))
            with db:
                db.execute("UPDATE pages SET text = ?, ocr = 1 WHERE book = ? AND page = ?", (text, book, pg))
                for ptxt in passages_of(text):
                    pc = db.execute("INSERT INTO passages(book, page, text) VALUES (?,?,?)", (book, pg, ptxt))
                    db.execute("INSERT INTO passage_words(rowid, words) VALUES (?,?)", (pc.lastrowid, " ".join(words(ptxt))))
            done.append({"page": pg, "label": label, "words": len(text.split())})
        with db:
            left = sum(1 for t, a in db.execute("SELECT text, alt FROM pages WHERE book = ?", (book,)) if len(words(t)) < 3 and len(words(a)) < 3)
            db.execute("UPDATE books SET empty_pages = ? WHERE id = ?", (left, book))
    finally:
        doc.close()
    return {"book": book, "read": len(done), "pages": done}


def op_remove(db, book: int) -> dict:
    row = db.execute("SELECT title FROM books WHERE id=?", (book,)).fetchone()
    if not row:
        raise Refused("no_book", str(book))
    with db:
        ids = [r[0] for r in db.execute("SELECT id FROM passages WHERE book=?", (book,))]
        db.executemany("DELETE FROM passage_words WHERE rowid=?", [(i,) for i in ids])
        db.execute("DELETE FROM books WHERE id=?", (book,))
    return {"removed": book, "title": row[0]}


def op_list(db) -> dict:
    books = [{"book": r[0], "title": r[1], "kind": r[2], "pages": r[3], "empty_pages": r[4], "added": r[5],
              "file_ok": r[2] == NOTES_KIND or (os.path.isfile(r[6]) and sha(r[6]) == r[7]),  # notes live in the library
              "unread": unread_pages(db, r[0]) if r[4] and r[2] == "pdf" else 0}
             for r in db.execute("SELECT id, title, kind, pages, empty_pages, added, path, sha256 FROM books ORDER BY title")]
    return {"books": books}


def unread_pages(db, book: int) -> int:
    """OCR-U1: scanned pages not read yet (a picture page OCR already read stays read, even if it held almost no
    text, so the library never asks again for a page of photos or drawings)."""
    return sum(1 for t, a in db.execute("SELECT text, alt FROM pages WHERE book = ? AND ocr = 0", (book,))
               if len(words(t)) < 3 and len(words(a)) < 3)


# ---------- finding ----------

def _match_query(q: str) -> str:
    ws = []
    for w in words(q):
        if (len(w) >= 2 or w.isdigit()) and w not in ws:
            ws.append(w)
    return " OR ".join('"' + w.replace('"', "") + '"' for w in ws[:40])


def _snippet(text: str, qwords: set, size: int = 40) -> str:
    ws = text.split(" ")
    if len(ws) <= size:
        return text
    best, at = -1, 0
    marks = [1 if stem(w) in qwords else 0 for w in (re.sub(r"\W", "", fold(x)) for x in ws)]
    for k in range(0, len(ws) - size + 1):
        s = sum(marks[k:k + size])
        if s > best:
            best, at = s, k
    return ("… " if at else "") + " ".join(ws[at:at + size]) + (" …" if at + size < len(ws) else "")


def shortest_window(seq: list, want: set) -> int:
    """The fewest words in a row that hold every word of `want` (sliding window)."""
    if not want:
        return 1
    need, count, have, best, left = len(want), {}, 0, len(seq) + 1, 0
    for right, w in enumerate(seq):
        if w in want:
            count[w] = count.get(w, 0) + 1
            if count[w] == 1:
                have += 1
        while have == need:
            best = min(best, right - left + 1)
            lw = seq[left]
            if lw in want:
                count[lw] -= 1
                if count[lw] == 0:
                    have -= 1
            left += 1
    return best


# ---------- finding by meaning (Lesson 69) ----------
# The fingerprints themselves live with Rust (library_desk.rs), which asks the meaning model in the engine and compares
# them; here we only say which passages exist (and whether their text changed), give their texts, and combine.

def passage_key(text: str) -> int:
    """A short check number of a passage's text: a changed text gets a new fingerprint."""
    return zlib.crc32(text.encode("utf-8"))


def op_passage_keys(db) -> dict:
    return {"keys": [[pid, passage_key(t)] for pid, t in db.execute("SELECT id, text FROM passages ORDER BY id")]}


def op_offline(db) -> dict:
    """The phone's offline copy (Ali's F5 / U5): every passage with its book, the page as the book shows it, and its
    search words worked out here by the same rules as the index (the phone only cleans what Ali types)."""
    rows = db.execute("SELECT b.title, COALESCE(p.label, CAST(s.page AS TEXT)), s.text FROM passages s "
                      "JOIN books b ON b.id = s.book LEFT JOIN pages p ON p.book = s.book AND p.page = s.page "
                      "ORDER BY s.book, s.page, s.id")
    return {"passages": [{"book": t, "page": str(lab), "text": x, "words": words(x)} for t, lab, x in rows]}


def op_passage_texts(db, ids: list) -> dict:
    out = {}
    for k in range(0, len(ids), 500):
        part = [int(i) for i in ids[k:k + 500]]
        q = "SELECT id, text FROM passages WHERE id IN (%s)" % ",".join("?" * len(part))
        out.update({str(pid): t for pid, t in db.execute(q, part)})
    return {"texts": out}


def op_export(db, after: int = 0, limit: int = 1000) -> dict:
    """The phone's offline copy (Ali's F5 / U5): the passages in order, with their book, the page as the book
    shows it, and their search words, a piece at a time (`after` = the last id received)."""
    limit = max(1, min(int(limit), 5000))
    rows = db.execute(
        "SELECT p.id, b.title, COALESCE(g.label, CAST(p.page AS TEXT)), p.text FROM passages p "
        "JOIN books b ON b.id = p.book LEFT JOIN pages g ON g.book = p.book AND g.page = p.page "
        "WHERE p.id > ? ORDER BY p.id LIMIT ?", (int(after), limit)).fetchall()
    total = db.execute("SELECT COUNT(*) FROM passages").fetchone()[0]
    out = [{"id": pid, "book": title, "page": label, "text": text, "words": words(text)} for pid, title, label, text in rows]
    return {"passages": out, "next": rows[-1][0] if len(rows) == limit else None, "total": total}


# How the word ranking and the meaning ranking are combined. Chosen from the measurement in test_library.py
# (`meaning` generator, real model): the test fails if another way measures clearly better.
MEANING_WAY = "blend"
BLEND_WORDS = {"blend": 0.02, "blend05": 0.05, "blend10": 0.10, "blend20": 0.20}  # how much words count next to meaning
WAYS = ("words", "meaning", "rrf", "rrf2", "blend", "blend05", "blend10", "blend20")


def fuse_scores(word: dict, meaning: dict, way: str) -> dict:
    """word: passage → word score (only passages that share words); meaning: passage → closeness (top ones).
    Returns passage → combined score (higher first). A passage missing from a list counts as after its last place."""
    ids = list(dict.fromkeys(list(word) + list(meaning)))
    if way == "words" or not meaning:
        return {i: word[i] for i in word}
    if way == "meaning":
        return {i: meaning[i] for i in meaning}

    def places(d: dict) -> dict:
        order = sorted(d, key=lambda i: -d[i])
        return {i: k for k, i in enumerate(order)}
    pw, pm = places(word), places(meaning)
    if way in ("rrf", "rrf2"):
        wm = 2.0 if way == "rrf2" else 1.0
        return {i: 1.0 / (61 + pw.get(i, len(word))) + wm / (61 + pm.get(i, len(meaning))) for i in ids}
    top = max([v for v in word.values()] + [1e-9])
    ww = BLEND_WORDS.get(way, 0.02)
    # a passage missing from the meaning list is less close than every listed one: its word points can't lift it
    # above the last listed passage (a one-item list once let a word-only passage beat the meaning answer)
    floor = min(meaning.values()) - ww - 1e-6
    return {i: meaning.get(i, floor) + ww * max(word.get(i, 0.0), 0.0) / top for i in ids}


# Everyday words (English, formal Arabic, Egyptian): never "rare", even in a small library where they sit on one page
# ("when must a shackle be taken out" must not be found by "when must be"). Found by the meaning generator, Lesson 69.
_COMMON_TEXT = (
    "a an the and or but if then than when where what which who whom whose why how is are was were be been being am do "
    "does did done have has had having can could may might must shall should will would of to in on at by for from with "
    "without into onto out up down over under about after before again all any each every some no not only own same so "
    "too very just also this that these those it its i me my we our you your he him his she her they them their there "
    "here as such get got make made please pls ok okay much many more most other another one two "
    "في من على إلى الى عن مع هذا هذه ذلك تلك هو هي هم هن أن ان إن إذا اذا لا لم لن ما ماذا متى كيف كم هل أو او ثم قد "
    "كل بعض بين عند عندما التي الذي الذين كان كانت يكون تكون ليس غير أي اي يجب ده دي دول اللي إيه ايه ازاي إزاي امتى "
    "إمتى فين كام قد ليه عشان علشان بتاع بتاعة يعني لو مش مفيش فيه فيها عايز عاوز ممكن ينفع لازم أنا انا إحنا احنا "
    "انت إنت هو بقى برضه كده كدا اه أيوه لا"
)
COMMON = frozenset(stem(w) for w in _WORD.findall(fold(_COMMON_TEXT)))
COMMON_MAX = 0.3  # the most an everyday word can weigh (a rare word weighs 1–6)


def op_search(db, question: str, limit: int = 8, meaning=None, way: str = "") -> dict:
    """meaning (optional): [[passage, closeness], …] from Rust, the passages closest in meaning to the question."""
    way = way if way in WAYS else MEANING_WAY
    mean = {}
    for item in meaning or []:
        try:
            mean[int(item[0])] = float(item[1])
        except (TypeError, ValueError, IndexError):
            continue
    mq = _match_query(question)
    if not mq and not mean:
        return {"results": []}
    qwords = set(words(question))
    rows = [] if not mq else db.execute("SELECT p.id, p.book, p.page, p.text, b.title, pg.label, pg.ocr, bm25(passage_words) AS s "
                      "FROM passage_words JOIN passages p ON p.id = passage_words.rowid "
                      "JOIN books b ON b.id = p.book JOIN pages pg ON pg.book = p.book AND pg.page = p.page "
                      "WHERE passage_words MATCH ? ORDER BY s LIMIT ?", (mq, max(limit * 25, 200))).fetchall()
    have_rows = {r[0] for r in rows}
    missing = [pid for pid in mean if pid not in have_rows]
    for k in range(0, len(missing), 500):  # passages found only by meaning: no shared words, no bm25
        part = missing[k:k + 500]
        rows += db.execute("SELECT p.id, p.book, p.page, p.text, b.title, pg.label, pg.ocr, 0.0 FROM passages p "
                           "JOIN books b ON b.id = p.book JOIN pages pg ON pg.book = p.book AND pg.page = p.page "
                           "WHERE p.id IN (%s)" % ",".join("?" * len(part)), part).fetchall()
    # more of the question's different words on the passage beats one word many times (bm25 alone can't see that);
    # a rare word counts more than a common one ("في", "the"): each word weighs log(passages / passages that have it)
    total = db.execute("SELECT COUNT(*) FROM passages").fetchone()[0] or 1
    weight = {}
    for w in qwords:
        if w.replace('"', ""):
            have_w = db.execute("SELECT COUNT(*) FROM passage_words WHERE passage_words MATCH ?",
                                ('"' + w.replace('"', "") + '"',)).fetchone()[0]
            weight[w] = math.log((total + 1) / (have_w + 0.5)) if have_w else 0.0
            if w in COMMON:
                weight[w] = min(weight[w], COMMON_MAX)
    full = sum(weight.values()) or 1.0
    scored = []
    in_words = have_rows
    for pid, bid, page, text, title, label, ocr, s in rows:
        seq = words(text)
        have = set(seq)
        cover = sum(v for w, v in weight.items() if w in have) / full
        # words written together beat the same words scattered over the passage
        rare = {w for w in have & qwords if weight.get(w, 0) >= 1.0}  # common words ("في", "the") are everywhere
        # how much of the question is written close together (2 words of slack for a number or a small word)
        near = (sum(weight[w] for w in rare) / full) * min(1.0, (len(rare) + 2) / shortest_window(seq, rare)) if rare else 0.0
        scored.append((cover * 20 + near * 10 - s, pid, bid, page, text, title, label, ocr))
    if mean:
        fused = fuse_scores({x[1]: x[0] for x in scored if x[1] in in_words}, mean, way)
        scored = [(fused[x[1]],) + x[1:] for x in scored if x[1] in fused]
    scored.sort(key=lambda x: -x[0])
    seen, out = set(), []
    for sc, pid, bid, page, text, title, label, ocr in scored:
        if (bid, page) in seen:
            continue  # one result per page: the page is what's cited
        seen.add((bid, page))
        out.append({"book": bid, "title": title, "page": page, "label": label, "score": round(sc, 4),
                    "passage": text, "snippet": _snippet(text, qwords), "cite": f"[{title}, p. {label}]"})
        if ocr:  # read from a page picture (OCR): a number can be missing or misread — the AI checks the page picture
            out[-1]["scanned"] = True
        if len(out) >= limit:
            break
    return {"results": out}


def op_by_book(db, question: str, per_book: int = 2, books: int = 10, meaning=None) -> dict:
    """Each book, then combine: the best passages of every book that has something."""
    found = op_search(db, question, limit=200, meaning=meaning)["results"]
    groups: dict = {}
    for r in found:
        g = groups.setdefault(r["book"], {"book": r["book"], "title": r["title"], "results": []})
        if len(g["results"]) < per_book:
            g["results"].append(r)
    order = sorted(groups.values(), key=lambda g: -g["results"][0]["score"])
    total = db.execute("SELECT COUNT(*) FROM books").fetchone()[0]
    shown = order[:books]
    # LIB-U6: books with nothing are counted, never left out quietly ("15 other books: nothing about …")
    return {"books": shown, "books_in_library": total, "books_with_nothing": total - len(groups),
            "more_books_with_something": len(groups) - len(shown)}


# ---------- reading the AI's answer back ----------

_CITE = re.compile(r"\[([^\[\]]{1,220}?),\s*(?:p\.|pp\.|page|ص\.?|صفحة)\s*([0-9٠-٩§]+(?:\s*[-–]\s*[0-9٠-٩]+)?)\]")
_QUOTE = re.compile(r"[“\"«]([^”\"»]{4,600})[”\"»]")


def _find_book(db, title: str):
    t = fold(title)
    rows = db.execute("SELECT id, title, pages FROM books").fetchall()
    exact = [r for r in rows if fold(r[1]) == t]
    return exact[0] if len(exact) == 1 else None


def _sentences(answer: str) -> list:
    """Sentences, each with the citations that close it (a citation belongs to the sentence before it)."""
    keep: list = []

    def hide(m):
        keep.append(m.group(0))
        return f"\x00{len(keep) - 1}\x00"

    hidden = _QUOTE.sub(hide, _CITE.sub(hide, answer))  # "p. 5" or a quote's own full stop doesn't end a sentence
    parts = re.split(r"(?<=[.!?؟。])\s+|\n+", hidden)
    for _ in range(2):  # a quote hidden first can hold nothing hidden; a citation never holds a quote
        parts = [re.sub(r"\x00(\d+)\x00", lambda m: keep[int(m.group(1))], p) for p in parts]
    return [p for p in parts if p.strip()]


def op_check(db, answer: str) -> dict:
    problems, cited, each = [], [], []
    sents = _sentences(answer)
    for si, s in enumerate(sents):
        cites = list(_CITE.finditer(s))
        pages_text = []
        first_problem = len(problems)
        mine = []  # this sentence's citations, in order (LIB-U2: one 📖 chip each)
        for m in cites:
            mine.append({"cite": m.group(0), "sentence": si, "mark": clean(_CITE.sub("", s))[:600], "book": None,
                         "title": "", "page": "", "ok": True, "problem": ""})
            title, pg = clean(m.group(1)), m.group(2).translate(_DIGITS).replace(" ", "")
            b = _find_book(db, title)
            if not b:
                problems.append({"kind": "no_book", "sentence": si, "cite": m.group(0)})
                mine[-1].update(ok=False, problem="no_book")
                continue
            mine[-1].update(book=b[0], title=b[1], page=pg)
            if "-" in pg or "–" in pg:
                a, z = re.split(r"[-–]", pg)
                labels = [str(k) for k in range(int(a), int(z) + 1)] if a.isdigit() and z.isdigit() and int(a) <= int(z) and int(z) - int(a) <= 20 else []
            else:
                labels = [pg]
            got = []
            for lab in labels:
                row = db.execute("SELECT text, alt FROM pages WHERE book=? AND label=?", (b[0], lab)).fetchone()
                if row:
                    got.append(row)
            if not got:
                problems.append({"kind": "no_page", "sentence": si, "cite": m.group(0)})
                mine[-1].update(ok=False, problem="no_page")
                continue
            mine[-1]["page"] = labels[0]
            cited.append({"book": b[0], "title": b[1], "pages": labels})
            pages_text.extend(got)
        each.extend(mine)
        if not cites:
            continue
        if not pages_text:
            continue
        body = _CITE.sub("", s)
        # every honest reading of each cited page (see readings): a quote must be word-for-word in one of them
        texts = [r for t, a in pages_text for x in (t, a) if x for r in readings(x)]
        joined = [re.sub(r"\s+", " ", fold(x)) for x in texts]
        for q in _QUOTE.findall(body):
            want = re.sub(r"\s+", " ", fold(q)).strip()
            if not any(want in j for j in joined):
                problems.append({"kind": "quote_not_on_page", "sentence": si, "quote": q[:200]})
        have = numbers(" ".join(texts))
        for n in sorted(numbers(body)):
            if n not in have:
                problems.append({"kind": "number_not_on_page", "sentence": si, "number": n})
        # a wrong quote or number makes every citation of its sentence "not found on its page"
        why = next((p["kind"] for p in problems[first_problem:] if p["kind"] in ("quote_not_on_page", "number_not_on_page")), "")
        if why:
            for c in mine:
                if c["ok"]:
                    c.update(ok=False, problem=why)
    uncited = [i for i, s in enumerate(sents) if not _CITE.search(s) and (numbers(s) or _QUOTE.search(s))]
    # "all_right", not "ok": the program's own "ok" means "it ran" (a clash once hid every wrong citation)
    return {"all_right": not problems, "problems": problems, "cited": cited, "uncited_facts": uncited, "cites": each}


# ---------- the page as a picture, the cited words marked (LIB-U3) ----------

PICTURE_DIR = "pages"   # inside the library's folder: pictures can always be made again, so they are a cache
PICTURE_SCALE = 2.0     # 144 dpi: sharp on the laptop's screen
AGREE = 0.8             # the two readings share at least 80 % of their words (normal pages 100 %, scrambled ≤ 34 %)


def _folded_chars(text: str) -> tuple:
    """The page's text folded the same way as everything else, and for each folded letter the index of the page
    letter it came from (one page letter can fold to none, like tashkeel, or to two, like ﻻ → لا)."""
    out, where, space = [], [], True
    for i, c in enumerate(text):
        f = fold(c) if not c.isspace() else " "
        if not f.strip():
            if f == " " and not space:
                out.append(" ")
                where.append(i)
                space = True
            continue
        for ch in f:
            out.append(ch)
            where.append(i)
        space = False
    return "".join(out), where


def _find_span(page_text: str, mark: str) -> tuple:
    """(first letter, last letter, exact) of what to mark: the words themselves if they are on the page
    word-for-word, else the shortest stretch holding the most of their words (an AI sentence is often reworded)."""
    folded, where = _folded_chars(page_text)
    want = re.sub(r"\s+", " ", fold(mark)).strip()
    if not want or not folded:
        return None
    def edges(a: int, b: int) -> bool:  # starts and ends on a word's edge (not inside a longer word)
        return (a == 0 or not folded[a - 1].isalnum()) and (b == len(folded) - 1 or not folded[b + 1].isalnum())
    k = folded.find(want)
    while k >= 0:
        if edges(k, k + len(want) - 1):
            return where[k], where[k + len(want) - 1], True
        k = folded.find(want, k + 1)
    # the same letters with the spaces left out: a PDF can draw a gap inside a word (after ا in الصيانة, at big
    # sizes) or leave the gap between two words out. Still word-for-word if it starts and ends on a word's edge.
    flat = [(ch, i) for i, ch in enumerate(folded) if ch != " "]
    fs, ws = "".join(ch for ch, _ in flat), want.replace(" ", "")
    k = fs.find(ws) if len(ws) >= 6 else -1
    while k >= 0:
        a, b = flat[k][1], flat[k + len(ws) - 1][1]
        if edges(a, b):
            return where[a], where[b], True
        k = fs.find(ws, k + 1)
    toks = [(stem(m.group(0).replace(",", "")), m.start(), m.end() - 1) for m in _WORD.finditer(folded)]
    goal = {w for w in words(mark) if len(w) >= 3 or w.isdigit()}
    count: dict = {}
    for t in toks:
        count[t[0]] = count.get(t[0], 0) + 1
    # only the sentence's own words that are rare on this page ("the", "في" are everywhere and mark nothing)
    rare = {w for w in goal if 1 <= count.get(w, 0) <= 3}
    if not goal or len(rare) < max(2, (len(goal) + 1) // 2):
        return None  # fewer than half the words: nothing is marked rather than a wrong place
    seq = [t[0] for t in toks]
    least = max(2, (len(goal) + 1) // 2)
    # a word from somewhere else on the page can stretch the place: drop the word that stretches it most,
    # as long as at least half of the sentence's words are still there together
    while len(rare) > least and shortest_window(seq, rare) > len(rare) * 2 + 4:
        rare = min((rare - {w} for w in rare), key=lambda r: shortest_window(seq, r))
    size = shortest_window(seq, rare)
    if size > len(rare) * 2 + 4:
        return None  # the words are scattered over the page: no one place says it
    for i in range(0, len(seq) - size + 1):
        part = toks[i:i + size]
        if rare <= {t[0] for t in part}:
            hits = [t for t in part if t[0] in rare]
            return where[hits[0][1]], where[hits[-1][2]], False
    return None


def op_picture(db, lib_dir: str, book: int, label: str, mark: str) -> dict:
    row = db.execute("SELECT b.path, b.sha256, b.kind, p.page, p.alt FROM books b JOIN pages p ON p.book = b.id "
                     "WHERE b.id=? AND p.label=?", (book, str(label))).fetchone()
    if not row:
        raise Refused("no_page", f"{book}:{label}")
    path, fp, kind, page_no, alt = row
    if kind != "pdf":
        # Word and text books have no pages to draw: the screen shows the section's text with the words marked
        text = db.execute("SELECT text FROM pages WHERE book=? AND page=?", (book, page_no)).fetchone()[0]
        span = _find_span(text, mark) if mark else None
        return {"picture": "", "text": text, "span": [span[0], span[1] + 1] if span else [], "exact": bool(span and span[2]),
                "found": bool(span), "unsure": False, "width": 0, "height": 0, "marks": []}
    if not os.path.isfile(path) or sha(path) != fp:
        raise Refused("book_changed", os.path.basename(path)[:80])  # moved or edited since it was added
    import pypdfium2 as pdfium
    doc = pdfium.PdfDocument(path)
    try:
        page = doc[page_no - 1]
        tp = page.get_textpage()
        text, order = pdf_page_text(tp)
        # never mark a wrong place: if the two readings of this page disagree (PDFium's letter places are scrambled,
        # as on some fully vowelled pages), the page is shown with no mark and the screen says so
        a, b = set(words(text)), set(words(alt or ""))
        unsure = bool(alt and alt.strip()) and len(a & b) / max(1, len(a | b)) < AGREE
        span = _find_span(text, mark) if mark and not unsure else None
        boxes = []
        h = page.get_height()
        if span:
            for i in range(span[0], span[1] + 1):
                if text[i].isspace() or order[i] < 0:
                    continue
                l, b, r, t = tp.get_charbox(order[i])
                if r <= l or t <= b:
                    continue
                x0, y0, x1, y1 = l * PICTURE_SCALE, (h - t) * PICTURE_SCALE, r * PICTURE_SCALE, (h - b) * PICTURE_SCALE
                for bx in boxes:  # same line = the letters overlap up and down by at least half the smaller one
                    over = min(bx[3], y1) - max(bx[1], y0)
                    if over >= 0.5 * min(bx[3] - bx[1], y1 - y0):
                        bx[:] = [min(bx[0], x0), min(bx[1], y0), max(bx[2], x1), max(bx[3], y1)]
                        break
                else:
                    boxes.append([x0, y0, x1, y1])
        out_dir = os.path.join(lib_dir, PICTURE_DIR)
        os.makedirs(out_dir, exist_ok=True)
        png = os.path.join(out_dir, f"{fp[:16]}-{page_no}.png")
        if not os.path.isfile(png):
            img = page.render(scale=PICTURE_SCALE).to_pil()
            tmp = png + ".part"
            img.save(tmp, "PNG")
            os.replace(tmp, png)  # never a half-written picture
            size = img.size
        else:
            from PIL import Image
            with Image.open(png) as im:
                size = im.size
        tp.close()
        page.close()
    finally:
        doc.close()
    return {"picture": png, "width": size[0], "height": size[1], "marks": [[round(v, 1) for v in bx] for bx in boxes],
            "exact": bool(span and span[2]), "found": bool(boxes), "unsure": unsure}


# ---------- run ----------

SCAN_MAX = 2000
BOOK_ENDS = (".pdf", ".docx", ".txt", ".md")


def op_scan(db, folder: str) -> dict:
    """LIB-U9: the watched folder. new = book files in it that the library doesn't have (by content, so a copy or a
    renamed file isn't added twice); gone = books that were added from this folder and whose file is no longer there
    (they leave the library only after Ali says yes, in the app)."""
    folder = os.path.abspath(folder)
    if not os.path.isdir(folder):
        return {"new": [], "gone": [], "folder": False}
    known = {r[0]: r[1] for r in db.execute("SELECT path, sha256 FROM books WHERE kind != ?", (NOTES_KIND,))}
    have = set(known.values())
    new, seen = [], 0
    for root, dirs, files in os.walk(folder, followlinks=False):
        dirs[:] = sorted(d for d in dirs if not d.startswith("."))
        for f in sorted(files):
            if f.startswith((".", "~$")) or not f.lower().endswith(BOOK_ENDS):
                continue
            seen += 1
            if seen > SCAN_MAX:
                break
            p = os.path.join(root, f)
            if os.path.islink(p) or p in known:
                continue
            try:
                if sha(p) not in have:
                    new.append(p)
            except OSError:
                continue
    gone = [{"book": r[0], "title": r[1]} for r in db.execute("SELECT id, title, path FROM books WHERE kind != ? ORDER BY title", (NOTES_KIND,))
            if os.path.abspath(r[2]).startswith(folder + os.sep) and not os.path.exists(r[2])]
    return {"new": new, "gone": gone, "folder": True}


def run(spec: dict, lib_dir: str) -> dict:
    op = spec.get("op")
    db = open_db(lib_dir)
    try:
        if op == "add":
            files = spec.get("files") or []
            if not isinstance(files, list) or not all(isinstance(f, str) for f in files):
                raise Refused("bad_request", "files")
            return op_add(db, files, spec.get("titles") or {})
        if op == "add_notes":
            return op_add_notes(db, str(spec.get("name", ""))[:300], spec.get("source"), spec.get("notes"))
        if op == "remove":
            return op_remove(db, int(spec.get("book", -1)))
        if op == "list":
            return op_list(db)
        if op == "search":
            return op_search(db, str(spec.get("question", ""))[:2000], int(spec.get("limit", 8)), spec.get("meaning"), str(spec.get("way", "")))
        if op == "by_book":
            return op_by_book(db, str(spec.get("question", ""))[:2000], int(spec.get("per_book", 2)), int(spec.get("books", 10)), spec.get("meaning"))
        if op == "ocr":
            return op_ocr(db, int(spec.get("book", -1)), True, str(spec.get("ocr_dir", "")))
        if op == "offline":
            return op_offline(db)
        if op == "passage_keys":
            return op_passage_keys(db)
        if op == "passage_texts":
            ids = spec.get("ids") or []
            if not isinstance(ids, list):
                raise Refused("bad_request", "ids")
            return op_passage_texts(db, ids[:20_000])
        if op == "export":
            return op_export(db, int(spec.get("after", 0)), int(spec.get("limit", 1000)))
        if op == "picture":
            r = op_picture(db, lib_dir, int(spec.get("book", -1)), str(spec.get("page", "")), str(spec.get("mark", ""))[:2000])
            if spec.get("inline") and r["picture"]:
                import base64
                with open(r["picture"], "rb") as f:  # the screen shows it as-is (a PNG can't run anything)
                    r["data"] = "data:image/png;base64," + base64.b64encode(f.read()).decode()
            return r
        if op == "scan":
            return op_scan(db, str(spec.get("folder", "")))
        if op == "check":
            return op_check(db, str(spec.get("answer", ""))[:100_000])
        raise Refused("bad_request", str(op)[:40])
    finally:
        db.close()


def main() -> None:
    global PROGRESS
    lib_dir = sys.argv[1]
    try:
        spec = json.loads(sys.stdin.read() or "{}")
        if spec.get("progress"):
            # one line per step while books are read; the answer is always the LAST line
            def PROGRESS(page, pages, file=None, k=None, of=None):  # noqa: N802
                line = {"progress": {"page": page, "pages": pages}}
                if file is not None:
                    line["progress"] = {"file": file, "book": k, "books": of}
                sys.stdout.write(json.dumps(line, ensure_ascii=False) + "\n")
                sys.stdout.flush()
        out = {**run(spec, lib_dir), "ok": True}  # "ok" = it ran; an op's own answer can never overwrite it
    except Refused as ex:
        out = {"ok": False, "why": ex.code, "detail": ex.detail}
    sys.stdout.write(json.dumps(out, ensure_ascii=False))


if __name__ == "__main__":
    main()
