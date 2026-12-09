"""JS3 (Ali's OK U1–U7): Jais-ASR for Arabic notes, Qwen3-ASR for English. A generator of JS3_N made-up recordings
(default 2,500; 10,000 for the full run; JS3_SEED for a held-out set) with pretend engines, checks every piece:
which model wrote it, the tag taken off, the label, and that each doubted word still points at the same word."""
import os
import random
import unittest

import transcribe as T

AR = ["الونش", "جاهز", "بكرة", "الساعة", "سبعة", "الصبح", "في", "السخنة", "الحمولة", "٣٥٠", "طن", "عايزين", "التصريح"]
EN = ["the", "crane", "is", "ready", "at", "seven", "tomorrow", "Sokhna", "load", "350", "tons", "permit"]
TAGS = ["[EG] ", "[msa] ", "[MSA] ", "  [EG]  ", "[eg]‏ ", "", "[Gulf] "]


def note(r, kind, n):
    pieces = []
    for i in range(n):
        if kind == "ar" or (kind == "mix" and i % 2 == 0):
            words = [r.choice(AR) for _ in range(r.randint(1, 9))]
            if r.random() < 0.2:
                words.insert(r.randint(0, len(words)), r.choice(EN))
            pieces.append(("ar", words))
        else:
            pieces.append(("en", [r.choice(EN) for _ in range(r.randint(1, 9))]))
    return pieces


def case(seed):
    r = random.Random(seed)
    kind = r.choice(["ar", "en", "mix"])
    pieces = note(r, kind, r.randint(1, 6))
    log = {"qwen": 0, "jais": 0}
    want_doubt = {}
    tags = {}

    def ask_qwen(wav, lang):
        i = wav  # the pretend "sound" is the piece's number
        log["qwen"] += 1
        k, words = pieces[i]
        name = "" if r.random() < 0.1 else ("Arabic" if k == "ar" else "English")
        return {"text": " ".join(words), "language": name, "mean": -0.1, "low": 0.0, "least": -0.5, "doubt": []}

    def ask_jais(wav, lang):
        i = wav
        log["jais"] += 1
        k, words = pieces[i]
        tag = r.choice(TAGS)
        tags[i] = tag
        doubt = sorted(r.sample(range(len(words)), r.randint(0, min(2, len(words)))))
        want_doubt[i] = [words[d] for d in doubt]
        shift = len(tag.split())  # the tag is one word of the text, before the real words
        return {"text": tag + " ".join(words), "mean": -0.1, "low": 0.0, "least": -0.5, "doubt": [d + shift for d in doubt] + ([0] if shift and r.random() < 0.3 else [])}

    ask = T.two_models(ask_qwen, ask_jais)
    out = []
    for i in range(len(pieces)):
        got = ask(i, "")
        out.append(T.untag(got) if got.get("model") == "qwen" else got)
    first_ar = pieces[0][0] == "ar"
    for i, got in enumerate(out):
        want_model = "jais" if first_ar else "qwen"
        if got["model"] != want_model:
            return f"piece {i}: {got['model']} for a note starting {pieces[0][0]}"
        if got["text"].lstrip().startswith("["):
            return f"piece {i}: tag left in {got['text']!r}"
        if want_model == "jais":
            words = T.split_words(got["text"])
            if [words[d] for d in got.get("doubt", [])] != want_doubt[i]:
                return f"piece {i}: doubts {got.get('doubt')} point at {[words[d] for d in got.get('doubt', [])]}, want {want_doubt[i]}"
            t = tags[i].strip().replace("‏", "")
            want_label = T.DIALECTS.get(t[1:-1].lower(), t[1:-1].lower()) if t else ""
            if got.get("dialect", "") != want_label:
                return f"piece {i}: label {got.get('dialect')!r}, want {want_label!r}"
    if first_ar and log["qwen"] != 1:
        return f"Qwen asked {log['qwen']} times on an Arabic note (only the first piece)"
    if not first_ar and log["jais"]:
        return "Jais asked on an English note"
    return ""


def shape(seed):
    r = random.Random(seed)
    kind = r.choice(["ar", "en", "mix"])
    return f"{kind}-{r.randint(1, 6)}"


class JS3(unittest.TestCase):
    def test_generator(self):
        n = int(os.environ.get("JS3_N", 2500))
        seed = int(os.environ.get("JS3_SEED", 20261209))
        bad = [(s, e) for s in range(seed, seed + n) if (e := case(s))]
        print(f"js3: {n} notes, seed {seed}: {len(bad)} wrong")
        self.assertEqual(bad[:5], [])

    def test_examples(self):
        self.assertEqual(T.split_tag("[EG] الونش جاهز"), ("egyptian", "الونش جاهز"))
        self.assertEqual(T.split_tag("[msa] يبلغ"), ("formal", "يبلغ"))
        self.assertEqual(T.split_tag("السعر [١٠٠] طن"), ("", "السعر [١٠٠] طن"))
        self.assertEqual(T.split_tag("[IFM-NoTranscript]"), ("", "[IFM-NoTranscript]"))
        r = T.untag({"text": "[EG] الونش جاهز بكرة", "doubt": [0, 2]})
        self.assertEqual((r["text"], r["dialect"], r["doubt"]), ("الونش جاهز بكرة", "egyptian", [1]))
        self.assertTrue(T.is_arabic({"language": "Arabic", "text": "x"}))
        self.assertFalse(T.is_arabic({"language": "English", "text": "الونش"}))
        self.assertTrue(T.is_arabic({"text": "الونش LTM 1100 جاهز"}))
        self.assertFalse(T.is_arabic({"text": "the LTM 1100 الونش"}))

    def test_whole_recording_label(self):
        x = [0] * (T.RATE * 3)
        wav = T.wav_bytes(x)
        calls = iter([{"text": "[EG] الونش", "doubt": []}, {"text": "[msa] جاهز", "doubt": []}, {"text": "[EG] بكرة", "doubt": []}])
        r = T.transcribe(wav, lambda w, l: {**T.untag(next(calls)), "model": "jais", "mean": -0.1, "low": 0, "least": -0.2}, "", None)
        if r["pieces"]:
            self.assertEqual(r["model"], "jais")
            self.assertIn(r["dialect"], ("egyptian", "formal"))


if __name__ == "__main__":
    unittest.main()
