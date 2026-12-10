"""Run the maths strength test on the solver: python3 run.py <seed> <n> [hard_share] [workers].
Prints the pass rate per level and per kind, and the failure classes with one example each.
Each request runs in a worker with a 10 s alarm (the app's own limit, solver.TIME_LIMIT)."""
from __future__ import annotations

import json
import os
import signal
import sys
import time
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.dirname(HERE)]
import gen  # noqa: E402
import grade  # noqa: E402
import solver  # noqa: E402


class Slow(Exception):
    pass


RANG = [False]


def _alarm(*_):
    RANG[0] = True  # the solver catches every exception as "failed"; this flag keeps "too slow" honest
    raise Slow()


PROBS: list = []  # filled before the pool forks; workers get only the index (keys hold functions)


def work(i):
    p = PROBS[i]
    signal.signal(signal.SIGALRM, _alarm)
    RANG[0] = False
    signal.alarm(solver.TIME_LIMIT)
    t = time.time()
    try:
        r = solver.handle(p["req"])
        why = "refused:too_slow" if RANG[0] else grade.grade(p, r)
    except Slow:
        r, why = {"ok": False, "refused": "too_slow"}, "refused:too_slow"
    finally:
        signal.alarm(0)
    return i, why, time.time() - t, (r.get("answer") or [])[:2]


def main():
    seed, n = int(sys.argv[1]), int(sys.argv[2])
    hard = float(sys.argv[3]) if len(sys.argv) > 3 else 0.3
    workers = int(sys.argv[4]) if len(sys.argv) > 4 else 4
    PROBS[:] = list(gen.problems(seed, n, hard))
    probs = PROBS
    lvl, kind, fails, ex, secs = defaultdict(lambda: [0, 0]), defaultdict(lambda: [0, 0]), Counter(), {}, []
    import multiprocessing as mp
    with mp.get_context("fork").Pool(workers) as pool:
        for i, why, s, ans in pool.imap_unordered(work, range(n), chunksize=8):
            p = probs[i]
            secs.append(s)
            for d, k in ((lvl, p["level"]), (kind, p["kind"])):
                d[k][1] += 1
                d[k][0] += why is None
            if why:
                key = (p["kind"], why)
                fails[key] += 1
                ex.setdefault(key, {"req": p["req"], "got": ans, "text": p["text"]})
    ok = sum(v[0] for v in lvl.values())
    print(f"seed {seed}, {n} problems, hard {hard:.0%}: {ok}/{n} right ({ok / n:.2%}); median {sorted(secs)[len(secs) // 2]:.2f} s")
    for k in sorted(lvl):
        print(f"  level {k}: {lvl[k][0]}/{lvl[k][1]} ({lvl[k][0] / lvl[k][1]:.1%})")
    print("  per kind:")
    for k in sorted(kind, key=lambda k: kind[k][0] / kind[k][1]):
        print(f"    {k:18s} {kind[k][0]}/{kind[k][1]} ({kind[k][0] / kind[k][1]:.1%})")
    print("  failures:")
    for (k, why), c in fails.most_common():
        print(f"    {c:5d}  {k} · {why} · e.g. {json.dumps(ex[(k, why)], ensure_ascii=False)[:300]}")


if __name__ == "__main__":
    main()
