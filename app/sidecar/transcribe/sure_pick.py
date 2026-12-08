"""Pick SURE_MEAN / SURE_LOW (transcribe.py) from per-clip speech results (Task 1, 2026-12-08).
usage: python3 -I sure_pick.py cal_ar_eg.jsonl cal_en_us.jsonl
Each file: one JSON line per clip {"i", "wer", "werr", "words", "sec", "mean", "low"} (asr_eval.py chat: per-clip
results, 300 FLEURS test clips per language, seed 7); i < 150 = tune, i >= 150 = held-out (never used to pick).
A clip is BAD when WER >= 0.30, GOOD when WER <= 0.05. "Not sure" = mean < SURE_MEAN or low > SURE_LOW (same rule as is_sure).
Goal: catch most BAD, flag few GOOD. Score = caught% - false-alarm%, with false alarms kept <= MAX_FA.
"""
import json
import sys

MAX_FA = 0.10


def flagged(c, m, l):
    return not (c["mean"] >= m and c["low"] <= l)


def rates(clips, m, l):
    bad = [c for c in clips if c["wer"] >= 0.30]
    good = [c for c in clips if c["wer"] <= 0.05]
    caught = sum(flagged(c, m, l) for c in bad)
    fa = sum(flagged(c, m, l) for c in good)
    return caught, len(bad), fa, len(good)


def show(name, clips, m, l):
    c, b, f, g = rates(clips, m, l)
    return f"{name}: caught {c}/{b} = {100*c/max(b,1):.1f} %, false alarms {f}/{g} = {100*f/max(g,1):.1f} %"


sets = {}
for path in sys.argv[1:]:
    per = sorted((json.loads(l) for l in open(path, encoding="utf-8") if l.strip()), key=lambda c: c["i"])
    lang = "ar" if "ar_eg" in path else "en"
    d = {"wer": round(100 * sum(c["werr"] for c in per) / max(1, sum(c["words"] for c in per)), 2),
         "sec_per_clip": round(sum(c["sec"] for c in per) / max(1, len(per)), 2)}
    sets[lang] = ([c for c in per if c["i"] < 150], [c for c in per if c["i"] >= 150], d)
tune = sum((v[0] for v in sets.values()), [])
held = sum((v[1] for v in sets.values()), [])

means = sorted({round(x / 100, 2) for x in range(-200, 1)})
lows = sorted({round(x / 100, 2) for x in range(0, 101)})
best = None
for m in means:
    for l in lows:
        c, b, f, g = rates(tune, m, l)
        cr, fr = c / max(b, 1), f / max(g, 1)
        if fr > MAX_FA:
            continue
        key = (cr - fr, -fr, m, -l)  # tie: fewer false alarms, then the gentlest thresholds
        if best is None or key > best[0]:
            best = (key, m, l)
_, M, L = best
print("picked SURE_MEAN =", M, " SURE_LOW =", L)
for label, m, l in (("before", -0.35, 0.12), ("after", M, L)):
    print(f"--- {label} (mean {m}, low {l})")
    print(" ", show("tune all     ", tune, m, l))
    print(" ", show("held-out all ", held, m, l))
    for lang, (t, h, _) in sets.items():
        print(" ", show(f"tune {lang}      ", t, m, l))
        print(" ", show(f"held-out {lang}  ", h, m, l))
for lang, (t, h, d) in sets.items():
    allc = t + h
    print(lang, "clips", len(allc), "WER", d["wer"], "s/clip", d["sec_per_clip"],
          "bad", sum(c["wer"] >= .3 for c in allc), "good", sum(c["wer"] <= .05 for c in allc))
