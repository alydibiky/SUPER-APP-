"""N-E word marks (Lesson 85): which words of a transcript line get coloured coral, and which lines get a thin edge.

Each case is a made-up model answer: words in Egyptian / formal Arabic, English, digits (Western and Eastern),
punctuation, emoji, invisible direction marks, extra spaces and line breaks, cut into tokens the way the speech model
cuts them (a word in 1–3 pieces, a leading space on the first piece), each token with its own chance. The generator
knows which word every token belongs to, so it knows the right answer without calling the app's code. Rules checked:
  - a word is coloured exactly when one of its tokens had under a 42 % chance and it has a letter or digit;
  - the words are never changed: pieces keep the model's text;
  - tokens that are not the text (cut off, changed) colour nothing (never guess);
  - the line rule: Arabic (-0.07 / 0.04), other languages (-0.06 / 0.04).
  python3 -I test_doubt.py <from_seed> <n>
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

AR_EG = ["إزيك", "عامل", "إيه", "النهاردة", "عايز", "أشوف", "الشقة", "بكرة", "كده", "مش", "هنعمل", "المطبخ", "بتاع", "الحمام"]
AR_FS = ["السلام", "عليكم", "الاجتماع", "الساعة", "سيتم", "إرسال", "المقايسة", "الأسبوع", "القادم", "شكرا", "جزيلا"]
EN = ["hello", "the", "kitchen", "cabinet", "meeting", "tomorrow", "invoice", "please", "send", "it's", "OK", "Hany"]
NUM = ["12", "3,500", "١٢", "٣٥٠٠", "2026", "٢٠٢٦", "7.5", "٧٫٥"]
PUNCT = [",", ".", "؟", "?", "،", "!", "…"]
EMOJI = ["👍", "🙂", "🔥"]
RLM = "\u200f"  # an invisible right-to-left mark
ODD = ["\ufeff", "\x1c", "\u200b"]  # marks inside a word that some splitters wrongly treat as a space


def make(seed: int, hard: bool | None = None) -> dict:
    r = random.Random(seed)
    hard = r.random() < 0.5 if hard is None else hard
    mix = r.choice(["eg", "fs", "en", "mixed"])
    bank = {"eg": AR_EG, "fs": AR_FS, "en": EN, "mixed": AR_EG + EN}[mix]
    words = []  # (word text, kind)
    for _ in range(r.randint(1, 30)):
        k = r.random()
        if k < 0.08:
            words.append((r.choice(NUM), "num"))
        elif hard and k < 0.12:
            words.append((r.choice(EMOJI), "emoji"))
        elif hard and k < 0.15:
            words.append((r.choice(PUNCT), "punct"))  # a lone mark, spaced out
        else:
            w = r.choice(bank)
            if hard and r.random() < 0.08:
                w = RLM + w
            if hard and r.random() < 0.04:
                k2 = r.randint(1, len(w)); w = w[:k2] + r.choice(ODD) + w[k2:]
            words.append((w, "word"))
    # cut each word into tokens; a trailing punctuation mark may stick to the word as its own token
    toks, owner = [], []  # token text, and the word number it belongs to (None for spaces)
    lead_space = r.random() < 0.7
    for i, (w, kind) in enumerate(words):
        if i > 0 or lead_space:
            sep = " "
            if hard:
                sep = r.choice([" ", " ", "  ", "\n", " \n ", "\xa0", "\u2009"])
            if hard and len(sep) > 1 and r.random() < 0.5:
                toks += [sep[:-1]]; owner += [None]; sep = sep[-1]  # extra spaces as their own token
            first_with_space = True
        else:
            sep, first_with_space = "", False
        cuts = sorted(r.sample(range(1, len(w)), min(len(w) - 1, r.randint(0, 2)))) if len(w) > 1 else []
        parts = [w[a:b] for a, b in zip([0] + cuts, cuts + [len(w)])]
        parts[0] = sep + parts[0] if first_with_space else parts[0]
        for p in parts:
            toks.append(p); owner.append(i)
        if kind == "word" and r.random() < 0.15:
            mark = r.choice(PUNCT)
            words[i] = (w + mark, kind)
            toks.append(mark); owner.append(i)
    # chances: most tokens sure, some doubted; sometimes a whole doubted stretch
    sure_line = r.random() < 0.5
    chances = []
    for _ in toks:
        if sure_line and r.random() < 0.85:
            chances.append(r.uniform(0.9, 1.0))
        else:
            chances.append(r.choice([r.uniform(0.0, 0.3), r.uniform(0.3, 0.42 - 1e-6), r.uniform(0.42 + 1e-6, 0.6),
                                     r.uniform(0.6, 1.0), r.uniform(0.6, 1.0)]))
    text = "".join(toks)
    shown = text.strip(" \n\xa0\u2009")  # only the spaces this generator puts in (a \x1c at the end is a letter)
    want = sorted({o for t, o, c in zip(toks, owner, chances)
                   if o is not None and c < 0.42 and any(ch.isalnum() for ch in words[o][0])})
    # the words as the app numbers them (text.split()); a word made only of RLM + letters is still one word
    probs = [{"token": t, "logprob": math.log(c)} for t, c in zip(toks, chances)]
    head = r.random() < 0.5  # the chat answer starts with "language Arabic<asr_text>"
    lang = {"eg": "Arabic", "fs": "Arabic", "en": "English", "mixed": r.choice(["Arabic", "English"])}[mix]
    if head:
        probs = [{"token": "language", "logprob": -0.01}, {"token": " " + lang, "logprob": -2.0},
                 {"token": "<asr_text>", "logprob": -0.01}] + probs
    if r.random() < 0.5:
        probs.append({"token": "<|im_end|>", "logprob": math.log(r.uniform(0.01, 1.0))})
    cut = hard and r.random() < 0.15
    if cut and len(probs) > 4:
        probs = probs[:-2]  # tokens cut off (a stream that stopped): the tokens no longer make the text
        want = None
    full = (f"language {lang}<asr_text>" if head else "") + text
    shapes = (mix, hard, head, cut, len(words), len(want) if want else 0, lead_space, any(o in text for o in ODD),
              any(k == "num" for _, k in words), any(k == "emoji" for _, k in words), "\n" in text, RLM in text)
    return {"full": full, "probs": probs, "shown": shown, "want": want, "words": [w for w, _ in words],
            "lang": lang, "shapes": shapes}


def check(c: dict) -> list:
    bad = []
    r = T.sureness(c["full"], c["probs"])
    if r["text"] != c["shown"]:
        bad.append(f"text changed: {r['text']!r} vs {c['shown']!r}")
    split = T.split_words(c["shown"])  # checked against the generator's own words just below
    if c["want"] is None:
        if r["doubt"] and "".join(p["token"] for p in c["probs"] if p["token"] not in T._END).split("<asr_text>")[-1].strip() != c["shown"]:
            bad.append(f"cut-off tokens still coloured words {r['doubt']}")
    else:
        if split != c["words"]:
            bad.append(f"words split wrongly: {split} vs {c['words']}")
        elif r["doubt"] != c["want"]:
            bad.append(f"coloured {[split[i] for i in r['doubt']]} want {[split[i] for i in c['want']]}")
    if any(i >= len(split) for i in r["doubt"]):
        bad.append("a coloured word number past the end")
    if r["language"] != c["lang"] and c["full"].startswith("language"):
        bad.append("language lost")
    return bad


def run(start: int, n: int) -> dict:
    ok, fails, shapes = 0, [], set()
    for seed in range(start, start + n):
        c = make(seed)
        shapes.add(c["shapes"])
        b = check(c)
        if b:
            fails.append((seed, b[:2]))
        else:
            ok += 1
    return {"transcripts": n, "right": ok, "wrong": n - ok, "shapes_pct": round(100 * len(shapes) / n, 1), "fails": fails[:5]}


class Sample(unittest.TestCase):
    def test_2500_transcripts(self):
        r = run(1, 2500)
        self.assertEqual(r["wrong"], 0, r)

    def test_examples(self):
        toks = [("language", -0.01), (" Arabic", -1), ("<asr_text>", -0.01), ("يا", -0.01), (" هاني", math.log(0.2)),
                (" ،", -0.01), (" المطبخ", -0.02), (" بكرة", math.log(0.41)), ("<|im_end|>", -3)]
        r = T.sureness("language Arabic<asr_text>يا هاني ، المطبخ بكرة", [{"token": t, "logprob": l} for t, l in toks])
        self.assertEqual(r["doubt"], [1, 4])  # هاني and بكرة; the comma and the end token never count
        self.assertEqual(T.doubted_words("hello", [{"token": "help", "logprob": -5}]), [])  # not this text: nothing
        self.assertEqual(T.doubted_words("", []), [])
        # one list of spaces everywhere: U+FEFF and \x1c are inside a word; a no-break space splits two words
        self.assertEqual(T.split_words("a\ufeffb c\x1cd e\xa0f"), ["a\ufeffb", "c\x1cd", "e", "f"])
        self.assertEqual(T.doubted_words("ok c\x1cd", [{"token": "ok", "logprob": 0}, {"token": " c\x1c", "logprob": 0},
                                                       {"token": "d", "logprob": -5}]), [1])
        # line rule by language: Arabic has its own numbers
        self.assertTrue(T.is_sure({"language": "Arabic", "mean": -0.065, "low": 0.04}))
        self.assertFalse(T.is_sure({"language": "English", "mean": -0.065, "low": 0.04}))
        self.assertFalse(T.is_sure({"language": "Arabic", "mean": -0.071, "low": 0.0}))
        self.assertFalse(T.is_sure({"language": "Arabic", "mean": -0.01, "low": 0.05}))
        self.assertTrue(T.is_sure({"text": "شكرا", "mean": -0.065, "low": 0.0}))  # no language: Arabic letters decide
        self.assertFalse(T.is_sure({"text": "thanks", "mean": -0.065, "low": 0.0}))

    def test_pieces_carry_doubt(self):
        import array, io, wave
        x = [0.3 * math.sin(2 * math.pi * 220 * i / 8000) for i in range(16000)]
        b = io.BytesIO()
        with wave.open(b, "wb") as w:
            w.setnchannels(1); w.setsampwidth(2); w.setframerate(8000)
            w.writeframes(array.array("h", (int(v * 32767) for v in x)).tobytes())
        ask = lambda wav, lang: {"text": "hi there", "language": "English", "mean": -0.01, "low": 0.0, "doubt": [1, 7]}
        p = T.transcribe(b.getvalue(), ask, "")["pieces"][0]
        self.assertEqual((p["text"], p["sure"], p["doubt"]), ("hi there", True, [1]))  # a number past the end is dropped
        p = T.transcribe(b.getvalue(), lambda wav, lang: "plain", "")["pieces"][0]
        self.assertNotIn("doubt", p)  # an old-style answer: no marks at all


if __name__ == "__main__":
    print(json.dumps(run(int(sys.argv[1]), int(sys.argv[2]))))
    if len(sys.argv) > 3:
        print(json.dumps({**run(int(sys.argv[3]), int(sys.argv[2])), "held_out": True}))
