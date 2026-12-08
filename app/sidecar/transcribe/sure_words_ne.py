"""Task 14, option W: colour single WORDS the speech model doubts, instead of whole lines. Measure only:
transcribe.py is not changed. Reads per-clip runs that kept every token's score (sure_runs.py or
app/engine/tests/speech_memory_run.py output) and compares W with the line rules A and B on the same clips.

A word = the tokens from one that starts with a space up to the next; its score = its least sure token.
A word is coloured when its score < log(P). A word was really wrong when the alignment with the correct
text (after asr_eval.clean, the same cleaning as every WER here) says it was changed or added.
Tune (picks P) and held-out (checked once, after) are separate files.

usage: python3 -I sure_words_ne.py --tune A.jsonl [B.jsonl...] --held C.jsonl [D.jsonl...]
"""
from __future__ import annotations

import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from asr_eval import clean, score  # noqa: E402  (same cleaning and WER as every earlier measurement)

END = ("<|im_end|>", "</s>", "<|endoftext|>")
BAD, GOOD, MAX_FA = 0.30, 0.05, 0.10


def words(toks: list) -> list:
    """[(word text, least log-prob)] of the transcript part (after <asr_text>)."""
    k = next((j for j, t in enumerate(toks) if "<asr_text>" in t[0]), -1)
    out = []
    for tok, lp in toks[k + 1:]:
        if tok in END:
            continue
        if not out or tok.startswith((" ", "Ġ")):
            out.append([tok, lp])
        else:
            out[-1][0] += tok
            out[-1][1] = min(out[-1][1], lp)
    return [(w.strip(), lp) for w, lp in out]


def wrong_flags(ref: str, hyp_words: list) -> list:
    """For each model word: True when the alignment marks any of its cleaned parts changed or added,
    None when it cleans to nothing (punctuation only: never coloured, never counted)."""
    parts = [clean(w).split() for w in hyp_words]
    h = [p for ps in parts for p in ps]
    r = clean(ref).split()
    # Levenshtein table, then walk back to mark each hyp word right (match) or wrong (sub / insert)
    d = [[0] * (len(h) + 1) for _ in range(len(r) + 1)]
    for i in range(len(r) + 1): d[i][0] = i
    for j in range(len(h) + 1): d[0][j] = j
    for i in range(1, len(r) + 1):
        for j in range(1, len(h) + 1):
            d[i][j] = min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + (r[i - 1] != h[j - 1]))
    bad = [False] * len(h)
    i, j = len(r), len(h)
    while j > 0:  # on a tie prefer: same word, then added word, then missing word, then changed word
        if i > 0 and r[i - 1] == h[j - 1] and d[i][j] == d[i - 1][j - 1]:
            i, j = i - 1, j - 1
        elif d[i][j] == d[i][j - 1] + 1:
            bad[j - 1] = True; j -= 1
        elif i > 0 and d[i][j] == d[i - 1][j] + 1:
            i -= 1
        else:
            bad[j - 1] = True; i, j = i - 1, j - 1
    out, n = [], 0
    for ps in parts:
        out.append(None if not ps else any(bad[n:n + len(ps)])); n += len(ps)
    return out


def clip(c: dict) -> dict:
    """One clip: its WER, the line numbers of transcribe.sureness(), and its words with right/wrong."""
    text = c.get("text") if "text" in c else (c.get("lang", "") + "<asr_text>" + c["hyp"])
    k = text.find("<asr_text>")
    hyp = text[k + 10:].strip() if k >= 0 else text.strip()
    e, n, _, _ = score(c["ref"], hyp)
    ws = words(c["toks"])
    k2 = next((j for j, t in enumerate(c["toks"]) if "<asr_text>" in t[0]), -1)
    lp = [t[1] for t in c["toks"][k2 + 1:]] if k2 >= 0 else [t[1] for t in c["toks"]]  # = sureness(): end token kept
    lang = "ar" if any("؀" <= ch <= "ۿ" for ch in c["ref"]) else "en"
    return {"wer": e / max(n, 1), "lang": lang, "mean": sum(lp) / max(len(lp), 1),
            "low": sum(v < math.log(.5) for v in lp) / max(len(lp), 1),
            "words": [(w, s, b) for (w, s), b in zip(ws, wrong_flags(c["ref"], [w for w, _ in ws]))]}


def line_rule(m, lo):
    return lambda c: not (c["mean"] >= m and c["low"] <= lo)  # True = the line is coloured "not sure"


def word_rule(p):
    t = math.log(p)
    return lambda c: [w for w in c["words"] if w[2] is not None and w[1] < t]  # the coloured words


def report(name: str, cl: list, flag) -> dict:
    """flag(c) -> True/False for a line rule, or the list of coloured words for W."""
    bad = [c for c in cl if c["wer"] >= BAD]; good = [c for c in cl if c["wer"] <= GOOD]
    r = {"name": name, "bad": len(bad), "good": len(good),
         "caught": sum(bool(flag(c)) for c in bad), "flagged": sum(bool(flag(c)) for c in good)}
    allw = [w for c in cl for w in c["words"] if w[2] is not None]
    if allw and name.startswith("W"):  # word numbers only for the word rule
        col = [w for c in cl for w in flag(c)]
        r.update(words=len(allw), wrong=sum(w[2] for w in allw), coloured=len(col),
                 coloured_wrong=sum(w[2] for w in col),
                 good_words_coloured=sum(len(flag(c)) for c in good), good_words=sum(len([w for w in c["words"] if w[2] is not None]) for c in good))
    return r


def show(r: dict) -> str:
    s = (f"{r['name']}: bad lines with a mark {r['caught']}/{r['bad']} = {100 * r['caught'] / max(r['bad'], 1):.1f} %, "
         f"good lines with a mark {r['flagged']}/{r['good']} = {100 * r['flagged'] / max(r['good'], 1):.1f} %")
    if "coloured" in r:
        s += (f"; coloured words {r['coloured']}/{r['words']} = {100 * r['coloured'] / max(r['words'], 1):.1f} %, "
              f"of them really wrong {r['coloured_wrong']}/{r['coloured']} = {100 * r['coloured_wrong'] / max(r['coloured'], 1):.1f} %, "
              f"wrong words coloured {r['coloured_wrong']}/{r['wrong']} = {100 * r['coloured_wrong'] / max(r['wrong'], 1):.1f} %")
    return s


def rules(A, B, bp):
    """The four options on the page: A, B, W, and E = W's words + a thin coral edge on lines rule B doubts."""
    W = word_rule(bp)
    E = lambda c: bool(W(c)) or B(c)  # marked when a word is coloured or the line has an edge
    return (("A one rule", A), ("B Arabic its own", B), (f"W words < {bp:.2f}", W), ("E words + edge", E))


def page_numbers(held: list, A, B, bp) -> dict:
    """Held-out numbers for mockups/notsure_options.html (MEAS)."""
    out = {}
    ar = [c for c in held if c["lang"] == "ar"]; en = [c for c in held if c["lang"] == "en"]
    for (name, f), k in zip(rules(A, B, bp), "ABWE"):
        ra, re_ = report(name, ar, f), report(name, en, f)
        out[k] = {"good": ra["good"], "good_marked": ra["flagged"], "bad": ra["bad"], "bad_marked": ra["caught"],
                  "en_good": re_["good"], "en_good_marked": re_["flagged"]}
        if k == "W":
            out[k].update(words=ra["words"], col=ra["coloured"], col_wrong=ra["coloured_wrong"], wrong=ra["wrong"])
    return out


def load(paths: list) -> list:
    return [clip(json.loads(l)) for p in paths for l in open(p, encoding="utf-8")]


def main(argv: list) -> None:
    i = argv.index("--held")
    tune, held = load(argv[argv.index("--tune") + 1:i]), load(argv[i + 1:])
    A = line_rule(-0.06, 0.04)                        # today, every language
    B = lambda c: line_rule(-0.07, 0.04)(c) if c["lang"] == "ar" else A(c)  # Task 9: Arabic its own
    grid = [x / 100 for x in range(2, 91)]
    best, bp = None, None
    for p in grid:  # same rule as Tasks 1 and 9: most bad caught with at most 10 % good marked, on tune
        r = report("", tune, word_rule(p))
        if r["flagged"] <= MAX_FA * r["good"]:
            key = (r["caught"] / max(r["bad"], 1) - r["flagged"] / max(r["good"], 1), p)
            if best is None or key > best: best, bp = key, p
    print(f"W picked on tune: a word is coloured when its chance < {bp:.2f}")
    for setname, cl in (("tune", tune), ("held-out", held)):
        for lang in ("ar", "en"):
            sub = [c for c in cl if c["lang"] == lang]
            if not sub: continue
            print(f"--- {setname} {lang}: {len(sub)} clips, WER {sum(c['wer'] for c in sub) / len(sub):.3f}")
            for name, f in rules(A, B, bp):
                print("  " + show(report(name, sub, f)))
    if os.environ.get("PAGE_JSON"):
        json.dump(page_numbers(held, A, B, bp), open(os.environ["PAGE_JSON"], "w"), indent=1)
    print("--- held-out, W at other chances (to see the trade-off; not picked on these)")
    for p in (0.1, 0.2, 0.3, 0.4, 0.5):
        print("  " + show(report(f"W < {p:.2f} ar", [c for c in held if c["lang"] == "ar"], word_rule(p))))


if __name__ == "__main__":
    main(sys.argv[1:])
