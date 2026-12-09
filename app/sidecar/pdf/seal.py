"""Sign documents: the tamper seal + audit trail (helper Task 44, FULL_PLAN §9.6; idea from SignuDoc, MIT).

After signing, the app keeps a *seal* of the signed PDF:
- the SHA-256 of the whole file (exactly these bytes);
- one fingerprint per page, made from what the page SHOWS (its drawing instructions, fonts, pictures, notes), read
  through pypdf (BSD-3-Clause, already in the app) and written in one fixed order, so a plain re-save (other object
  numbers, other compression) gives the same page fingerprints;
- one fingerprint of the document's information (title, author… = "metadata").

`check()` then says:
- "same": byte for byte the signed file;
- "resaved": the bytes differ but every page and the metadata are the same (opened and saved again, nothing changed);
- "metadata_only": only the title/author/dates changed;
- "changed": with the pages that changed, were added or were removed ("changed after signing, page 3").

The audit trail (who, when, what, which pages) is a chain: each line holds the fingerprint of the line before it and
a keyed fingerprint (HMAC-SHA256) made with the laptop's own key, so a line edited, removed, moved or added by hand
is caught. The key lives in Windows' safe store (like the tester key); here it is passed in.

Honest limits:
- a page fingerprint says THAT a page changed, not what on it;
- removing the newest trail lines can't be seen from the trail alone (nothing comes after them to break). The seal
  record keeps `lines` (how many lines it had when sealed) for that; the app keeps the record beside the file;
- in Egypt, fully binding e-signatures go through licensed providers; a drawn signature is for everyday agreements.
"""
from __future__ import annotations

import hashlib
import hmac
import io
import json
from typing import Any

from pypdf import PdfReader
from pypdf.generic import (ArrayObject, BooleanObject, ByteStringObject, DictionaryObject, FloatObject,
                           IndirectObject, NameObject, NullObject, NumberObject, StreamObject, TextStringObject)

WHAT = ("created", "signed", "viewed", "sent", "verified")
# keys that point back up the tree or only describe how bytes are stored, not what is shown
_SKIP = {"/Parent", "/P", "/Length", "/Filter", "/DecodeParms", "/StructParents", "/Dest", "/Prev", "/Next", "/First", "/Last"}


def _canon(obj: Any, out: hashlib._Hash, seen: dict) -> None:
    """Feed one PDF object into `out` in a fixed form. Shared objects are written once and then referred to by the
    order they were first met (not by their object number, which a re-save may change)."""
    if isinstance(obj, IndirectObject):
        key = (obj.idnum, obj.generation)
        if key in seen:
            out.update(b"@%d;" % seen[key])
            return
        seen[key] = len(seen)
        obj = obj.get_object()
    if isinstance(obj, StreamObject):
        out.update(b"S{")
        _dict(obj, out, seen)
        data = obj.get_data()
        out.update(b"%d:" % len(data))
        out.update(data)
        out.update(b"}")
    elif isinstance(obj, DictionaryObject):
        out.update(b"D{")
        _dict(obj, out, seen)
        out.update(b"}")
    elif isinstance(obj, ArrayObject):
        out.update(b"A[")
        for x in obj:
            _canon(x, out, seen)
            out.update(b",")
        out.update(b"]")
    elif isinstance(obj, NameObject):
        out.update(b"N" + str(obj).encode("utf-8") + b";")
    elif isinstance(obj, (TextStringObject, ByteStringObject)):
        b = obj.original_bytes if isinstance(obj, TextStringObject) else bytes(obj)
        out.update(b"T%d:" % len(b) + b)
    elif isinstance(obj, BooleanObject):
        out.update(b"B1;" if obj else b"B0;")
    elif isinstance(obj, (NumberObject, FloatObject, int, float)):
        # 1, 1.0 and 1.00 are the same number; written the same way
        v = float(obj)
        out.update(b"#" + (str(int(v)) if v == int(v) else repr(round(v, 6))).encode() + b";")
    elif obj is None or isinstance(obj, NullObject):
        out.update(b"0;")
    else:
        out.update(b"?" + str(obj).encode("utf-8") + b";")


def _dict(d: DictionaryObject, out, seen) -> None:
    for k in sorted(d.keys()):
        if k in _SKIP:
            continue
        out.update(b"K" + str(k).encode("utf-8") + b"=")
        _canon(d.raw_get(k), out, seen)


def _page_print(page) -> str:
    h = hashlib.sha256()
    seen: dict = {}
    # what the page shows: its size boxes and rotation (even if inherited), its drawing, resources and notes
    for k in ("/MediaBox", "/CropBox", "/Rotate"):
        v = page.get(k) if k in page else None
        if v is None and k == "/MediaBox":
            v = page.mediabox
        h.update(k.encode() + b"=")
        _canon(v, h, seen)
    h.update(b"/Contents=")
    h.update(page.get_contents().get_data() if page.get_contents() is not None else b"")
    for k in ("/Resources", "/Annots"):
        h.update(k.encode() + b"=")
        _canon(page.raw_get(k) if k in page else page.get(k), h, seen)
    return h.hexdigest()


def _meta_print(r: PdfReader) -> str:
    h = hashlib.sha256()
    info = r.trailer.get("/Info")
    _canon(info, h, {})
    root = r.trailer["/Root"]
    if "/Metadata" in root:
        h.update(b"XMP")
        _canon(root.raw_get("/Metadata"), h, {})
    return h.hexdigest()


def fingerprint(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def seal(data: bytes) -> dict:
    """The seal of a signed PDF (kept beside the file and in the trail)."""
    r = PdfReader(io.BytesIO(data), strict=False)
    return {"file": fingerprint(data), "pages": [_page_print(p) for p in r.pages], "meta": _meta_print(r)}


def check(data: bytes, sealed: dict) -> dict:
    """Is this the PDF that was signed? See the module text for the answers."""
    if fingerprint(data) == sealed["file"]:
        return {"state": "same", "pages_changed": [], "pages_added": 0, "pages_removed": 0}
    try:
        now = seal(data)
    except Exception:
        return {"state": "unreadable", "pages_changed": [], "pages_added": 0, "pages_removed": 0}
    a, b = sealed["pages"], now["pages"]
    changed = [i + 1 for i in range(min(len(a), len(b))) if a[i] != b[i]]
    # pages that only moved are reported as changed where they now differ (an honest, simple rule)
    added, removed = max(0, len(b) - len(a)), max(0, len(a) - len(b))
    if not changed and not added and not removed:
        state = "resaved" if now["meta"] == sealed["meta"] else "metadata_only"
    else:
        state = "changed"
    return {"state": state, "pages_changed": changed, "pages_added": added, "pages_removed": removed}


# --------------------------------------------------------------------------------------------------------------
# The audit trail


def _line_mac(key: bytes, line: dict) -> tuple[str, str]:
    body = json.dumps({k: line[k] for k in ("n", "at", "who", "what", "pages", "file", "prev")},
                      ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    return hashlib.sha256(body).hexdigest(), hmac.new(key, body, hashlib.sha256).hexdigest()


def add(trail: list, key: bytes, at: str, who: str, what: str, data: bytes, pages: list[int] | None = None) -> dict:
    if what not in WHAT:
        raise ValueError("unknown step: " + what)
    line = {"n": len(trail) + 1, "at": at, "who": who, "what": what, "pages": list(pages or []),
            "file": fingerprint(data), "prev": trail[-1]["hash"] if trail else ""}
    line["hash"], line["mac"] = _line_mac(key, line)
    trail.append(line)
    return line


def broken_at(trail: list, key: bytes) -> int | None:
    """The first line (counted from 1) that is not as the laptop wrote it, or None."""
    prev = ""
    for i, line in enumerate(trail):
        try:
            h, m = _line_mac(key, line)
            ok = (line["n"] == i + 1 and line["prev"] == prev and line["what"] in WHAT and line["hash"] == h
                  and hmac.compare_digest(str(line["mac"]), m))
        except (KeyError, TypeError):
            ok = False
        if not ok:
            return i + 1
        prev = line["hash"]
    return None


def verify(data: bytes, trail: list, sealed: dict, key: bytes) -> dict:
    """The whole check: the trail first (a broken trail can't vouch for anything), then the file against the seal."""
    n = broken_at(trail, key)
    if n is not None:
        return {"state": "trail_broken", "line": n}
    if len(trail) < sealed.get("lines", 0):
        return {"state": "trail_broken", "line": len(trail) + 1}
    signed = [x for x in trail if x["what"] == "signed"]
    if not signed:
        return {"state": "not_signed"}
    res = check(data, sealed)
    res["by"], res["at"] = signed[-1]["who"], signed[-1]["at"]
    return res


def sign(data: bytes, trail: list, key: bytes, at: str, who: str, pages: list[int]) -> dict:
    """Called right after the signature picture is placed (by the PDF app): the trail line + the seal."""
    add(trail, key, at, who, "signed", data, pages)
    s = seal(data)
    s["lines"] = len(trail)
    return s
