"""W (Ali's pick A + W, 2026-12-08): inside a line that A's rule colours, mark the word the model doubts most.
Measured on runs saved by sure_runs.py, before anything is built (NS-U6).

A word's score = its lowest token log-probability (a token starting with a space starts a word, as in
sure_check.py). The marked words: the lowest-scoring word, and a second one if it is also under the cut;
nothing when no word is under the cut ("no single word stands out", NS-U4).
Which words are really wrong: the model's words lined up with the correct text (the same cleaning as asr_eval.py);
a model word that was swapped or added is wrong.

Picked on TUNE only (ar_eg train), then checked once on HELD-OUT (ar_eg test).
usage: python3 -I sure_words.py ar_train.jsonl ar_test.jsonl"""
import json, math, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from asr_eval import clean  # the same cleaning as every earlier measurement

END = ("<|im_end|>", "</s>", "<|endoftext|>")
SURE_MEAN, SURE_LOW = -0.06, 0.04  # A's rule (transcribe.py), unchanged


def words_scored(toks):
    """[(word, score)] from the tokens after <asr_text>."""
    k = next((j for j, x in enumerate(toks) if "<asr_text>" in x[0]), -1)
    out = []
    for tok, lp in toks[k + 1:]:
        if tok in END:
            continue
        if not out or tok.startswith((" ", "Ġ")):
            out.append([tok.replace("Ġ", " ").strip(), lp])
        else:
            out[-1][0] += tok
            out[-1][1] = min(out[-1][1], lp)
    return [(w, s) for w, s in out if clean(w)]


def line_scores(toks):
    k = next((j for j, x in enumerate(toks) if "<asr_text>" in x[0]), -1)
    lp = [x[1] for x in toks[k + 1:] if x[0] not in END] or [0.0]
    return sum(lp) / len(lp), sum(v < math.log(.5) for v in lp) / len(lp)


def wrong_flags(ref, hyp_words):
    """For each model word: True when it is swapped or added (lined up with the correct text)."""
    r = clean(ref).split()
    h = [clean(w) for w in hyp_words]
    n, m = len(h), len(r)
    d = [[0] * (m + 1) for _ in range(n + 1)]
    for i in range(n + 1):
        d[i][0] = i
    for j in range(m + 1):
        d[0][j] = j
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            d[i][j] = min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + (h[i - 1] != r[j - 1]))
    bad = [False] * n
    i, j = n, m
    while i > 0 or j > 0:
        if i > 0 and j > 0 and d[i][j] == d[i - 1][j - 1] + (h[i - 1] != r[j - 1]):
            bad[i - 1] = h[i - 1] != r[j - 1]
            i, j = i - 1, j - 1
        elif i > 0 and d[i][j] == d[i - 1][j] + 1:
            bad[i - 1] = True
            i -= 1
        else:
            j -= 1
    return bad


def marked(ws, cut):
    order = sorted(range(len(ws)), key=lambda i: ws[i][1])
    return [i for i in order[:2] if ws[i][1] < cut]


def measure(rows, cut):
    """Lines A colours that have a wrong word: how often a marked word is wrong (hit); all marked words: share wrong
    (precision); coloured lines with no wrong word: share with a mark (stray)."""
    hit = tot_w = marks = right_marks = stray = tot_ok = nomark = 0
    for c in rows:
        mean, low = line_scores(c["toks"])
        if mean >= SURE_MEAN and low <= SURE_LOW:
            continue  # a plain line: no word is ever marked (NS-U3)
        ws = words_scored(c["toks"])
        if not ws:
            continue
        bad = wrong_flags(c["ref"], [w for w, _ in ws])
        mk = marked(ws, cut)
        marks += len(mk)
        right_marks += sum(bad[i] for i in mk)
        if any(bad):
            tot_w += 1
            hit += any(bad[i] for i in mk)
            nomark += not mk
        else:
            tot_ok += 1
            stray += bool(mk)
    return {"coloured_with_a_wrong_word": tot_w, "a_marked_word_is_wrong": hit, "no_word_marked": nomark,
            "marks": marks, "marks_on_wrong_words": right_marks, "coloured_lines_all_right": tot_ok, "of_them_with_a_mark": stray}


def pct(a, b):
    return f"{a}/{b} = {100 * a / max(b, 1):.1f} %"


if __name__ == "__main__":
    tune = [json.loads(x) for x in open(sys.argv[1])]
    held = [json.loads(x) for x in open(sys.argv[2])]
    best = None
    for cut in [math.log(p / 100) for p in range(5, 96, 5)]:
        r = measure(tune, cut)
        # most coloured lines pointed at their mistake, minus marks on right words; at least half the marks right
        prec = r["marks_on_wrong_words"] / max(r["marks"], 1)
        score = r["a_marked_word_is_wrong"] / max(r["coloured_with_a_wrong_word"], 1) + prec
        if prec >= 0.5 and (best is None or score > best[0]):
            best = (score, cut, r)
    if best is None:
        print("no cut keeps half the marks on wrong words: W is not worth building"); sys.exit(0)
    _, cut, r = best
    print(f"picked on tune: a word is marked when its chance is under {math.exp(cut):.0%}")
    for name, rr in (("TUNE", r), ("HELD-OUT", measure(held, cut))):
        print(f"{name}: coloured lines with a mistake where a marked word IS the mistake: {pct(rr['a_marked_word_is_wrong'], rr['coloured_with_a_wrong_word'])}"
              f" (no word marked: {rr['no_word_marked']}); marks on wrong words: {pct(rr['marks_on_wrong_words'], rr['marks'])};"
              f" coloured lines with no mistake that still get a mark: {pct(rr['of_them_with_a_mark'], rr['coloured_lines_all_right'])}")
