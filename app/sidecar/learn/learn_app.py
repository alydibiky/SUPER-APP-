"""The Learn screen's helper (Ali's OK LN-U1–U6, mockups/studio_learn_auto_combined.html). One JSON request on stdin,
one JSON answer on stdout. The cards and their dates are cards.py (FSRS, tested); this adds what the screen needs:

- lessons like language apps (LN-U2): the AI writes them, `lesson_problems` (code) checks every exercise has exactly one
  right answer before Ali sees it; `grade` decides right / almost / wrong (an answer typed without Turkish letters is
  "almost": right, with the letters shown);
- cards made from anything (LN-U4): `card_problems` checks the AI's card (front, back, sizes, tags, not a duplicate);
- tags and an example per card (the "My cards" grid, LN-U1), search by anything;
- the morning count (new + review today) and the streak: days in a row with at least one card answered or one lesson
  finished, in Ali's own day (Africa/Cairo) (LN-U5);
- the next card with what each button would do (Again 1 min · Hard 5½ min · Good 10 min · Easy 8 days for a new
  card, LN-U3), straight from the scheduler.
"""
from __future__ import annotations

import json
import os
import unicodedata
import sys
from datetime import datetime, timedelta, timezone

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cards as C  # noqa: E402
from fsrs import Card  # noqa: E402

TYPES = ("pick", "order", "type", "match")
WORDS_PER_LESSON = 5
TR_PLAIN = str.maketrans({"ş": "s", "Ş": "s", "ı": "i", "İ": "i", "ğ": "g", "Ğ": "g", "ç": "c", "Ç": "c", "ö": "o", "Ö": "o", "ü": "u", "Ü": "u", "â": "a", "î": "i", "û": "u"})


def key(s: str) -> str:
    """How answers are compared: the card rules (spaces, invisible marks, case), and Turkish capital İ is plain i
    (Python lowercases "İ" to "i" + a hidden dot, so "iki" would not equal "İki")."""
    return C.same_text(s.replace("İ", "i"))


def plain(s: str) -> str:
    """Typed on a keyboard without Turkish letters: ş→s, ı→i, ğ→g, ç→c, ö→o, ü→u (and the same text rules)."""
    return unicodedata.normalize("NFC", key(s).translate(TR_PLAIN)).strip(" .,!?;:¿¡")


def _text(x, most=200) -> bool:
    return isinstance(x, str) and 0 < len(C.same_text(x)) and len(x) <= most


# ---- lessons ----------------------------------------------------------------------------------------------------
def lesson_problems(L) -> list[str]:
    """Every problem with a lesson the AI wrote; empty = Ali may take it. Each says what to fix."""
    p: list[str] = []
    if not isinstance(L, dict):
        return ["not_a_lesson"]
    for k in ("id", "unit", "title"):
        if not _text(L.get(k), 80):
            p.append(f"{k}_missing")
    words = L.get("words")
    if not isinstance(words, list) or len(words) != WORDS_PER_LESSON:
        p.append(f"words_must_be_{WORDS_PER_LESSON}")
        words = words if isinstance(words, list) else []
    fronts: dict[str, str] = {}
    for i, w in enumerate(words):
        if not isinstance(w, dict) or not all(_text(w.get(k)) for k in ("front", "back", "example")):
            p.append(f"word_{i + 1}_needs_front_back_example")
            continue
        f = C.same_text(w["front"])
        if f in fronts:
            p.append(f"word_{i + 1}_twice")
        fronts[f] = C.same_text(w["back"])
    ex = L.get("exercises")
    if not isinstance(ex, list) or not 4 <= len(ex) <= 12:
        p.append("exercises_4_12")
        ex = ex if isinstance(ex, list) else []
    for i, e in enumerate(ex):
        n = f"exercise_{i + 1}"
        if not isinstance(e, dict) or e.get("type") not in TYPES:
            p.append(f"{n}_type")
            continue
        t = e["type"]
        if t == "pick":
            opts = e.get("options")
            if not _text(e.get("q")) or not isinstance(opts, list) or not 2 <= len(opts) <= 6 or not all(_text(o) for o in opts):
                p.append(f"{n}_pick_needs_q_and_2_6_options")
                continue
            keys = [C.same_text(o) for o in opts]
            if len(set(keys)) != len(keys):
                p.append(f"{n}_options_twice")
            if keys.count(C.same_text(e.get("answer") or "")) != 1:
                p.append(f"{n}_answer_not_one_option")
            q = C.same_text(e["q"])
            if q in fronts and C.same_text(e.get("answer") or "") != fronts[q]:
                p.append(f"{n}_answer_is_not_the_meaning")
            # one right answer: no other option is also a meaning of the asked word (or the word for the asked meaning)
            right = {fronts[q]} if q in fronts else set()
            right |= {f for f, b in fronts.items() if b == q}
            if sum(1 for k in keys if k in right) > 1:
                p.append(f"{n}_two_right_options")
        elif t == "order":
            toks, ans = e.get("tokens"), e.get("answer")
            if not _text(ans) or not isinstance(toks, list) or not all(_text(x, 60) for x in toks):
                p.append(f"{n}_order_needs_tokens_and_answer")
                continue
            if sorted(C.same_text(x) for x in toks) != sorted(C.same_text(ans).split(" ")):
                p.append(f"{n}_tokens_are_not_the_answer")
            if len(toks) < 2:
                p.append(f"{n}_order_needs_2_tokens")
        elif t == "type":
            if not _text(e.get("q")) or not _text(e.get("answer")):
                p.append(f"{n}_type_needs_q_and_answer")
        elif t == "match":
            pairs = e.get("pairs")
            if not isinstance(pairs, list) or not 2 <= len(pairs) <= 6 or not all(isinstance(x, list) and len(x) == 2 and _text(x[0]) and _text(x[1]) for x in pairs):
                p.append(f"{n}_match_needs_2_6_pairs")
                continue
            left, right = [C.same_text(x[0]) for x in pairs], [C.same_text(x[1]) for x in pairs]
            if len(set(left)) != len(left) or len(set(right)) != len(right):
                p.append(f"{n}_match_not_one_to_one")
            for a, b in zip(left, right):
                if a in fronts and fronts[a] != b:
                    p.append(f"{n}_pair_wrong_meaning")
    return p


def grade(e: dict, given) -> str:
    """right / almost / wrong (code decides; the model is never asked)."""
    t = e["type"]
    if t == "match":
        want = {(key(a), key(b)) for a, b in e["pairs"]}
        got = {(key(a), key(b)) for a, b in (given or [])} if isinstance(given, list) else set()
        return "right" if got == want else "wrong"
    if not isinstance(given, str):
        return "wrong"
    answers = [e["answer"]] + [a for a in e.get("accept", []) if isinstance(a, str)]
    g = key(given).strip(" .,!?;:¿¡")
    if any(g == key(a).strip(" .,!?;:¿¡") for a in answers):
        return "right"
    if t in ("type", "order") and any(plain(given) == plain(a) for a in answers):
        return "almost"
    return "wrong"


# ---- cards made from anything -----------------------------------------------------------------------------------
def card_problems(c, deck: "C.Deck", name: str) -> list[str]:
    p: list[str] = []
    if not isinstance(c, dict):
        return ["not_a_card"]
    if not _text(c.get("front")):
        p.append("front_1_200")
    if not _text(c.get("back")):
        p.append("back_1_200")
    if c.get("example") is not None and not (isinstance(c["example"], str) and len(c["example"]) <= 300):
        p.append("example_300")
    tags = c.get("tags", [])
    if not isinstance(tags, list) or len(tags) > 6 or not all(_text(t, 24) for t in tags):
        p.append("tags_up_to_6")
    if not p:
        key = C.same_text(c["front"]) + "␟" + C.same_text(c["back"])
        if deck.db.execute("SELECT 1 FROM cards WHERE deck=? AND key=?", (name, key)).fetchone():
            p.append("already_in_your_cards")
    return p


# ---- the deck with what the screen needs --------------------------------------------------------------------------
class Learn:
    def __init__(self, path: str, tz: str = "Africa/Cairo"):
        self.d = C.Deck(path, tz)
        self.d.db.executescript("""
            CREATE TABLE IF NOT EXISTS meta(card INTEGER PRIMARY KEY, tags TEXT NOT NULL DEFAULT '[]', example TEXT NOT NULL DEFAULT '');
            CREATE TABLE IF NOT EXISTS lessons(id TEXT PRIMARY KEY, deck TEXT NOT NULL, unit TEXT NOT NULL, n INTEGER NOT NULL,
              data TEXT NOT NULL, done TEXT);
        """)

    def close(self):
        self.d.close()

    def local_day(self, t: str | datetime) -> str:
        dt = datetime.fromisoformat(t) if isinstance(t, str) else t
        return C.utc(dt).astimezone(self.d.tz).date().isoformat()

    def add(self, deck: str, c: dict, now: datetime, source: str = "") -> dict:
        p = card_problems(c, self.d, deck)
        if p:
            return {"added": False, "problems": p}
        cid, added = self.d.add(deck, c["front"], c["back"], now, source)
        with self.d.db:
            self.d.db.execute("INSERT OR REPLACE INTO meta(card, tags, example) VALUES(?,?,?)",
                              (cid, json.dumps([t.strip() for t in c.get("tags", [])], ensure_ascii=False), (c.get("example") or "").strip()))
        return {"added": added, "id": cid, "problems": []}

    def is_new(self, cid: int) -> bool:
        return self.d.db.execute("SELECT 1 FROM reviews WHERE card=? LIMIT 1", (cid,)).fetchone() is None

    def counts(self, deck: str, now: datetime) -> dict:
        ids = self.d.due_today(deck, now)
        new = sum(1 for i in ids if self.is_new(i))
        return {"new": new, "review": len(ids) - new, "total": len(ids)}

    def streak(self, now: datetime) -> int:
        days = {self.local_day(r[0]) for r in self.d.db.execute("SELECT at FROM reviews")}
        days |= {self.local_day(r[0]) for r in self.d.db.execute("SELECT done FROM lessons WHERE done IS NOT NULL")}
        today = C.utc(now).astimezone(self.d.tz).date()
        day = today if today.isoformat() in days else today - timedelta(days=1)  # today still counts until midnight
        n = 0
        while day.isoformat() in days:
            n += 1
            day -= timedelta(days=1)
        return n

    def preview(self, cid: int, now: datetime) -> dict:
        """What each button would do, in seconds from now (straight from the scheduler; nothing is saved)."""
        card = self.d.card(cid)
        out = {}
        for name, r in C.RATINGS.items():
            nxt, _ = self.d.s.review_card(Card.from_json(card.to_json()), r, C.utc(now))
            out[name] = round((nxt.due - C.utc(now)).total_seconds())
        return out

    def card_view(self, cid: int) -> dict:
        r = self.d.db.execute("SELECT c.id, c.front, c.back, c.source, c.due, c.created, coalesce(m.tags,'[]'), coalesce(m.example,'') "
                              "FROM cards c LEFT JOIN meta m ON m.card=c.id WHERE c.id=?", (cid,)).fetchone()
        return {"id": r[0], "front": r[1], "back": r[2], "source": r[3], "due": r[4], "created": r[5], "tags": json.loads(r[6]), "example": r[7], "new": self.is_new(r[0])}

    def cards(self, deck: str, q: str = "") -> list[dict]:
        out = [self.card_view(i) for i in reversed(self.d.ids(deck))]  # newest first, like mymind
        if C.same_text(q):
            words = C.same_text(q).split(" ")
            hay = lambda c: C.same_text(" ".join([c["front"], c["back"], c["example"], c["source"], *c["tags"]]))  # noqa: E731
            out = [c for c in out if all(w in hay(c) or plain(w) in plain(hay(c)) for w in words)]
        return out

    def next(self, deck: str, now: datetime) -> dict | None:
        ids = self.d.due_now(deck, now)
        if not ids:
            return None
        return {**self.card_view(ids[0]), "after": self.preview(ids[0], now)}

    # lessons
    def save_lesson(self, deck: str, L: dict) -> dict:
        p = lesson_problems(L)
        if p:
            return {"saved": False, "problems": p}
        n = self.d.db.execute("SELECT count(*) FROM lessons WHERE deck=? AND unit=?", (deck, L["unit"])).fetchone()[0]
        with self.d.db:
            self.d.db.execute("INSERT OR IGNORE INTO lessons(id, deck, unit, n, data, done) VALUES(?,?,?,?,?,NULL)",
                              (L["id"], deck, L["unit"], n + 1, json.dumps(L, ensure_ascii=False)))
        return {"saved": True, "problems": []}

    def lessons(self, deck: str) -> list[dict]:
        return [{"id": r[0], "unit": r[1], "n": r[2], "title": json.loads(r[3])["title"], "done": r[4]}
                for r in self.d.db.execute("SELECT id, unit, n, data, done FROM lessons WHERE deck=? ORDER BY rowid", (deck,))]

    def lesson(self, lid: str) -> dict | None:
        r = self.d.db.execute("SELECT data FROM lessons WHERE id=?", (lid,)).fetchone()
        return json.loads(r[0]) if r else None

    def finish(self, deck: str, lid: str, now: datetime) -> dict:
        """A finished lesson: its 5 words become cards (with their example), and today counts for the streak."""
        L = self.lesson(lid)
        if L is None:
            return {"done": False}
        added = 0
        for w in L["words"]:
            back = w["back"] + (f" · {w['ar']}" if _text(w.get("ar")) else "")
            r = self.add(deck, {"front": w["front"], "back": back, "example": w["example"], "tags": [L["unit"]]}, now, f"Lesson: {L['title']}")
            added += 1 if r.get("added") else 0
        with self.d.db:
            self.d.db.execute("UPDATE lessons SET done=coalesce(done, ?) WHERE id=?", (C.utc(now).isoformat(), lid))
        return {"done": True, "added": added}


def run(req: dict) -> dict:
    now = datetime.fromisoformat(req["now"]) if req.get("now") else datetime.now(timezone.utc)
    cmd, deck = req.get("cmd"), req.get("deck") or "Turkish"
    if cmd == "lesson_check":  # no file needed
        return {"ok": True, "out": {"problems": lesson_problems(req.get("lesson"))}}
    if cmd == "read_photo":  # LN-U4: a photo of a sign → its words, read by the OCR pack (the same reader as the library)
        sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "library"))
        import library as LB  # noqa: E402
        try:
            text = LB.ocr_image(LB._ocr_engine(req["ocr_dir"]), req["image"])
        except LB.Refused as e:
            return {"ok": False, "refused": str(e.args[0]) if e.args else "no_ocr_pack"}
        return {"ok": True, "out": {"text": text}}
    if cmd == "grade":
        return {"ok": True, "out": {"grade": grade(req["exercise"], req.get("given"))}}
    L = Learn(req["db"], req.get("tz") or "Africa/Cairo")
    try:
        if cmd == "view":
            if not L.lessons(deck) and deck == "Turkish":  # the first lessons come with the app (checked like any other)
                with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "starter_tr.json"), encoding="utf-8") as f:
                    for les in json.load(f):
                        L.save_lesson(deck, les)
            out = {"counts": L.counts(deck, now), "streak": L.streak(now), "lessons": L.lessons(deck),
                   "cards": L.cards(deck, req.get("q") or ""), "decks": [r[0] for r in L.d.db.execute("SELECT DISTINCT deck FROM cards ORDER BY deck")]}
        elif cmd == "add":
            out = L.add(deck, req.get("card") or {}, now, req.get("source") or "")
        elif cmd == "next":
            out = L.next(deck, now)
        elif cmd == "answer":
            L.d.answer(int(req["id"]), req["rating"], now)
            out = {"counts": L.counts(deck, now), "streak": L.streak(now)}
        elif cmd == "undo":
            out = {"id": L.d.undo()}
        elif cmd == "save_lesson":
            out = L.save_lesson(deck, req.get("lesson"))
        elif cmd == "lesson":
            out = L.lesson(req["id"])
        elif cmd == "finish":
            out = L.finish(deck, req["id"], now)
        elif cmd == "answer_phone":  # LP1: an answer Ali gave on the phone at `now`; first answer wins
            cid = int(req["id"])
            row = L.d.db.execute("SELECT due FROM cards WHERE id=?", (cid,)).fetchone()
            if req.get("rating") not in C.RATINGS:
                out = {"error": "bad_rating"}
            elif row is None:
                out = {"error": "no_item"}
            elif row[0] > C.utc(now).isoformat():
                out = {"error": "not_due"}  # answered already (on the laptop, or twice): not reviewed again
            else:
                L.d.answer(cid, req["rating"], now)
                out = {"done": cid}
        elif cmd == "due_list":  # LP1: for the phone — today's counts, the streak and up to 20 cards due now
            ids = L.d.due_now(deck, now)[:20]
            out = {"deck": deck, **L.counts(deck, now), "streak": L.streak(now),
                   "cards": [{**{k: v for k, v in L.card_view(i).items() if k in ("id", "front", "back", "example", "new")}, "after": L.preview(i, now)} for i in ids]}
        elif cmd == "morning":
            out = {"deck": deck, **L.counts(deck, now), "streak": L.streak(now)}
        else:
            return {"ok": False, "refused": "bad_cmd"}
    finally:
        L.close()
    return {"ok": True, "out": out}


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    try:
        print(json.dumps(run(json.loads(sys.stdin.buffer.read().decode("utf-8"))), ensure_ascii=False))
    except (KeyError, ValueError, TypeError) as e:
        print(json.dumps({"ok": False, "refused": f"bad_request: {e}"}))
