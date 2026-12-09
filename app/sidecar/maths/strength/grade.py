"""Grade one solver result against the key from gen.py (numbers compared with mpmath; SymPy only READS the text)."""
from __future__ import annotations

import re
from fractions import Fraction as Fr

import mpmath
import sympy as sp

TOL = 1e-7


def num(text: str) -> complex:
    t = text.replace("^", "**").replace("≈", "").strip()
    v = sp.sympify(t, locals={"I": sp.I, "E": sp.E, "pi": sp.pi, "oo": sp.oo})
    if v in (sp.oo, -sp.oo, sp.zoo):
        return complex(float(v) if v != sp.zoo else float("nan"))
    return complex(sp.N(v, 30))


def close(a: complex, b: complex, tol=TOL) -> bool:
    return abs(a - b) <= tol * max(1.0, abs(b))


def to_c(v) -> complex:
    if isinstance(v, Fr):
        return complex(v.numerator / v.denominator) if abs(v.numerator) < 10**15 else complex(mpmath.mpf(v.numerator) / v.denominator)
    return complex(v)


def same_sets(got: list[complex], want: list[complex], tol=TOL) -> bool:
    uw = []
    for w in want:
        if not any(close(w, u, tol) for u in uw):
            uw.append(w)
    return len(got) == len(uw) and all(any(close(g, w, tol) for w in uw) for g in got) and all(any(close(g, w, tol) for g in got) for w in uw)


def grade(p: dict, r: dict) -> str | None:
    """None = right; otherwise a short reason (the failure's class)."""
    if not r.get("ok"):
        return f"refused:{r.get('refused')}"
    w = p["want"]
    ans = r.get("answer") or []
    try:
        if "roots" in w:
            (x, want), = w["roots"].items()
            got = []
            for a in ans:
                m = re.match(rf"\s*{x}\s*[=≈]\s*(.+)$", a)
                if not m:
                    return "bad_format"
                got.append(num(m.group(1)))
            if r.get("kind") == "approximate" and not r.get("long_exact"):
                # numeric roots: the solver lists REAL roots only
                want = [v for v in map(to_c, want) if abs(v.imag) < 1e-12]
                return None if same_sets(got, want) else "wrong_roots"
            return None if same_sets(got, [to_c(v) for v in want]) else ("wrong_roots" if ans else "no_answer")
        if "approx_all" in w:
            # no exact formula expected: "approximate"; numeric answers list the REAL roots, a long exact formula
            # (e.g. one easy root + a quartic) lists every root
            (x, want), = w["approx_all"].items()
            if r.get("kind") != "approximate":
                return f"kind:{r.get('kind')}"
            got = [num(re.split("[=≈]", a, maxsplit=1)[1].replace("i", "*I") if "≈" in a else re.split("=", a, maxsplit=1)[1]) for a in ans]
            want = [complex(v) for v in want] if r.get("long_exact") else [complex(v) for v in want if abs(complex(v).imag) < 1e-12]
            return None if same_sets(got, want, 1e-6) else "wrong_roots"
        if "system" in w:
            if len(ans) != 1:
                return f"solutions:{len(ans)}"
            vals = dict(part.split(" = ") for part in ans[0].split(", "))
            return None if all(close(num(vals[k]), to_c(v)) for k, v in w["system"].items()) else "wrong_values"
        if "fn" in w:  # derivative: compare at 5 points
            if r.get("kind") != "exact":
                return f"kind:{r.get('kind')}"
            d = sp.sympify(ans[0].replace("^", "**"))
            x = sp.Symbol("x")
            f = sp.lambdify(x, d, "mpmath")
            lo, hi = w["domain"]
            return None if all(close(complex(f(mpmath.mpf(t))), complex(w["fn"](mpmath.mpf(t))), 1e-6)
                               for t in (lo, (lo + hi) / 2, hi, lo + (hi - lo) / 3, hi - (hi - lo) / 7)) else "wrong_derivative"
        if "anti" in w:  # antiderivative: F − F_key must be constant
            if r.get("kind") != "exact":
                return f"kind:{r.get('kind')}"
            F = sp.sympify(ans[0].replace("^", "**").removesuffix(" + C"))
            x = sp.Symbol("x")
            f = sp.lambdify(x, F, "mpmath")
            lo, hi = w["domain"]
            pts = [lo + (hi - lo) * k / 4 for k in range(5)]
            diffs = [complex(f(mpmath.mpf(t))) - complex(w["anti"](mpmath.mpf(t))) for t in pts]
            return None if all(close(d, diffs[0], 1e-6) for d in diffs) else "wrong_integral"
        if "value" in w:
            got = num(ans[0]) if r.get("kind") == "exact" or not ans[0].startswith("≈") else num(ans[0])
            return None if close(got, to_c(w["value"]) if isinstance(w["value"], (Fr, int)) else complex(w["value"])) else "wrong_value"
        if "matrix" in w:
            m = r.get("matrix")
            ok = m and all(close(num(g), to_c(v)) for gr, wr in zip(m, w["matrix"]) for g, v in zip(gr, wr))
            return None if ok else "wrong_matrix"
    except Exception as e:  # noqa: BLE001 — an answer we can't read is a failure, not a crash
        return f"unreadable:{type(e).__name__}"
    return "no_key"
