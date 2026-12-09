"""Sign documents (Ali's OK'd combined page SD1–SD6, 2026-12-09): what is kept after signing, and the checks.

Built on `seal.py` (the per-page seal + key-signed trail, Lesson 101). This file is the ONE place that decides:
- `record_signing`: right after a signed copy is saved, its seal and a "signed" trail line (who, when, which pages)
  are kept in the app's data (`<store>/signed/<id>.json`), never inside the PDF (SD3, RC3);
- `match`: which signed document a PDF is, and whether it is the same, re-saved, metadata-only or changed (with
  pages) — used when a PDF opens (SD4) and for PDFs dropped on "Check PDFs" (SD5);
- `add_copy`: the copy with the signing record as its last page (only when Ali ticks it, SD3) is kept as a second
  accepted form of the same signed document, so that copy is "same as signed", not "changed: a page was added";
- `choose_spot`: where the signature goes, from the places the words "Signature" / "التوقيع"… are (SD2, PL1).

How a PDF is matched to a signed document (an honest, simple rule):
1. the exact bytes of a signed copy (or its record-page copy) → that document;
2. else the document sharing the most page fingerprints with it, if at least half of the smaller page count is
   shared (a changed page or two still matches; an unrelated PDF with one blank page in common does not);
3. else a signed document with the same file name (a one-page contract with its only page changed);
4. else "not_signed" (not a file signed in this app). Ties: the newest signing.
0. (first of all) the exact file it was signed FROM → "before_signing" (the unsigned original, not a change).

The key that signs the trail lines is made once per laptop (`<store>/signed/key`, 32 random bytes) and never leaves
it. Honest limit: someone with the laptop's files could rewrite records; the trail catches edits by hand, not that.
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import secrets

import seal as S

DIR = "signed"
WORDS = ("signature", "signed by", "sign here", "authorised signature", "authorized signature",
         "التوقيع", "توقيع", "الإمضاء", "الامضاء", "امضاء", "إمضاء")
SPOT_W, SPOT_H, GAP, EDGE = 150.0, 44.0, 8.0, 18.0


def _dir(store: str) -> str:
    d = os.path.join(store, DIR)
    os.makedirs(d, exist_ok=True)
    return d


def key(store: str) -> bytes:
    """The laptop's own key for the trail (made the first time)."""
    p = os.path.join(_dir(store), "key")
    try:
        with open(p, "rb") as f:
            k = f.read()
        if len(k) == 32:
            return k
    except OSError:
        pass
    k = secrets.token_bytes(32)
    tmp = p + ".tmp"
    with open(tmp, "wb") as f:
        f.write(k)
    try:
        os.chmod(tmp, 0o600)
    except OSError:
        pass
    os.replace(tmp, p)
    return k


def _save(store: str, rec: dict) -> None:
    p = os.path.join(_dir(store), rec["rid"] + ".json")
    tmp = p + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(rec, f, ensure_ascii=False)
    os.replace(tmp, p)


def records(store: str) -> list:
    """Every signing kept on this laptop, newest first (unreadable records are skipped, never trusted)."""
    d = _dir(store)
    out = []
    for n in os.listdir(d):
        if not n.endswith(".json"):
            continue
        try:
            with open(os.path.join(d, n), encoding="utf-8") as f:
                r = json.load(f)
            if isinstance(r, dict) and isinstance(r.get("seal"), dict) and isinstance(r.get("trail"), list):
                out.append(r)
        except (OSError, ValueError):
            continue
    out.sort(key=lambda r: (str(r.get("at", "")), str(r.get("rid", ""))), reverse=True)
    return out


def record_signing(store: str, data: bytes, name: str, pages: list, at: str, who: str = "Ali", source: str = "",
                   src_data: bytes | None = None) -> dict:
    """Keep the seal + the "signed" line of a signed copy (pages counted from 1). `source`: the SHA-256 of the file
    it was signed from, so opening that unsigned file again says "before signing", not "changed after signing".
    `src_data`: that file's bytes, for the "created" line. Signing the very same copy again adds a line to its record
    (the record is never reset)."""
    k = key(store)
    rid = S.fingerprint(data)[:20]
    old = next((r for r in records(store) if r.get("rid") == rid and S.broken_at(r["trail"], k) is None), None)
    trail: list = old["trail"] if old else []
    if not old and src_data is not None:
        S.add(trail, k, at, who, "created", src_data, [])  # the file it was made from, as it was
    sealed = S.sign(data, trail, k, at, who, sorted({int(p) for p in pages}))
    rec = {"rid": rid, "name": name, "at": at, "who": who, "pages": trail[-1]["pages"], "seal": sealed,
           "copies": old.get("copies", []) if old else [], "trail": trail,
           "source": source or (S.fingerprint(src_data) if src_data is not None else "") or (old or {}).get("source", "")}
    _save(store, rec)
    return rec


def add_copy(store: str, rec: dict, data: bytes, at: str, what: str = "record_page") -> dict:
    """Another accepted form of the same signed document (the copy with the signing record page)."""
    s = S.seal(data)
    rec.setdefault("copies", []).append({"what": what, "at": at, "seal": s})
    _save(store, rec)
    return rec


def note_check(store: str, rec: dict, data: bytes, at: str, who: str = "Ali") -> None:
    """A "verified" line when Ali checks a file on purpose (SD5); opening (SD4) adds nothing."""
    S.add(rec["trail"], key(store), at, who, "verified", data, [])
    rec["seal"]["lines"] = max(rec["seal"].get("lines", 0), len(rec["trail"]))
    _save(store, rec)


def _stem(name: str) -> str:
    n = " ".join(os.path.basename(str(name)).casefold().split())  # extra spaces, tabs, a space before ".pdf"
    n = re.sub(r"\s*\.pdf$", "", n)
    n = re.sub(r"(\s*\((?:(?:edited|signed|notes)(?: \d+)?|\d+)\))+$", "", n)
    return n.strip()


def match(recs: list, data: bytes, name: str, k: bytes) -> dict:
    """Which signed document this is, and how it compares (see the module text). Never raises."""
    fp = S.fingerprint(data)
    for r in recs:
        if r.get("source") == fp:
            return {"state": "before_signing", "record": _about(r)}
    for r in recs:
        forms = [r["seal"]] + [c["seal"] for c in r.get("copies", []) if isinstance(c, dict) and isinstance(c.get("seal"), dict)]
        for s in forms:
            if s.get("file") == fp:
                return _result(r, data, s, k)
    try:
        now = S.seal(data)
    except Exception:  # noqa: BLE001 — not a PDF we can read
        return {"state": "unreadable"}
    best, best_key = None, None
    mine = now["pages"]
    for r in recs:
        forms = [r["seal"]] + [c["seal"] for c in r.get("copies", []) if isinstance(c, dict) and isinstance(c.get("seal"), dict)]
        for s in forms:
            theirs = s.get("pages", [])
            shared = len(set(mine) & set(theirs))
            need = max(1, (min(len(mine), len(theirs)) + 1) // 2)
            if shared < need:
                continue
            same_place = sum(1 for a, b in zip(mine, theirs) if a == b)
            kk = (shared, same_place, str(r.get("at", "")))
            if best_key is None or kk > best_key:
                best, best_key = (r, s), kk
    if best is None:
        st = _stem(name)
        named = [r for r in recs if st and _stem(r.get("name", "")) == st]
        if named:
            best = (named[0], named[0]["seal"])
    if best is None:
        return {"state": "not_signed"}
    return _result(best[0], data, best[1], k)


def _about(rec: dict) -> dict:
    out = {"rid": rec["rid"], "name": rec.get("name", ""), "at": rec.get("at", ""), "who": rec.get("who", ""), "pages": rec.get("pages", [])}
    p = rec.get("path", "")
    if isinstance(p, str) and p and os.path.isfile(p):  # SD4: the signed copy one click away (Rust gives it an id)
        out["path"] = p
    return out


def set_path(store: str, rec: dict, path: str) -> None:
    """Where the signed copy was saved (only ever shown to the screen as an id, inside the app's PDF folder)."""
    rec["path"] = path
    _save(store, rec)


def _result(rec: dict, data: bytes, sealed: dict, k: bytes) -> dict:
    n = S.broken_at(rec["trail"], k)
    lines = rec["seal"].get("lines", 0)
    about = _about(rec)
    if n is not None or len(rec["trail"]) < lines:
        return {"state": "trail_broken", "line": n if n is not None else len(rec["trail"]) + 1, "record": about}
    res = S.check(data, sealed)
    res["record"] = about
    return res


def trail_view(rec: dict) -> list:
    """The signing record as the screen shows it: when, what, who, pages (no fingerprints or keys)."""
    return [{"n": x.get("n"), "at": x.get("at"), "what": x.get("what"), "who": x.get("who"), "pages": x.get("pages", [])}
            for x in rec.get("trail", []) if isinstance(x, dict)]


# ---------------------------------------------------------------- SD2 / PL1: where the signature goes
def choose_spot(hits: list, sizes: list) -> dict | None:
    """From the places of signature words ([{page, rects:[[l,t,r,b]…], text}], points, top-left of the page as seen)
    and the page sizes ([[w, h]…]): the LAST such place in the document (signatures come at the end), the signature
    to the right of the word if it fits on the page, else just under it. None when there is no word."""
    best = None
    for h in hits:
        try:
            p = int(h["page"])
            r = [float(v) for v in h["rects"][-1]]
            w, ht = (float(v) for v in sizes[p])
        except (KeyError, IndexError, TypeError, ValueError):
            continue
        k = (p, r[3], r[2])
        if best is None or k > best[0]:
            best = (k, p, r, w, ht, str(h.get("word", h.get("text", ""))).strip()[:40])
    if best is None:
        return None
    _, p, (l, t, r, b), w, ht, text = best
    cy = (t + b) / 2
    if r + GAP + SPOT_W <= w - EDGE:
        x0, y0 = r + GAP, cy - SPOT_H / 2
    else:
        x0, y0 = l, b + 4
    x0 = max(EDGE, min(x0, w - EDGE - SPOT_W))
    y0 = max(EDGE, min(y0, ht - EDGE - SPOT_H))
    return {"page": p, "rect": [round(x0, 2), round(y0, 2), round(x0 + SPOT_W, 2), round(y0 + SPOT_H, 2)], "label": text}


def record_html(rec: dict, name: str) -> str:
    """The signing record as one printable page (SD3): plain table, the fingerprint of the signed pages."""
    import html as H
    rows = "".join(
        f"<tr><td>{H.escape(str(x['at']).replace('T', ' '))}</td><td>{H.escape(str(x['what']).capitalize())}</td>"
        f"<td>{H.escape(str(x['who']))}</td><td>{H.escape(', '.join(str(p) for p in x['pages']) or '—')}</td></tr>"
        for x in trail_view(rec))
    fp = hashlib.sha256("".join(rec["seal"]["pages"]).encode()).hexdigest()
    n = len(rec["seal"]["pages"])
    return f"""<!DOCTYPE html><html><head><meta charset="utf-8"><style>
@page{{size:A4;margin:22mm}}body{{font:11pt "Segoe UI","IBM Plex Sans","Noto Sans Arabic",Arial,sans-serif;color:#111}}
h1{{font-size:16pt;margin:0 0 4mm}}table{{border-collapse:collapse;width:100%;margin-top:6mm}}
td,th{{border-bottom:1px solid #bbb;padding:2mm 3mm;text-align:start}}th{{font-size:9pt;color:#555}}.m{{font-family:Consolas,monospace;font-size:8.5pt;word-break:break-all}}
</style></head><body><h1>Signing record</h1><div dir="auto">{H.escape(name)}</div>
<p>Pages 1–{n} are sealed. Fingerprint of the signed pages:</p><p class="m">{fp}</p>
<table><tr><th>When</th><th>What</th><th>Who</th><th>Pages</th></tr>{rows}</table>
<p style="font-size:9pt;color:#555;margin-top:8mm">Made by Super App on this laptop. This shows whether the file was changed after signing; it is not a licensed e-signature.</p>
</body></html>"""
