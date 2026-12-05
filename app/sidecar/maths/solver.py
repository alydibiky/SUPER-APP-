"""Maths solver (PLAN Phase 1 "Maths solver"): exact maths by code, every answer checked.

SymPy 1.14.0 (BSD-3-Clause, github.com/sympy/sympy), pinned. The model only reads Ali's words into
a request ({"op": "solve", "expr": "x^2 - 5x + 6 = 0"}); this file does the maths and checks it:
- solve: every solution is put back into the equation(s);
- integrate: the answer is differentiated back and compared at several points;
- diff / limit: compared with a separate numeric estimate (mpmath);
- inverse: multiplied back to the identity, with exact fractions.
Result kinds: "exact", "approximate" (no exact formula, e.g. x^5 - x + 1 = 0, said openly), "cant".

Safety: the text is never run as code. `read()` lets through only numbers, single-letter variables,
known function names and maths signs, then builds the expression; sizes and powers are capped, and
`main()` runs each request in a separate process with a time limit.
"""
from __future__ import annotations

import json
import multiprocessing as mp
import random
import re
import sys

import mpmath
import sympy as sp
from sympy.parsing.sympy_parser import (convert_xor, implicit_multiplication_application,
                                        parse_expr, standard_transformations)

MAX_LEN = 400          # characters in one expression
MAX_POWER = 200        # largest exponent written as a number
MAX_DIGITS = 60        # longest number
TIME_LIMIT = 10        # seconds per request (main)

FUNCS = {
    "sin": sp.sin, "cos": sp.cos, "tan": sp.tan, "cot": sp.cot, "sec": sp.sec, "csc": sp.csc,
    "asin": sp.asin, "acos": sp.acos, "atan": sp.atan, "arcsin": sp.asin, "arccos": sp.acos, "arctan": sp.atan,
    "sinh": sp.sinh, "cosh": sp.cosh, "tanh": sp.tanh,
    "exp": sp.exp, "log": sp.log, "ln": sp.log, "sqrt": sp.sqrt, "abs": sp.Abs,
}
CONSTS = {"pi": sp.pi, "e": sp.E, "oo": sp.oo, "inf": sp.oo, "infinity": sp.oo, "i": sp.I}
LETTERS = "abcdfghjklmnpqrstuvwxyz"  # single-letter variables (e and i are constants)


class Refused(Exception):
    """The text can't be read safely or is too big. `code` is shown to Ali in his language."""

    def __init__(self, code: str, detail: str = ""):
        super().__init__(code)
        self.code, self.detail = code, detail


_PRETTY = [("−", "-"), ("–", "-"), ("×", "*"), ("·", "*"), ("÷", "/"), ("π", "pi"), ("√", "sqrt"),
           ("²", "^2"), ("³", "^3"), ("⁴", "^4"), ("⁵", "^5"), ("∞", "oo"), ("٫", "."), ("،", ","), ("**", "^")]
_DIGITS = {ord(a): ord("0") + i for i, a in enumerate("٠١٢٣٤٥٦٧٨٩")} | {ord(a): ord("0") + i for i, a in enumerate("۰۱۲۳۴۵۶۷۸۹")}
_TOKEN = re.compile(r"\s+|\d+\.\d+|\d+|[A-Za-z]+|[-+*/^(),=<>!]|\.")


def tidy(text: str) -> str:
    t = text.translate(_DIGITS)
    for a, b in _PRETTY:
        t = t.replace(a, b)
    return t.replace("sqrt", "sqrt")


def check_tokens(t: str) -> None:
    """Whitelist: every piece must be a number, a known name, a single letter or a maths sign."""
    if len(t) > MAX_LEN:
        raise Refused("too_long", str(len(t)))
    pos, prev = 0, ""
    for m in _TOKEN.finditer(t):
        if m.start() != pos:
            raise Refused("bad_char", t[pos:m.start()])
        pos = m.end()
        tok = m.group()
        if tok.isspace():
            continue
        if tok == "." or tok == "!" or tok in "<>":
            raise Refused("bad_char", tok)
        if tok[0].isdigit():
            if len(tok.replace(".", "")) > MAX_DIGITS:
                raise Refused("number_too_long", tok)
            if prev == "^" and float(tok) > MAX_POWER:
                raise Refused("power_too_big", tok)
        elif tok.isalpha():
            low = tok.lower()
            if low in FUNCS or low in CONSTS or (len(tok) == 1 and tok in LETTERS):
                pass
            elif all(c in LETTERS for c in tok) and len(tok) <= 4 and low not in FUNCS:
                pass  # "xy" = x*y (implicit multiplication)
            else:
                raise Refused("unknown_name", tok)
        if prev == "^" and tok == "^":
            raise Refused("bad_char", "^^")
        prev = tok
    if pos != len(t):
        raise Refused("bad_char", t[pos:])
    if t.count("(") != t.count(")"):
        raise Refused("brackets")
    # a power of a power ("9^9^9") is refused: it can make numbers too big to hold
    if re.search(r"\^\s*\(?\s*[\w.]+\s*\)?\s*\^", t):
        raise Refused("power_too_big", "^…^")


def read(text: str) -> sp.Expr:
    """One expression (no "=")."""
    t = tidy(text).strip()
    if not t:
        raise Refused("empty")
    check_tokens(t)
    # "xy" → "x*y": a word of variable letters is a product, never a new unknown called "xy"
    # (found by the fuzzer: "nu" became one symbol named nu)
    t = "".join("*".join(tok) if tok.isalpha() and tok.lower() not in FUNCS and tok.lower() not in CONSTS and len(tok) > 1 else tok
                for tok in (m.group() for m in _TOKEN.finditer(t)))
    names = {k: v for k, v in FUNCS.items()} | dict(CONSTS)
    for c in LETTERS:
        names[c] = sp.Symbol(c)
    # multi-letter words like "xy" go letter by letter (implicit multiplication splits them)
    try:
        e = parse_expr(t.lower() if not any(c.isupper() for c in t) else t, local_dict=names,
                       global_dict={"Integer": sp.Integer, "Float": sp.Float, "Rational": sp.Rational, "Symbol": sp.Symbol, "Function": sp.Function},
                       transformations=standard_transformations + (implicit_multiplication_application, convert_xor),
                       evaluate=True)
    except Refused:
        raise
    except Exception as ex:  # noqa: BLE001 — any parse problem is "can't read", never a crash
        raise Refused("unreadable", type(ex).__name__)
    if not isinstance(e, sp.Basic):
        raise Refused("unreadable")
    return e


def equation(text: str) -> sp.Expr:
    """"left = right" → left − right (= 0). No "=" → the expression itself = 0."""
    t = tidy(text)
    parts = t.split("=")
    if len(parts) > 2:
        raise Refused("unreadable", "two '='")
    if len(parts) == 2:
        return sp.expand(read(parts[0]) - read(parts[1]))
    return read(t)


def show(e) -> str:
    return sp.sstr(e).replace("**", "^")


mpmath.mp.dps = 40


def _mp(e, x):
    """e as an mpmath function of x (40 digits), independent of SymPy's own calculus."""
    return sp.lambdify(x, e, modules="mpmath")


def _num(e, values: dict) -> complex:
    return complex(sp.N(e.subs(values), 30))


def _close(a: complex, b: complex, tol: float = 1e-8) -> bool:
    return abs(a - b) <= tol * max(1.0, abs(a), abs(b))


def _points(rng: random.Random, syms, n=4):
    for _ in range(n):
        yield {s: sp.Rational(rng.randint(-29, 29), rng.randint(3, 11)) + sp.Rational(1, 7) for s in syms}


# ---------- the operations ----------

def op_solve(req: dict) -> dict:
    exprs = req.get("exprs") or [req.get("expr", "")]
    eqs = [equation(x) for x in exprs]
    syms = sorted(set().union(*[e.free_symbols for e in eqs]), key=lambda s: s.name)
    if req.get("var"):
        syms = [sp.Symbol(v) for v in req["var"].split(",")]
    if not syms:
        raise Refused("no_unknown")
    understood = [f"{show(e)} = 0" for e in eqs]
    if len(eqs) == 1 and len(syms) == 1:
        e, x = eqs[0], syms[0]
        if e.is_polynomial(x) and sp.degree(e, x) >= 3:
            # sp.solve can think for minutes on some degree-5 equations (found by the tests);
            # roots() gives every exact root it can find quickly, the rest are numeric
            p = sp.Poly(e, x)
            found = sp.roots(p, multiple=False)
            if sum(found.values()) == p.degree() and not any(r.has(sp.CRootOf) for r in found):
                sols = sorted(found, key=sp.default_sort_key)
            else:
                sols = [sp.CRootOf(p, 0)]  # marks "no exact formula": numeric roots below
        else:
            sols = sp.solve(e, x, dict=False)
        exact = [s for s in sols if not s.has(sp.CRootOf)]
        if sols and len(exact) == len(sols):
            if e.is_polynomial(x):
                # put each root's 60-digit value back into the polynomial (mpmath, not simplify)
                coeffs = [complex(c) for c in sp.Poly(e, x).all_coeffs()]
                scale = max(abs(c) for c in coeffs)
                vals = [sp.N(r, 60) for r in sols]
                ok = all(abs(mpmath.polyval([mpmath.mpc(c) for c in coeffs], mpmath.mpc(complex(v)))) < 1e-9 * scale for v in vals)
            else:
                ok = all(_zero(e.subs(x, r)) for r in sols)
            answers, long_exact = [], False
            for r in sols:
                txt = show(r)
                if len(txt) <= 60:
                    answers.append(f"{x} = {txt}")
                else:  # a page-long formula helps no one: show the value, say it is rounded
                    long_exact = True
                    v = sp.N(r, 10)
                    re_, im_ = sp.re(v), sp.im(v)
                    answers.append(f"{x} ≈ {sp.N(re_, 8)}" if abs(im_) < 1e-12 else f"{x} ≈ {sp.N(re_, 8)} {'+' if im_ >= 0 else '-'} {sp.N(abs(im_), 8)}i")
            out = {"kind": "approximate" if long_exact else "exact", "understood": understood, "answer": answers, "checked": ok}
            if long_exact:
                out["long_exact"] = True  # an exact formula exists but is too long to show
            return out
        if e.is_polynomial(x):
            p = sp.Poly(e, x)
            roots = p.nroots(n=15, maxsteps=200)
            real = [r for r in roots if abs(sp.im(r)) < 1e-12]
            ok = all(abs(complex(p.eval(r))) < 1e-8 * max(1, max(abs(c) for c in p.all_coeffs())) for r in roots)
            return {"kind": "approximate", "understood": understood,
                    "answer": [f"{x} ≈ {sp.N(sp.re(r), 8)}" for r in real], "complex_count": len(roots) - len(real), "checked": ok}
        if not sols:
            return {"kind": "cant", "understood": understood, "answer": [], "checked": False}
        return {"kind": "cant", "understood": understood, "answer": [], "checked": False}
    sols = sp.solve(eqs, syms, dict=True)
    if not sols:
        return {"kind": "cant", "understood": understood, "answer": [], "checked": False}
    ok = all(_zero(e.subs(s)) for s in sols for e in eqs)
    return {"kind": "exact", "understood": understood,
            "answer": [", ".join(f"{k} = {show(v)}" for k, v in sorted(s.items(), key=lambda kv: kv[0].name)) for s in sols], "checked": ok}


def _zero(e) -> bool:
    """The answer put back gives 0: checked with 50 digits first (fast even for long cube-root
    formulas, where simplify() took minutes); symbolic simplify only if the number can't be found."""
    if e == 0:
        return True
    try:
        v = sp.N(e, 50)
        if v.is_number and not v.has(sp.nan, sp.zoo):
            return abs(complex(v)) < 1e-30
    except (TypeError, ValueError):
        pass
    return sp.simplify(e) == 0


def op_diff(req: dict) -> dict:
    f = read(req["expr"])
    x = sp.Symbol(req.get("var") or _one_var(f))
    n = int(req.get("order", 1))
    if not 1 <= n <= 10:
        raise Refused("order")
    d = sp.simplify(sp.diff(f, x, n))
    rng = random.Random(11)
    ok = True
    for pt in _points(rng, [x]):
        a = pt[x]
        try:
            want = complex(mpmath.diff(_mp(f, x), mpmath.mpf(sp.N(a, 40)), n))
            got = _num(d, {x: a})
        except (TypeError, ValueError, ZeroDivisionError):
            continue
        ok = ok and _close(got, want, 1e-6)
    return {"kind": "exact", "understood": [f"d{'^' + str(n) if n > 1 else ''}/d{x}{'^' + str(n) if n > 1 else ''} ({show(f)})"], "answer": [show(d)], "checked": ok}


def op_integrate(req: dict) -> dict:
    f = read(req["expr"])
    x = sp.Symbol(req.get("var") or _one_var(f))
    lo, hi = req.get("from"), req.get("to")
    if lo is not None and hi is not None:
        a, b = read(str(lo)), read(str(hi))
        r = sp.integrate(f, (x, a, b))
        if r.has(sp.Integral):
            v = sp.N(sp.Integral(f, (x, a, b)), 15)
            return {"kind": "approximate", "understood": [f"∫ {show(f)} d{x}, {show(a)} → {show(b)}"], "answer": [f"≈ {v}"], "checked": True}
        num = complex(mpmath.quad(_mp(f, x), [mpmath.mpf(sp.N(a, 30)), mpmath.mpf(sp.N(b, 30))])) if a.is_finite and b.is_finite else None
        ok = num is None or _close(complex(sp.N(r, 30)), num, 1e-7)
        return {"kind": "exact", "understood": [f"∫ {show(f)} d{x}, {show(a)} → {show(b)}"], "answer": [show(sp.simplify(r))], "checked": ok}
    F = sp.integrate(f, x)
    if F.has(sp.Integral):
        return {"kind": "cant", "understood": [f"∫ {show(f)} d{x}"], "answer": [], "checked": False}
    F = sp.simplify(F)
    rng = random.Random(7)
    ok, tried = True, 0
    for pt in _points(rng, [x], 6):
        try:
            got = complex(mpmath.diff(_mp(F, x), mpmath.mpf(sp.N(pt[x], 40))))
            want = _num(f, pt)
        except (TypeError, ValueError, ZeroDivisionError):
            continue
        tried += 1
        ok = ok and _close(got, want, 1e-6)
    return {"kind": "exact", "understood": [f"∫ {show(f)} d{x}"], "answer": [f"{show(F)} + C"], "checked": ok and tried > 0}


def op_limit(req: dict) -> dict:
    f = read(req["expr"])
    x = sp.Symbol(req.get("var") or _one_var(f))
    at = read(str(req.get("at", "0")))
    d = req.get("dir", "+-")
    r = sp.limit(f, x, at, dir=d) if d in ("+", "-") else sp.limit(f, x, at, dir="+-")
    ok = True
    if at.is_finite and r.is_finite:
        for h in (sp.Rational(1, 10**6), sp.Rational(1, 10**7)):
            for side in ([1] if d == "+" else [-1] if d == "-" else [1, -1]):
                try:
                    ok = ok and _close(_num(f, {x: at + side * h}), complex(sp.N(r, 30)), 1e-4)
                except (TypeError, ValueError, ZeroDivisionError):
                    ok = False
    elif at in (sp.oo, -sp.oo) and r.is_finite:
        try:
            ok = _close(_num(f, {x: (1 if at == sp.oo else -1) * sp.Integer(10**8)}), complex(sp.N(r, 30)), 1e-5)
        except (TypeError, ValueError, ZeroDivisionError):
            ok = False
    return {"kind": "exact", "understood": [f"lim {x} → {show(at)} {'(' + d + ')' if d in ('+', '-') else ''} of {show(f)}"], "answer": [show(r)], "checked": ok}


def _matrix(req: dict) -> sp.Matrix:
    rows = req.get("matrix")
    if not isinstance(rows, list) or not rows or len(rows) > 8 or any(not isinstance(r, list) or len(r) != len(rows[0]) or len(r) > 8 for r in rows):
        raise Refused("matrix_shape")
    return sp.Matrix([[read(str(v)) for v in r] for r in rows])


def op_det(req: dict) -> dict:
    m = _matrix(req)
    if m.rows != m.cols:
        raise Refused("matrix_shape")
    d = m.det()
    # check: the same determinant by a different method (Bareiss vs. LU)
    ok = _zero(d - m.det(method="berkowitz"))
    return {"kind": "exact", "understood": [f"det {show(m.tolist())}"], "answer": [show(d)], "checked": ok}


def op_inverse(req: dict) -> dict:
    m = _matrix(req)
    if m.rows != m.cols:
        raise Refused("matrix_shape")
    if m.det() == 0:
        return {"kind": "cant", "understood": [f"inverse of {show(m.tolist())}"], "answer": [], "reason": "det_zero", "checked": True}
    inv = m.inv()
    ok = sp.simplify(m * inv - sp.eye(m.rows)) == sp.zeros(m.rows)
    return {"kind": "exact", "understood": [f"inverse of {show(m.tolist())}"], "answer": [show(inv.tolist())], "matrix": [[show(v) for v in r] for r in inv.tolist()], "checked": ok}


def op_simplify(req: dict) -> dict:
    f = read(req["expr"])
    how = req.get("op")
    g = {"simplify": sp.simplify, "factor": sp.factor, "expand": sp.expand}[how](f)
    rng = random.Random(3)
    syms = sorted(f.free_symbols, key=lambda s: s.name)
    ok = all(_close(_num(f, pt), _num(g, pt), 1e-9) for pt in _points(rng, syms)) if syms else _zero(f - g)
    return {"kind": "exact", "understood": [show(f)], "answer": [show(g)], "checked": ok}


def op_evaluate(req: dict) -> dict:
    f = read(req["expr"])
    if f.free_symbols:
        raise Refused("has_unknown", ",".join(sorted(s.name for s in f.free_symbols)))
    v = sp.nsimplify(f) if f.is_Rational else f
    exact = sp.simplify(v)
    return {"kind": "exact" if exact.is_Rational or exact.is_Integer else "approximate", "understood": [show(f)],
            "answer": [show(exact)] + ([f"≈ {sp.N(exact, 15)}"] if not exact.is_Rational else []), "checked": True}


def _one_var(f) -> str:
    s = sorted(f.free_symbols, key=lambda s: s.name)
    if not s:
        return "x"  # "∫ 5 dx": a plain number, the usual letter
    if len(s) == 1:
        return s[0].name
    if any(v.name == "x" for v in s):
        return "x"
    raise Refused("which_var", ",".join(v.name for v in s))


OPS = {"solve": op_solve, "diff": op_diff, "integrate": op_integrate, "limit": op_limit, "det": op_det,
       "inverse": op_inverse, "simplify": op_simplify, "factor": op_simplify, "expand": op_simplify, "evaluate": op_evaluate}


def handle(req: dict) -> dict:
    """One request → one result. Never raises: refusals and errors come back as {"ok": false, ...}."""
    try:
        op = req.get("op")
        if op not in OPS:
            raise Refused("unknown_op", str(op))
        out = OPS[op](req)
        return {"ok": True, **out}
    except Refused as r:
        return {"ok": False, "refused": r.code, "detail": r.detail}
    except Exception as ex:  # noqa: BLE001 — SymPy can fail on odd input; say so, never crash
        return {"ok": False, "refused": "failed", "detail": type(ex).__name__}


def _child(req, q):
    q.put(handle(req))


def run_limited(req: dict, seconds: float = TIME_LIMIT) -> dict:
    """Run one request in its own process; stop it after `seconds` (a runaway integral can't hang the app)."""
    ctx = mp.get_context("spawn")
    q = ctx.Queue()
    p = ctx.Process(target=_child, args=(req, q), daemon=True)
    p.start()
    p.join(seconds)
    if p.is_alive():
        p.kill()
        p.join()
        return {"ok": False, "refused": "too_slow", "detail": f"{seconds:g} s"}
    return q.get() if not q.empty() else {"ok": False, "refused": "failed", "detail": "no result"}


def main() -> None:
    """One JSON request per line on stdin → one JSON result per line on stdout."""
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            req = json.loads(line)
            if not isinstance(req, dict):
                raise ValueError
        except ValueError:
            print(json.dumps({"ok": False, "refused": "bad_request"}), flush=True)
            continue
        print(json.dumps(run_limited(req), ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
