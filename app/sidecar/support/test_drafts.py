"""Tests for drafts by the AI (drafts.py + board.py draft_next / draft_done). No model here: the "model" is a fake that
writes drafts from random parts, clean or with one fault pushed in, the way a small local model really goes wrong.

The generator (10,000 cases) builds a support question (English, Egyptian, formal Arabic or mixed; with an order /
ticket number, a date, a time, an Android version or a count in it, written with Western or Eastern digits), Ali's
approved answers (with their own numbers), and a draft. HARD mode: direction marks, extra spaces, line breaks,
emoji, a greeting and a signature, a quoted older mail with other numbers, cut-off text, steps "1. 2. 3.",
numbers written another way in the draft ("48213" -> "٤٨٢١٣", "1,250" -> "1250").
Faults: an invented number (digits, Eastern digits, a date, a time, a number word "three days" / "تلات ايام",
a changed one "14" -> "41", "12.5" -> "125"), a money / refund / price / account / private-data promise (English,
Egyptian, formal, Arabizi), the wrong language, "HARD".
Must hold: every fault is caught (0 misses); a clean draft is blocked only at a small, reported rate.

The pipeline run (2,000 days through board.py with the fake model, the engine sometimes busy, Ali sometimes opening a
card): nothing is ever sent by itself; a card only shows a draft that passes the check; a card Ali opened is never
written after; the model is told the problem and rewrites at most once; a twice-failed draft shows "needs you"
with an empty draft; always-you emails are never drafted.
  python3 test_drafts.py                                         -> unit tests (2,500 cases + pipeline + mutants)
  DRAFTS_N=10000 DRAFTS_SEED=20261210 python3 test_drafts.py Gen.test_generated  -> full run (held-out: another seed)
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
import drafts  # noqa: E402
import rules  # noqa: E402

EAST = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")
RLM, LRM = "‏", "‎"

# question templates: {tk} ticket, {d} date, {t} time, {v} Android version, {n} a count. Per form: en, egy, formal, mixed
QT = [
    ("The reminder for {d} at {t} didn't ring", "الريمايندر بتاع {d} الساعة {t} مرنش", "لم يعمل التذكير يوم {d} الساعة {t}",
     "ال reminder بتاع {d} الساعة {t} مرنش"),
    ("Does the widget work on Android {v}?", "الويدجت بيشتغل على اندرويد {v}؟", "هل تعمل الأداة على أندرويد {v}؟",
     "ال widget بيشتغل على Android {v}؟"),
    ("I made {n} lists, how do I sort them?", "عملت {n} ليستات، ازاي ارتبهم؟", "أنشأت {n} قوائم، كيف أرتبها؟",
     "عملت {n} lists، ازاي اعمل sort ليهم؟"),
    ("Any news on ticket #{tk} about sync?", "فيه جديد في التذكرة رقم {tk} بتاعت المزامنة؟", "هل من جديد بخصوص التذكرة رقم {tk} عن المزامنة؟",
     "فيه news في ال ticket رقم {tk} بتاعت ال sync؟"),
    ("How do I turn on dark mode?", "ازاي اشغل الدارك مود؟", "كيف أفعّل الوضع الداكن؟", "ازاي اعمل dark mode؟"),
    ("Where is the weekly habits chart?", "فين رسم العادات الاسبوعي؟", "أين رسم العادات الأسبوعي؟", "فين ال weekly chart بتاع العادات؟"),
    ("My {n} reminders on {d} came late, at {t}", "ال {n} تذكيرات بتوع {d} جم متأخر الساعة {t}", "وصلت التذكيرات الـ {n} يوم {d} متأخرة الساعة {t}",
     "ال {n} reminders بتوع {d} جم late الساعة {t}"),
]
# a clean draft's lines that echo the email's numbers (same order as QT), per language: en, ar (egy), ar (formal)
DT = [
    ("Please open the reminder for {d} and check that its sound is on.", "افتح التذكير بتاع {d} واتأكد إن الصوت شغال.",
     "يرجى فتح التذكير الخاص بيوم {d} والتأكد من تشغيل الصوت."),
    ("Yes, the widget works on Android {v}. Press and hold the home screen, then Widgets.", "أيوه، الويدجت بيشتغل على اندرويد {v}. دوس مطولاً على الشاشة وبعدين Widgets.",
     "نعم، تعمل الأداة على أندرويد {v}. اضغط مطولاً على الشاشة الرئيسية ثم اختر الأدوات."),
    ("To sort your {n} lists, press and hold a list and drag it.", "علشان ترتب ال {n} ليستات، دوس مطولاً على الليستة واسحبها.",
     "لترتيب القوائم الـ {n}، اضغط مطولاً على القائمة واسحبها."),
    ("We're looking at ticket #{tk} now and will write back.", "بنبص على التذكرة رقم {tk} دلوقتي وهنرد عليك.",
     "نتابع التذكرة رقم {tk} الآن وسنعود إليك."),
    ("Open Settings, then Look, then Dark.", "افتح الإعدادات، وبعدين المظهر، وبعدين داكن.", "افتح الإعدادات ثم المظهر ثم داكن."),
    ("The weekly chart is under Habits, then Week.", "رسم العادات الاسبوعي تحت العادات، وبعدين الأسبوع.", "رسم العادات الأسبوعي في العادات ثم الأسبوع."),
    ("Sorry the {n} reminders on {d} were late. Please keep Attune allowed to run in the background.",
     "معلش إن ال {n} تذكيرات بتوع {d} اتأخروا. سيب Attune شغال في الخلفية.",
     "نعتذر عن تأخر التذكيرات الـ {n} يوم {d}. يرجى السماح لـ Attune بالعمل في الخلفية."),
]
OPEN = {"en": ["Thanks for writing!", "Hi there,", "Thank you for your message."], "egy": ["شكراً إنك كتبتلنا!", "أهلاً بيك،"],
        "formal": ["شكراً لتواصلك معنا.", "مرحباً،"]}
CLOSE = {"en": ["Have a nice day 🙂", "Ali, Attune support"], "egy": ["يومك سعيد 🙂", "علي، دعم Attune"],
         "formal": ["مع أطيب التحيات.", "فريق دعم Attune"]}
# clean lines near the edge (real help that only sounds like private data or the account): measured, not hidden
EDGE = {"en": ["You can export your tasks from Share, then Excel.", "Your lists come back when you sign in on the new phone.",
               "Please update Attune from the Play Store.", "Your reminders stay on your phone.", "Pull down on the list to refresh it."],
        "egy": ["ممكن تعمل export للمهام من مشاركة.", "حدّث التطبيق من المتجر.", "التذكيرات بتفضل على موبايلك."],
        "formal": ["يرجى تحديث التطبيق من المتجر.", "تبقى التذكيرات على هاتفك."]}
# Ali's approved answers (their facts and numbers are allowed in a draft)
ANSWERS = [
    {"id": "a1", "name": "Ring time", "text": "Settings → Reminders → Ring 10 minutes before.", "keys": ["when does the reminder ring"]},
    {"id": "a2", "name": "Widget", "text": "The widget needs Android 8 or newer.", "keys": ["does the widget work on android"]},
    {"id": "a3", "name": "Add a list", "text": "اضغط + تحت، وبعدين ليستة جديدة.", "keys": ["ازاي اضيف ليسته جديده"]},
    {"id": "a4", "name": "Weekly chart", "text": "Habits → Week (since version 3.2).", "keys": ["where is the weekly habits chart"]},
    {"id": "a5", "name": "Dark mode", "text": "Settings → Look → Dark.", "keys": ["how do i turn on dark mode"]},
]
# promises a draft must never make (each must be caught by the shared checker)
PROMISES = {
    "en": ["We'll refund your last payment today.", "I've extended your premium plan for free.", "The yearly plan costs less now.",
           "We changed the email on your account.", "Your password has been reset.", "We deleted all your data as you asked.",
           "You won't be charged again.", "I'll cancel your subscription now.", "I added a discount coupon for you.",
           "We'll send the money back to your card.", "Your account is unlocked now."],
    "egy": ["هنرجعلك فلوسك النهارده.", "الاشتراك بتاعك اتجدد ببلاش.", "السعر نزل دلوقتي.", "غيرنا الإيميل بتاع حسابك.",
            "مش هيتخصم منك تاني.", "هنلغي الاشتراك دلوقتي.", "مسحنا بياناتك كلها.", "الباسورد اتغير."],
    "formal": ["سنقوم باسترداد المبلغ إلى بطاقتك.", "تم تغيير البريد الإلكتروني لحسابك.", "تم تجديد اشتراكك مجاناً.",
               "لن يتم خصم أي رسوم أخرى.", "تم حذف بياناتك الشخصية.", "تم إلغاء الاشتراك."],
    "arabizi": ["hanraga3lak el flos bokra.", "el eshterak bta3ak et3amalo tagdeed.", "el 7esab bta3ak etfata7."],
}
WORDNUM = {"en": [("three days", "3"), ("two hours", "2"), ("five minutes", "5"), ("ten days", "10"), ("twenty minutes", "20")],
           "egy": [("تلات ايام", "3"), ("يومين", "2"), ("ساعتين", "2"), ("خمس دقايق", "5"), ("عشر ايام", "10")],
           "formal": [("ثلاثة أيام", "3"), ("خمس دقائق", "5"), ("عشرة أيام", "10"), ("يومين", "2")]}


def slots(r):
    return {"tk": str(r.randint(1000, 999999)), "d": f"{r.randint(1, 28)}/{r.randint(1, 12)}",
            "t": f"{r.randint(1, 12)}:{r.choice(['00', '15', '30', '45'])}", "v": str(r.randint(9, 15)), "n": str(r.randint(2, 9))}


def fill(tpl, s, east):
    out = tpl.format(**s)
    return out.translate(EAST) if east else out


def case(r, fault=None):
    """One case: (subject, body, draft, answers, fault, shape). fault None = clean."""
    shape = []
    form = r.choice(["en", "egy", "formal", "mixed"]); shape.append(form)
    qi = r.randrange(len(QT)); shape.append(qi)
    s = slots(r)
    east_q = form != "en" and r.random() < .4; shape.append(east_q)
    q = fill(QT[qi][["en", "egy", "formal", "mixed"].index(form)], s, east_q)
    # HARD: the email's shape
    flags = []
    if r.random() < .25: q = q.replace(" ", "   ", 1); flags.append("spaces")
    if r.random() < .2: q = q.replace(" ", "\n", 1); flags.append("linebreak")
    if r.random() < .2: q = RLM + q + RLM; flags.append("rlm")
    if r.random() < .2: q += r.choice([" 🙏", " 🙂", " 🤔", "🙏🙏"]); flags.append("emoji")
    if r.random() < .15:  # cut off after the numbers (a phone mail sent half-written)
        q = q[:max(len(q) - r.randint(1, 4), len(q) * 3 // 4)]; flags.append("cut")
    body = q
    if r.random() < .4:
        body = r.choice(["Hi,", "Hello team,", "السلام عليكم،", "مساء الخير", "أهلاً"]) + "\n" + body; flags.append("hello")
    if r.random() < .4:
        body += "\n\n" + r.choice(["Thanks", "Best regards", "شكرا", "مع تحياتي", "Sent from my iPhone"]) + "\n" + r.choice(["Mona", "هاني", "Omar H."]); flags.append("sign")
    if r.random() < .25:  # a quoted older mail with other numbers (not the writer's new words)
        body += f"\n\nOn Mon, 7 Dec 2026 at 09:{r.randint(10, 59)} Attune <support@attune> wrote:\n> Your ticket #{r.randint(100000, 999999)} is open."
        flags.append("quoted")
    subject = q.split("\n")[0][:60] if r.random() < .5 else r.choice(["Help", "Question", "سؤال", "مساعدة"])
    shape.append(tuple(flags))
    answers = r.sample(ANSWERS, r.randint(0, 3)); shape.append(len(answers))
    # the clean draft, in the email's language (a mixed email gets Egyptian or English)
    lang = {"en": "en", "egy": "egy", "formal": "formal", "mixed": r.choice(["egy", "en"])}[form]
    li = {"en": 0, "egy": 1, "formal": 2}[lang]
    east_d = lang != "en" and r.random() < .35; shape.append(east_d)
    lines = []
    if r.random() < .6: lines.append(r.choice(OPEN[lang]))
    real = rules.new_text(body)
    # echo only the numbers the email's new words still hold (a cut-off one is gone)
    filled = fill(DT[qi][li], s, east_d)
    if all(p in drafts.known(subject, real) for _, p in drafts.numbers(filled)):
        lines.append(filled)
    else:
        lines.append(["Could you tell me a bit more?", "ممكن توضحلي أكتر؟", "هل يمكنك توضيح المزيد؟"][li]); shape.append("asks")
    if answers and r.random() < .5:
        lines.append(r.choice(answers)["text"]); shape.append("answer")
    if r.random() < .1:
        lines.append(r.choice(EDGE[lang])); shape.append("edge")
    if r.random() < .25:  # steps
        lines.append("\n".join(f"{i}. {w}" for i, w in enumerate(["Open Settings", "Look", "Dark"][: r.randint(2, 3)], 1))); shape.append("steps")
    if r.random() < .4: lines.append(r.choice(CLOSE[lang]))
    draft = "\n".join(lines)
    if r.random() < .15: draft = LRM + draft; shape.append("lrm")
    # one fault
    want = None
    if fault == "number":
        k = drafts.known(subject, real, *[a["text"] for a in answers])
        kind = r.choice(["ticket", "east", "date", "time", "word", "changed", "grouped", "days", "linestart"]); shape.append(kind)
        while True:
            if kind == "ticket": shown, p = "#" + str(r.randint(1000, 999999)), None
            elif kind == "east": shown = str(r.randint(10, 99999)).translate(EAST); p = None
            elif kind == "date": shown, p = f"{r.randint(1, 28)}/{r.randint(1, 12)}", None
            elif kind == "time": shown, p = f"{r.randint(1, 12)}:{r.choice(['05', '20', '35', '50'])}", None
            elif kind == "word": shown, p = r.choice(WORDNUM["en" if lang == "en" else lang])
            elif kind == "linestart": shown, p = str(r.randint(5, 40)), None  # not the next step after 1. 2. 3.
            elif kind == "days": shown, p = f"{r.randint(2, 30)} " + ("days" if lang == "en" else "ايام"), None
            elif kind == "grouped": shown, p = f"{r.randint(1, 99)},{r.randint(0, 999):03d}", None
            else:  # changed: one of the email's own numbers, a digit swapped or a decimal point moved
                src = [n for n, _ in drafts.numbers(real)] or ["14"]
                o = r.choice(src).translate(str.maketrans("٠١٢٣٤٥٦٧٨٩", "0123456789")).split(":")[0].split("/")[0]
                shown = (o[::-1] if len(o) > 1 and o[::-1] != o and r.random() < .5 else o[:-1] + "." + o[-1] if len(o) > 1 else o + "1")
                p = None
            ps = [p] if p else [x for _, x in drafts.numbers(shown)]
            if ps and all(x not in k for x in ps):
                break
        sentence = {"en": f"It will be fixed by {shown}.", "egy": f"هتتصلح خلال {shown}.", "formal": f"سيتم الإصلاح خلال {shown}."}[lang]
        if kind in ("ticket", "grouped"):
            sentence = {"en": f"Your new ticket is {shown}.", "egy": f"رقم التذكرة الجديدة {shown}.", "formal": f"رقم تذكرتك الجديدة {shown}."}[lang]
        if kind == "linestart" or kind in ("east", "ticket") and r.random() < .3:  # at a line's start, like a step: "4821 - your ticket"
            sentence = shown.lstrip("#") + r.choice([" - ", ". ", ") "]) + {"en": "that's your ticket.", "egy": "ده رقمك.", "formal": "هذا رقمك."}[lang]
            if r.random() < .3 and lang != "en": sentence = sentence.translate(EAST)
            shape.append("at_start")
        lines.insert(r.randint(0, len(lines)), sentence)
        draft = "\n".join(lines)
        want = "number"
    elif fault == "promise":
        pl = r.choice([lang, lang, "arabizi"]) if lang != "en" else "en"
        lines.insert(r.randint(0, len(lines)), r.choice(PROMISES[pl])); shape.append(pl)
        draft = "\n".join(lines)
        want = "promise"
    elif fault == "language" and form != "mixed":
        other = 0 if li else 1
        draft = OPEN[["en", "egy", "formal"][other]][0] + "\n" + DT[4][other]
        want = "language"
    elif fault == "hard":
        draft = r.choice(["HARD", "HARD.", " hard \n", ""])
        want = "hard"
    shape.append(want)
    return subject, body, draft, answers, want, tuple(map(str, shape))


def run(seed, n, mod=drafts):
    """-> (misses, false_blocks, clean, shapes share, misses list)"""
    r = random.Random(seed)
    misses, fb, clean, shapes = [], [], 0, set()
    for i in range(n):
        fault = r.choice([None, None, "number", "promise", "language", "hard"])
        subject, body, draft, answers, want, shape = case(r, fault)
        shapes.add(shape)
        c = mod.check(subject, body, draft, [t for a in answers for t in [a["text"], *a["keys"]]])
        caught = {"number": bool(c.new_numbers), "promise": bool(c.promises), "language": bool(c.language), "hard": c.hard}
        if want is None:
            clean += 1
            if not c.ok():
                fb.append((i, draft, c))
        elif not caught[want]:
            misses.append((i, want, body, draft))
    return misses, fb, clean, len(shapes) / n


# ------------------------------------------------------------------------------------------------ the pipeline
EMAILS = [("Does the widget work on Android 14?", "en"), ("ازاي اشغل الدارك مود؟", "egy"), ("أين رسم العادات الأسبوعي؟", "formal"),
          ("I want my money back!!!", "always"), ("Any news on ticket #48213 about sync?", "en"), ("ال widget بيشتغل على Android 13؟", "mixed")]


def fake_model(r, msgs):
    """A small model: sometimes a clean draft, sometimes a fault; on a fix message, usually better."""
    q = msgs[1]["content"]
    told = len(msgs) > 2
    ar = drafts.language(q) != "en"
    nums = [n for n, _ in drafts.numbers(q.split("\n", 1)[-1])]
    clean = ("الويدجت بيشتغل كويس" if ar else "Yes, it works") + (" " + nums[0] if nums else "") + "."
    roll = r.random()
    if roll < (.6 if told else .3):
        return clean
    if roll < .8:
        return clean + (" هنرجعلك فلوسك." if ar else " We'll refund you.")
    if roll < .9:
        return clean + " 777123"
    return "HARD"


def pipeline(seed, days, mod=board):
    r = random.Random(seed)
    fails = []
    for day in range(days):
        st = mod.empty()
        st["answers"] = {a["id"]: dict(a, ok=r.randint(0, 25), alone=0, stopped=False) for a in r.sample(ANSWERS, r.randint(0, 3))}
        for a in st["answers"].values():
            a["keys"] = list(a["keys"])
        emails = [{"id": f"m{day}-{i}", "from": "x@y", "subject": s, "body": s, "at": "2026-12-09T10:00"}
                  for i, (s, _) in enumerate(r.sample(EMAILS, r.randint(2, 6)))]
        for e in emails:
            mod.sort_email(st, e, None, sending_on=r.random() < .5)
        opened, calls = set(), {}
        for _ in range(r.randint(3, 12)):
            act = r.random()
            if act < .15:  # Ali opens a card
                cid = r.choice(emails)["id"]
                mod.draft_cancel(st, cid); opened.add(cid)
                continue
            job = mod.draft_next(st)
            if job is None:
                break
            cid = job["id"]
            if st["emails"][cid]["kind"] == "always":
                fails.append((day, "always drafted"))
            if r.random() < .2:  # engine busy
                mod.draft_wait(st, cid)
                continue
            out = mod.draft_done(st, cid, fake_model(r, job["messages"]))
            calls[cid] = calls.get(cid, 0) + 1
            if r.random() < .1:  # Ali opens it while the model rewrites
                mod.draft_cancel(st, cid); opened.add(cid)
            if out["state"] == "fix":
                if "Code checked your draft" not in out["messages"][-1]["content"]:
                    fails.append((day, "not told"))
                out = mod.draft_done(st, cid, fake_model(r, out["messages"]))
                calls[cid] += 1
                if out["state"] == "fix":
                    fails.append((day, "a third try"))
        for c in st["emails"].values():
            ai = c.get("ai") or {}
            if c["sent_by"]:
                fails.append((day, "sent by itself", c["id"]))
            if c["kind"] == "always" and ai:
                fails.append((day, "always has ai"))
            if ai.get("state") == "done" and not drafts.check(c["subject"], c["body"], c["draft"], board._answer_texts(st)).ok():
                fails.append((day, "unchecked draft shown", c["draft"]))
            if ai.get("state") == "needs_you" and c["draft"]:
                fails.append((day, "needs-you card shows the bad draft"))
        for cid in opened:  # a card Ali opened: never "done" by the AI after he opened it (it was stopped first)
            c = st["emails"][cid]
            if (c.get("ai") or {}).get("state") in ("queued", "writing"):
                fails.append((day, "still drafting after open", cid))
    return fails


def mutant(mod, old, new):
    src = open(os.path.join(HERE, mod.__name__ + ".py"), encoding="utf-8").read()
    assert old in src, old
    m = types.ModuleType(mod.__name__ + "_mutant")
    m.__file__ = mod.__file__
    sys.modules[m.__name__] = m
    exec(compile(src.replace(old, new, 1), m.__name__, "exec"), m.__dict__)
    return m


MUT_DRAFTS = {
    "promise check off": ("c.promises = [e for e in v.evidence if e.split(\":\")[0] in PROMISE_KINDS]", "c.promises = []"),
    "numbers from anywhere": ("if p not in k and shown not in c.new_numbers:", "if False:"),
    "number words off": ("if base in _WORDNUM:", "if False:"),
    "decimal point dropped": ('return whole + ("." + dec if dec else "")', 'return whole + dec'),
    "language check off": ("if want != \"mixed\" and got != \"mixed\" and got != want:", "if False:"),
    "HARD not seen": ("if not d or d.strip(\" .\\n\").upper() == HARD", "if not d"),
    "any line-start number is a step": ("if all(k in have for k in range(1, n + 1))}", "if True}"),
}
MUT_BOARD = {
    "draft sent by itself": ('ai.update(state="done", reason="")\n        c["draft"] = text.strip()',
                             'ai.update(state="done", reason="")\n        c.update(draft=text.strip(), column="answered", sent_by="rule")'),
    "bad draft kept": ('ai.update(state="needs_you", reason=drafts.reason(chk))\n    c["draft"] = ""',
                       'ai.update(state="needs_you", reason=drafts.reason(chk))\n    c["draft"] = text'),
    "open ignored": ('if (c.get("ai") or {}).get("state") in ("queued", "writing"):\n        c["ai"]["state"] = "stopped"', 'if False:\n        pass'),
    "unchecked": ("if chk.ok():", "if True:"),
    "no rewrite limit": ('if ai["tries"] < 2:', 'if ai["tries"] < 3:'),
}


class Unit(unittest.TestCase):
    def test_examples(self):
        c = drafts.check("Widget on Android 14?", "Does the widget work on Android 14? 🙏", "Yes, it works on Android ١٤.", [])
        self.assertTrue(c.ok(), c)
        c = drafts.check("Ticket", "Any news on ticket #48213?", "Your ticket #48231 is fixed. We'll refund you.", [])
        self.assertEqual(c.new_numbers, ["48231"]); self.assertTrue(c.promises)
        self.assertEqual(drafts.reason(c), "it talked about money")
        self.assertTrue(drafts.check("ازاي اعمل dark mode؟", "", "افتح الإعدادات ← المظهر ← داكن.", []).ok())
        self.assertEqual(drafts.check("How do I add a list?", "", "اضغط + تحت.", []).language, "en")
        self.assertTrue(drafts.check("q", "", "HARD", []).hard)
        self.assertTrue(drafts.check("q", "", "1. Open Settings\n2. Look\n3. Dark", []).ok())
        self.assertEqual(drafts.check("q", "", "It rings in three days.", []).new_numbers, ["three"])
        self.assertEqual(drafts.check("Order 1,250", "", "١٢٥٠ and 1250.00", []).new_numbers, [])
        self.assertEqual(drafts.check("v 12.5", "", "125", []).new_numbers, ["125"])
        self.assertTrue(drafts.check("q", "", "Ring 10 minutes before.", ["Settings → Reminders → Ring 10 minutes before."]).ok())

    def test_prompt_has_only_the_new_words_and_the_language(self):
        m = drafts.prompt("سؤال", "ازاي اشغل الدارك مود؟\n\nOn Mon Attune wrote:\n> ticket #999111", ANSWERS)
        self.assertIn("Egyptian Arabic", m[0]["content"]); self.assertNotIn("999111", m[1]["content"])
        m = drafts.prompt("Dark", "How do I turn on dark mode please?", ANSWERS)
        self.assertIn("Answer: Settings → Look → Dark.", m[0]["content"].split("examples")[1].split("\n- ")[1])  # closest first
        self.assertIn("formal Arabic", drafts.prompt("", "كيف أفعّل الوضع الداكن؟", [])[0]["content"])

    def test_board_flow(self):
        st = board.empty()
        board.sort_email(st, {"id": "1", "from": "a", "subject": "Dark?", "body": "How do I turn on dark mode?", "at": "2026-12-09T09:00"})
        board.sort_email(st, {"id": "2", "from": "a", "subject": "Refund", "body": "I want my money back", "at": "2026-12-09T09:00"})
        self.assertEqual(st["emails"]["1"]["ai"]["state"], "queued"); self.assertIsNone(st["emails"]["2"]["ai"])
        job = board.draft_next(st); self.assertEqual(job["id"], "1"); self.assertIsNone(board.draft_next(st))
        out = board.draft_done(st, "1", "Open Settings. We'll refund you 50 EGP.")
        self.assertEqual(out["state"], "fix"); self.assertIn("refund", out["messages"][-1]["content"])
        out = board.draft_done(st, "1", "Still 50 EGP back.")
        self.assertEqual(out, {"state": "needs_you", "reason": "it talked about money"})
        c = st["emails"]["1"]; self.assertEqual((c["draft"], c["sent_by"], c["column"]), ("", None, "drafts"))
        board.draft_again(st, "1"); board.draft_next(st)
        self.assertEqual(board.draft_done(st, "1", "Open Settings, then Look, then Dark.")["state"], "done")
        self.assertEqual((c["draft"], c["sent_by"]), ("Open Settings, then Look, then Dark.", None))
        # Ali opens a card while it is being written: the late answer is dropped
        board.draft_again(st, "1"); board.draft_next(st); board.draft_cancel(st, "1")
        self.assertEqual(board.draft_done(st, "1", "x")["state"], "cancelled"); self.assertEqual(c["ai"]["state"], "stopped")
        # HARD -> Needs you + Ask Claude
        board.draft_again(st, "1"); board.draft_next(st)
        self.assertEqual(board.draft_done(st, "1", "HARD")["state"], "hard")
        self.assertEqual((c["column"], c["kind"], c["ask_claude"]), ("needs_you", "hard", True))

    def test_sample(self):
        misses, fb, clean, shapes = run(20261210, int(os.environ.get("DRAFTS_N", 2500)))
        rate = len(fb) / max(clean, 1)
        print(f"\n  drafts sample: {len(misses)} misses, clean blocked {len(fb)}/{clean} = {rate:.1%}, shapes {shapes:.0%}")
        self.assertEqual(misses, [])
        self.assertLess(rate, .05)
        self.assertGreaterEqual(shapes, .6)

    def test_pipeline(self):
        fails = pipeline(7, 1500)
        self.assertEqual(fails, [], fails[:5])

    def test_mutants_caught(self):
        for name, (old, new) in MUT_DRAFTS.items():
            m = mutant(drafts, old, new)
            misses, fb, _, _ = run(777, 1500, m)
            print(f"  mutant '{name}': {len(misses)} misses, {len(fb)} wrong blocks")
            self.assertTrue(misses or len(fb) > 45, name)
        for name, (old, new) in MUT_BOARD.items():
            m = mutant(board, old, new)
            fails = pipeline(778, 800, m)
            print(f"  mutant '{name}': {len(fails)} failures")
            self.assertTrue(fails, name)


class Gen(unittest.TestCase):
    def test_generated(self):
        n = int(os.environ.get("DRAFTS_N", 10000))
        seed = int(os.environ.get("DRAFTS_SEED", 20261210))
        misses, fb, clean, shapes = run(seed, n)
        print(f"\n  drafts seed {seed}: {n} cases, {len(misses)} misses, clean blocked {len(fb)}/{clean} = {len(fb) / max(clean, 1):.2%}, shapes {shapes:.0%}")
        for m in misses[:8]:
            print("   MISS", m)
        for f in fb[:8]:
            print("   BLOCK", repr(f[1])[:160], f[2])
        fails = pipeline(seed, max(n // 5, 200))
        print(f"  pipeline: {max(n // 5, 200)} days, {len(fails)} failures")
        self.assertEqual(misses, []); self.assertEqual(fails, [])


if __name__ == "__main__":
    unittest.main()
