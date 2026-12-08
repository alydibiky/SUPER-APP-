"""Finding a page by meaning (Lesson 69): words alone vs meaning alone vs the two combined, measured honestly.

Each case builds a small library (2–6 books, 4–25 pages) from meaning_fixtures.json: the page that answers (English
or Arabic), its near misses (same words, no answer) on other pages, other topics' answers, and plain pages. The
question is one of six phrasings (English, formal Arabic, Egyptian, mixed, reworded English, reworded Arabic), with
HARD changes (extra spaces, tashkeel, Arabic-Indic digits, direction marks, UPPER case, cut-off end). The right page is
known HERE, from what the generator placed.

The meaning list is made the way Rust makes it (library_desk.rs): the question's fingerprint against every passage's,
cosine, the closest 200. Fingerprints come from the REAL model: SA_E5_URL (a llama-server with multilingual-e5-small,
`--embeddings --pooling mean`), cached in SA_E5_CACHE. Without SA_E5_URL the comparison prints SKIPPED.

  SA_E5_URL=http://127.0.0.1:8091 python3 -I test_meaning.py <from_seed> <n>
  python3 -m pytest -q test_meaning.py      (the always-run checks; the comparison when SA_E5_URL is set)
"""
from __future__ import annotations

import json
import math
import os
import pickle
import random
import sqlite3
import sys
import unittest
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import library as L  # noqa: E402

FX = json.load(open(os.path.join(HERE, "meaning_fixtures.json"), encoding="utf-8"))
TOPICS, FILL = FX["topics"], FX["fill"]
KINDS = ["en", "ar", "eg", "mixed", "reworded_en", "reworded_ar"]
K_MEANING = 200  # the closest passages Rust hands over (library_desk.rs MEANING_TOP)


def _pool() -> list:
    """A fixed pool of page texts (the same for every run): each answer / near miss with 0–2 plain paragraphs around it,
    and plain pages. Cases draw pages from it, so the real model fingerprints a few hundred texts, not millions."""
    r = random.Random(7)
    pages = []
    for t, tp in enumerate(TOPICS):
        for lang in (0, 1):
            for _ in range(3):
                before = r.sample(FILL, r.randint(0, 2))
                pages.append({"kind": "gold", "topic": t, "lang": lang, "text": " ".join(before + [tp["gold"][lang]] + r.sample(FILL, r.randint(0, 1)))})
        for n in tp["near"]:
            for _ in range(2):
                pages.append({"kind": "near", "topic": t, "text": " ".join(r.sample(FILL, r.randint(0, 2)) + [n])})
    for _ in range(120):
        pages.append({"kind": "plain", "topic": -1, "text": " ".join(r.sample(FILL, r.randint(1, 3)))})
    return pages


POOL = _pool()
AR_DIG = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")


def hard(q: str, r: random.Random) -> tuple:
    used = []
    if r.random() < 0.25:
        q = q.replace(" ", "  ") if r.random() < 0.5 else "  " + q + " \n"; used.append("space")
    if r.random() < 0.2 and any("؀" <= c <= "ۿ" for c in q):
        q = "".join(c + ("َ" if r.random() < 0.15 and "ء" <= c <= "ي" else "") for c in q); used.append("tashkeel")
    if r.random() < 0.2:
        q = q.translate(AR_DIG); used.append("digits")
    if r.random() < 0.15:
        q = "‏" + q + "‎"; used.append("marks")
    if r.random() < 0.15:
        q = q.upper(); used.append("upper")
    if r.random() < 0.1 and len(q.split()) > 4:
        q = " ".join(q.split()[:-1]); used.append("cut")
    if r.random() < 0.1:
        q = q + r.choice([" ?", "؟", " 🙏", " please", " لو سمحت"]); used.append("tail")
    return q, "+".join(used) or "-"


def make_case(seed: int) -> dict:
    r = random.Random(seed)
    t = r.randrange(len(TOPICS))
    kind_i = r.randrange(len(KINDS))
    q, how = hard(TOPICS[t]["asks"][kind_i], r)
    gold = r.choice([p for p in POOL if p["kind"] == "gold" and p["topic"] == t])
    near = [p for p in POOL if p["kind"] == "near" and p["topic"] == t]
    others = [p for p in POOL if p["kind"] == "gold" and p["topic"] != t]
    plain = [p for p in POOL if p["kind"] == "plain"]
    n_books = r.randint(2, 6)
    books = [{"title": f"Book {chr(65 + i)}", "pages": [p["text"] for p in r.sample(plain, r.randint(4, 25))]} for i in range(n_books)]
    extra = r.sample(near, r.randint(1, len(near))) + r.sample(others, r.randint(2, 10))
    for p in extra:
        b = r.choice(books)
        b["pages"].insert(r.randint(0, len(b["pages"])), p["text"])
    tb = r.randrange(n_books)
    at = r.randint(0, len(books[tb]["pages"]))
    books[tb]["pages"].insert(at, gold["text"])
    # the same answer text can't also sit on another page (a near miss or other topic is never the same text)
    return {"q": q, "kind": KINDS[kind_i], "hard": how, "books": books, "target": (tb, at + 1), "topic": t,
            "cross": (gold["lang"] == 0) != (KINDS[kind_i] in ("en", "reworded_en")), "lang": gold["lang"]}


def build(db, case: dict) -> list:
    return [L.insert_book(db, b["title"], f"/gen/{i}", f"sha-{i}", "pdf", [(str(k + 1), t) for k, t in enumerate(b["pages"])])[0]
            for i, b in enumerate(case["books"])]


def cosine(a, b) -> float:
    d = na = nb = 0.0
    for x, y in zip(a, b):
        d += x * y; na += x * x; nb += y * y
    return d / math.sqrt(na * nb) if na and nb else 0.0


class Model:
    """The real meaning model through llama-server, with a cache (the e5 prefixes, as meaning.rs as_query/as_passage)."""

    def __init__(self, url: str, cache: str):
        self.url, self.cache_file = url.rstrip("/"), cache
        self.cache = pickle.load(open(cache, "rb")) if cache and os.path.exists(cache) else {}

    def get(self, texts: list) -> list:
        todo = list(dict.fromkeys(t for t in texts if t not in self.cache))
        for k in range(0, len(todo), 64):
            part = todo[k:k + 64]
            req = urllib.request.Request(self.url + "/v1/embeddings", data=json.dumps({"input": part}).encode(),
                                         headers={"Content-Type": "application/json"})
            data = json.loads(urllib.request.urlopen(req, timeout=120).read())["data"]
            for d in data:
                self.cache[part[d["index"]]] = d["embedding"]
        return [self.cache[t] for t in texts]

    def save(self):
        if self.cache_file:
            pickle.dump(self.cache, open(self.cache_file, "wb"))


import re as _re
import unicodedata as _ud
_MARKS = _re.compile("[\u064b-\u065f\u0670\u0640\u200b-\u200f\u202a-\u202e\u2066-\u2069\ufeff]")


def for_model(s: str) -> str:
    """What the meaning model is given (library_desk.rs for_meaning): the same letters, lower case, no tashkeel /
    tatweel / hidden direction marks, one space. (Ali's own words are still what the screen shows.)"""
    if os.environ.get("SA_RAW") == "1":
        return " ".join(s.split())
    return " ".join(_MARKS.sub("", _ud.normalize("NFKC", s)).lower().split())


def as_query(q: str) -> str:
    return "query: " + for_model(q)


def as_passage(p: str) -> str:
    return "passage: " + for_model(p)


def run(start: int, n: int, model: Model) -> dict:
    tally = {w: {"top1": 0, "top3": 0} for w in L.WAYS}
    by_kind = {k: {w: 0 for w in L.WAYS} for k in KINDS + ["cross", "same"]}
    count = {k: 0 for k in KINDS + ["cross", "same"]}
    shapes = set()
    for seed in range(start, start + n):
        c = make_case(seed)
        db = L.prepare(sqlite3.connect(":memory:"))
        try:
            ids = build(db, c)
            want = (ids[c["target"][0]], c["target"][1])
            rows = db.execute("SELECT id, text FROM passages").fetchall()
            vecs = model.get([as_passage(t) for _, t in rows])
            qv = model.get([as_query(c["q"])])[0]
            close = sorted(((pid, cosine(qv, v)) for (pid, _), v in zip(rows, vecs)), key=lambda x: -x[1])[:K_MEANING]
            shapes.add((c["kind"], c["hard"], len(c["books"]), c["lang"], c["topic"]))
            count[c["kind"]] += 1
            count["cross" if c["cross"] else "same"] += 1
            for w in L.WAYS:
                got = [(x["book"], x["page"]) for x in L.op_search(db, c["q"], 3, [list(x) for x in close], w)["results"]]
                if got[:1] == [want]:
                    tally[w]["top1"] += 1
                    by_kind[c["kind"]][w] += 1
                    by_kind["cross" if c["cross"] else "same"][w] += 1
                if want in got[:3]:
                    tally[w]["top3"] += 1
        finally:
            db.close()
    model.save()
    pct = lambda a, b: round(100.0 * a / b, 1) if b else None  # noqa: E731
    return {"n": n, "shapes": len(shapes),
            "ways": {w: {"top1": pct(v["top1"], n), "top3": pct(v["top3"], n)} for w, v in tally.items()},
            "top1_by_kind": {k: {w: pct(v, count[k]) for w, v in by_kind[k].items()} for k in by_kind}, "count": count}


class Always(unittest.TestCase):
    """Run every time (no model needed)."""

    def test_fuse(self):
        w = {1: 30.0, 2: 20.0, 3: 10.0}
        m = {3: 0.9, 4: 0.8, 1: 0.5}
        self.assertEqual(L.fuse_scores(w, m, "words"), w)
        self.assertEqual(max(L.fuse_scores(w, m, "meaning"), key=L.fuse_scores(w, m, "meaning").get), 3)
        f = L.fuse_scores(w, m, "rrf")
        self.assertEqual(set(f), {1, 2, 3, 4}, "a passage found only by meaning is kept")
        self.assertGreater(f[1], f[2], "first in words and third in meaning beats second in words, absent in meaning")
        self.assertGreater(L.fuse_scores(w, m, "rrf2")[4], L.fuse_scores(w, m, "rrf")[4])
        b = L.fuse_scores(w, m, "blend")
        self.assertGreater(b[3], b[1], "blend: meaning decides")
        self.assertEqual(L.fuse_scores(w, {}, "rrf"), w, "no meaning list → words alone")

    def test_search_with_meaning_list(self):
        db = L.prepare(sqlite3.connect(":memory:"))
        L.insert_book(db, "Manual", "/m", "s1", "pdf", [("1", TOPICS[0]["gold"][1]), ("2", FILL[0]), ("3", TOPICS[0]["near"][0])])
        rows = dict((t[:20], pid) for pid, t in db.execute("SELECT id, text FROM passages"))
        gold = next(pid for k, pid in rows.items() if k.startswith(TOPICS[0]["gold"][1][:20]))
        # an English question shares no word with the Arabic answer: words alone can't find it; the meaning list can
        q = "is it okay to set up the crane on soft soil"
        self.assertNotIn(1, [x["page"] for x in L.op_search(db, q, 3, None)["results"]])
        # as Rust sends it: every passage of a small library is in the list (the closest 200)
        near = next(pid for k, pid in rows.items() if k.startswith(TOPICS[0]["near"][0][:20]))
        res = L.op_search(db, q, 3, [[gold, 0.91], [rows[FILL[0][:20]], 0.4], [near, 0.35]])["results"]
        self.assertEqual(res[0]["page"], 1)
        self.assertEqual(res[0]["cite"], "[Manual, p. 1]")
        # bad items in the list are skipped, never a crash; no words and no list → nothing
        self.assertEqual(L.op_search(db, q, 3, [["x", "y"], [gold]])["results"], L.op_search(db, q, 3, None)["results"])  # → words only
        self.assertEqual(L.op_search(db, "؟؟", 3, None)["results"], [])
        # the keys and texts Rust reads
        keys = L.op_passage_keys(db)["keys"]
        self.assertEqual(len(keys), 3)
        self.assertEqual(keys[0][1], L.passage_key(L.op_passage_texts(db, [keys[0][0]])["texts"][str(keys[0][0])]))
        # by_book takes the list too
        bb = L.op_by_book(db, q, meaning=[[gold, 0.9]])
        self.assertEqual(bb["books"][0]["results"][0]["page"], 1)

    def test_generator_places_the_answer_where_it_says(self):
        for seed in range(1, 400):
            c = make_case(seed)
            b, p = c["target"]
            gold_texts = [g for g in TOPICS[c["topic"]]["gold"]]
            self.assertTrue(any(g in c["books"][b]["pages"][p - 1] for g in gold_texts), seed)


@unittest.skipUnless(os.environ.get("SA_E5_URL"), "SKIPPED: set SA_E5_URL to a llama-server with multilingual-e5-small")
class RealModel(unittest.TestCase):
    def test_meaning_way_is_the_measured_best(self):
        m = Model(os.environ["SA_E5_URL"], os.environ.get("SA_E5_CACHE", ""))
        r = run(1, int(os.environ.get("SA_MEANING_N", "1000")), m)
        best = max(L.WAYS, key=lambda w: (r["ways"][w]["top1"], r["ways"][w]["top3"]))
        mine = r["ways"][L.MEANING_WAY]
        self.assertLessEqual(r["ways"][best]["top1"] - mine["top1"], 1.0, f"{L.MEANING_WAY} is not the best: {r['ways']}")
        self.assertGreater(mine["top1"], r["ways"]["words"]["top1"], "meaning must help, or it stays off")


if __name__ == "__main__":
    a, n = int(sys.argv[1]), int(sys.argv[2])
    print(json.dumps(run(a, n, Model(os.environ["SA_E5_URL"], os.environ.get("SA_E5_CACHE", ""))), ensure_ascii=False))
