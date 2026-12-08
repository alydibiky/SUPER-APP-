"""F-U2: recalculate every Excel formula by code (Ali's pick, 2026-12-05).

The AI writes the formulas ("=B2*C2", "=SUM(D2:D6)"); this file works each one out again, exactly,
so the file card can say "14 formulas ✓" or which ones failed and why. Written from scratch (the
Python formula libraries are GPL/EUPL, not safe for the app); it covers what quotes, invoices and
rate sheets use. A function it doesn't know is reported as "not checked", never guessed.

Numbers are exact fractions (Fraction), so 0.1 + 0.2 is 0.3 and money never drifts; ROUND works
like Excel (half away from zero). Nothing here runs code: formulas are parsed into a tree first.
"""
from __future__ import annotations

import re
from fractions import Fraction

MAX_DEPTH = 200      # longest chain of cells depending on each other
MAX_RANGE = 100_000  # cells in one range


class FormulaError(Exception):
    """A formula that can't be worked out. `code` is Excel's own name where there is one."""

    def __init__(self, code: str, detail: str = ""):
        super().__init__(code)
        self.code, self.detail = code, detail


# ---------- cell names ----------

def col_num(letters: str) -> int:
    n = 0
    for c in letters.upper():
        n = n * 26 + ord(c) - 64
    return n


def col_name(n: int) -> str:
    s = ""
    while n:
        n, r = divmod(n - 1, 26)
        s = chr(65 + r) + s
    return s


def cell_name(row: int, col: int) -> str:
    return f"{col_name(col)}{row}"


_CELL = re.compile(r"\$?([A-Za-z]{1,3})\$?(\d{1,7})")


def parse_cell(ref: str) -> tuple[int, int]:
    m = _CELL.fullmatch(ref.strip())
    if not m:
        raise FormulaError("#REF!", ref)
    return int(m.group(2)), col_num(m.group(1))


# ---------- reading a formula into a tree ----------

_TOK = re.compile(r"""
    \s+
  | (?P<str>"(?:[^"]|"")*")
  | (?P<ref>(?:'(?:[^']|'')+'|[^\W\d][\w.]*)!\$?[A-Za-z]{1,3}\$?\d+(?::\$?[A-Za-z]{1,3}\$?\d+)?
           |\$?[A-Za-z]{1,3}\$?\d+(?::\$?[A-Za-z]{1,3}\$?\d+)?(?![\w(]))
  | (?P<num>\d+(?:\.\d*)?(?:[eE][+-]?\d+)?|\.\d+)
  | (?P<func>[A-Za-z][A-Za-z0-9.]*)\s*\(
  | (?P<bool>TRUE|FALSE)\b
  | (?P<op><>|<=|>=|[-+*/^&=<>%(),;])
""", re.X | re.I)


def tokens(f: str) -> list[tuple[str, str]]:
    out, pos = [], 0
    while pos < len(f):
        m = _TOK.match(f, pos)
        if not m:
            raise FormulaError("#NAME?", f[pos:pos + 12])
        pos = m.end()
        kind = m.lastgroup
        if kind is None:
            continue
        out.append((kind, m.group(kind)))
    return out


class _Parser:
    """Excel's order: comparison < & < + - < * / < ^ < unary minus < % ."""

    def __init__(self, toks):
        self.t, self.i = toks, 0

    def peek(self):
        return self.t[self.i] if self.i < len(self.t) else ("end", "")

    def take(self):
        tok = self.peek()
        self.i += 1
        return tok

    def expect(self, v):
        k, x = self.take()
        if x != v:
            raise FormulaError("#ERROR!", f"expected {v}")

    def parse(self):
        node = self.compare()
        if self.peek()[0] != "end":
            raise FormulaError("#ERROR!", "extra text")
        return node

    def compare(self):
        n = self.concat()
        while self.peek()[1] in ("=", "<>", "<", ">", "<=", ">="):
            op = self.take()[1]
            n = ("bin", op, n, self.concat())
        return n

    def concat(self):
        n = self.add()
        while self.peek()[1] == "&":
            self.take()
            n = ("bin", "&", n, self.add())
        return n

    def add(self):
        n = self.mul()
        while self.peek()[1] in ("+", "-"):
            op = self.take()[1]
            n = ("bin", op, n, self.mul())
        return n

    def mul(self):
        n = self.power()
        while self.peek()[1] in ("*", "/"):
            op = self.take()[1]
            n = ("bin", op, n, self.power())
        return n

    def power(self):
        n = self.unary()
        while self.peek()[1] == "^":
            self.take()
            n = ("bin", "^", n, self.unary())
        return n

    def unary(self):
        if self.peek()[1] in ("-", "+"):
            op = self.take()[1]
            n = self.unary()
            return ("neg", n) if op == "-" else n
        return self.percent()

    def percent(self):
        n = self.atom()
        while self.peek()[1] == "%":
            self.take()
            n = ("bin", "/", n, ("num", Fraction(100)))
        return n

    def atom(self):
        k, v = self.take()
        if k == "num":
            return ("num", Fraction(v))
        if k == "str":
            return ("str", v[1:-1].replace('""', '"'))
        if k == "bool":
            return ("bool", v.upper() == "TRUE")
        if k == "ref":
            return ("ref", v)
        if k == "func":
            args = []
            if self.peek()[1] != ")":
                while True:
                    args.append(self.compare())
                    if self.peek()[1] in (",", ";"):
                        self.take()
                        continue
                    break
            self.expect(")")
            return ("call", v.upper(), args)
        if v == "(":
            n = self.compare()
            self.expect(")")
            return n
        raise FormulaError("#ERROR!", v or "end")


def parse(formula: str):
    f = formula.strip()
    if f.startswith("="):
        f = f[1:]
    if not f:
        raise FormulaError("#ERROR!", "empty")
    if len(f) > 2000:
        raise FormulaError("#ERROR!", "too long")
    return _Parser(tokens(f)).parse()


# ---------- working it out ----------

def is_formula(v) -> bool:
    return isinstance(v, str) and v.startswith("=") and len(v) > 1


def to_number(v):
    """A cell's value as a number (Excel: empty = 0, TRUE = 1, text that is a number stays text → #VALUE!)."""
    if v is None:
        return Fraction(0)
    if isinstance(v, bool):
        return Fraction(int(v))
    if isinstance(v, Fraction):
        return v
    if isinstance(v, (int, float)):
        return Fraction(str(v))
    if isinstance(v, str):
        n = text_number(v)
        if n is None:
            raise FormulaError("#VALUE!", v[:20])
        return n
    raise FormulaError("#VALUE!", str(v)[:20])


_NUMTEXT = re.compile(r"\s*([-+]?)\s*(\d{1,3}(?:,\d{3})+|\d+)(\.\d+)?\s*(%?)\s*")


def text_number(v: str):
    """Text Excel turns into a number in a sum: "1200", "1,200.50", "-3", "10%", "12.5 %". Else None."""
    m = _NUMTEXT.fullmatch(v)
    if not m:
        return None
    x = Fraction(m.group(2).replace(",", "") + (m.group(3) or ""))
    if m.group(1) == "-":
        x = -x
    return x / 100 if m.group(4) else x


def excel_round(x: Fraction, digits: int, how: str = "half") -> Fraction:
    q = Fraction(10) ** digits
    y = x * q
    sign = -1 if y < 0 else 1
    a = abs(y)
    whole = a.numerator // a.denominator
    rest = a - whole
    if how == "half":
        n = whole + (1 if rest >= Fraction(1, 2) else 0)
    elif how == "up":
        n = whole + (1 if rest > 0 else 0)
    else:
        n = whole
    return sign * Fraction(n) / q


class Book:
    """Cells of one file: {sheet: {(row, col): value or "=formula"}}. Sheet names match without case."""

    def __init__(self, sheets: dict[str, dict[tuple[int, int], object]]):
        self.sheets = sheets
        self.names = {k.lower(): k for k in sheets}
        self.cache: dict[tuple[str, int, int], object] = {}
        self.busy: set[tuple[str, int, int]] = set()

    def sheet(self, name: str) -> str:
        n = name.strip()
        if n.startswith("'") and n.endswith("'"):
            n = n[1:-1].replace("''", "'")
        k = self.names.get(n.lower())
        if k is None:
            raise FormulaError("#REF!", name)
        return k

    def value(self, sheet: str, row: int, col: int, depth: int = 0):
        key = (sheet, row, col)
        if key in self.cache:
            v = self.cache[key]
            if isinstance(v, FormulaError):
                raise v
            return v
        raw = self.sheets[sheet].get((row, col))
        if not is_formula(raw):
            if isinstance(raw, (int, float)) and not isinstance(raw, bool):
                return Fraction(str(raw))
            return raw
        if key in self.busy:
            raise FormulaError("#CIRCULAR!", cell_name(row, col))
        if depth > MAX_DEPTH:
            raise FormulaError("#DEPTH!", cell_name(row, col))
        self.busy.add(key)
        try:
            v = self.eval(parse(raw), sheet, depth + 1)
            if isinstance(v, list):
                raise FormulaError("#VALUE!", "range")
            self.cache[key] = v
            return v
        except FormulaError as e:
            self.cache[key] = e
            raise
        finally:
            self.busy.discard(key)

    def ref(self, text: str, here: str, depth: int):
        sheet = here
        if "!" in text:
            s, text = text.rsplit("!", 1)
            sheet = self.sheet(s)
        if ":" in text:
            a, b = text.split(":")
            (r1, c1), (r2, c2) = parse_cell(a), parse_cell(b)
            r1, r2 = sorted((r1, r2))
            c1, c2 = sorted((c1, c2))
            if (r2 - r1 + 1) * (c2 - c1 + 1) > MAX_RANGE:
                raise FormulaError("#REF!", "range too big")
            return [self.value(sheet, r, c, depth) for r in range(r1, r2 + 1) for c in range(c1, c2 + 1)]
        r, c = parse_cell(text)
        return self.value(sheet, r, c, depth)

    def eval(self, n, here: str, depth: int):
        k = n[0]
        if k in ("num", "str", "bool"):
            return n[1]
        if k == "ref":
            return self.ref(n[1], here, depth)
        if k == "neg":
            return -to_number(self.one(n[1], here, depth))
        if k == "bin":
            op = n[1]
            a, b = self.one(n[2], here, depth), self.one(n[3], here, depth)
            if op == "&":
                return text(a) + text(b)
            if op in ("=", "<>", "<", ">", "<=", ">="):
                x, y = (a, b) if isinstance(a, str) and isinstance(b, str) else (to_number(a), to_number(b))
                if isinstance(x, str):
                    x, y = x.lower(), y.lower()
                return {"=": x == y, "<>": x != y, "<": x < y, ">": x > y, "<=": x <= y, ">=": x >= y}[op]
            x, y = to_number(a), to_number(b)
            if op == "+":
                return x + y
            if op == "-":
                return x - y
            if op == "*":
                return x * y
            if op == "/":
                if y == 0:
                    raise FormulaError("#DIV/0!")
                return x / y
            if op == "^":
                if y.denominator != 1 or abs(y) > 64:
                    v = float(x) ** float(y)
                    if isinstance(v, complex):
                        raise FormulaError("#NUM!")
                    return Fraction(v)
                if x == 0 and y < 0:
                    raise FormulaError("#DIV/0!")
                return x ** int(y)
        if k == "call":
            return self.call(n[1], n[2], here, depth)
        raise FormulaError("#ERROR!", k)

    def one(self, n, here, depth):
        v = self.eval(n, here, depth)
        if isinstance(v, list):
            if len(v) != 1:
                raise FormulaError("#VALUE!", "range")
            return v[0]
        return v

    def flat(self, args, here, depth, numbers_only_from_ranges=True):
        """Excel's SUM rule: numbers written in the formula count; in ranges only number cells count."""
        out = []
        for a in args:
            v = self.eval(a, here, depth)
            if isinstance(v, list):
                out += [x for x in v if isinstance(x, Fraction)] if numbers_only_from_ranges else v
            else:
                out.append(to_number(v))
        return out

    def call(self, name, args, here, depth):
        f = FUNCS.get(name)
        if f is None:
            raise FormulaError("#UNCHECKED", name)
        return f(self, args, here, depth)


def text(v) -> str:
    if v is None:
        return ""
    if isinstance(v, bool):
        return "TRUE" if v else "FALSE"
    if isinstance(v, Fraction):
        return show(v)
    return str(v)


def show(v) -> str:
    """A value as Excel would print it in General format (up to 10 decimals, no trailing zeros)."""
    if isinstance(v, Fraction):
        if v.denominator == 1:
            return str(v.numerator)
        s = f"{float(excel_round(v, 10)):.10f}".rstrip("0").rstrip(".")
        return s
    return text(v)


def _need(args, lo, hi=None):
    if len(args) < lo or (hi is not None and len(args) > hi):
        raise FormulaError("#N/A", "arguments")


def _round(how):
    def f(b, a, h, d):
        _need(a, 1, 2)
        x = to_number(b.one(a[0], h, d))
        n = int(to_number(b.one(a[1], h, d))) if len(a) > 1 else 0
        return excel_round(x, n, how)
    return f


def _if(b, a, h, d):
    _need(a, 2, 3)
    c = b.one(a[0], h, d)
    yes = c if isinstance(c, bool) else to_number(c) != 0
    if yes:
        return b.one(a[1], h, d)
    return b.one(a[2], h, d) if len(a) > 2 else False


def _iferror(b, a, h, d):
    _need(a, 2, 2)
    try:
        return b.one(a[0], h, d)
    except FormulaError as e:
        if e.code == "#UNCHECKED":
            raise
        return b.one(a[1], h, d)


def _avg(b, a, h, d):
    v = b.flat(a, h, d)
    if not v:
        raise FormulaError("#DIV/0!")
    return sum(v, Fraction(0)) / len(v)


def _minmax(pick):
    def f(b, a, h, d):
        v = b.flat(a, h, d)
        return pick(v) if v else Fraction(0)
    return f


def _product(b, a, h, d):
    p = Fraction(1)
    for x in b.flat(a, h, d):
        p *= x
    return p


def _sumproduct(b, a, h, d):
    lists = [b.eval(x, h, d) for x in a]
    lists = [x if isinstance(x, list) else [x] for x in lists]
    if len({len(x) for x in lists}) != 1:
        raise FormulaError("#VALUE!", "sizes")
    total = Fraction(0)
    for row in zip(*lists):
        p = Fraction(1)
        for x in row:
            p *= x if isinstance(x, Fraction) else Fraction(0)
        total += p
    return total


def _count(b, a, h, d):
    n = 0
    for x in a:
        v = b.eval(x, h, d)
        for y in v if isinstance(v, list) else [v]:
            n += isinstance(y, Fraction)
    return Fraction(n)


def _counta(b, a, h, d):
    n = 0
    for x in a:
        v = b.eval(x, h, d)
        for y in v if isinstance(v, list) else [v]:
            n += y is not None and y != ""
    return Fraction(n)


def _logic(kind):
    def f(b, a, h, d):
        vals = []
        for x in a:
            v = b.eval(x, h, d)
            for y in v if isinstance(v, list) else [v]:
                vals.append(y if isinstance(y, bool) else to_number(y) != 0)
        if kind == "not":
            _need(a, 1, 1)
            return not vals[0]
        return all(vals) if kind == "and" else any(vals)
    return f


def _mod(b, a, h, d):
    _need(a, 2, 2)
    x, y = to_number(b.one(a[0], h, d)), to_number(b.one(a[1], h, d))
    if y == 0:
        raise FormulaError("#DIV/0!")
    return x - y * Fraction((x / y).__floor__())


def _sqrt(b, a, h, d):
    _need(a, 1, 1)
    x = to_number(b.one(a[0], h, d))
    if x < 0:
        raise FormulaError("#NUM!")
    r = Fraction(float(x) ** 0.5)
    return r


FUNCS = {
    "SUM": lambda b, a, h, d: sum(b.flat(a, h, d), Fraction(0)),
    "AVERAGE": _avg,
    "MIN": _minmax(min), "MAX": _minmax(max),
    "COUNT": _count, "COUNTA": _counta,
    "ROUND": _round("half"), "ROUNDUP": _round("up"), "ROUNDDOWN": _round("down"),
    "ABS": lambda b, a, h, d: abs(to_number(b.one(a[0], h, d))),
    "INT": lambda b, a, h, d: Fraction(to_number(b.one(a[0], h, d)).__floor__()),
    "MOD": _mod, "SQRT": _sqrt,
    "POWER": lambda b, a, h, d: b.eval(("bin", "^", a[0], a[1]), h, d),
    "PRODUCT": _product, "SUMPRODUCT": _sumproduct,
    "IF": _if, "IFERROR": _iferror,
    "AND": _logic("and"), "OR": _logic("or"), "NOT": _logic("not"),
    "CONCAT": lambda b, a, h, d: "".join(text(b.one(x, h, d)) for x in a),
    "CONCATENATE": lambda b, a, h, d: "".join(text(b.one(x, h, d)) for x in a),
}


def check_all(book: Book, limit: int = 5000) -> tuple[list[dict], list[dict]]:
    """Every formula in the book: (worked out [{sheet, cell, formula, value}], failed [{…, why}])."""
    ok, bad = [], []
    for sheet, cells in book.sheets.items():
        for (r, c), raw in sorted(cells.items()):
            if not is_formula(raw):
                continue
            if len(ok) + len(bad) >= limit:
                bad.append({"sheet": sheet, "cell": cell_name(r, c), "formula": raw, "why": "too many formulas"})
                continue
            try:
                v = book.value(sheet, r, c)
                ok.append({"sheet": sheet, "cell": cell_name(r, c), "formula": raw, "value": v})
            except FormulaError as e:
                bad.append({"sheet": sheet, "cell": cell_name(r, c), "formula": raw, "why": e.code + (f" {e.detail}" if e.detail else "")})
            except (RecursionError, OverflowError, ValueError, ZeroDivisionError) as e:
                bad.append({"sheet": sheet, "cell": cell_name(r, c), "formula": raw, "why": "#NUM! " + type(e).__name__})
    return ok, bad
