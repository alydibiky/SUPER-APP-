"""Speaker names (TR-U6): assign() checked on 10,000 generated hard cases against a second, independent way of
counting (a sweep over every moment where something starts or stops, in whole centiseconds, so no rounding).
And, when the speaker pack is given, a real measurement on FLEURS recordings joined from different people.

  python3 -I test_speakers.py assign <from_seed> <n>          → pass rate + share of different shapes
  python3 -I test_speakers.py real <fleurs_dir> <models> <n> [seed] [raw]  → diarization error rate + speaker count
  pytest: a 2,500-case sample must all pass; the real test runs only with SPEAKERS_MODELS and FLEURS_DIR set.

HARD parts: zero-length lines and turns, lines and turns out of order, turns touching a line's edge, start > end,
missing or broken times, times as text (with spaces or Arabic digits), overlapping turns, ties, many speakers.
"""
from __future__ import annotations

import json
import os
import random
import struct
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import speakers as S  # noqa: E402

AR = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")
NAMES = ["Speaker 1", "Speaker 2", "Speaker 3", "Speaker 4", "Speaker 5", "Hany", "Ali", "علي", "Mr. Smith"]


def as_time(r: random.Random, cs: int, flags: set):
    """A time given in centiseconds, written the way it might arrive: a number, or (HARD) as text."""
    k = r.random()
    if k < 0.06:
        flags.add("text")
        return f"  {cs / 100}  "
    if k < 0.09:
        flags.add("arabic")
        return f"{cs / 100}".translate(AR)
    return cs / 100


def make(seed: int) -> dict:
    r = random.Random(seed)
    flags = set()
    total = r.choice([300, 1000, 3000, 12000, 60000])  # 3 s … 10 min, in centiseconds
    who = r.sample(NAMES, r.randint(1, 6))
    turns, truth_t = [], []
    t = r.choice([0, 0, r.randint(1, 200)])
    while t < total and len(turns) < r.choice([3, 10, 40]):
        ln = r.choice([0, r.randint(1, 30), r.randint(30, 600), r.randint(300, 3000)])
        if ln == 0:
            flags.add("zero_turn")
        s, e = t, t + ln
        sp = r.choice(who)
        if r.random() < 0.05:
            flags.add("rev_turn")
            s, e = e, s
        truth_t.append((min(s, e), max(s, e), sp))
        turns.append({"start": as_time(r, s, flags), "end": as_time(r, e, flags), "speaker": sp})
        g = r.choice([0, 0, -r.randint(1, 100), r.randint(1, 150)])  # touching, overlapping, or a gap
        flags.add({0: "touch"}.get(g, "overlap" if g < 0 else "gap"))
        t = max(0, e if ln else t + 1) + g if e >= s else s + g
    if r.random() < 0.05:
        flags.add("bad_turn")
        turns.append({"start": None, "end": 50, "speaker": r.choice(who)})
    if r.random() < 0.04:
        flags.add("no_name")
        turns.append({"start": 0, "end": 100, "speaker": ""})
    if r.random() < 0.3:
        flags.add("unsorted_turns")
        r.shuffle(turns)
    lines, truth_l = [], []
    for i in range(r.randint(1, 30)):
        k = r.random()
        if k < 0.1:
            a = b = r.randint(0, total)
            flags.add("zero_line")
        elif k < 0.2 and truth_t:
            s0, e0, _ = r.choice(truth_t)  # a line that exactly touches or matches a turn's edge
            a, b = (e0, e0 + r.randint(1, 300)) if r.random() < 0.5 else (max(0, s0 - r.randint(1, 300)), s0)
            flags.add("edge_line")
        else:
            a = r.randint(0, total)
            b = a + r.choice([r.randint(1, 100), r.randint(100, 2800)])
        line = {"start": as_time(r, a, flags), "end": as_time(r, b, flags), "text": r.choice(["الونش وصل", "OK", "", "  ", "تمام 👍"]), "n": i}
        if r.random() < 0.04:
            flags.add("rev_line")
            line["start"], line["end"] = line["end"], line["start"]
        if r.random() < 0.03:
            flags.add("bad_line")
            line["end"] = r.choice([None, "abc", float("inf")])
            a = b = None
        lines.append(line)
        truth_l.append((a, b))
    if r.random() < 0.3:
        flags.add("unsorted_lines")
        idx = list(range(len(lines)))
        r.shuffle(idx)
        lines, truth_l = [lines[i] for i in idx], [truth_l[i] for i in idx]
    return {"lines": lines, "turns": turns, "truth_l": truth_l, "truth_t": truth_t, "flags": flags, "who": len(who)}


def oracle(a, b, turns) -> str:
    """The same rules counted another way: whole centiseconds, a sweep over every start/stop moment."""
    if a is None:
        return ""
    a, b = min(a, b), max(a, b)  # rule: start > end is read the other way round
    ts = [(s, e, w) for s, e, w in turns if e > s]
    got, first = {}, {}
    if a == b:
        for s, e, w in ts:
            if s <= a < e:
                got[w] = got.get(w, 0) + 1
                first[w] = min(first.get(w, s), s)
    else:
        cuts = sorted({a, b} | {x for s, e, _ in ts for x in (s, e) if a < x < b})
        for p, q in zip(cuts, cuts[1:]):
            for s, e, w in ts:
                if s <= p and e >= q:
                    got[w] = got.get(w, 0) + (q - p)
                    first[w] = min(first.get(w, s), s)
    if not got:
        return ""
    return min(got, key=lambda w: (-got[w], first[w], w))


def run_assign(start: int, n: int) -> dict:
    ok, bad, shapes = 0, [], set()
    for seed in range(start, start + n):
        c = make(seed)
        out = S.assign(c["lines"], c["turns"])
        want = [oracle(a, b, c["truth_t"]) for a, b in c["truth_l"]]
        good = len(out) == len(c["lines"]) and all(o["speaker"] == w and {k: v for k, v in o.items() if k != "speaker"} == l
                                                   for o, w, l in zip(out, want, c["lines"]))
        good = good and all("speaker" not in l for l in c["lines"])  # the input is not changed
        ok += good
        if not good and len(bad) < 5:
            bad.append({"seed": seed, "want": want, "got": [o["speaker"] for o in out]})
        empty = sum(1 for w in want if not w)
        shapes.add((len(c["lines"]), len(c["turns"]), c["who"], tuple(sorted(c["flags"])), min(empty, 3)))
    return {"cases": n, "pass": ok, "pass_rate": round(100 * ok / n, 2), "shapes": round(100 * len(shapes) / n, 1), "fails": bad}


# ---- real measurement: FLEURS clips of different people joined into one recording (known truth) ----
def _tsv(path: str) -> list:
    rows = []
    for line in open(path, encoding="utf-8"):
        p = line.rstrip("\n").split("\t")
        if len(p) > 6:
            rows.append((p[1], p[6].strip().upper()))  # file, gender
    return rows


def _wav(path: str, x: list) -> None:
    import array
    a = array.array("h", (max(-32768, min(32767, int(v * 32767))) for v in x))
    with open(path, "wb") as f:
        f.write(b"RIFF" + struct.pack("<I", 36 + 2 * len(a)) + b"WAVEfmt " + struct.pack("<IHHIIHH", 16, 1, 1, 16000, 32000, 2, 16)
                + b"data" + struct.pack("<I", 2 * len(a)) + a.tobytes())


def _gain(x: list, target_db: float) -> list:
    """The clip with its loud part (95th percentile of 30 ms frames) set to target_db; never clipped above ±1."""
    from transcribe import loudness
    db = sorted(loudness(x))
    if not db:
        return x
    g = 10 ** ((target_db - db[int(0.95 * (len(db) - 1))]) / 20)
    return [max(-1.0, min(1.0, v * g)) for v in x]


def _voiced(x: list) -> tuple:
    """(start, end) in seconds of the voice inside one clip: frames within 35 dB of the loudest part (FLEURS clips
    are clean read speech with quiet ends). Uses the app's own loudness meter."""
    from transcribe import loudness, FRAME
    db = loudness(x)
    if not db:
        return 0.0, 0.0
    top = sorted(db)[int(0.95 * (len(db) - 1))]
    on = [i for i, v in enumerate(db) if v > top - 35]
    return (on[0] * FRAME, min((on[-1] + 1) * FRAME, len(x) / 16000)) if on else (0.0, len(x) / 16000)


def run_real(fleurs: str, models: str, n: int, seed: int = 11, out_dir: str = "/tmp", level: bool = True) -> dict:
    """FLEURS has no speaker id, so different people are made sure by gender: one man + one woman = 2 speakers,
    alternating 2–4 times with 0.3–1.5 s pauses; one clip alone = 1 speaker. Said openly in the notes.
    level=True: some FLEURS clips are ~40 dB quieter than others (almost silent), which no real call has, so each clip
    is set to the same loudness and then given a random 0–12 dB gap. level=False keeps the clips as they are."""
    from transcribe import read_wav
    r = random.Random(seed)
    sets = {}
    for lang in ("ar_eg", "en_us"):
        sets[lang] = {"MALE": [], "FEMALE": []}
        for split in ("test", "train"):  # ar_eg's test set has women only: its men come from the train set
            tsv, folder = os.path.join(fleurs, lang, split + ".tsv"), os.path.join(fleurs, lang, split)
            if os.path.isfile(tsv) and os.path.isdir(folder):
                for f, g in _tsv(tsv):
                    if g in sets[lang] and os.path.isfile(os.path.join(folder, f)):
                        sets[lang][g].append(os.path.join(folder, f))
        if not (sets[lang]["MALE"] and sets[lang]["FEMALE"]):
            raise SystemExit(f"{lang}: need clips of both men and women (test or train set)")
    ders, raws, right, res, lines, lines_ok = [], [], 0, [], 0, 0
    for i in range(n):
        lang = r.choice(list(sets))
        two = r.random() < 0.75
        picks = [r.choice(sets[lang]["MALE"]), r.choice(sets[lang]["FEMALE"])] if two else [r.choice(sets[lang][r.choice(["MALE", "FEMALE"])])]
        audio = [read_wav(open(p, "rb").read()) for p in picks]
        if level:  # realistic loudness: same level first, then a random 0–12 dB gap (someone further from the phone)
            audio = [_gain(a, -20.0 - r.uniform(0, 12)) for a in audio]
        x, truth, t = [], [], 0.0
        order = [0, 1] * r.randint(1, 2) if two else [0]
        part = {k: 0 for k in range(len(picks))}
        for k in order:
            clip = audio[k]
            half = len(clip) // (order.count(k))
            piece = clip[part[k] * half:(part[k] + 1) * half]
            part[k] += 1
            a0, b0 = _voiced(piece)  # the truth is where the voice is, not the clip's quiet start and end
            truth.append({"start": round(t + a0, 3), "end": round(t + b0, 3), "speaker": "AB"[k]})
            x += piece
            t += len(piece) / 16000
            gap = r.uniform(0.3, 1.5)
            x += [0.0] * int(gap * 16000)
            t += gap
        path = os.path.join(out_dir, f"mix_{seed}_{i}.wav")
        _wav(path, x)
        guess = S.diarize(path, None, models)
        raw, d = S.der(truth, guess), S.der(truth, guess, collar=0.25)
        ders.append(d["der"])
        raws.append(raw["der"])
        right += d["found_speakers"] == d["true_speakers"]
        # what Ali sees: each piece of the recording as one transcript line → does it get the right person's name?
        got = S.assign([{"start": tt["start"], "end": tt["end"]} for tt in truth], guess)
        for tt, g in zip(truth, got):
            lines += 1
            lines_ok += bool(g["speaker"]) and d["match"].get(tt["speaker"]) == g["speaker"]
        res.append({"lang": lang, "two": two, "der_raw": raw["der"], **{k: v for k, v in d.items() if k != "match"}})
        os.remove(path)
    ders.sort()
    return {"clips": n, "der_mean": round(100 * sum(ders) / n, 2), "der_median": round(100 * ders[n // 2], 2),
            "der_raw_mean": round(100 * sum(raws) / n, 2), "count_right": round(100 * right / n, 1),
            "lines": lines, "line_name_right": round(100 * lines_ok / max(lines, 1), 2),
            "by_lang": {L: {"clips": sum(1 for x in res if x["lang"] == L),
                            "der_mean": round(100 * sum(x["der"] for x in res if x["lang"] == L) / max(1, sum(1 for x in res if x["lang"] == L)), 2),
                            "count_right": round(100 * sum(x["found_speakers"] == x["true_speakers"] for x in res if x["lang"] == L) / max(1, sum(1 for x in res if x["lang"] == L)), 1)}
                        for L in sets},
            "per": res}


class TestAssign(unittest.TestCase):
    def test_sample_2500(self):
        r = run_assign(1, 2500)
        self.assertEqual(r["pass"], 2500, r["fails"])

    def test_examples(self):
        turns = [{"start": 0, "end": 5, "speaker": "Speaker 1"}, {"start": 5, "end": 9, "speaker": "Speaker 2"}]
        lines = [{"start": 1, "end": 4, "text": "a"}, {"start": 4, "end": 8, "text": "b"}, {"start": 5, "end": 5, "text": "c"},
                 {"start": 9, "end": 12, "text": "d"}, {"start": 8, "end": 3, "text": "e"}, {"start": None, "end": 1, "text": "f"}]
        self.assertEqual([o["speaker"] for o in S.assign(lines, turns)],
                         ["Speaker 1", "Speaker 2", "Speaker 2", "", "Speaker 2", ""])
        self.assertEqual(S.assign([], turns), [])
        self.assertEqual(S.assign(lines[:1], []), [{**lines[0], "speaker": ""}])

    def test_der(self):
        t = [{"start": 0, "end": 2, "speaker": "A"}, {"start": 3, "end": 5, "speaker": "B"}]
        self.assertEqual(S.der(t, [{"start": 0, "end": 2, "speaker": "Speaker 2"}, {"start": 3, "end": 5, "speaker": "Speaker 1"}])["der"], 0.0)
        self.assertEqual(S.der(t, [{"start": 0, "end": 5, "speaker": "Speaker 1"}])["der"], 0.75)  # 1 s false + 2 s wrong of 4 s


@unittest.skipUnless(os.environ.get("SPEAKERS_MODELS") and os.environ.get("FLEURS_DIR"), "speaker pack or FLEURS not given")
class TestReal(unittest.TestCase):
    def test_real_20(self):
        r = run_real(os.environ["FLEURS_DIR"], os.environ["SPEAKERS_MODELS"], 20)
        self.assertLess(r["der_mean"], 30, r)


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "assign":
        print(json.dumps(run_assign(int(sys.argv[2]), int(sys.argv[3])), ensure_ascii=False))
    elif len(sys.argv) > 1 and sys.argv[1] == "real":
        a = sys.argv
        r = run_real(a[2], a[3], int(a[4]), int(a[5]) if len(a) > 5 else 11, level=not (len(a) > 6 and a[6] == "raw"))
        r.pop("per")
        print(json.dumps(r))
    else:
        unittest.main()
