"""DS3 + DS6: a picture of a REAL slide, read back from the saved .pptx (never from the AI's plan).

Draws what the design engine puts on a slide: the background, filled shapes and lines, text boxes (wrapped
at word gaps the same way fit.py measures them, right to left for Arabic), pictures (the crane drawings,
icons and the logo), tables and simple charts (column, bar, line, pie). The result is an SVG picture shown
inside an <img>, where it cannot run anything. Every text is escaped; only PNG/JPEG/GIF pictures are kept.

Usage from code: svg_data_urls(path, first=1) -> ["data:image/svg+xml;base64,...", ...]
"""
from __future__ import annotations

import base64
import math
import re
from xml.sax.saxutils import escape

from fit import LINE, width_in

EMU = 914400
U = 100  # SVG units per inch
ARABIC = re.compile(r"[؀-ۿݐ-ݿﭐ-﷿ﹰ-﻿]")
FONTS = "'Segoe UI', 'IBM Plex Sans', 'IBM Plex Sans Arabic', Arial, sans-serif"
PICS = {"image/png", "image/jpeg", "image/gif"}
MAX_PIC = 3_000_000
A = "{http://schemas.openxmlformats.org/drawingml/2006/main}"


def _u(emu) -> float:
    return round((emu or 0) / EMU * U, 2)


def _q(s: str) -> str:
    return escape(str(s), {'"': "&quot;"})


def _rgb(get) -> str | None:
    try:
        c = get()
        return "#" + str(c) if c is not None else None
    except Exception:  # noqa: BLE001 — no colour set (theme colour, none): left to the caller's default
        return None


def wrap(text: str, w_in: float, pt: float, bold: bool) -> list:
    """The lines a paragraph is broken into, greedy at word gaps (as fit.lines_needed counts them)."""
    words = text.split()
    if not words:
        return [""]
    out, cur = [], ""
    for wd in words:
        cand = wd if not cur else cur + " " + wd
        if cur and width_in(cand, pt, bold) > w_in:
            out.append(cur)
            cur = wd
        else:
            cur = cand
    out.append(cur)
    return out


def _text(shape, x, y, w, h) -> list:
    tf = shape.text_frame
    body = tf._txBody.find(A + "bodyPr")
    anchor = body.get("anchor", "t") if body is not None else "t"
    lines = []  # (text, size_pt, colour, bold, font, align, rtl)
    for p in tf.paragraphs:
        runs = [r for r in p.runs]
        txt = "".join(r.text for r in runs)
        f = runs[0].font if runs else None
        pt = f.size.pt if f is not None and f.size is not None else 18.0
        bold = bool(f.bold) if f is not None else False
        col = (_rgb(lambda: f.color.rgb) if f is not None else None) or "#000000"
        font = (f.name if f is not None and f.name else "")
        ppr = p._p.find(A + "pPr")
        rtl = ppr is not None and ppr.get("rtl") == "1"
        algn = (ppr.get("algn") if ppr is not None else None) or ("r" if rtl else "l")
        for ln in wrap(txt, w / U, pt, bold):
            lines.append((ln, pt, col, bold, font, algn, rtl or bool(ARABIC.search(ln))))
    total = sum(pt * LINE / 72 * U for _, pt, *_ in lines)
    top = y if anchor == "t" else (y + h - total if anchor == "b" else y + (h - total) / 2)
    out, cy = [], top
    for ln, pt, col, bold, font, algn, rtl in lines:
        lh = pt * LINE / 72 * U
        base = cy + lh * 0.80
        cy += lh
        if not ln:
            continue
        if algn == "ctr":
            ax, anc = x + w / 2, "middle"
        elif algn == "r":
            ax, anc = x + w, ("start" if rtl else "end")
        else:
            ax, anc = x, ("end" if rtl else "start")
        fam = (f"'{_q(font)}', " if font else "") + FONTS
        out.append(f'<text x="{ax:.1f}" y="{base:.1f}" font-size="{pt / 72 * U:.2f}" fill="{col}" font-weight="{700 if bold else 400}" '
                   f'font-family="{fam}" text-anchor="{anc}"{" direction=\"rtl\"" if rtl else ""}>{_q(ln)}</text>')
    return out


def _picture(shape, x, y, w, h) -> list:
    try:
        img = shape.image
        ct, blob = img.content_type, img.blob
    except Exception:  # noqa: BLE001 — a linked or broken picture is left out
        return []
    if ct not in PICS or len(blob) > MAX_PIC:
        return []
    xfrm = shape._element.spPr.find(A + "xfrm")
    flip = xfrm is not None and xfrm.get("flipH") == "1"
    tr = f' transform="translate({2 * x + w:.1f},0) scale(-1,1)"' if flip else ""
    data = base64.b64encode(blob).decode()
    return [f'<image x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" preserveAspectRatio="xMidYMid meet"{tr} href="data:{ct};base64,{data}"/>']


def _table(shape, x, y, w, h) -> list:
    tb = shape.table
    out = []
    cw = [_u(c.width) for c in tb.columns]
    rh = [_u(r.height) for r in tb.rows]
    cy = y
    for ri, row in enumerate(tb.rows):
        cx = x
        for ci, cell in enumerate(row.cells):
            fill = None
            try:
                if cell.fill.type == 1:
                    fill = _rgb(lambda: cell.fill.fore_color.rgb)
            except Exception:  # noqa: BLE001
                fill = None
            if fill:
                out.append(f'<rect x="{cx:.1f}" y="{cy:.1f}" width="{cw[ci]:.1f}" height="{rh[ri]:.1f}" fill="{fill}"/>')
            out += _text(cell, cx + 8, cy + 6, max(cw[ci] - 16, 1), max(rh[ri] - 12, 1))
            cx += cw[ci]
        cy += rh[ri]
    return out


def fmt_num(v: float, fmt: str) -> str:
    """A value as the chart's number format shows it: "#,##0.000" → 1,200.000; "#,##0.##" → 1,200.5."""
    pct = fmt.endswith("%")
    if pct:
        v, fmt = v * 100, fmt[:-1]
    dec = fmt.split(".", 1)[1] if "." in fmt else ""
    need, opt = dec.count("0"), dec.count("#")
    s = f"{v:,.{need + opt}f}" if "," in fmt else f"{v:.{need + opt}f}"
    if opt and "." in s:
        whole, frac = s.split(".")
        frac = frac[:need] + frac[need:].rstrip("0")
        s = whole + ("." + frac if frac else "")
    return s + ("%" if pct else "")


def _chart(shape, x, y, w, h, ink: str, bg: str) -> list:
    try:
        ch = shape.chart
        plot = ch.plots[0]
        cats = [str(c) for c in plot.categories]
        ser = list(plot.series)
        vals = [float(v or 0) for v in ser[0].values] if ser else []
        kind = str(ch.chart_type)
    except Exception:  # noqa: BLE001 — a chart the picture can't read: a plain frame is drawn
        return [f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" fill="none" stroke="{ink}" stroke-opacity=".3"/>']
    tc = _rgb(lambda: ch.font.color.rgb) or ink
    fmt, labels = "#,##0.##", False
    try:
        labels = plot.has_data_labels
        fmt = plot.data_labels.number_format or fmt
    except Exception:  # noqa: BLE001
        pass
    def colour(i):
        return _rgb(lambda: ser[0].points[i].format.fill.fore_color.rgb) or "#888888"
    out, n = [], max(len(vals), 1)
    top = max(max(vals, default=0), 1e-9)
    small = 14 / 72 * U
    txt = lambda tx, ty, t, anc="middle": f'<text x="{tx:.1f}" y="{ty:.1f}" font-size="{small:.1f}" fill="{tc}" text-anchor="{anc}" font-family="{FONTS}">{_q(t)}</text>'
    if "PIE" in kind or "DOUGHNUT" in kind:
        cx, cy, r = x + w * 0.4, y + h / 2, min(w * 0.8, h) / 2 * 0.9
        tot = sum(v for v in vals if v > 0) or 1
        a0 = -math.pi / 2
        for i, v in enumerate(vals):
            a1 = a0 + 2 * math.pi * max(v, 0) / tot
            big = 1 if a1 - a0 > math.pi else 0
            out.append(f'<path d="M{cx:.1f},{cy:.1f} L{cx + r * math.cos(a0):.1f},{cy + r * math.sin(a0):.1f} A{r:.1f},{r:.1f} 0 {big} 1 {cx + r * math.cos(a1):.1f},{cy + r * math.sin(a1):.1f} Z" fill="{colour(i)}"/>')
            a0 = a1
        if "DOUGHNUT" in kind:
            out.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r * 0.5:.1f}" fill="{bg}"/>')
        for i, c in enumerate(cats[:8]):
            ly = y + h * 0.2 + i * small * 1.6
            out.append(f'<rect x="{x + w * 0.8:.1f}" y="{ly - small * 0.8:.1f}" width="{small:.1f}" height="{small:.1f}" fill="{colour(i)}"/>')
            out.append(txt(x + w * 0.8 + small * 1.4, ly, c[:18], "start"))
        return out
    rev = False
    try:
        rev = bool(ch.category_axis.reverse_order)
    except Exception:  # noqa: BLE001
        pass
    order = list(range(len(vals)))[::-1] if rev else list(range(len(vals)))
    gx, gy, gw, gh = x + 0.04 * w, y + 0.1 * h, 0.92 * w, 0.78 * h
    if "LINE" in kind:
        lc = _rgb(lambda: ser[0].format.line.color.rgb) or "#888888"
        pts = [(gx + gw * (k + .5) / n, gy + gh - gh * max(vals[i], 0) / top) for k, i in enumerate(order)]
        out.append(f'<polyline points="{" ".join(f"{a:.1f},{b:.1f}" for a, b in pts)}" fill="none" stroke="{lc}" stroke-width="5"/>')
        for (a, b), i in zip(pts, order):
            out.append(f'<circle cx="{a:.1f}" cy="{b:.1f}" r="6" fill="{lc}"/>')
            if labels:
                out.append(txt(a, b - small * 0.6, fmt_num(vals[i], fmt)))
    elif "BAR" in kind and "COLUMN" not in kind:
        lw = 0.22 * w
        bh = gh / n * 0.62
        for k, i in enumerate(order):
            by = gy + gh * (n - 1 - k) / n + bh * .3  # PowerPoint draws the first bar at the bottom
            bw = (gw - lw - small * 5) * max(vals[i], 0) / top
            out.append(txt(gx + lw - small * 0.5, by + bh / 2 + small * 0.35, cats[i][:22] if i < len(cats) else "", "end"))
            out.append(f'<rect x="{gx + lw:.1f}" y="{by:.1f}" width="{bw:.1f}" height="{bh:.1f}" fill="{colour(i)}"/>')
            if labels:
                out.append(txt(gx + lw + bw + small * 0.4, by + bh / 2 + small * 0.35, fmt_num(vals[i], fmt), "start"))
        return out
    else:
        bw = gw / n * 0.62
        for k, i in enumerate(order):
            bh = gh * max(vals[i], 0) / top
            bx = gx + gw * k / n + (gw / n - bw) / 2
            out.append(f'<rect x="{bx:.1f}" y="{gy + gh - bh:.1f}" width="{bw:.1f}" height="{bh:.1f}" fill="{colour(i)}"/>')
            if labels:
                out.append(txt(bx + bw / 2, gy + gh - bh - small * 0.4, fmt_num(vals[i], fmt)))
    for k, i in enumerate(order[:12]):
        out.append(txt(gx + gw * (k + .5) / n, gy + gh + small * 1.3, cats[i][:18] if i < len(cats) else ""))
    return out


def slide_svg(prs, slide) -> str:
    W, H = _u(prs.slide_width), _u(prs.slide_height)
    bg = "#FFFFFF"
    try:
        if slide.background.fill.type == 1:
            bg = _rgb(lambda: slide.background.fill.fore_color.rgb) or bg
    except Exception:  # noqa: BLE001
        pass
    ink = "#000000" if bg.upper() > "#888888" else "#FFFFFF"
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}">',
           f'<rect width="{W}" height="{H}" fill="{bg}"/>']
    for shp in slide.shapes:
        x, y, w, h = _u(shp.left), _u(shp.top), _u(shp.width), _u(shp.height)
        st = shp.shape_type
        if st == 9 or shp.__class__.__name__ == "Connector":  # a line
            col = _rgb(lambda: shp.line.color.rgb) or ink
            wd = max(_u(shp.line.width), 0.8)
            out.append(f'<line x1="{_u(shp.begin_x)}" y1="{_u(shp.begin_y)}" x2="{_u(shp.end_x)}" y2="{_u(shp.end_y)}" stroke="{col}" stroke-width="{wd:.2f}"/>')
            continue
        if st == 13:
            out += _picture(shp, x, y, w, h)
            continue
        if getattr(shp, "has_table", False) and shp.has_table:
            out += _table(shp, x, y, w, h)
            continue
        if getattr(shp, "has_chart", False) and shp.has_chart:
            out += _chart(shp, x, y, w, h, ink, bg)
            continue
        if st == 1:  # a filled shape
            fill = None
            try:
                if shp.fill.type == 1:
                    fill = _rgb(lambda: shp.fill.fore_color.rgb)
            except Exception:  # noqa: BLE001
                fill = None
            if fill:
                kind = str(getattr(shp, "auto_shape_type", ""))
                if "OVAL" in kind:
                    out.append(f'<ellipse cx="{x + w / 2:.1f}" cy="{y + h / 2:.1f}" rx="{w / 2:.1f}" ry="{h / 2:.1f}" fill="{fill}"/>')
                else:
                    rx = min(w, h) * 0.08 if "ROUNDED" in kind else 0
                    out.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{rx:.1f}" fill="{fill}"/>')
        if getattr(shp, "has_text_frame", False) and shp.has_text_frame and shp.text_frame.text.strip():
            out += _text(shp, x, y, w, h)
    out.append("</svg>")
    return "".join(out)


def svg_data_urls(path: str, first: int = 1) -> list:
    """Pictures of the first `first` slides of a saved deck, as data: URLs for an <img>."""
    from pptx import Presentation
    prs = Presentation(path)
    out = []
    for slide in list(prs.slides)[:max(first, 0)]:
        svg = slide_svg(prs, slide)
        out.append("data:image/svg+xml;base64," + base64.b64encode(svg.encode("utf-8")).decode())
    return out
