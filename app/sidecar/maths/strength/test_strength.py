"""The strength test's own key is right (helper Task 27): 2,500 generated problems, every answer re-checked by a
separate numeric method — roots and systems put back into the equations (mpmath, 50 digits), derivatives against
mpmath's numeric derivative, antiderivatives differentiated numerically, limits approached numerically, matrices
multiplied back with exact fractions. Also: every level and kind appears, and the HARD dressing never changes the
maths (the dressed request reads to the same expression).
  python3 -I -m unittest discover -s maths/strength -p "test_*.py"      (from app/sidecar)"""
from __future__ import annotations

import os
import random
import sys
import unittest
from fractions import Fraction as Fr

import mpmath
import sympy as sp

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.dirname(HERE)]
import gen  # noqa: E402
import grade  # noqa: E402
import solver  # noqa: E402

X = sp.Symbol("x")


def fn(text):
    """A function of x from the problem's text, read by the solver's own safe reader (reading only)."""
    return sp.lambdify(X, solver.read(text), "mpmath")


def key_ok(p) -> str | None:
    w, q = p["want"], p["req"]
    if "roots" in w or "approx_all" in w:
        (v, roots), = (w.get("roots") or w["approx_all"]).items()
        e = solver.equation(q["expr"])
        f = sp.lambdify(sp.Symbol(v), e, "mpmath")
        for r in roots:
            val = f(mpmath.mpc(grade.to_c(r)) if not isinstance(r, complex) else mpmath.mpc(r))
            if abs(val) > 1e-6 * max(1, abs(complex(r)) ** 5):
                return f"root {r} gives {val}"
        if "approx_all" in w and len(roots) != 5:
            return "quintic needs 5 roots"
        return None
    if "system" in w:
        for e in q["exprs"]:
            z = solver.equation(e).subs({sp.Symbol(k): sp.Rational(v.numerator, v.denominator) for k, v in w["system"].items()})
            if z != 0:
                return f"system {e} gives {z}"
        return None
    if "fn" in w:
        f = fn(q["expr"])
        k = int(q.get("order", 1))
        lo, hi = w["domain"]
        for t in (lo, (lo + hi) / 2, hi):
            a, b = complex(mpmath.diff(f, mpmath.mpf(t), k)), complex(w["fn"](mpmath.mpf(t)))
            if not grade.close(a, b, 1e-8):
                return f"derivative at {t}: {a} vs key {b}"
        return None
    if "anti" in w:
        f = fn(q["expr"])
        lo, hi = w["domain"]
        for t in (lo, (lo + hi) / 2, hi):
            a, b = complex(mpmath.diff(w["anti"], mpmath.mpf(t))), complex(f(mpmath.mpf(t)))
            if not grade.close(a, b, 1e-8):
                return f"antiderivative at {t}: {a} vs {b}"
        return None
    if "value" in w and q["op"] == "integrate":
        f = fn(q["expr"])
        hi = mpmath.pi if q["to"] == "pi" else mpmath.mpf(q["to"])
        v = complex(mpmath.quad(f, [mpmath.mpf(q["from"]), hi]))
        return None if grade.close(v, grade.to_c(w["value"]) if isinstance(w["value"], Fr) else complex(w["value"]), 1e-10) else f"integral {v}"
    if "value" in w and q["op"] == "limit":
        f = fn(q["expr"])
        want = grade.to_c(w["value"]) if isinstance(w["value"], Fr) else complex(w["value"])
        if q["at"] == "oo":
            v = complex(f(mpmath.mpf(10) ** 30))
            return None if grade.close(v, want, 1e-6) else f"limit {v}"
        a = mpmath.mpf(q["at"])
        sides = [1] if q.get("dir") == "+" else [1, -1]
        for s in sides:
            v = complex(f(a + s * mpmath.mpf(10) ** -12))
            if abs(v - want) > 1e-5 * max(1, abs(want)):
                return f"limit {v} vs {want}"
        return None
    if "value" in w and q["op"] == "det":
        v = mpmath.det(mpmath.matrix(q["matrix"]))
        return None if abs(v - w["value"]) < 1e-20 * max(1, abs(v)) + 1e-30 else f"det {v}"
    if "value" in w and q["op"] == "evaluate":
        v = solver.read(q["expr"])
        return None if v == sp.Rational(w["value"].numerator, w["value"].denominator) else f"evaluate {v}"
    if "matrix" in w:
        M, inv = q["matrix"], w["matrix"]
        n = len(M)
        for i in range(n):
            for j in range(n):
                if sum(Fr(M[i][k]) * inv[k][j] for k in range(n)) != (1 if i == j else 0):
                    return "inverse does not give I"
        return None
    return "no check"


class KeyTest(unittest.TestCase):
    def test_key_2500(self):
        bad, kinds, levels = [], set(), set()
        for i, p in enumerate(gen.problems(20261209, 2500, 0.3)):
            kinds.add(p["kind"])
            levels.add(p["level"])
            why = key_ok(p)
            if why:
                bad.append(f"#{i} {p['kind']} {p['req']}: {why}")
        self.assertEqual(bad[:5], [])
        self.assertEqual(levels, {1, 2, 3, 4, 5})
        self.assertGreaterEqual(len(kinds), 50, sorted(kinds))

    def test_dressing_keeps_the_maths(self):
        rng = random.Random(4)
        for _ in range(500):
            p = gen.make(rng, rng.randint(1, 5), False)
            for e in ([p["req"]["expr"]] if "expr" in p["req"] and p["req"]["op"] == "solve" else p["req"].get("exprs", [])):
                d = gen.dress(random.Random(rng.random()), e, True)
                self.assertEqual(sp.simplify(solver.equation(e) - solver.equation(d)), 0, f"{e!r} vs {d!r}")

    def test_grader_catches_wrong_answers(self):
        p = gen.k_linear(random.Random(1), 1)
        (x, (r,)), = p["want"]["roots"].items()
        self.assertIsNone(grade.grade(p, {"ok": True, "kind": "exact", "answer": [f"{x} = {r}"]}))
        self.assertIsNotNone(grade.grade(p, {"ok": True, "kind": "exact", "answer": [f"{x} = {r + 1}"]}))
        self.assertIsNotNone(grade.grade(p, {"ok": True, "kind": "exact", "answer": []}))
        self.assertIsNotNone(grade.grade(p, {"ok": False, "refused": "failed"}))


if __name__ == "__main__":
    unittest.main()
