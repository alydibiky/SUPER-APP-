"""calc.py against a separate simple model: 10,000 generated questions (units, dates, money) + HARD mode.

Questions are composed from random parts: a kind (unit conversion, N working days, N weeks/months/days, working
days between two dates, crane age, VAT on a net amount, net from a gross amount, a sum), a phrasing (English,
Egyptian Arabic, formal Arabic, mixed), a number form (digits, thousands commas, Eastern digits, Arabic decimal mark,
words in English or Arabic), a unit name or date form. HARD mode adds extra spaces, line breaks, invisible direction
marks, tashkeel, Arabic letter variants (أ/ا, ة/ه), CAPITALS, emoji, '؟' — or cuts the end off (then the only right
answer is "unknown": the helper must not guess).
The model below derives every unit from its definition (lb, g, ft, 231 in³ …), walks dates day by day and does
VAT in whole piasters with integers, so it shares no code with calc.py except the holiday list (the app's one list).
  python3 -I test_calc.py <seed> <n> [hard_share]      (unittest: 2,500 sample + broken versions caught)
"""
from __future__ import annotations

import calendar
import importlib
import json
import os
import random
import sys
import unittest
from datetime import date, timedelta
from decimal import Decimal
from fractions import Fraction as F

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import calc as C  # noqa: E402

with open(os.path.join(HERE, "..", "automation", "egypt_holidays_2026_2032.json"), encoding="utf-8") as f:
    HOL = {date.fromisoformat(d) for ds in json.load(f).values() for d in ds}
TODAY = date(2026, 12, 9)

# ---------------------------------------------------------------- the model: units from their definitions
LB = F("0.45359237")          # kg (international pound, 1959)
GRAV = F("9.80665")           # m/s² (CGPM 1901)
FT = F("0.3048")              # m (international foot)
IN = FT / 12
LBF = LB * GRAV
SI = {"kg": ("M", F(1)), "t": ("M", F(1000)), "kN": ("F", F(1000)), "mm": ("L", F(1, 1000)), "cm": ("L", F(1, 100)),
      "m": ("L", F(1)), "in": ("L", IN), "ft": ("L", FT), "bar": ("P", F(10**5)), "kPa": ("P", F(1000)),
      "psi": ("P", LBF / IN**2), "kW": ("W", F(1000)), "hp": ("W", 33000 * FT * LBF / 60),
      "PS": ("W", 75 * GRAV), "L": ("V", F(1, 1000)), "gal": ("V", 231 * IN**3), "imp gal": ("V", F("4.54609") / 1000),
      "m3": ("V", F(1))}
NAMES = {  # how people write them (the test's own list)
    "kg": ["kg", "KG", "kilo", "kilograms", "كيلو", "كجم", "كيلوجرام"],
    "t": ["t", "ton", "tons", "tonnes", "طن"],
    "kN": ["kN", "KN", "kilonewton", "kilo newton", "كيلو نيوتن"],
    "mm": ["mm", "مم", "millimeters"], "cm": ["cm", "سم", "centimetres"],
    "m": ["m", "meters", "metre", "متر"], "in": ["in", "inches", "بوصة", "انش"], "ft": ["ft", "feet", "foot", "قدم"],
    "bar": ["bar", "بار"], "kPa": ["kPa"], "psi": ["psi", "PSI"],
    "kW": ["kW", "KW", "kilowatt", "كيلووات"], "hp": ["hp", "HP", "horsepower", "حصان"], "PS": ["PS", "metric hp"],
    "L": ["L", "liters", "litres", "لتر"], "gal": ["gal", "gallons", "جالون"], "imp gal": ["imperial gallons"],
    "m3": ["m3", "cubic meters", "متر مكعب"],
}
UNIT_T = [  # (lang, template)
    ("en", "convert {n} {a} to {b}"), ("en", "{n} {a} in {b}"), ("en", "how many {b} in {n} {a}"),
    ("en", "{n} {a} = ? {b}"), ("en", "what is {n} {a} in {b}?"), ("en", "{n}{a} to {b} please"),
    ("ar", "حول {n} {a} الى {b}"), ("ar", "كام {b} في {n} {a}"), ("ar", "{n} {a} يعني كام {b}"),
    ("ar", "عايز اعرف {n} {a} كام {b}"), ("ar", "تحويل {n} {a} إلى {b}"), ("mix", "convert {n} {a} لـ {b}"),
]
WORDS = [(1, "one", "واحد"), (2, "two", "اتنين"), (3, "three", "تلاتة"), (5, "five", "خمسة"), (8, "eight", "ثمانية"),
         (10, "ten", "عشرة"), (12, "twelve", "اتناشر"), (20, "twenty", "عشرين"), (25, "twenty-five", "خمسة وعشرين"),
         (40, "forty", "اربعين"), (100, "one hundred", "مية"), (200, "two hundred", "ميتين"),
         (1000, "one thousand", "الف"), (350, "three hundred and fifty", None)]
EAST = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")
NUMFORMS = ["int", "dec", "thousands", "east", "east_dec", "word"]


def num_text(rng, form, lang, small=False):
    """-> (text, exact value)"""
    if form == "word":
        w = rng.choice([x for x in WORDS if (x[2] if lang == "ar" else True)])
        return (w[2] if lang == "ar" else w[1]), F(w[0])
    if form in ("int", "east"):
        v = rng.randint(1, 60 if small else 5000)
        s = str(v)
    elif form in ("dec", "east_dec"):
        v = F(rng.randint(1, 99999), 100)
        s = f"{Decimal(v.numerator) / Decimal(v.denominator):f}"
    else:  # thousands
        v = F(rng.randint(1000, 9_999_999), rng.choice([1, 1, 100]))
        s = f"{Decimal(v.numerator) / Decimal(v.denominator):,f}"
    if form.startswith("east"):
        s = s.translate(EAST).replace(".", "٫").replace(",", "٬")
    return s, v


def m_convert(v, a, b):
    (d1, s1), (d2, s2) = SI[a], SI[b]
    x = v * s1
    if d1 != d2:
        x = x * GRAV if d1 == "M" else x / GRAV
    return x / s2


# ---------------------------------------------------------------- the model: dates by walking
def m_working(d):
    return d.weekday() not in (4, 5) and d not in HOL


def m_add_working(d, n):
    step = 1 if n > 0 else -1
    while n:
        d += timedelta(days=step)
        if m_working(d):
            n -= step
    return d


def m_add(d, n, unit):
    if unit == "days":
        return d + timedelta(days=n)
    if unit == "weeks":
        return d + timedelta(days=7 * n)
    mm = d.year * 12 + d.month - 1 + (n if unit == "months" else 12 * n)
    y, m = divmod(mm, 12)
    return date(y, m + 1, min(d.day, calendar.monthrange(y, m + 1)[1]))


MON_EN = ["Jan", "Feb", "March", "April", "May", "June", "July", "Aug", "September", "Oct", "Nov", "December"]
MON_AR = ["يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس", "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر"]
DATEFORMS = ["iso", "dmy", "dmy_dash", "d_mon_y", "mon_d_y", "ar_month", "east_dmy", "today"]


def date_text(rng, d, form, lang):
    if form == "today":
        return ("النهارده" if lang == "ar" else "today"), TODAY
    if form == "iso":
        return d.isoformat(), d
    if form == "dmy":
        return f"{d.day}/{d.month}/{d.year}", d
    if form == "dmy_dash":
        return f"{d.day:02d}-{d.month:02d}-{d.year}", d
    if form == "d_mon_y":
        return f"{d.day} {MON_EN[d.month - 1]} {d.year}", d
    if form == "mon_d_y":
        return f"{MON_EN[d.month - 1]} {d.day}, {d.year}", d
    if form == "ar_month":
        return f"{d.day} {MON_AR[d.month - 1]} {d.year}".translate(EAST if rng.random() < .5 else {}), d
    return f"{d.day}/{d.month}/{d.year}".translate(EAST), d


WD_T = [("en", "{n} working days from {d}", 1), ("en", "what date is {n} business days after {d}", 1),
        ("en", "{n} working days before {d}", -1), ("ar", "بعد {n} أيام عمل من {d}", 1),
        ("ar", "{n} يوم عمل من {d} يبقى امتى", 1), ("ar", "قبل {d} ب {n} ايام عمل", -1),
        ("mix", "deadline: {n} أيام عمل from {d}", 1)]
PER_T = [("en", "{n} {u} from {d}", 1), ("en", "what is the date {n} {u} after {d}?", 1), ("en", "{n} {u} before {d}", -1),
         ("ar", "بعد {n} {u} من {d}", 1), ("ar", "قبل {d} ب {n} {u}", -1), ("ar", "التسليم {n} {u} من {d}", 1)]
PER_U = {"days": (["days"], ["أيام", "يوم"]), "weeks": (["weeks"], ["أسابيع", "اسبوع"]),
         "months": (["months"], ["شهور", "أشهر"]), "years": (["years"], ["سنين", "سنوات"])}
BET_T = [("en", "working days between {d} and {e}"), ("en", "how many working days from {d} to {e}?"),
         ("ar", "كام يوم عمل من {d} لحد {e}"), ("ar", "عدد أيام العمل بين {d} و {e}")]
AGE_T = [("en", "how old is a {y} crane"), ("en", "crane made in {y}, age?"), ("ar", "عمر ونش موديل {y}"),
         ("ar", "الونش صنع {y} عمره كام سنة"), ("mix", "Liebherr LTM model {y} عمره كام")]

# ---------------------------------------------------------------- the model: money in whole piasters
VAT_T = [("en", "VAT on {m}"), ("en", "{m} + VAT"), ("en", "add 14% VAT to {m}"), ("ar", "ضريبة القيمة المضافة على {m}"),
         ("ar", "ضريبة ١٤٪ على {m}"), ("ar", "{m} كام بعد الضريبة"), ("mix", "السعر {m} + VAT")]
GROSS_T = [("en", "{m} including VAT"), ("en", "the price is {m} incl. VAT, what's the net"),
           ("ar", "السعر {m} شامل الضريبة كام من غير الضريبة"), ("ar", "{m} شامل ضريبة القيمة المضافة"),
           ("mix", "{m} gross شامل VAT")]
SUM_T = [("en", "{a} × {b} + {c}"), ("en", "total = {a} * {b} + {c}"), ("ar", "اجمالي {a} × {b} + {c} جنيه"),
         ("en", "{a} - {p}%"), ("ar", "{a} خصم {p}%")]
MONEY_DRESS = ["{x}", "{x} EGP", "EGP {x}", "{x} جنيه", "{x} ج.م", "{x} LE"]


def pi_round(v: F) -> int:  # half-up to whole piasters, v >= 0
    p = v * 100
    return int((2 * p.numerator + p.denominator) // (2 * p.denominator))


def m_vat(net_p):
    return net_p, (net_p * 14 + 50) // 100


def m_from_gross(g_p):
    n = (g_p * 200 + 114) // 228
    return n, g_p - n


# ---------------------------------------------------------------- HARD mode
TASH = "َُِّ"
MARKS = ["‏", "‎", "​", "⁦", "ـ"]
EMOJI = [" 🙏", " 🏗️", " ✅", " 😅"]


def harden(rng, s):
    out = []
    for w in s.split(" "):
        r = rng.random()
        if any("؀" <= ch <= "ۿ" for ch in w) and not any(ch.isdigit() for ch in w):
            if r < .25:
                w = w.replace("ا", "أ", 1) if "ا" in w[1:] else w.replace("أ", "ا")
            elif r < .45:
                w = w.replace("ة", "ه").replace("ى", "ي")
            elif r < .6 and len(w) > 2:
                w = w[:2] + rng.choice(TASH) + w[2:]
        elif w.isascii() and w.isalpha() and r < .2:
            w = w.upper()
        out.append(w)
    sep = [rng.choice(["  ", " \n", " " + rng.choice(MARKS), "   ", " "]) for _ in out]
    s = "".join(w + sep[i] for i, w in enumerate(out)).strip()
    if rng.random() < .3:
        s = rng.choice(MARKS) + s
    if rng.random() < .3:
        s += rng.choice(EMOJI)
    if rng.random() < .2:
        s += " ؟"
    return s


# ---------------------------------------------------------------- one case
KINDS = ["units", "workdays", "period", "between", "age", "vat", "gross", "sum"]


def make(rng, hard_share):
    kind = rng.choice(KINDS)
    hard = rng.random() < hard_share
    cut = hard and rng.random() < .12
    if kind == "units":
        dim = rng.choice(["M", "F", "L", "P", "W", "V"])
        pool = [u for u, (d, _) in SI.items() if d == dim or (dim == "F" and d == "M")]
        a, b = rng.sample(pool, 2)
        if SI[a][0] == SI[b][0] == "M" and dim == "F":
            b = "kN"
        lang, t = rng.choice(UNIT_T)
        ti = UNIT_T.index((lang, t))
        form = rng.choice(NUMFORMS)
        n, v = num_text(rng, form, lang)
        an, bn = rng.choice(NAMES[a]), rng.choice(NAMES[b])
        if "{n}{a}" in t and (not an.isascii() or form == "word"):  # nobody glues "five" to "kg"
            t, ti = UNIT_T[0][1], 0
        text = t.format(n=n, a=an, b=bn if not cut else "\x00")
        exp = ("units", m_convert(v, a, b)) if not cut else ("unknown", None)
        shape = (kind, ti, form)
    elif kind in ("workdays", "period"):
        T = WD_T if kind == "workdays" else PER_T
        lang, t, sign = rng.choice(T)
        ti = T.index((lang, t, sign))
        form = rng.choice(["int", "east", "word"])
        n, v = num_text(rng, form, lang, small=True)
        if form == "word" and v.denominator != 1:
            n, v = "3", F(3)
        dform = rng.choice(DATEFORMS)
        d0 = date(2026, 1, 1) + timedelta(days=rng.randint(0, 6 * 365))
        dt, d0 = date_text(rng, d0, dform, lang)
        if kind == "workdays":
            exp_d = m_add_working(d0, sign * int(v))
            text = t.format(n=n, d=dt if not cut else "\x00")
        else:
            unit = rng.choice(list(PER_U))
            un = rng.choice(PER_U[unit][0 if lang == "en" else 1])
            if lang == "ar" and int(v) > 10 and un in ("أيام", "أسابيع", "شهور", "أشهر", "سنين", "سنوات"):
                un = {"أيام": "يوم", "أسابيع": "اسبوع", "شهور": "شهر", "أشهر": "شهر"}.get(un, "سنة")
            exp_d = m_add(d0, sign * int(v), unit)
            text = t.format(n=n, u=un, d=dt if not cut else "\x00")
        exp = ("date", exp_d) if not cut else ("unknown", None)
        shape = (kind, ti, form, dform)
    elif kind == "between":
        lang, t = rng.choice(BET_T)
        ti = BET_T.index((lang, t))
        a = date(2026, 1, 1) + timedelta(days=rng.randint(0, 6 * 365))
        b = a + timedelta(days=rng.randint(0, 120))
        fa, fb = rng.choice(DATEFORMS[:-1]), rng.choice(DATEFORMS[:-1])
        if rng.random() < .3:
            a, b = b, a
        ta, _ = date_text(rng, a, fa, lang)
        tb, _ = date_text(rng, b, fb, lang)
        lo, hi = min(a, b), max(a, b)
        exp = ("working_days_between", sum(m_working(lo + timedelta(days=i)) for i in range((hi - lo).days + 1)))
        text = t.format(d=ta, e=tb if not cut else "\x00")
        if cut:
            exp = ("unknown", None)
        shape = (kind, ti, fa)
    elif kind == "age":
        lang, t = rng.choice(AGE_T)
        ti = AGE_T.index((lang, t))
        y = rng.randint(1970, 2026)
        east = rng.random() < .4
        ys = str(y).translate(EAST) if east else str(y)
        text = t.format(y=ys if not cut else "\x00")
        exp = ("age", TODAY.year - y) if not cut else ("unknown", None)
        shape = (kind, ti, east)
    elif kind in ("vat", "gross"):
        T = VAT_T if kind == "vat" else GROSS_T
        lang, t = rng.choice(T)
        ti = T.index((lang, t))
        form = rng.choice(["int", "dec", "thousands", "east", "east_dec"])
        x, v = num_text(rng, form, lang)
        v = F(pi_round(v), 100)
        if v < 100:
            v += 100
        x = f"{Decimal(v.numerator) / Decimal(v.denominator):{',' if form == 'thousands' else ''}f}"
        if form.startswith("east"):
            x = x.translate(EAST).replace(".", "٫").replace(",", "٬")
        dress = rng.choice(MONEY_DRESS)
        m = dress.format(x=x)
        p = pi_round(v)
        if kind == "vat":
            net, vat_ = m_vat(p)
            exp = ("vat", (net, vat_, net + vat_))
        else:
            net, vat_ = m_from_gross(p)
            exp = ("vat_from_gross", (net, vat_, p))
        text = t.format(m=m if not cut else "\x00")
        if cut:
            exp = ("unknown", None)
        shape = (kind, ti, form, MONEY_DRESS.index(dress))
    else:  # sum
        lang, t = rng.choice(SUM_T)
        ti = SUM_T.index((lang, t))
        east = rng.random() < .4
        a = F(rng.randint(100, 999_999), 100)
        b, c, pc = rng.randint(1, 40), F(rng.randint(0, 99_999), 100), rng.choice([5, 10, 12.5, 15, 20])
        pc = F(str(pc))

        def fmt(z):
            s = f"{Decimal(z.numerator) / Decimal(z.denominator):,f}"
            return s.translate(EAST).replace(".", "٫").replace(",", "٬") if east else s
        if "{p}" in t:
            exp_v = a * (1 - pc / 100)
            text = t.format(a=fmt(a), p=fmt(pc) if not cut else "\x00")
        else:
            exp_v = a * b + c
            text = t.format(a=fmt(a), b=fmt(F(b)), c=fmt(c) if not cut else "\x00")
        exp = ("sum", exp_v) if not cut else ("unknown", None)
        if cut and "{p}" in t:  # "1500 -" or "1500 خصم %" — nothing to compute
            exp = ("unknown", None)
        shape = (kind, ti, east)
    if cut:
        text = text.split("\x00")[0].rstrip()
    if hard:
        text = harden(rng, text)
    return text, exp, shape + (hard, cut)


def possible_shapes():
    n = 0
    n += len(UNIT_T) * len(NUMFORMS)
    n += len(WD_T) * 3 * len(DATEFORMS) + len(PER_T) * 3 * len(DATEFORMS)
    n += len(BET_T) * (len(DATEFORMS) - 1) + len(AGE_T) * 2
    n += (len(VAT_T) + len(GROSS_T)) * 5 * len(MONEY_DRESS) + len(SUM_T) * 2
    return n * 2  # easy / hard


def check(text, exp):
    r = C.ask(text, TODAY)
    kind, want = exp
    if kind == "unknown":
        return None if r["kind"] == "unknown" else f"guessed {r['kind']}: {r['answer']}"
    if r["kind"] != kind:
        return f"kind {r['kind']} != {kind} ({r.get('answer')})"
    got = r["value"]
    if kind == "units":
        ok = got == want and C.show(want) in r["answer"].replace(" ", " ")
    elif kind in ("vat", "vat_from_gross"):
        ok = (got["net"] * 100, got["vat"] * 100, got["gross"] * 100) == tuple(Decimal(x) for x in want)
    elif kind == "sum":
        ok = F(got) == want
    else:
        ok = got == want
    return None if ok else f"got {got!r}, want {want!r}"


def run(seed, n, hard_share=0.4):
    rng = random.Random(seed)
    bad, shapes = [], set()
    for i in range(n):
        text, exp, shape = make(rng, hard_share)
        shapes.add(shape[:-1])
        why = check(text, exp)
        if why:
            bad.append(f"#{i} {text!r}: {why}")
    return bad, shapes


def door_cases(n, seed=777):
    rng = random.Random(seed)
    return [(make(rng, 0.4)[0], TODAY) for _ in range(n)]


def known():
    """Hand-checked answers -> list of mismatches (also used to catch the broken versions)."""
    out = []
    pairs = [(C.convert(1, "psi", "kPa"), LBF / IN**2 / 1000), (C.vat("12,500")["gross"], Decimal("14250.00")),
             (C.vat("0.75")["vat"], Decimal("0.11")),  # 0.105 -> half-up 0.11 (half-even would say 0.10)
             (C.from_gross("100")["net"], Decimal("87.72")),
             (C.add_working_days(date(2026, 12, 9), 10), date(2026, 12, 23)),
             (C.add_working_days(date(2026, 3, 19), 1), date(2026, 3, 23)),  # Eid al-Fitr 20-22 Mar + weekend
             (C.crane_age(2008, TODAY), 18), (C.ask("hello there", TODAY)["kind"], "unknown")]
    for i, (got, want) in enumerate(pairs):
        if got != want:
            out.append(f"known #{i}: {got!r} != {want!r}")
    return out


class CalcTest(unittest.TestCase):
    def test_generated_2500(self):
        bad, shapes = run(20261209, int(os.environ.get("CALC_N", 2500)))
        self.assertEqual(bad[:10], [])
        self.assertGreaterEqual(len(shapes) / possible_shapes(), 0.6)

    def test_floats_are_refused(self):
        with self.assertRaises(TypeError):
            C.vat(1234.5)
        with self.assertRaises(TypeError):
            C.convert(1.5, "t", "kg")

    def test_known_answers(self):
        self.assertEqual(known(), [])
        self.assertEqual(C.show(C.convert(1, "psi", "kPa")), "6.8948")
        with self.assertRaises(ValueError):
            C.crane_age(2027, TODAY)

    def test_the_app_door(self):
        """The program the app starts (one JSON line in, one out), run as the app runs it (-X utf8 -I)."""
        import json
        import subprocess
        import sys
        lines = [{"text": "5 t in kg"}, {"text": "VAT on 12,500 EGP"}, {"text": "١٠ أيام عمل بعد 2026-12-09", "today": "2026-12-10"},
                 {"text": "hello"}, {"text": ""}, {"text": "5 t in kg", "today": "not a date"}, "not json", {"text": "x" * 3000}]
        inp = "\n".join(x if isinstance(x, str) else json.dumps(x, ensure_ascii=False) for x in lines) + "\n"
        p = subprocess.run([sys.executable, "-X", "utf8", "-I", os.path.join(os.path.dirname(os.path.abspath(__file__)), "calc.py")],
                           input=inp, capture_output=True, text=True, encoding="utf-8", timeout=60)
        out = [json.loads(x) for x in p.stdout.strip().split("\n")]
        self.assertEqual(len(out), len(lines))
        self.assertEqual((out[0]["ok"], out[0]["value"]), (True, "5000"))
        self.assertEqual(out[1]["value"], {"net": "12500.00", "vat": "1750.00", "gross": "14250.00"})
        self.assertEqual((out[2]["ok"], out[2]["value"]), (True, "2026-12-23"))
        self.assertEqual([o.get("refused") for o in out[3:]], ["unknown", "bad_request", "bad_request", "bad_request", "bad_request"])

    def test_door_answers_match_ask_2500(self):
        """Every generated question gives through the door exactly what ask() gives (nothing lost or changed)."""
        import json
        for text, today in door_cases(2500):
            r, d = C.ask(text, today), C.run({"text": text, "today": today.isoformat()})
            json.dumps(d)  # always plain JSON
            if not text.strip():  # the door refuses empty text before asking (said openly: both refuse)
                self.assertEqual(d["refused"], "bad_request", text)
            elif r["kind"] == "unknown":
                self.assertEqual(d["refused"], "unknown", text)
            else:
                self.assertEqual((d["ok"], d["answer"], d["kind"]), (True, r["answer"], r["kind"]), text)

    def test_broken_versions_are_caught(self):
        def piasters_even(d):
            from decimal import ROUND_HALF_EVEN
            return d.quantize(Decimal("0.01"), ROUND_HALF_EVEN)

        def working_sat_sun(d, holidays=None):
            return d.isoweekday() not in (6, 7) and d not in (C.HOLIDAYS if holidays is None else holidays)

        def add_counts_start(start, n, holidays=None):
            d, left = start, abs(n)
            while True:
                if C.is_working(d, holidays):
                    left -= 1
                if left < 0:
                    return d
                d += timedelta(days=1 if n >= 0 else -1)

        breaks = {"psi rounded": ("UNITS", {**C.UNITS, "psi": ("pressure", F(6895))}),
                  "half-even VAT": ("piasters", piasters_even),
                  "Sat+Sun weekend": ("is_working", working_sat_sun),
                  "start day counted": ("add_working_days", add_counts_start),
                  "US gallon = imperial": ("UNITS", {**C.UNITS, "gal": C.UNITS["imp gal"]})}
        for name, (attr, val) in breaks.items():
            old = getattr(C, attr)
            setattr(C, attr, val)
            try:
                bad, _ = run(77, 2500)
                bad += known()
            finally:
                setattr(C, attr, old)
            self.assertTrue(bad, f"broken version '{name}' was not caught")
        importlib.reload(C)


if __name__ == "__main__":
    if len(sys.argv) >= 3:
        hs = float(sys.argv[3]) if len(sys.argv) > 3 else 0.4
        bad, shapes = run(int(sys.argv[1]), int(sys.argv[2]), hs)
        print(f"calc: {sys.argv[2]} questions, seed {sys.argv[1]}, hard {hs:.0%}: {len(bad)} wrong, "
              f"{len(shapes)}/{possible_shapes()} shapes ({len(shapes) / possible_shapes():.0%})")
        for b in bad[:40]:
            print(" ", b)
    else:
        unittest.main()
