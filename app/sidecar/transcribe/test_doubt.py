"""W (Ali's A + W, 2026-12-08, Lesson 82): inside a coral "not sure" line, mark the 1–2 words the model doubts most.

Each case builds a line the way the speech model sends it: "language Arabic<asr_text>" then the words cut into
1–3 tokens (a token starting with a space starts a word), each token with its own chance, sometimes an end token.
Checked on every case: the marked positions are exactly the lowest words (at most 2, each under 75 %), counted in
text.split(); plain (sure) lines get no mark; when the words don't line up with the text, no mark at all.
  python3 -I test_doubt.py <from_seed> <n>     (held-out: a seed range never used while building)
"""
from __future__ import annotations

import json
import math
import os
import random
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import transcribe as T  # noqa: E402

WORDS = ["الونش", "الحمل", "طن", "والبلوك", "يعني", "على", "الخطاف", "باشمهندس", "الرجول", "ألواح", "خشب", "متبدأش",
         "الرفع", "48", "38", "1.2", "×", "٤٨", "٣٨", "طن،", "OK,", "I'll", "send", "the", "photos", "crane", "Liebherr",
         "LTM", "1100", "boom", "💪", "مش", "عارف", "يا", "معلم", "الساعة", "7", "الصبح", "outrigger", "الرجل"]


def tokens_of(word: str, r: random.Random) -> list:
    """Cut a word into 1–3 pieces (never inside nothing)."""
    k = min(len(word), r.choice([1, 1, 2, 3]))
    cuts = sorted(r.sample(range(1, len(word)), k - 1)) if k > 1 else []
    return [word[a:b] for a, b in zip([0] + cuts, cuts + [len(word)])]


def make(seed: int) -> dict:
    r = random.Random(seed)
    n = r.choice([1, 2, 3, 5, 8, 12, 20])
    words = [r.choice(WORDS) for _ in range(n)]
    sure_line = r.random() < 0.2
    space = r.choice([" ", "Ġ"])
    toks = [("language", -0.0), (" Arabic", -0.0001), ("<asr_text>", -0.001)]
    scores, pattern = [], []
    for i, w in enumerate(words):
        least = 0.0
        pieces = tokens_of(w, r)
        for j, piece in enumerate(pieces):
            lp = -0.0 if sure_line else r.choice([-0.0, -0.001, -0.02, -0.1, -0.3, -0.9, -2.5, -0.2876821, -0.2876822])
            least = min(least, lp)
            lead = (space if (i > 0 or r.random() < 0.5) else "") if j == 0 else ""
            toks.append((lead + piece, lp))
        scores.append(least)
        pattern.append((WORDS.index(w) % 7, len(pieces), least < T.DOUBT_CUT))
    if r.random() < 0.6:
        toks.append((r.choice(T.END_TOKENS), -0.0))
    text = "language Arabic<asr_text>" + "".join(t.replace("Ġ", " ") for t, _ in toks[3:] if t not in T.END_TOKENS)
    broken = r.random() < 0.1  # the model's words don't line up with the text (e.g. text changed after): no marks
    if broken:
        text += " زيادة"
    shape = (tuple(pattern), sure_line, broken, space)
    return {"text": text, "probs": [{"token": t, "logprob": lp} for t, lp in toks], "words": words, "scores": scores,
            "broken": broken, "shape": shape}


def expect(c: dict, sure: bool) -> list:
    if sure or c["broken"]:
        return []
    low = sorted(range(len(c["scores"])), key=lambda i: c["scores"][i])[:2]
    return sorted(i for i in low if c["scores"][i] < math.log(0.75))


def check(c: dict) -> list:
    r = T.sureness(c["text"], c["probs"])
    bad = []
    if r["text"].split()[:len(c["words"])] != c["words"]:
        bad.append(f"words {r['text'].split()} != {c['words']}")
    want = expect(c, T.is_sure(r))
    if r["doubt"] != want:
        bad.append(f"doubt {r['doubt']} != {want}")
    if len(r["doubt"]) > 2 or any(not 0 <= i < len(r["text"].split()) for i in r["doubt"]):
        bad.append("mark out of range or more than 2")
    if T.is_sure(r) and r["doubt"]:
        bad.append("a plain line got a mark")
    return bad


def run(start: int, n: int) -> dict:
    ok, fails, shapes = 0, [], set()
    for seed in range(start, start + n):
        c = make(seed)
        shapes.add(c["shape"])
        b = check(c)
        if b:
            fails.append((seed, b[:2]))
        else:
            ok += 1
    return {"lines": n, "right": ok, "wrong": n - ok, "shapes_pct": round(100 * len(shapes) / n, 1), "fails": fails[:5]}


class Doubt(unittest.TestCase):
    def test_2500_lines(self):
        r = run(1, 2500)
        self.assertEqual(r["wrong"], 0, r)

    def test_the_rule(self):
        cut = math.log(0.75)
        s = [("الحمل", -0.01), ("48", -2.0), ("طن", -0.5), ("والبلوك", -0.4)]
        self.assertEqual(T.doubt_words("الحمل 48 طن والبلوك", s), [1, 2])       # the two lowest, under 75 %
        self.assertEqual(T.doubt_words("الحمل 48 طن والبلوك", s[:1] + [("48", cut + 0.01)] + s[2:3] + [("x", -0.01)]), [2])
        self.assertEqual(T.doubt_words("الحمل 48", [("الحمل", -0.01), ("48", -0.1)]), [])  # no word stands out (NS-U4)
        self.assertEqual(T.doubt_words("الحمل 48 طن", s[:2]), [])               # don't line up: no mark
        self.assertEqual(T.doubt_words("", []), [])
        # a token without a space joins the word before; the lowest piece is the word's score; end tokens are skipped
        self.assertEqual(T.word_scores([("<asr_text>", 0), ("ال", -0.1), ("حمل", -0.9), (" 4", -0.2), ("8", -3.0), ("<|im_end|>", -5)]),
                         [("الحمل", -0.9), ("48", -3.0)])


if __name__ == "__main__":
    print(json.dumps(run(int(sys.argv[1]), int(sys.argv[2]))))
