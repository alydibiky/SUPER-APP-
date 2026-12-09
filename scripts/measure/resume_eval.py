"""asr_eval.run, clip by clip, saved as it goes (resumes after a crash). Same rows, order (seed 7) and scoring."""
import json, os, random, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "app", "sidecar", "transcribe"))
import asr_eval as A
spec, tsv, audio, n, out = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5]
rows = A.load(tsv); random.Random(7).shuffle(rows); rows = rows[:n]
done = {}
if os.path.exists(out):
    for line in open(out, encoding="utf-8"):
        d = json.loads(line); done[d["f"]] = d
go = A.engine(spec)
with open(out, "a", encoding="utf-8") as fo:
    for f, ref in rows:
        if f in done: continue
        t = time.time(); hyp = go(os.path.join(audio, f)); s = time.time() - t
        a, b, c, d = A.score(ref, hyp)
        fo.write(json.dumps({"f": f, "we": a, "wn": b, "ce": c, "cn": d, "s": round(s, 2), "ref": ref[:80], "hyp": hyp[:80]}, ensure_ascii=False) + "\n"); fo.flush()
