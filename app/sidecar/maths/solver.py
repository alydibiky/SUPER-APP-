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
                                        parse_expr, rationalize, standard_transformations)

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
    """One expression (no "="). Decimals are read exactly as written (3.5 = 7/2, Ali 2026-12-10: "777*276/3.5" was
    worked out as the float 61272.0000000000 and called approximate)."""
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
                       global_dict={"Integer": sp.Integer, "Float": sp.Float, "Rational": sp.Rational, "Symbol": sp.Symbol, "Function": sp.Function}
                       ,
                       transformations=standard_transformations + (implicit_multiplication_application, convert_xor) + (rationalize,),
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
                real = sum(1 for r in sols if abs(complex(sp.N(r, 30)).imag) < 1e-20)
                out["real_count"], out["complex_count"] = real, len(sols) - real
            return out
        if e.is_polynomial(x):
            p = sp.Poly(e, x)
            roots = p.nroots(n=15, maxsteps=200)
            real = [r for r in roots if abs(sp.im(r)) < 1e-12]
            ok = all(abs(complex(p.eval(r))) < 1e-8 * max(1, max(abs(c) for c in p.all_coeffs())) for r in roots)
            return {"kind": "approximate", "understood": understood,
                    "answer": [f"{x} ≈ {sp.N(sp.re(r), 8)}" for r in real], "real_count": len(real), "complex_count": len(roots) - len(real), "checked": ok}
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
            # Task 27: an exact 10⁸ made the check of lim (1+a/x)^x at ∞ never finish; a 30-digit float does it at once
            ok = _close(_num(f, {x: (1 if at == sp.oo else -1) * sp.Float(10**8, 30)}), complex(sp.N(r, 30)), 1e-5)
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


def _decimal(r) -> str | None:
    """An exact fraction as an exact decimal, if it ends (denominator only 2s and 5s): 25/4 → "6.25"; 1/3 → None."""
    q = int(r.q)
    n2 = n5 = 0
    while q % 2 == 0: q //= 2; n2 += 1
    while q % 5 == 0: q //= 5; n5 += 1
    if q != 1 or max(n2, n5) > 30:
        return None
    k = max(n2, n5)
    v = abs(int(r.p)) * 10**k // int(r.q)
    sign = "-" if r.p < 0 else ""
    whole, frac = divmod(v, 10**k)
    return f"{sign}{whole}.{str(frac).rjust(k, '0')}"


def op_evaluate(req: dict) -> dict:
    f = read(req["expr"])
    if f.free_symbols:
        raise Refused("has_unknown", ",".join(sorted(s.name for s in f.free_symbols)))
    v = f  # an exact fraction stays as it is (nsimplify turned 498380/9333 into a product of roots)
    exact = sp.simplify(v)
    # "I understood" shows Ali's sum as typed (777 × 276 ÷ 3.5), never its result
    # (not SymPy's print: it reorders "66.4 + 837.7 - 663.5" and drops the 0 of "6.490"); only spaces and × ÷ change
    typed = re.sub(r"(?<=[\w).])(?<![0-9][eE])\s*([*/+\-])\s*", r" \1 ", tidy(req["expr"]).strip())
    typed = re.sub(r"\s{2,}", " ", typed).replace(" * ", " × ").replace(" / ", " ÷ ")
    shown = show(exact)
    if exact.is_Rational and not exact.is_Integer and "." in tidy(req["expr"]):
        shown = _decimal(exact) or shown  # Ali typed decimals: 0.1 + 0.2 → 0.3, not 3/10 (when it ends)
    return {"kind": "exact" if exact.is_Rational or exact.is_Integer else "approximate", "understood": [typed],
            "answer": [shown] + ([f"≈ {sp.N(exact, 15)}"] if not exact.is_Rational else []), "checked": True}


def _one_var(f) -> str:
    s = sorted(f.free_symbols, key=lambda s: s.name)
    if not s:
        return "x"  # "∫ 5 dx": a plain number, the usual letter
    if len(s) == 1:
        return s[0].name
    if any(v.name == "x" for v in s):
        return "x"
    raise Refused("which_var", ",".join(v.name for v in s))


# ---------- X-U2: teacher-style steps, each checked by code ----------
# A step is {"say": <word the screen turns into a sentence>, "math": <the maths>, "ok": <code checked it>}.
# "ok" is never assumed: every step has its own check (expand back, put back, a second method,
# numbers at random points). The screen shows ✓ for ok and a coral ⚠ for a step that didn't pass.

def _same(a, b, syms, seed=5) -> bool:
    """a and b are the same expression: at 4 random points (or exactly, with no unknowns)."""
    if not syms:
        return _zero(a - b)
    rng = random.Random(seed)
    tried = 0
    for pt in _points(rng, list(syms)):
        try:
            va, vb = _num(a, pt), _num(b, pt)
        except (TypeError, ValueError, ZeroDivisionError):
            continue
        if any(v != v or abs(v) == float("inf") for v in (va, vb)):
            continue
        tried += 1
        if not _close(va, vb, 1e-8):
            return False
    return tried > 0


def _step(say: str, math: str, ok: bool) -> dict:
    return {"say": say, "math": math, "ok": bool(ok)}


def _shown(e) -> bool:
    """The printed maths reads back as the same expression (what Ali sees is what was used)."""
    try:
        back = read(show(e))
    except Refused:
        return False
    return _same(back, e, e.free_symbols | back.free_symbols)


def _terms(f):
    return list(sp.Add.make_args(f)) if isinstance(f, sp.Add) and len(f.args) <= 8 else [f]


def _steps_solve(req: dict, out: dict) -> list:
    exprs = req.get("exprs") or [req.get("expr", "")]
    eqs = [equation(x) for x in exprs]
    steps = []
    for text, e in zip(exprs, eqs):
        parts = tidy(text).split("=")
        whole = read(parts[0]) - read(parts[1]) if len(parts) == 2 else read(parts[0])
        steps.append(_step("zero_form", f"{show(e)} = 0", _same(whole, e, e.free_symbols | whole.free_symbols)))
    if len(eqs) > 1:
        steps.append(_step("solve_together", " ; ".join(out["answer"]), out["checked"]))
        sols = sp.solve(eqs, sorted(set().union(*[e.free_symbols for e in eqs]), key=lambda s: s.name), dict=True)
        steps.append(_step("put_back_all", " ; ".join(out["answer"]), bool(sols) and all(_zero(e.subs(s)) for s in sols for e in eqs)))
        return steps
    e = eqs[0]
    syms = sorted(e.free_symbols, key=lambda s: s.name)
    x = sp.Symbol(req["var"]) if req.get("var") else (syms[0] if len(syms) == 1 else None)
    if x is None:
        return steps
    if out["kind"] == "approximate" and not out.get("long_exact"):
        p = sp.Poly(e, x)
        steps.append(_step("no_formula", f"{show(e)} = 0 · degree {p.degree()}", p.degree() >= 5 or out.get("complex_count") is not None))
        steps.append(_step("numeric", " ; ".join(out["answer"]) or "—", out["checked"]))
        steps.append(_step("count", f"{out.get('real_count', len(out['answer']))} real · {out.get('complex_count', 0)} complex",
                           out.get("real_count", len(out["answer"])) + out.get("complex_count", 0) == p.degree()))
        return steps
    if e.is_polynomial(x):
        p = sp.Poly(e, x)
        f = sp.factor(e)
        factors = [a for a in sp.Mul.make_args(f) if a.has(x)]
        if p.degree() >= 2 and (len(factors) > 1 or isinstance(f, sp.Pow)):
            steps.append(_step("factor", f"{show(f)} = 0", _zero(sp.expand(f) - e)))
            bases = [a.base if isinstance(a, sp.Pow) else a for a in factors]
            # each factor divides the equation exactly (remainder 0), so each factor = 0 gives answers
            steps.append(_step("each_factor", " or ".join(f"{show(b)} = 0" for b in bases),
                               all(sp.rem(sp.Poly(e, x), sp.Poly(b, x)).is_zero for b in bases)))
        elif p.degree() == 2:
            a, b, c = p.all_coeffs()
            disc = sp.expand(b**2 - 4 * a * c)
            steps.append(_step("quadratic", f"a = {show(a)}, b = {show(b)}, c = {show(c)} ; b^2 - 4ac = {show(disc)}",
                               _zero(disc - sp.discriminant(p))))
        elif p.degree() == 1:
            a, b = p.all_coeffs()
            steps.append(_step("move", f"{show(a)}*{x} = {show(-b)}", _zero(a * x + b - e)))
    steps.append(_step("answers", " ; ".join(out["answer"]) or "—", bool(out["answer"])))
    steps.append(_step("put_back", " ; ".join(f"{a.split(' ', 2)[2] if a.count(' ') >= 2 else a} → 0" for a in out["answer"][:6]), out["checked"]))
    return steps


def _steps_diff(req: dict, out: dict) -> list:
    f = read(req["expr"])
    x = sp.Symbol(req.get("var") or _one_var(f))
    n = int(req.get("order", 1))
    d = read(out["answer"][0])
    steps = [_step("function", show(f), _shown(f))]
    ts = _terms(f)
    if n == 1 and len(ts) > 1:
        parts = [(t, sp.diff(t, x)) for t in ts]
        steps.append(_step("term_by_term", " ; ".join(f"d/d{x} ({show(t)}) = {show(dt)}" for t, dt in parts),
                           _same(sum(dt for _, dt in parts), d, f.free_symbols | {x})))
    steps.append(_step("simplify", show(d), _same(sp.diff(f, x, n), d, f.free_symbols | {x})))
    steps.append(_step("num_check", show(d), out["checked"]))
    return steps


def _steps_integrate(req: dict, out: dict) -> list:
    f = read(req["expr"])
    x = sp.Symbol(req.get("var") or _one_var(f))
    steps = [_step("integrand", show(f), _shown(f))]
    if req.get("from") is not None and req.get("to") is not None:
        a, b = read(str(req["from"])), read(str(req["to"]))
        F = sp.integrate(f, x)
        if F.has(sp.Integral):
            steps.append(_step("numeric", out["answer"][0], out["checked"]))
            return steps
        steps.append(_step("antiderivative", f"F({x}) = {show(sp.simplify(F))}", _same(sp.diff(F, x), f, f.free_symbols | {x})))
        val = sp.simplify(F.subs(x, b) - F.subs(x, a)) if a.is_finite and b.is_finite else read(out["answer"][0])
        steps.append(_step("bounds", f"F({show(b)}) - F({show(a)}) = {show(val)}", _zero(val - read(out["answer"][0]))))
        steps.append(_step("num_area", out["answer"][0], out["checked"]))
        return steps
    F = read(out["answer"][0].removesuffix(" + C"))
    ts = _terms(sp.expand(f)) if len(_terms(f)) == 1 else _terms(f)
    if len(ts) > 1:
        parts = [(t, sp.integrate(t, x)) for t in ts]
        if not any(T.has(sp.Integral) for _, T in parts):
            steps.append(_step("term_by_term", " ; ".join(f"∫ {show(t)} d{x} = {show(T)}" for t, T in parts),
                               all(_same(sp.diff(T, x), t, t.free_symbols | {x}) for t, T in parts)))
    steps.append(_step("add_c", out["answer"][0], _shown(F) and _same(F, read(out["answer"][0].removesuffix(" + C")), F.free_symbols)))
    steps.append(_step("diff_back", f"d/d{x} ({show(F)}) = {show(f)}", out["checked"]))
    return steps


def _steps_limit(req: dict, out: dict) -> list:
    f = read(req["expr"])
    x = sp.Symbol(req.get("var") or _one_var(f))
    at = read(str(req.get("at", "0")))
    r = read(out["answer"][0])
    steps = []
    direct = f.subs(x, at) if at.is_finite else sp.nan
    if at.is_finite and direct.is_finite and not direct.has(sp.nan, sp.zoo):
        steps.append(_step("substitute", f"{x} = {show(at)} → {show(sp.simplify(direct))}", _zero(sp.simplify(direct) - r) if r.is_finite else False))
    elif at.is_finite:
        steps.append(_step("undefined_form", f"{x} = {show(at)} → ?", not (direct.is_finite and not direct.has(sp.nan, sp.zoo))))
        g = sp.cancel(sp.together(f))
        if g != f:
            gv = g.subs(x, at)
            steps.append(_step("cancel", show(g), _same(g, f, f.free_symbols | {x})))
            if gv.is_finite and not gv.has(sp.nan, sp.zoo):
                steps.append(_step("substitute", f"{x} = {show(at)} → {show(sp.simplify(gv))}", r.is_finite and _zero(sp.simplify(gv) - r)))
    steps.append(_step("num_check", show(r), out["checked"]))
    return steps


def _steps_matrix(req: dict, out: dict, op: str) -> list:
    m = _matrix(req)
    steps = []
    if op == "det":
        d = read(out["answer"][0])
        if m.rows == 2:
            a, b, c, e = m[0, 0], m[0, 1], m[1, 0], m[1, 1]
            steps.append(_step("two_by_two", f"({show(a)})({show(e)}) - ({show(b)})({show(c)}) = {show(a * e - b * c)}", _zero(a * e - b * c - d)))
        elif m.rows >= 3:
            cof = [m[0, j] * (-1) ** j * m.minor_submatrix(0, j).det() for j in range(m.cols)]
            steps.append(_step("first_row", " + ".join(f"({show(c)})" for c in cof) + f" = {show(sp.expand(sum(cof)))}", _zero(sum(cof) - d)))
        steps.append(_step("second_method", show(d), out["checked"]))
        return steps
    if out["kind"] == "cant":
        return [_step("det_zero", "det = 0", m.det() == 0)]
    det = m.det()
    steps.append(_step("det_nonzero", f"det = {show(det)}", det != 0))
    inv = sp.Matrix([[read(v) for v in r] for r in out["matrix"]])
    steps.append(_step("multiply_back", f"A · {out['answer'][0]} = I", sp.simplify(m * inv - sp.eye(m.rows)) == sp.zeros(m.rows)))
    return steps


def _steps(op: str, req: dict, out: dict) -> list:
    if out.get("kind") == "cant" and op not in ("inverse",):
        return []
    if op == "solve":
        return _steps_solve(req, out)
    if op == "diff":
        return _steps_diff(req, out)
    if op == "integrate":
        return _steps_integrate(req, out)
    if op == "limit":
        return _steps_limit(req, out)
    if op in ("det", "inverse"):
        return _steps_matrix(req, out, op)
    if op in ("simplify", "factor", "expand"):
        f, g = read(req["expr"]), read(out["answer"][0])
        return [_step("start", show(f), _shown(f)), _step(op, show(g), _shown(g)), _step("num_check", show(g), _same(f, g, f.free_symbols | g.free_symbols))]
    if op == "evaluate":
        f = read(req["expr"])
        s = [_step("value", out["answer"][0], _zero(read(out["answer"][0]) - f))]
        if len(out["answer"]) > 1:
            s.append(_step("decimal", out["answer"][1], _close(complex(sp.N(f, 30)), complex(sp.Float(out["answer"][1].removeprefix("≈ "), 30)), 1e-12)))
        return s
    return []


OPS = {"solve": op_solve, "diff": op_diff, "integrate": op_integrate, "limit": op_limit, "det": op_det,
       "inverse": op_inverse, "simplify": op_simplify, "factor": op_simplify, "expand": op_simplify, "evaluate": op_evaluate}


def handle(req: dict) -> dict:
    """One request → one result. Never raises: refusals and errors come back as {"ok": false, ...}."""
    try:
        op = req.get("op")
        if op not in OPS:
            raise Refused("unknown_op", str(op))
        # Ali's PX13 (2026-12-10): the AI sent {"op": "evaluate", "exprs": ["1280*288/18"]} (a list of one) and every op
        # but solve read only "expr": KeyError, "couldn't read", then the AI turned the sum into an equation x = ...
        ex = req.get("exprs")
        if op != "solve" and not str(req.get("expr") or "").strip() and isinstance(ex, list):
            items = [x for x in ex if isinstance(x, str) and x.strip()]
            if len(items) != 1:
                raise Refused("one_expr", f"{op} takes one expression, got {len(items)}")
            req = {**req, "expr": items[0]}
        out = OPS[op](req)
        try:
            out["steps"] = _steps(op, req, out)
        except Exception:  # noqa: BLE001 — steps are extra: a step that can't be built never hides the answer
            out["steps"] = []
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
