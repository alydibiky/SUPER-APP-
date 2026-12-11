"""The Automations screen's helper (Ali's OK AU-U1–U5, mockups/studio_learn_auto_combined.html). One JSON request on
stdin, one JSON answer on stdout; the automations live in one file (automations.json, in the app's folder).

The rules, their check, the dry run, the time engine (Egypt's weekend + holidays) and undo are automation.py (tested).
This adds what the screen needs:
- save / switch on / switch off / delete automations (a rule that doesn't pass `check` is never saved);
- the dry run with an example event made from the rule itself, with real dates (AU-U2);
- who decides for risky steps (send, pay, delete, install, post): Ali each time, unless "Do everything without asking
  me" is on in Settings (off at the start, AU-U4) or on for that automation; until the step's connection is ready
  (e.g. Gmail sending) it is never done, and the log says why;
- running: the safe steps are done here (board items, reminders, notes) and each run is logged step by step with
  its Undo (AU-U5); `due` runs the time rules whose time has come and returns the reminders that are due.
Times: Ali's local time (Africa/Cairo); the file keeps UTC.
"""
from __future__ import annotations

import json
import os
import sys
import uuid
from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import automation as A  # noqa: E402

TZ = ZoneInfo("Africa/Cairo")
MAX_RUNS = 50  # runs kept per automation (newest)
# the risky steps the app can really do now (Rust says, e.g. "send_email" while Gmail sending is allowed); others are
# logged "not connected yet", never pretended. An email goes out only from Rust, after the approval, for that exact text.
CONNECTED: set[str] = set()
SEND_STATE = "to_send"


def clock() -> A.Clock:
    with open(os.path.join(HERE, "egypt_holidays_2026_2032.json"), encoding="utf-8") as f:
        return A.Clock({date.fromisoformat(d) for ds in json.load(f).values() for d in ds})


def local(t: datetime) -> datetime:
    """UTC (aware) → Ali's local time, naive (the engine's times)."""
    return t.astimezone(TZ).replace(tzinfo=None)


def utc(t: datetime) -> datetime:
    """Ali's local time, naive → UTC (aware)."""
    return t.replace(tzinfo=TZ).astimezone(timezone.utc)


def empty() -> dict:
    return {"auto_all": False, "automations": [], "board": [], "reminders": [], "notes": []}


def load(path: str) -> dict:
    try:
        with open(path, encoding="utf-8") as f:
            st = json.load(f)
        return {**empty(), **st}
    except (OSError, ValueError):
        return empty()


def save(path: str, st: dict) -> None:
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    tmp = path + ".new"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(st, f, ensure_ascii=False)
    os.replace(tmp, path)


def example_event(rule: dict, now_local: datetime, c: A.Clock) -> dict:
    """An event that fits the rule, for the dry run: the first words it waits for, at the next real time."""
    w = rule["when"]
    if w["on"] == "time":
        return {"on": "time", "at": c.next_time(w, now_local)}
    if w["on"] == "email":
        return {"on": "email", "from": (w.get("from_has") or ["someone@example.com"])[0],
                "subject": " ".join(w.get("subject_has", [])[:1]) or "a new email", "at": now_local}
    return {"on": "file", "name": (w.get("name_has") or ["a new file"])[0], "at": now_local}


def event_line(ev: dict) -> str:
    if ev["on"] == "time":
        return f"At {A.fmt(ev['at'])}"
    if ev["on"] == "email":
        return f"An email from {ev['from']} with “{ev['subject']}”, {A.fmt(ev['at'])}"
    return f"A file “{ev['name']}”, {A.fmt(ev['at'])}"


def dry(rule: dict, now_local: datetime, c: A.Clock) -> dict:
    p = A.check(rule)
    if p:
        return {"problems": p, "lines": []}
    ev = example_event(rule, now_local, c)
    return {"problems": [], "event": event_line(ev), "lines": A.dry_run(rule, ev, c)}


def find(st: dict, aid: str) -> dict:
    for a in st["automations"]:
        if a["id"] == aid:
            return a
    raise KeyError(aid)


def decides(st: dict, a: dict) -> str:
    """Who says yes to a risky step: "ali" (asks each time) or "auto" (Settings switch, or this automation's)."""
    return "auto" if st["auto_all"] or a.get("auto") else "ali"


def mail_of(s: dict, ev: dict) -> dict:
    """The exact email a send step sends (shown to Ali before his yes)."""
    subj = s.get("subject") or (f"Re: {ev['subject']}" if ev.get("on") == "email" and ev.get("subject") else A.title(ev))
    return {"to": [s["to"]], "subject": subj, "text": s.get("text", "")}


def copy_in(src: str, docs: str, folder: str) -> str:
    """AE2 save_file: a copy of the new file into Documents/Super App/<folder> (never over a file); returns its path."""
    import shutil
    safe = "".join(ch for ch in folder if ch not in '<>:"|?*').replace("..", "").strip(" ./\\") or "From automations"
    dest_dir = os.path.join(docs, "Super App", safe)
    os.makedirs(dest_dir, exist_ok=True)
    base, ext = os.path.splitext(os.path.basename(src))
    dest, k = os.path.join(dest_dir, base + ext), 2
    while os.path.exists(dest):
        dest, k = os.path.join(dest_dir, f"{base} ({k}){ext}"), k + 1
    shutil.copy2(src, dest)
    return dest


DOCS = ""


def do_step(st: dict, a: dict, s: dict, ev: dict, when: datetime | None) -> dict:
    """Do one safe step inside the app; returns what Undo needs."""
    n = s["step"]
    key = uuid.uuid4().hex[:12]
    if n == "add_to_board":
        st["board"].append({"key": key, "board": s["board"], "title": A.title(ev), "from": a["id"]})
    elif n == "remind":
        st["reminders"].append({"key": key, "at": utc(when).isoformat(), "text": s["text"], "from": a["id"], "shown": False})
    elif n == "save_file" and ev.get("on") == "file" and ev.get("path") and DOCS and os.path.isfile(ev["path"]):
        dest = copy_in(ev["path"], DOCS, s.get("folder", ""))
        st["notes"].append({"key": key, "text": f"Saved “{ev['name']}” in {dest}", "from": a["id"]})
        return {"key": key, "where": "notes", "file": dest}
    elif n in ("note", "extract", "summarize", "save_file"):
        text = {"note": s.get("text", ""), "extract": f"Read {', '.join(s.get('fields', []))} from “{A.title(ev)}”",
                "summarize": f"Summarize “{A.title(ev)}”", "save_file": f"Save “{A.title(ev)}” in {s.get('folder')}"}[n]
        st["notes"].append({"key": key, "text": text, "from": a["id"]})
    return {"key": key, "where": {"add_to_board": "board", "remind": "reminders"}.get(n, "notes")}


def undo_step(st: dict, e: dict) -> None:
    u = e.get("undo") or {}
    if u.get("file") and os.path.isfile(u["file"]):
        os.remove(u["file"])  # the app's own copy (the file it copied from is never touched)
    lst = st.get(u.get("where", ""), [])
    st[u.get("where", "notes")] = [x for x in lst if x.get("key") != u.get("key")]


def run_one(st: dict, a: dict, ev: dict, now_utc: datetime, c: A.Clock, yes: set[int] | None = None) -> dict:
    """One run of an automation for an event. Risky steps: done only when allowed (asked → `yes` holds its number,
    or "do everything" is on) and their connection is ready; otherwise logged as waiting / not done, never faked."""
    who = decides(st, a)

    def ask(line: str) -> bool:
        return False  # the screen asks Ali; his yes comes back in `yes` (handled below)

    log = []
    if A.applies(a["rule"], ev):
        return {"at": now_utc.isoformat(), "event": event_line(ev), "steps": [], "skipped": A.applies(a["rule"], ev)}
    for i, s in enumerate(a["rule"]["do"], 1):
        line = A.describe(s, ev, c)
        if s["step"] == "send_email":
            m = mail_of(s, ev)
            line += f" — “{m['subject']}”: {m['text'][:140]}" if m["text"] else " (no text written yet)"
        if s["step"] in A.ASKS:
            allowed = who == "auto" or (yes is not None and i in yes)
            if not allowed:
                log.append({"n": i, "step": s["step"], "state": "asks", "line": line})
                continue
            if s["step"] not in CONNECTED:
                log.append({"n": i, "step": s["step"], "state": "not connected", "line": line})
                continue
            if s["step"] == "send_email":
                m = mail_of(s, ev)
                if not m["text"].strip():
                    log.append({"n": i, "step": s["step"], "state": "needs text", "line": line})
                    continue
                log.append({"n": i, "step": s["step"], "state": SEND_STATE, "line": line, "mail": m, "by": who})
                continue
        when = c.later(ev["at"], s["in"]) if s["step"] == "remind" else None
        log.append({"n": i, "step": s["step"], "state": "done", "line": line, "undo": do_step(st, a, s, ev, when)})
    r = {"id": uuid.uuid4().hex[:10], "at": now_utc.isoformat(), "event": event_line(ev), "steps": log}
    a["runs"] = ([r] + a.get("runs", []))[:MAX_RUNS]
    return r


def handle(req: dict) -> dict:
    global DOCS
    CONNECTED.clear()
    CONNECTED.update(x for x in req.get("connected", []) if x in A.ASKS)
    DOCS = req.get("docs") or ""
    now = datetime.fromisoformat(req["now"]) if req.get("now") else datetime.now(timezone.utc)
    nl = local(now)
    cmd = req.get("cmd")
    c = clock()
    if cmd == "check":
        return {"problems": A.check(req.get("rule") or {})}
    if cmd == "dry":
        return dry(req.get("rule") or {}, nl, c)
    path = req["file"]
    st = load(path)
    out: dict
    if cmd == "view":
        out = {}
    elif cmd == "save":
        rule = req.get("rule") or {}
        p = A.check(rule)
        if p:
            return {"problems": p}
        if req.get("id"):
            a = find(st, req["id"])
            a["rule"] = rule
        else:
            a = {"id": uuid.uuid4().hex[:10], "rule": rule, "on": False, "auto": False, "runs": [], "made": now.isoformat()}
            if rule["when"]["on"] == "time":
                a["next"] = utc(c.next_time(rule["when"], nl)).isoformat()
            st["automations"].append(a)
        out = {"id": a["id"], "problems": []}
    elif cmd == "switch":
        a = find(st, req["id"])
        a["on"] = bool(req["on"])
        if a["on"] and a["rule"]["when"]["on"] == "time":
            a["next"] = utc(c.next_time(a["rule"]["when"], nl)).isoformat()
        out = {}
    elif cmd == "auto":  # this automation does its risky steps by itself (the screen asked Ali twice)
        find(st, req["id"])["auto"] = bool(req["on"])
        out = {}
    elif cmd == "auto_all":  # Settings → Automations → "Do everything without asking me" (asked twice on screen)
        st["auto_all"] = bool(req["on"])
        out = {}
    elif cmd == "delete":
        st["automations"] = [a for a in st["automations"] if a["id"] != req["id"]]
        out = {}
    elif cmd == "run":  # "Run now" with the example event, or an event the app saw (email / file)
        a = find(st, req["id"])
        ev = req.get("event")
        ev = {**ev, "at": local(datetime.fromisoformat(ev["at"]))} if ev else example_event(a["rule"], nl, c)
        out = dict(run_one(st, a, ev, now, c, set(req.get("yes") or [])))  # a copy: the run is also inside the state
    elif cmd == "answer":  # Ali's yes to one waiting risky step of a run
        a = find(st, req["id"])
        r = next(x for x in a["runs"] if x["id"] == req["run"])
        e = next(x for x in r["steps"] if x["n"] == req["n"])
        if e["state"] == "asks":
            s_ = a["rule"]["do"][e["n"] - 1]
            if not req.get("yes"):
                e["state"] = "not done (you said no)"
            elif e["step"] not in CONNECTED:
                e["state"] = "not connected"
            elif e["step"] == "send_email":
                ev_ = {"on": "email", "subject": r["event"]}
                m = mail_of(s_, ev_)
                e.update({"state": SEND_STATE, "mail": m, "by": "ali"} if m["text"].strip() else {"state": "needs text"})
            else:
                e["state"] = "not connected"
        out = {"step": e["state"]}
    elif cmd == "remind":  # IB2: an idea made into a task: one reminder at Ali's local time (shown by the ticker)
        at = datetime.fromisoformat(req["at"])
        at = at if at.tzinfo else utc(at)
        key = uuid.uuid4().hex[:12]
        st["reminders"].append({"key": key, "at": at.astimezone(timezone.utc).isoformat(), "text": str(req.get("text", ""))[:300], "from": "idea", "shown": False})
        out = {"key": key}
    elif cmd == "sent":  # Rust sent (or couldn't send) the email of a step
        a = find(st, req["id"])
        r = next(x for x in a["runs"] if x["id"] == req["run"])
        e = next(x for x in r["steps"] if x["n"] == req["n"])
        if e["state"] == SEND_STATE:
            e["state"] = "done" if req.get("ok") else f"not sent: {req.get('why') or 'error'}"
        out = {"step": e["state"]}
    elif cmd == "events":  # AE1: new emails (read once, for the support board and here)
        ran = []
        seen = st.setdefault("seen_mail", [])
        for ev in req.get("events") or []:
            if ev.get("id"):  # Gmail gives the newest emails each time: each one starts automations once
                if ev["id"] in seen:
                    continue
                seen.append(ev["id"])
                del seen[:-2000]
            e2 = {"on": "email", "from": ev.get("from", ""), "subject": ev.get("subject", ""), "at": local(datetime.fromisoformat(ev["at"])) if ev.get("at") else nl}
            for a in st["automations"]:
                if a.get("on") and a["rule"]["when"]["on"] == "email" and not A.applies(a["rule"], e2):
                    ran.append({"id": a["id"], "run": run_one(st, a, e2, now, c)})
        out = {"ran": ran}
    elif cmd == "folders":  # AE2: the folders watched for new files (a new folder's files today are not "new")
        folder = os.path.abspath(req.get("path") or "")
        if req.get("add"):
            if not os.path.isdir(folder):
                return {"refused": "not_a_folder"}
            if folder not in [f["path"] for f in st.setdefault("folders", [])]:
                st["folders"].append({"path": folder, "seen": sorted(os.listdir(folder))[:5000]})
        else:
            st["folders"] = [f for f in st.get("folders", []) if f["path"] != folder]
        out = {}
    elif cmd == "undo":
        a = find(st, req["id"])
        r = next(x for x in a["runs"] if x["id"] == req["run"])
        out = {"lines": A.undo(r["steps"], lambda e: undo_step(st, e))}
    elif cmd == "due":  # every minute: time rules whose time came, and reminders to show
        ran = []
        for a in st["automations"]:
            if a.get("on") and a["rule"]["when"]["on"] == "time" and a.get("next") and datetime.fromisoformat(a["next"]) <= now:
                ev = {"on": "time", "at": local(datetime.fromisoformat(a["next"]))}
                ran.append({"id": a["id"], "run": run_one(st, a, ev, now, c)})
                a["next"] = utc(c.next_time(a["rule"]["when"], max(ev["at"], nl))).isoformat()
        for f in st.get("folders", []):  # AE2: files that appeared since the last look
            try:
                names = sorted(n for n in os.listdir(f["path"]) if os.path.isfile(os.path.join(f["path"], n)))
            except OSError:
                continue
            new = [n for n in names if n not in set(f["seen"]) and not n.endswith((".tmp", ".crdownload", ".part"))]
            f["seen"] = names[:5000]
            for n in new:
                ev = {"on": "file", "name": n, "path": os.path.join(f["path"], n), "at": nl}
                for a in st["automations"]:
                    if a.get("on") and a["rule"]["when"]["on"] == "file" and not A.applies(a["rule"], ev):
                        ran.append({"id": a["id"], "run": run_one(st, a, ev, now, c)})
        show = [r for r in st["reminders"] if not r["shown"] and datetime.fromisoformat(r["at"]) <= now]
        for r in show:
            r["shown"] = True
        out = {"ran": ran, "reminders": show}
    else:
        return {"refused": "bad_cmd"}
    save(path, st)
    out["today"] = nl.date().isoformat()  # Ali's day (Cairo), for the sending record
    out["state"] = {"folders": [f["path"] for f in st.get("folders", [])], "auto_all": st["auto_all"], "automations": st["automations"], "board": st["board"][-50:],
                    "reminders": [r for r in st["reminders"] if not r["shown"]][-50:], "notes": st["notes"][-50:]}
    return out


def run(req: dict) -> dict:
    try:
        out = handle(req)
    except (KeyError, ValueError, TypeError, StopIteration) as e:
        return {"ok": False, "refused": f"bad_request: {e}"}
    if "refused" in out:
        return {"ok": False, "refused": out["refused"]}
    return {"ok": True, "out": out}


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    print(json.dumps(run(json.loads(sys.stdin.buffer.read().decode("utf-8"))), ensure_ascii=False, default=str))
