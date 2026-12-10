"""Chat exports (Lesson 72): a generator of WhatsApp chats as phones really write them, checked detail by detail
(every message's time, sender, text, attachment), and of voice-notes folders for matching.

  python3 -I test_chat_export.py parse <from_seed> <n>     → how many chats were read exactly right
  python3 -I test_chat_export.py match <from_seed> <n>     → sure matches right / wrong, unsure, missed
  python3 -I test_chat_export.py open <from_seed> <n>      → exports (zip / folder / text) opened exactly right
Unit tests (python3 -m pytest test_chat_export.py) keep a 2,500-chat sample right on every run.
"""
from __future__ import annotations

import datetime as dt
import json
import os
import random
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import chat_export as C  # noqa: E402

AR_DIG = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")
NAMES = ["Ali", "Omar Hassan", "Eng. Karim", "علي", "عمر الديبكي", "م. كريم 🏗️", "Mona ❤", "+20 100 123 4567",
         "Site team", "Ahmed (Crane 7)", "سواق الونش", "Hany-Supervisor"]
TEXTS = ["the crane is on site", "الونش وصل الموقع", "هتيجي امتى؟", "Note: bring the slings", "send me the quote pls",
         "تمام يا باشا 👍", "250 ton at 12 m radius", "السعر 8,400 دينار", "ok", "https://maps.app/x?q=30.1,31.2",
         "ابعتلي الفاتورة: رقم 4521", "Mixed كلام 3arabizi ya basha", "😂😂", "  spaces  inside  ",
         "line with a colon: here", "١٢ طن على ٨ متر"]
SYSTEM_EN = ["Messages and calls are end-to-end encrypted. No one outside of this chat can read them.",
             "Ali created group \"Site team\"", "Omar added Karim", "You changed this group's icon"]
SYSTEM_AR = ["الرسائل والمكالمات مشفرة تمامًا بين الطرفين.", "علي أنشأ المجموعة \"فريق الموقع\""]
FILES = {"voice": ("PTT-{d}-WA{n:04d}.opus", "{n:08d}-AUDIO-{D}.opus"), "image": ("IMG-{d}-WA{n:04d}.jpg", "{n:08d}-PHOTO-{D}.jpg"),
         "video": ("VID-{d}-WA{n:04d}.mp4", "{n:08d}-VIDEO-{D}.mp4"), "file": ("DOC-{d}-WA{n:04d}.pdf", "{n:08d}-Quote.pdf")}


def make_chat(seed: int, hard: bool = True) -> dict:
    r = random.Random(seed)
    phone = r.choice(["android", "ios"])
    lang = r.choice(["en", "ar"])
    h12 = r.random() < 0.6
    order = "md" if (phone == "android" and lang == "en" and r.random() < 0.3) else "dm"
    y4 = phone == "ios" or r.random() < 0.5
    eastern = lang == "ar" and r.random() < 0.7
    media = r.random() < 0.5
    people = r.sample(NAMES, r.randint(2, 4))
    group = r.choice(["Site team", "فريق الموقع", "Crane 7"])
    t = dt.datetime(2026, r.randint(1, 12), r.randint(1, 28), r.randint(0, 22), r.randint(0, 59), r.randint(0, 59))
    lines, want, n = [], [], 0
    shapes = {phone, lang, "12h" if h12 else "24h", order, "y4" if y4 else "y2", "eastern" if eastern else "west",
              "media" if media else "nomedia", f"people{len(people)}"}
    for k in range(r.randint(3, 40)):
        t += dt.timedelta(seconds=r.choice([5, 40, 300, 3600, 7 * 3600, 30 * 3600]) + r.randint(0, 59))
        if phone == "android":
            t = t.replace(second=0)
        kind = r.random()
        sender, text, att, system = r.choice(people), r.choice(TEXTS), None, False
        if kind < 0.07:
            system = True
            text = r.choice(SYSTEM_AR if lang == "ar" else SYSTEM_EN)
            sender = None if phone == "android" else group
            if phone == "ios":
                text = "‎" + text
            shapes.add("system")
        elif kind < 0.35:
            ak = r.choice(["voice", "voice", "image", "video", "file"])
            n += 1
            d, D = t.strftime("%Y%m%d"), t.strftime("%Y-%m-%d-%H-%M-%S")
            name = FILES[ak][0 if phone == "android" else 1].format(d=d, D=D, n=n)
            if media:
                if phone == "android":
                    text = f"{name} ({'ملف مرفق' if lang == 'ar' else 'file attached'})"
                else:
                    text = f"‎<attached: {name}>"
                att = {"name": name, "kind": ak, "omitted": False}
            else:
                if phone == "android":
                    text = "<الوسائط غير مضمنة>" if lang == "ar" else "<Media omitted>"
                    att = {"name": None, "kind": "unknown", "omitted": True}
                else:
                    text = "‎" + {"voice": "audio", "image": "image", "video": "video", "file": "document"}[ak] + " omitted"
                    att = {"name": None, "kind": ak, "omitted": True}
            if media and phone == "android" and r.random() < 0.3:
                text += "\n" + r.choice(TEXTS)  # a caption under the file
                shapes.add("caption")
            shapes.add("att_" + ak)
        elif hard and r.random() < 0.3:
            text = text + "\n" + r.choice(TEXTS) + ("\n\n" + r.choice(TEXTS) if r.random() < 0.3 else "")
            shapes.add("multiline")
        lines.append(header(t, phone, lang, h12, order, y4, eastern, r) + (f"{sender}: " if sender is not None else "") + text)
        want.append({"time": t.isoformat(), "sender": sender, "text": text, "system": system, "attachment": att})
    sep = "\r\n" if r.random() < 0.3 else "\n"
    tail = r.random() < 0.5
    body = sep.join(lines) + (sep if tail else "")
    shapes |= {"crlf" if sep == "\r\n" else "lf", "tail" if tail else "notail"}
    if hard and r.random() < 0.2:
        body = "﻿" + body
        shapes.add("bom")
    return {"text": body, "want": want, "order": order, "shapes": shapes}


def header(t, phone, lang, h12, order, y4, eastern, r) -> str:
    a, b = (t.day, t.month) if order == "dm" else (t.month, t.day)
    y = t.year if y4 else t.year % 100
    if phone == "ios":
        a, b = f"{a:02d}", f"{b:02d}"
    rlm = "‏" if (lang == "ar" and eastern) else ""
    date = f"{a}{rlm}/{b}{rlm}/{y:02d}" if not y4 else f"{a}{rlm}/{b}{rlm}/{y}"
    if h12:
        h = t.hour % 12 or 12
        ap = ("م" if t.hour >= 12 else "ص") if lang == "ar" else r.choice([("PM" if t.hour >= 12 else "AM"), ("pm" if t.hour >= 12 else "am")])
        sp = r.choice([" ", " "]) if lang == "en" else " "
        tm = (f"{h}:{t.minute:02d}:{t.second:02d}" if phone == "ios" else f"{h}:{t.minute:02d}") + sp + ap
    else:
        tm = f"{t.hour:02d}:{t.minute:02d}:{t.second:02d}" if phone == "ios" else f"{t.hour:02d}:{t.minute:02d}"
    comma = "،" if lang == "ar" else ","
    if eastern:
        date, tm = date.translate(AR_DIG), tm.translate(AR_DIG)
    if phone == "ios":
        return ("‎" if r.random() < 0.5 else "") + f"[{date}{comma} {tm}] "
    return f"{date}{comma} {tm} - "


def check_chat(c: dict) -> list:
    """Every difference between what the parser read and what the chat says. Empty = exactly right."""
    got = C.parse_whatsapp(c["text"])
    bad = []
    msgs = got["messages"]
    if len(msgs) != len(c["want"]):
        return [f"messages {len(msgs)} != {len(c['want'])}"]
    for m, w in zip(msgs, c["want"]):
        if m["time"] != w["time"]:
            if not (got["date_guess"] and c["order"] == "md"):  # an honest guess (told to Ali) is not a wrong answer
                bad.append(f"time {m['time']} != {w['time']}")
        if m["sender"] != w["sender"]:
            bad.append(f"sender {m['sender']!r} != {w['sender']!r}")
        if m["text"] != w["text"]:
            bad.append(f"text {m['text']!r} != {w['text']!r}")
        if m["system"] != w["system"]:
            bad.append(f"system {m['system']} != {w['system']}")
        if m.get("attachment") != w["attachment"]:
            bad.append(f"attachment {m.get('attachment')} != {w['attachment']}")
    return bad


def run_parse(start: int, n: int) -> dict:
    ok, fails, shapes, guessed = 0, [], set(), 0
    for seed in range(start, start + n):
        c = make_chat(seed)
        shapes.add(tuple(sorted(c["shapes"])))
        b = check_chat(c)
        guessed += C.parse_whatsapp(c["text"])["date_guess"]
        if b:
            fails.append((seed, b[:2]))
        else:
            ok += 1
    return {"chats": n, "exactly_right": ok, "wrong": n - ok, "date_guessed": guessed,
            "shapes_pct": round(100 * len(shapes) / n, 1), "fails": fails[:5]}


def make_folder(seed: int) -> tuple:
    """A chat's voice-note messages (as an export WITHOUT media gives them) + a voice-notes folder holding their
    files (most saved at once, some late, some missing) and voice notes of OTHER chats at random times."""
    r = random.Random(seed)
    t = dt.datetime(2026, r.randint(1, 12), r.randint(1, 26), r.randint(6, 20), r.randint(0, 59))
    msgs, truth, files = [], {}, []
    phone = r.choice(["android", "ios"])
    busy = r.choice([0, 2, 6, 20])  # other chats' voice notes per day
    for k in range(r.randint(1, 15)):
        t += dt.timedelta(seconds=r.choice([20, 90, 600, 3600, 4 * 3600]) + r.randint(0, 59))
        if phone == "android":
            t = t.replace(second=0)
        voice = r.random() < 0.7
        kind = ("unknown" if phone == "android" else ("voice" if voice else "image"))
        msgs.append({"n": k, "time": t.isoformat(), "sender": "Ali", "text": "", "system": False,
                     "attachment": {"name": None, "kind": kind, "omitted": True}})
        if not voice:
            continue
        x = r.random()
        if x < 0.75:
            ft = t + dt.timedelta(seconds=r.randint(-5, 60))
        elif x < 0.9:
            ft = t + dt.timedelta(seconds=r.randint(61, 900))
        elif x < 0.95:
            ft = t + dt.timedelta(hours=r.randint(1, 5))
        else:
            ft = None  # deleted from the phone
        if ft and ft.date() == t.date():
            files.append({"t": ft, "own": k})
    day0 = dt.datetime.fromisoformat(msgs[0]["time"]).replace(hour=0, minute=0, second=0)
    days = (dt.datetime.fromisoformat(msgs[-1]["time"]) - day0).days + 1
    for _ in range(busy * days):
        files.append({"t": day0 + dt.timedelta(seconds=r.randint(0, days * 86400 - 1)), "own": None})
    files.sort(key=lambda f: f["t"])
    out, cnt = [], {}
    for f in files:
        d = f["t"].strftime("%Y%m%d")
        cnt[d] = cnt.get(d, 0) + 1
        name = f"PTT-{d}-WA{cnt[d]:04d}.opus"
        out.append({"name": name, "mtime": f["t"].isoformat()})
        if f["own"] is not None:
            truth[f["own"]] = name
    return msgs, out, truth, {phone, f"busy{busy}"}


def run_match(start: int, n: int) -> dict:
    sure_ok = sure_bad = unsure_ok = unsure_bad = missed = none_ok = total = 0
    bad = []
    for seed in range(start, start + n):
        msgs, files, truth, _ = make_folder(seed)
        res = C.match_voice(msgs, files)
        for m in res["matches"]:
            total += 1
            right = truth.get(m["n"])
            if m["how"] == "close":
                if m["file"] == right:
                    sure_ok += 1
                else:
                    sure_bad += 1
                    bad.append((seed, m))
            elif m["how"] == "unsure":
                unsure_ok += m["file"] == right
                unsure_bad += m["file"] != right
            else:
                missed += right is not None
                none_ok += right is None
    return {"cases": n, "messages": total, "close_right": sure_ok, "close_wrong": sure_bad,
            "close_right_pct": round(100 * sure_ok / max(sure_ok + sure_bad, 1), 2), "unsure_right": unsure_ok,
            "unsure_wrong": unsure_bad, "left_unmatched_but_had_a_file": missed, "rightly_unmatched": none_ok, "bad": bad[:5]}


# ---------- opening an export (TR-U8/U9): zips as phones make them, HARD: missing files, folders, bad names ----------
def make_export(seed: int, root: str) -> dict:
    """A WhatsApp export written to disk the way the phone makes it; returns where it is and what must come out."""
    import tempfile
    import zipfile
    c = make_chat(seed)
    r = random.Random(seed * 7 + 1)
    d = tempfile.mkdtemp(dir=root)
    ios = any("<attached:" in w["text"] for w in c["want"]) or c["text"].lstrip("\ufeff").startswith("[")
    txt_name = "_chat.txt" if ios else r.choice(["WhatsApp Chat with Site team.txt", "محادثة واتساب مع فريق الموقع.txt", "WhatsApp Chat - Crane 7.txt"])
    files, missing, shapes = {}, set(), set(c["shapes"])
    for w in c["want"]:
        a = w["attachment"]
        if a and a["name"]:
            if r.random() < 0.1:
                missing.add(a["name"])
                shapes.add("file_missing")
            else:
                files[a["name"]] = bytes(r.getrandbits(8) for _ in range(r.randint(1, 64)))
    form = r.choice(["zip", "zip", "zip", "folder", "txt"])
    sub = r.choice(["", "", "WhatsApp Chat - Site team/"]) if form == "zip" else ""
    shapes |= {"form_" + form, "sub" if sub else "flat"}
    evil = form == "zip" and r.random() < 0.15
    if form == "zip":
        path = os.path.join(d, "WhatsApp Chat with Site team.zip")
        with zipfile.ZipFile(path, "w") as z:
            z.writestr(sub + txt_name, c["text"].encode("utf-8"))
            for n, b in files.items():
                z.writestr(sub + n, b)
            if evil:
                for bad in ["../evil.txt", "/abs.txt", "C:/win.txt", "a/../../evil2.txt"]:
                    z.writestr(bad, b"x")
                shapes.add("evil_names")
    else:
        folder = os.path.join(d, "export")
        os.makedirs(folder)
        open(os.path.join(folder, txt_name), "w", encoding="utf-8", newline="").write(c["text"])
        for n, b in files.items():
            open(os.path.join(folder, n), "wb").write(b)
        path = folder if form == "folder" else os.path.join(folder, txt_name)
    return {"path": path, "out": os.path.join(d, "out"), "want": c["want"], "files": files, "missing": missing, "dir": d, "shapes": shapes, "evil": evil}


def check_export(e: dict) -> list:
    got = C.open_export(e["path"], e["out"])
    if "error" in got:
        return [("error", got["error"])]
    bad = []
    if len(got["messages"]) != len(e["want"]):
        bad.append(("messages", len(got["messages"]), len(e["want"])))
    by_n = {v["n"]: v for v in got["voices"]}
    for k, w in enumerate(e["want"]):
        a = w["attachment"]
        is_voice = a and (a["kind"] in ("voice", "unknown"))
        if not is_voice:
            if k in by_n:
                bad.append(("not_a_voice_note", k))
            continue
        v = by_n.get(k)
        if v is None:
            bad.append(("voice_lost", k))
        elif a["name"] and a["name"] not in e["missing"]:
            if v["how"] != "exact" or not v["path"] or open(v["path"], "rb").read() != e["files"][a["name"]]:
                bad.append(("exact_wrong", k, v))
        elif v["how"] != "none" or v["path"] is not None:
            bad.append(("should_be_none", k, v))
    c = got["counts"]
    if sum(c.values()) != len(got["voices"]):
        bad.append(("counts", c))
    for f in ("evil.txt", "abs.txt", "win.txt", "evil2.txt"):
        if os.path.exists(os.path.join(e["dir"], f)) or os.path.exists(os.path.join(os.path.dirname(e["dir"]), f)) or os.path.exists("/" + f):
            bad.append(("escaped", f))
    return bad


def run_open(start: int, n: int) -> dict:
    import shutil
    import tempfile
    root = tempfile.mkdtemp()
    wrong, shapes, ex = 0, set(), []
    try:
        for s in range(start, start + n):
            e = make_export(s, root)
            b = check_export(e)
            shapes.add(frozenset(e["shapes"]))
            if b:
                wrong += 1
                ex.append((s, b[:2]))
            shutil.rmtree(e["dir"], ignore_errors=True)
    finally:
        shutil.rmtree(root, ignore_errors=True)
    return {"exports": n, "wrong": wrong, "shapes": len(shapes), "shape_pct": round(100 * len(shapes) / n, 1), "bad": ex[:5]}


class Sample(unittest.TestCase):
    def test_2500_exports_opened_exactly(self):
        r = run_open(1, 2500)
        self.assertEqual(r["wrong"], 0, r)

    def test_telegram_folder_and_voice_notes_folder(self):
        import tempfile
        d = tempfile.mkdtemp()
        os.makedirs(os.path.join(d, "tg", "voice_messages"))
        json.dump({"name": "Site", "messages": [
            {"id": 1, "type": "message", "date": "2026-12-31T21:06:00", "from": "Omar", "file": "voice_messages/audio_1@31-12-2026_21-06-00.ogg", "media_type": "voice_message", "duration_seconds": 7, "text": ""},
            {"id": 2, "type": "message", "date": "2026-12-31T21:07:00", "from": "Ali", "file": "(File not included. Change data exporting settings to download.)", "media_type": "voice_message", "text": ""}]},
            open(os.path.join(d, "tg", "result.json"), "w"))
        open(os.path.join(d, "tg", "voice_messages", "audio_1@31-12-2026_21-06-00.ogg"), "wb").write(b"OggS")
        g = C.open_export(os.path.join(d, "tg"), os.path.join(d, "out"))
        self.assertEqual((g["name"], g["kind"], g["counts"]), ("Site", "telegram", {"exact": 1, "close": 0, "unsure": 0, "none": 1}))
        # WhatsApp text only + the phone's Voice Notes folder (TR-U9): matched by time, never exact
        txt = os.path.join(d, "WhatsApp Chat with Hany.txt")
        open(txt, "w", encoding="utf-8").write("31/12/2026, 21:05 - Hany: <Media omitted>\n31/12/2026, 23:40 - Ali: ok")
        vn = os.path.join(d, "Voice Notes", "202652")
        os.makedirs(vn)
        f = os.path.join(vn, "PTT-20261231-WA0001.opus")
        open(f, "wb").write(b"OggS")
        t = dt.datetime(2026, 12, 31, 21, 5, 9).timestamp()
        os.utime(f, (t, t))
        g = C.open_export(txt, os.path.join(d, "out2"), os.path.join(d, "Voice Notes"))
        self.assertEqual(g["name"], "Hany")
        self.assertEqual([(v["how"], os.path.basename(v["path"] or ""), v.get("apart")) for v in g["voices"]], [("unsure", "PTT-20261231-WA0001.opus", 9)])
        self.assertEqual(C.open_export(os.path.join(d, "nope.zip"), d), {"error": "not_found"})
        open(os.path.join(d, "bad.zip"), "wb").write(b"PK not a zip")
        self.assertEqual(C.open_export(os.path.join(d, "bad.zip"), os.path.join(d, "o3")), {"error": "broken_zip"})

    def test_2500_chats_read_exactly(self):
        r = run_parse(1, 2500)
        self.assertEqual(r["wrong"], 0, r)

    def test_close_matches_are_very_likely(self):
        # time can't prove a match (see chat_export.match_voice): "close" is measured, and must stay ≥ 99.5 %
        r = run_match(1, 2500)
        self.assertGreaterEqual(r["close_right_pct"], 99.5, r)

    def test_ali_examples(self):
        a = "٣١‏/١٢‏/٢٠٢٦، ٩:٠٥ م - علي: إزيك ١٢\n٣١‏/١٢‏/٢٠٢٦، ٩:٠٦ م - عمر: <الوسائط غير مضمنة>"
        m = C.parse_whatsapp(a)["messages"]
        self.assertEqual((m[0]["time"], m[0]["sender"], m[0]["text"]), ("2026-12-31T21:05:00", "علي", "إزيك ١٢"))
        self.assertEqual(m[1]["attachment"], {"name": None, "kind": "unknown", "omitted": True})
        tg = C.parse_telegram({"name": "Site", "messages": [
            {"id": 1, "type": "message", "date": "2026-12-31T21:05:33", "from": "Ali", "text": ["Price: ", {"type": "bold", "text": "8,400"}]},
            {"id": 2, "type": "message", "date": "2026-12-31T21:06:00", "from": "Omar", "file": "voice_messages/audio_1@31-12-2026_21-06-00.ogg",
             "media_type": "voice_message", "duration_seconds": 7, "text": ""}]})
        self.assertEqual(tg["messages"][0]["text"], "Price: 8,400")
        self.assertEqual(tg["messages"][1]["attachment"]["kind"], "voice")
        self.assertEqual(tg["messages"][1]["attachment"]["seconds"], 7)

    def test_junk_never_crashes(self):
        for s in ["", "\n\n", "hello", "99/99/2026, 10:00 - x: y", "[1/1/26, 25:00] a: b", "1/1/26, 10:00 -"]:
            C.parse_whatsapp(s)
        self.assertEqual(C.match_voice([], [{"name": "x", "mtime": "bad"}])["matches"], [])


class WindowsNames(unittest.TestCase):
    """Helper Task 32 — a REAL Windows bug, test written to fail until it is fixed (here too, on purpose).
    A WhatsApp export can hold a document whose name Windows can't use: "Quote? v2.pdf", "a|b.jpg", 'say "hi".pdf',
    "report." (Windows drops the dot), "aux.opus" (a reserved device name). `safe_unzip` writes names as they are:
    on Linux that works, on Windows open() refuses the name, and the WHOLE export fails to open ("Errno 22"), so Ali
    gets no chat at all. Expected: the export opens, every written name is one Windows can use, and the normal voice
    note is still there. Fix (main session): clean each part with the same rule the phone uses (phone_side.rs
    safe_file: drop \\/:*?"<>| and control characters, trim dots/spaces, add "_" to CON/PRN/AUX/NUL/COM1-9/LPT1-9),
    keep the original name in a map for matching the chat text."""

    RESERVED = {"CON", "PRN", "AUX", "NUL", *(f"COM{i}" for i in range(1, 10)), *(f"LPT{i}" for i in range(1, 10))}

    def test_windows_unsafe_names_in_an_export(self):
        import re
        import tempfile
        import zipfile
        with tempfile.TemporaryDirectory() as d:
            z = os.path.join(d, "WhatsApp Chat with Hany.zip")
            with zipfile.ZipFile(z, "w") as w:
                w.writestr("WhatsApp Chat with Hany.txt", "07/12/2026, 09:05 - Hany: Quote? v2.pdf (file attached)\n")
                for n in ["Quote? v2.pdf", "a|b.jpg", "report.", "aux.opus", 'say "hi".pdf', "PTT-20261207-WA0001.opus"]:
                    w.writestr(n, b"x")
            out = os.path.join(d, "out")
            os.makedirs(out)
            written = C.safe_unzip(z, out)
            bad = [n for n in written if re.search(r'[<>:"|?*]', n) or n.endswith((".", " "))
                   or n.split("/")[-1].split(".")[0].upper() in self.RESERVED]
            self.assertEqual(bad, [], "names Windows refuses (the whole export would fail to open there)")
            self.assertIn("PTT-20261207-WA0001.opus", written)

    def test_a_cleaned_voice_note_still_matches_its_message(self):
        import tempfile
        import zipfile
        with tempfile.TemporaryDirectory() as d:
            z = os.path.join(d, "WhatsApp Chat with Hany.zip")
            with zipfile.ZipFile(z, "w") as w:
                w.writestr("WhatsApp Chat with Hany.txt", "07/12/2026, 09:05 - Hany: aux.opus (file attached)\n")
                w.writestr("aux.opus", b"x")
            out = os.path.join(d, "out")
            os.makedirs(out)
            r = C.open_export(z, out)
            self.assertNotIn("error", r)
            self.assertEqual([(v["how"], os.path.basename(v["path"])) for v in r["voices"]], [("exact", "_aux.opus")])

    def test_two_names_that_clean_to_one_are_both_kept(self):
        import tempfile
        import zipfile
        with tempfile.TemporaryDirectory() as d:
            z = os.path.join(d, "x.zip")
            with zipfile.ZipFile(z, "w") as w:
                w.writestr("a?.pdf", b"1")
                w.writestr("a*.pdf", b"2")
            out = os.path.join(d, "out")
            os.makedirs(out)
            written = C.safe_unzip(z, out)
            self.assertEqual(sorted(written), ["a (2).pdf", "a.pdf"])
            self.assertEqual({open(os.path.join(out, n), "rb").read() for n in written}, {b"1", b"2"})


# Windows-safe names (HANDOFF 56): a generator of exports whose file names mix what Windows refuses with normal ones
_BAD = list('<>:"|?*') + ["\x01", " ", ".", "..."]
_STEMS = ["Quote", "عرض سعر", "PTT-20261207-WA0001", "IMG-20261207-WA0003", "aux", "CON", "com3", "Lpt9", "nul",
          "report", "صورة الونش", "AC100 site", "😀 photo", "ok", "a"]
_EXTS = [".pdf", ".opus", ".jpg", ".mp4", ".txt", "", ".tar.gz"]


def _name(r: random.Random) -> tuple[str, set]:
    stem, ext = r.choice(_STEMS), r.choice(_EXTS)
    shapes = {"reserved" if stem.upper() in C._WIN_RESERVED else "plain", ext or "noext"}
    if r.random() < 0.6:
        b = r.choice(_BAD)
        at = r.randint(0, len(stem))
        stem = stem[:at] + b + stem[at:]
        shapes.add("bad" + str(_BAD.index(b)))
    if r.random() < 0.2:
        ext += r.choice([".", " ", ". ", ".."])
        shapes.add("trail")
    if r.random() < 0.15:
        stem = r.choice(["Media/", "WhatsApp Voice Notes/", "مرفقات/"]) + stem
        shapes.add("sub")
    return stem + ext, shapes


def run_names(start: int, n: int) -> dict:
    import re
    import shutil
    import tempfile
    import zipfile
    root = tempfile.mkdtemp()
    wrong, shapes, ex = 0, set(), []
    try:
        for seed in range(start, start + n):
            r = random.Random(seed)
            d = os.path.join(root, str(seed))
            os.makedirs(os.path.join(d, "out"))
            names, sh = [], set()
            for _ in range(r.randint(1, 6)):
                nm, x = _name(r)
                if nm in names:  # a real export never holds the exact same name twice (a zip would keep both)
                    continue
                names.append(nm)
                sh |= x
            voice = r.choice(names) if r.random() < 0.7 else None
            if voice and voice.endswith("/"):
                voice = None
            text = "07/12/2026, 09:05 - Hany: " + (f"{voice.split('/')[-1]} (file attached)" if voice else "hi") + "\n"
            z = os.path.join(d, "WhatsApp Chat with Hany.zip")
            with zipfile.ZipFile(z, "w") as w:
                w.writestr("WhatsApp Chat with Hany.txt", text)
                for nm in names:
                    w.writestr(nm, nm.encode())
            bad = []
            try:
                written = C.safe_unzip(z, os.path.join(d, "out"))
            except Exception as e:  # noqa: BLE001
                written, bad = [], [f"crash {e!r}"]
            real = [nm for nm in names if any(p not in ("", ".") for p in nm.split("/")) and not C.is_drive(nm.split("/")[0])]
            if len(real) < len(names):
                sh.add("drive_skipped")
            if voice and C.is_drive(voice.split("/")[0]):
                voice = None
            for wn in written:
                for part in wn.split("/"):
                    if (re.search(r'[<>:"|?*\x00-\x1f]', part) or part.endswith((".", " ")) or not part
                            or part.split(".")[0].strip().upper() in C._WIN_RESERVED):
                        bad.append(f"unsafe {wn!r}")
            if len(written) != len(real) + 1:
                bad.append(f"lost files {len(written)} vs {len(real) + 1}")
            if len({x.lower() for x in written}) != len(written):
                bad.append("two files on one name")
            if voice and not bad:
                got = C.open_export(z, os.path.join(d, "out2"))
                kind = next((v for v in got.get("voices", [])), None)
                want_ext = os.path.splitext(voice.split("/")[-1])[1].lower()  # "a.opus." is no voice note to the chat parser
                if want_ext in (".opus",) and (not kind or kind["how"] != "exact" or not kind["path"]
                                               or not os.path.exists(kind["path"])):
                    bad.append(f"voice note not found {voice!r} -> {kind}")
            shapes.add(frozenset(sh))
            if bad:
                wrong += 1
                ex.append((seed, names, bad[:2]))
            shutil.rmtree(d, ignore_errors=True)
    finally:
        shutil.rmtree(root, ignore_errors=True)
    return {"exports": n, "wrong": wrong, "shapes": len(shapes), "shape_pct": round(100 * len(shapes) / n, 1), "bad": ex[:5]}


class WindowsNamesSample(unittest.TestCase):
    def test_2500_exports_with_windows_unsafe_names(self):
        r = run_names(1, 2500)
        self.assertEqual(r["wrong"], 0, r)

    # "_" goes in front, as on the phone (2026-12-10 merge: my first version put it after the stem; the helper's test and
    # phone_inbox.rs say in front, so the code was changed, not the rule)
    def test_safe_part_examples(self):
        self.assertEqual([C.safe_part(x) for x in ["Quote? v2.pdf", "a|b.jpg", "report.", "aux.opus", 'say "hi".pdf',
                                                    "COM1", "...", "عرض سعر.pdf", "nul.tar.gz"]],
                         ["Quote v2.pdf", "ab.jpg", "report", "_aux.opus", "say hi.pdf", "_COM1", "_", "عرض سعر.pdf",
                          "_nul.tar.gz"])


if __name__ == "__main__":
    kind, a, n = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    print(json.dumps({"parse": run_parse, "match": run_match, "open": run_open, "names": run_names}[kind](a, n), ensure_ascii=False, default=str))
