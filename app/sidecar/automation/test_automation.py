"""Automation engine (automation.py): 10,000 generated rules + events, against a separate simple model.

Rules are composed from random parts: a trigger (email / file / time: every day, a weekday, working days, first/last
working day of the month), word lists in English and Arabic, 1-5 steps (safe ones and unsafe ones: send, pay, delete,
install, post), and random defects (an unsafe step without "asks_ali", an unknown step, a missing detail, a bad time
like "25:00" or "9", a bad "in" like "2 dayz"). Events: subjects/names that contain one of the words in another form
(case, extra spaces, an invisible mark, tashkeel, أ/ا, Arabic digits) or none of them. Times: real Egypt holidays
2026-2032 (the copy made by app/tools, see holidays_for_python.rs) and the Friday + Saturday weekend.
Checked: the checker refuses exactly the broken rules; the dry run's lines are exactly the model's (with the right
reminder dates); next run times = a day-by-day walk; an unsafe step NEVER runs unless it asks and Ali says yes;
undo reverses the done steps newest first and never pretends to unsend.
  python3 -I test_automation.py <seed> <n>      (pytest: 2,500 + broken versions caught)
"""
from __future__ import annotations

import json
import os
import random
import sys
import unittest
from datetime import date, datetime, timedelta

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import automation as A  # noqa: E402

with open(os.path.join(HERE, "egypt_holidays_2026_2032.json"), encoding="utf-8") as f:
    HOL = {date.fromisoformat(d) for ds in json.load(f).values() for d in ds}
CLOCK = A.Clock(HOL)
# frozen copies: a broken version (reloaded module) must not change what the test believes
SAFE0, ASKS0, EVERY0 = dict(A.SAFE), dict(A.ASKS), set(A.EVERY)

WORDS = {"rfq": ["RFQ", "rfq", "Rfq"], "طلب عرض سعر": ["طلب عرض سعر", "طلب  عرض‏ سعر", "طَلَب عرض سعر"],
         "invoice": ["Invoice", "INVOICE"], "فاتورة": ["فاتورة", "فاتوره"], "أسعار": ["اسعار", "أسعار"], "350": ["٣٥٠", "350"]}
OTHER = ["Meeting tomorrow", "صور الموقع", "Payslip", "lunch?", "عرض الأسبوع"]


# ---- the model
def m_working(d: date) -> bool:
    return d.isoweekday() not in (5, 6) and d not in HOL


def m_day_ok(every: str, d: date) -> bool:
    names = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"]
    if every == "day":
        return True
    if every in names:
        return names[d.weekday()] == every
    if every == "working_day":
        return m_working(d)
    month = [date(d.year, d.month, k) for k in range(1, 32) if _ok(d.year, d.month, k)]
    work = [x for x in month if m_working(x)]
    return d == (work[0] if every == "first_working_day" else work[-1])


def _ok(y, m, k):
    try:
        date(y, m, k)
        return True
    except ValueError:
        return False


def m_next(every: str, h: int, mi: int, after: datetime) -> datetime:
    t = datetime(after.year, after.month, after.day, h, mi)
    while not (t > after and m_day_ok(every, t.date())):
        t += timedelta(days=1)
    return t


def m_later(start: datetime, n: int, unit: str) -> datetime:
    if unit == "working days":
        d = start
        while n:
            d += timedelta(days=1)
            if m_working(d.date()):
                n -= 1
        return d
    return start + {"minutes": timedelta(minutes=n), "hours": timedelta(hours=n), "days": timedelta(days=n), "weeks": timedelta(weeks=n)}[unit]


def m_fmt(t: datetime) -> str:
    days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
    months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
    return f"{days[t.weekday()]} {t.day} {months[t.month - 1]} {t.year}, {t.hour:02d}:{t.minute:02d}"


def make(r: random.Random):
    """A rule, an event, and what the model expects."""
    defects = []
    kind = r.choice(["email", "file", "time"])
    keys = r.sample(list(WORDS), r.randint(1, 2))
    if kind == "time":
        every = r.choice(sorted(EVERY0))
        h, mi = r.randint(0, 23), r.choice([0, 5, 30, 59])
        at = r.choice([f"{h:02d}:{mi:02d}", f"{h}:{mi:02d}", f" {h:02d}:{mi:02d} ", f"{h:02d}:{mi:02d}".translate(str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩"))])
        if r.random() < 0.05:
            at = r.choice(["25:00", "9", "9:5", "noon", "12:60"])
            defects.append("bad time")
        if r.random() < 0.03:
            every = r.choice(["sundays", "every day", "weekly"])
            defects.append("'every'")
        when = {"on": "time", "every": every, "at": at}
    else:
        field = "subject_has" if kind == "email" else "name_has"
        when = {"on": kind, field: keys}
    steps, plan = [], []
    for _ in range(r.randint(1, 5)):
        name = r.choice(list(SAFE0) + list(ASKS0))
        s = {"step": name}
        if name == "add_to_board":
            s["board"] = r.choice(["RFQs", "عروض الأسعار"])
        elif name == "extract":
            s["fields"] = r.sample(["crane", "tons", "site", "dates", "الموقع"], r.randint(1, 3))
        elif name == "remind":
            n, unit = r.randint(1, 30), r.choice(["minutes", "hours", "days", "working days", "weeks"])
            s["in"], s["text"] = f"{n} {unit if n > 1 else unit[:-1].replace('day', 'day')}", "Reply to the RFQ"
            if r.random() < 0.04:
                s["in"] = r.choice(["2 dayz", "two days", "0 days", "-1 days"])
                defects.append("bad 'in'")
                n = None
            plan.append((n, unit))
        elif name in ("note",):
            s["text"] = "Check the crane chart"
        elif name == "save_file":
            s["folder"] = "RFQs\\2026"
        elif name in ("send_email", "send_whatsapp"):
            s["to"] = "samir@deltasteel.example"
        elif name == "pay":
            s["amount"] = "94,123.53 EGP"
        elif name in ("delete", "install"):
            s["what"] = "the old quote"
        elif name == "post":
            s["where"] = "LinkedIn"
        if name in ASKS0:
            if r.random() < 0.85:
                s["asks_ali"] = True
            else:
                defects.append("must ask you first")
                if r.random() < 0.5:
                    s["asks_ali"] = r.choice([False, "yes", 1])
        if r.random() < 0.03:
            k = next(iter(SAFE0.get(name, ASKS0.get(name, ()))), None)
            if k:
                s.pop(k)
                defects.append("needs '")
                # a removed "in" can't also be a bad "in" (generator corrected openly, 2026-12-09)
                if k == "in" and "bad 'in'" in defects:
                    defects.remove("bad 'in'")
        steps.append(s)
    if r.random() < 0.03:
        steps.append({"step": r.choice(["format_disk", "buy", "email_everyone"])})
        defects.append("unknown step")
    rule = {"name": "test", "when": when, "do": steps}
    # the event
    at = datetime(r.choice([2026, 2027, 2028, 2029, 2030, 2031]), r.randint(1, 12), r.randint(1, 28), r.randint(0, 23), r.choice([0, 15, 59]))
    if kind == "time":
        event = {"on": "time", "at": at}
        matches = True
    else:
        hit = r.random() < 0.7
        text = r.choice(OTHER)
        if hit:
            w = r.choice(WORDS[r.choice(keys)])
            text = r.choice([f"{w}: 100 t crane", f"FW: {w.upper() if w.isascii() else w} – Sokhna", f"  {w}  "])
        event = {"on": kind, "subject" if kind == "email" else "name": text, "at": at}
        matches = hit
    return rule, event, defects, matches, plan


def expected_lines(rule, event, plan) -> list[str]:
    out, k = [], 0
    for i, s in enumerate(rule["do"], 1):
        n = s["step"]
        t = event.get("subject") or event.get("name") or "the scheduled run"
        if n == "remind":
            num, unit = plan[k]
            k += 1
            line = f"Remind you on {m_fmt(m_later(event['at'], num, unit))}: {s['text']}"
        else:
            line = {"add_to_board": lambda: f"Add “{t}” to the board {s['board']}",
                    "extract": lambda: "Read " + ", ".join(s["fields"]) + " from it",
                    "note": lambda: f"Write a note: {s['text']}", "summarize": lambda: "Summarize it",
                    "save_file": lambda: f"Save the attachment in {s['folder']}",
                    "send_email": lambda: f"Ask you first, then send an email to {s['to']}",
                    "send_whatsapp": lambda: f"Ask you first, then send a WhatsApp message to {s['to']}",
                    "pay": lambda: f"Ask you first, then pay {s['amount']}", "delete": lambda: f"Ask you first, then delete {s['what']}",
                    "install": lambda: f"Ask you first, then install {s['what']}", "post": lambda: f"Ask you first, then post on {s['where']}"}[n]()
        out.append(f"{i}. {line}")
    return out + ["Nothing is done in a dry run."]


def run(seed: int, n: int, mod=A) -> tuple[list, set]:
    r = random.Random(seed)
    bad, shapes = [], set()
    clock = mod.Clock(HOL)
    for i in range(n):
        rule, event, defects, matches, plan = make(r)
        shapes.add((rule["when"]["on"], rule["when"].get("every", ""), bool(defects), matches, len(rule["do"]) > 2))
        problems = mod.check(rule)
        if bool(problems) != bool(defects) or any(not any(d in p for p in problems) for d in defects):
            bad.append(f"#{i} check {problems} want {defects}")
            continue
        lines = mod.dry_run(rule, event, clock)
        if defects:
            if not all(x.startswith("Can't run") for x in lines):
                bad.append(f"#{i} a broken rule got a dry run")
            continue
        if not matches:
            if len(lines) != 1 or not lines[0].startswith("Not run"):
                bad.append(f"#{i} ran on a non-matching event: {lines}")
            continue
        want = expected_lines(rule, event, plan)
        if lines != want:
            bad.append(f"#{i} dry run:\n  {lines}\n  {want}")
            continue
        if rule["when"]["on"] == "time":
            h, mi = mod.parse_at(rule["when"]["at"])
            if clock.next_time(rule["when"], event["at"]) != m_next(rule["when"]["every"], h, mi, event["at"]):
                bad.append(f"#{i} next time for {rule['when']} after {event['at']}")
        # run with Ali's random answers
        answers = []  # in order: the same step can be in a rule twice, with two different answers
        done = []

        def ask(line):
            answers.append(r.random() < 0.5)
            return answers[-1]

        def do(step, ev, when):
            done.append(step["step"])
            return {"made": step["step"]}
        log = mod.run(rule, event, clock, do, ask)
        k = 0
        for e, s in zip(log, rule["do"]):
            unsafe = s["step"] in ASKS0
            said = None
            if unsafe:
                said, k = (answers[k] if k < len(answers) else None), k + 1
            should = (not unsafe) or said is True
            if (e["state"] == "done") != should:
                bad.append(f"#{i} step {s['step']} state {e['state']} (asked: {said})")
        if k != len(answers):
            bad.append(f"#{i} asked {len(answers)} times for {k} unsafe steps")
        if [e["step"] for e in log if e["state"] == "done"] != done:
            bad.append(f"#{i} log differs from what ran")
        undone = []
        res = mod.undo(log, lambda e: undone.append(e["n"]))
        want_undo = [e["n"] for e in reversed(log) if e.get("state") in ("undone",)]
        if undone != want_undo or any(e["state"] == "undone" and e["step"] in ("send_email", "send_whatsapp", "pay", "post") for e in log):
            bad.append(f"#{i} undo {undone} {res}")
    return bad, shapes


class AutomationTest(unittest.TestCase):
    def test_rules(self):
        bad, shapes = run(20261209, int(os.environ.get("AUTO_N", 2500)))
        self.assertEqual(bad[:5], [])

    def test_broken_versions_are_caught(self):
        import importlib
        def no_ask_check(m):
            orig = m.check
            m.check = lambda rule: [p for p in orig(rule) if "must ask" not in p]
        def runs_without_asking(m):
            m.ASKS = {}
            m.SAFE = {**SAFE0, **ASKS0}
        def weekend_wrong(m):
            m.WEEKEND = (5, 6)  # Saturday + Sunday
        for name, change in [("checker forgets asks_ali", no_ask_check), ("unsafe steps run without asking", runs_without_asking),
                             ("wrong weekend", weekend_wrong)]:
            m = importlib.reload(importlib.import_module("automation"))
            change(m)
            bad, _ = run(77, 1500, m)
            self.assertTrue(bad, f"broken version '{name}' was not caught")
        importlib.reload(A)

    def test_the_plan_example(self):
        rule = {"name": "RFQ emails", "when": {"on": "email", "subject_has": ["RFQ", "طلب عرض سعر"]},
                "do": [{"step": "add_to_board", "board": "RFQs"}, {"step": "extract", "fields": ["crane", "tons", "site"]},
                       {"step": "remind", "in": "2 days", "text": "Reply to the RFQ"}]}
        ev = {"on": "email", "subject": "RFQ: Terex AC 100 for Sokhna", "at": datetime(2026, 12, 9, 10, 30)}
        self.assertEqual(A.dry_run(rule, ev, CLOCK), ["1. Add “RFQ: Terex AC 100 for Sokhna” to the board RFQs",
                                                     "2. Read crane, tons, site from it",
                                                     "3. Remind you on Fri 11 Dec 2026, 10:30: Reply to the RFQ",
                                                     "Nothing is done in a dry run."])


if __name__ == "__main__":
    if len(sys.argv) == 3:
        bad, shapes = run(int(sys.argv[1]), int(sys.argv[2]))
        print(f"automation: {sys.argv[2]} rules, seed {sys.argv[1]}: {len(bad)} wrong, {len(shapes)} shapes")
        print("\n".join(bad[:10]))
    else:
        unittest.main()
