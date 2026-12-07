"""Chat exports (Lesson 72): a generator of WhatsApp chats as phones really write them, checked detail by detail
(every message's time, sender, text, attachment), and of voice-notes folders for matching.

  python3 -I test_chat_export.py parse <from_seed> <n>     → how many chats were read exactly right
  python3 -I test_chat_export.py match <from_seed> <n>     → sure matches right / wrong, unsure, missed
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


class Sample(unittest.TestCase):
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


if __name__ == "__main__":
    kind, a, n = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    print(json.dumps((run_parse if kind == "parse" else run_match)(a, n), ensure_ascii=False, default=str))
