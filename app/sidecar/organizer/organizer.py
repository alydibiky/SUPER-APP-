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
    raise ValueError("rule 'by' must be type, date or rules")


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


if __name__ == "__main__":  # python3 organizer.py plan <folder> type
    if len(sys.argv) >= 3 and sys.argv[1] == "plan":
        print(json.dumps(plan(sys.argv[2], {"by": sys.argv[3] if len(sys.argv) > 3 else "type"}), ensure_ascii=False, indent=1))
