"""Folder organizer engine (helper Task 42, FULL_PLAN §8: "shows the plan first, keeps an undo log, never deletes").

plan → apply → undo:
- `plan(folder, rule)` only looks: a list of moves of the files directly in `folder` into sub-folders of it (by type,
  by date, or by Ali's own rules). Nothing changes yet; the screen shows this list first.
- `apply(plan, log)` writes the undo log FIRST, then moves one file at a time and writes each result into the log at
  once (so a crash halfway can still be undone). A move never overwrites: if the name is taken (now or by an earlier
  move, letters' case ignored, as Windows does) the file becomes "name (2).ext". Nothing is ever deleted or copied.
  A file that is open in another program (Windows refuses the move), gone, changed since the plan, a link, or a
  folder is skipped and said so.
- `undo(log)` puts every moved file back where it was, checks its SHA-256 is the same as before, and removes only
  the empty folders the organizer itself made. If something now sits where a file was, that file stays where it is
  and is reported (never overwritten).
Long paths (> 260 characters) on Windows use the "\\\\?\\" form so they still move.
"""
from __future__ import annotations

import hashlib
import json
import os
import sys
import time
from datetime import datetime

TYPES = {
    "PDFs": {".pdf"},
    "Documents": {".doc", ".docx", ".txt", ".rtf", ".odt", ".md"},
    "Spreadsheets": {".xls", ".xlsx", ".xlsm", ".csv", ".ods"},
    "Presentations": {".ppt", ".pptx", ".odp"},
    "Images": {".jpg", ".jpeg", ".png", ".gif", ".webp", ".heic", ".bmp", ".tif", ".tiff", ".svg"},
    "Videos": {".mp4", ".mov", ".avi", ".mkv", ".webm", ".3gp"},
    "Audio": {".mp3", ".wav", ".m4a", ".ogg", ".opus", ".aac", ".flac"},
    "Archives": {".zip", ".rar", ".7z", ".tar", ".gz"},
    "Installers": {".exe", ".msi", ".apk"},
}


def _long(p: str) -> str:
    if os.name == "nt" and len(p) >= 248 and not p.startswith("\\\\?\\"):
        return "\\\\?\\" + os.path.abspath(p)
    return p


def sha256(path: str) -> str:
    h = hashlib.sha256()
    with open(_long(path), "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def kind_of(name: str) -> str:
    ext = os.path.splitext(name)[1].lower().strip()
    return next((k for k, v in TYPES.items() if ext in v), "Other")


def target(name: str, st: os.stat_result, rule: dict) -> str | None:
    """The sub-folder a file should go to, or None to leave it."""
    how = rule.get("by", "type")
    if how == "type":
        return kind_of(name)
    if how == "date":
        d = datetime.fromtimestamp(st.st_mtime)
        return f"{d.year:04d}{os.sep}{d.month:02d}"
    if how == "rules":
        low = " ".join(name.casefold().split())
        for r in rule.get("rules", []):
            words = [w.casefold() for w in r.get("name_has", [])]
            exts = {e.lower() for e in r.get("ext", [])}
            if (not words or any(w in low for w in words)) and (not exts or os.path.splitext(low)[1] in exts):
                return r["to"]
        return rule.get("else")
    if how == "groups":  # OR1: the AI's groups (Ali may rename them or move files between them first)
        g = rule.get("groups", {}).get(name)
        return clean_group(g) if g else None
    raise ValueError("rule 'by' must be type, date, rules or groups")


RESERVED = {"con", "prn", "aux", "nul", *(f"com{i}" for i in range(1, 10)), *(f"lpt{i}" for i in range(1, 10))}


def clean_group(name) -> str | None:
    """A group's folder name that is safe on Windows: no slashes or reserved signs, no "..", not a device name."""
    if not isinstance(name, str):
        return None
    n = "".join(c for c in name if c >= " " and c not in '\\/:*?"<>|').strip().strip(".").strip()
    n = " ".join(n.split())[:60].strip()
    if not n or n in (".", ".."):
        return None
    if n.split(".")[0].casefold() in RESERVED:
        n = n + "_"
    return n


def _free(name: str, taken: set) -> str:
    """name, or "name (2).ext", "name (3).ext"… not in `taken` (compared without case)."""
    stem, ext = os.path.splitext(name)
    cand, n = name, 1
    while cand.casefold() in taken:
        n += 1
        cand = f"{stem} ({n}){ext}"
    return cand


def plan(folder: str, rule: dict) -> dict:
    folder = os.path.abspath(folder)
    entries = sorted(os.scandir(folder), key=lambda e: (e.name.casefold(), e.name))
    names_here = {e.name.casefold() for e in entries}
    moves, skipped, taken_in = [], [], {}
    for e in entries:
        if e.is_symlink():
            skipped.append({"name": e.name, "why": "link"})
            continue
        if not e.is_file():
            continue
        st = e.stat()
        sub = target(e.name, st, rule)
        if not sub:
            continue
        # a FILE already named like the target folder: use "Folder (2)" instead
        parts = sub.split(os.sep)
        if parts[0].casefold() in names_here and not os.path.isdir(os.path.join(folder, parts[0])):
            parts[0] = _free(parts[0], names_here)
            sub = os.sep.join(parts)
        dest_dir = os.path.join(folder, sub)
        if dest_dir not in taken_in:
            taken_in[dest_dir] = {n.casefold() for n in os.listdir(dest_dir)} if os.path.isdir(dest_dir) else set()
        new = _free(e.name, taken_in[dest_dir])
        taken_in[dest_dir].add(new.casefold())
        moves.append({"from": e.path, "to": os.path.join(dest_dir, new), "size": st.st_size, "mtime_ns": st.st_mtime_ns})
    return {"folder": folder, "rule": rule, "moves": moves, "skipped": skipped,
            "total_bytes": sum(m["size"] for m in moves)}


def _write(log_path: str, log: dict) -> None:
    tmp = log_path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(log, f, ensure_ascii=False, indent=1)
        f.flush()
        os.fsync(f.fileno())
    os.replace(tmp, log_path)  # the LOG file only (ours), never one of Ali's files


def _move(src: str, dst: str) -> None:
    """Move without ever overwriting. Windows' rename refuses an existing name by itself; elsewhere a hard link (which
    also refuses) is made and the old name removed, with a checked rename where links aren't possible."""
    src, dst = _long(src), _long(dst)
    if os.name == "nt":
        os.rename(src, dst)
        return
    try:
        os.link(src, dst)
    except FileExistsError:
        raise
    except OSError:
        if os.path.lexists(dst):
            raise FileExistsError(dst)
        os.rename(src, dst)
        return
    os.unlink(src)  # the same file now has its new name; only the old name goes


def apply(p: dict, log_path: str) -> dict:
    made: list[str] = []
    log = {"folder": p["folder"], "made_folders": made, "moves": [], "started": time.time()}
    for m in p["moves"]:
        log["moves"].append({**m, "state": "planned"})
    _write(log_path, log)  # the log is on disk before anything moves
    for m in log["moves"]:
        src, dst = m["from"], m["to"]
        try:
            st = os.lstat(src)
            if os.path.islink(src) or not os.path.isfile(src):
                m["state"], m["why"] = "skipped", "not a plain file now"
            elif st.st_size != m["size"] or st.st_mtime_ns != m["mtime_ns"]:
                m["state"], m["why"] = "skipped", "changed since the plan"
            else:
                m["sha256"] = sha256(src)
                d = os.path.dirname(dst)
                new_dirs = []
                x = d
                while not os.path.isdir(x):
                    new_dirs.append(x)
                    x = os.path.dirname(x)
                for nd in reversed(new_dirs):
                    os.mkdir(_long(nd))
                    made.append(nd)
                if os.path.lexists(dst):  # taken since the plan: next free name
                    dst = os.path.join(d, _free(os.path.basename(dst), {n.casefold() for n in os.listdir(d)}))
                    m["to"] = dst
                _move(src, dst)
                m["state"] = "done"
        except FileNotFoundError:
            m["state"], m["why"] = "skipped", "gone"
        except PermissionError:
            m["state"], m["why"] = "skipped", "open in another program or not allowed"
        except FileExistsError:
            m["state"], m["why"] = "skipped", "name taken at the last moment"
        except OSError as e:
            m["state"], m["why"] = "skipped", f"could not move ({e.strerror or e})"
        _write(log_path, log)
    log["finished"] = time.time()
    _write(log_path, log)
    return log


def undo(log_path: str) -> dict:
    with open(log_path, encoding="utf-8") as f:
        log = json.load(f)
    back, kept = 0, []
    for m in reversed(log["moves"]):
        if m.get("state") != "done":
            continue
        src, dst = m["from"], m["to"]
        try:
            if os.path.lexists(src):
                kept.append({"file": dst, "why": "something else now has its old name"})
                continue
            if sha256(dst) != m["sha256"]:
                kept.append({"file": dst, "why": "changed after organizing"})
                continue
            _move(dst, src)
            m["state"] = "undone"
            back += 1
        except FileNotFoundError:
            kept.append({"file": dst, "why": "not there any more"})
        except PermissionError:
            kept.append({"file": dst, "why": "open in another program"})
        _write(log_path, log)
    for d in sorted(log.get("made_folders", []), key=len, reverse=True):
        try:
            os.rmdir(_long(d))  # only if empty: a folder WE made; rmdir never removes anything inside
        except OSError:
            pass
    return {"back": back, "kept": kept}


def undo_one(log_path: str, to_path: str) -> dict:
    """OR3: put back one file (by where it went), with the same checks as Undo all."""
    with open(log_path, encoding="utf-8") as f:
        log = json.load(f)
    for m in log["moves"]:
        if m.get("state") == "done" and m["to"] == to_path:
            if os.path.lexists(m["from"]):
                return {"back": 0, "why": "something else now has its old name"}
            try:
                if sha256(to_path) != m["sha256"]:
                    return {"back": 0, "why": "changed after organizing"}
                _move(to_path, m["from"])
            except FileNotFoundError:
                return {"back": 0, "why": "not there any more"}
            except PermissionError:
                return {"back": 0, "why": "open in another program"}
            m["state"] = "undone"
            _write(log_path, log)
            return {"back": 1}
    return {"back": 0, "why": "not in this organizing"}


# ---- LC8: exact copies, deleted only when Ali says, to the Recycle Bin ------------------------------------------

def duplicates(folder: str) -> dict:
    """Files with exactly the same content (same size, then the same SHA-256), in the folder and its sub-folders.
    In each group the oldest stays; the others are listed with their sizes. Nothing is touched."""
    folder = os.path.abspath(folder)
    by_size: dict[int, list] = {}
    for root, dirs, files in os.walk(folder):
        dirs[:] = [d for d in dirs if not os.path.islink(os.path.join(root, d))]
        for n in files:
            p = os.path.join(root, n)
            if os.path.islink(p):
                continue
            try:
                st = os.stat(p)
            except OSError:
                continue
            if st.st_size > 0:
                by_size.setdefault(st.st_size, []).append((p, st))
    groups = []
    for size, items in by_size.items():
        if len(items) < 2:
            continue
        by_hash: dict[str, list] = {}
        for p, st in items:
            try:
                by_hash.setdefault(sha256(p), []).append((p, st))
            except OSError:
                continue
        for h, same in by_hash.items():
            if len(same) < 2:
                continue
            same.sort(key=lambda x: (x[1].st_mtime_ns, x[0]))
            groups.append({"sha256": h, "size": size, "keep": same[0][0], "copies": [{"path": p, "size": st.st_size, "mtime_ns": st.st_mtime_ns} for p, st in same[1:]]})
    groups.sort(key=lambda g: (-g["size"], g["keep"]))
    return {"folder": folder, "groups": groups, "total_bytes": sum(c["size"] for g in groups for c in g["copies"])}


def recycle(path: str) -> None:
    """Windows' Recycle Bin (SHFileOperationW with "allow undo"); nowhere else (there is no bin to bring it back from)."""
    if os.name != "nt":
        raise OSError("no Recycle Bin on this computer")
    import ctypes
    from ctypes import wintypes

    class SHFILEOPSTRUCTW(ctypes.Structure):
        _fields_ = [("hwnd", wintypes.HWND), ("wFunc", wintypes.UINT), ("pFrom", wintypes.LPCWSTR), ("pTo", wintypes.LPCWSTR),
                    ("fFlags", ctypes.c_uint16), ("fAnyOperationsAborted", wintypes.BOOL), ("hNameMappings", ctypes.c_void_p), ("lpszProgressTitle", wintypes.LPCWSTR)]
    FO_DELETE, FOF_SILENT, FOF_NOCONFIRMATION, FOF_ALLOWUNDO, FOF_NOERRORUI = 3, 4, 16, 64, 1024
    op = SHFILEOPSTRUCTW(None, FO_DELETE, os.path.abspath(path) + "\0", None, FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI, False, None, None)
    if ctypes.windll.shell32.SHFileOperationW(ctypes.byref(op)) != 0 or op.fAnyOperationsAborted:
        raise OSError("Windows refused to move it to the Recycle Bin")


def trash(plan_: dict, chosen: list, log_path: str, bin_=recycle) -> dict:
    """Ali pressed Delete on these copies. Each is checked again right now: it must still be byte-for-byte the same as
    the file that stays (so only a true copy ever goes), then it goes to the Recycle Bin. Logged for Undo."""
    keep_of = {c["path"]: g for g in plan_["groups"] for c in g["copies"]}
    log = {"trashed": [], "skipped": []}
    for path in chosen:
        g = keep_of.get(path)
        if not g:
            log["skipped"].append({"path": path, "why": "not one of the listed copies"})
            continue
        try:
            if not os.path.isfile(g["keep"]) or sha256(g["keep"]) != g["sha256"]:
                log["skipped"].append({"path": path, "why": "the file that stays has changed"})
                continue
            if sha256(path) != g["sha256"]:
                log["skipped"].append({"path": path, "why": "not an exact copy any more"})
                continue
            bin_(path)
            log["trashed"].append({"path": path, "size": os.path.getsize(g["keep"]), "sha256": g["sha256"], "at": time.time()})
        except FileNotFoundError:
            log["skipped"].append({"path": path, "why": "gone"})
        except PermissionError:
            log["skipped"].append({"path": path, "why": "open in another program"})
        except OSError as e:
            log["skipped"].append({"path": path, "why": str(e)})
    _write(log_path, log)
    return log


def read_i(raw: bytes) -> str | None:
    """The original path inside a Recycle Bin "$I" file (Windows 10/11: version 2; Vista–8: version 1)."""
    import struct
    if len(raw) < 24:
        return None
    ver = struct.unpack_from("<q", raw, 0)[0]
    if ver == 2 and len(raw) >= 28:
        n = struct.unpack_from("<i", raw, 24)[0]
        return raw[28:28 + 2 * n].decode("utf-16-le", "replace").rstrip("\0")
    if ver == 1:
        return raw[24:24 + 520].decode("utf-16-le", "replace").split("\0")[0]
    return None


def restore(log_path: str, bins: list | None = None) -> dict:
    """Undo a delete: find each file in the Recycle Bin by its original path ($I file) and put its $R twin back,
    never over a file that now has that name, and only if its fingerprint is the one that was deleted."""
    with open(log_path, encoding="utf-8") as f:
        log = json.load(f)
    if bins is None:
        bins = []
        for t in log["trashed"]:
            root = os.path.join(os.path.splitdrive(t["path"])[0] + os.sep, "$Recycle.Bin")
            if os.path.isdir(root):
                bins += [os.path.join(root, d) for d in os.listdir(root)]
        bins = sorted(set(bins))
    back, kept = 0, []
    for t in log["trashed"]:
        if t.get("restored"):
            continue
        if os.path.lexists(t["path"]):
            kept.append({"path": t["path"], "why": "something else now has its name"})
            continue
        found = None
        for b in bins:
            try:
                names = os.listdir(b)
            except OSError:
                continue
            for n in names:
                if not n.startswith("$I"):
                    continue
                try:
                    with open(os.path.join(b, n), "rb") as f:
                        if os.path.normcase(read_i(f.read()) or "") == os.path.normcase(t["path"]):
                            r = os.path.join(b, "$R" + n[2:])
                            if os.path.isfile(r) and sha256(r) == t["sha256"]:
                                found = (os.path.join(b, n), r)
                except OSError:
                    continue
        if not found:
            kept.append({"path": t["path"], "why": "not in the Recycle Bin any more"})
            continue
        _move(found[1], t["path"])
        try:
            os.remove(found[0])  # the bin's own note about it (not one of Ali's files)
        except OSError:
            pass
        t["restored"] = True
        back += 1
    _write(log_path, log)
    return {"back": back, "kept": kept}


def main() -> None:
    """One JSON request on stdin, one JSON answer on stdout (the app's organize_desk.rs)."""
    req = json.loads(sys.stdin.buffer.read().decode("utf-8") or "{}")
    cmd = req.get("cmd")
    try:
        if cmd == "plan":
            out = plan(req["folder"], req.get("rule") or {"by": "type"})
        elif cmd == "apply":
            out = apply(req["plan"], req["log"])
        elif cmd == "undo":
            out = undo(req["log"])
        elif cmd == "undo_one":
            out = undo_one(req["log"], req["to"])
        elif cmd == "dups":
            out = duplicates(req["folder"])
        elif cmd == "trash":
            out = trash(req["plan"], req.get("chosen") or [], req["log"])
        elif cmd == "restore":
            out = restore(req["log"])
        else:
            raise ValueError("unknown command")
        res = {"ok": True, "out": out}
    except (KeyError, ValueError, OSError, json.JSONDecodeError) as e:
        res = {"ok": False, "error": str(e)}
    sys.stdout.buffer.write(json.dumps(res, ensure_ascii=False).encode("utf-8"))


if __name__ == "__main__" and len(sys.argv) == 1:
    main()

if __name__ == "__main__":  # python3 organizer.py plan <folder> type
    if len(sys.argv) >= 3 and sys.argv[1] == "plan":
        print(json.dumps(plan(sys.argv[2], {"by": sys.argv[3] if len(sys.argv) > 3 else "type"}), ensure_ascii=False, indent=1))
