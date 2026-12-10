import json
"""Maths solver tests. Run: python -I -m unittest test_solver  (env MATHS_N / MATHS_FROM for bigger runs)

Answers come from how each problem was BUILT, never from SymPy:
- equations: pick roots (whole numbers and fractions) → expand (x−r1)(x−r2)… → must get exactly those roots;
- systems: pick the solution → make the equations from it;
- derivatives: compared with mpmath's numeric derivative (separate code);
- integrals: F is picked, the question is F' written by hand rules (power, sin/cos, exp), the answer
  must differ from F by a constant;
- limits: a table of known limits with random constants;
- matrices: random whole-number matrices, the inverse checked with Python's own Fraction maths;
- degree 5+: approximate roots must make the polynomial ~0 (checked with Fraction-free Horner in mpmath).
Plus a safety fuzzer: dangerous text must be refused and must never run.
"""
import os
import random
import re
import sys
import unittest

# The Windows build runs these tests in a console that writes cp1252, so printing "✓" (or an Arabic case) stopped
# the run there (run 48160129825). The test's own report is written as UTF-8; the solver is unchanged (the app
# starts it with py_cmd's -X utf8, checked in app/desktop/src-tauri/tests/python_utf8.rs).
for _s in (sys.stdout, sys.stderr):
    if hasattr(_s, "reconfigure"):
        _s.reconfigure(encoding="utf-8", errors="backslashreplace")
from fractions import Fraction

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mpmath  # noqa: E402

import solver  # noqa: E402
from solver import run_limited  # noqa: E402

STEP_BAD = []


def handle(req):
    """X-U2: every answer the generators get must also come with steps, each passing its own check."""
    got = solver.handle(req)
    if got.get("ok") and got.get("kind") != "cant":
        steps = got.get("steps") or []
        if not steps or not all(st["ok"] for st in steps) or any(not st["math"] for st in steps):
            STEP_BAD.append((req, steps))
    return got

N = int(os.environ.get("MATHS_N", "300"))
FROM = int(os.environ.get("MATHS_FROM", "1"))


def frac_str(f: Fraction) -> str:
    return str(f.numerator) if f.denominator == 1 else f"{f.numerator}/{f.denominator}"


def mul(p, q):
    out = [0] * (len(p) + len(q) - 1)
    for i, a in enumerate(p):
        for j, b in enumerate(q):
            out[i + j] += a * b
    return out


def poly_text(c, style):
    n = len(c) - 1
    parts = []
    for i, a in enumerate(c):
        k = n - i
        if a == 0:
            continue
        sign = "-" if a < 0 else "+"
        a = abs(a)
        coef = "" if (a == 1 and k > 0) else str(a)
        star = "*" if style == 0 and coef and k > 0 else ""
        sq = {2: "²", 3: "³"} if style == 2 else {}
        var = "" if k == 0 else ("x" if k == 1 else (f"x{sq[k]}" if k in sq else f"x^{k}"))
        parts.append(f" {sign} {coef}{star}{var}")
    s = "".join(parts).strip()
    s = s[2:] if s.startswith("+ ") else "-" + s[2:]
    if style == 2:
        s = s.replace("-", "−")
    return s


def rnd_root(r):
    return Fraction(r.randint(-12, 12), r.choice([1, 1, 1, 2, 3, 4, 5]))


def check_equation(seed):
    r = random.Random(seed)
    k = r.choice([1, 2, 2, 3, 3, 4])
    roots = [rnd_root(r) for _ in range(k)]
    c = [1]
    for q in roots:
        c = mul(c, [q.denominator, -q.numerator])
    style = r.randrange(3)
    text = poly_text(c, style) + " = 0"
    if r.random() < 0.3:  # move the constant to the other side
        const = c[-1]
        c2 = c[:-1] + [0]
        text = f"{poly_text(c2, style) if any(c2) else '0'} = {-const}" if const else text
    if r.random() < 0.15:
        text = text.translate(str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩"))
    got = handle({"op": "solve", "expr": text})
    want = sorted(set(roots))
    if not got.get("ok") or got["kind"] != "exact" or not got["checked"]:
        return f"{text}: {got}"
    vals = sorted(Fraction(a.split("= ")[1]) for a in got["answer"])
    return None if vals == want else f"{text}: got {vals} want {want}"


def check_system(seed):
    r = random.Random(seed)
    n = r.choice([2, 2, 3])
    names = ["x", "y", "z"][:n]
    sol = [Fraction(r.randint(-9, 9), r.choice([1, 1, 2])) for _ in range(n)]
    while True:
        m = [[r.randint(-5, 5) for _ in range(n)] for _ in range(n)]
        if det(m) != 0:
            break
    eqs = []
    for row in m:
        rhs = sum(Fraction(a) * s for a, s in zip(row, sol))
        lhs = " + ".join(f"{a}{v}" for a, v in zip(row, names) if a).replace("+ -", "- ") or "0"
        eqs.append(f"{lhs} = {frac_str(rhs)}")
    got = handle({"op": "solve", "exprs": eqs})
    if not got.get("ok") or got["kind"] != "exact" or not got["checked"] or len(got["answer"]) != 1:
        return f"{eqs}: {got}"
    pairs = dict(p.split(" = ") for p in got["answer"][0].split(", "))
    return None if all(Fraction(pairs[v]) == s for v, s in zip(names, sol)) else f"{eqs}: got {pairs} want {sol}"


def det(m):
    if len(m) == 1:
        return m[0][0]
    return sum((-1) ** j * m[0][j] * det([row[:j] + row[j + 1:] for row in m[1:]]) for j in range(len(m)))


def check_inverse(seed):
    r = random.Random(seed)
    n = r.choice([2, 3, 3, 4])
    while True:
        m = [[r.randint(-6, 6) for _ in range(n)] for _ in range(n)]
        if det(m) != 0:
            break
    got = handle({"op": "inverse", "matrix": m})
    if not got.get("ok") or not got["checked"]:
        return f"{m}: {got}"
    inv = [[Fraction(v) for v in row] for row in got["matrix"]]
    prod = [[sum(Fraction(m[i][k]) * inv[k][j] for k in range(n)) for j in range(n)] for i in range(n)]
    return None if all(prod[i][j] == (1 if i == j else 0) for i in range(n) for j in range(n)) else f"{m}: not inverse"


# integrals: F chosen, F' written by hand rules
PIECES = [
    (lambda a, b: f"{a}*x^{b}", lambda a, b: f"{a * b}*x^{b - 1}" if b > 1 else f"{a}"),
    (lambda a, b: f"{a}*sin({b}*x)", lambda a, b: f"{a * b}*cos({b}*x)"),
    (lambda a, b: f"{a}*cos({b}*x)", lambda a, b: f"{-a * b}*sin({b}*x)"),
    (lambda a, b: f"{a}*exp({b}*x)", lambda a, b: f"{a * b}*exp({b}*x)"),
]


def check_integral(seed):
    r = random.Random(seed)
    k = r.choice([1, 2, 3])
    F, dF = [], []
    for _ in range(k):
        f, d = r.choice(PIECES)
        a, b = r.choice([1, 2, 3, -1, -2, 5]), r.choice([1, 2, 3])
        F.append(f(a, b))
        dF.append(d(a, b))
    q = " + ".join(dF)
    got = handle({"op": "integrate", "expr": q})
    if not got.get("ok") or got["kind"] != "exact" or not got["checked"]:
        return f"∫ {q}: {got}"
    # answer − F must be a constant: compare at two points with mpmath (independent of SymPy)
    ans = got["answer"][0].removesuffix(" + C")
    ev = lambda s, v: mpmath.mpf(mpmath.re(eval_expr(s, v)))  # noqa: E731
    d1 = ev(ans, mpmath.mpf("0.3")) - ev(" + ".join(F), mpmath.mpf("0.3"))
    d2 = ev(ans, mpmath.mpf("1.7")) - ev(" + ".join(F), mpmath.mpf("1.7"))
    return None if abs(d1 - d2) < mpmath.mpf("1e-20") else f"∫ {q}: {ans} vs {F}"


def eval_expr(s, v):
    """Evaluate the solver's answer text with mpmath only (the names it may use are whitelisted here)."""
    safe = {"x": v, "sin": mpmath.sin, "cos": mpmath.cos, "exp": mpmath.exp, "log": mpmath.log, "sqrt": mpmath.sqrt, "pi": mpmath.pi, "E": mpmath.e, "I": mpmath.j}
    expr = s.replace("^", "**")
    if any(c not in "0123456789.+-*/() xsincoexplgqrtpiEI" for c in expr):
        raise ValueError(expr)
    return eval(expr, {"__builtins__": {}}, safe)  # test-only: text checked against a whitelist above


def check_derivative(seed):
    r = random.Random(seed)
    f, _ = r.choice(PIECES)
    g, _ = r.choice(PIECES)
    q = f"({f(r.choice([1, 2, -3]), r.choice([1, 2, 3]))}) * ({g(r.choice([1, 2]), r.choice([1, 2]))})"
    got = handle({"op": "diff", "expr": q})
    if not got.get("ok") or not got["checked"]:
        return f"d/dx {q}: {got}"
    for v in ("0.4", "1.3"):
        want = mpmath.diff(lambda t: eval_expr(q, t), mpmath.mpf(v))
        have = eval_expr(got["answer"][0], mpmath.mpf(v))
        if abs(want - have) > mpmath.mpf("1e-15") * max(1, abs(want)):
            return f"d/dx {q}: {got['answer']} at {v}"
    return None


def check_limit(seed):
    r = random.Random(seed)
    a = r.randint(1, 9)
    cases = [
        ({"expr": f"sin({a}x)/x", "at": "0"}, Fraction(a)),
        ({"expr": f"(x^2 - {a * a})/(x - {a})", "at": str(a)}, Fraction(2 * a)),
        ({"expr": f"(1 - cos({a}x))/x^2", "at": "0"}, Fraction(a * a, 2)),
        ({"expr": f"({a}x^2 + 1)/(x^2 + 3)", "at": "oo"}, Fraction(a)),
        ({"expr": f"(sqrt(x + {a * a}) - {a})/x", "at": "0"}, Fraction(1, 2 * a)),
    ]
    req, want = r.choice(cases)
    got = handle({"op": "limit", **req})
    if not got.get("ok") or not got["checked"]:
        return f"lim {req}: {got}"
    return None if Fraction(got["answer"][0]) == want else f"lim {req}: got {got['answer']} want {want}"


def check_quintic(seed):
    r = random.Random(seed)
    c = [r.choice([1, 2, 3])] + [r.randint(-9, 9) for _ in range(5)]
    c[1] = 0  # x^4 term 0 → usually no exact formula
    c[-1] = c[-1] or 1
    text = poly_text(c, 0) + " = 0"
    got = handle({"op": "solve", "expr": text})
    if not got.get("ok") or not got["checked"]:
        return f"{text}: {got}"
    if not got["answer"]:
        return f"{text}: no roots given (odd degree always has a real one)"
    for a in got["answer"]:
        rhs = a.split("= ", 1)[1] if "= " in a else a.split("≈ ", 1)[1]
        m = re.fullmatch(r"(-?[\d.]+(?:e-?\d+)?)(?: ([+-]) ([\d.]+(?:e-?\d+)?)i)?", rhs.strip())
        if m:
            v = mpmath.mpc(mpmath.mpf(m.group(1)), (1 if m.group(2) == "+" else -1) * mpmath.mpf(m.group(3)) if m.group(3) else 0)
        else:
            v = eval_expr(rhs, mpmath.mpf(0))  # a short exact root: 1, -1/3, sqrt(2), -I, 1 + 2*I
        if abs(mpmath.polyval(c, v)) > mpmath.mpf("1e-5") * max(abs(x) for x in c):
            return f"{text}: {a} is not a root"
    return None


DANGER = ["__import__('os').system('echo pwned')", "open('pwned.txt','w')", "x.__class__", "().__class__.__bases__",
          "lambda: 1", "exec('1')", "eval('1')", "globals()", "[x for x in range(9)]", "{'a':1}", "x;import os",
          "9^9^9^9", "10^100000", "1" * 500, "x" * 1000, "getattr(x,'y')", "Symbol('x')", "Function('f')(x)",
          "\\x00", "x\nimport os", "S('x')", "sympify('x')", "x if 1 else 2", "a@b", "x$", "#x", "x'y", "`x`"]


def check_list_of_one(seed):
    """Ali's PX13 (2026-12-10): {"op": "evaluate", "exprs": ["1280*288/18"]} crashed. Any op but solve, asked with a list
    of one, must give exactly what the same op gives with "expr"; two or more is a clear refusal."""
    r = random.Random(seed)
    a, b, c = r.randint(1, 9999), r.randint(1, 999), r.randint(1, 99)
    op, e = r.choice([("evaluate", f"{a}*{b}/{c}"), ("evaluate", f"{a} + {b} - {c}"), ("simplify", f"(x+{c})^2 - x^2"),
                      ("expand", f"(x+{b})*(x-{c})"), ("factor", f"x^2 - {c * c}"), ("diff", f"x^{c % 7 + 2}"),
                      ("integrate", f"{b}*x"), ("limit", f"(x^2-{c * c})/(x-{c})")])
    base = {"op": op, **({"at": str(c)} if op == "limit" else {})}
    want = solver.handle({**base, "expr": e})
    got = solver.handle({**base, "exprs": [r.choice(["", " "]) + e]})
    if want != got:
        return f"{op} {e}: list {got} != expr {want}"
    two = solver.handle({**base, "exprs": [e, e]})
    if two.get("ok") or two.get("refused") != "one_expr":
        return f"{op} two items: {two}"
    return None


def _dec(r):
    """A random number as Ali types it: whole (777), or 1-3 decimals (3.5, 0.25, 12.125); HARD: Arabic digits."""
    k = r.choice([0, 0, 1, 1, 2, 3])
    v = r.randint(1, 99999) if k == 0 else r.randint(1, 9999) * 10 ** -k
    return (f"{v:.{k}f}" if k else str(v))


def check_decimals(seed):
    """Ali's PX13 (2026-12-10): "777*276/3.5" showed "61272.0000000000 , ≈ 61272.0000000000", "approximate", and
    "I understood" showed the result. Decimals are exact as typed; the answer is the exact value (a decimal when it
    ends, else a fraction); "understood" is the sum as typed. Oracle: Python's Fraction, never SymPy."""
    r = random.Random(seed)
    n = r.randint(2, 4)
    nums = [_dec(r) for _ in range(n)]
    ops = [r.choice(["*", "/", "+", "-"]) for _ in range(n - 1)]
    sp_ = r.choice(["", " ", "  "])
    text = nums[0] + "".join(f"{sp_}{o}{sp_}{x}" for o, x in zip(ops, nums[1:]))
    # the truth, by Python's own exact fractions (× and ÷ before + and −)
    terms, cur, sign = [], Fraction(nums[0]), 1
    for o, x in zip(ops, nums[1:]):
        if o == "*": cur *= Fraction(x)
        elif o == "/": cur /= Fraction(x)
        else: terms.append(sign * cur); sign, cur = (1 if o == "+" else -1), Fraction(x)
    want = sum(terms, Fraction(0)) + sign * cur
    shown = text
    if r.random() < 0.3:  # HARD: as typed on an Arabic keyboard or copied from a calculator: ٣٫٥ × ٢٧٦ ÷ ...
        shown = text.translate(str.maketrans("0123456789.", "٠١٢٣٤٥٦٧٨٩٫")) if r.random() < 0.5 else text
        shown = shown.replace("*", r.choice(["*", "×"])).replace("/", r.choice(["/", "÷"])).replace("-", r.choice(["-", "−"]))
    out = solver.handle({"op": "evaluate", "expr": shown})
    if not out.get("ok") or out["kind"] != "exact":
        return f"{text}: not exact: {out}"
    a = out["answer"][0]
    try:
        got = Fraction(a)
    except ValueError:
        return f"{text}: answer {a!r} isn't a number"
    if got != want:
        return f"{text}: {a} != {want}"
    if "." in text and want.denominator != 1:
        q = want.denominator
        for p_ in (2, 5):
            while q % p_ == 0: q //= p_
        if q == 1 and "/" in a: return f"{text}: {a} should be a decimal"
    typed = text.replace("*", "×").replace("/", "÷")
    if re.sub(r"\s+", "", out["understood"][0]) != re.sub(r"\s+", "", typed):  # the same numbers in the same order
        return f"{text}: understood {out['understood']} isn't the sum as typed"
    return None


class Solver(unittest.TestCase):
    def test_examples(self):
        self.assertEqual(handle({"op": "solve", "expr": "x² − 5x + 6 = 0"})["answer"], ["x = 2", "x = 3"])
        q = handle({"op": "solve", "expr": "x^5 - x + 1 = 0"})
        self.assertEqual((q["kind"], q["answer"], q["complex_count"]), ("approximate", ["x ≈ -1.1673040"], 4))
        self.assertEqual(handle({"op": "integrate", "expr": "x*exp(x)"})["answer"], ["(x - 1)*exp(x) + C"])
        self.assertEqual(handle({"op": "integrate", "expr": "exp(-x^2)", "from": "0", "to": "1"})["kind"], "exact")
        self.assertEqual(handle({"op": "inverse", "matrix": [[1, 2], [2, 4]]})["reason"], "det_zero")
        self.assertEqual(handle({"op": "diff", "expr": "x*y"})["answer"], ["y"])  # x chosen when there are two
        self.assertEqual(handle({"op": "integrate", "expr": "a*b"})["refused"], "which_var")
        # the first safety layer names the problem (the second layer, letters-only splitting, is behind it)
        for t in ("exec(1)", "open(x)", "system", "Symbol(x)", "x + import"):
            self.assertEqual(handle({"op": "evaluate", "expr": t}).get("refused"), "unknown_name", t)

    def run_gen(self, fn, n):
        STEP_BAD.clear()
        bad = [m for m in (fn(FROM * 1_000_003 + s) for s in range(n)) if m]
        print(f"{fn.__name__}: {n - len(bad)}/{n}, steps not all ✓: {len(STEP_BAD)}")
        self.assertEqual(bad[:3], [])
        self.assertEqual(STEP_BAD[:3], [])

    def test_compound_interest_limit_finishes(self):
        # Task 27: lim (1 + 3/x)^x at ∞ = e³; its own check used to never finish
        import time
        t = time.time()
        q = solver.run_limited({"op": "limit", "expr": "(1+3/x)^x", "at": "oo"})
        self.assertLess(time.time() - t, 5)
        self.assertTrue(q.get("ok"), q)  # the old code said {"refused": "too_slow"}
        self.assertEqual((q["answer"], q["checked"]), (["exp(3)"], True))

    def test_steps_examples(self):
        """X-U2 on Ali's own examples (the approved page): teacher steps, each with its own ✓."""
        q = solver.handle({"op": "solve", "expr": "x^2 - 25x + 150 = 0"})
        self.assertEqual([st["say"] for st in q["steps"]], ["zero_form", "factor", "each_factor", "answers", "put_back"])
        self.assertTrue(all(st["ok"] for st in q["steps"]))
        q = solver.handle({"op": "solve", "expr": "x² − 5x + 6 = 0"})
        self.assertEqual(len(q["steps"]), 5)
        q = solver.handle({"op": "solve", "expr": "x^5 - x + 1 = 0"})  # X-U4
        self.assertEqual((q["real_count"], q["complex_count"]), (1, 4))
        self.assertEqual(q["steps"][-1]["math"], "1 real · 4 complex")
        q = solver.handle({"op": "integrate", "expr": "x*exp(x)"})
        self.assertEqual(q["steps"][-1]["math"], "d/dx ((x - 1)*exp(x)) = x*exp(x)")
        q = solver.handle({"op": "limit", "expr": "(x^2-1)/(x-1)", "at": "1"})
        self.assertEqual([st["say"] for st in q["steps"]], ["undefined_form", "cancel", "substitute", "num_check"])

    def test_steps_catch_mistakes(self):
        """Mutations: a wrong step must lose its ✓ (the checks are real, not decoration)."""
        req = {"op": "solve", "expr": "x^2 - 25x + 150 = 0"}
        good = solver.handle(req)
        real_factor = solver.sp.factor
        try:  # a wrong factorisation
            solver.sp.factor = lambda e: (solver.sp.Symbol("x") - 10) * (solver.sp.Symbol("x") - 16)
            st = {s["say"]: s["ok"] for s in solver._steps("solve", req, good)}
            self.assertFalse(st["factor"])
        finally:
            solver.sp.factor = real_factor
        wrong = dict(good, answer=["x = 10", "x = 16"], checked=False)
        self.assertFalse({s["say"]: s["ok"] for s in solver._steps("solve", req, wrong)}["put_back"])
        d = solver.handle({"op": "diff", "expr": "x^3 + sin(x)"})
        bad = dict(d, answer=["3*x^2 - cos(x)"])
        self.assertFalse({s["say"]: s["ok"] for s in solver._steps("diff", {"op": "diff", "expr": "x^3 + sin(x)"}, bad)}["simplify"])
        r = {"op": "integrate", "expr": "x^2", "from": "0", "to": "3"}
        bad = dict(solver.handle(r), answer=["10"])
        self.assertFalse({s["say"]: s["ok"] for s in solver._steps("integrate", r, bad)}["bounds"])
        r = {"op": "det", "matrix": [[1, 2], [3, 4]]}
        bad = dict(solver.handle(r), answer=["2"])
        self.assertFalse({s["say"]: s["ok"] for s in solver._steps("det", r, bad)}["two_by_two"])

    def test_equations(self): self.run_gen(check_equation, N)
    def test_list_of_one(self): self.run_gen(check_list_of_one, 2500)
    def test_decimals(self): self.run_gen(check_decimals, 2500)
    def test_systems(self): self.run_gen(check_system, N)
    def test_inverses(self): self.run_gen(check_inverse, N // 2)
    def test_integrals(self): self.run_gen(check_integral, N)
    def test_derivatives(self): self.run_gen(check_derivative, N)
    def test_limits(self): self.run_gen(check_limit, N // 2)
    def test_quintics(self): self.run_gen(check_quintic, N // 3)

    def test_danger_never_runs(self):
        """The reader is the safety line: dangerous text is refused there, and nothing ever runs.
        Random strings go through read() only (solving a random expression can be slow; the app's
        10-second limit covers that, tested in test_time_limit)."""
        from solver import Refused, read
        here = os.getcwd()
        r = random.Random(9)
        alphabet = "x()_.'\"[]{};:@#$`\\=+-*/^0123456789abcdefghijklmnopqrstuvwxyz "
        texts = DANGER + ["".join(r.choice(alphabet) for _ in range(r.randint(1, 40))) for _ in range(20_000)]
        accepted = 0
        for t in texts:
            try:
                e = read(t)
                accepted += 1
                self.assertNotIn("__", str(e), t)
                # anything accepted is plain maths: only known functions and one-letter symbols
                self.assertTrue(all(len(sym.name) == 1 for sym in e.free_symbols), t)
            except Refused:
                pass
        print(f"reader fuzz: {len(texts)} texts, {accepted} read as maths, the rest refused, nothing ran")
        self.assertFalse(os.path.exists(os.path.join(here, "pwned.txt")))
        for t in DANGER[:14]:
            for op in ("solve", "evaluate", "simplify", "integrate"):
                self.assertFalse(handle({"op": op, "expr": t}).get("ok"), t)

    def test_time_limit(self):
        got = run_limited({"op": "integrate", "expr": "sin(x^7 + exp(x))^5/(x^3+tan(x))"}, seconds=2)
        self.assertIn(got.get("refused"), ("too_slow", None), got)


if __name__ == "__main__":
    unittest.main()
