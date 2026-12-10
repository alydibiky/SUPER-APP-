"""Support drafts by the laptop's own model (the piece left from SU-U1…SU-U5, 2026-12-10).

"The AI does the work; code checks the exact things" (Ali's AI1). The model writes a draft reply to a new support
question, in the email's own language, with Ali's approved answers as examples. Before Ali sees it, code checks:

    check(subject, body, draft, answers) -> Check
        1. promise: the draft must not promise or talk money, refunds, prices, the account or private data. This is
           rules.check (the same "always goes to Ali" checker the board runs on every email) run on the draft.
        2. numbers: every number in the draft (order numbers, dates, amounts, days, versions; Western, Eastern or
           Persian digits; "1,250" = "١٬٢٥٠" = "1250") must appear in the email or in an approved answer.
           A few number words ("three days", "خمس ايام") count too.
        3. language: an Arabic email gets an Arabic draft, an English email an English one.
        4. empty / "HARD": the model says it can't answer from what it has -> Needs you with "Ask Claude".

    prompt(subject, body, answers) -> chat messages for the model (only this email's new words + the examples).
    fix_message(check) -> what the model is told when the check fails (it rewrites once).
    reason(check) -> the short line the card shows when the second try fails too ("Draft needs you: …").

Nothing here sends anything. A draft is only ever text on a card; Send stays Ali's press (board.decide).
"""
from __future__ import annotations

import re
from dataclasses import dataclass, field

import rules

HARD = "HARD"
MAX_EXAMPLES = 3

# ------------------------------------------------------------------------------------------------ language
_AR_LETTER = re.compile(r"[ء-يٱ-ۓ]")
_LAT_LETTER = re.compile(r"[A-Za-z]")
# Egyptian words (after rules.norm): if the email has two of them it is Egyptian Arabic, else formal Arabic
_EGY = set("عايز عاوز عايزه ازاي ليه فين امتي دلوقتي مش مفيش كده بتاع بتاعي بتاعتي اللي ده دي دول بقي برضه خالص "
           "اعمل اعرف ينفع حاجه حاجات علشان عشان لسه معلش يعني ايه انهي بيشتغل مبيشتغلش بكره النهارده".split())


def language(text: str) -> str:
    """'ar', 'en' or 'mixed' ('ازاي اعمل dark mode؟': each kind of letter is at least 30 % of them)."""
    t = rules.norm(text)
    a, e = len(_AR_LETTER.findall(t)), len(_LAT_LETTER.findall(t))
    if a + e == 0:
        return "mixed"
    if min(a, e) >= 0.3 * (a + e):
        return "mixed"
    return "ar" if a > e else "en"


def dialect(text: str) -> str:
    """'egyptian', 'formal' or 'english' (what the model is told to write; a mixed email is answered in Arabic)."""
    if language(text) == "en":
        return "english"
    words = set(re.findall(r"[ء-ي]+", rules.norm(text)))
    words |= {w[1:] for w in words if w.startswith(("و", "ب", "ف"))}
    return "egyptian" if len(words & _EGY) >= 1 else "formal"


_GREET = re.compile(r"^(hi|hello|hey|dear \w+|good (morning|evening|afternoon)|السلام عليكم|سلام|مساء الخير|صباح الخير|اهلا|"
                    r"مرحبا|hello team|hi team)\b[\s,،!.:]*$")


def question(subject: str, body: str) -> str:
    """The words the language is read from: the writer's new words without a greeting line (an Arabic
    "مساء الخير" over an English question is an English email); the subject only when the body is empty."""
    lines = [ln for ln in rules.new_text(body or "").split("\n") if ln.strip()]
    while lines and _GREET.match(rules.norm(lines[0])):
        lines = lines[1:]
    return "\n".join(lines) or subject or ""


# ------------------------------------------------------------------------------------------------ numbers
_DIG = str.maketrans("٠١٢٣٤٥٦٧٨٩۰۱۲۳۴۵۶۷۸۹", "01234567890123456789")
_NUM = re.compile(r"\d+(?:[.,٫٬]\d+)*")
_LIST = re.compile(r"^\s*(\d{1,2})\s*[.)\-]\s", re.M)  # "1. Open Settings" (a step, not a number of the email)
# number words a model might use instead of digits (the ones that change a promise: days, hours, times)
_WORDNUM = {"two": "2", "three": "3", "four": "4", "five": "5", "six": "6", "seven": "7", "eight": "8", "nine": "9",
            "ten": "10", "eleven": "11", "twelve": "12", "fifteen": "15", "twenty": "20", "thirty": "30", "fifty": "50",
            "hundred": "100", "thousand": "1000",
            "اتنين": "2", "اثنين": "2", "اثنان": "2", "تلاته": "3", "ثلاثه": "3", "ثلاث": "3", "تلات": "3", "اربعه": "4", "اربع": "4",
            "خمسه": "5", "خمس": "5", "سته": "6", "ست": "6", "سبعه": "7", "سبع": "7", "تمانيه": "8", "ثمانيه": "8", "تمان": "8",
            "تسعه": "9", "تسع": "9", "عشره": "10", "عشر": "10", "عشرين": "20", "تلاتين": "30", "ثلاثين": "30", "خمسين": "50",
            "مايه": "100", "ميه": "100", "مية": "100", "الف": "1000",
            "يومين": "2", "ساعتين": "2", "اسبوعين": "2", "شهرين": "2", "مرتين": "2", "دقيقتين": "2"}


def plain(n: str) -> str:
    """One form for one number: Eastern digits -> 0-9; thousands marks out ("1,250" "١٬٢٥٠" "1.250.000");
    a decimal keeps its point and loses trailing zeros ("12.50" -> "12.5", "99,99" -> "99.99")."""
    s = n.translate(_DIG).replace("٬", ",").replace("٫", ".")
    parts = re.split(r"([.,])", s)
    nums, seps = parts[0::2], parts[1::2]
    if not seps:
        return str(int(s)) if s.isdigit() else s
    # thousands: every group after a mark has 3 digits and the marks are the same (1,250 / 1.250.000)
    if len(set(seps)) == 1 and all(len(g) == 3 for g in nums[1:]) and (len(seps) > 1 or seps[0] == ","):
        return str(int("".join(nums)))
    # "1,250.50": the last mark is the decimal point, the others are thousands
    whole, dec = "".join(nums[:-1]), nums[-1]
    dec = dec.rstrip("0")
    whole = str(int(whole)) if whole else "0"
    return whole + ("." + dec if dec else "")


def numbers(text: str, steps: bool = False) -> list[tuple[str, str]]:
    """[(as written, plain)] for every number in a text. With steps=False a list marker at a line's start
    ("1. Open …") is not a number. Parts of dates and times count one by one ("12/10" -> 12, 10; "10:30" -> 10, 30)."""
    t = (text or "").translate(rules._MARKS)
    skip = set()
    if not steps:  # step markers only when they run 1, 2, 3 … (a lone "15 - …" at a line start is a number)
        marks = [(int(m.group(1)), m.start(1)) for m in _LIST.finditer(t.translate(_DIG))]
        have = {n for n, _ in marks}
        skip = {at for n, at in marks if all(k in have for k in range(1, n + 1))}
    out = []
    for m in _NUM.finditer(t.translate(_DIG)):
        if m.start() in skip:
            continue
        out.append((t[m.start():m.end()], plain(m.group(0))))
    w = rules.norm(text)
    for tok in re.findall(r"[a-z]+|[ء-ي]+", w):
        base = tok[2:] if tok.startswith("ال") and tok[2:] in _WORDNUM else tok
        if base in _WORDNUM:
            out.append((tok, _WORDNUM[base]))
    return out


def known(*texts: str) -> set[str]:
    """Every number of the email and the approved answers, plain, with list markers too (they are written there)."""
    k = set()
    for t in texts:
        for _, p in numbers(t, steps=True):
            k.add(p)
            k.add(p.split(".")[0] if "." in p and p.endswith(".0") else p)
    return k


# ------------------------------------------------------------------------------------------------ the check
PROMISE_KINDS = ("money", "account", "privacy")


@dataclass
class Check:
    new_numbers: list = field(default_factory=list)   # as the draft wrote them
    promises: list = field(default_factory=list)      # rules.check evidence ("money: refund")
    language: str = ""                                # "" when right, else "ar" / "en" (what the email needs)
    hard: bool = False                                # the model said HARD or wrote nothing

    def ok(self) -> bool:
        return not (self.new_numbers or self.promises or self.language or self.hard)


def check(subject: str, body: str, draft: str, answers: list[str] | None = None) -> Check:
    c = Check()
    d = (draft or "").strip()
    if not d or d.strip(" .\n").upper() == HARD or d.upper().startswith(HARD + "\n") or d.upper() == HARD + ".":
        c.hard = True
        return c
    v = rules.check(d, "")  # the draft as the subject: never cut as a signature
    c.promises = [e for e in v.evidence if e.split(":")[0] in PROMISE_KINDS]
    k = known(subject or "", rules.new_text(body or ""), *(answers or []))
    for shown, p in numbers(d):
        if p not in k and shown not in c.new_numbers:
            c.new_numbers.append(shown)
    want = language(question(subject, body))
    got = language(d)
    if want != "mixed" and got != "mixed" and got != want:  # a mixed email may be answered either way
        c.language = want
    return c


def fix_message(c: Check) -> str:
    """What the model is told (exact, so it can fix it), then it writes the whole draft once more."""
    s = ["Code checked your draft and found a problem."]
    if c.promises:
        s.append("It talks about money, refunds, prices, the account or private data ("
                 + ", ".join(e.split(": ", 1)[-1] for e in c.promises[:5])
                 + "). A draft must never promise or discuss these; leave them out (Ali answers those himself).")
    if c.new_numbers:
        s.append("These numbers are not in the email or the approved answers: " + ", ".join(c.new_numbers[:8])
                 + ". Never invent order numbers, dates, amounts or times; use only numbers written in the email.")
    if c.language:
        s.append("Write it in " + ("Arabic, like the email" if c.language == "ar" else "English, like the email") + ".")
    s.append("Write the whole draft again. If you can't answer without them, reply with the single word HARD.")
    return " ".join(s)


def reason(c: Check) -> str:
    """The card's line after the second try fails ("Draft needs you: <this>"). English UI (Ali, 2026-12-05)."""
    if c.promises:
        kinds = sorted({e.split(":")[0] for e in c.promises})
        return "it talked about " + " and ".join({"money": "money", "account": "the account", "privacy": "private data"}[k] for k in kinds)
    if c.new_numbers:
        return "it wrote numbers that are not in the email (" + ", ".join(c.new_numbers[:3]) + ")"
    if c.language:
        return "it answered in the wrong language"
    return "the AI could not answer it"


# ------------------------------------------------------------------------------------------------ the prompt
SYSTEM = ("You write draft replies to support emails for the Attune app (tasks, lists, reminders, habits, budgets). "
          "Ali reads every draft before anything is sent; you never send. Rules: "
          "1) Answer only the question in the email, short and kind, like Ali's approved answers below. "
          "2) Write in the email's language: {lang}. "
          "3) Never promise or talk about money, refunds, prices, subscriptions, the account or private data. "
          "4) Never invent order numbers, dates, amounts, times or versions: use only numbers written in the email or the approved answers. "
          "5) If you can't answer from what you know about the app and the approved answers, reply with the single word HARD. "
          "Reply with the draft text only: no subject line, no notes.")
_LANG = {"english": "English", "egyptian": "Egyptian Arabic (عامية مصرية), like the email",
         "formal": "formal Arabic (فصحى), like the email"}


def _words(s: str) -> set:
    return set(re.findall(r"\w+", rules.norm(s)))


def examples(subject: str, body: str, answers: list[dict]) -> list[dict]:
    """Up to 3 approved answers, the closest in words first (Ali's own replies are the model's examples)."""
    q = _words(subject + " " + rules.new_text(body))
    scored = sorted(answers, key=lambda a: (-len(q & _words(" ".join(a.get("keys", [])) + " " + a.get("name", ""))), a.get("id", "")))
    return scored[:MAX_EXAMPLES]


def prompt(subject: str, body: str, answers: list[dict]) -> list[dict]:
    new = rules.new_text(body or "").strip()
    lang = dialect(question(subject, body))
    sys_msg = SYSTEM.format(lang=_LANG[lang])
    ex = examples(subject or "", body or "", answers)
    if ex:
        sys_msg += "\n\nAli's approved answers (examples of his style; their facts are true):\n" + "\n".join(
            f"- Question: {(a.get('keys') or [a.get('name', '')])[0]}\n  Answer: {a.get('text', '')}" for a in ex)
    return [{"role": "system", "content": sys_msg},
            {"role": "user", "content": f"Subject: {subject or ''}\n\n{new}"}]
