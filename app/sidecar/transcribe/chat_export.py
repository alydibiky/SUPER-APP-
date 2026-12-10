"""Phase 2, item 2b: reading a WhatsApp or Telegram chat export, and finding each voice note's file (FULL_PLAN §9.1
"Chat processing"). The ENGINE only; its screens wait for Ali's pick (CLAUDE.md: mock-ups before building).

  whatsapp  — the "_chat.txt" / "WhatsApp Chat with X.txt" text: Android or iPhone, English or Arabic phone language,
              12 or 24 hours, day or month first, Arabic-Indic digits, hidden direction marks, messages over several
              lines, attachments ("(file attached)", "<attached: …>", "<Media omitted>", "<الوسائط غير مضمنة>").
  telegram  — Telegram Desktop's "result.json" export (text as a string or as pieces; voice notes as files).
  match     — voice notes kept by the phone (WhatsApp's "Voice Notes" folder, e.g. synced with Syncthing) are matched to
              the chat's voice-note messages by day and time. Time can't prove a match (a deleted note and another chat's
              note saved the same minute look the same), so no time match is "sure": "close" = the only file within
              2 minutes (measured very likely), "unsure" = possible; both get ▶ to check. Exact matches come from an
              export WITH media, where the chat names each file.

The user's own words are kept exactly as written; only the code underneath uses cleaned text.
  python3 -I chat_export.py < {"op": "whatsapp"|"telegram"|"match", ...}   → JSON on stdout
                             {"op": "open", "path": zip|txt|json|folder, "out": unpack folder, "voice_dir": phone's Voice Notes}
Only Python's standard library.
"""
from __future__ import annotations

import datetime as dt
import json
import os
import re
import sys

_MARKS = "‎‏‪‫‬‭‮⁦⁧⁨⁩﻿"
_DIGITS = str.maketrans({**{chr(0x0660 + i): str(i) for i in range(10)}, **{chr(0x06F0 + i): str(i) for i in range(10)}})
_SPACES = str.maketrans({" ": " ", " ": " ", " ": " "})

_DATE = r"(\d{1,2})[/.\-](\d{1,2})[/.\-](\d{2,4})"
_TIME = r"(\d{1,2})[:.](\d{2})(?:[:.](\d{2}))?(?:\s*([AaPp]\.?\s?[Mm]\.?|ص|م))?"
_IOS = re.compile(r"^\[" + _DATE + r"[,،]?\s+" + _TIME + r"\]\s?(.*)$")
_ANDROID = re.compile(r"^" + _DATE + r"[,،]?\s+" + _TIME + r"\s+[-–]\s(.*)$")

# attachments as WhatsApp writes them (English and Arabic phones)
_ATT_ANDROID = re.compile(r"^(.+?\.[A-Za-z0-9]{2,5})\s+\((?:file attached|ملف مرفق|fichier joint|archivo adjunto)\)\s*$")
_ATT_IOS = re.compile(r"^<(?:attached|مرفق):\s*(.+?)>\s*$")
_OMITTED = re.compile(r"^(?:<Media omitted>|<الوسائط غير مضمنة>|<تم استبعاد الوسائط>|(audio|image|video|sticker|document|GIF) omitted)\s*$", re.I)
_VOICE_EXT = (".opus", ".ogg", ".m4a", ".aac", ".mp3", ".amr", ".oga", ".wav")


def _clean_line(s: str) -> str:
    """For reading the header only: no hidden marks, Western digits, normal spaces."""
    return "".join(c for c in s if c not in _MARKS).translate(_DIGITS).translate(_SPACES)


def kind_of(name: str) -> str:
    n = os.path.basename(name).upper()
    low = n.lower()
    if n.startswith("PTT-") or "-AUDIO-" in n or n.startswith("AUD-") or low.endswith(_VOICE_EXT):
        return "voice"
    if n.startswith("IMG-") or "-PHOTO-" in n or low.endswith((".jpg", ".jpeg", ".png", ".webp", ".heic")):
        return "image"
    if n.startswith("VID-") or "-VIDEO-" in n or low.endswith((".mp4", ".3gp", ".mov")):
        return "video"
    if n.startswith("STK-") or "-STICKER-" in n:
        return "sticker"
    return "file"


def _hour(h: int, ampm: str | None) -> int:
    if not ampm:
        return h
    pm = ampm.strip().lower().startswith("p") or ampm.strip() == "م"
    h = h % 12
    return h + 12 if pm else h


def _headers(lines: list) -> list:
    """(line index, d1, d2, year, hour, minute, second, rest) for every line that starts a message."""
    out = []
    for i, raw in enumerate(lines):
        s = _clean_line(raw).strip()
        m = _IOS.match(s) or _ANDROID.match(s)
        if not m:
            continue
        a, b, y, hh, mm, ss, ap, rest = m.groups()
        y = int(y)
        y = y + 2000 if y < 100 else y
        h = int(hh)
        if not (0 <= int(mm) < 60 and (h <= 23 if not ap else 1 <= h <= 12)):
            continue
        out.append((i, int(a), int(b), y, _hour(h, ap), int(mm), int(ss or 0), rest))
    return out


def _date_order(heads: list) -> tuple:
    """Day first (31/12) or month first (12/31)? A number above 12 decides. If none does, the order that keeps the
    chat in time order wins; if both do, day first (Egypt), and the answer says it was a guess."""
    can_dm = all(1 <= b <= 12 and 1 <= a <= 31 for _, a, b, *_ in heads)
    can_md = all(1 <= a <= 12 and 1 <= b <= 31 for _, a, b, *_ in heads)

    def ordered(dm: bool) -> bool:
        last = None
        for _, a, b, y, h, mi, s, _r in heads:
            d, m = (a, b) if dm else (b, a)
            try:
                t = dt.datetime(y, m, d, h, mi, s)
            except ValueError:
                return False
            if last and t < last - dt.timedelta(minutes=1):
                return False
            last = t
        return True
    if can_dm and not can_md:
        return True, False
    if can_md and not can_dm:
        return False, False
    dm_ok, md_ok = ordered(True), ordered(False)
    if dm_ok and not md_ok:
        return True, False
    if md_ok and not dm_ok:
        return False, False
    return True, True


def _attachment(text: str) -> dict | None:
    t = _clean_line(text).strip()
    m = _ATT_IOS.match(t) or _ATT_ANDROID.match(t)
    if m:
        name = m.group(1).strip()
        return {"name": name, "kind": kind_of(name), "omitted": False}
    m = _OMITTED.match(t)
    if m:
        k = (m.group(1) or "").lower()
        return {"name": None, "kind": {"audio": "voice", "image": "image", "video": "video", "sticker": "sticker",
                                        "document": "file", "gif": "video"}.get(k, "unknown"), "omitted": True}
    return None


def parse_whatsapp(text: str) -> dict:
    lines = text.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    heads = _headers(lines)
    if not heads:
        return {"messages": [], "date_guess": False, "people": [], "unread_lines": len([x for x in lines if x.strip()])}
    dm, guess = _date_order(heads)

    def real(hd) -> bool:
        _, a, b, y, h, mi, s, _r = hd
        try:
            dt.datetime(y, b if dm else a, a if dm else b, h, mi, s)
            return True
        except ValueError:
            return False
    heads = [hd for hd in heads if real(hd)]  # an impossible date is not a message start: it stays in the text
    if not heads:
        return {"messages": [], "date_guess": False, "people": [], "unread_lines": len([x for x in lines if x.strip()])}
    msgs = []
    first = heads[0][0]
    for k, (i, a, b, y, h, mi, s, rest) in enumerate(heads):
        end = heads[k + 1][0] if k + 1 < len(heads) else len(lines)
        d, m = (a, b) if dm else (b, a)
        raw_rest = lines[i]
        # the message text as Ali's phone wrote it: everything after the header on the first line, then the next lines
        body_first = raw_rest[_raw_offset(raw_rest, rest):]
        sender, body = None, body_first
        cut = body_first.find(": ")
        if cut > 0:
            sender, body = body_first[:cut], body_first[cut + 2:]
        more = lines[i + 1:end]
        while more and not more[-1].strip():
            more.pop()
        full = "\n".join([body] + more)
        sender_clean = None if sender is None else "".join(c for c in sender if c not in _MARKS).strip()
        att = _attachment(full) if not more else _attachment(body)
        # iPhone writes group notices as "Group name: <hidden mark>Messages and calls are …"
        ios_notice = sender is not None and body.startswith("\u200e") and not att
        msg = {"n": k, "time": dt.datetime(y, m, d, h, mi, s).isoformat(), "sender": sender_clean,
               "text": full, "system": sender is None or ios_notice}
        if att:
            msg["attachment"] = att
        msgs.append(msg)
    people = sorted({m["sender"] for m in msgs if m["sender"]})
    return {"messages": msgs, "date_guess": guess, "people": people, "unread_lines": len([x for x in lines[:first] if x.strip()])}


def _raw_offset(raw: str, rest_clean: str) -> int:
    """Where `rest_clean` (the end of the cleaned line) starts in the raw line, so Ali's own text keeps its marks and
    digits. Cleaning only deletes hidden marks and swaps characters one for one, so positions map back exactly."""
    keep = [j for j, c in enumerate(raw) if c not in _MARKS]  # cleaned position → raw position
    c = _clean_line(raw)
    pos = (len(c) - len(c.lstrip())) + len(c.strip()) - len(rest_clean)
    return keep[pos] if pos < len(keep) else len(raw)


def _tg_text(t) -> str:
    if isinstance(t, str):
        return t
    if isinstance(t, list):
        return "".join(x if isinstance(x, str) else str(x.get("text", "")) for x in t)
    return ""


def parse_telegram(data: dict) -> dict:
    msgs = []
    for k, m in enumerate(data.get("messages", [])):
        if not isinstance(m, dict) or not m.get("date"):
            continue
        out = {"n": k, "time": str(m["date"])[:19], "sender": m.get("from") or m.get("actor"),
               "text": _tg_text(m.get("text", "")), "system": m.get("type") == "service"}
        f = m.get("file") or m.get("photo")
        if f:
            kind = "voice" if m.get("media_type") == "voice_message" else ("image" if m.get("photo") else
                                                                          {"video_file": "video", "video_message": "video", "audio_file": "voice", "sticker": "sticker"}.get(m.get("media_type"), kind_of(f)))
            missing = str(f).startswith("(File not included")
            out["attachment"] = {"name": None if missing else f, "kind": kind, "omitted": missing,
                                 "seconds": m.get("duration_seconds")}
        msgs.append(out)
    people = sorted({m["sender"] for m in msgs if m["sender"] and not m["system"]})
    return {"messages": msgs, "date_guess": False, "people": people, "name": data.get("name")}


# ---------- matching voice notes kept by the phone ----------
CLOSE_SECONDS = 120     # file time within 2 minutes of the message, and nothing else that close → close
NEAR_SECONDS = 15 * 60  # up to 15 minutes → may be the same note (downloaded later); shown as unsure
_PTT = re.compile(r"PTT-(\d{8})-WA(\d{3,5})", re.I)


def match_voice(messages: list, files: list) -> dict:
    """messages: parsed messages; files: [{"name", "mtime" (ISO, the file's time)}] from the voice-notes folder.
    A message waits for a voice note when it has an attachment of kind voice (or unknown, Android's <Media omitted>)
    with no file of its own. Returns per message: file + "close"/"unsure", or nothing."""
    want = [m for m in messages if m.get("attachment") and m["attachment"]["omitted"] and m["attachment"]["kind"] in ("voice", "unknown")]
    fl = []
    for f in files:
        try:
            t = dt.datetime.fromisoformat(str(f["mtime"])[:19])
        except (KeyError, ValueError):
            continue
        p = _PTT.search(f.get("name", ""))
        if p and p.group(1) != t.strftime("%Y%m%d"):
            continue  # the file's own date and its time disagree: not trusted
        fl.append((t, int(p.group(2)) if p else 0, f["name"]))
    fl.sort()
    wt = [(dt.datetime.fromisoformat(m["time"]), m) for m in want]
    wt.sort(key=lambda x: x[0])
    # pairs close in time, then keep the order of both lists (a voice note sent later has a later file)
    cand = []
    for i, (tm, m) in enumerate(wt):
        for j, (tf, _, name) in enumerate(fl):
            gap = (tf - tm).total_seconds()
            if -60 <= gap <= NEAR_SECONDS:  # the file is written when the note is sent or received, not long before
                cand.append((abs(gap), i, j))
    cand.sort()
    used_m, used_f, pair = set(), set(), {}
    for gap, i, j in cand:
        if i in used_m or j in used_f:
            continue
        # keep order: no earlier message may hold a later file, and the other way round
        if any((i2 < i and j2 > j) or (i2 > i and j2 < j) for i2, j2 in pair.items()):
            continue
        pair[i] = j
        used_m.add(i)
        used_f.add(j)
    out = []
    for i, (tm, m) in enumerate(wt):
        if i not in pair:
            out.append({"n": m["n"], "file": None, "how": "none"})
            continue
        j = pair[i]
        gap = abs((fl[j][0] - tm).total_seconds())
        # close only when this file is near AND no other message or file is near enough to be confused with it
        rivals_m = [k for k, (t2, _) in enumerate(wt) if k != i and abs((fl[j][0] - t2).total_seconds()) <= NEAR_SECONDS]
        rivals_f = [k for k, (t2, _, _) in enumerate(fl) if k != j and -60 <= (t2 - tm).total_seconds() <= NEAR_SECONDS]
        close = gap <= CLOSE_SECONDS and not rivals_m and not rivals_f and m["attachment"]["kind"] == "voice"
        out.append({"n": m["n"], "file": fl[j][2], "how": "close" if close else "unsure", "seconds_apart": int(gap)})
    left = [fl[j][2] for j in range(len(fl)) if j not in used_f]
    return {"matches": out, "files_not_in_this_chat": left}


# ---------- opening an export (TR-U8, U9): a .zip with media, the chat text alone, or Telegram's folder ----------
MAX_UNZIP_BYTES = 8 * 1024 ** 3   # a chat with media can be large; past this the zip is refused (a zip bomb)
MAX_UNZIP_FILES = 50_000
_SOUND = (".opus", ".ogg", ".oga", ".m4a", ".aac", ".mp3", ".amr", ".wav", ".caf")


_WIN_RESERVED = {"CON", "PRN", "AUX", "NUL", *(f"COM{i}" for i in range(1, 10)), *(f"LPT{i}" for i in range(1, 10))}


def safe_part(part: str) -> str:
    """One piece of a path made safe for Windows, by the phone's rule (phone_side.rs safe_file): drop \\/:*?"<>| and
    control characters, trim spaces and dots at the ends, and put "_" in front of a reserved device name (CON, AUX, COM1...).
    Without this one bad name in a WhatsApp export ("Quote? v2.pdf") made the whole export fail to open on Windows."""
    n = "".join(c for c in part if ord(c) >= 32 and c not in '\\/:*?"<>|')
    n = n.strip(" .")
    if not n:
        return "_"
    stem = n.split(".")[0].strip().upper()
    return "_" + n if stem in _WIN_RESERVED else n  # in front, exactly like the phone (phone_inbox.rs, phone_app.rs)


def safe_rel(name: str) -> str:
    """A name the chat text uses, cleaned the same way as the unzipped files, so the two still match."""
    return "/".join(safe_part(x) for x in name.replace("\\", "/").split("/") if x not in ("", "."))


def is_drive(first: str) -> bool:
    """"C:" / "c:win.txt": a Windows drive, so the name points outside the folder: skipped. Before 2026-12-10 ANY ":"
    in the first part was skipped, so a WhatsApp file like "Quote 10:30.pdf" was silently lost (found by run_names)."""
    return len(first) >= 2 and first[1] == ":" and first[0].isascii() and first[0].isalpha()


def safe_unzip(zip_path: str, out_dir: str) -> list:
    """Unpacks into out_dir only: names that climb out (../, C:\\, /abs) are skipped, sizes are capped, and every
    name is made one Windows can use (safe_part). Returns the relative names written (the cleaned ones)."""
    import zipfile
    out_real = os.path.realpath(out_dir)
    written, total, seen = [], 0, set()
    with zipfile.ZipFile(zip_path) as z:
        infos = z.infolist()
        if len(infos) > MAX_UNZIP_FILES:
            raise ValueError("too_many_files")
        if sum(i.file_size for i in infos) > MAX_UNZIP_BYTES:
            raise ValueError("too_big")
        for i in infos:
            name = i.filename.replace("\\", "/")
            parts = [x for x in name.split("/") if x not in ("", ".")]
            if i.is_dir() or not parts or ".." in parts or is_drive(parts[0]) or name.startswith("/"):
                continue
            parts = [safe_part(x) for x in parts]
            rel = "/".join(parts)
            if rel.lower() in seen:  # two names that clean to the same one: keep both ("a?.pdf" and "a.pdf")
                stem, ext = os.path.splitext(parts[-1])
                k = 2
                while "/".join(parts[:-1] + [f"{stem} ({k}){ext}"]).lower() in seen:
                    k += 1
                parts[-1] = f"{stem} ({k}){ext}"
                rel = "/".join(parts)
            dest = os.path.realpath(os.path.join(out_real, *parts))
            if not dest.startswith(out_real + os.sep):
                continue
            seen.add(rel.lower())
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with z.open(i) as src, open(dest, "wb") as dst:
                while True:
                    b = src.read(1 << 20)
                    if not b:
                        break
                    total += len(b)
                    if total > MAX_UNZIP_BYTES:  # the sizes in the zip lied
                        raise ValueError("too_big")
                    dst.write(b)
            written.append(rel)
    return written


def _chat_name(file_name: str) -> str:
    base = os.path.splitext(os.path.basename(file_name))[0]
    for pre in ("WhatsApp Chat with ", "WhatsApp Chat - ", "محادثة واتساب مع ", "دردشة واتساب مع "):
        if base.startswith(pre):
            return base[len(pre):].strip() or base
    return "" if base == "_chat" else base


def _find(base: str, names: list) -> tuple:
    """The chat inside an unpacked export: Telegram's result.json, else WhatsApp's text."""
    js = [n for n in names if os.path.basename(n).lower() == "result.json"]
    if js:
        return "telegram", min(js, key=len)
    txt = [n for n in names if n.lower().endswith(".txt")]
    pref = [n for n in txt if os.path.basename(n) == "_chat.txt" or "whatsapp" in n.lower() or "واتساب" in n]
    pick = pref or txt
    if not pick:
        return None, None
    return "whatsapp", max(pick, key=lambda n: os.path.getsize(os.path.join(base, n)))


def _sound_files(folder: str, limit: int = 20_000) -> list:
    """The phone's Voice Notes folder (and its week folders): [{"name", "path", "mtime"}]."""
    out = []
    for root, _dirs, files in os.walk(folder):
        for f in files:
            if f.lower().endswith(_SOUND):
                p = os.path.join(root, f)
                try:
                    t = dt.datetime.fromtimestamp(os.path.getmtime(p)).isoformat(timespec="seconds")
                except OSError:
                    continue
                out.append({"name": f, "path": p, "mtime": t})
                if len(out) >= limit:
                    return out
    return out


def open_export(path: str, out_dir: str, voice_dir: str | None = None) -> dict:
    """TR-U8/U9: a chat export → its messages and, for every voice note, its file and how sure that is:
    exact (the export named it and it is there) · close / unsure (matched by time from the Voice Notes folder) · none."""
    if not os.path.exists(path):
        return {"error": "not_found"}
    names, base = [], os.path.dirname(path)
    if path.lower().endswith(".zip"):
        try:
            names = safe_unzip(path, out_dir)
        except ValueError as e:
            return {"error": str(e)}
        except Exception:  # noqa: BLE001 - a broken zip is said plainly
            return {"error": "broken_zip"}
        base = out_dir
    else:
        # a folder, or the chat file inside one (with media the phone puts the files next to it): its files count
        base = path if os.path.isdir(path) else os.path.dirname(path)
        names = []
        for r, _d, fs in os.walk(base):
            names += [os.path.relpath(os.path.join(r, f), base).replace(os.sep, "/") for f in fs]
            if len(names) > MAX_UNZIP_FILES:
                break
    kind, chat = _find(base, names) if not path.lower().endswith((".txt", ".json")) else (("telegram" if path.lower().endswith(".json") else "whatsapp"), os.path.basename(path))
    if not kind:
        return {"error": "no_chat"}
    full = os.path.join(base, chat)
    if kind == "telegram":
        try:
            data = json.load(open(full, encoding="utf-8"))
        except Exception:  # noqa: BLE001
            return {"error": "broken_chat"}
        parsed = parse_telegram(data if isinstance(data, dict) else {})
        name = parsed.get("name") or "Telegram"
    else:
        parsed = parse_whatsapp(open(full, encoding="utf-8-sig", errors="replace").read())
        name = _chat_name(chat) or _chat_name(path) or "WhatsApp"
    folder = os.path.dirname(full)
    by_lower = {n.lower(): n for n in names}
    by_base = {os.path.basename(n).lower(): n for n in names}
    voices = {}
    for m in parsed["messages"]:
        a = m.get("attachment")
        if not a or a["kind"] not in ("voice", "unknown"):
            continue
        if a.get("name") and not a["omitted"]:
            sub = os.path.relpath(folder, base).replace(os.sep, "/")
            rel = a["name"].replace("\\", "/") if sub == "." else f"{sub}/{a['name']}".replace("\\", "/")
            real = (by_lower.get(rel.lower()) or by_base.get(os.path.basename(a["name"].replace("\\", "/")).lower())
                    or by_lower.get(safe_rel(rel).lower()) or by_base.get(safe_part(os.path.basename(a["name"].replace("\\", "/"))).lower()))
            voices[m["n"]] = {"n": m["n"], "path": os.path.join(base, real) if real else None, "how": "exact" if real else "none"}
        elif a["kind"] == "voice" or a["omitted"]:
            voices[m["n"]] = {"n": m["n"], "path": None, "how": "none"}
    if voice_dir and os.path.isdir(voice_dir):
        files = _sound_files(voice_dir)
        where = {f["name"]: f["path"] for f in files}
        for x in match_voice(parsed["messages"], files)["matches"]:
            if x["file"] and x["n"] in voices and voices[x["n"]]["how"] == "none":
                voices[x["n"]] = {"n": x["n"], "path": where.get(x["file"]), "how": x["how"], "apart": x.get("seconds_apart", 0)}
    v = list(voices.values())
    counts = {k: sum(1 for x in v if x["how"] == k) for k in ("exact", "close", "unsure", "none")}
    return {"name": name, "kind": kind, "messages": parsed["messages"], "people": parsed["people"],
            "date_guess": parsed.get("date_guess", False), "voices": v, "counts": counts,
            "media": any(x["how"] == "exact" for x in v) or any(not (m.get("attachment") or {}).get("omitted", True) for m in parsed["messages"])}


def run(spec: dict) -> dict:
    op = spec.get("op")
    if op == "whatsapp":
        path = spec.get("path")
        text = spec.get("text") if path is None else open(path, encoding="utf-8-sig", errors="replace").read()
        return parse_whatsapp(text or "")
    if op == "telegram":
        data = spec.get("data") if spec.get("path") is None else json.load(open(spec["path"], encoding="utf-8"))
        return parse_telegram(data or {})
    if op == "match":
        return match_voice(spec.get("messages", []), spec.get("files", []))
    if op == "open":
        return open_export(spec["path"], spec["out"], spec.get("voice_dir"))
    return {"error": "unknown_op"}


if __name__ == "__main__":
    print(json.dumps(run(json.load(sys.stdin)), ensure_ascii=False))
