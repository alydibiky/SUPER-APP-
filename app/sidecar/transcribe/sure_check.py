"""Second check of the "not sure" rule (2026-12-08, Ali: "try to improve it as much as u can").
Reads runs saved by sure_runs.py. Numbers and the decision: docs/HELPER_NOTES.md, "Not sure re-check".
Try 'not sure' rules on saved per-clip runs. Tune = ar_eg TRAIN clips + en_us test i<150 (picked here only).
Held-out = ar_eg TEST clips + en_us test i>=150 (looked at once, after picking). bad = WER>=0.30, good = WER<=0.05.
usage: python3 -I analyze.py DIR"""
import itertools, json, math, sys
D = sys.argv[1]
def rd(p): return [json.loads(l) for l in open(f"{D}/{p}")]
def feats(c):
    t = c["toks"]; k = next((j for j, x in enumerate(t) if "<asr_text>" in x[0]), -1)
    lp = [x[1] for x in t[k + 1:]] if k >= 0 else [x[1] for x in t]
    lp = [v for v, x in zip(lp, (t[k + 1:] if k >= 0 else t)) if x[0] not in ("<|im_end|>", "</s>", "<|endoftext|>")] or [0.0]
    # words: a token starting with a space (or the first) starts a word; a word's score = its lowest token
    ws, cur = [], None
    for x in (t[k + 1:] if k >= 0 else t):
        if x[0] in ("<|im_end|>", "</s>", "<|endoftext|>"): continue
        if cur is None or x[0].startswith((" ", "Ġ")): ws.append(x[1]); cur = 1
        else: ws[-1] = min(ws[-1], x[1])
    ws = ws or [0.0]; s = sorted(lp)
    return {"mean": sum(lp) / len(lp), "low": sum(v < math.log(.5) for v in lp) / len(lp), "least": s[0],
            "worst3": sum(s[:3]) / min(3, len(s)), "wlow": sum(v < math.log(.5) for v in ws) / len(ws),
            "wlow2": sum(v < math.log(.2) for v in ws) / len(ws), "nlow2": sum(v < math.log(.2) for v in ws)}
def prep(rows, lang):
    out = []
    for c in rows:
        f = feats(c); f.update(wer=c["wer"], lang=lang); out.append(f)
    return out
ar_tr, ar_te, en = prep(rd("ar_train.jsonl"), "ar"), prep(rd("ar_test.jsonl"), "ar"), rd("en_test.jsonl")
en_tu = prep([c for c in en if c["i"] < 150], "en"); en_ho = prep([c for c in en if c["i"] >= 150], "en")
def rates(cl, rule):
    bad = [c for c in cl if c["wer"] >= .30]; good = [c for c in cl if c["wer"] <= .05]
    return sum(not rule(c) for c in bad), len(bad), sum(not rule(c) for c in good), len(good)
def line(name, cl, rule):
    a, b, f, g = rates(cl, rule)
    return f"{name}: bad caught {a}/{b} = {100*a/max(b,1):.1f} %, good flagged {f}/{g} = {100*f/max(g,1):.1f} %"
now = lambda c: c["mean"] >= -0.06 and c["low"] <= 0.04
print("sizes: ar train", len(ar_tr), "ar test", len(ar_te), "en tune", len(en_tu), "en held-out", len(en_ho))
for n, cl in [("AR tune", ar_tr), ("EN tune", en_tu), ("AR held-out", ar_te), ("EN held-out", en_ho)]: print("NOW", line(n, cl, now))
# grid: two features, one threshold each, per language; score = caught% - flagged%, flagged <= MAXFA on tune
F = ["mean", "low", "least", "worst3", "wlow", "wlow2", "nlow2"]
GRID = {"mean": [-x / 100 for x in range(1, 60)], "low": [x / 100 for x in range(0, 40)], "least": [-x / 4 for x in range(1, 60)],
        "worst3": [-x / 10 for x in range(1, 80)], "wlow": [x / 100 for x in range(0, 50)], "wlow2": [x / 100 for x in range(0, 40)], "nlow2": [0, 1, 2, 3, 4]}
HI = {"mean": True, "least": True, "worst3": True}  # sure when feature >= cut (else <= cut)
def mk(fa, ca, fb, cb):
    ok = lambda c, f, x: c[f] >= x if HI.get(f) else c[f] <= x
    return lambda c: ok(c, fa, ca) and ok(c, fb, cb)
MAXFA = float(sys.argv[2]) if len(sys.argv) > 2 else 0.08
best = {}
for lang, tune in [("ar", ar_tr), ("en", en_tu)]:
    cands = []
    for fa, fb in itertools.combinations(F, 2):
        for ca in GRID[fa]:
            for cb in GRID[fb]:
                a, b, f, g = rates(tune, mk(fa, ca, fb, cb))
                if f / max(g, 1) <= MAXFA: cands.append((a / max(b, 1) - f / max(g, 1), a, -f, fa, ca, fb, cb))
    cands.sort(reverse=True); best[lang] = cands[0]
    print(lang, "top 5 on tune:", [(round(x[0], 3), x[3], x[4], x[5], x[6]) for x in cands[:5]])
for lang, tune, ho in [("ar", ar_tr, ar_te), ("en", en_tu, en_ho)]:
    _, _, _, fa, ca, fb, cb = best[lang]; r = mk(fa, ca, fb, cb)
    print(f"PICK {lang}: {fa} {'>=' if HI.get(fa) else '<='} {ca} and {fb} {'>=' if HI.get(fb) else '<='} {cb}")
    print("  ", line("tune", tune, r)); print("  ", line("HELD-OUT", ho, r)); print("  ", line("held-out with NOW", ho, now))
