"""DS5: does a text fit its box? An estimate from how wide each kind of letter is, set a little WIDER than
the real Windows fonts (Segoe UI, Bahnschrift, Georgia, Calibri), so text that passes here fits on the
laptop too. Used twice: the design engine shrinks a text until it fits, and the design check re-reads the
saved file and measures again.
"""
from __future__ import annotations

import unicodedata

LINE = 1.22  # line height, in font sizes


def em(ch: str, bold: bool) -> float:
    """Width of one letter, in font sizes (1.0 = as wide as the font is tall)."""
    o = ord(ch)
    if ch == " ":
        w = 0.28
    elif ch in "il.,:;'|!ı":
        w = 0.28
    elif ch in "fjtrI()[]-":
        w = 0.38
    elif ch in "mwMW@":
        w = 0.92
    elif ch.isdigit():
        w = 0.64
    elif "A" <= ch <= "Z":
        w = 0.72
    elif "a" <= ch <= "z":
        w = 0.58
    elif 0x0600 <= o <= 0x06FF or 0x0750 <= o <= 0x077F or 0xFB50 <= o <= 0xFEFF:
        w = 0.0 if unicodedata.category(ch) == "Mn" else 0.6
    elif unicodedata.category(ch) in ("Mn", "Cf"):
        w = 0.0
    elif o >= 0x1F000:
        w = 1.15  # emoji
    elif o >= 0x2E80:
        w = 1.0
    else:
        w = 0.62
    return w * (1.06 if bold else 1.0) * 1.04  # 4 % to spare


def width_in(text: str, pt: float, bold: bool) -> float:
    return sum(em(c, bold) for c in text) * pt / 72


def lines_needed(line: str, w_in: float, pt: float, bold: bool) -> int | None:
    """Lines one paragraph takes when wrapped at word gaps; None if a single word is wider than the box."""
    words = line.split()
    if not words:
        return 1
    space = em(" ", bold) * pt / 72
    n, cur = 1, 0.0
    for wd in words:
        ww = width_in(wd, pt, bold)
        if ww > w_in:
            return None
        if cur == 0:
            cur = ww
        elif cur + space + ww <= w_in:
            cur += space + ww
        else:
            n += 1
            cur = ww
    return n


def fits_at(paragraphs: list, w_in: float, h_in: float, pt: float, bold: bool) -> bool:
    total = 0
    for p in paragraphs:
        k = lines_needed(str(p), w_in, pt, bold)
        if k is None:
            return False
        total += k
    return total * pt * LINE / 72 <= h_in + 1e-6
