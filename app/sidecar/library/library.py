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
SCHEMA = 1


class Refused(Exception):
    def __init__(self, code: str, detail: str = ""):
        super().__init__(code)
        self.code, self.detail = code, detail


# ---------- reading the way a reader sees it ----------

_TASHKEEL = re.compile("[ؐ-ًؚ-ٰٟۖ-ۭـ]")  # harakat, Quranic marks, tatweel
_MARKS = re.compile("[​-‏‪-‮⁦-⁩﻿­]")       # direction marks, zero-width, soft hyphen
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
            page INTEGER NOT NULL, label TEXT NOT NULL, text TEXT NOT NULL, PRIMARY KEY(book, page));
        CREATE TABLE IF NOT EXISTS passages(id INTEGER PRIMARY KEY, book INTEGER NOT NULL REFERENCES books(id)
            ON DELETE CASCADE, page INTEGER NOT NULL, text TEXT NOT NULL);
        CREATE VIRTUAL TABLE IF NOT EXISTS passage_words USING fts5(words, tokenize='unicode61 remove_diacritics 0');
    """)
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


def read_pages(path: str, kind: str) -> list:
    """[(label, text)] — one entry per page. Word and text files have no pages: every ~500 words is called a
    'section' and labelled §1, §2… so a citation still points to one place."""
    if kind == "pdf":
        import pypdfium2 as pdfium
        doc = pdfium.PdfDocument(path)
        try:
            n = len(doc)
            if n > MAX_PAGES:
                raise Refused("too_many_pages", str(n))
            out = []
            for i in range(n):
                p = doc[i]
                tp = p.get_textpage()
                out.append((str(i + 1), tp.get_text_bounded()))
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
        return [("§1", "")]
    return [(f"§{k // 500 + 1}", " ".join(ws[k:k + 500])) for k in range(0, len(ws), 500)]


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
    empty = sum(1 for _, t in pages if len(words(t)) < 3)
    with db:
        cur = db.execute("INSERT INTO books(title, path, sha256, kind, pages, empty_pages, added) "
                         "VALUES (?,?,?,?,?,?,datetime('now'))", (title, path, fp, kind, len(pages), empty))
        bid = cur.lastrowid
        for i, (label, t) in enumerate(pages, start=1):
            db.execute("INSERT INTO pages VALUES (?,?,?,?)", (bid, i, label, clean(t)))
            for ptxt in passages_of(t):
                pc = db.execute("INSERT INTO passages(book, page, text) VALUES (?,?,?)", (bid, i, ptxt))
                db.execute("INSERT INTO passage_words(rowid, words) VALUES (?,?)", (pc.lastrowid, " ".join(words(ptxt))))
    return bid, empty


def op_add(db, files: list, titles: dict) -> dict:
    added, same, refused = [], [], []
    for path in files:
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
              "file_ok": os.path.isfile(r[6]) and sha(r[6]) == r[7]}
             for r in db.execute("SELECT id, title, kind, pages, empty_pages, added, path, sha256 FROM books ORDER BY title")]
    return {"books": books}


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


def op_search(db, question: str, limit: int = 8) -> dict:
    mq = _match_query(question)
    if not mq:
        return {"results": []}
    qwords = set(words(question))
    rows = db.execute("SELECT p.id, p.book, p.page, p.text, b.title, pg.label, bm25(passage_words) AS s "
                      "FROM passage_words JOIN passages p ON p.id = passage_words.rowid "
                      "JOIN books b ON b.id = p.book JOIN pages pg ON pg.book = p.book AND pg.page = p.page "
                      "WHERE passage_words MATCH ? ORDER BY s LIMIT ?", (mq, max(limit * 25, 200))).fetchall()
    # more of the question's different words on the passage beats one word many times (bm25 alone can't see that);
    # a rare word counts more than a common one ("في", "the"): each word weighs log(passages / passages that have it)
    total = db.execute("SELECT COUNT(*) FROM passages").fetchone()[0] or 1
    weight = {}
    for w in qwords:
        if w.replace('"', ""):
            have_w = db.execute("SELECT COUNT(*) FROM passage_words WHERE passage_words MATCH ?",
                                ('"' + w.replace('"', "") + '"',)).fetchone()[0]
            weight[w] = math.log((total + 1) / (have_w + 0.5)) if have_w else 0.0
    full = sum(weight.values()) or 1.0
    scored = []
    for pid, bid, page, text, title, label, s in rows:
        seq = words(text)
        have = set(seq)
        cover = sum(v for w, v in weight.items() if w in have) / full
        # words written together beat the same words scattered over the passage
        rare = {w for w in have & qwords if weight.get(w, 0) >= 1.0}  # common words ("في", "the") are everywhere
        # how much of the question is written close together (2 words of slack for a number or a small word)
        near = (sum(weight[w] for w in rare) / full) * min(1.0, (len(rare) + 2) / shortest_window(seq, rare)) if rare else 0.0
        scored.append((cover * 20 + near * 10 - s, pid, bid, page, text, title, label))
    scored.sort(key=lambda x: -x[0])
    seen, out = set(), []
    for sc, pid, bid, page, text, title, label in scored:
        if (bid, page) in seen:
            continue  # one result per page: the page is what's cited
        seen.add((bid, page))
        out.append({"book": bid, "title": title, "page": page, "label": label, "score": round(sc, 4),
                    "passage": text, "snippet": _snippet(text, qwords), "cite": f"[{title}, p. {label}]"})
        if len(out) >= limit:
            break
    return {"results": out}


def op_by_book(db, question: str, per_book: int = 2, books: int = 10) -> dict:
    """Each book, then combine: the best passages of every book that has something."""
    found = op_search(db, question, limit=200)["results"]
    groups: dict = {}
    for r in found:
        g = groups.setdefault(r["book"], {"book": r["book"], "title": r["title"], "results": []})
        if len(g["results"]) < per_book:
            g["results"].append(r)
    order = sorted(groups.values(), key=lambda g: -g["results"][0]["score"])
    return {"books": order[:books]}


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
    problems, cited = [], []
    sents = _sentences(answer)
    for si, s in enumerate(sents):
        cites = list(_CITE.finditer(s))
        pages_text = []
        for m in cites:
            title, pg = clean(m.group(1)), m.group(2).translate(_DIGITS).replace(" ", "")
            b = _find_book(db, title)
            if not b:
                problems.append({"kind": "no_book", "sentence": si, "cite": m.group(0)})
                continue
            if "-" in pg or "–" in pg:
                a, z = re.split(r"[-–]", pg)
                labels = [str(k) for k in range(int(a), int(z) + 1)] if a.isdigit() and z.isdigit() and int(a) <= int(z) and int(z) - int(a) <= 20 else []
            else:
                labels = [pg]
            got = []
            for lab in labels:
                row = db.execute("SELECT text FROM pages WHERE book=? AND label=?", (b[0], lab)).fetchone()
                if row:
                    got.append(row[0])
            if not got:
                problems.append({"kind": "no_page", "sentence": si, "cite": m.group(0)})
                continue
            cited.append({"book": b[0], "title": b[1], "pages": labels})
            pages_text.extend(got)
        if not cites:
            continue
        if not pages_text:
            continue
        body = _CITE.sub("", s)
        joined = fold(" ".join(pages_text))
        joined_sp = re.sub(r"\s+", " ", joined)
        for q in _QUOTE.findall(body):
            if re.sub(r"\s+", " ", fold(q)).strip() not in joined_sp:
                problems.append({"kind": "quote_not_on_page", "sentence": si, "quote": q[:200]})
        have = numbers(" ".join(pages_text))
        for n in sorted(numbers(body)):
            if n not in have:
                problems.append({"kind": "number_not_on_page", "sentence": si, "number": n})
    uncited = [i for i, s in enumerate(sents) if not _CITE.search(s) and (numbers(s) or _QUOTE.search(s))]
    return {"ok": not problems, "problems": problems, "cited": cited, "uncited_facts": uncited}


# ---------- run ----------

def run(spec: dict, lib_dir: str) -> dict:
    op = spec.get("op")
    db = open_db(lib_dir)
    try:
        if op == "add":
            files = spec.get("files") or []
            if not isinstance(files, list) or not all(isinstance(f, str) for f in files):
                raise Refused("bad_request", "files")
            return op_add(db, files, spec.get("titles") or {})
        if op == "remove":
            return op_remove(db, int(spec.get("book", -1)))
        if op == "list":
            return op_list(db)
        if op == "search":
            return op_search(db, str(spec.get("question", ""))[:2000], int(spec.get("limit", 8)))
        if op == "by_book":
            return op_by_book(db, str(spec.get("question", ""))[:2000], int(spec.get("per_book", 2)), int(spec.get("books", 10)))
        if op == "check":
            return op_check(db, str(spec.get("answer", ""))[:100_000])
        raise Refused("bad_request", str(op)[:40])
    finally:
        db.close()


def main() -> None:
    lib_dir = sys.argv[1]
    try:
        spec = json.loads(sys.stdin.read() or "{}")
        out = {"ok": True, **run(spec, lib_dir)}
    except Refused as ex:
        out = {"ok": False, "why": ex.code, "detail": ex.detail}
    sys.stdout.write(json.dumps(out, ensure_ascii=False))


if __name__ == "__main__":
    main()
