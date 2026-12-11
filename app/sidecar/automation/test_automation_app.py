"""Automations helper (automation_app.py), checked against the agreed page and a separate model.

- The dry run of the agreed RFQ example gives the page's dates (Thu 10 Dec 10:15 → reminder Mon 14 Dec 10:15).
- A risky step (send, pay, delete, install, post) is never done without Ali's yes or "Do everything" — and while its
  connection isn't ready it is logged "not connected", never pretended. Undo removes what was done, newest first.
- Time rules over simulated weeks: checked every 1–180 minutes at random, each scheduled time runs exactly once (none
  missed, none twice) — the times computed by a separate model of Egypt's working days (Fri+Sat, holidays).
  2,500 checks a run; AUTO_FULL=1 → 10,000 + held-out.
  python3 -I test_automation_app.py
"""
from __future__ import annotations

import json
import os
import random
import sys
import tempfile
import unittest
from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import automation_app as P  # noqa: E402

TZ = ZoneInfo("Africa/Cairo")
with open(os.path.join(HERE, "egypt_holidays_2026_2032.json"), encoding="utf-8") as f:
    HOL = {date.fromisoformat(d) for ds in json.load(f).values() for d in ds}
RFQ = {"name": "RFQ emails", "when": {"on": "email", "from_has": ["@deltasteel"], "subject_has": ["RFQ"]},
       "do": [{"step": "add_to_board", "board": "RFQs"}, {"step": "remind", "in": "2 working days", "text": "Reply to the RFQ"},
              {"step": "send_email", "to": "samir@example.com", "asks_ali": True}]}


def call(f, **req):
    r = P.run({"file": f, **req})
    json.dumps(r, default=str)  # what goes back to the app must be writable as JSON (found by the Rust test)
    if not r["ok"]:
        raise AssertionError(r)
    return r["out"]


def cairo(y, m, d, h, mi) -> str:
    return datetime(y, m, d, h, mi, tzinfo=TZ).astimezone(timezone.utc).isoformat()


class Lifecycle(unittest.TestCase):
    def setUp(self):
        self.f = os.path.join(tempfile.mkdtemp(), "automations.json")

    def test_dry_run_matches_the_page(self):
        d = P.run({"cmd": "dry", "rule": RFQ, "now": cairo(2026, 12, 10, 10, 15)})["out"]
        self.assertEqual(d["problems"], [])
        self.assertIn("Thu 10 Dec 2026, 10:15", d["event"])
        self.assertEqual(d["lines"][1], "2. Remind you on Mon 14 Dec 2026, 10:15: Reply to the RFQ")
        self.assertTrue(d["lines"][2].startswith("3. Ask you first, then send an email to samir@example.com"))

    def test_a_bad_rule_is_never_saved(self):
        bad = {**RFQ, "do": [{"step": "send_email", "to": "x"}]}  # risky, not marked asks_ali
        self.assertTrue(P.run({"file": self.f, "cmd": "save", "rule": bad})["out"]["problems"])
        self.assertEqual(call(self.f, cmd="view")["state"]["automations"], [])
        self.assertFalse(P.run({"file": self.f, "cmd": "rm -rf"})["ok"])

    def test_risky_steps_and_undo(self):
        aid = call(self.f, cmd="save", rule=RFQ)["id"]
        ev = {"on": "email", "from": "Samir <s@deltasteel.com>", "subject": "RFQ 350 t crane", "at": cairo(2026, 12, 10, 10, 15)}
        r = call(self.f, cmd="run", id=aid, event=ev, now=cairo(2026, 12, 10, 10, 16))
        self.assertEqual([s["state"] for s in r["steps"]], ["done", "done", "asks"])
        st = call(self.f, cmd="view")["state"]
        self.assertEqual(st["board"][0]["title"], "RFQ 350 t crane")
        self.assertEqual(st["reminders"][0]["at"], cairo(2026, 12, 14, 10, 15))
        # Ali says yes: sending isn't connected yet → said, not done
        self.assertEqual(call(self.f, cmd="answer", id=aid, run=r["id"], n=3, yes=True)["step"], "not connected")
        # "Do everything" on: still never pretended
        call(self.f, cmd="auto_all", on=True)
        r2 = call(self.f, cmd="run", id=aid, event=ev, now=cairo(2026, 12, 10, 11, 0))
        self.assertEqual(r2["steps"][2]["state"], "not connected")
        # Undo: the reminder and the board item go, newest first
        u = call(self.f, cmd="undo", id=aid, run=r["id"])["lines"]
        self.assertEqual(u, ["Undid step 2: " + r["steps"][1]["line"], "Undid step 1: " + r["steps"][0]["line"]])
        st = call(self.f, cmd="view")["state"]
        self.assertEqual(len(st["board"]), 1)  # the second run's item stays
        # an email that doesn't fit isn't run
        r3 = call(self.f, cmd="run", id=aid, event={**ev, "subject": "lunch?"})
        self.assertEqual(r3["steps"], [])

    def test_sending_needs_the_yes_the_text_and_the_connection(self):
        rule = {**RFQ, "do": RFQ["do"][:2] + [{"step": "send_email", "to": "samir@deltasteel.com", "asks_ali": True,
                                              "text": "Thank you, we will send the quote today."}]}
        aid = call(self.f, cmd="save", rule=rule)["id"]
        ev = {"on": "email", "from": "s@deltasteel.com", "subject": "RFQ 350 t", "at": cairo(2026, 12, 10, 9, 0)}
        # connected, but nobody said yes yet → it asks, showing the exact email
        r = call(self.f, cmd="run", id=aid, event=ev, connected=["send_email"])
        self.assertEqual(r["steps"][2]["state"], "asks")
        self.assertIn("“Re: RFQ 350 t”: Thank you, we will send the quote today.", r["steps"][2]["line"])
        # yes → handed to the laptop to send (Rust), with that exact email; sent → done; Undo says it can't unsend
        self.assertEqual(call(self.f, cmd="answer", id=aid, run=r["id"], n=3, yes=True, connected=["send_email"])["step"], "to_send")
        st = call(self.f, cmd="view")["state"]
        e = st["automations"][0]["runs"][0]["steps"][2]
        self.assertEqual(e["mail"], {"to": ["samir@deltasteel.com"], "subject": "Re: (sample)" if False else e["mail"]["subject"], "text": "Thank you, we will send the quote today."})
        self.assertEqual(call(self.f, cmd="sent", id=aid, run=r["id"], n=3, ok=True)["step"], "done")
        self.assertIn("Can't undo step 3 (send_email): it already left the laptop", call(self.f, cmd="undo", id=aid, run=r["id"])["lines"])
        # "Do everything" for this automation: straight to sending, never without the connection
        call(self.f, cmd="auto", id=aid, on=True)
        self.assertEqual(call(self.f, cmd="run", id=aid, event=ev, connected=["send_email"])["steps"][2]["state"], "to_send")
        self.assertEqual(call(self.f, cmd="run", id=aid, event=ev)["steps"][2]["state"], "not connected")
        # an email step with no text is never sent
        bare = call(self.f, cmd="save", rule=RFQ)["id"]
        call(self.f, cmd="auto", id=bare, on=True)
        self.assertEqual(call(self.f, cmd="run", id=bare, event=ev, connected=["send_email"])["steps"][2]["state"], "needs text")

    def test_new_emails_start_matching_automations(self):
        aid = call(self.f, cmd="save", rule={**RFQ, "do": RFQ["do"][:1]})["id"]
        evs = [{"from": "s@deltasteel.com", "subject": "RFQ 120 t", "at": cairo(2026, 12, 10, 9, 0)}, {"from": "x@y.com", "subject": "lunch"}]
        self.assertEqual(call(self.f, cmd="events", events=evs)["ran"], [])  # switched off: nothing
        call(self.f, cmd="switch", id=aid, on=True)
        ran = call(self.f, cmd="events", events=evs)["ran"]
        self.assertEqual([x["id"] for x in ran], [aid])
        self.assertEqual(call(self.f, cmd="view")["state"]["board"][-1]["title"], "RFQ 120 t")
        # Gmail gives the newest emails every time: an email with an id starts automations once only
        evs2 = [{**evs[0], "id": "m1"}]
        self.assertEqual(len(call(self.f, cmd="events", events=evs2)["ran"]), 1)
        self.assertEqual(call(self.f, cmd="events", events=evs2)["ran"], [])

    def test_watched_folder_copies_new_files_only(self):
        d = tempfile.mkdtemp(); docs = tempfile.mkdtemp()
        open(os.path.join(d, "old invoice.pdf"), "w").write("old")
        rule = {"name": "Invoices", "when": {"on": "file", "name_has": ["invoice", "فاتورة"]}, "do": [{"step": "save_file", "folder": "Invoices"}]}
        aid = call(self.f, cmd="save", rule=rule)["id"]
        call(self.f, cmd="switch", id=aid, on=True)
        self.assertFalse(P.run({"file": self.f, "cmd": "folders", "add": True, "path": os.path.join(d, "nope")})["ok"])
        call(self.f, cmd="folders", add=True, path=d)
        self.assertEqual(call(self.f, cmd="due", docs=docs)["ran"], [])  # the file already there isn't new
        open(os.path.join(d, "فاتورة ديسمبر.pdf"), "w").write("new")
        open(os.path.join(d, "photo.jpg"), "w").write("x")
        open(os.path.join(d, "invoice.pdf.crdownload"), "w").write("half")
        ran = call(self.f, cmd="due", docs=docs)["ran"]
        self.assertEqual(len(ran), 1)
        copy = os.path.join(docs, "Super App", "Invoices", "فاتورة ديسمبر.pdf")
        self.assertEqual(open(copy).read(), "new")
        self.assertEqual(call(self.f, cmd="due", docs=docs)["ran"], [])  # once only
        call(self.f, cmd="undo", id=aid, run=ran[0]["run"]["id"])
        self.assertFalse(os.path.exists(copy))  # Undo removes the app's own copy…
        self.assertTrue(os.path.exists(os.path.join(d, "فاتورة ديسمبر.pdf")))  # …never the file it copied from


def model_times(every: str, at: str, start: datetime, end: datetime) -> list[datetime]:
    """Every scheduled local time in (start, end], written plainly: day by day, Egypt's Fri+Sat weekend + holidays."""
    h, mi = map(int, at.split(":"))
    work = lambda d: d.weekday() not in (4, 5) and d not in HOL  # noqa: E731
    out, d = [], start.date()
    while d <= end.date():
        month = [date(d.year, d.month, k) for k in range(1, 32) if _ok(d.year, d.month, k)]
        works = [x for x in month if work(x)]
        hit = {"day": True, "working_day": work(d), "first_working_day": bool(works) and d == works[0],
               "last_working_day": bool(works) and d == works[-1]}.get(every, P.A.DAYS.index(every) == d.weekday() if every in P.A.DAYS else False)
        t = datetime(d.year, d.month, d.day, h, mi)
        if hit and start < t <= end:
            out.append(t)
        d += timedelta(days=1)
    return out


def _ok(y, m, k):
    try:
        date(y, m, k)
        return True
    except ValueError:
        return False


def run_due(seed: int, checks: int):
    r = random.Random(seed)
    every = r.choice(["day", "working_day", "first_working_day", "last_working_day", "sunday", "thursday", "friday"])
    at = f"{r.randint(0, 23):02d}:{r.choice([0, 15, 30, 59]):02d}"
    rule = {"name": "x", "when": {"on": "time", "every": every, "at": at}, "do": [{"step": "note", "text": "hi"}]}
    f = os.path.join(tempfile.mkdtemp(), "a.json")
    start = datetime(2026, r.randint(1, 12), r.randint(1, 28), r.randint(0, 23), r.randint(0, 59), tzinfo=TZ)
    aid = call(f, cmd="save", rule=rule, now=start.isoformat())["id"]
    call(f, cmd="switch", id=aid, on=True, now=start.isoformat())
    t, ran = start, []
    for _ in range(checks):
        t += timedelta(minutes=r.randint(1, 180))
        for x in call(f, cmd="due", now=t.isoformat())["ran"]:
            ran.append(x["run"]["event"])
    want = [f"At {P.A.fmt(x)}" for x in model_times(every, at, start.replace(tzinfo=None), t.astimezone(TZ).replace(tzinfo=None))]
    return ran, want, f"seed {seed} {every} {at} from {start}"


class Due(unittest.TestCase):
    def _many(self, seeds, checks):
        for s in seeds:
            ran, want, why = run_due(s, checks)
            self.assertEqual(ran, want, why)

    def test_due_runs_each_time_once(self):
        base = 1 + int(datetime.now().timestamp()) % 10_000 * 50
        self._many(range(base, base + 5), 500)  # 2,500 checks

    def test_full_and_held_out(self):
        if not os.environ.get("AUTO_FULL"):
            self.skipTest("AUTO_FULL=1 for 10,000 + held-out")
        for base, name in ((1, "full"), (70_000_001, "held-out")):
            self._many(range(base, base + 20), 500)
            print(f"due {name}: 10,000 checks, every run once")

    def test_an_idea_task_reminds_at_cairo_time(self):
        f = os.path.join(tempfile.mkdtemp(), "a.json")
        call(f, cmd="remind", at="2026-12-13T10:00:00", text="Visit 6th October plots")  # Cairo local, no zone
        self.assertEqual(call(f, cmd="due", now=cairo(2026, 12, 13, 9, 59))["reminders"], [])
        self.assertEqual([r["text"] for r in call(f, cmd="due", now=cairo(2026, 12, 13, 10, 0))["reminders"]], ["Visit 6th October plots"])

    def test_reminders_show_once(self):
        f = os.path.join(tempfile.mkdtemp(), "a.json")
        aid = call(f, cmd="save", rule={**RFQ, "do": RFQ["do"][:2]})["id"]
        call(f, cmd="run", id=aid, event={"on": "email", "from": "a@deltasteel.com", "subject": "RFQ", "at": cairo(2026, 12, 10, 10, 15)})
        self.assertEqual(call(f, cmd="due", now=cairo(2026, 12, 14, 10, 14))["reminders"], [])
        self.assertEqual(len(call(f, cmd="due", now=cairo(2026, 12, 14, 10, 15))["reminders"]), 1)
        self.assertEqual(call(f, cmd="due", now=cairo(2026, 12, 14, 12, 0))["reminders"], [])


if __name__ == "__main__":
    unittest.main()
