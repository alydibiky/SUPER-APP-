"""Pick SURE_MEAN / SURE_LOW (transcribe.py) from per-clip speech results (Task 1, 2026-12-08; per language: Task 9).
usage: python3 -I sure_pick.py cal_ar_eg.jsonl cal_en_us.jsonl [cal9_ar_train.jsonl ...]
Each file: one JSON line per clip {"i", "wer", "werr", "words", "sec", "mean", "low"} (asr_eval.py chat: per-clip
results). The language comes from the file name (ar_ / en_). Test files: i < 150 = tune, i >= 150 = held-out. Train files
(name has "train"): the first half = tune, the second half = held-out. Held-out is never used to pick.
A clip is BAD when WER >= 0.30, GOOD when WER <= 0.05. "Not sure" = mean < SURE_MEAN or low > SURE_LOW (same rule as is_sure).
Goal: catch most BAD, flag few GOOD. Score = caught% - false-alarm%, with false alarms kept <= MAX_FA.
Prints the one shared pick (what transcribe.py uses today) and a separate pick per language, before -> after.
"""
import json
import sys

MAX_FA = 0.10
NOW = (-0.06, 0.04)  # transcribe.py today (Task 1)
OLD = (-0.35, 0.12)  # before Task 1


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


def pick(tune, max_fa=MAX_FA):
    """The (mean, low) pair with the most bad caught minus good flagged on tune, never more than max_fa flagged."""
    best = None
    for m in sorted({round(x / 100, 2) for x in range(-200, 1)}):
        for l in sorted({round(x / 100, 2) for x in range(0, 101)}):
            c, b, f, g = rates(tune, m, l)
            cr, fr = c / max(b, 1), f / max(g, 1)
            if fr > max_fa:
                continue
            key = (cr - fr, -fr, m, -l)  # tie: fewer false alarms, then the gentlest thresholds
            if best is None or key > best[0]:
                best = (key, m, l)
    return best[1], best[2]


def load(paths):
    """{lang: (tune, held)} from the result files."""
    sets = {}
    for path in paths:
        per = sorted((json.loads(x) for x in open(path, encoding="utf-8") if x.strip()), key=lambda c: c["i"])
        lang = "ar" if "ar_" in path else "en"
        half = len(per) // 2 if "train" in path else 150
        t, h = sets.get(lang, ([], []))
        sets[lang] = (t + [c for c in per if c["i"] < half], h + [c for c in per if c["i"] >= half])
    return sets


def main(paths):
    sets = load(paths)
    tune = sum((v[0] for v in sets.values()), [])
    held = sum((v[1] for v in sets.values()), [])
    M, L = pick(tune)
    print("one shared pick on all tune clips: SURE_MEAN =", M, " SURE_LOW =", L)
    per = {lang: pick(t) for lang, (t, h) in sets.items()}
    for lang, (m, l) in per.items():
        print(f"per-language pick {lang}: SURE_MEAN = {m}  SURE_LOW = {l}")
    for label, th in (("before Task 1", {k: OLD for k in sets}), ("today (shared)", {k: NOW for k in sets}),
                      ("shared, re-picked with the new clips", {k: (M, L) for k in sets}), ("per language", per)):
        print(f"--- {label}: " + ", ".join(f"{k} mean {v[0]} low {v[1]}" for k, v in th.items()))
        for lang, (t, h) in sets.items():
            print(" ", show(f"tune {lang}     ", t, *th[lang]))
            print(" ", show(f"held-out {lang} ", h, *th[lang]))
        c = [rates(h, *th[lang]) for lang, (t, h) in sets.items()]
        b, g = sum(x[1] for x in c), sum(x[3] for x in c)
        print(f"  held-out all : caught {sum(x[0] for x in c)}/{b}, false alarms {sum(x[2] for x in c)}/{g}")
    for lang, (t, h) in sets.items():
        allc = t + h
        wer = 100 * sum(c["werr"] for c in allc) / max(1, sum(c["words"] for c in allc))
        print(lang, "clips", len(allc), f"(tune {len(t)}, held-out {len(h)})", f"WER {wer:.2f} %",
              "bad", sum(c["wer"] >= .3 for c in allc), "good", sum(c["wer"] <= .05 for c in allc),
              "s/clip", round(sum(c["sec"] for c in allc) / max(1, len(allc)), 2))


if __name__ == "__main__":
    main(sys.argv[1:])
