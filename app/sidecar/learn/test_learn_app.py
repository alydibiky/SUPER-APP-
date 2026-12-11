"""Learn helper (learn_app.py), checked against a separate model written here.

- Lessons: 2,500 random lessons a run (LEARN_FULL=1: 10,000 + held-out) made from random parts, then broken on purpose
  in one of many ways (an option twice, the answer not an option, two right options, tokens that don't make the
  answer, a pair with the wrong meaning, 4 words, a missing example…). HARD: extra spaces, invisible direction marks,
  CAPITALS, Arabic words, Turkish letters. Accepted exactly when the model says every exercise has one right answer.
- Grading: random exercises and answers (right with spaces / case / end marks; typed without Turkish letters =
  almost; wrong words; match pairs shuffled or one swapped).
- Streak and today's counts over simulated weeks at random hours, against a plain day-by-day model.
  python3 -I test_learn_app.py      (pytest also works)
"""
from __future__ import annotations

import json
import os
import random
import sys
import tempfile
import unittest
from datetime import datetime, timedelta, timezone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import learn_app as A  # noqa: E402

VOCAB = [("merhaba", "hello"), ("günaydın", "good morning"), ("evet", "yes"), ("hayır", "no"), ("lütfen", "please"),
         ("vinç", "crane"), ("yük", "load"), ("güvenlik", "safety"), ("dikkat", "careful"), ("bir", "one"), ("iki", "two"),
         ("üç", "three"), ("dört", "four"), ("beş", "five"), ("su", "water"), ("çay", "tea"), ("ekmek", "bread"),
         ("ونش", "crane (ar)"), ("şantiye", "site"), ("kask", "helmet"), ("eldiven", "gloves"), ("ip", "rope")]
SENTS = ["Merhaba, nasılsın?", "Vinç hazır mı?", "Önce güvenlik!", "Bir çay, lütfen.", "Yük kaç ton?", "İki vinç var.",
         "Kask tak, lütfen.", "Su soğuk."]
INVIS = ["‏", "‎", "‫", "⁦"]
TR = str.maketrans({"ş": "s", "ı": "i", "ğ": "g", "ç": "c", "ö": "o", "ü": "u", "İ": "i"})


def mess(r: random.Random, s: str, hard: bool) -> str:
    if not hard:
        return s
    k = r.random()
    if k < 0.2:
        return "  " + s.replace(" ", "   ") + " "
    if k < 0.35:
        return r.choice(INVIS) + s
    if k < 0.5:
        return s.upper() if all(c not in s for c in "iıİ") else s
    return s


def make(r: random.Random, hard: bool) -> tuple[dict, str]:
    """A right lesson, then (sometimes) one thing broken; returns (lesson, what was broken or "")."""
    words = r.sample(VOCAB, 5)
    W = [{"front": mess(r, f, hard), "back": mess(r, b, hard), "example": r.choice(SENTS)} for f, b in words]
    ex = []
    for _ in range(r.randint(4, 10)):
        t = r.choice(A.TYPES)
        if t == "pick":
            f, b = r.choice(words)
            if r.random() < 0.5:  # word → meaning
                others = [x[1] for x in VOCAB if x[1] != b and x[0] not in [w[0] for w in words]]
                opts = r.sample(others, r.randint(1, 4)) + [b]
                r.shuffle(opts)
                ex.append({"type": "pick", "q": mess(r, f, hard), "options": opts, "answer": mess(r, b, hard)})
            else:  # meaning → word
                others = [x[0] for x in VOCAB if x[0] != f and x[1] not in [w[1] for w in words]]
                opts = r.sample(others, r.randint(1, 4)) + [f]
                r.shuffle(opts)
                ex.append({"type": "pick", "q": b, "options": opts, "answer": f})
        elif t == "order":
            s = r.choice(SENTS)
            toks = s.split(" ")
            r.shuffle(toks)
            if len(toks) < 2:
                continue
            ex.append({"type": "order", "q": "(meaning)", "tokens": toks, "answer": mess(r, s, hard)})
        elif t == "type":
            f, b = r.choice(words)
            ex.append({"type": "type", "q": b, "answer": f})
        else:
            ps = r.sample(words, r.randint(2, 5))
            ex.append({"type": "match", "pairs": [[mess(r, f, hard), b] for f, b in ps]})
    while len(ex) < 4:
        f, b = r.choice(words)
        ex.append({"type": "type", "q": b, "answer": f})
    L = {"id": f"l{r.randint(1, 10**9)}", "unit": "Unit", "title": "Lesson", "words": W, "exercises": ex}
    broken = ""
    if r.random() < 0.55:
        broken = r.choice(["words4", "example", "twice", "opt_twice", "not_option", "wrong_meaning", "two_right",
                           "tokens", "one_token", "pair_meaning", "pair_twice", "few_ex", "type", "empty_q"])
        breakit(r, L, broken, words)
        broken = broken if broken else ""
    return L, broken


def breakit(r, L, how, words):
    ex = L["exercises"]
    find = lambda t: [e for e in ex if e["type"] == t]  # noqa: E731
    if how == "words4":
        L["words"] = L["words"][:4]
    elif how == "example":
        L["words"][r.randrange(5)]["example"] = "   "
    elif how == "twice":
        L["words"][1]["front"] = L["words"][0]["front"] + " "
    elif how == "few_ex":
        L["exercises"] = ex[:3]
    elif how == "type":
        ex[r.randrange(len(ex))]["type"] = "speak"
    elif how == "empty_q":
        e = r.choice(ex)
        if e["type"] == "match":
            e["pairs"][0][0] = "‏ "
        else:
            e["q" if e["type"] != "order" else "answer"] = " "
    elif how in ("opt_twice", "not_option", "wrong_meaning", "two_right"):
        ps = [e for e in find("pick") if C_text(e["q"]) in [C_text(w[0]) for w in words]]
        if not ps:
            L["exercises"].append({"type": "pick", "q": words[0][0], "options": [words[0][1], "zzz"], "answer": words[0][1]})
            ps = [L["exercises"][-1]]
        e = ps[0]
        if how == "opt_twice":
            e["options"].append(" " + e["options"][0].upper() if e["options"][0].isascii() else e["options"][0] + " ")
        elif how == "not_option":
            e["answer"] = "not there"
        elif how == "wrong_meaning":
            other = next(o for o in e["options"] if A.C.same_text(o) != A.C.same_text(e["answer"]))
            e["answer"] = other
        else:  # the same meaning twice in another spelling: two right options
            e["options"].append(A.C.same_text(e["answer"]).upper() + "‎")
    elif how in ("tokens", "one_token"):
        os_ = find("order")
        if not os_:
            L["exercises"].append({"type": "order", "q": "x", "tokens": ["a", "b"], "answer": "a b"})
            os_ = [L["exercises"][-1]]
        if how == "tokens":
            os_[0]["tokens"] = os_[0]["tokens"][:-1] + ["fazla"]
        else:
            os_[0]["tokens"], os_[0]["answer"] = ["Merhaba"], "Merhaba"
    elif how in ("pair_meaning", "pair_twice"):
        ms = find("match")
        if not ms:
            L["exercises"].append({"type": "match", "pairs": [[words[0][0], words[0][1]], [words[1][0], words[1][1]]]})
            ms = [L["exercises"][-1]]
        if how == "pair_meaning":
            ms[0]["pairs"][0][1] = ms[0]["pairs"][1][1] + " "
        else:
            ms[0]["pairs"].append([ms[0]["pairs"][0][0].upper(), "other"])


def C_text(s):
    return A.C.same_text(s)


def model_ok(L) -> bool:
    """The model: the same rules, written again plainly (no shared code but same_text's text rules)."""
    t = C_text
    if not all(isinstance(L.get(k), str) and t(L[k]) for k in ("id", "unit", "title")):
        return False
    W = L.get("words") or []
    if len(W) != 5 or any(not (t(w.get("front", "")) and t(w.get("back", "")) and t(w.get("example", ""))) for w in W):
        return False
    meaning = {}
    for w in W:
        if t(w["front"]) in meaning:
            return False
        meaning[t(w["front"])] = t(w["back"])
    E = L.get("exercises") or []
    if not 4 <= len(E) <= 12:
        return False
    for e in E:
        if e.get("type") == "pick":
            o = [t(x) for x in e["options"]]
            if not t(e["q"]) or not 2 <= len(o) <= 6 or "" in o or len(set(o)) < len(o) or o.count(t(e["answer"])) != 1:
                return False
            q = t(e["q"])
            if q in meaning and t(e["answer"]) != meaning[q]:
                return False
            good = ({meaning[q]} if q in meaning else set()) | {f for f, b in meaning.items() if b == q}
            if len([x for x in o if x in good]) > 1:
                return False
        elif e.get("type") == "order":
            if not t(e["answer"]) or len(e["tokens"]) < 2 or sorted(map(t, e["tokens"])) != sorted(t(e["answer"]).split(" ")):
                return False
        elif e.get("type") == "type":
            if not t(e.get("q", "")) or not t(e.get("answer", "")):
                return False
        elif e.get("type") == "match":
            P = e["pairs"]
            if not 2 <= len(P) <= 6 or any(not t(a) or not t(b) for a, b in P):
                return False
            if len({t(a) for a, _ in P}) < len(P) or len({t(b) for _, b in P}) < len(P):
                return False
            if any(t(a) in meaning and meaning[t(a)] != t(b) for a, b in P):
                return False
        else:
            return False
    return True


def run_lessons(seed: int, n: int):
    bad, first, shapes, broke = 0, "", set(), 0
    for s in range(seed, seed + n):
        r = random.Random(s)
        L, how = make(r, s % 2 == 0)
        got = A.lesson_problems(json.loads(json.dumps(L)))
        ok = model_ok(L)
        if (not got) != ok:
            bad += 1
            first = first or f"seed {s}: helper {got} model {ok} broken={how}"
        if how and ok:  # a break the model still finds fine is a generator weakness, said here
            broke += 1
        shapes.add((tuple(e["type"] for e in L["exercises"]), how, tuple(got[:2])))
    return bad, first, len(shapes) / n * 100, broke


def run_grades(seed: int, n: int):
    bad, first = 0, ""
    for s in range(seed, seed + n):
        r = random.Random(s)
        f, b = r.choice(VOCAB)
        kind = r.choice(["type", "pick", "order", "match"])
        if kind == "match":
            ps = [list(x) for x in r.sample(VOCAB, 3)]
            e = {"type": "match", "pairs": ps}
            g = [list(x) for x in ps]
            r.shuffle(g)
            want = "right"
            if r.random() < 0.4:
                g[0][1], g[1][1] = g[1][1], g[0][1]
                want = "wrong"
        else:
            ans = r.choice(SENTS) if kind == "order" else f
            e = {"type": kind, "q": b, "answer": ans}
            k = r.random()
            if k < 0.35:
                g, want = mess(r, ans, True) + r.choice(["", ".", "!", " "]), "right"
            elif k < 0.6 and ans.translate(TR) != ans and kind != "pick":
                g, want = ans.translate(TR).lower(), "almost"
            else:
                g = r.choice([x[0] for x in VOCAB if x[0] != f] + ["", "xyz"])
                want = "wrong" if A.C.same_text(g.replace("İ", "i")).strip(" .,!?;:") != A.C.same_text(ans.replace("İ", "i")).strip(" .,!?;:") else "right"
        got = A.grade(e, g)
        if got != want:
            bad += 1
            first = first or f"seed {s}: {e} {g!r} → {got}, want {want}"
    return bad, first


class LessonTests(unittest.TestCase):
    def test_starter_lessons_are_right(self):
        with open(os.path.join(HERE, "starter_tr.json"), encoding="utf-8") as fh:
            starter = json.load(fh)
        for L in starter:
            self.assertEqual(A.lesson_problems(L), [], L["id"])
            self.assertTrue(model_ok(L), L["id"])

    def test_2500_lessons(self):
        seed = 1 + (int(datetime.now().timestamp()) % 10_000) * 2_500
        bad, first, share, _ = run_lessons(seed, 2_500)
        self.assertEqual(bad, 0, first)
        self.assertGreaterEqual(share, 60)

    def test_full_and_held_out(self):
        if not os.environ.get("LEARN_FULL"):
            self.skipTest("LEARN_FULL=1 for 10,000 + held-out")
        for seed, name in ((1, "full"), (88_000_001, "held-out")):
            bad, first, share, broke = run_lessons(seed, 10_000)
            print(f"lessons {name}: {10_000 - bad}/10000 right, {share:.1f}% different, {broke} breaks the model also accepts")
            self.assertEqual(bad, 0, first)
            bad, first = run_grades(seed, 10_000)
            print(f"grades {name}: {10_000 - bad}/10000 right")
            self.assertEqual(bad, 0, first)

    def test_2500_grades(self):
        bad, first = run_grades(1 + (int(datetime.now().timestamp()) % 10_000) * 2_500, 2_500)
        self.assertEqual(bad, 0, first)

    def test_almost_and_examples(self):
        e = {"type": "type", "q": "thank you", "answer": "teşekkür ederim"}
        self.assertEqual(A.grade(e, "  Teşekkür   ederim. "), "right")
        self.assertEqual(A.grade(e, "tesekkur ederim"), "almost")
        self.assertEqual(A.grade(e, "merhaba"), "wrong")
        # Ali found nothing here: the test did. "İki" typed with a small i is right, without ç it is almost
        o = {"type": "order", "q": "There are two cranes.", "answer": "İki vinç var."}
        self.assertEqual(A.grade(o, "iki vinç var"), "right")
        self.assertEqual(A.grade(o, "iki vinc var."), "almost")
        self.assertEqual(A.grade({"type": "pick", "q": "x", "options": ["a", "b"], "answer": "a"}, "a"), "right")

    def test_a_broken_checker_is_caught(self):
        real = A.lesson_problems
        try:
            A.lesson_problems = lambda L: [p for p in real(L) if "two_right" not in p and "not_the_meaning" not in p]
            self.assertGreater(run_lessons(1, 500)[0], 0)
            A.lesson_problems = lambda L: [p for p in real(L) if "tokens" not in p]
            self.assertGreater(run_lessons(1, 500)[0], 0)
        finally:
            A.lesson_problems = real


class DayTests(unittest.TestCase):
    def test_streak_and_counts_over_weeks(self):
        """Random study days at random Cairo hours; the streak is checked against a plain day list."""
        for seed in range(30):
            r = random.Random(seed)
            with tempfile.TemporaryDirectory() as d:
                L = A.Learn(os.path.join(d, "l.db"))
                start = datetime(2026, 3, 20, 10, tzinfo=timezone.utc)  # crosses Egypt's summer-time change (24 Apr)
                for i, (f, b) in enumerate(VOCAB[:12]):
                    L.add("Turkish", {"front": f, "back": b, "tags": ["t"]}, start)
                studied = set()
                for day in range(60):
                    now = start + timedelta(days=day, hours=r.choice([-9, -1, 0, 3, 11, 13]))
                    local = A.C.utc(now).astimezone(L.d.tz).date()
                    if r.random() < 0.7:
                        nxt = L.next("Turkish", now)
                        if nxt:
                            L.d.answer(nxt["id"], r.choice(list(A.C.RATINGS)), now)
                            studied.add(local)
                    # the model: days in a row ending today (or yesterday when today has nothing yet)
                    k, n = (local if local in studied else local - timedelta(days=1)), 0
                    while k in studied:
                        n += 1
                        k -= timedelta(days=1)
                    self.assertEqual(L.streak(now), n, f"seed {seed} day {day}")
                    c = L.counts("Turkish", now)
                    self.assertEqual(c["new"] + c["review"], len(L.d.due_today("Turkish", now)))
                L.close()

    def test_new_card_buttons_match_the_page(self):
        with tempfile.TemporaryDirectory() as d:
            L = A.Learn(os.path.join(d, "l.db"))
            now = datetime(2026, 12, 11, 7, 0, tzinfo=timezone.utc)
            L.add("Turkish", {"front": "merhaba", "back": "hello"}, now)
            n = L.next("Turkish", now)
            self.assertEqual(n["after"], {"again": 60, "hard": 330, "good": 600, "easy": 8 * 86400})  # 1 min · 5½ min · 10 min · 8 days
            self.assertEqual(L.add("Turkish", {"front": " Merhaba ", "back": "HELLO"}, now)["problems"], ["already_in_your_cards"])
            self.assertEqual(L.add("Turkish", {"front": "", "back": "x", "tags": ["a" * 30]}, now)["problems"], ["front_1_200", "tags_up_to_6"])
            L.close()

    def test_lesson_to_cards_and_search(self):
        with tempfile.TemporaryDirectory() as d:
            db = os.path.join(d, "l.db")
            now = "2026-12-11T07:00:00+00:00"
            for Ls in json.load(open(os.path.join(HERE, "starter_tr.json"), encoding="utf-8")):
                self.assertTrue(A.run({"cmd": "save_lesson", "db": db, "now": now, "lesson": Ls})["out"]["saved"])
            out = A.run({"cmd": "finish", "db": db, "now": now, "id": "tr-site-1"})["out"]
            self.assertEqual(out, {"done": True, "added": 5})
            again = A.run({"cmd": "finish", "db": db, "now": now, "id": "tr-site-1"})["out"]
            self.assertEqual(again["added"], 0)  # the same words are not added twice
            v = A.run({"cmd": "view", "db": db, "now": now, "q": "vinc"})["out"]  # typed without ç
            self.assertEqual([c["front"] for c in v["cards"]], ["vinç"])
            self.assertEqual(v["counts"], {"new": 5, "review": 0, "total": 5})
            self.assertEqual(v["streak"], 1)
            self.assertEqual([x["done"] is not None for x in v["lessons"]], [False, False, False, True])
            self.assertEqual(A.run({"cmd": "nope", "db": db})["ok"], False)
            # LP1: the phone's list: the same counts, the cards due now with their button times
            dl = A.run({"cmd": "due_list", "db": db, "now": now})["out"]
            self.assertEqual((dl["total"], len(dl["cards"]), dl["cards"][0]["after"]["good"]), (5, 5, 600))
            self.assertEqual(set(dl["cards"][0]), {"id", "front", "back", "example", "new", "after"})
            # LP1: an answer from the phone: taken once; the same card again (or after the laptop) is refused, not reviewed twice
            cid = dl["cards"][0]["id"]
            ph = lambda **k: A.run({"cmd": "answer_phone", "db": db, **k})["out"]
            self.assertEqual(ph(id=cid, rating="good", now=now), {"done": cid})
            self.assertEqual(ph(id=cid, rating="easy", now=now), {"error": "not_due"})
            self.assertEqual(ph(id=99999, rating="good", now=now), {"error": "no_item"})
            self.assertEqual(ph(id=dl["cards"][1]["id"], rating="perfect", now=now), {"error": "bad_rating"})
            self.assertEqual(A.run({"cmd": "due_list", "db": db, "now": now})["out"]["total"], 5)
            self.assertEqual(len(A.run({"cmd": "due_list", "db": db, "now": now})["out"]["cards"]), 4)


if __name__ == "__main__":
    unittest.main()
