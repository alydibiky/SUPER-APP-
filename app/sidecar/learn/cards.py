"""Flashcards with spaced repetition (helper Task 46, FULL_PLAN §9.5: like Anki; Turkish practice first). Engine only.

- When a card comes back is decided by FSRS through py-fsrs 6.3.0 (MIT, the official Python FSRS; kept copy in
  vendor/python). Its "fuzz" (a small random shift of each interval) is OFF, so the same answers always give the
  same dates and the tests can check them.
- Cards live in one SQLite file per deck folder (Python's own sqlite3). Every answer is one transaction: the card's
  new state and the review line are written together, or neither. "Undo" puts the card back exactly.
- Time: stored in UTC; "today" means Ali's own day in his time zone (default Africa/Cairo, with Egypt's summer
  time; the rules come from tzdata, Apache-2.0, because Windows' Python has none).
- Import: from a CSV (comma, semicolon or tab; quotes; a first row of titles in English or Arabic is skipped; blank
  lines skipped; the same card twice is added once) and from a library page (the source "book, p. N" is kept).
"""
from __future__ import annotations

import csv
import io
import json
import re
import sqlite3
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo

from fsrs import Card, Rating, Scheduler

RATINGS = {"again": Rating.Again, "hard": Rating.Hard, "good": Rating.Good, "easy": Rating.Easy}
HEADERS = {("front", "back"), ("question", "answer"), ("word", "meaning"), ("سؤال", "إجابة"), ("سؤال", "اجابة"),
           ("كلمة", "معنى"), ("türkçe", "english"), ("turkish", "english"), ("turkish", "arabic")}
_INVIS = re.compile("[­​-‏‪-‮⁦-⁩﻿]")


def scheduler() -> Scheduler:
    return Scheduler(enable_fuzzing=False)


def same_text(s: str) -> str:
    """What makes two cards "the same": invisible marks dropped, spaces squeezed, case ignored."""
    return " ".join(_INVIS.sub("", s).split()).casefold()


def utc(dt: datetime) -> datetime:
    if dt.tzinfo is None:
        raise ValueError("time without a time zone")
    return dt.astimezone(timezone.utc)


class Deck:
    def __init__(self, path: str = ":memory:", tz: str = "Africa/Cairo"):
        self.db = sqlite3.connect(path)
        self.tz = ZoneInfo(tz)
        self.s = scheduler()
        self.db.executescript("""
            PRAGMA journal_mode=WAL;
            CREATE TABLE IF NOT EXISTS cards(id INTEGER PRIMARY KEY, deck TEXT NOT NULL, front TEXT NOT NULL,
              back TEXT NOT NULL, key TEXT NOT NULL, source TEXT NOT NULL DEFAULT '', state TEXT NOT NULL,
              due TEXT NOT NULL, created TEXT NOT NULL, UNIQUE(deck, key));
            CREATE TABLE IF NOT EXISTS reviews(n INTEGER PRIMARY KEY, card INTEGER NOT NULL, rating TEXT NOT NULL,
              at TEXT NOT NULL, before TEXT NOT NULL);
        """)

    def close(self):
        self.db.close()

    # ---- adding cards
    def add(self, deck: str, front: str, back: str, now: datetime, source: str = "") -> tuple[int, bool]:
        """Add one card (new cards are due now). Returns (id, added); the same card twice gives (its id, False)."""
        front, back = front.strip(), back.strip()
        if not same_text(front) or not same_text(back):
            raise ValueError("a card needs a front and a back")
        key = same_text(front) + "␟" + same_text(back)
        row = self.db.execute("SELECT id FROM cards WHERE deck=? AND key=?", (deck, key)).fetchone()
        if row:
            return row[0], False
        with self.db:
            cur = self.db.execute("INSERT INTO cards(deck, front, back, key, source, state, due, created) VALUES(?,?,?,?,?,?,?,?)",
                                  (deck, front, back, key, source, "", "", utc(now).isoformat()))
            cid = cur.lastrowid
            c = Card(card_id=cid, due=utc(now))
            self.db.execute("UPDATE cards SET state=?, due=? WHERE id=?", (c.to_json(), c.due.isoformat(), cid))
        return cid, True

    def import_csv(self, text: str, deck: str, now: datetime, source: str = "") -> dict:
        """Returns {"added": n, "same": n, "bad": [line numbers]}."""
        text = text.lstrip("﻿")
        lines = text.splitlines()
        sample = "\n".join(lines[:20])
        delim = max([",", ";", "\t"], key=lambda d: sum(l.count(d) for l in sample.splitlines()))
        out = {"added": 0, "same": 0, "bad": []}
        rows = csv.reader(io.StringIO(text), delimiter=delim)
        first = True
        for row in rows:
            n = rows.line_num
            cells = [c for c in row]
            if not any(same_text(c) for c in cells):
                continue
            if first:
                first = False
                if len(cells) >= 2 and (same_text(cells[0]), same_text(cells[1])) in HEADERS:
                    continue
            if len(cells) < 2 or not same_text(cells[0]) or not same_text(cells[1]):
                out["bad"].append(n)
                continue
            _, added = self.add(deck, cells[0], cells[1], now, source)
            out["added" if added else "same"] += 1
        return out

    def add_from_page(self, deck: str, pairs: list[tuple[str, str]], book: str, page: int, now: datetime) -> dict:
        """Cards made from a library page (by the AI): each keeps "book, p. N" so it can be opened again."""
        out = {"added": 0, "same": 0}
        for f, b in pairs:
            _, added = self.add(deck, f, b, now, f"{book}, p. {page}")
            out["added" if added else "same"] += 1
        return out

    # ---- studying
    def card(self, cid: int) -> Card:
        return Card.from_json(self.db.execute("SELECT state FROM cards WHERE id=?", (cid,)).fetchone()[0])

    def due_now(self, deck: str, now: datetime) -> list[int]:
        return [r[0] for r in self.db.execute("SELECT id FROM cards WHERE deck=? AND due<=? ORDER BY due, id",
                                              (deck, utc(now).isoformat()))]

    def today(self, now: datetime) -> datetime:
        """The end of Ali's day (local midnight), in UTC."""
        local = utc(now).astimezone(self.tz)
        nxt = datetime(local.year, local.month, local.day, tzinfo=self.tz) + timedelta(days=1)
        return datetime(nxt.year, nxt.month, nxt.day, tzinfo=self.tz).astimezone(timezone.utc)

    def due_today(self, deck: str, now: datetime) -> list[int]:
        """Cards due before Ali's local midnight (the "today" count on the screen)."""
        end = self.today(now)
        return [r[0] for r in self.db.execute("SELECT id FROM cards WHERE deck=? AND due<? ORDER BY due, id",
                                              (deck, end.isoformat()))]

    def answer(self, cid: int, rating: str, now: datetime) -> Card:
        before = self.db.execute("SELECT state FROM cards WHERE id=?", (cid,)).fetchone()
        if before is None:
            raise KeyError(cid)
        new, _ = self.s.review_card(Card.from_json(before[0]), RATINGS[rating], utc(now))
        with self.db:
            self.db.execute("UPDATE cards SET state=?, due=? WHERE id=?", (new.to_json(), new.due.isoformat(), cid))
            self.db.execute("INSERT INTO reviews(card, rating, at, before) VALUES(?,?,?,?)",
                            (cid, rating, utc(now).isoformat(), before[0]))
        return new

    def undo(self) -> int | None:
        """Put the last answered card back exactly as it was. Returns its id (None when nothing to undo)."""
        row = self.db.execute("SELECT n, card, before FROM reviews ORDER BY n DESC LIMIT 1").fetchone()
        if not row:
            return None
        n, cid, before = row
        with self.db:
            self.db.execute("UPDATE cards SET state=?, due=? WHERE id=?", (before, Card.from_json(before).due.isoformat(), cid))
            self.db.execute("DELETE FROM reviews WHERE n=?", (n,))
        return cid

    def count(self, deck: str) -> int:
        return self.db.execute("SELECT count(*) FROM cards WHERE deck=?", (deck,)).fetchone()[0]

    def ids(self, deck: str) -> list[int]:
        return [r[0] for r in self.db.execute("SELECT id FROM cards WHERE deck=? ORDER BY id", (deck,))]

    def info(self, cid: int) -> dict:
        r = self.db.execute("SELECT front, back, source, due FROM cards WHERE id=?", (cid,)).fetchone()
        return {"front": r[0], "back": r[1], "source": r[2], "due": r[3]}


def _dump(c: Card) -> str:
    return json.dumps(c.to_dict(), sort_keys=True)
