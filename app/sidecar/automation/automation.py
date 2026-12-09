"""Automation builder: "when X → do Y" (helper Task 38, FULL_PLAN §8). The safe core; no screen yet.

Example (FULL_PLAN): "When an RFQ email arrives → add it to the board → extract the data → remind me in 2 days."
The AI turns Ali's words into a RULE in the exact format below; this code then
- `check(rule)`: refuses a rule with an unknown step, a missing detail, a bad time, or an unsafe step (send, pay,
  delete, install, post) that is not marked "asks_ali": true;
- `dry_run(rule, event)`: says exactly what would happen, step by step, with real dates, and does nothing;
- `next_time(when, after)` / `later(start, "2 working days")`: the time engine, with Egypt's weekend (Friday +
  Saturday) and holidays (the dates come from the app's one list, `app/tools` hijri.rs, passed in by the desktop);
- `run(rule, event, do, ask)`: runs the steps through the app's own handlers; an unsafe step runs only after `ask`
  (Ali) says yes for that exact step; every done step goes into the undo log;
- `undo(log, undo_do)`: reverses the done steps, newest first.

THE FORMAT the AI must produce (JSON):
  {"name": "RFQ emails",
   "when": {"on": "email", "from_has": ["@deltasteel"], "subject_has": ["RFQ", "طلب عرض سعر"]}
        or {"on": "file", "name_has": ["invoice", "فاتورة"]}
        or {"on": "time", "every": "day" | "sunday"…"saturday" | "working_day" | "first_working_day"
                          | "last_working_day", "at": "HH:MM"},
   "do": [{"step": "add_to_board", "board": "RFQs"},
          {"step": "extract", "fields": ["crane", "tons", "site", "dates"]},
          {"step": "remind", "in": "2 days" | "3 working days" | "4 hours" | "30 minutes", "text": "Reply to the RFQ"},
          {"step": "send_email", "to": "samir@example.com", "asks_ali": true}]}
  Word lists match any one word, ignoring case, extra spaces, invisible marks, Arabic letter forms and digits.
  Times are Ali's local time (Cairo); the desktop converts to and from the clock.
"""
from __future__ import annotations

import re
from datetime import date, datetime, timedelta

SAFE = {"add_to_board": ("board",), "extract": ("fields",), "remind": ("in", "text"), "note": ("text",),
        "summarize": (), "save_file": ("folder",)}
ASKS = {"send_email": ("to",), "send_whatsapp": ("to",), "pay": ("amount",), "delete": ("what",),
        "install": ("what",), "post": ("where",)}
DAYS = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"]
EVERY = set(DAYS) | {"day", "working_day", "first_working_day", "last_working_day"}
WEEKEND = (4, 5)  # Friday, Saturday
UNITS = {"minute": "minutes", "minutes": "minutes", "hour": "hours", "hours": "hours", "day": "days", "days": "days",
         "working day": "working", "working days": "working", "week": "weeks", "weeks": "weeks"}
_INVIS = re.compile("[­​-‏‪-‮⁦-⁩﻿ـ]")
_AR = str.maketrans("٠١٢٣٤٥٦٧٨٩أإآىةؤئ", "0123456789اااىهوي")


def fold(s: str) -> str:
    s = _INVIS.sub("", s or "").translate(_AR).replace("ى", "ي")
    s = re.sub("[ً-ْ]", "", s)  # tashkeel
    return " ".join(s.casefold().split())


def has_any(text: str, words: list[str]) -> bool:
    t = fold(text)
    return any(fold(w) and fold(w) in t for w in words)


def parse_at(at: str) -> tuple[int, int]:
    m = re.fullmatch(r"\s*(\d{1,2}):(\d{2})\s*", (at or "").translate(_AR))
    if not m or int(m.group(1)) > 23 or int(m.group(2)) > 59:
        raise ValueError(f"bad time {at!r} (use HH:MM)")
    return int(m.group(1)), int(m.group(2))


def parse_in(s: str) -> tuple[int, str]:
    m = re.fullmatch(r"\s*(\d+)\s+([a-z ]+?)\s*", fold(s))
    if not m or m.group(2) not in UNITS or int(m.group(1)) <= 0 or int(m.group(1)) > 3650:
        raise ValueError(f"bad 'in' {s!r} (like '2 days', '3 working days', '4 hours')")
    return int(m.group(1)), UNITS[m.group(2)]


class Clock:
    """Egypt's working days: Friday + Saturday off, plus the holiday dates given (from app/tools)."""

    def __init__(self, holidays: set[date] | None = None):
        self.holidays = holidays or set()

    def working(self, d: date) -> bool:
        return d.weekday() not in WEEKEND and d not in self.holidays

    def first_working(self, y: int, m: int) -> date:
        d = date(y, m, 1)
        while not self.working(d):
            d += timedelta(days=1)
        return d

    def last_working(self, y: int, m: int) -> date:
        d = date(y + (m == 12), m % 12 + 1, 1) - timedelta(days=1)
        while not self.working(d):
            d -= timedelta(days=1)
        return d

    def matches(self, every: str, d: date) -> bool:
        if every == "day":
            return True
        if every in DAYS:
            return d.weekday() == DAYS.index(every)
        if every == "working_day":
            return self.working(d)
        if every == "first_working_day":
            return d == self.first_working(d.year, d.month)
        if every == "last_working_day":
            return d == self.last_working(d.year, d.month)
        raise ValueError(every)

    def next_time(self, when: dict, after: datetime) -> datetime:
        """The first run strictly after `after` (local time)."""
        h, mi = parse_at(when["at"])
        every = when["every"]
        d = after.date()
        if every in ("first_working_day", "last_working_day"):
            # straight to the month's day (no day-by-day walk)
            y, m = d.year, d.month
            for _ in range(3):
                day = self.first_working(y, m) if every == "first_working_day" else self.last_working(y, m)
                t = datetime(day.year, day.month, day.day, h, mi)
                if t > after:
                    return t
                y, m = (y + 1, 1) if m == 12 else (y, m + 1)
            raise ValueError("no run found")
        for i in range(400):
            day = d + timedelta(days=i)
            t = datetime(day.year, day.month, day.day, h, mi)
            if t > after and self.matches(every, day):
                return t
        raise ValueError("no run found")

    def later(self, start: datetime, spec: str) -> datetime:
        n, unit = parse_in(spec)
        if unit == "minutes":
            return start + timedelta(minutes=n)
        if unit == "hours":
            return start + timedelta(hours=n)
        if unit == "days":
            return start + timedelta(days=n)
        if unit == "weeks":
            return start + timedelta(weeks=n)
        d, left = start.date(), n
        while left:
            d += timedelta(days=1)
            if self.working(d):
                left -= 1
        return datetime.combine(d, start.time())


def check(rule: dict) -> list[str]:
    """Problems that stop a rule from being saved ([] = fine)."""
    out = []
    if not isinstance(rule, dict) or not isinstance(rule.get("do"), list) or not rule.get("do"):
        return ["a rule needs 'when' and at least one step in 'do'"]
    w = rule.get("when") or {}
    on = w.get("on")
    if on == "time":
        if w.get("every") not in EVERY:
            out.append(f"'every' must be one of: {', '.join(sorted(EVERY))}")
        try:
            parse_at(w.get("at", ""))
        except ValueError as e:
            out.append(str(e))
    elif on not in ("email", "file"):
        out.append("'when.on' must be email, file or time")
    for i, s in enumerate(rule["do"], 1):
        name = s.get("step") if isinstance(s, dict) else None
        if name in SAFE:
            need = SAFE[name]
        elif name in ASKS:
            need = ASKS[name]
            if s.get("asks_ali") is not True:
                out.append(f"step {i} ({name}) must ask you first: add \"asks_ali\": true")
        else:
            out.append(f"step {i}: unknown step {name!r}")
            continue
        for k in need:
            if not s.get(k):
                out.append(f"step {i} ({name}) needs '{k}'")
        if name == "remind" and s.get("in"):
            try:
                parse_in(s["in"])
            except ValueError as e:
                out.append(f"step {i}: {e}")
    return out


def applies(rule: dict, event: dict) -> str | None:
    """None when the rule applies to this event, else why not (in plain words)."""
    w = rule["when"]
    if w["on"] != event.get("on"):
        return f"not a {w['on']} event"
    for key, field in (("from_has", "from"), ("subject_has", "subject"), ("name_has", "name")):
        if w.get(key) and not has_any(event.get(field, ""), w[key]):
            return f"the {field} has none of: {', '.join(w[key])}"
    return None


def fmt(t: datetime) -> str:
    return t.strftime("%a ") + str(t.day) + t.strftime(" %b %Y, %H:%M")


def title(event: dict) -> str:
    return event.get("subject") or event.get("name") or "the scheduled run"


def describe(step: dict, event: dict, clock: Clock) -> str:
    n = step["step"]
    if n == "add_to_board":
        return f"Add “{title(event)}” to the board {step['board']}"
    if n == "extract":
        return f"Read {', '.join(step['fields'])} from it"
    if n == "remind":
        return f"Remind you on {fmt(clock.later(event['at'], step['in']))}: {step['text']}"
    if n == "note":
        return f"Write a note: {step['text']}"
    if n == "summarize":
        return "Summarize it"
    if n == "save_file":
        return f"Save the attachment in {step['folder']}"
    what = {"send_email": f"send an email to {step.get('to')}", "send_whatsapp": f"send a WhatsApp message to {step.get('to')}",
            "pay": f"pay {step.get('amount')}", "delete": f"delete {step.get('what')}", "install": f"install {step.get('what')}",
            "post": f"post on {step.get('where')}"}[n]
    return f"Ask you first, then {what}"


def dry_run(rule: dict, event: dict, clock: Clock) -> list[str]:
    problems = check(rule)
    if problems:
        return ["Can't run: " + p for p in problems]
    why = applies(rule, event)
    if why:
        return [f"Not run: {why}."]
    lines = [f"{i}. {describe(s, event, clock)}" for i, s in enumerate(rule["do"], 1)]
    return lines + ["Nothing is done in a dry run."]


def run(rule: dict, event: dict, clock: Clock, do, ask) -> list[dict]:
    """`do(step, event, when)` runs one step and returns what undo needs; `ask(line)` is Ali's yes/no for one step."""
    if check(rule):
        raise ValueError("this rule can't run: " + "; ".join(check(rule)))
    if applies(rule, event):
        return []
    log = []
    for i, s in enumerate(rule["do"], 1):
        line = describe(s, event, clock)
        if s["step"] in ASKS:
            if s.get("asks_ali") is not True or ask(line) is not True:
                log.append({"n": i, "step": s["step"], "state": "not done (you said no)", "line": line})
                continue
        when = clock.later(event["at"], s["in"]) if s["step"] == "remind" else None
        undo_info = do(s, event, when)
        log.append({"n": i, "step": s["step"], "state": "done", "line": line, "undo": undo_info})
    return log


def undo(log: list[dict], undo_do) -> list[str]:
    """Reverse the done steps, newest first. A sent email can't be unsent: it is reported, not hidden."""
    out = []
    for e in reversed(log):
        if e["state"] != "done":
            continue
        if e["step"] in ("send_email", "send_whatsapp", "pay", "post"):
            out.append(f"Can't undo step {e['n']} ({e['step']}): it already left the laptop")
            continue
        undo_do(e)
        e["state"] = "undone"
        out.append(f"Undid step {e['n']}: {e['line']}")
    return out
