"""DS-M (Ali's OK 2026-12-06): "better than Claude" is measured, not claimed. 200 decks from Ali's kind of work
(crane fleet, quotes, safety, steps; English, Arabic, mixed; test_design.gen_spec, normal mode, fixed seeds),
each made twice with THE SAME CONTENT and scored by the same design check on the saved file:
  before — the plain maker the app used before DS1 (python-pptx's blank title + bullets layout, still the
           path used with a company template). It has no chart, number or step layouts, so that content is
           written as bullets, the way the AI had to write it then;
  after  — the designed deck (design.py), in the brief's own look.
Report: average score before → after, lowest, how many pass (85), and how many decks have text cut off,
overlapping, too close to the edge or missing (target: average 85 or more and 0 cut).

  python3 -I measure_ds.py [n=200] [from_seed=5000001]
"""
from __future__ import annotations

import json
import os
import shutil
import sys
import tempfile
from multiprocessing import Pool

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import design_check  # noqa: E402
import maker  # noqa: E402
from test_design import gen_spec  # noqa: E402

CUT = {"too_much_text", "overlap", "margin", "missing"}


def as_plain(spec: dict) -> dict:
    """The same content for the old maker: every layout written as title + bullets (or its table)."""
    slides = []
    for sl in spec["slides"]:
        b: list = list(sl.get("bullets") or [])
        if sl.get("big"):
            b = [str(sl["big"])] + [str(p) for p in sl.get("parts") or []]
        if sl.get("chart"):
            b = [f"{lab}: {val}" for lab, val in (sl["chart"].get("rows") or [])]
        if sl.get("items"):
            b = [f"{it.get('value', '')} {it.get('label', '')}".strip() for it in sl["items"]]
        if sl.get("steps"):
            b = [str(x) for x in sl["steps"]]
        for side in ("left", "right"):
            if isinstance(sl.get(side), dict):
                b += [str(sl[side].get("title") or "")] + [str(x) for x in sl[side].get("bullets") or []]
        title = sl.get("title") or sl.get("kicker") or ""
        if sl.get("sub"):
            b = [str(sl["sub"])] + b
        one = {"title": title, "bullets": [x for x in b if str(x).strip()]}
        if sl.get("table"):
            one = {"title": title, "table": sl["table"]}
        slides.append(one)
    return {"type": "pptx", "name": "plain", "rtl": spec.get("rtl"), "slides": slides}


def score(path: str, spec: dict, charts: list) -> dict:
    expect = [t for t in maker.all_texts(spec) if not maker.is_formula(t)] + [str(x) for x in spec.get("_cells") or []]
    r = design_check.check_deck(path, expect, charts)
    whats = {p["what"] for p in r["problems"]}
    return {"score": r["score"], "pass": bool(r["pass"]), "cut": bool(whats & CUT), "whats": sorted(whats)}


def one(seed: int) -> dict:
    spec, shape = gen_spec(seed, False)
    d = tempfile.mkdtemp()
    try:
        after_spec = json.loads(json.dumps(spec))
        made = maker.build(after_spec, d)
        if not made.get("ok"):
            return {"seed": seed, "error": str(made)[:200]}
        after = score(made["path"], after_spec, after_spec["_design"]["charts"])
        plain = as_plain(spec)
        p = os.path.join(d, "plain.pptx")
        maker.make_template_pptx(plain, p, None)
        before = score(p, plain, [])
        return {"seed": seed, "shape": shape, "before": before, "after": after}
    finally:
        shutil.rmtree(d, ignore_errors=True)


def run(n: int, start: int) -> dict:
    with Pool(os.cpu_count() or 4) as pool:
        rows = pool.map(one, range(start, start + n), chunksize=5)
    ok = [x for x in rows if "error" not in x]
    rep = {"decks": n, "errors": [x for x in rows if "error" in x][:5]}
    for k in ("before", "after"):
        s = [x[k]["score"] for x in ok]
        rep[k] = {"average": round(sum(s) / max(len(s), 1), 1), "lowest": min(s) if s else None,
                  "pass_85": sum(x[k]["pass"] for x in ok), "cut_or_overlap": sum(x[k]["cut"] for x in ok)}
    from collections import Counter
    rep["before_problems"] = Counter(w for x in ok for w in x["before"]["whats"]).most_common(6)
    rep["after_problems"] = Counter(w for x in ok for w in x["after"]["whats"]).most_common(6)
    rep["after_cut_examples"] = [(x["seed"], x["after"]["whats"]) for x in ok if x["after"]["cut"]][:5]
    return rep


if __name__ == "__main__":
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 200
    start = int(sys.argv[2]) if len(sys.argv) > 2 else 5_000_001
    print(json.dumps(run(n, start), ensure_ascii=False, indent=1))
