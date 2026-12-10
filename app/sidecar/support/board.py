"""Support helper board (Ali's IN2 + AS2 + DS1, OK'd lines SU-U1…SU-U5, 2026-12-09). Engine only: no Gmail, no sending.

The one place that decides where each support email goes and when an approved answer may go by itself:

    sort_email(state, email, drafter, sending_on)  -> the card (column + kind)
        1. rules.check first (money, privacy, account, angry) -> "Needs you", kind "always" (SU-U2). Nothing after it
           can change that.
        2. no reply needed (auto-replies, no-reply senders, only "thanks") -> the folded "No reply needed".
        3. an approved answer whose question is exactly the same (after cleaning) -> Drafts with that answer, asking
           Send · Edit · Don't send, until it has 20 OKs with no edit; then it goes by itself (SU-U3), only while
           Gmail sending is allowed and the answer's stop switch is off.
        4. otherwise the model writes a draft (`drafter`); if it can't ("hard") -> Needs you with "Ask Claude". In the
           app the card waits in Drafts, queued, and the laptop's model writes it when the engine is idle
           (draft_next -> draft_done: code checks it with drafts.check; see "drafts by the AI" below).
    decide(state, id, "send" | "edit" | "dont", text)  -> Ali's press on a draft; one edit or Don't send resets to 0.
    move(state, id, column)                            -> drag; an "always you" card never goes to Answered/No reply.
    summary(state, day)                                -> DS1 counts; they must add up or it raises.

The state is plain JSON (kept by the app in its own folder on the laptop). Emails and answers never leave it.
Run as a helper: `python board.py < {"cmd": ..., "state": {...}, ...}` -> {"ok": true, "state": ..., "out": ...}.
"""
from __future__ import annotations

import json
import os
import re
import sys
import unicodedata

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import drafts  # noqa: E402
import rules  # noqa: E402

TRUST = 20  # SU-U3: OKs with no edit before an approved answer may go by itself
COLUMNS = ("needs_you", "drafts", "answered", "no_reply")


def empty() -> dict:
    return {"emails": {}, "order": [], "answers": {}}


# ------------------------------------------------------------------------------------------------ the question's key
_PUNCT = re.compile(r"[^\w\s]", re.U)


def key(subject: str, body: str) -> str:
    """The question in its plainest form: the writer's new words only (no quotes, no signature, no greeting),
    letters unified (rules.norm), no punctuation or emoji, single spaces. Two emails match only if this is equal."""
    text = rules.new_text(body or "")
    lines = [ln for ln in text.replace("\r", "").split("\n") if ln.strip()]
    s = rules.norm(" ".join(lines) or subject or "")
    s = _HELLO.sub("", s)
    s = "".join(c for c in s if not unicodedata.category(c).startswith("S"))  # emoji and symbols
    s = _PUNCT.sub(" ", s).replace("_", " ")
    return re.sub(r"\s+", " ", s).strip()


_HELLO = re.compile(r"^(hi|hello|hey|dear support|dear attune team|hello attune team|good morning|السلام عليكم|مساء الخير|صباح الخير|اهلا)"
                    r"( there| team| attune team)?(\s*[,،:!-]\s*|\s+)")

# ------------------------------------------------------------------------------------------------ no reply needed
_NOREPLY_FROM = re.compile(r"(no-?reply|do-?not-?reply|mailer-daemon|postmaster|notifications?@|newsletter@|bounce)", re.I)
_AUTO_SUBJ = re.compile(r"^\s*(auto(matic)?[ -]?reply|out of (the )?office|ooo\b|delivery status notification|undeliverable|"
                        r"رد تلقايي|خارج المكتب)", re.I)
_THANKS = set("thanks thank you thx ty tysm so much a lot many great awesome perfect worked works it now got ok okay all good "
              "شكرا جزيلا تسلم ايدك تسلموا متشكر متشكرين الف مرسي ميرسي تمام اشتغل خلاص اوكي".split())


def no_reply(frm: str, subject: str, body: str) -> bool:
    if _NOREPLY_FROM.search(frm or "") or _AUTO_SUBJ.match(rules.norm(subject or "")):
        return True
    words = key("", body).split()
    return 0 < len(words) <= 8 and all(w in _THANKS for w in words)


# ------------------------------------------------------------------------------------------------ the pipeline
def _card(e: dict) -> dict:
    return {"id": e["id"], "from": e.get("from", ""), "subject": e.get("subject", ""), "body": e.get("body", ""),
            "at": e.get("at", ""), "column": "drafts", "kind": "draft", "reasons": [], "evidence": [], "answer": None,
            "draft": "", "sent_by": None, "sent_text": "", "ask_claude": False, "trust": None, "ai": None}


def sort_email(state: dict, e: dict, drafter=None, sending_on: bool = False) -> dict:
    """One email from the inbox, sorted once (the same Gmail id a second time changes nothing)."""
    if e["id"] in state["emails"]:
        return state["emails"][e["id"]]
    c = _card(e)
    v = rules.check(c["subject"], c["body"])
    if v.to_ali:  # 1. code first: always Ali
        c.update(column="needs_you", kind="always", reasons=sorted(v.reasons), evidence=list(v.evidence)[:6])
    elif no_reply(c["from"], c["subject"], c["body"]):
        c.update(column="no_reply", kind="no_reply")
    else:
        k = key(c["subject"], c["body"])
        a = next((a for a in state["answers"].values() if k and k in a["keys"]), None)
        if a:
            c.update(answer=a["id"], draft=a["text"], trust=a["ok"])
            if may_go_alone(a, c, sending_on):
                c.update(column="answered", kind="auto", sent_by="rule", sent_text=a["text"])
                a["alone"] += 1
            else:
                c.update(column="drafts", kind="approved")
        else:
            d = drafter(e) if drafter else None
            if d is None:  # the laptop's model writes it when the engine is free (draft_next … draft_done)
                c.update(column="drafts", kind="draft", ai={"state": "queued", "tries": 0, "reason": ""})
            elif d.get("hard") or not (d.get("draft") or "").strip():
                c.update(column="needs_you", kind="hard", ask_claude=True)
            else:
                c.update(column="drafts", kind="draft", draft=d["draft"])
    state["emails"][c["id"]] = c
    state["order"].append(c["id"])
    return c


def may_go_alone(a: dict, c: dict, sending_on: bool) -> bool:
    """SU-U3 + SU-U2 + SU-U5: an approved answer goes by itself only after 20 OKs with no edit, with its own stop
    switch off, while Gmail sending is allowed, and never for an email the checker sends to Ali (checked again here,
    so no other path can skip it)."""
    return (sending_on and not a["stopped"] and a["ok"] >= TRUST
            and not rules.check(c["subject"], c["body"]).to_ali)


# ------------------------------------------------------------------------------------------------ drafts by the AI
# A card's "ai": None (not for the AI) or {"state": queued | writing | done | needs_you | hard | stopped, "tries", "reason"}.
# queued -> writing (draft_next) -> done (checked draft on the card) | needs_you (2 tries failed the check: reason shown)
#                                 | hard (the model said HARD: Needs you + Ask Claude) | queued (engine busy: draft_wait)
# queued/writing -> stopped (Ali opened the card: draft_cancel; "Write a draft with the AI" queues it again).
# Nothing here sends: a draft is text on a card; Send is Ali's press (decide), through Connections' one approval.

def _drafting(c: dict) -> bool:
    return c["column"] == "drafts" and c["kind"] == "draft" and not c["sent_by"]


def draft_next(state: dict):
    """The oldest card waiting for a draft, now 'writing', with the model's messages; None when there is none."""
    for cid in state["order"]:
        c = state["emails"][cid]
        if (c.get("ai") or {}).get("state") == "queued" and _drafting(c):
            c["ai"] = {"state": "writing", "tries": 0, "reason": ""}
            return {"id": cid, "messages": drafts.prompt(c["subject"], c["body"], list(state["answers"].values()))}
    return None


def _answer_texts(state: dict) -> list:
    return [t for a in state["answers"].values() for t in [a["text"], *a["keys"]]]


def draft_done(state: dict, cid: str, text: str) -> dict:
    """The model's draft: code checks it. ok -> on the card; first failure -> the model is told exactly what is wrong
    (fix messages back); second failure -> 'Draft needs you' with the reason; HARD -> Needs you + Ask Claude.
    A card Ali opened, moved or answered meanwhile is left as it is ('cancelled')."""
    c = state["emails"].get(cid) or _refuse("no_card")
    ai = c.get("ai") or {}
    if ai.get("state") != "writing" or not _drafting(c):
        return {"state": "cancelled"}
    ai["tries"] = ai.get("tries", 0) + 1
    chk = drafts.check(c["subject"], c["body"], text, _answer_texts(state))
    if chk.hard:
        ai.update(state="hard", reason="the AI could not answer it")
        c.update(column="needs_you", kind="hard", ask_claude=True, draft="")
        return {"state": "hard"}
    if chk.ok():
        ai.update(state="done", reason="")
        c["draft"] = text.strip()
        return {"state": "done"}
    if ai["tries"] < 2:
        msgs = drafts.prompt(c["subject"], c["body"], list(state["answers"].values()))
        msgs += [{"role": "assistant", "content": text}, {"role": "user", "content": drafts.fix_message(chk)}]
        return {"state": "fix", "messages": msgs, "problem": drafts.reason(chk)}
    ai.update(state="needs_you", reason=drafts.reason(chk))
    c["draft"] = ""
    return {"state": "needs_you", "reason": ai["reason"]}


def draft_wait(state: dict, cid: str) -> dict:
    """The engine is busy or off: back in the queue (tried again when it is idle)."""
    c = state["emails"].get(cid) or _refuse("no_card")
    if (c.get("ai") or {}).get("state") == "writing":
        c["ai"]["state"] = "queued"
    return c


def draft_cancel(state: dict, cid: str) -> dict:
    """Ali opened the card: the AI stops (he writes it, or presses 'Write a draft with the AI' to ask again)."""
    c = state["emails"].get(cid) or _refuse("no_card")
    if (c.get("ai") or {}).get("state") in ("queued", "writing"):
        c["ai"]["state"] = "stopped"
    return c


def draft_again(state: dict, cid: str) -> dict:
    """'Write a draft with the AI' on a card in Drafts with no draft: queued again."""
    c = state["emails"].get(cid) or _refuse("no_card")
    if not _drafting(c):
        _refuse("not_a_draft")
    c["ai"] = {"state": "queued", "tries": 0, "reason": ""}
    c["draft"] = ""
    return c


# ------------------------------------------------------------------------------------------------ Ali's presses
class Refused(Exception):
    pass


def decide(state: dict, cid: str, act: str, text: str | None = None) -> dict:
    """Send · Edit · Don't send on a card. Send = the draft as it is; Edit = Ali's changed text is sent (any change
    resets the approved answer's count to 0); Don't send = nothing is sent, the count goes to 0, the card goes to
    Needs you. An "always you" card is only ever sent with Ali's own words."""
    c = state["emails"].get(cid) or _refuse("no_card")
    if c["column"] == "answered":
        _refuse("already_answered")
    a = state["answers"].get(c["answer"]) if c["answer"] else None
    if act == "dont":
        if a:
            a["ok"] = 0
        c.update(column="needs_you", kind=c["kind"] if c["kind"] in ("always", "hard") else "ali", draft="")
        return c
    if act not in ("send", "edit"):
        _refuse("bad_action")
    out = c["draft"] if act == "send" else (text if text is not None else "")
    if not out.strip():
        _refuse("empty")
    if c["kind"] == "always" and act == "send" and not c["draft"].strip():
        _refuse("write_it_yourself")
    if a:
        c["trust_before"] = a["ok"]
        if act == "send" or out == a["text"]:
            a["ok"] += 1
        else:
            a["ok"] = 0
    c.update(column="answered", sent_by="ali", sent_text=out, trust=a["ok"] if a else None)
    return c


def unsend(state: dict, cid: str) -> dict:
    """The send did not happen (Gmail refused, line down): the card goes back to Drafts, nothing counted for it."""
    c = state["emails"].get(cid) or _refuse("no_card")
    if c["column"] != "answered" or not c["sent_by"]:
        _refuse("not_sent")
    a = state["answers"].get(c["answer"]) if c["answer"] else None
    if a and c["sent_by"] == "rule":
        a["alone"] = max(0, a["alone"] - 1)
    elif a and c["sent_by"] == "ali":
        a["ok"] = c["trust_before"] if c.get("trust_before") is not None else a["ok"]
    c.update(column="drafts" if c["kind"] != "always" else "needs_you", sent_by=None, sent_text="",
             kind=c["kind"] if c["kind"] != "auto" else "approved")
    return c


def approve(state: dict, cid: str, name: str) -> dict:
    """Save Ali's sent reply as an approved answer for this exact question (count starts at 0). Never for an
    "always you" email (those are never answered alone)."""
    c = state["emails"].get(cid) or _refuse("no_card")
    if c["kind"] == "always":
        _refuse("always_you")
    if c["column"] != "answered" or c["sent_by"] != "ali":
        _refuse("send_it_first")
    k = key(c["subject"], c["body"])
    if not k:
        _refuse("empty")
    for a in state["answers"].values():
        if k in a["keys"]:
            _refuse("already_approved")
    aid = "a%d" % (len(state["answers"]) + 1)
    while aid in state["answers"]:
        aid += "x"
    a = {"id": aid, "name": (name or "").strip()[:60] or c["subject"][:60], "text": c["sent_text"], "keys": [k],
         "ok": 0, "alone": 0, "stopped": False}
    state["answers"][aid] = a
    c["answer"] = aid
    return a


def stop(state: dict, aid: str, on: bool) -> dict:
    """Each answer's own stop switch: on = it never goes by itself (it asks every time); the count is kept."""
    a = state["answers"].get(aid) or _refuse("no_answer")
    a["stopped"] = bool(on)
    return a


def move(state: dict, cid: str, to: str) -> dict:
    """Drag a card to another column (SU-U1). Nothing is sent by a drag. An "always you" card may move between
    Needs you and Drafts only (SU-U2)."""
    c = state["emails"].get(cid) or _refuse("no_card")
    if to not in COLUMNS:
        _refuse("bad_column")
    if c["kind"] == "always" and to in ("answered", "no_reply") and c["sent_by"] != "ali":
        _refuse("always_you")
    if c["column"] == "answered" and c["sent_by"]:
        _refuse("already_sent")
    c["column"] = to
    return c


def _refuse(why: str):
    raise Refused(why)


# ------------------------------------------------------------------------------------------------ DS1 morning card
def summary(state: dict, day: str) -> dict:
    """Yesterday's counts for the 08:00 card: answered + drafts + always you + hard + no reply = emails (checked),
    and every card still waiting (any day). `day` = "2026-12-09"."""
    cards = [state["emails"][i] for i in state["order"] if state["emails"][i]["at"][:10] == day]
    n = {"answered": 0, "drafts": 0, "always": 0, "hard": 0, "no_reply": 0}
    for c in cards:
        col = c["column"]
        if col == "needs_you":
            n["always" if c["kind"] == "always" else "hard"] += 1
        else:
            n[col] += 1
    n["emails"] = len(cards)
    if sum(v for k, v in n.items() if k != "emails") != n["emails"]:
        raise AssertionError("summary does not add up")
    waiting = [{"id": c["id"], "from": c["from"], "subject": c["subject"], "column": c["column"]}
               for c in (state["emails"][i] for i in state["order"]) if c["column"] in ("needs_you", "drafts")]
    return {"day": day, "counts": n, "waiting": waiting, "auto": sum(1 for c in cards if c["sent_by"] == "rule")}


# ------------------------------------------------------------------------------------------------ helper entry
def run(req: dict) -> dict:
    st = req.get("state") or empty()
    cmd = req.get("cmd")
    try:
        if cmd == "sort":
            drafts = req.get("drafts") or {}
            out = [sort_email(st, e, lambda e: drafts.get(e["id"]), bool(req.get("sending_on"))) for e in req["emails"]]
        elif cmd == "decide":
            out = decide(st, req["id"], req["act"], req.get("text"))
        elif cmd == "unsend":
            out = unsend(st, req["id"])
        elif cmd == "approve":
            out = approve(st, req["id"], req.get("name", ""))
        elif cmd == "stop":
            out = stop(st, req["id"], req["on"])
        elif cmd == "move":
            out = move(st, req["id"], req["to"])
        elif cmd == "draft_next":
            out = draft_next(st)
        elif cmd == "draft_done":
            out = draft_done(st, req["id"], req.get("text") or "")
        elif cmd == "draft_wait":
            out = draft_wait(st, req["id"])
        elif cmd == "draft_cancel":
            out = draft_cancel(st, req["id"])
        elif cmd == "draft_again":
            out = draft_again(st, req["id"])
        elif cmd == "summary":
            out = summary(st, req["day"])
        elif cmd == "check":
            v = rules.check(req.get("subject", ""), req.get("body", ""))
            out = {"to_ali": v.to_ali, "reasons": sorted(v.reasons)}
        else:
            return {"ok": False, "refused": "bad_cmd"}
    except Refused as e:
        return {"ok": False, "refused": str(e)}
    return {"ok": True, "state": st, "out": out}


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    print(json.dumps(run(json.loads(sys.stdin.buffer.read().decode("utf-8"))), ensure_ascii=False))
