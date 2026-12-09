"""Measuring speech-to-text engines honestly (Lesson 71): word error rate (WER) and character error rate (CER) on real
recordings with their correct text, after the same cleaning for every engine (so nobody loses points for a comma,
tashkeel, أ/ا, ة/ه, ى/ي or Eastern digits).

  python3 -I asr_eval.py <engine> <tsv> <audio_dir> <n> [seed]
  engine: http://127.0.0.1:PORT (llama.cpp /v1/audio/transcriptions) or fw:<model> (faster-whisper, measuring only)

Test speech: Google FLEURS test sets (CC-BY-4.0): ar_eg (Egyptian speakers reading MSA) and en_us.
"""
from __future__ import annotations

import json
import os
import random
import re
import sys
import time
import unicodedata

_TASHKEEL = re.compile("[ؐ-ًؚ-ٰٟۖ-ۭـ]")
_FOLD = str.maketrans({"أ": "ا", "إ": "ا", "آ": "ا", "ٱ": "ا", "ة": "ه", "ى": "ي", "ؤ": "و", "ئ": "ي",
                       **{chr(0x0660 + i): str(i) for i in range(10)}, **{chr(0x06F0 + i): str(i) for i in range(10)}})


def clean(s: str) -> str:
    """The same cleaning for the right text and for every engine's text."""
    # a label some engines put first, not speech: Jais-ASR's dialect tag "[EG] …", "[msa] …" (Task 16, 2026-12-09)
    s = re.sub(r"^\s*\[[A-Za-z_-]{2,12}\]\s*", "", s)
    s = unicodedata.normalize("NFKC", s).lower()
    s = _TASHKEEL.sub("", s).translate(_FOLD)
    s = re.sub(r"[^\w\s]|_", " ", s)  # punctuation (Arabic and Latin) → space
    return " ".join(s.split())


def edits(a: list, b: list) -> int:
    """How many words (or letters) must be changed, added or removed to turn a into b (Levenshtein)."""
    prev = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        cur = [i]
        for j, y in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (x != y)))
        prev = cur
    return prev[-1]


def score(ref: str, hyp: str) -> tuple:
    """(word edits, words, letter edits, letters) after cleaning."""
    r, h = clean(ref), clean(hyp)
    return edits(r.split(), h.split()), len(r.split()), edits(list(r.replace(" ", "")), list(h.replace(" ", ""))), len(r.replace(" ", ""))


def load(tsv: str) -> list:
    rows, seen = [], set()
    for line in open(tsv, encoding="utf-8"):
        p = line.rstrip("\n").split("\t")
        if len(p) > 2 and p[1] not in seen:
            seen.add(p[1])
            rows.append((p[1], p[2]))
    return rows


def engine(spec: str):
    if spec.startswith("fw:"):
        from faster_whisper import WhisperModel
        m = WhisperModel(spec[3:], device="cpu", compute_type="int8", cpu_threads=4)
        import numpy as np
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        from transcribe import read_wav  # the same 16 kHz reading for every engine (no audio library needed)
        return lambda path: " ".join(s.text for s in m.transcribe(np.array(read_wav(open(path, "rb").read()), dtype=np.float32), beam_size=1)[0])
    import urllib.request
    if spec.startswith("chat:"):  # the way the app asks: one call gives the text and how sure each word is
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        from transcribe import ask_chat
        return lambda path: ask_chat(spec[5:], open(path, "rb").read())

    def call(path: str) -> str:
        b = "----sa" + str(random.random())[2:]
        body = (f"--{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.wav\"\r\nContent-Type: audio/wav\r\n\r\n").encode() + open(path, "rb").read() + f"\r\n--{b}--\r\n".encode()
        req = urllib.request.Request(spec + "/v1/audio/transcriptions", data=body, headers={"Content-Type": "multipart/form-data; boundary=" + b})
        return json.loads(urllib.request.urlopen(req, timeout=600).read())["text"]
    return call


def run(spec: str, tsv: str, audio: str, n: int, seed: int = 7) -> dict:
    rows = load(tsv)
    random.Random(seed).shuffle(rows)
    rows = rows[:n]
    go = engine(spec)
    we = wn = ce = cn = 0
    secs = 0.0
    worst, per = [], []
    bad = 0
    for f, ref in rows:
        t = time.time()
        hyp = go(os.path.join(audio, f))
        secs += time.time() - t
        sure = None
        if isinstance(hyp, dict):  # chat: text + sureness
            sure, hyp = hyp, hyp["text"]
        a, b, c, d = score(ref, hyp)
        if sure is not None:
            per.append({"wer": round(a / max(b, 1), 3), "words": b, "mean": sure["mean"], "low": sure["low"], "least": sure["least"], "ref": ref[:60], "hyp": hyp[:60]})
        we, wn, ce, cn = we + a, wn + b, ce + c, cn + d
        bad += a >= 0.30 * max(b, 1)  # exact, before any rounding
        worst.append((round(a / max(b, 1), 2), ref[:80], hyp[:80]))
    worst.sort(key=lambda x: -x[0])
    return {"engine": spec, "clips": len(rows), "wer": round(100 * we / wn, 2), "cer": round(100 * ce / cn, 2),
            "sec_per_clip": round(secs / len(rows), 2),
            # clips where 30 % or more of the words are wrong: the ones Ali would have to fix by hand (Task 16)
            "bad_clips": bad, "worst": worst[:5], **({"per_clip": per} if per else {})}


if __name__ == "__main__":
    a = sys.argv
    print(json.dumps(run(a[1], a[2], a[3], int(a[4]), int(a[5]) if len(a) > 5 else 7), ensure_ascii=False))
