"""sure_words.py: a coloured word is counted 'really wrong' only when it is. 10,000 generated transcripts with
known changes (seed 14) + held-out (seed 1414), HARD parts: Arabic/English, Eastern digits, tashkeel, أ/ا,
punctuation-only tokens, extra spaces, words cut into several tokens."""
import random

from sure_words_ne import words, wrong_flags

AR = ["الونش", "هيرفع", "الحمل", "على", "ارتفاع", "متر", "طن", "الساعة", "بكرة", "الموقع", "السلك", "الذراع", "يا", "باشا", "تمام"]
EN = ["crane", "lift", "load", "boom", "site", "tonnes", "rigging", "permit", "at", "seven", "KOC", "Ahmadi"]
FRESH = ["غلط", "كلمة", "مختلفة", "wrong", "other", "extra", "زيادة", "noise"]
DIG = "٠١٢٣٤٥٦٧٨٩"


def case(seed: int):
    r = random.Random(seed)
    pool = r.sample(AR + EN + [str(r.randint(10, 999)) for _ in range(4)], r.randint(3, 12))
    ref = list(pool)
    hyp, want = [], []
    fresh = iter(r.sample(FRESH, len(FRESH)))
    shapes = []
    for w in ref:
        x = r.random()
        if x < .08:
            shapes.append("del"); continue                      # missing word: nothing to colour
        if x < .16:
            f = next(fresh, None)
            if f: hyp.append(f); want.append(True); shapes.append("sub"); continue
        shown = w
        if w.isdigit() and r.random() < .5:
            shown = "".join(DIG[int(c)] for c in w); shapes.append("eastern")   # same after cleaning
        elif w == "الونش" and r.random() < .5:
            shown = "الوَنش"; shapes.append("tashkeel")
        hyp.append(shown); want.append(False)
        if r.random() < .08:
            f = next(fresh, None)
            if f: hyp.append(f); want.append(True); shapes.append("ins")
        if r.random() < .06:
            hyp.append(r.choice([".", "،", "?"])); want.append(None); shapes.append("punct")
    return " ".join(ref), hyp, want, "-".join(sorted(set(shapes)))


def run(seed0, n):
    bad, shapes = 0, set()
    for s in range(seed0, seed0 + n):
        ref, hyp, want, sh = case(s)
        shapes.add(sh)
        if wrong_flags(ref, hyp) != want:
            bad += 1
    return bad, len(shapes)


def test_generated_10000():
    bad, shapes = run(14 * 100000, 10000)
    assert bad == 0, f"{bad} of 10,000 wrong"
    assert shapes >= 40


def test_held_out_2500():
    assert run(1414 * 100000, 2500)[0] == 0


def test_words_from_tokens():
    toks = [["language Arabic", -.01], ["<asr_text>", 0], ["الو", -.2], ["نش", -1.5], [" هي", -.1], ["رفع", -.05],
            ["  ", -.01], [" ١٢", -.3], ["<|im_end|>", -3]]
    ws = words(toks)
    assert [w for w, _ in ws] == ["الونش", "هيرفع", "", "١٢"]
    assert ws[0][1] == -1.5  # a word is as unsure as its least sure piece
    assert wrong_flags("الونش هيرفع 12", [w for w, _ in ws]) == [False, False, None, False]
