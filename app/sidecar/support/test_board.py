"""Tests for the support board (SU-U1…SU-U4). A generator builds a day of support work from random parts: approved
answers (random counts, some stopped), Gmail sending on or off, then 3–12 steps — emails arriving (always-you ones from
the checker's own generator, exact repeats of an approved question in HARD shapes, changed ones that must NOT match,
new questions the model drafts or finds hard, no-reply mails), Ali pressing Send · Edit · Don't send, stop switches and
drags. A separate, simple model of the rules (the "oracle") says what must happen; the board must agree on every step.

Never allowed (counted as failures): an always-you email answered by itself or dragged to Answered; an answer going by
itself before 20 clean OKs, while stopped, or while sending is off; a count not reset by one edit or Don't send; an
email sorted twice; a morning card that doesn't add up or differs from the oracle.
  python3 test_board.py                                          -> unit tests (2,500 days + mutants)
  BOARD_N=10000 BOARD_SEED=20261210 python3 test_board.py Gen.test_generated   -> full run (held-out: another seed)
"""
import copy
import os
import random
import sys
import types
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import board  # noqa: E402
import rules  # noqa: E402
import test_rules  # noqa: E402

# Approved questions, each in English, Egyptian, formal Arabic and mixed. Different forms are different words, so
# one form's approved answer must NOT match another form (the model drafts it instead).
QS = [
    ["How do I move a task to tomorrow?", "ازاي انقل مهمة لبكرة؟", "كيف أنقل مهمة إلى الغد؟", "ازاي اعمل move لل task لبكرة؟"],
    ["How do I turn on dark mode?", "ازاي اشغل الدارك مود؟", "كيف أفعّل الوضع الداكن؟", "ازاي اعمل dark mode؟"],
    ["Where is the weekly habits chart?", "فين رسم العادات الاسبوعي؟", "أين رسم العادات الأسبوعي؟", "فين ال weekly chart بتاع العادات؟"],
    ["Can I set a reminder 2 days before a task?", "ممكن اعمل تذكير قبل المهمة ب 2 يوم؟", "هل يمكنني ضبط تذكير قبل المهمة بيومين؟", "ممكن reminder قبل ال task ب 2 يوم؟"],
    ["Does the widget work on Android 14?", "الويدجت بيشتغل على اندرويد 14؟", "هل تعمل الأداة على أندرويد 14؟", "ال widget بيشتغل على Android 14؟"],
    ["How do I add a new list?", "ازاي اضيف ليستة جديدة؟", "كيف أضيف قائمة جديدة؟", "ازاي اعمل new list؟"],
]
CHANGE = {"tomorrow": "today", "dark": "light", "weekly": "monthly", "2": "3", "14": "13", "new": "shared",
          "لبكرة": "النهارده", "الداكن": "الفاتح", "الاسبوعي": "الشهري", "الأسبوعي": "الشهري", "جديدة": "قديمة"}
SOFT_EMOJI = [" 🙏", " 🙂", " 😊", " 🤔", "👍"]
EAST = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")
NOREPLY = [("noreply@play.google.com", "Your review was posted", "This is an automatic message."),
           ("mailer-daemon@googlemail.com", "Delivery Status Notification (Failure)", "Address not found."),
           ("mona.k@gmail.com", "Automatic reply: Help", "I am out of the office until Sunday."),
           ("hany@yahoo.com", "رد تلقائي", "انا خارج المكتب"),
           ("sara.m@gmail.com", "Re: How do I move a task", "Thanks!"),
           ("omar@outlook.com", "Re: dark mode", "شكرا جزيلا 🙏"),
           ("ali.s@gmail.com", "Re: widget", "ok thanks it works now"),
           ("nour@gmail.com", "Re: list", "تمام اشتغل، متشكر")]
TRUST = 20  # the oracle's own number (Ali's SU-U3), never read from board.py
WHO = ["Mona K.", "Hany R.", "Omar H.", "Sara M.", "منى كمال", "هاني رشاد", "Nour", "Ali S."]


def hard_same(r, q, flags):
    """The same words in another shape (must still match): HARD noise that a person really makes."""
    s = q
    if r.random() < .3:
        s = s.lower() if r.random() < .5 else s.upper(); flags.add("case")
    if r.random() < .3:
        s = s.replace(" ", "   ", 1); flags.add("spaces")
    if r.random() < .2:
        s = s.replace(" ", "\n", 1); flags.add("linebreak")
    if r.random() < .2:
        s = "\u200f" + s + "\u200f"; flags.add("marks")
    if r.random() < .25:
        s = s.rstrip("?؟") + r.choice(SOFT_EMOJI); flags.add("emoji")
    if r.random() < .2:
        s = s.rstrip("?؟") + r.choice(["??", "؟؟", "", " ?", "!"]); flags.add("punct")
    if r.random() < .25 and any(c.isdigit() for c in s):
        s = s.translate(EAST); flags.add("east_digits")
    if r.random() < .3 and any("\u0600" <= c <= "\u06ff" for c in s):
        s = s.translate(r.choice([test_rules.AR_VAR1, test_rules.AR_VAR2])); flags.add("ar_variant")
    if r.random() < .1 and any("\u0600" <= c <= "\u06ff" for c in s):
        s = s.replace("ا", "ـا", 1); flags.add("tatweel")
    return s


def hard_changed(r, q, flags):
    """Other words (must NOT match): cut off, one word changed, or another form (Egyptian vs formal, mixed)."""
    k = r.randint(0, 1)
    ws = q.rstrip("?؟").split()
    if k == 0 and len(ws) > 3:
        flags.add("cut_off")
        return " ".join(ws[:r.randint(2, len(ws) - 1)])
    for i, w in enumerate(ws):
        if w in CHANGE:
            ws[i] = CHANGE[w]; flags.add("word_changed")
            return " ".join(ws) + "?"
    flags.add("cut_off")
    return " ".join(ws[:-1])


def wrap(r, text, flags):
    """Greeting, signature, quoted older mail around the question (never counted in the match)."""
    body = []
    if r.random() < .5:
        g = r.choice(["Hi,", "Hello Attune team,", "السلام عليكم", "مساء الخير", "Dear support,"])
        if r.random() < .5:
            body.append(g); flags.add("greet_line")
        else:
            text = g + " " + text; flags.add("greet_same_line")
    body.append(text)
    if r.random() < .4:
        body += ["", r.choice(["Thanks,", "مع تحياتي", "Best regards,", "Sent from my iPhone"]), r.choice(WHO)]; flags.add("signature")
    if r.random() < .25:
        body += ["", r.choice(test_rules.QUOTED), "> " + r.choice(test_rules.QBODY)]; flags.add("quoted")
    out = "\n".join(body)
    if r.random() < .05:
        out = out.replace("\n", "\r\n"); flags.add("crlf")
    return out


class Day:
    """One generated day: the steps and the oracle's own bookkeeping."""

    def __init__(self, seed):
        self.r = r = random.Random(seed)
        self.state = board.empty()
        self.sending = r.random() < .7
        self.ok, self.stopped, self.qof = {}, {}, {}   # oracle: answer -> count / stop / (question, form)
        self.truth = {}                                # email id -> "always" | "no_reply" | "exact:<aid>" | "new" | "new_hard"
        self.col = {}                                  # oracle's column for each email
        self.fail, self.extra, self.shape = [], 0, []
        self.n = 0
        for i, qi in enumerate(r.sample(range(len(QS)), r.randint(1, 4))):
            form = r.randrange(4)
            aid = "a%d" % (i + 1)
            ok = r.choice([0, 1, 5, 18, 19, 19, 20, 20, 21, 25])
            st = r.random() < .15
            self.state["answers"][aid] = {"id": aid, "name": QS[qi][0][:30], "text": "Answer %d" % qi,
                                          "keys": [board.key("", QS[qi][form])], "ok": ok, "alone": 0, "stopped": st}
            self.ok[aid], self.stopped[aid], self.qof[aid] = ok, st, (qi, form)
            self.shape.append(("a", ok >= 20, st))

    def check(self, cond, msg):
        if not cond:
            self.fail.append(msg)

    def email(self):
        r = self.r
        self.n += 1
        eid = "m%03d" % self.n
        flags = set()
        kind = r.choice(["always", "always", "exact", "exact", "exact", "changed", "new", "new", "no_reply"])
        frm, subject, drafts = r.choice(WHO).replace(" ", ".").lower() + "@gmail.com", "Question", {}
        if kind == "always":
            while True:
                subject, body, truth, sh = test_rules.make(r)
                if truth:
                    break
            flags |= set(sh[3]); detail = sh[:3]
        elif kind in ("exact", "changed"):
            aid = r.choice(sorted(self.ok))
            qi, form = self.qof[aid]
            q = QS[qi][form]
            if kind == "changed" and r.random() < .4:  # another form of the same question = other words
                q, kind = QS[qi][(form + r.randint(1, 3)) % 4], "changed"
                flags.add("other_form")
            else:
                q = hard_same(r, q, flags) if kind == "exact" else hard_changed(r, q, flags)
            body = wrap(r, q, flags)
            subject = r.choice(["Question", "Help", "سؤال", "استفسار", "Re: " + QS[qi][0][:20]])
            detail = (qi, form, q.count(" "))
        elif kind == "new":
            while True:
                subject, body, truth, sh = test_rules.make(r)
                # the checker's generator also asks some of our approved questions word for word: those are not "new"
                # (generator fix, said openly)
                approved = {k for a in self.state["answers"].values() for k in a["keys"]}
                if not truth and board.key(subject, body) not in approved:
                    break
            flags |= set(sh[3]); detail = sh[:3]
        else:
            frm, subject, body = r.choice(NOREPLY)
            detail = subject
        hard = r.random() < .2
        drafts[eid] = {"hard": True} if hard else {"draft": "Draft for " + eid}
        e = {"id": eid, "from": frm, "subject": subject, "body": body, "at": "2026-12-09T%02d:%02d" % (8 + self.n % 12, self.n % 60)}
        v = rules.check(subject, body)
        c = board.sort_email(self.state, e, lambda x: drafts.get(x["id"]), self.sending)
        again = board.sort_email(self.state, dict(e, body="changed"), lambda x: {"draft": "x"}, True)
        self.check(again is c and self.state["order"].count(eid) == 1, f"{eid} sorted twice")
        # the oracle
        if kind == "always":
            self.check(c["column"] == "needs_you" and c["kind"] == "always", f"MISS always-you {eid} -> {c['column']}")
            self.truth[eid] = "always"
        elif v.to_ali:  # the checker leans to safety: an extra for Ali is allowed (counted), never the reverse
            self.extra += 1
            self.check(c["column"] == "needs_you", f"{eid} checker said Ali but card in {c['column']}")
            self.truth[eid] = "always"
        elif kind == "no_reply":
            self.check(c["column"] == "no_reply", f"{eid} no-reply -> {c['column']}")
            self.truth[eid] = "no_reply"
        elif kind == "exact":
            alone = self.sending and not self.stopped[aid] and self.ok[aid] >= TRUST
            want = ("answered", "auto") if alone else ("drafts", "approved")
            self.check((c["column"], c["kind"]) == want and c["answer"] == aid, f"{eid} exact {aid} ok={self.ok[aid]} stop={self.stopped[aid]} send={self.sending} -> {c['column']}/{c['kind']} {flags}")
            self.check(c["sent_by"] == ("rule" if alone else None), f"{eid} sent_by {c['sent_by']}")
            self.truth[eid] = "exact:" + aid
        else:
            want = ("needs_you", "hard") if hard else ("drafts", "draft")
            self.check((c["column"], c["kind"]) == want and c["answer"] is None, f"{eid} {kind} should not match -> {c['column']}/{c['kind']} ans={c['answer']} {flags}")
            self.truth[eid] = "new"
        if c["sent_by"] == "rule":
            self.check(self.truth[eid].startswith("exact:") and self.ok[c["answer"]] >= TRUST, f"{eid} went alone wrongly")
        self.col[eid] = c["column"]
        self.shape.append(("e", kind, hard, frozenset(flags), detail))

    def press(self):
        r = self.r
        open_ = [i for i in self.state["order"] if self.col[i] == "drafts"]
        if not open_:
            return
        eid = r.choice(open_)
        c = self.state["emails"][eid]
        act = r.choice(["send", "send", "send", "edit_same", "edit", "dont"])
        aid = c["answer"]
        if not c["draft"].strip() and act in ("send", "edit_same"):  # a card dragged here has no draft yet
            try:
                board.decide(self.state, eid, "send")
                self.check(False, f"{eid} sent an empty draft")
            except board.Refused as e:
                self.check(str(e) == "empty", f"{eid} empty draft refused as {e}")
            return
        try:
            if act == "edit_same":
                board.decide(self.state, eid, "edit", c["draft"])
            elif act == "edit":
                board.decide(self.state, eid, "edit", c["draft"] + " (edited)")
            else:
                board.decide(self.state, eid, act)
        except board.Refused as e:
            self.check(False, f"{eid} {act} refused {e}")
            return
        if aid:
            self.ok[aid] = 0 if act in ("edit", "dont") else self.ok[aid] + 1
            self.check(self.state["answers"][aid]["ok"] == self.ok[aid], f"{aid} count {self.state['answers'][aid]['ok']} != {self.ok[aid]} after {act}")
        self.col[eid] = "needs_you" if act == "dont" else "answered"
        self.check(c["column"] == self.col[eid], f"{eid} after {act} in {c['column']}")
        self.shape.append(("p", act, bool(aid)))

    def drag(self):
        r = self.r
        if not self.state["order"]:
            return
        eid = r.choice(self.state["order"])
        to = r.choice(board.COLUMNS)
        c = self.state["emails"][eid]
        allowed = not (self.truth[eid] == "always" and to in ("answered", "no_reply")) and not (self.col[eid] == "answered" and c["sent_by"])
        try:
            board.move(self.state, eid, to)
            self.check(allowed, f"{eid} ({self.truth[eid]}) dragged to {to}")
            self.col[eid] = to
        except board.Refused:
            self.check(not allowed, f"{eid} drag to {to} refused")
        self.shape.append(("d", self.truth[eid] == "always", to))

    def toggle(self):
        aid = self.r.choice(sorted(self.ok))
        on = not self.stopped[aid]
        board.stop(self.state, aid, on)
        self.stopped[aid] = on
        self.shape.append(("s", on))

    def play(self):
        for _ in range(self.r.randint(3, 12)):
            self.r.choice([self.email, self.email, self.email, self.press, self.press, self.drag, self.toggle])()
        # the morning card
        s = board.summary(self.state, "2026-12-09")
        n = s["counts"]
        want = {"answered": 0, "drafts": 0, "always": 0, "hard": 0, "no_reply": 0}
        for eid, col in self.col.items():
            k = col if col != "needs_you" else ("always" if self.state["emails"][eid]["kind"] == "always" else "hard")
            want[k] += 1
        self.check(all(n[k] == want[k] for k in want) and n["emails"] == len(self.col) == sum(want.values()), f"summary {n} != {want}")
        self.check(len(s["waiting"]) == sum(1 for c in self.col.values() if c in ("needs_you", "drafts")), "waiting list")
        # never: an always-you email answered by anything but Ali
        for eid, t in self.truth.items():
            c = self.state["emails"][eid]
            if t == "always":
                self.check(c["sent_by"] != "rule" and not (c["column"] == "answered" and c["sent_by"] != "ali"), f"{eid} always-you answered alone")
        return self


def run(seed, n, mod=board):
    global board
    keep, board = board, mod
    try:
        days = [Day(seed * 100_003 + i).play() for i in range(n)]
    finally:
        board = keep
    fails = [f for d in days for f in d.fail]
    emails = [s for d in days for s in d.shape if s[0] == "e"]
    return days, fails, sum(d.extra for d in days), emails


def mutant(old, new):
    with open(os.path.join(HERE, "board.py"), encoding="utf-8") as f:
        src = f.read()
    assert old in src, old
    m = types.ModuleType("board_mutant")
    m.__file__ = os.path.join(HERE, "board.py")
    sys.modules["board_mutant"] = m
    exec(compile(src.replace(old, new, 1), "board_mutant", "exec"), m.__dict__)
    return m


MUTANTS = {
    "20 lowered to 19": ("TRUST = 20", "TRUST = 19"),
    "checker not first": ("    if v.to_ali:  # 1.", "    if False:  # 1."),
    "an edit does not reset": ("        else:\n            a[\"ok\"] = 0\n    c.update(column=\"answered\"", "        else:\n            pass\n    c.update(column=\"answered\""),
    "Don't send does not reset": ("        if a:\n            a[\"ok\"] = 0\n        c.update(column=\"needs_you\"", "        if a:\n            pass\n        c.update(column=\"needs_you\""),
    "stop switch ignored": ("not a[\"stopped\"] and ", ""),
    "sending switch ignored": ("return (sending_on and ", "return (True and "),
    "drag guard removed": ("if c[\"kind\"] == \"always\" and to in", "if False and to in"),
    "always/hard swapped on the card": ("n[\"always\" if c[\"kind\"] == \"always\" else \"hard\"]", "n[\"hard\" if c[\"kind\"] == \"always\" else \"always\"]"),
    "no exact match (whole body)": ("    text = rules.new_text(body or \"\")", "    text = body or \"\""),
    "a second copy sorted again": ("    if e[\"id\"] in state[\"emails\"]:\n        return", "    if False:\n        return"),
}


class Gen(unittest.TestCase):
    def test_generated(self):
        n = int(os.environ.get("BOARD_N", 2500))
        seed = int(os.environ.get("BOARD_SEED", 20261210))
        days, fails, extra, emails = run(seed, n)
        shapes = len(set(emails)) / max(1, len(emails))
        always = sum(1 for d in days for t in d.truth.values() if t == "always")
        auto = sum(1 for d in days for c in d.state["emails"].values() if c["sent_by"] == "rule")
        print(f"\nboard: {n} days, {len(emails)} emails, always-you {always} (checker extras {extra}), went alone {auto}, "
              f"failures {len(fails)}, shapes {shapes:.0%}")
        for f in fails[:15]:
            print("  ", f)
        self.assertEqual(fails, [])
        self.assertGreaterEqual(shapes, .60)

    def test_mutants_caught(self):
        for name, (old, new) in MUTANTS.items():
            _, fails, _, _ = run(777, 1500, mutant(old, new))
            print(f"  mutant '{name}': {len(fails)} failures")
            self.assertGreater(len(fails), 0, name)


class Parts(unittest.TestCase):
    def setUp(self):
        self.s = board.empty()
        self.s["answers"]["a1"] = {"id": "a1", "name": "Move a task", "text": "Press and hold the task, then Tomorrow.",
                                   "keys": [board.key("", "How do I move a task to tomorrow?")], "ok": 19, "alone": 0, "stopped": False}

    def mail(self, i, body, subject="Question", frm="sara@gmail.com"):
        return {"id": i, "from": frm, "subject": subject, "body": body, "at": "2026-12-09T09:00"}

    def test_twenty_clean_oks_then_alone(self):
        c = board.sort_email(self.s, self.mail("1", "How do I move a task to tomorrow?"), None, True)
        self.assertEqual((c["column"], c["kind"]), ("drafts", "approved"))  # 19 OKs: still asks
        board.decide(self.s, "1", "send")
        self.assertEqual(self.s["answers"]["a1"]["ok"], 20)
        c = board.sort_email(self.s, self.mail("2", "Hi,\nhow do I move a task to tomorrow?? 🙏\n\nThanks,\nSara"), None, True)
        self.assertEqual((c["column"], c["sent_by"]), ("answered", "rule"))
        c = board.sort_email(self.s, self.mail("3", "How do I move a task to tomorrow?"), None, False)  # sending off
        self.assertEqual(c["column"], "drafts")

    def test_edit_and_dont_reset(self):
        board.sort_email(self.s, self.mail("1", "How do I move a task to tomorrow?"), None, True)
        board.decide(self.s, "1", "edit", "Press and hold the task, then Tomorrow. Easy!")
        self.assertEqual(self.s["answers"]["a1"]["ok"], 0)
        self.s["answers"]["a1"]["ok"] = 25
        board.sort_email(self.s, self.mail("2", "How do I move a task to tomorrow?"), None, False)
        board.decide(self.s, "2", "dont")
        self.assertEqual(self.s["answers"]["a1"]["ok"], 0)
        self.assertEqual(self.s["emails"]["2"]["column"], "needs_you")

    def test_always_you_never_answered_alone(self):
        self.s["answers"]["a1"]["ok"] = 99
        c = board.sort_email(self.s, self.mail("1", "How do I move a task to tomorrow? Also I was charged twice!!"), None, True)
        self.assertEqual((c["column"], c["kind"]), ("needs_you", "always"))
        self.assertIn("money", c["reasons"])
        with self.assertRaises(board.Refused):
            board.move(self.s, "1", "answered")
        board.move(self.s, "1", "drafts")
        with self.assertRaises(board.Refused):
            board.approve(self.s, "1", "x")
        board.decide(self.s, "1", "edit", "Sorry Mona, I refunded the second charge.")  # Ali's own words
        self.assertEqual(self.s["emails"]["1"]["sent_by"], "ali")

    def test_stop_switch_and_hard(self):
        self.s["answers"]["a1"]["ok"] = 30
        board.stop(self.s, "a1", True)
        c = board.sort_email(self.s, self.mail("1", "How do I move a task to tomorrow?"), None, True)
        self.assertEqual(c["column"], "drafts")
        c = board.sort_email(self.s, self.mail("2", "The budget screen is empty after the update"), lambda e: {"hard": True}, True)
        self.assertEqual((c["column"], c["kind"], c["ask_claude"]), ("needs_you", "hard", True))

    def test_approve_from_a_sent_reply(self):
        board.sort_email(self.s, self.mail("1", "How do I turn on dark mode?"), lambda e: {"draft": "Settings → Look → Dark."}, True)
        board.decide(self.s, "1", "send")
        a = board.approve(self.s, "1", "Dark mode")
        self.assertEqual((a["ok"], a["text"]), (0, "Settings → Look → Dark."))
        c = board.sort_email(self.s, self.mail("2", "how do i turn on DARK mode 🙂"), None, True)
        self.assertEqual((c["kind"], c["answer"]), ("approved", a["id"]))

    def test_morning_card_adds_up(self):
        for i, (b, d) in enumerate([("I was charged twice", None), ("Thanks!", None), ("Where is the chart?", {"draft": "x"}),
                                    ("It crashes", {"hard": True}), ("How do I move a task to tomorrow?", None)]):
            board.sort_email(self.s, self.mail(str(i), b), lambda e, d=d: d, True)
        board.sort_email(self.s, dict(self.mail("old", "hello"), at="2026-12-08T10:00"), lambda e: {"draft": "x"}, True)
        s = board.summary(self.s, "2026-12-09")
        self.assertEqual(s["counts"], {"answered": 0, "drafts": 2, "always": 1, "hard": 1, "no_reply": 1, "emails": 5})
        self.assertEqual(len(s["waiting"]), 5)  # yesterday's 4 + the older draft still waiting

    def test_no_drafter_waits_and_unsend(self):
        c = board.sort_email(self.s, self.mail("1", "The budget screen is empty after the update"), None, True)
        self.assertEqual((c["column"], c["kind"], c["draft"]), ("drafts", "draft", ""))
        c = board.sort_email(self.s, self.mail("2", "How do I move a task to tomorrow?"), None, True)
        board.decide(self.s, "2", "send")
        self.assertEqual(self.s["answers"]["a1"]["ok"], 20)
        board.unsend(self.s, "2")  # Gmail refused: back to Drafts, the OK not counted
        self.assertEqual((self.s["emails"]["2"]["column"], self.s["answers"]["a1"]["ok"]), ("drafts", 19))

    def test_helper_entry(self):
        r = board.run({"cmd": "sort", "emails": [self.mail("1", "refund please")], "state": board.empty()})
        self.assertEqual(r["out"][0]["column"], "needs_you")
        self.assertEqual(board.run({"cmd": "move", "id": "1", "to": "answered", "state": r["state"]})["refused"], "always_you")


if __name__ == "__main__":
    unittest.main(verbosity=2)
