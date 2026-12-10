"""Exact helpers the model calls (helper Task 28, CLAUDE.md "code checks money, measurements, dates").

The AI reads Ali's words and picks a tool; THIS code gives the exact number, so a sum or a date is never guessed.
Nothing here uses floats: units are Fractions, money is Decimal (a float passed in is refused).

1. Units Ali uses:  t, kg, kN, m, ft, bar, psi, kW, hp, L, gal (+ mm, cm, in, kPa, MPa, PS, m3, imp gal).
     convert(5, "t", "kg") -> Fraction(5000)
   t <-> kN crosses mass -> force: it uses standard gravity g = 9.80665 m/s2 exactly, and the result says so.
   "hp" / "حصان" is mechanical horsepower (745.699872 W); metric horsepower is "PS".
   "gal" / "جالون" is the US gallon (3.785411784 L); "imp gal" is 4.54609 L.
2. Dates, Egypt: weekend Friday + Saturday; holidays = the app's one list (app/tools/src/hijri.rs
   `egypt_holidays`, copied for Python to app/sidecar/automation/egypt_holidays_2026_2032.json and kept equal by
   app/tools/tests/holidays_for_python.rs). Outside 2026-2032 only the weekend is known, and the answer says so.
     add_working_days(date(2026,12,9), 10)  -> the 10th working day AFTER the start (the start is not counted)
     working_days_between(a, b)            -> working days from a to b, both ends counted
     add_period(date, 3, "weeks")           -> "3 weeks from ..."; months keep the day or use the month's last day
     crane_age(2008, today)                 -> full years since the model year (refuses a future year)
3. Money in EGP: Decimal, rounded to the piaster (0.01) half-up.  VAT = 14 %.
     vat("12,500")   -> net 12500.00, vat 1750.00, gross 14250.00
     from_gross("14,250") -> net 12500.00, vat 1750.00
     money_expr("3 × 1,250.50 + 400") -> 4151.50

`ask(text, today)` reads a sentence in English, Arabic (Egyptian or formal) or both, with Western or Eastern digits,
and returns {"kind", "answer", "value", "note"}; it returns {"kind": "unknown"} rather than guess.
"""
from __future__ import annotations

import json
import os
import re
from datetime import date, timedelta
from decimal import ROUND_HALF_UP, Decimal, InvalidOperation
from fractions import Fraction as F

HERE = os.path.dirname(os.path.abspath(__file__))
HOLIDAY_FILE = os.path.join(HERE, "..", "automation", "egypt_holidays_2026_2032.json")
KNOWN_YEARS = range(2026, 2033)
VAT_RATE = Decimal("0.14")
CENT = Decimal("0.01")

# ---------------------------------------------------------------- text cleaning (one place)
_INVIS = re.compile("[­​-‏‪-‮⁦-⁩﻿ـ]")
_DIGITS = str.maketrans("٠١٢٣٤٥٦٧٨٩۰۱۲۳۴۵۶۷۸۹", "01234567890123456789")
_LETTERS = str.maketrans("أإآٱىةؤئ", "اااايهوي")
_EMOJI = re.compile("[\U0001F000-\U0001FAFF☀-➿️]")


def clean(s: str) -> str:
    """Folded copy for matching only (the user's own words are kept by the caller)."""
    s = _INVIS.sub("", s or "")
    s = _EMOJI.sub(" ", s)
    s = re.sub("[ً-ْٰ]", "", s)  # tashkeel
    s = s.translate(_DIGITS).translate(_LETTERS)
    s = s.replace("٫", ".").replace("٬", ",").replace("×", "*").replace("÷", "/").replace("٪", "%")
    s = s.replace("−", "-").replace("–", "-")
    return " ".join(s.casefold().split())


# ---------------------------------------------------------------- numbers (digits or words)
_NUM = re.compile(r"(?<![\w.])[-+]?(?:\d{1,3}(?:,\d{3})+|\d+)(?:\.\d+)?(?![\d])")
_WORDS_EN = {"zero": 0, "one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "seven": 7, "eight": 8,
             "nine": 9, "ten": 10, "eleven": 11, "twelve": 12, "thirteen": 13, "fourteen": 14, "fifteen": 15,
             "sixteen": 16, "seventeen": 17, "eighteen": 18, "nineteen": 19, "twenty": 20, "thirty": 30,
             "forty": 40, "fifty": 50, "sixty": 60, "seventy": 70, "eighty": 80, "ninety": 90, "half": F(1, 2),
             "a": 1, "an": 1}
_WORDS_AR = {"صفر": 0, "واحد": 1, "واحده": 1, "اتنين": 2, "اثنين": 2, "اثنان": 2, "تلاته": 3, "ثلاثه": 3, "تلات": 3,
             "ثلاث": 3, "اربعه": 4, "اربع": 4, "خمسه": 5, "خمس": 5, "سته": 6, "ست": 6, "سبعه": 7, "سبع": 7,
             "تمانيه": 8, "ثمانيه": 8, "تمن": 8, "تسعه": 9, "تسع": 9, "عشره": 10, "عشر": 10, "حداشر": 11,
             "اتناشر": 12, "عشرين": 20, "عشرون": 20, "تلاتين": 30, "ثلاثين": 30, "اربعين": 40, "خمسين": 50,
             "ستين": 60, "سبعين": 70, "تمانين": 80, "ثمانين": 80, "تسعين": 90, "ميه": 100, "مائه": 100, "مايه": 100,
             "ميتين": 200, "مئتين": 200, "الف": 1000, "الفين": 2000, "نص": F(1, 2), "نصف": F(1, 2)}
_SCALE_EN = {"hundred": 100, "thousand": 1000}


def _word_number(tokens: list[str]) -> tuple[F, int] | None:
    """A number written in words at the start of `tokens` -> (value, tokens used). Small numbers only (< 1,000,000)."""
    total, cur, used, seen = F(0), F(0), 0, False
    i = 0
    while i < len(tokens):
        t = tokens[i].strip("-")
        parts = t.split("-") if "-" in t and all(p in _WORDS_EN for p in t.split("-")) else [t]
        if all(p in _WORDS_EN for p in parts) and not (t in ("a", "an") and seen):
            if t in ("a", "an") and (i + 1 >= len(tokens) or tokens[i + 1] not in _SCALE_EN):
                break
            for p in parts:
                cur += _WORDS_EN[p]
            seen, used = True, i + 1
        elif t in _SCALE_EN and seen:
            if _SCALE_EN[t] == 100:
                cur = (cur or 1) * 100
            else:
                total += (cur or 1) * 1000
                cur = F(0)
            used = i + 1
        elif t == "and" and seen:
            pass
        else:
            w = t[1:] if t.startswith("و") and t[1:] in _WORDS_AR else t
            if w in _WORDS_AR and (seen or w == t):
                v = _WORDS_AR[w]
                if v == 1000 and seen and cur:
                    total += cur * 1000
                    cur = F(0)
                else:
                    cur += v
                seen, used = True, i + 1
            else:
                break
        i += 1
    if not seen:
        return None
    return total + cur, used


def parse_number(s: str) -> F:
    """'1,234.5' / '١٬٢٣٤٫٥' / '12.5' / 'twenty-five' / 'خمسة وعشرين' -> exact Fraction. Raises ValueError."""
    c = clean(s)
    m = _NUM.search(c)
    if m and m.group(0).strip():
        return F(Decimal(m.group(0).replace(",", "")))
    w = _word_number(c.split())
    if w:
        return w[0]
    raise ValueError(f"no number in {s!r}")


# ---------------------------------------------------------------- 1. units
G = F("9.80665")  # standard gravity, exact by definition (m/s2)
LBF = F("4.4482216152605")  # pound-force in N, exact by definition
INCH = F("0.0254")
# unit -> (dimension, size in SI: kg, N, m, Pa, W, m3)
UNITS: dict[str, tuple[str, F]] = {
    "kg": ("mass", F(1)), "t": ("mass", F(1000)),
    "kN": ("force", F(1000)), "N": ("force", F(1)),
    "mm": ("length", F(1, 1000)), "cm": ("length", F(1, 100)), "m": ("length", F(1)),
    "in": ("length", INCH), "ft": ("length", INCH * 12),
    "bar": ("pressure", F(100000)), "kPa": ("pressure", F(1000)), "MPa": ("pressure", F(10**6)),
    "psi": ("pressure", LBF / (INCH * INCH)),
    "kW": ("power", F(1000)), "hp": ("power", 550 * INCH * 12 * LBF), "PS": ("power", F("735.49875")),
    "L": ("volume", F(1, 1000)), "m3": ("volume", F(1)), "gal": ("volume", F("3.785411784") / 1000),
    "imp gal": ("volume", F("4.54609") / 1000),
}
_ALIASES = {
    "kg": ["kg", "kgs", "kilo", "kilos", "kilogram", "kilograms", "kilogramme", "كيلو", "كيلوجرام", "كيلوغرام",
           "كجم", "كغ", "كيلو جرام"],
    "t": ["t", "ton", "tons", "tonne", "tonnes", "metric ton", "metric tons", "طن", "اطنان", "طنان"],
    "kN": ["kn", "kilonewton", "kilonewtons", "kilo newton", "kilo newtons", "كيلو نيوتن", "كيلونيوتن", "ك.ن"],
    "N": ["newton", "newtons", "نيوتن"],
    "mm": ["mm", "millimeter", "millimeters", "millimetre", "millimetres", "مم", "مليمتر", "ملي"],
    "cm": ["cm", "centimeter", "centimeters", "centimetre", "centimetres", "سم", "سنتي", "سنتيمتر", "سنتيمتر"],
    "m": ["m", "meter", "meters", "metre", "metres", "متر", "امتار", "مترات", "م"],
    "in": ["in", "inch", "inches", "\"", "بوصه", "انش", "انشات", "بوصات"],
    "ft": ["ft", "feet", "foot", "'", "قدم", "اقدام", "فوت"],
    "bar": ["bar", "bars", "بار"],
    "kPa": ["kpa", "كيلو باسكال"],
    "MPa": ["mpa", "ميجا باسكال"],
    "psi": ["psi", "باوند علي البوصه", "رطل علي البوصه"],
    "kW": ["kw", "kilowatt", "kilowatts", "كيلووات", "كيلو وات", "ك.و"],
    "hp": ["hp", "horsepower", "horse power", "حصان", "احصنه", "حصانا"],
    "PS": ["ps", "metric hp", "metric horsepower", "حصان متري"],
    "L": ["l", "liter", "liters", "litre", "litres", "لتر", "لترات", "ليتر"],
    "m3": ["m3", "m³", "cubic meter", "cubic meters", "cubic metre", "متر مكعب", "م3", "مكعب"],
    "gal": ["gal", "gallon", "gallons", "us gal", "us gallon", "us gallons", "جالون", "جالونات", "جالون امريكي"],
    "imp gal": ["imp gal", "imperial gallon", "imperial gallons", "uk gallon", "uk gallons", "جالون انجليزي",
                "جالون امبراطوري"],
}
ALIAS: dict[str, str] = {}
for _u, _names in _ALIASES.items():
    for _n in _names:
        ALIAS[clean(_n)] = _u
_ALIAS_RE = re.compile(
    r"(?<![\w])(" + "|".join(re.escape(a) for a in sorted(ALIAS, key=len, reverse=True)) + r")(?![\w])")


def convert(value, frm: str, to: str) -> F:
    """Exact conversion. t <-> kN (mass <-> force) uses standard gravity. Raises ValueError for other mixes."""
    if isinstance(value, float):
        raise TypeError("floats are not exact: pass int, str, Decimal or Fraction")
    v = value if isinstance(value, F) else parse_number(str(value))
    frm, to = ALIAS.get(clean(frm), frm), ALIAS.get(clean(to), to)
    if frm not in UNITS or to not in UNITS:
        raise ValueError(f"unknown unit {frm!r} or {to!r}")
    (d1, s1), (d2, s2) = UNITS[frm], UNITS[to]
    si = v * s1
    if d1 == d2:
        return si / s2
    if d1 == "mass" and d2 == "force":
        return si * G / s2
    if d1 == "force" and d2 == "mass":
        return si / G / s2
    raise ValueError(f"can't convert {d1} ({frm}) to {d2} ({to})")


def show(x: F, places: int = 4) -> str:
    """Fraction -> '1,234.5678' (rounded half-up to `places`, trailing zeros dropped)."""
    d = (Decimal(x.numerator) / Decimal(x.denominator)).quantize(Decimal(1).scaleb(-places), ROUND_HALF_UP)
    s = f"{d:,.{places}f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


_WEAK = {"in", "m", "l", "t", "'", "\"", "م"}  # short names that are also ordinary words / marks


def _units_in(c: str, num_end: int = -9):
    """Units in cleaned text. A weak name ("in", "m", "t"...) counts only right after a number, or when it is the
    last word and no strong unit follows — so "100 psi in bar" reads "in" as a word, "5 in to cm" as inches."""
    out = []
    for m in _ALIAS_RE.finditer(c):
        a = m.group(1)
        if a in _WEAK:
            after_num = re.search(r"(?:^|\s)[-+]?[\d.,]*\d\s?$", c[:m.start()]) or 0 <= m.start() - num_end <= 1
            tail = c[m.end():].strip(" ?.!؟")
            prev = c[:m.start()].split()[-1:] or [""]
            after_word = prev[0] in ("many", "much", "to", "into", "in", "كام", "الي", "بال", "ب", "ل", "كم", "عدد")
            if a == "in" and not tail and prev[0] not in ("?", "=", "؟"):
                tail = "in"  # "5 mm in" (cut off) is not "5 mm in inches"
            if not after_num and not after_word and tail:
                continue
        out.append((m.start(), m.end(), ALIAS[a]))
    return out


def ask_units(text: str):
    c = clean(text)
    # glue "5t" / "10kg" / "١٠٠بار" apart
    c = re.sub(r"(\d)([^\d\s.,%/*+\-])", r"\1 \2", c)
    nums = list(_NUM.finditer(c))
    if nums:
        num_at = (nums[0].start(), nums[0].end())
        value = F(Decimal(nums[0].group(0).replace(",", "")))
    else:
        toks = c.split()
        for i in range(len(toks)):
            w = _word_number(toks[i:])
            if w:
                value = w[0]
                start = len(" ".join(toks[:i])) + (1 if i else 0)
                num_at = (start, start + len(" ".join(toks[i:i + w[1]])))
                break
        else:
            return None
    found = [u for u in _units_in(c, num_at[1]) if not (u[0] < num_at[1] and u[1] > num_at[0])]
    if len(found) < 2:
        return None
    # the unit touching the number is "from"; the other is "to"
    def gap(u):
        return u[0] - num_at[1] if u[0] >= num_at[1] else num_at[0] - u[1] + 0.5
    frm = min(found, key=gap)
    rest = [u for u in found if u is not frm and u[2] != frm[2]]
    if not rest:
        return None
    for to in rest:
        try:
            out = convert(value, frm[2], to[2])
            break
        except ValueError:
            continue
    else:
        return None
    note = ""
    if {UNITS[frm[2]][0], UNITS[to[2]][0]} == {"mass", "force"}:
        note = "Uses standard gravity g = 9.80665 m/s²."
    return {"kind": "units", "value": out, "from": frm[2], "to": to[2], "input": value,
            "answer": f"{show(value)} {frm[2]} = {show(out)} {to[2]}", "note": note}


# ---------------------------------------------------------------- 2. dates
def load_holidays(path: str = HOLIDAY_FILE) -> set[date]:
    with open(path, encoding="utf-8") as f:
        return {date.fromisoformat(d) for ds in json.load(f).values() for d in ds}


HOLIDAYS = load_holidays()


def is_working(d: date, holidays: set[date] | None = None) -> bool:
    hol = HOLIDAYS if holidays is None else holidays
    return d.isoweekday() not in (5, 6) and d not in hol  # Friday, Saturday


def add_working_days(start: date, n: int, holidays: set[date] | None = None) -> date:
    """The n-th working day after `start` (start itself not counted). n=0 -> start. Negative n goes back."""
    step = 1 if n >= 0 else -1
    d, left = start, abs(n)
    while left:
        d += timedelta(days=step)
        if is_working(d, holidays):
            left -= 1
    return d


def working_days_between(a: date, b: date, holidays: set[date] | None = None) -> int:
    """Working days from a to b, both ends counted (a > b -> 0)."""
    n, d = 0, a
    while d <= b:
        n += is_working(d, holidays)
        d += timedelta(days=1)
    return n


def add_period(start: date, n: int, unit: str) -> date:
    unit = unit.rstrip("s")
    if unit == "day":
        return start + timedelta(days=n)
    if unit == "week":
        return start + timedelta(weeks=n)
    if unit in ("month", "year"):
        months = n if unit == "month" else 12 * n
        y, m = divmod(start.month - 1 + months, 12)
        y += start.year
        m += 1
        last = (date(y + (m == 12), m % 12 + 1, 1) - timedelta(days=1)).day
        return date(y, m, min(start.day, last))
    raise ValueError(f"unknown unit {unit!r}")


def crane_age(year: int, today: date, month: int | None = None) -> int:
    """Full years of a crane made in `year` (and `month`, if known) on `today`."""
    if year > today.year or year < 1900 or (month and year == today.year and month > today.month):
        raise ValueError(f"model year {year} is after today ({today.isoformat()})")
    age = today.year - year
    if month and today.month < month:
        age -= 1
    return age


def _known(d: date) -> str:
    return "" if d.year in KNOWN_YEARS else (
        f"Holidays for {d.year} are not in the app's list (2026–2032): only the Friday + Saturday weekend was used.")


_MONTHS = {"jan": 1, "january": 1, "feb": 2, "february": 2, "mar": 3, "march": 3, "apr": 4, "april": 4, "may": 5,
           "jun": 6, "june": 6, "jul": 7, "july": 7, "aug": 8, "august": 8, "sep": 9, "sept": 9, "september": 9,
           "oct": 10, "october": 10, "nov": 11, "november": 11, "dec": 12, "december": 12,
           "يناير": 1, "فبراير": 2, "مارس": 3, "ابريل": 4, "مايو": 5, "يونيو": 6, "يونيه": 6, "يوليو": 7,
           "يوليه": 7, "اغسطس": 8, "سبتمبر": 9, "اكتوبر": 10, "نوفمبر": 11, "ديسمبر": 12}
_MON_RE = "|".join(sorted((clean(k) for k in _MONTHS), key=len, reverse=True))
_DATE_RES = [
    (re.compile(r"(?<!\d)(\d{4})-(\d{1,2})-(\d{1,2})(?!\d)"), "ymd"),
    (re.compile(r"(?<!\d)(\d{1,2})[/.\-](\d{1,2})[/.\-](\d{4})(?!\d)"), "dmy"),  # Egypt: day first
    (re.compile(r"(?<!\d)(\d{1,2})(?:st|nd|rd|th)? ?(" + _MON_RE + r"),? ?(\d{4})(?!\d)"), "d mon y"),
    (re.compile(r"(?<![\w])(" + _MON_RE + r") (\d{1,2}),? ?(\d{4})(?!\d)"), "mon d y"),
]
_TODAY = ["today", "now", "النهارده", "النهاردة", "اليوم", "انهارده"]


def find_date(c: str, today: date | None):
    """First date written in cleaned text -> (date, start, end) or None."""
    best = None
    for rx, kind in _DATE_RES:
        m = rx.search(c)
        if not m or (best and m.start() >= best[1]):
            continue
        g = m.groups()
        try:
            if kind == "ymd":
                d = date(int(g[0]), int(g[1]), int(g[2]))
            elif kind == "dmy":
                d = date(int(g[2]), int(g[1]), int(g[0]))
            elif kind == "d mon y":
                d = date(int(g[2]), _MONTHS[_mon(g[1])], int(g[0]))
            else:
                d = date(int(g[2]), _MONTHS[_mon(g[0])], int(g[1]))
        except (ValueError, KeyError):
            continue
        best = (d, m.start(), m.end())
    if best:
        return best
    if today:
        for w in _TODAY:
            m = re.search(r"(?<![\w])" + re.escape(clean(w)) + r"(?![\w])", c)
            if m:
                return today, m.start(), m.end()
    return None


def _mon(s: str) -> str:
    for k in _MONTHS:
        if clean(k) == s:
            return k
    return s


_PERIOD = [  # (words, unit) — longest first; "working" words make it working days
    (["working days", "working day", "work days", "work day", "business days", "business day", "ايام عمل",
      "يوم عمل", "ايام شغل", "ايام العمل", "يوم العمل", "يوم شغل", "يوم عمل رسمي", "ايام عمل رسميه"], "working"),
    (["days", "day", "ايام", "يوم", "يومين"], "days"),
    (["weeks", "week", "اسابيع", "اسبوع", "اسبوعين"], "weeks"),
    (["months", "month", "شهور", "اشهر", "شهر", "شهرين"], "months"),
    (["years", "year", "سنين", "سنوات", "سنه", "سنتين", "عام", "اعوام"], "years"),
]
_DUAL = {"يومين": 2, "اسبوعين": 2, "شهرين": 2, "سنتين": 2}
_PER_RE = [(re.compile(r"(?<![\w])(" + "|".join(re.escape(clean(w)) for w in sorted(ws, key=len, reverse=True))
                       + r")(?![\w])"), u) for ws, u in _PERIOD]
_AGE_WORDS = re.compile(r"(?<![\w])(age|old|how old|عمر|عمره|عمرها|موديل|model|made in|built|صنع|سنه الصنع)(?![\w])")
_BACK = re.compile(r"(?<![\w])(before|ago|earlier|قبل|ناقص)(?![\w])")
_BETWEEN = re.compile(r"(?<![\w])(between|from .* to|من .* (?:لحد|حتي|الي|ل))(?![\w])")


def ask_dates(text: str, today: date):
    c = clean(text)
    c = re.sub(r"(\d)([^\d\s.,/\-:])", r"\1 \2", c)
    c = re.sub(r"(?<=\d) (st|nd|rd|th)\b", r"\1", c)
    # 1) working days between two dates
    d1 = find_date(c, today)
    if d1:
        d2 = find_date(c[:d1[1]] + " " * (d1[2] - d1[1]) + c[d1[2]:], None)
        if d2 and re.search(r"(?<![\w])(working|work|business|عمل|شغل|العمل|الشغل)(?![\w])", c):
            a, b = sorted([d1[0], d2[0]])
            n = working_days_between(a, b)
            note = " ".join(x for x in (_known(a), _known(b)) if x)
            return {"kind": "working_days_between", "value": n,
                    "answer": f"{n} working days from {a.isoformat()} to {b.isoformat()} (both counted)",
                    "note": note.strip()}
    # 2) crane age from its year
    if _AGE_WORDS.search(c) and not any(rx.search(c) for rx, _ in _PER_RE[:1]):
        m = re.search(r"(?<!\d)(19[5-9]\d|20\d\d)(?!\d)", c)
        if m and not (d1 and d1[1] <= m.start() < d1[2]):
            y = int(m.group(1))
            try:
                age = crane_age(y, today)
            except ValueError as e:
                return {"kind": "refused", "value": None, "answer": str(e), "note": ""}
            return {"kind": "age", "value": age, "answer": f"Made in {y}: {age} years old on {today.isoformat()}",
                    "note": "Counted in whole years from the model year."}
    # 3) "N <period> from/after/before <date>"
    for rx, unit in _PER_RE:
        m = rx.search(c)
        if not m:
            continue
        word = m.group(1)
        if word in (clean(k) for k in _DUAL):
            n = _DUAL[next(k for k in _DUAL if clean(k) == word)]
        else:
            before = c[:m.start()].split()
            n = None
            for k in range(1, min(6, len(before)) + 1):
                chunk = before[-k:]
                try:
                    w = _NUM.fullmatch(chunk[0]) if k == 1 else None
                    if w:
                        n = F(Decimal(chunk[0].replace(",", "")))
                        break
                    wn = _word_number(chunk)
                    if wn and wn[1] == len(chunk):
                        n = wn[0]
                except Exception:  # noqa: BLE001
                    pass
            if n is None:
                if unit != "working" and re.search(r"(?<![\w])(a|an|one)$", " ".join(before)):
                    n = F(1)
                elif before == [] or not re.search(r"\d", " ".join(before[-1:])):
                    n = F(1) if unit in ("weeks", "months", "years", "days") and before and before[-1] in (
                        "بعد", "after", "in", "قبل") else None
            if n is None or n.denominator != 1:
                return None
        n = int(n)
        start = find_date(c, today)
        if not start:
            return None
        back = bool(_BACK.search(c))
        s = start[0]
        if unit == "working":
            d = add_working_days(s, -n if back else n)
            words = f"{n} working days {'before' if back else 'after'} {s.isoformat()}"
        else:
            d = add_period(s, -n if back else n, unit)
            words = f"{n} {unit[:-1] if n == 1 else unit} {'before' if back else 'after'} {s.isoformat()}"
        day = d.strftime("%A")
        note = _known(d) if unit == "working" else ("" if is_working(d) else
                                                      f"{day} {d.isoformat()} is not a working day in Egypt.")
        return {"kind": "date", "value": d, "answer": f"{words} = {day} {d.isoformat()}", "note": note}
    return None


# ---------------------------------------------------------------- 3. money (EGP)
def money(x) -> Decimal:
    """'1,234.5' / '١٬٢٣٤٫٥ ج.م' / 1234 / Decimal -> Decimal. Floats are refused."""
    if isinstance(x, float):
        raise TypeError("floats are not exact: pass int, str or Decimal")
    if isinstance(x, Decimal):
        return x
    if isinstance(x, int):
        return Decimal(x)
    if isinstance(x, F):
        return Decimal(x.numerator) / Decimal(x.denominator)
    c = clean(str(x))
    m = _NUM.search(c)
    if not m:
        raise ValueError(f"no amount in {x!r}")
    try:
        return Decimal(m.group(0).replace(",", ""))
    except InvalidOperation as e:
        raise ValueError(str(e)) from e


def piasters(d: Decimal) -> Decimal:
    return d.quantize(CENT, ROUND_HALF_UP)


def vat(net, rate: Decimal = VAT_RATE) -> dict:
    n = piasters(money(net))
    v = piasters(n * rate)
    return {"net": n, "vat": v, "gross": n + v}


def from_gross(gross, rate: Decimal = VAT_RATE) -> dict:
    g = piasters(money(gross))
    n = piasters(g / (1 + rate))
    return {"net": n, "vat": g - n, "gross": g}


def egp(d: Decimal) -> str:
    return f"{piasters(d):,.2f} EGP"


_TOK = re.compile(r"\s*(?:(\d{1,3}(?:,\d{3})+(?:\.\d+)?|\d+(?:\.\d+)?)|(.))")


def money_expr(expr: str) -> Decimal:
    """'3 × 1,250.50 + 400' / '(1500 - 10%) * 2' -> exact Decimal (not rounded). Only + - * / ( ) and '%'."""
    c = clean(expr)
    c = re.sub(r"(?<![\w])(egp|le|l\.e|جنيه|جنيها|جنيهات|ج\.م|ج م|ج)(?![\w])", " ", c)
    c = c.replace("x", "*")
    toks = []
    for m in _TOK.finditer(c):
        if m.group(1):
            toks.append(Decimal(m.group(1).replace(",", "")))
        elif m.group(2) and not m.group(2).isspace():
            if m.group(2) not in "+-*/()%":
                raise ValueError(f"unexpected {m.group(2)!r}")
            toks.append(m.group(2))
    pos = 0

    def peek():
        return toks[pos] if pos < len(toks) else None

    def take():
        nonlocal pos
        pos += 1
        return toks[pos - 1]

    def atom():
        t = take() if peek() is not None else None
        if t == "(":
            v = add()
            if take() != ")":
                raise ValueError("missing )")
        elif t == "-":
            v = -atom()
        elif isinstance(t, Decimal):
            v = t
        else:
            raise ValueError("bad expression")
        while peek() == "%":
            take()
            v = v / 100
        return v

    def mul():
        v = atom()
        while peek() in ("*", "/"):
            op, r = take(), atom()
            if op == "/" and r == 0:
                raise ValueError("division by zero")
            v = v * r if op == "*" else v / r
        return v

    def add():
        v = mul()
        while peek() in ("+", "-"):
            op = take()
            r = mul()
            # "1500 - 10%" means 10 % of 1500
            if toks[pos - 1] == "%" and isinstance(toks[pos - 2], Decimal) and toks[pos - 3] == op:
                r = v * r
            v = v + r if op == "+" else v - r
        return v

    v = add()
    if pos != len(toks):
        raise ValueError("bad expression")
    return v


_VAT_W = re.compile(r"(?<![\w])(vat|tax|ضريبه|الضريبه|ق\.م|القيمه المضافه|ضريبه القيمه المضافه)(?![\w])")
_INCL = re.compile(r"(?<![\w])(incl|including|inclusive|with vat|includes|gross|شامل|شامله|بالضريبه|من غير|بدون|"
                   r"excluding vat|before vat|net of|قبل الضريبه)(?![\w])")


def ask_money(text: str):
    c = clean(text)
    if _VAT_W.search(c):
        # the amount is the first number that is not a rate ("14%", "١٤٪")
        nums = [m for m in _NUM.finditer(c) if not re.match(r"\s?%", c[m.end():])]
        if not nums:
            return None
        amount = Decimal(nums[0].group(0).replace(",", ""))
        if _INCL.search(c):
            r = from_gross(amount)
            return {"kind": "vat_from_gross", "value": r, "note": "VAT 14 % taken out of a price that includes it.",
                    "answer": f"Gross {egp(r['gross'])} = net {egp(r['net'])} + VAT 14 % {egp(r['vat'])}"}
        r = vat(amount)
        return {"kind": "vat", "value": r, "note": "",
                "answer": f"Net {egp(r['net'])} + VAT 14 % {egp(r['vat'])} = {egp(r['gross'])}"}
    for rx, _ in _DATE_RES:  # a date is not a sum
        c = rx.sub(" ", c)
    c = re.sub(r"(?<![\w])(خصم|discount|less|off|minus|ناقص)(?![\w])", " - ", c)
    c = re.sub(r"(?<![\w])(plus|زائد|و كمان)(?![\w])", " + ", c)
    c = re.sub(r"(?<=\d)\s*x\s*(?=\d)", " * ", c)
    exprs = [m.group(0).strip() for m in re.finditer(r"[\d(][\d.,\s*/+\-()%]*", c)]
    exprs = [e for e in exprs if re.search(r"\d\s*[*/+\-]\s*[\d(]|\d\s*%", e)]
    if exprs:
        e = max(exprs, key=len)
        try:
            v = money_expr(e)
        except (ValueError, IndexError, ArithmeticError):
            return None
        return {"kind": "sum", "value": v, "answer": f"= {egp(v)}",
                "note": "" if v == piasters(v) else f"Exact value {v} rounded to the piaster."}
    return None


# ---------------------------------------------------------------- one door
def ask(text: str, today: date) -> dict:
    """Pick the right helper for Ali's words. Never guesses: unknown -> {"kind": "unknown"}."""
    c = clean(text)
    looks_money = bool(_VAT_W.search(c)) or bool(re.search(r"(egp|جنيه|ج\.م)", c))
    order = (ask_money, ask_units, ask_dates) if looks_money else (ask_units, ask_dates, ask_money)
    for f in order:
        r = f(text, today) if f is ask_dates else f(text)
        if r:
            return r
    return {"kind": "unknown", "value": None, "answer": "", "note": "No exact helper matched; ask Ali to say it again."}


# ---------------------------------------------------------------- the app's door (main session, 2026-12-10)
def run(req: dict) -> dict:
    """One request from the app: {"text": Ali's words, "today": "YYYY-MM-DD" (optional, else the laptop's date)}.
    The exact value is sent as text (a Fraction or Decimal never turns into a float on the way)."""
    text = req.get("text")
    if not isinstance(text, str) or not text.strip() or len(text) > 2000:
        return {"ok": False, "refused": "bad_request"}
    try:
        today = date.fromisoformat(req["today"]) if isinstance(req.get("today"), str) else date.today()
    except ValueError:
        return {"ok": False, "refused": "bad_request"}
    try:
        r = ask(text, today)
    except Exception:  # noqa: BLE001 - a helper bug is said plainly, never a guess
        return {"ok": False, "refused": "failed"}
    if r.get("kind") == "unknown":
        return {"ok": False, "refused": "unknown", "note": r.get("note", "")}
    return {"ok": True, "kind": r.get("kind", ""), "answer": r.get("answer", ""), "note": r.get("note", ""),
            "value": _plain(r.get("value"))}


def _plain(v):
    """Exact values as JSON: a date as YYYY-MM-DD, a Fraction as "a/b" (or a whole number), a Decimal as text."""
    if v is None or isinstance(v, (bool, int, str)):
        return v
    if isinstance(v, date):
        return v.isoformat()
    if isinstance(v, dict):
        return {str(k): _plain(x) for k, x in v.items()}
    if isinstance(v, (list, tuple)):
        return [_plain(x) for x in v]
    return str(v)


def main() -> None:
    """One JSON request per line on stdin -> one JSON result per line on stdout (like maths/solver.py)."""
    import sys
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
        print(json.dumps(run(req), ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
