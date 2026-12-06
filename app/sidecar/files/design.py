"""DS1 + DS1b + DS2 + DS4 (Ali's OK 2026-12-06): designed PowerPoint decks.

The AI writes a design brief (theme or its own colours, mood, motif) and picks a layout for every slide;
this code draws each layout with the theme, fits every text into its box, makes real (editable) charts
from the numbers, and places icons and crane drawings recoloured to the theme. The brief and the deck are
DATA: colours must be #RRGGBB, fonts come from a fixed list of fonts every Windows 11 laptop has, icons
and drawings from the app's own folder. Text that cannot fit even at the smallest size is reported, never
cut silently.
"""
from __future__ import annotations

import io
import json
import os
import re

from fit import fits_at

HERE = os.path.dirname(os.path.abspath(__file__))
ART = os.path.join(HERE, "art", "png")
HEX = re.compile(r"^#?([0-9a-fA-F]{6})$")
ARABIC = re.compile(r"[؀-ۿݐ-ݿﭐ-﷿ﹰ-﻿]")

# Fonts every Windows 11 laptop has (no download, PowerPoint shows them as made). Arabic text always
# uses Segoe UI, which has Arabic letters; the heading font is used for English letters.
HEAD_FONTS = ["Segoe UI Semibold", "Bahnschrift SemiBold", "Georgia", "Cambria", "Segoe UI Black", "Sitka Heading"]
BODY_FONTS = ["Segoe UI", "Calibri", "Cambria"]
ARABIC_FONT = "Segoe UI"

THEMES = {
    "nile":      {"label": "Nile gold", "bg": "0B2A2E", "ink": "F3EFE4", "accent": "E9B949", "second": "3E8F8A", "panel": "123C41", "head": "Segoe UI Semibold", "body": "Segoe UI", "motif": "mobile"},
    "steel":     {"label": "Site steel", "bg": "F2F1EC", "ink": "16181A", "accent": "F5C400", "second": "5B6066", "panel": "E2E0D8", "head": "Bahnschrift SemiBold", "body": "Segoe UI", "motif": "mobile", "stripe": True},
    "blueprint": {"label": "Blueprint", "bg": "0F3563", "ink": "EAF2FF", "accent": "FFD166", "second": "7FB2FF", "panel": "164475", "head": "Segoe UI Semibold", "body": "Segoe UI", "motif": "tower", "grid": True},
    "desert":    {"label": "Desert", "bg": "F3E6CF", "ink": "2B1A10", "accent": "B5532A", "second": "7B8C5A", "panel": "E8D6B6", "head": "Georgia", "body": "Segoe UI", "motif": "hook"},
    "plain":     {"label": "Plain", "bg": "FFFFFF", "ink": "14161A", "accent": "0B5D63", "second": "6B7280", "panel": "F1F3F4", "head": "Segoe UI Semibold", "body": "Segoe UI", "motif": "none"},
}
LAYOUTS = ("title", "big", "chart", "process", "three", "bullets", "table", "compare", "closing")
MOTIFS = ("mobile", "tower", "hook", "none")
ICONS = sorted(f[:-4] for f in os.listdir(ART) if f.endswith(".png") and not f.startswith("crane-")) if os.path.isdir(ART) else []

W_IN, H_IN = 13.333, 7.5
MARGIN = 0.75          # inches: 5.6 % of the width (the design check wants at least 5 %)
MIN_PT = 12            # nothing smaller than this on a slide


# ---------- colours ----------

def _hex(v) -> str | None:
    m = HEX.match(str(v or "").strip())
    return m.group(1).upper() if m else None


def luminance(h: str) -> float:
    def ch(c):
        c = c / 255
        return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = (int(h[i:i + 2], 16) for i in (0, 2, 4))
    return 0.2126 * ch(r) + 0.7152 * ch(g) + 0.0722 * ch(b)


def contrast(a: str, b: str) -> float:
    la, lb = sorted((luminance(a), luminance(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def best_ink(bg: str, want: str | None = None) -> str:
    """The text colour for this ground: the wanted one if it reads well (7 : 1), else black or white."""
    if want and contrast(want, bg) >= 7:
        return want
    for c in ("111111", "FFFFFF"):
        if contrast(c, bg) >= 7:
            return c
    # a middle-grey ground: pure black or white, whichever reads better (always 4.5 : 1 or more)
    return max(("000000", "FFFFFF"), key=lambda c: contrast(c, bg))


def theme_for(spec: dict, brand: dict | None) -> tuple[dict, list]:
    """The design brief (DS1) → one checked theme. Returns (theme, notes about what code changed)."""
    d = spec.get("design") if isinstance(spec.get("design"), dict) else {}
    notes = []
    name = str(d.get("theme") or "").lower()
    if "+" in name:
        # DS3 "Mix": the colours of one look with the style (stripe, grid, drawing, heading font) of another
        a, b = name.split("+", 1)
        if a in THEMES or (a == "brand" and brand and brand.get("colors")):
            base, _ = theme_for({"design": {"theme": a}}, brand)
            if b in THEMES and b != a:
                st = THEMES[b]
                base = {k: v for k, v in base.items() if k not in STYLE_KEYS}
                base.update({k: st[k] for k in STYLE_KEYS if k in st})
                base["label"] = f"{look_label(a)} colours, {look_label(b)} style"
            t = {k: v for k, v in base.items() if k not in ("panel_ink", "accent_text", "second_text", "mood")}
            t["panel"] = t["panel"] if b == a or b not in THEMES else _mix(t["bg"], t["ink"], 0.08)
        else:
            notes.append(f"unknown theme {name[:20]}: used Nile gold")
            t = dict(THEMES["nile"])
    elif name == "brand" and brand and brand.get("colors"):
        bc = brand["colors"]
        t = dict(THEMES["plain"], label="Your brand kit", bg=bc.get("bg") or "FFFFFF", accent=bc.get("accent") or "0B5D63",
                 second=bc.get("second") or "6B7280", ink=bc.get("ink") or "")
    elif name in THEMES:
        t = dict(THEMES[name])
    else:
        if name and name != "custom":
            notes.append(f"unknown theme {name[:20]}: used Nile gold")
        t = dict(THEMES["nile"])
    for k in ("bg", "ink", "accent", "second"):
        v = _hex((d.get("colors") or {}).get(k)) if isinstance(d.get("colors"), dict) else None
        if v:
            t[k] = v
            t["label"] = "Custom"
    if d.get("head_font") in HEAD_FONTS:
        t["head"] = d["head_font"]
    if d.get("body_font") in BODY_FONTS:
        t["body"] = d["body_font"]
    # DS2: the brand kit's fonts win over the AI's choice (the AI never changes the brand kit)
    if brand and brand.get("head_font") in HEAD_FONTS:
        t["head"] = brand["head_font"]
    if brand and brand.get("body_font") in BODY_FONTS:
        t["body"] = brand["body_font"]
    if d.get("motif") in MOTIFS:
        t["motif"] = d["motif"]
    # code keeps every text readable, whatever colours were asked for
    ink = best_ink(t["bg"], _hex(t.get("ink")))
    if _hex(t.get("ink")) and ink != _hex(t.get("ink")):
        notes.append("text colour changed so it can be read on the background")
    t["ink"] = ink
    t["panel"] = _hex(t.get("panel")) if t.get("label") not in ("Custom", "Your brand kit") else _mix(t["bg"], t["ink"], 0.08)
    t["panel"] = t["panel"] or _mix(t["bg"], t["ink"], 0.08)
    t["panel_ink"] = best_ink(t["panel"], t["ink"])
    # accent as TEXT only where it reads (big text needs 3 : 1); otherwise big numbers use the ink
    t["accent_text"] = t["accent"] if contrast(t["accent"], t["bg"]) >= 3 else t["ink"]
    t["second_text"] = t["second"] if contrast(t["second"], t["bg"]) >= 4.5 else t["ink"]
    t["mood"] = str(d.get("mood") or "")[:200]
    return t, notes


# ---------- DS3: three looks to choose from ----------

STYLE_KEYS = ("stripe", "grid", "motif", "head")
BASE_LOOKS = ("nile", "steel", "blueprint", "desert", "plain")


def look_label(look: str) -> str:
    if look == "brand":
        return "Your brand"
    if look == "custom":
        return "The AI's colours"
    if "+" in look:
        a, b = look.split("+", 1)
        return f"{look_label(a)} colours, {look_label(b)} style"
    return THEMES.get(look, {}).get("label", look)


def valid_look(look: str, brand: dict | None) -> bool:
    has_brand = bool(brand and brand.get("colors"))
    ok = lambda x: x in THEMES or (x == "brand" and has_brand)  # noqa: E731
    if "+" in look:
        a, b = look.split("+", 1)
        return ok(a) and b in THEMES and a != b
    return ok(look)


def _style(look: str) -> tuple:
    st = THEMES.get(look.split("+")[-1], THEMES["plain"])
    return tuple(st.get(k) for k in STYLE_KEYS)


def looks_for(spec: dict, brand: dict | None, shown=(), first=(), n: int = 3) -> tuple[list, bool]:
    """Which looks to show (DS3/DS3b): the ones asked to come first (a mix just made), then the look the
    brief or Ali's assistant names, his brand colours, the other looks, then mixes. Never one already
    shown. Returns (looks, more_left)."""
    d = spec.get("design") if isinstance(spec.get("design"), dict) else {}
    want = str(d.get("theme") or "").lower()
    if want == "custom" or (isinstance(d.get("colors"), dict) and any(_hex(v) for v in d["colors"].values())):
        want = "custom"
    order = [x for x in first if valid_look(x, brand)]
    if want == "custom" or valid_look(want, brand):
        order.append(want)
    if brand and brand.get("colors"):
        order.append("brand")
    order += list(BASE_LOOKS)
    colours = (["brand"] if brand and brand.get("colors") else []) + list(BASE_LOOKS)
    order += [f"{a}+{b}" for a in colours for b in BASE_LOOKS if a != b and _style(a) != _style(b)]
    out, seen = [], set(shown)
    for x in order:
        if x not in seen:
            seen.add(x)
            out.append(x)
    return out[:n], len(out) > n


def apply_look(spec: dict, look: str) -> dict:
    """The one place a picked look becomes the brief: the picture Ali saw and the deck he gets match."""
    d = dict(spec.get("design") or {}) if isinstance(spec.get("design"), dict) else {}
    if look != "custom":
        d["theme"] = look
        d.pop("colors", None)  # the look's own colours, not the AI's one-off ones
        d.pop("motif", None)   # the look's own drawing
    else:
        d["theme"] = "custom"
    return {**spec, "design": d}


# ---------- DS-W: the same look for Word and PDF (on white paper) ----------

def paper_look(spec: dict, brand: dict | None) -> dict:
    """DS-W: the deck's look for a Word or PDF page, as on the approved mock-up (the "Quote Al-Sayer.pdf"
    page): a header band in the look's ground colour with the title in its text colour and the brand name
    small in its accent; white paper below (it is printed); headings in a colour that reads on white;
    table headers underlined in the accent; total rows on the look's panel colour; a thin accent line at
    the end. Every text colour is checked (4.5 : 1). No brief → the brand kit's look, else Plain."""
    d = spec.get("design") if isinstance(spec.get("design"), dict) else {}
    named = bool(str(d.get("theme") or "").strip()) or bool(d.get("colors"))
    t, notes = theme_for(spec if named else {"design": {"theme": "brand" if brand and brand.get("colors") else "plain"}}, brand)
    paper = "FFFFFF"
    head = next((c for c in (t["bg"], t["accent"], t["second"]) if contrast(c, paper) >= 4.5), "14232A")
    band_ink = best_ink(t["bg"], t["ink"])
    small = t["accent"] if contrast(t["accent"], t["bg"]) >= 4.5 else band_ink
    rule = t["accent"] if contrast(t["accent"], paper) >= 1.4 else head
    total = t["panel"]
    b = brand or {}
    return {"label": t["label"], "paper": paper, "ink": "14232A", "head": head, "band": t["bg"], "band_ink": band_ink,
            "small": small, "rule": rule, "total": total, "total_ink": best_ink(total, band_ink),
            "head_font": t["head"], "body_font": t["body"], "name": b.get("name", ""), "name_ar": b.get("name_ar", ""),
            "contact": b.get("contact", ""), "logo": b.get("logo", ""), "changed": notes}


def _mix(a: str, b: str, k: float) -> str:
    pa = [int(a[i:i + 2], 16) for i in (0, 2, 4)]
    pb = [int(b[i:i + 2], 16) for i in (0, 2, 4)]
    return "".join(f"{round(x + (y - x) * k):02X}" for x, y in zip(pa, pb))


# ---------- drawing helpers ----------

def capped(dk, i, what, items, n):
    """At most n items fit this layout: more are reported (never dropped without saying)."""
    items = list(items or [])
    if len(items) > n:
        dk.problems.append({"slide": i + 1, "what": "too_many", "detail": f"{len(items)} {what} (this layout shows {n})"})
    return items[:n]


class Deck:
    def __init__(self, prs, theme, rtl, brand, brand_dir):
        from pptx.util import Inches
        self.prs, self.t, self.rtl, self.brand, self.brand_dir = prs, theme, rtl, brand or {}, brand_dir
        self.In = Inches
        self.problems: list = []
        self.layouts: list = []
        self._art_cache: dict = {}

    # x measured from the reading side: right to left decks are mirrored
    def x(self, x_in: float, w_in: float) -> float:
        return W_IN - x_in - w_in if self.rtl else x_in

    def rgb(self, h):
        from pptx.dml.color import RGBColor
        return RGBColor.from_string(h)

    def rect(self, s, x, y, w, h, fill, name="", round_=False):
        from pptx.enum.shapes import MSO_SHAPE
        shp = s.shapes.add_shape(MSO_SHAPE.ROUNDED_RECTANGLE if round_ else MSO_SHAPE.RECTANGLE,
                                 self.In(self.x(x, w)), self.In(y), self.In(w), self.In(h))
        shp.fill.solid()
        shp.fill.fore_color.rgb = self.rgb(fill)
        shp.line.fill.background()
        shp.shadow.inherit = False
        if round_:
            shp.adjustments[0] = 0.08
        if name:
            shp.name = name
        return shp

    def text(self, s, i, field, x, y, w, h, txt, size, color, bold=False, head=False, align=None, min_pt=MIN_PT, anchor="top"):
        """One text box; the size goes down step by step until the text fits (never below min_pt)."""
        from pptx.enum.text import MSO_ANCHOR, MSO_AUTO_SIZE, PP_ALIGN
        from pptx.oxml.ns import qn
        from pptx.util import Pt
        txt = str(txt or "").strip()
        if not txt:
            return None
        lines = txt.split("\n")
        size_ok = None
        for pt in range(int(size), int(min_pt) - 1, -1):
            if fits_at(lines, w, h, pt, bold or head):
                size_ok = pt
                break
        if size_ok is None:
            self.problems.append({"slide": i + 1, "what": "too_much_text", "detail": field})
            size_ok = min_pt
        tb = s.shapes.add_textbox(self.In(self.x(x, w)), self.In(y), self.In(w), self.In(h))
        tb.name = f"text:{field}"
        tf = tb.text_frame
        tf.word_wrap = True
        tf.auto_size = MSO_AUTO_SIZE.NONE  # the box keeps the size code measured
        tf.margin_left = tf.margin_right = tf.margin_top = tf.margin_bottom = 0
        tf.vertical_anchor = {"top": MSO_ANCHOR.TOP, "middle": MSO_ANCHOR.MIDDLE, "bottom": MSO_ANCHOR.BOTTOM}[anchor]
        for k, line in enumerate(lines):
            p = tf.paragraphs[0] if k == 0 else tf.add_paragraph()
            p.alignment = align if align is not None else (PP_ALIGN.RIGHT if self.rtl else PP_ALIGN.LEFT)
            if self.rtl and ARABIC.search(line):
                # an Arabic deck writes sums the Arabic way, right to left, like school maths; forcing them
                # left to right was read differently by PowerPoint and LibreOffice (2026-12-06). A line with
                # no Arabic letter ("500 t", "1,200.000 KWD") stays left to right, on the right side: set
                # right to left it showed as "t 500" (found by the slide pictures, DS3, 2026-12-06)
                p._p.get_or_add_pPr().set("rtl", "1")
            r = p.add_run()
            r.text = line
            f = r.font
            f.size = Pt(size_ok)
            f.bold = bool(bold)
            f.color.rgb = self.rgb(color)
            f.name = self.t["head"] if head else self.t["body"]
            rpr = r._r.get_or_add_rPr()
            cs = rpr.find(qn("a:cs"))
            if cs is None:
                cs = rpr.makeelement(qn("a:cs"), {})
                rpr.append(cs)
            cs.set("typeface", ARABIC_FONT)
            if ARABIC.search(line):
                rpr.set("lang", "ar-EG")
        return tb

    def art(self, s, name, color, x, y, w, h, field="art"):
        """A drawing or icon from the app's folder, recoloured to the theme, kept in its proportions."""
        from PIL import Image
        f = os.path.join(ART, ("crane-" + name if name in ("mobile", "tower", "hook") else name) + ".png")
        if not os.path.isfile(f):
            return None
        key = (f, color)
        if key not in self._art_cache:
            m = Image.open(f).convert("RGBA")
            a = m.getchannel("A")
            r, g, b = (int(color[i:i + 2], 16) for i in (0, 2, 4))
            out = Image.new("RGBA", m.size, (r, g, b, 0))
            out.putalpha(a)
            buf = io.BytesIO()
            out.save(buf, "PNG")
            self._art_cache[key] = (buf.getvalue(), m.size)
        data, (pw, ph) = self._art_cache[key]
        k = min(w / pw, h / ph)
        dw, dh = pw * k, ph * k
        pic = s.shapes.add_picture(io.BytesIO(data), self.In(self.x(x + (w - dw) / 2 if not self.rtl else x + (w - dw) / 2, dw)), self.In(y + h - dh), self.In(dw), self.In(dh))
        pic.name = f"art:{field}"
        if self.rtl and name in ("mobile", "tower"):
            # the crane faces the reading direction
            pic._element.spPr.find("{http://schemas.openxmlformats.org/drawingml/2006/main}xfrm").set("flipH", "1")
        return pic

    def logo(self, s):
        got = logo_file(self.brand, self.brand_dir)
        if not got:
            return
        f, (pw, ph), _ = got
        h = 0.55
        w = min(2.2, h * pw / max(ph, 1))
        pic = s.shapes.add_picture(f, self.In(W_IN - MARGIN - w if not self.rtl else MARGIN), self.In(0.35), self.In(w), self.In(h))
        pic.name = "deco:logo"

    def ground(self, s):
        s.background.fill.solid()
        s.background.fill.fore_color.rgb = self.rgb(self.t["bg"])
        if self.t.get("grid"):
            from pptx.util import Inches
            for k in range(1, 14):
                ln = s.shapes.add_connector(1, Inches(k), Inches(0), Inches(k), Inches(H_IN))
                ln.line.color.rgb = self.rgb(_mix(self.t["bg"], self.t["ink"], 0.07))
                ln.line.width = 6350
                ln.name = "deco:grid"
            for k in range(1, 8):
                ln = s.shapes.add_connector(1, Inches(0), Inches(k), Inches(W_IN), Inches(k))
                ln.line.color.rgb = self.rgb(_mix(self.t["bg"], self.t["ink"], 0.07))
                ln.line.width = 6350
                ln.name = "deco:grid"
        if self.t.get("stripe"):
            n = 34
            for k in range(n):
                c = self.t["accent"] if k % 2 == 0 else self.t["ink"]
                shp = self.rect(s, k * W_IN / n, H_IN - 0.22, W_IN / n, 0.22, c, "deco:stripe")
                shp.name = "deco:stripe"
        self.logo(s)


# ---------- the layouts (DS1b) ----------

def one_line(v) -> str:
    """A label made for one line (kicker, big number, value): line breaks become spaces, words unchanged."""
    return " ".join(str(v or "").split())


def _kicker(dk, sl, default=""):
    return one_line(sl.get("kicker") or default or "")[:120]


def _title_block(dk, s, i, sl, y=MARGIN, w=W_IN - 2 * MARGIN, size=32):
    t = dk.t
    k = _kicker(dk, sl)
    if k:
        dk.text(s, i, "kicker", MARGIN, y, w, 0.4, k, 16, t["second_text"], bold=True)
        y += 0.45
    dk.text(s, i, "title", MARGIN, y, w, 1.15, sl.get("title"), size, t["ink"], head=True, min_pt=22)
    return y + 1.25


def lay_title(dk, s, i, sl):
    t = dk.t
    name = dk.brand.get("name") or ""
    dk.text(s, i, "kicker", MARGIN, 1.3, 6.6, 0.45, _kicker(dk, sl, name), 18, t["second_text"], bold=True)
    dk.text(s, i, "title", MARGIN, 1.85, 6.6, 2.4, sl.get("title"), 54, t["ink"], head=True, min_pt=28, anchor="bottom")
    dk.text(s, i, "sub", MARGIN, 4.35, 6.6, 1.3, sl.get("sub"), 22, t["ink"])
    if t.get("motif", "none") != "none":
        dk.art(s, t["motif"], t["accent"], 7.55, 1.6, 5.0, 5.0 if not t.get("stripe") else 4.8, "motif")


def lay_closing(dk, s, i, sl):
    t = dk.t
    # its own look (not the title slide's twin): a tall accent bar beside the words
    dk.rect(s, MARGIN, 1.4, 0.14, 4.1, t["accent"], "rule:close")
    x = MARGIN + 0.45
    dk.text(s, i, "kicker", x, 1.4, 6.9, 0.45, _kicker(dk, sl), 18, t["second_text"], bold=True)
    dk.text(s, i, "title", x, 2.0, 6.9, 1.8, sl.get("title") or "Thank you", 48, t["ink"], head=True, min_pt=28)
    dk.text(s, i, "sub", x, 3.9, 6.7, 1.6, sl.get("sub") or dk.brand.get("contact") or "", 20, t["ink"])
    if t.get("motif", "none") != "none":
        dk.art(s, "hook" if t["motif"] != "hook" else "mobile", t["accent"], 9.0, 1.2, 3.4, 5.4, "motif")


def lay_big(dk, s, i, sl):
    t = dk.t
    dk.text(s, i, "kicker", MARGIN, 1.2, W_IN - 2 * MARGIN, 0.45, _kicker(dk, sl), 18, t["second_text"], bold=True)
    dk.text(s, i, "big", MARGIN, 1.8, W_IN - 2 * MARGIN, 2.0, one_line(sl.get("big")), 96, t["accent_text"], head=True, min_pt=40)
    dk.text(s, i, "title", MARGIN, 3.9, W_IN - 2 * MARGIN, 0.9, sl.get("title"), 28, t["ink"], head=True, min_pt=18)
    parts = [str(p) for p in capped(dk, i, "parts", sl.get("parts"), 4)]
    x = MARGIN
    for k, p in enumerate(parts):
        w = (W_IN - 2 * MARGIN - 0.3 * (len(parts) - 1)) / max(len(parts), 1)
        dk.rect(s, x, 5.1, w, 0.8, t["panel"], f"panel:part{k}", round_=True)
        dk.text(s, i, f"part{k + 1}", x + 0.2, 5.15, w - 0.4, 0.7, p, 18, t["panel_ink"], anchor="middle")
        x += w + 0.3


def lay_chart(dk, s, i, sl):
    from pptx.chart.data import CategoryChartData
    from pptx.enum.chart import XL_CHART_TYPE, XL_LABEL_POSITION, XL_LEGEND_POSITION
    from pptx.util import Pt
    t = dk.t
    y = _title_block(dk, s, i, sl, size=30)
    ch = sl.get("chart") if isinstance(sl.get("chart"), dict) else {}
    rows = capped(dk, i, "chart rows", [r for r in (ch.get("rows") or []) if isinstance(r, (list, tuple)) and len(r) >= 2], 24)
    cats, vals = [], []
    for r in rows:
        v = _num(r[1])
        if v is None:
            dk.problems.append({"slide": i + 1, "what": "chart_not_number", "detail": f"{r[0]}: {r[1]}"[:60]})
            continue
        cats.append(str(r[0])[:40])
        vals.append(v)
    if not vals:
        dk.problems.append({"slide": i + 1, "what": "chart_empty", "detail": ""})
        return
    kind = {"bar": XL_CHART_TYPE.BAR_CLUSTERED, "column": XL_CHART_TYPE.COLUMN_CLUSTERED,
            "line": XL_CHART_TYPE.LINE_MARKERS, "pie": XL_CHART_TYPE.DOUGHNUT}.get(str(ch.get("type") or "bar"), XL_CHART_TYPE.BAR_CLUSTERED)
    data = CategoryChartData()
    if kind == XL_CHART_TYPE.BAR_CLUSTERED:
        cats, vals = cats[::-1], vals[::-1]  # PowerPoint draws bars bottom-up: keep the reading order
    data.categories = cats
    data.add_series(str(ch.get("series") or sl.get("title") or "Value")[:60], vals)
    h = H_IN - y - MARGIN
    gf = s.shapes.add_chart(kind, dk.In(MARGIN), dk.In(y), dk.In(W_IN - 2 * MARGIN), dk.In(h), data)
    gf.name = "chart:main"
    c = gf.chart
    c.has_title = False  # the slide's own title says the finding
    c.font.size = Pt(14)
    c.font.color.rgb = dk.rgb(t["ink"])
    c.font.name = t["body"]
    c.has_legend = kind == XL_CHART_TYPE.DOUGHNUT
    if c.has_legend:
        c.legend.position = XL_LEGEND_POSITION.RIGHT if not dk.rtl else XL_LEGEND_POSITION.LEFT
        c.legend.include_in_layout = False
    plot = c.plots[0]
    plot.has_data_labels = True
    dl = plot.data_labels
    dl.font.size = Pt(14)
    dl.font.color.rgb = dk.rgb(t["ink"])
    dl.number_format = str(ch.get("format") or "#,##0.##")[:20]
    dl.number_format_is_linked = False
    if kind in (XL_CHART_TYPE.BAR_CLUSTERED, XL_CHART_TYPE.COLUMN_CLUSTERED):
        dl.position = XL_LABEL_POSITION.OUTSIDE_END
        plot.gap_width = 60
        c.value_axis.visible = False
        c.value_axis.has_major_gridlines = False
        c.category_axis.format.line.fill.background()
        c.category_axis.tick_labels.font.size = Pt(14)
        c.category_axis.tick_labels.font.color.rgb = dk.rgb(t["ink"])
        if dk.rtl and kind == XL_CHART_TYPE.COLUMN_CLUSTERED:
            c.category_axis.reverse_order = True  # the first column on the right
    if kind == XL_CHART_TYPE.LINE_MARKERS:
        c.value_axis.has_major_gridlines = False
        c.series[0].format.line.color.rgb = dk.rgb(t["accent"])
        c.series[0].format.line.width = Pt(3.5)
    top = vals.index(max(vals))
    palette = [t["accent"], t["second"], _mix(t["second"], t["bg"], 0.35), _mix(t["accent"], t["bg"], 0.4), _mix(t["second"], t["ink"], 0.3)]
    if kind != XL_CHART_TYPE.LINE_MARKERS:
        for k in range(len(vals)):
            pt = c.series[0].points[k]
            pt.format.fill.solid()
            if kind == XL_CHART_TYPE.DOUGHNUT:
                pt.format.fill.fore_color.rgb = dk.rgb(palette[k % len(palette)])
            else:
                pt.format.fill.fore_color.rgb = dk.rgb(t["accent"] if k == top else t["second"])
    dk.charts.append({"slide": i + 1, "values": vals, "cats": cats})


def lay_process(dk, s, i, sl):
    t = dk.t
    y = _title_block(dk, s, i, sl, size=30)
    steps = [str(x) for x in capped(dk, i, "steps", sl.get("steps"), 6)]
    n = max(len(steps), 1)
    gap = 0.3
    w = (W_IN - 2 * MARGIN - gap * (n - 1)) / n
    hot = sl.get("highlight") if isinstance(sl.get("highlight"), int) else -1
    for k, st in enumerate(steps):
        x = MARGIN + k * (w + gap)
        dk.rect(s, x, y + 0.6, w, 0.09, t["accent"] if k == hot - 1 else t["second"], f"rule:step{k}")
        dk.text(s, i, f"step{k + 1}#", x, y + 0.85, w, 0.9, str(k + 1), 40, t["accent_text"] if k == hot - 1 else t["second_text"], head=True, min_pt=24)
        dk.text(s, i, f"step{k + 1}", x, y + 1.8, w, H_IN - y - 1.8 - MARGIN, st, 20, t["ink"])


def lay_three(dk, s, i, sl):
    t = dk.t
    y = _title_block(dk, s, i, sl, size=30)
    items = capped(dk, i, "items", [x for x in (sl.get("items") or []) if isinstance(x, dict)], 4)
    n = max(len(items), 1)
    gap = 0.35
    w = (W_IN - 2 * MARGIN - gap * (n - 1)) / n
    h = H_IN - y - MARGIN - 0.2
    for k, it in enumerate(items):
        x = MARGIN + k * (w + gap)
        dk.rect(s, x, y + 0.2, w, h, t["panel"], f"panel:item{k}", round_=True)
        icon = str(it.get("icon") or "")
        top = y + 0.5
        if icon in ICONS:
            dk.art(s, icon, t["second"] if contrast(t["second"], t["panel"]) >= 3 else t["panel_ink"], x + 0.35, top, 0.75, 0.75, f"icon{k}")
            top += 1.0
        vcol = t["accent"] if contrast(t["accent"], t["panel"]) >= 3 else t["panel_ink"]
        dk.text(s, i, f"value{k + 1}", x + 0.35, top, w - 0.7, 1.1, one_line(it.get("value")), 44, vcol, head=True, min_pt=24)
        dk.text(s, i, f"label{k + 1}", x + 0.35, top + 1.15, w - 0.7, max(0.6, y + 0.2 + h - top - 1.35), it.get("label"), 18, t["panel_ink"])


def lay_bullets(dk, s, i, sl):
    t = dk.t
    y = _title_block(dk, s, i, sl, size=32)
    bullets = [str(x) for x in capped(dk, i, "bullets", sl.get("bullets"), 8)]
    icon = str(sl.get("icon") or "")
    w = W_IN - 2 * MARGIN - (3.2 if icon in ICONS else 0)
    dk.text(s, i, "bullets", MARGIN, y + 0.2, w, H_IN - y - 0.2 - MARGIN, "\n".join("•  " + b for b in bullets), 22, t["ink"])
    if icon in ICONS:
        dk.art(s, icon, t["accent"], W_IN - MARGIN - 2.6, y + 0.4, 2.6, 2.6, "icon")


def lay_compare(dk, s, i, sl):
    t = dk.t
    y = _title_block(dk, s, i, sl, size=30)
    w = (W_IN - 2 * MARGIN - 0.4) / 2
    for k, side in enumerate(("left", "right")):
        part = sl.get(side) if isinstance(sl.get(side), dict) else {}
        x = MARGIN + k * (w + 0.4)
        dk.rect(s, x, y + 0.2, w, H_IN - y - MARGIN - 0.2, t["panel"], f"panel:{side}", round_=True)
        hc = t["accent"] if contrast(t["accent"], t["panel"]) >= 3 else t["panel_ink"]
        dk.text(s, i, f"{side}.title", x + 0.35, y + 0.45, w - 0.7, 0.7, one_line(part.get("title")), 26, hc, head=True, min_pt=18)
        dk.text(s, i, f"{side}.bullets", x + 0.35, y + 1.25, w - 0.7, H_IN - y - MARGIN - 1.3, "\n".join("•  " + str(b) for b in capped(dk, i, side + " bullets", part.get("bullets"), 6)), 22, t["panel_ink"])


def lay_table(dk, s, i, sl, cells):
    from pptx.util import Pt
    t = dk.t
    y = _title_block(dk, s, i, sl, size=30)
    if not cells:
        return
    nr, nc = len(cells), max(len(r) for r in cells)
    # the table starts 0.1 in below the title: that 0.1 is taken off its height, or a long table ended 0.1 in
    # past the bottom margin (found by the DS-M measurement, 2026-12-06)
    rh = min(0.55, (H_IN - y - 0.1 - MARGIN) / nr)
    gf = s.shapes.add_table(nr, nc, dk.In(MARGIN), dk.In(y + 0.1), dk.In(W_IN - 2 * MARGIN), dk.In(rh * nr))
    gf.name = "table:main"
    tbl = gf.table
    tbl.first_row = True
    _plain_table(gf)

    size = 16 if nr <= 8 else 14 if nr <= 11 else 12
    if nr > 13:
        dk.problems.append({"slide": i + 1, "what": "table_too_long", "detail": f"{nr} rows"})
    from pptx.enum.text import PP_ALIGN
    if dk.rtl:
        # the first column on the right: stored in reverse order (every viewer shows it the same)
        cells = [list(reversed(list(row) + [""] * (nc - len(row)))) for row in cells]
    numcols = {c for c in range(nc) if _num_col([row[c] if c < len(row) else "" for row in cells[1:]])}
    for r in range(nr):
        for c in range(nc):
            cell = tbl.cell(r, c)
            v = cells[r][c] if c < len(cells[r]) else ""
            cell.text = v
            cell.fill.solid()
            cell.fill.fore_color.rgb = dk.rgb(t["panel"] if r == 0 else t["bg"])
            cell.margin_left = cell.margin_right = Pt(6)
            for p in cell.text_frame.paragraphs:
                num = c in numcols
                p.alignment = (PP_ALIGN.LEFT if dk.rtl else PP_ALIGN.RIGHT) if num else (PP_ALIGN.RIGHT if dk.rtl else PP_ALIGN.LEFT)
                if dk.rtl and ARABIC.search("".join(r_.text for r_ in p.runs)):
                    p._p.get_or_add_pPr().set("rtl", "1")
                for run in p.runs:
                    run.font.size = Pt(size)
                    run.font.bold = r == 0 or (r == nr - 1 and nr > 2 and _looks_total(cells[r]))
                    run.font.color.rgb = dk.rgb(t["panel_ink"] if r == 0 else t["ink"])
                    run.font.name = t["body"]
            _rule(cell, t["accent"] if r == 0 else _mix(t["bg"], t["ink"], 0.25), 19050 if r == 0 else 6350)
            if not fits_at([v], (W_IN - 2 * MARGIN) / nc - 0.17, rh * 3, size, r == 0):
                dk.problems.append({"slide": i + 1, "what": "too_much_text", "detail": f"table cell {r + 1},{c + 1}"})


def _plain_table(gf):
    """No built-in table style (it paints a grid): only a rule under each row."""
    from pptx.oxml.ns import qn
    tblPr = gf._element.graphic.graphicData.tbl.tblPr
    sid = tblPr.find(qn("a:tableStyleId"))
    if sid is None:
        sid = tblPr.makeelement(qn("a:tableStyleId"), {})
        tblPr.append(sid)
    sid.text = "{2D5ABB26-0587-4C30-8999-92F81FD0307C}"  # "No Style, No Grid"


def _rule(cell, color: str, width: int):
    from pptx.oxml.ns import qn
    tcPr = cell._tc.get_or_add_tcPr()
    for side in ("a:lnL", "a:lnR", "a:lnT", "a:lnB"):
        old = tcPr.find(qn(side))
        if old is not None:
            tcPr.remove(old)
    for side in ("a:lnL", "a:lnR", "a:lnT", "a:lnB"):
        ln = tcPr.makeelement(qn(side), {"w": str(width if side == "a:lnB" else 0)})
        if side == "a:lnB":
            fill = ln.makeelement(qn("a:solidFill"), {})
            clr = fill.makeelement(qn("a:srgbClr"), {"val": color})
            fill.append(clr)
            ln.append(fill)
        else:
            ln.append(ln.makeelement(qn("a:noFill"), {}))
        # borders must come before the cell's fill in the file
        tcPr.insert(0, ln) if side == "a:lnL" else tcPr.insert(list(tcPr).index(tcPr.find(qn("a:lnL"))) + ["a:lnL", "a:lnR", "a:lnT", "a:lnB"].index(side), ln)


NUMBER = re.compile(r"[\d٠-٩.,٫٬\s%()+\-−]+(\s*[A-Za-z]{2,3})?")


def _num_col(vals) -> bool:
    """A number column: most of its filled cells are numbers (its heading follows it)."""
    filled = [str(v).strip() for v in vals if str(v).strip()]
    return bool(filled) and sum(1 for v in filled if NUMBER.fullmatch(v) and any(ch.isdigit() for ch in v)) * 2 > len(filled)


def _looks_total(row) -> bool:
    return any(re.search(r"total|الإجمالي|المجموع|اجمالي", str(x), re.I) for x in row)


def _num(v):
    if isinstance(v, bool):
        return None
    if isinstance(v, (int, float)):
        return float(v)
    s = str(v).translate(str.maketrans("٠١٢٣٤٥٦٧٨٩٫٬", "0123456789.,")).replace(",", "").strip()
    try:
        return float(s)
    except ValueError:
        return None


def pick_layout(sl: dict, i: int, n: int) -> str:
    lay = str(sl.get("layout") or "").lower()
    if lay in LAYOUTS:
        return lay
    if sl.get("chart"):
        return "chart"
    if sl.get("big"):
        return "big"
    if sl.get("steps"):
        return "process"
    if sl.get("items"):
        return "three"
    if sl.get("table"):
        return "table"
    if sl.get("left") or sl.get("right"):
        return "compare"
    if i == 0:
        return "title"
    return "bullets"


def build_deck(spec: dict, path: str, table_cells, brand_dir: str | None = None) -> dict:
    """Draw every slide. table_cells(i, rows) → the shown text of a table (formulas worked out by maker)."""
    from pptx import Presentation
    brand = load_brand(brand_dir)
    theme, notes = theme_for(spec, brand)
    prs = Presentation()
    prs.slide_width, prs.slide_height = int(W_IN * 914400), int(H_IN * 914400)
    rtl = bool(spec.get("rtl"))
    dk = Deck(prs, theme, rtl, brand, brand_dir)
    dk.charts = []
    blank = prs.slide_layouts[6]
    slides = [x for x in (spec.get("slides") or []) if isinstance(x, dict)][:200]  # maker refuses more (size check)
    for i, sl in enumerate(slides):
        lay = pick_layout(sl, i, len(slides))
        dk.layouts.append(lay)
        s = prs.slides.add_slide(blank)
        dk.ground(s)
        if lay == "table":
            lay_table(dk, s, i, sl, table_cells(i, (sl.get("table") or {}).get("rows") or []))
        else:
            globals()["lay_" + lay](dk, s, i, sl)
        if sl.get("notes"):
            s.notes_slide.notes_text_frame.text = str(sl["notes"])[:5000]
    prs.save(path)
    brief = {"theme": theme["label"], "mood": theme["mood"], "colors": ["#" + theme[k] for k in ("bg", "ink", "accent", "second")],
             "fonts": [theme["head"], theme["body"]] + ([ARABIC_FONT + " (Arabic)"] if rtl and ARABIC_FONT not in (theme["head"], theme["body"]) else []),
             "motif": theme.get("motif", "none"), "layouts": dk.layouts, "changed": notes}
    return {"brief": brief, "problems": dk.problems, "charts": dk.charts}


def logo_file(brand: dict | None, brand_dir: str | None):
    """The brand kit's logo, checked (the one place for decks, Word and PDF): a real PNG or JPEG up to 5 MB,
    a plain file in the brand folder (no link). → (path, (width, height), "png" | "jpeg") or None."""
    name = os.path.basename(str((brand or {}).get("logo") or ""))
    if not name or not brand_dir:
        return None
    f = os.path.join(brand_dir, name)
    if not (name.lower().endswith((".png", ".jpg", ".jpeg")) and os.path.isfile(f)) or os.path.islink(f) or os.path.getsize(f) > 5_000_000:
        return None
    try:
        from PIL import Image
        with Image.open(f) as im:
            im.verify()
        with Image.open(f) as im:
            kind = (im.format or "").lower()
            size = im.size
    except Exception:  # noqa: BLE001 — a broken logo is left out, never a crash
        return None
    return (f, size, kind) if kind in ("png", "jpeg") else None


def load_brand(brand_dir: str | None) -> dict:
    """DS2: the brand kit the app saved (brand.json + the logo file in the same folder)."""
    if not brand_dir:
        return {}
    f = os.path.join(brand_dir, "brand.json")
    try:
        with open(f, encoding="utf-8") as h:
            b = json.load(h)
    except (OSError, ValueError):
        return {}
    if not isinstance(b, dict):
        return {}
    cols = b.get("colors") if isinstance(b.get("colors"), dict) else {}
    return {"name": str(b.get("name") or "")[:80], "name_ar": str(b.get("name_ar") or "")[:80],
            "contact": str(b.get("contact") or "")[:160], "logo": os.path.basename(str(b.get("logo") or "")),
            "colors": {k: _hex(v) for k, v in cols.items() if k in ("bg", "ink", "accent", "second") and _hex(v)},
            "head_font": str(b.get("head_font") or ""), "body_font": str(b.get("body_font") or "")}
