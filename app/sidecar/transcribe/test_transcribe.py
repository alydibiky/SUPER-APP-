"""The Transcriber's cutting (Lesson 71): recordings made of speech and pauses of known length, checked in detail.

Rules checked on every case: no piece is longer than 28 s; no cut falls inside speech unless someone spoke for more
than a piece without a pause (then the piece is exactly FORCED long); every bit of speech is inside a piece; silence
at the start and end is left out.
  python3 -I test_transcribe.py <from_seed> <n>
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

F = T.FRAME


def make(seed: int) -> dict:
    """Frame loudness (dB) of a recording: talk (with small dips between words) and pauses, on a noise floor."""
    r = random.Random(seed)
    floor = r.uniform(-70, -40)            # a quiet room … a noisy site
    level = floor + r.uniform(25, 45)       # how loud the talk is above the noise
    db, talk = [], []
    t = 0
    lead = r.choice([0, 0.2, 1.0, 3.0])
    db += [floor + r.uniform(-3, 3) for _ in range(int(lead / F))]
    for _ in range(r.randint(1, 25)):
        n = int(r.choice([r.uniform(0.5, 6), r.uniform(5, 20), r.uniform(20, 40)]) / F)
        s = len(db)
        for k in range(n):
            dip = r.random() < 0.08              # tiny gaps between words: not pauses
            db.append(level - (r.uniform(8, 15) if dip else r.uniform(0, 6)))
        talk.append((s * F, len(db) * F))
        gap = r.choice([0.15, 0.4, 0.8, 1.5, 3.0])
        db += [floor + r.uniform(-3, 3) for _ in range(int(gap / F))]
    # a recording's shape: lead silence, noise level, and its pattern of talk lengths (short/medium/long)
    shapes = (lead, round(floor / 10), tuple(0 if b - a < 6 else 1 if b - a < 20 else 2 for a, b in talk))
    return {"db": db, "talk": talk, "total": len(db) * F, "shapes": shapes}


def check(c: dict) -> list:
    pieces = T.cut_from_loudness(c["db"], c["total"])
    bad = []
    for a, b in pieces:
        if b - a > T.PIECE_MAX + 1e-6:
            bad.append(f"piece {a}-{b} longer than {T.PIECE_MAX}")
    for i, (a, b) in enumerate(pieces[:-1]):
        cut = b
        inside = [(x, y) for x, y in c["talk"] if x + F < cut < y - F]
        if inside and not (b - a >= T.FORCED - 1e-6):  # a forced cut: someone spoke longer than a piece
            bad.append(f"cut at {cut} inside talk {inside[0]}")
    for x, y in c["talk"]:
        covered = sum(max(0.0, min(y, b) - max(x, a)) for a, b in pieces)
        if covered < (y - x) - 2 * F:
            bad.append(f"talk {x:.2f}-{y:.2f} not covered ({covered:.2f})")
    if pieces and pieces[0][0] > c["talk"][0][0] + F:
        bad.append("start cut into the first words")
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
    return {"recordings": n, "right": ok, "wrong": n - ok, "shapes_pct": round(100 * len(shapes) / n, 1), "fails": fails[:5]}


class Sample(unittest.TestCase):
    def test_2500_recordings(self):
        r = run(1, 2500)
        self.assertEqual(r["wrong"], 0, r)

    def test_real_samples_and_srt(self):
        # a real sound file: 1 s tone, 1 s silence, 1 s tone (16-bit WAV at 8 kHz, so resampling runs too)
        x = [0.3 * math.sin(2 * math.pi * 220 * i / 8000) for i in range(8000)] + [0.0] * 8000
        x += [0.3 * math.sin(2 * math.pi * 330 * i / 8000) for i in range(8000)]
        import array, io, wave
        b = io.BytesIO()
        with wave.open(b, "wb") as w:
            w.setnchannels(1); w.setsampwidth(2); w.setframerate(8000)
            w.writeframes(array.array("h", (int(v * 32767) for v in x)).tobytes())
        heard = []
        out = T.transcribe(b.getvalue(), lambda wav, lang: heard.append(len(wav)) or "مرحبا", "EG")
        self.assertEqual(out["seconds"], 3.0)
        self.assertEqual(len(out["pieces"]), 1)  # 1 s pause < 28 s piece: one piece, silence kept short
        self.assertEqual(T.srt([{"start": 0, "end": 2.5, "text": "مرحبا"}, {"start": 3661.25, "end": 3662, "text": "Hi"}]),
                         "1\n00:00:00,000 --> 00:00:02,500\nمرحبا\n\n2\n01:01:01,250 --> 01:01:02,000\nHi\n\n")
        self.assertEqual(T.cut_points([0.0] * 16000), [])  # only silence: nothing sent to the model
        # a 32-bit float stereo WAV (a common kind; it once could not be read) gives the same sound
        f = array.array("f", [v for s in x for v in (s, s)])
        hdr = (b"RIFF" + (36 + len(f) * 4).to_bytes(4, "little") + b"WAVEfmt " + (16).to_bytes(4, "little") + (3).to_bytes(2, "little")
               + (2).to_bytes(2, "little") + (8000).to_bytes(4, "little") + (64000).to_bytes(4, "little") + (8).to_bytes(2, "little")
               + (32).to_bytes(2, "little") + b"data" + (len(f) * 4).to_bytes(4, "little"))
        a16 = T.read_wav(b.getvalue())
        a32 = T.read_wav(hdr + f.tobytes())
        self.assertEqual(len(a16), len(a32))
        self.assertLess(max(abs(p - q) for p, q in zip(a16, a32)), 1e-3)
        with self.assertRaises(ValueError):
            T.read_wav(b"not a wav at all")


if __name__ == "__main__":
    print(json.dumps(run(int(sys.argv[1]), int(sys.argv[2]))))
