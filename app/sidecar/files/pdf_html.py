"""PDF-U1 (Ali's ticks 2026-12-06): every PDF is printed by a browser engine, like Claude makes good PDFs.

The AI's spec (title, headings, paragraphs, bullets, tables) becomes one HTML page here. Every text is
escaped (the spec is data, never HTML or code); a Content-Security-Policy lets the page load nothing but
the app's own fonts (IBM Plex Sans + Plex Sans Arabic, OFL, in ./fonts). The browser engine (Microsoft
Edge on Windows, the same engine as the app's WebView2; Chromium while developing) shapes Arabic and
lays it out right to left, then prints the page to PDF.
"""
from __future__ import annotations

import html
import os
import pathlib
import re
import subprocess
import sys

FONTS = pathlib.Path(__file__).resolve().parent / "fonts"
ARABIC = re.compile(r"[؀-ۿݐ-ݿﭐ-﷿ﹰ-﻿]")
LATIN = re.compile(r"[A-Za-z]")
NUMBER = re.compile(r"^[\s+\-−(]*[\d٠-٩][\d٠-٩.,٫٬\s%]*\)?\s*(KWD|EGP|USD|SAR|AED|EUR|GBP|KD|LE)?$", re.I)
HEX = re.compile(r"^#[0-9a-fA-F]{6}$")
PRINT_WAIT = 40


def is_rtl(spec: dict, texts: list) -> bool:
    """Right to left when the spec says so, or when more of its letters are Arabic than Latin."""
    if spec.get("rtl"):
        return True
    joined = " ".join(texts)
    return len(ARABIC.findall(joined)) > len(LATIN.findall(joined))


def _font_css() -> str:
    out = []
    for fam, files in (("Plex", ("ibm-plex-sans-latin-400-normal.woff2", "ibm-plex-sans-latin-600-normal.woff2")),
                       ("PlexArabic", ("ibm-plex-sans-arabic-arabic-400-normal.woff2", "ibm-plex-sans-arabic-arabic-600-normal.woff2"))):
        for weight, f in zip((400, 600), files):
            out.append(f"@font-face{{font-family:{fam};font-weight:{weight};src:url('{(FONTS / f).as_uri()}') format('woff2')}}")
    return "".join(out)


def _cell(text: str, head: bool, num_col: bool, bold: bool) -> str:
    tag = "th" if head else "td"
    t = html.escape(text)
    cls = (["n"] if num_col else []) + (["b"] if bold else [])
    c = f' class="{" ".join(cls)}"' if cls else ""
    if text and NUMBER.match(text):
        return f'<{tag}{c}><bdi dir="ltr">{t}</bdi></{tag}>'
    return f'<{tag}{c} dir="auto">{t}</{tag}>'


def number_columns(rows: list, head: bool) -> set:
    """A column is a number column when most of its filled body cells are numbers."""
    body = rows[1:] if head else rows
    out = set()
    for c in range(max((len(r) for r in rows), default=0)):
        vals = [str(r[c][0] if isinstance(r[c], tuple) else r[c]) for r in body if c < len(r)]
        vals = [v for v in vals if v.strip()]
        if vals and sum(1 for v in vals if NUMBER.match(v)) * 2 > len(vals):
            out.add(c)
    return out


TOTAL = re.compile(r"^\s*(grand\s+)?(sub\s*-?\s*)?total|^\s*(ال)?(إ|ا)جمال[يى]|^\s*(ال)?مجموع", re.I)


def _band(spec: dict, look: dict, logo_url: str) -> str:
    """DS-W: the header band of the approved mock-up: logo, brand name (small), the title."""
    e = html.escape
    name = look.get("name_ar") if spec.get("rtl") and look.get("name_ar") else look.get("name")
    parts = []
    if logo_url:
        parts.append(f'<img class="lg" alt="" src="{e(logo_url)}">')
    if name:
        parts.append(f'<small dir="auto">{e(str(name)[:80])}</small>')
    if spec.get("title"):
        parts.append(f'<b dir="auto">{e(str(spec["title"])[:300])}</b>')
    return f'<header class="band">{"".join(parts)}</header>' if parts else ""


def html_doc(spec: dict, tables: list, rtl: bool, look: dict | None = None, logo_url: str = "") -> str:
    """tables: for each table block in order, its rows of (shown text, bold) (formulas already worked out).
    look: design.paper_look (DS-W); without it the page is the plain one of PDF-U1. logo_url: a data: picture."""
    accent = spec.get("accent") if isinstance(spec.get("accent"), str) and HEX.match(spec["accent"]) else "#946b00"
    e = html.escape
    body, ti = [], 0
    if look:
        body.append(_band(spec, look, logo_url))
    elif spec.get("title"):
        body.append(f'<h1 dir="auto">{e(str(spec["title"])[:300])}</h1>')
    for b in spec.get("blocks") or []:
        if not isinstance(b, dict):
            continue
        if "h1" in b:
            body.append(f'<h1 dir="auto">{e(str(b["h1"])[:300])}</h1>')
        elif "h2" in b:
            body.append(f'<h2 dir="auto">{e(str(b["h2"])[:300])}</h2>')
        elif "p" in b:
            body.append(f'<p dir="auto">{e(str(b["p"]))}</p>')
        elif "bullets" in b:
            body.append("<ul>" + "".join(f'<li dir="auto">{e(str(x))}</li>' for x in (b["bullets"] or [])[:500]) + "</ul>")
        elif "table" in b:
            rows = tables[ti] if ti < len(tables) else []
            ti += 1
            if not rows:
                continue
            head = bool((b.get("table") or {}).get("header", True))
            ncols = number_columns(rows, head)
            trs = []
            for i, row in enumerate(rows):
                cells = [(x if isinstance(x, tuple) else (x, False)) for x in row]
                filled = [str(v) for v, _ in cells if str(v).strip()]
                tot = bool(look) and i > 0 and bool(filled) and (TOTAL.match(filled[0]) is not None or all(bd for v, bd in cells if str(v).strip()))
                trs.append(("<tr class=\"tot\">" if tot else "<tr>") + "".join(_cell(str(v), head and i == 0, j in ncols, bool(bd)) for j, (v, bd) in enumerate(cells)) + "</tr>")
            body.append("<table>" + "".join(trs) + "</table>")
    if look:
        foot = str(look.get("contact") or "")[:160]
        body.append('<footer class="end">' + (f'<bdi>{e(foot)}</bdi>' if foot else "") + "</footer>")
    fam = "PlexArabic,Plex" if rtl else "Plex,PlexArabic"
    css = (_font_css() +
           "@page{size:A4;margin:16mm 15mm}"
           f"body{{font-family:{fam},sans-serif;font-size:11pt;line-height:1.5;color:#14232a;margin:0}}"
           f"h1{{font-size:20pt;font-weight:600;margin:0 0 8pt;color:{accent}}}"
           "h2{font-size:14pt;font-weight:600;margin:14pt 0 6pt}p{margin:0 0 8pt}ul{margin:0 0 8pt;padding-inline-start:18pt}"
           "table{width:100%;border-collapse:collapse;margin:6pt 0 10pt;table-layout:auto}"
           "th,td{padding:4pt 6pt;border-bottom:0.6pt solid #c9d1d3;text-align:start;vertical-align:top;overflow-wrap:anywhere}"
           f"th{{font-weight:600;background:#f4efe2;border-bottom:1pt solid {accent}}}"
           "td.n,th.n{white-space:nowrap;font-variant-numeric:tabular-nums}html[dir=rtl] .n{text-align:left}html[dir=ltr] .n{text-align:right}td.b,th.b{font-weight:600}"
           "tr{break-inside:avoid}")
    if look:
        h = {k: "#" + str(look[k]) for k in ("head", "band", "band_ink", "small", "rule", "total", "total_ink")}
        css += ("html{-webkit-print-color-adjust:exact;print-color-adjust:exact}"
                f".band{{background:{h['band']};color:{h['band_ink']};padding:18pt 20pt 16pt;margin:0 0 14pt;border-radius:3pt;position:relative;min-height:30pt}}"
                f".band small{{display:block;font-size:9pt;color:{h['small']};margin-bottom:4pt}}"
                ".band b{display:block;font-size:20pt;font-weight:600;line-height:1.25}"
                ".band .lg{position:absolute;inset-inline-end:20pt;top:16pt;max-width:56pt;max-height:40pt}"
                ".band:has(.lg) small,.band:has(.lg) b{margin-inline-end:70pt}"
                f"h1{{color:{h['head']}}}h2{{color:{h['head']}}}"
                f"th{{background:none;color:#4b5258;border-bottom:1.4pt solid {h['rule']}}}"
                f"tr.tot td{{font-weight:600;background:{h['total']};color:{h['total_ink']};border-bottom:0}}"
                f".end{{margin-top:16pt;border-top:2.4pt solid {h['rule']};padding-top:5pt;font-size:8.5pt;color:#4b5258}}")
    csp = "default-src 'none'; font-src file:; img-src data:; style-src 'unsafe-inline'"
    lang, d = ("ar", "rtl") if rtl else ("en", "ltr")
    title = e(str(spec.get("title") or "")[:200])
    return (f'<!DOCTYPE html><html lang="{lang}" dir="{d}"><head><meta charset="utf-8">'
            f'<meta http-equiv="Content-Security-Policy" content="{csp}"><title>{title}</title>'
            f"<style>{css}</style></head><body>{''.join(body)}</body></html>")


class PrintError(Exception):
    pass


def print_pdf(browser: str, html_path: str, pdf_path: str) -> None:
    """Print one HTML file to PDF with the browser engine. No network, no profile left behind."""
    if not browser or not os.path.isfile(browser):
        raise PrintError("pdf_engine")
    profile = os.path.join(os.path.dirname(pdf_path), "_profile")
    args = [browser, "--headless", "--disable-gpu", "--no-first-run", "--disable-extensions",
            "--disable-background-networking", "--no-pdf-header-footer", f"--user-data-dir={profile}",
            f"--print-to-pdf={pdf_path}", pathlib.Path(html_path).resolve().as_uri()]
    if sys.platform.startswith("linux") and hasattr(os, "geteuid") and os.geteuid() == 0:
        args.insert(1, "--no-sandbox")  # only for the developer container, which runs as root
    try:
        subprocess.run(args, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                       timeout=PRINT_WAIT, check=False)
    except subprocess.TimeoutExpired as ex:
        raise PrintError("pdf_engine_slow") from ex
    finally:
        import shutil
        shutil.rmtree(profile, ignore_errors=True)
    if not os.path.isfile(pdf_path) or os.path.getsize(pdf_path) < 100:
        raise PrintError("pdf_engine_failed")
