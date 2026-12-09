"""Flashcards (cards.py), simulated study days checked against a separate model.

Each simulation: a deck imported from a HARD CSV (BOM, comma/semicolon/tab, quotes with commas inside, Windows line
ends, blank lines, an English/Arabic title row, Turkish/Arabic/English words, Arabic digits, extra spaces and invisible
marks, the same card twice, broken rows), then many study days at random local hours (incl. just before and after
midnight and Egypt's summer-time change days). Each day: the "today" list, every due card answered (again/hard/good/
easy), sometimes Undo, sometimes the app closed and reopened, sometimes cards added from a library page.
The model: every card replayed in memory with its own FSRS scheduler, and its own Egypt clock (UTC+2; summer time
UTC+3 from the last Friday of April 00:00 to the last Thursday of October 24:00), written without zoneinfo.
Checked: no card lost or added twice; every due date = the model's; "today" = the model's; "again" always comes back
sooner than "good" would have; the bad CSV rows are exactly the ones made bad.
  python3 -I test_cards.py <seed> <days>      (pytest: 2,500 days)
"""
from __future__ import annotations

import os
import random
import sys
import tempfile
import unittest
from datetime import date, datetime, timedelta, timezone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import cards as C  # noqa: E402
from fsrs import Card, Scheduler  # noqa: E402

UTC = timezone.utc
WORDS = [("merhaba", "hello"), ("teşekkür ederim", "thank you"), ("vinç", "crane"), ("kaç ton?", "how many tons?"),
         ("yük", "load"), ("güvenlik", "safety"), ("ونش", "crane"), ("حمولة ٣٥٠ طن", "350 t load"),
         ("yarın", "tomorrow"), ("şantiye", "construction site"), ("fiyat, lütfen", "the price, please"),
         ("\"evet\"", "yes"), ("hayır", "no"), ("iyi akşamlar", "good evening"), ("kaldırma", "lifting")]


# ---- the model's own Egypt clock (no zoneinfo)
def _last(year: int, month: int, weekday: int) -> date:
    d = date(year, month + 1, 1) - timedelta(days=1)
    while d.weekday() != weekday:
        d -= timedelta(days=1)
    return d


def _summer(year: int) -> tuple[datetime, datetime]:
    start = _last(year, 4, 4)  # last Friday of April, 00:00 local (UTC+2)
    end = _last(year, 10, 3)   # last Thursday of October, 24:00 local (UTC+3)
    return (datetime(start.year, start.month, start.day, tzinfo=UTC) - timedelta(hours=2),
            datetime(end.year, end.month, end.day, tzinfo=UTC) + timedelta(days=1) - timedelta(hours=3))


def cairo_offset(t: datetime) -> timedelta:
    a, b = _summer(t.year)
    return timedelta(hours=3 if a <= t < b else 2)


def model_end_of_day(t: datetime) -> datetime:
    local = (t + cairo_offset(t)).date() + timedelta(days=1)
    a, b = _summer(local.year)
    s, e = _last(local.year, 4, 4), _last(local.year, 10, 3) + timedelta(days=1)
    off = 3 if s < local < e else 2   # the summer-start midnight doesn't exist: the clock jumps at it (+2)
    return datetime(local.year, local.month, local.day, tzinfo=UTC) - timedelta(hours=off)


def local_to_utc(d: date, hour: int, minute: int) -> datetime:
    """A local time on a day that is surely not in a change hour (the generator picks 01:00-22:59 or 23:30+ off change days)."""
    guess = datetime(d.year, d.month, d.day, hour, minute, tzinfo=UTC) - timedelta(hours=2)
    return guess - (cairo_offset(guess) - timedelta(hours=2))


# ---- HARD CSV
def make_csv(r: random.Random) -> tuple[str, list, list]:
    """Returns the CSV text, the (front, back) cards it holds (first time each), and the bad line numbers."""
    delim = r.choice([",", ";", "\t"])
    nl = r.choice(["\n", "\r\n"])
    lines, good, bad, keys = [], [], [], set()
    if r.random() < 0.5:
        lines.append(delim.join(r.choice([("front", "back"), ("Front", "Back"), ("سؤال", "إجابة"), ("Turkish", "English")])))
    for _ in range(r.randint(5, 40)):
        k = r.random()
        if k < 0.08:
            lines.append("")
            continue
        if k < 0.14:
            lines.append(r.choice(["only one cell", f"  {delim}  ", f"{delim}missing front"]))
            # a row of only separators is an empty row (what Excel writes), skipped like a blank line, not "bad".
            # Generator corrected openly, 2026-12-09 (it first called it bad).
            if lines[-1].strip(" " + delim):
                bad.append(len(lines))
            continue
        f, b = r.choice(WORDS)
        f = f + (" " + str(r.randint(1, 60)).translate(str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")) if r.random() < 0.3 else str(r.randint(1, 60)))
        if r.random() < 0.2:
            f = "  " + f.replace(" ", "   ") + "‏ "
        cell = lambda s: '"' + s.replace('"', '""') + '"' if (delim in s or '"' in s or r.random() < 0.2) else s  # noqa: E731
        lines.append(cell(f) + delim + cell(b))
        key = C.same_text(f) + "|" + C.same_text(b)
        if key not in keys:
            keys.add(key)
            good.append((f.strip(), b.strip()))
    text = ("﻿" if r.random() < 0.3 else "") + nl.join(lines) + (nl if r.random() < 0.5 else "")
    return text, good, bad


def simulate(seed: int, days: int, keep=lambda d: d) -> tuple[list, set]:
    r = random.Random(seed)
    bad, shapes = [], set()
    done = 0
    sim = 0
    while done < days:
        sim += 1
        tmp = tempfile.mkdtemp()
        path = os.path.join(tmp, "turkish.sqlite")
        deck = keep(C.Deck(path))
        model: dict[int, Card] = {}
        undo_stack: list[tuple[int, Card]] = []
        ms = Scheduler(enable_fuzzing=False)
        # start near a summer-time change half the time
        y = r.choice([2026, 2027, 2028])
        start = r.choice([_last(y, 4, 4) - timedelta(days=r.randint(0, 6)), _last(y, 10, 3) - timedelta(days=r.randint(0, 6)),
                          date(y, r.randint(1, 12), r.randint(1, 28))])
        now = local_to_utc(start, 9, 0)
        text, good, badlines = make_csv(r)
        res = deck.import_csv(text, "tr", now)
        if res["bad"] != badlines or res["added"] != len(good):
            bad.append(f"sim {sim} import: {res} want added {len(good)} bad {badlines}")
        for cid in deck.ids("tr"):
            model[cid] = Card(card_id=cid, due=now)
        n_days = min(days - done, r.randint(20, 120))
        for d in range(n_days):
            day = start + timedelta(days=d)
            hour, minute = r.choice([(r.randint(1, 22), r.randint(0, 59)), (23, r.randint(30, 59)), (r.randint(6, 9), 0)])
            if hour == 23 and day in (_last(day.year, 10, 3),):
                hour = 22
            now = local_to_utc(day, hour, minute)
            shapes.add((day.month in (4, 10), hour // 6, sim % 3))
            # today's list
            end = model_end_of_day(now)
            want_today = sorted([cid for cid, c in model.items() if c.due < end], key=lambda c: (model[c].due, c))
            if deck.today(now) != end:
                bad.append(f"sim {sim} day {day} {hour}:{minute:02d}: end of day {deck.today(now)} want {end}")
            if deck.due_today("tr", now) != want_today:
                bad.append(f"sim {sim} day {day}: today list differs")
            for cid in deck.due_now("tr", now):
                if model[cid].due > now:
                    bad.append(f"sim {sim}: card {cid} given early")
                rating = r.choice(["again", "hard", "good", "good", "easy"])
                got = deck.answer(cid, rating, now)
                undo_stack.append((cid, model[cid]))
                again, _ = ms.review_card(model[cid], C.RATINGS["again"], now)
                goodc, _ = ms.review_card(model[cid], C.RATINGS["good"], now)
                if not again.due < goodc.due:
                    bad.append(f"sim {sim}: again not sooner than good for {cid}")
                model[cid], _ = ms.review_card(model[cid], C.RATINGS[rating], now)
                if C._dump(got) != C._dump(model[cid]):
                    bad.append(f"sim {sim}: card {cid} after {rating} differs")
                now += timedelta(seconds=r.randint(5, 40))
            if undo_stack and r.random() < 0.15:
                cid, before = undo_stack.pop()
                got = deck.undo()
                model[cid] = before
                if got != cid:
                    bad.append(f"sim {sim}: undo gave {got} want {cid}")
                undo_stack.clear()  # one undo per day in this simulation
            if r.random() < 0.1:
                deck.close()
                deck = keep(C.Deck(path))
            if r.random() < 0.05:
                f, b = r.choice(WORDS)
                res = deck.add_from_page("tr", [(f + " (s.)", b)], "Turkish for Engineers", r.randint(1, 300), now)
                if res["added"]:
                    cid = max(deck.ids("tr"))
                    model[cid] = Card(card_id=cid, due=now)
            # nothing lost, every due date right
            if deck.ids("tr") != sorted(model):
                bad.append(f"sim {sim} day {day}: cards lost/added: {len(deck.ids('tr'))} vs {len(model)}")
                break
            for cid in model:
                if C._dump(deck.card(cid)) != C._dump(model[cid]):
                    bad.append(f"sim {sim} day {day}: card {cid} state differs")
                    break
        done += n_days
        deck.close()
    return bad, shapes


class CardsTest(unittest.TestCase):
    def test_days(self):
        bad, shapes = simulate(20261209, int(os.environ.get("CARDS_DAYS", 2500)))
        self.assertEqual(bad[:5], [])

    def test_egypt_clock_matches_tzdata(self):
        from zoneinfo import ZoneInfo
        t = datetime(2026, 1, 1, tzinfo=UTC)
        while t < datetime(2029, 1, 1, tzinfo=UTC):
            self.assertEqual(t.astimezone(ZoneInfo("Africa/Cairo")).utcoffset(), cairo_offset(t), t)
            t += timedelta(minutes=30)

    def test_a_broken_deck_is_caught(self):
        class Forgets(C.Deck):  # loses every "again" answer
            def answer(self, cid, rating, now):
                c = self.card(cid)
                super().answer(cid, rating, now)
                if rating == "again":
                    self.db.execute("UPDATE cards SET state=? WHERE id=?", (c.to_json(), cid))
                    self.db.commit()
                return C.Card.from_json(self.db.execute("SELECT state FROM cards WHERE id=?", (cid,)).fetchone()[0])
        bad, _ = simulate(3, 300, keep=lambda d: _swap(d, Forgets))
        self.assertTrue(bad, "a deck that loses 'again' answers was not caught")


def _swap(d, cls):
    d.__class__ = cls
    return d


if __name__ == "__main__":
    if len(sys.argv) == 3:
        bad, shapes = simulate(int(sys.argv[1]), int(sys.argv[2]))
        print(f"flashcards: {sys.argv[2]} study days, seed {sys.argv[1]}: {len(bad)} wrong, {len(shapes)} shapes of 24")
        print("\n".join(bad[:10]))
    else:
        unittest.main()
