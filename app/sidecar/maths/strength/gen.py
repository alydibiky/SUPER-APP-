"""Maths strength test, the question maker (helper Task 27; PLAN Phase 1 "Strength tests: maths, easy → very hard").

Each problem = what Ali might type (`text`, English or Egyptian Arabic, sometimes Eastern digits), the request the
model should turn it into (`req`, the solver's own format), and the RIGHT answer, built backwards from the answer
(roots chosen first, then the equation) and checked here by a separate numeric method (mpmath / exact fractions),
never by SymPy, so a SymPy mistake can't hide in the key.

Levels: 1 easy · 2 school · 3 secondary (thanaweya) · 4 first-year university · 5 very hard.
Kinds: linear, quadratic, cubic, quartic, quintic, system2, system3, diff, diff_n, integral, definite, limit,
det, inverse, evaluate, word_linear, word_system, word_area, word_percent.
"""
from __future__ import annotations

import random
from fractions import Fraction as Fr

import mpmath

mpmath.mp.dps = 50
EAST = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")
VARS = "xyztuvwabcmnpqr"


def nz(rng, lo, hi):
    while True:
        v = rng.randint(lo, hi)
        if v:
            return v


def term(c, body=""):
    """Coefficient c (int/Fraction) in front of body, as text with its sign: '+ 3x', '- x^2', '+ 1/2x'."""
    s = "-" if c < 0 else "+"
    a = abs(c)
    if body and a == 1:
        txt = body
    elif isinstance(a, Fr) and a.denominator != 1:
        txt = f"({a.numerator}/{a.denominator}){body}"
    else:
        txt = f"{a}{('*' if body and body[0] in '(es' else '')}{body}"
    return f"{s} {txt}"


def poly_text(coeffs, x):
    """coeffs high → low degree."""
    n = len(coeffs) - 1
    parts = []
    for i, c in enumerate(coeffs):
        if c == 0:
            continue
        d = n - i
        body = "" if d == 0 else x if d == 1 else f"{x}^{d}"
        parts.append(term(c, body))
    if not parts:
        return "0"
    s = " ".join(parts)
    return s[2:] if s.startswith("+ ") else "-" + s[2:]


def poly_from_roots(roots):
    c = [Fr(1)]
    for r in roots:
        c = [a - r * b for a, b in zip(c + [0], [0] + c)]
    return c


# ------------------------------------------------------------------ dressing (what the model might write)
def dress(rng, s, hard):
    """Variants of the SAME expression: '*' dropped/kept, '^' or '**' or ², '−', '×', Eastern digits, spaces."""
    if not hard:
        return s
    r = rng.random()
    if r < .2:
        s = s.replace("^2", "²").replace("^3", "³")
    elif r < .35:
        s = s.replace("^", "**")
    if rng.random() < .3:
        s = s.replace(" - ", " − ")
    if rng.random() < .25:
        s = s.replace("*", "×")
    if rng.random() < .3:
        s = s.translate(EAST)
    if rng.random() < .3:
        s = "  ".join(s.split(" "))
    return s


# ------------------------------------------------------------------ the kinds (each returns problem dict)
def k_linear(rng, lvl):
    x = rng.choice(VARS[:4])
    a, r = nz(rng, -12, 12), (rng.randint(-20, 20) if lvl == 1 else Fr(rng.randint(-40, 40), nz(rng, 1, 7)))
    b = rng.randint(-50, 50)
    c = a * r + b
    expr = f"{poly_text([a, b], x)} = {c if isinstance(c, int) or c.denominator == 1 else f'{c.numerator}/{c.denominator}'}"
    return dict(req={"op": "solve", "expr": expr}, want={"roots": {x: [r]}}, text=f"Solve {expr}")


def k_poly(rng, lvl, deg, name):
    x = rng.choice(VARS[:3])
    while True:
        if deg == 2 and lvl >= 3 and rng.random() < .6:
            # irrational or complex roots: x^2 + bx + c with b^2-4c not a square
            b, c = rng.randint(-9, 9), rng.randint(-20, 20)
            disc = b * b - 4 * c
            if disc == 0 or (disc > 0 and int(disc ** .5) ** 2 == disc):
                continue
            coeffs = [1, b, c]
            roots = None
        else:
            roots = [Fr(rng.randint(-9, 9), rng.choice([1, 1, 1, 2, 3]) if lvl >= 4 else 1) for _ in range(deg)]
            lead = nz(rng, -4, 4)
            coeffs = [lead * v for v in poly_from_roots(roots)]
            if any(v.denominator != 1 for v in coeffs):
                m = 1
                for v in coeffs:
                    m = m * v.denominator // __import__("math").gcd(m, v.denominator)
                coeffs = [v * m for v in coeffs]
            coeffs = [int(v) for v in coeffs]
        break
    expr = f"{poly_text(coeffs, x)} = 0"
    num = [complex(r) for r in mpmath.polyroots([mpmath.mpf(c) for c in coeffs], maxsteps=200, extraprec=200)] if roots is None \
        else [complex(r) for r in roots]
    return dict(req={"op": "solve", "expr": expr}, want={"roots": {x: num}, "distinct": roots is not None}, text=f"Solve {expr}",
                kind=name)


def k_quintic(rng, lvl):
    # no exact formula: x^5 + a x + b with a ≠ 0 (most are not solvable by radicals); expect "approximate"
    x = "x"
    a, b = nz(rng, -9, 9), nz(rng, -9, 9)
    coeffs = [1, 0, 0, 0, a, b]
    rts = [complex(r) for r in mpmath.polyroots([mpmath.mpf(c) for c in coeffs], maxsteps=300, extraprec=300)]
    return dict(req={"op": "solve", "expr": f"{poly_text(coeffs, x)} = 0"}, want={"approx_all": {x: rts}},
                text=f"Solve {poly_text(coeffs, x)} = 0")


def k_system(rng, lvl, n):
    vs = ["x", "y", "z"][:n]
    while True:
        sol = [Fr(rng.randint(-9, 9), rng.choice([1, 1, 2]) if lvl >= 4 else 1) for _ in vs]
        A = [[rng.randint(-6, 6) for _ in vs] for _ in vs]
        if det([[Fr(v) for v in r] for r in A]) != 0:
            break
    exprs = []
    for row in A:
        rhs = sum(Fr(a) * s for a, s in zip(row, sol))
        lhs = " ".join(term(a, v) for a, v in zip(row, vs) if a) or "0"
        lhs = lhs[2:] if lhs.startswith("+ ") else "-" + lhs[2:]
        exprs.append(f"{lhs} = {rhs.numerator}" + (f"/{rhs.denominator}" if rhs.denominator != 1 else ""))
    return dict(req={"op": "solve", "exprs": exprs}, want={"system": dict(zip(vs, sol))}, text="Solve: " + "; ".join(exprs))


def det(M):
    """Exact determinant by fraction Gauss elimination (not SymPy)."""
    M = [r[:] for r in M]
    n, d = len(M), Fr(1)
    for i in range(n):
        p = next((r for r in range(i, n) if M[r][i] != 0), None)
        if p is None:
            return Fr(0)
        if p != i:
            M[i], M[p] = M[p], M[i]
            d = -d
        d *= M[i][i]
        for r in range(i + 1, n):
            f = M[r][i] / M[i][i]
            M[r] = [a - f * b for a, b in zip(M[r], M[i])]
    return d


def inverse(M):
    n = len(M)
    A = [[Fr(v) for v in r] + [Fr(int(i == j)) for j in range(n)] for i, r in enumerate(M)]
    for i in range(n):
        p = next(r for r in range(i, n) if A[r][i] != 0)
        A[i], A[p] = A[p], A[i]
        piv = A[i][i]
        A[i] = [v / piv for v in A[i]]
        for r in range(n):
            if r != i and A[r][i] != 0:
                f = A[r][i]
                A[r] = [a - f * b for a, b in zip(A[r], A[i])]
    return [r[n:] for r in A]


def k_matrix(rng, lvl, op):
    n = {2: 2, 3: 2, 4: 3, 5: 4}.get(lvl, 2) if op == "det" else {3: 2, 4: 3, 5: 3}.get(lvl, 2)
    while True:
        M = [[rng.randint(-9, 9) for _ in range(n)] for _ in range(n)]
        d = det([[Fr(v) for v in r] for r in M])
        if op == "det" or d != 0:
            break
    if op == "det":
        return dict(req={"op": "det", "matrix": M}, want={"value": d}, text=f"Determinant of {M}")
    return dict(req={"op": "inverse", "matrix": M}, want={"matrix": inverse(M)}, text=f"Inverse of {M}")


# derivatives: (text f, derivative as an mpmath function, level)
def k_diff(rng, lvl):
    a, b, n = nz(rng, -6, 6), nz(rng, -6, 6), rng.randint(2, 6)
    pick = {
        1: [("poly", f"{a}x^{n} + {b}x", lambda x: a * n * x ** (n - 1) + b)],
        2: [("poly", f"{a}x^{n} {term(b, 'x^2')}", lambda x: a * n * x ** (n - 1) + 2 * b * x),
            ("sin", f"sin({a}x)", lambda x: a * mpmath.cos(a * x))],
        3: [("chain", f"exp({a}x^2)", lambda x: 2 * a * x * mpmath.exp(a * x ** 2)),
            ("product", f"x^{n}*sin({a}x)", lambda x: n * x ** (n - 1) * mpmath.sin(a * x) + a * x ** n * mpmath.cos(a * x)),
            ("log", f"ln({abs(a)}x + {abs(b)})", lambda x: abs(a) / (abs(a) * x + abs(b)))],
        4: [("quotient", f"sin(x)/(x^2 + {abs(b)})", lambda x: (mpmath.cos(x) * (x ** 2 + abs(b)) - 2 * x * mpmath.sin(x)) / (x ** 2 + abs(b)) ** 2),
            ("chain2", f"sqrt({abs(a)}x^2 + {abs(b)})", lambda x: abs(a) * x / mpmath.sqrt(abs(a) * x ** 2 + abs(b))),
            ("atan", f"atan({a}x)", lambda x: a / (1 + a * a * x * x))],
        5: [("nested", f"sin(exp({a}x))", lambda x: a * mpmath.exp(a * x) * mpmath.cos(mpmath.exp(a * x))),
            ("power", f"x^x", lambda x: x ** x * (mpmath.log(x) + 1)),
            ("tan_ln", f"ln(cos({a}x))", lambda x: -a * mpmath.tan(a * x))],
    }[lvl]
    name, f, d = rng.choice(pick)
    return dict(req={"op": "diff", "expr": f, "var": "x"}, want={"fn": d, "domain": (0.1, 0.9)}, text=f"Differentiate {f}",
                kind=f"diff_{name}", check_f=f)


def k_diff_n(rng, lvl):
    a, k = nz(rng, -4, 4), rng.choice([2, 3])
    choices = [("sin", f"sin({a}x)", lambda x: (a ** k) * mpmath.sin(a * x + k * mpmath.pi / 2)),
               ("xexp", f"x*exp({a}x)", lambda x: mpmath.exp(a * x) * (a ** k * x + k * a ** (k - 1)))]
    name, f, d = rng.choice(choices)
    return dict(req={"op": "diff", "expr": f, "var": "x", "order": k}, want={"fn": d, "domain": (0.1, 0.9)},
                text=f"Derivative number {k} of {f}", kind=f"diffn_{name}")


def k_integral(rng, lvl):
    a, b, n = nz(rng, 1, 6), nz(rng, 1, 6), rng.randint(1, 5)
    pick = {
        1: [("poly", f"{a}x^{n}", lambda x: Fr(a, n + 1) * x ** (n + 1))],
        2: [("poly2", f"{a}x^{n} + {b}", lambda x: mpmath.mpf(a) / (n + 1) * x ** (n + 1) + b * x),
            ("cos", f"cos({a}x)", lambda x: mpmath.sin(a * x) / a)],
        3: [("exp", f"exp({a}x)", lambda x: mpmath.exp(a * x) / a),
            ("recip", f"1/({a}x + {b})", lambda x: mpmath.log(a * x + b) / a)],
        4: [("parts_exp", f"x*exp({a}x)", lambda x: mpmath.exp(a * x) * (x / a - mpmath.mpf(1) / a ** 2)),
            ("parts_sin", f"x*sin({a}x)", lambda x: mpmath.sin(a * x) / a ** 2 - x * mpmath.cos(a * x) / a),
            ("atan", f"1/(x^2 + {a * a})", lambda x: mpmath.atan(x / a) / a)],
        5: [("x2exp", f"x^2*exp({a}x)", lambda x: mpmath.exp(a * x) * (x ** 2 / a - 2 * x / a ** 2 + mpmath.mpf(2) / a ** 3)),
            ("semicircle", f"sqrt({a * a} - x^2)", lambda x: (x * mpmath.sqrt(a * a - x * x) + a * a * mpmath.asin(x / a)) / 2),
            ("partial", f"1/(x^2 - {a * a})", lambda x: mpmath.log(abs((x - a) / (x + a))) / (2 * a)),
            ("log", f"ln(x)", lambda x: x * mpmath.log(x) - x)],
    }[lvl]
    name, f, F = rng.choice(pick)
    dom = (0.05, 0.6) if name in ("semicircle", "partial") else (0.2, 0.9)
    if name == "partial":
        dom = (0.05, min(0.6, a - 0.1))
    return dict(req={"op": "integrate", "expr": f, "var": "x"}, want={"anti": F, "domain": dom}, text=f"Integrate {f} dx",
                kind=f"int_{name}", check_f=f)


def k_definite(rng, lvl):
    coeffs = [rng.randint(-5, 5) for _ in range(rng.randint(2, 4))]
    lo, hi = sorted(rng.sample(range(-4, 6), 2))
    f = poly_text(coeffs, "x")
    n = len(coeffs) - 1
    val = sum(Fr(c, n - i + 1) * (Fr(hi) ** (n - i + 1) - Fr(lo) ** (n - i + 1)) for i, c in enumerate(coeffs))
    if lvl >= 4 and rng.random() < .5:
        a = nz(rng, 1, 4)
        f, val = f"sin({a}x)", None
        lo, hi = 0, "pi"
        val_n = (1 - mpmath.cos(a * mpmath.pi)) / a
        return dict(req={"op": "integrate", "expr": f, "var": "x", "from": "0", "to": "pi"}, want={"value": val_n},
                    text=f"Integrate {f} from 0 to π", kind="definite_trig")
    return dict(req={"op": "integrate", "expr": f, "var": "x", "from": str(lo), "to": str(hi)}, want={"value": val},
                text=f"Integrate {f} from {lo} to {hi}", kind="definite_poly")


def k_limit(rng, lvl):
    a, c = nz(rng, 1, 7), nz(rng, -6, 6)
    p, q, r, s = nz(rng, -9, 9), rng.randint(-9, 9), nz(rng, -9, 9), rng.randint(-9, 9)
    pick = {
        2: [("poly", f"x^2 + {a}x", str(c), Fr(c * c + a * c)), ("hole", f"(x^2 - {c * c})/(x - {c})".replace("- -", "+ "), str(c), Fr(2 * c))],
        3: [("sinx", f"sin({a}x)/x", "0", Fr(a)), ("inf_ratio", f"({p}x^2 + {q})/({r}x^2 + {s})", "oo", Fr(p, r))],
        4: [("cos", f"(1 - cos({a}x))/x^2", "0", Fr(a * a, 2)), ("expm1", f"(exp({a}x) - 1)/x", "0", Fr(a)),
            ("e", f"(1 + {a}/x)^x", "oo", mpmath.e ** a)],
        5: [("taylor", "(exp(x) - 1 - x)/x^2", "0", Fr(1, 2)), ("sqrt", f"(sqrt(x + {a * a}) - {a})/x", "0", Fr(1, 2 * a)),
            ("taylor3", "(x - sin(x))/x^3", "0", Fr(1, 6)), ("xlnx", "x*ln(x)", "0", Fr(0))],
    }[max(2, lvl)]
    name, f, at, val = rng.choice(pick)
    req = {"op": "limit", "expr": f, "var": "x", "at": at}
    if name == "xlnx":
        req["dir"] = "+"
    return dict(req=req, want={"value": val}, text=f"Limit of {f} as x → {at}", kind=f"lim_{name}")


def k_evaluate(rng, lvl):
    a, b, c = rng.randint(2, 99), rng.randint(2, 99), rng.randint(2, 9)
    pick = [(f"({a} + {b}) * {c}", Fr((a + b) * c)), (f"{a}/{b} + {c}/{a}", Fr(a, b) + Fr(c, a)),
            (f"{a}^{c % 4 + 2} - {b}", Fr(a ** (c % 4 + 2) - b))]
    e, v = rng.choice(pick)
    return dict(req={"op": "evaluate", "expr": e}, want={"value": v}, text=f"Calculate {e}")


# ------------------------------------------------------------------ word problems (Ali's work, EN + Egyptian Arabic)
def k_word(rng, lvl):
    east = rng.random() < .5
    E = (lambda s: str(s).translate(EAST)) if east else str
    kind = rng.choice(["linear", "system", "area", "percent"] if lvl >= 3 else ["linear", "percent"])
    if kind == "linear":
        day, transport, days = rng.choice([1500, 2500, 4000, 8500, 12000]), rng.choice([0, 1500, 2000, 3500]), rng.randint(2, 30)
        total = day * days + transport
        t = rng.choice([f"A crane costs {day} EGP a day plus {transport} transport. The bill is {total}. How many days?",
                        f"الونش ب {E(day)} جنيه في اليوم و{E(transport)} نقل، الفاتورة {E(total)}، يبقى كام يوم؟"])
        return dict(req={"op": "solve", "expr": f"{E(day)}d + {E(transport)} = {E(total)}"}, want={"roots": {"d": [Fr(days)]}},
                    text=t, kind="word_linear")
    if kind == "percent":
        net = rng.randint(10, 900) * 100
        t = rng.choice([f"The price with 14% VAT is {net * 114 // 100}. What is the price before VAT?",
                        f"السعر بالضريبة ١٤٪ {E(net * 114 // 100)} جنيه، السعر من غير ضريبة كام؟"])
        return dict(req={"op": "solve", "expr": f"1.14p = {E(net * 114 // 100)}"}, want={"roots": {"p": [Fr(net)]}},
                    text=t, kind="word_percent")
    if kind == "system":
        c, k = rng.choice([4000, 6000, 9000, 15000]), rng.choice([1500, 2000, 2500])
        n1, m1, n2, m2 = rng.randint(1, 4), rng.randint(1, 4), rng.randint(1, 4), rng.randint(1, 4)
        if n1 * m2 == n2 * m1:
            m2 += 1
        t1, t2 = n1 * c + m1 * k, n2 * c + m2 * k
        t = rng.choice([f"{n1} cranes and {m1} trucks cost {t1} a day; {n2} cranes and {m2} trucks cost {t2}. Price of each?",
                        f"{E(n1)} ونش و{E(m1)} تريلا ب {E(t1)} في اليوم، و{E(n2)} ونش و{E(m2)} تريلا ب {E(t2)}. سعر كل واحد كام؟"])
        return dict(req={"op": "solve", "exprs": [f"{E(n1)}c + {E(m1)}k = {E(t1)}", f"{E(n2)}c + {E(m2)}k = {E(t2)}"]},
                    want={"system": {"c": Fr(c), "k": Fr(k)}}, text=t, kind="word_system")
    w, d = rng.randint(3, 40), rng.randint(1, 15)
    area = w * (w + d)
    t = rng.choice([f"A yard is {d} m longer than it is wide and its area is {area} m². How wide is it?",
                    f"أرض طولها أكبر من عرضها ب {E(d)} متر ومساحتها {E(area)} متر مربع، العرض كام؟"])
    return dict(req={"op": "solve", "expr": f"w(w + {E(d)}) = {E(area)}"}, want={"roots": {"w": [Fr(w), Fr(-w - d)]}},
                text=t, kind="word_area")


# level → kinds (weights by listing)
LEVELS = {
    1: ["linear", "evaluate", "diff", "integral", "word"],
    2: ["linear", "quadratic", "system2", "diff", "integral", "definite", "limit", "det", "evaluate", "word"],
    3: ["quadratic", "cubic", "system2", "system3", "diff", "integral", "definite", "limit", "det", "inverse", "word"],
    4: ["quadratic", "cubic", "system3", "diff", "diff_n", "integral", "definite", "limit", "det", "inverse", "word"],
    5: ["quartic", "quintic", "system3", "diff", "diff_n", "integral", "limit", "det", "inverse", "word"],
}


def make(rng, lvl, hard=False):
    k = rng.choice(LEVELS[lvl])
    p = {"linear": lambda: k_linear(rng, lvl), "quadratic": lambda: k_poly(rng, lvl, 2, "quadratic"),
         "cubic": lambda: k_poly(rng, lvl, 3, "cubic"), "quartic": lambda: k_poly(rng, lvl, 4, "quartic"),
         "quintic": lambda: k_quintic(rng, lvl), "system2": lambda: k_system(rng, lvl, 2), "system3": lambda: k_system(rng, lvl, 3),
         "diff": lambda: k_diff(rng, lvl), "diff_n": lambda: k_diff_n(rng, lvl), "integral": lambda: k_integral(rng, lvl),
         "definite": lambda: k_definite(rng, lvl), "limit": lambda: k_limit(rng, lvl), "det": lambda: k_matrix(rng, lvl, "det"),
         "inverse": lambda: k_matrix(rng, lvl, "inverse"), "evaluate": lambda: k_evaluate(rng, lvl), "word": lambda: k_word(rng, lvl)}[k]()
    p.setdefault("kind", k)
    p["level"] = lvl
    if hard:
        for key in ("expr",):
            if key in p["req"]:
                p["req"][key] = dress(rng, p["req"][key], True)
        if "exprs" in p["req"]:
            p["req"]["exprs"] = [dress(rng, e, True) for e in p["req"]["exprs"]]
    return p


def problems(seed, n, hard_share=0.3):
    rng = random.Random(seed)
    for i in range(n):
        lvl = 1 + i % 5
        yield make(rng, lvl, rng.random() < hard_share)
