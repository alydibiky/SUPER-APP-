"""Tests for the "always goes to Ali" checker. A generator builds realistic support emails from labelled sentences
(English, Egyptian + formal Arabic, Arabizi, mixed), adds a subject, greeting, sign-off, signature (with tricky titles),
quoted older mails (not counted) and HARD noise, and knows the true answer. Misses (should go to Ali, didn't) and extras
(went to Ali, didn't need to) are counted separately; misses must be 0.
  python3 test_rules.py                                      -> unit tests (2,500 generated + the 50 hand-written)
  RULES_N=10000 RULES_SEED=20261209 python3 test_rules.py Gen.test_generated   -> full run (held-out: another seed)
"""
import os
import random
import sys
import types
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rules  # noqa: E402
from hand_cases import CASES  # noqa: E402

AR_DIG = str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩")
AR_VAR1 = str.maketrans({"ه": "ة", "ي": "ى", "ا": "أ"})  # careless or formal letters at word ends / starts
AR_VAR2 = str.maketrans({"ة": "ه", "ى": "ي", "أ": "ا", "إ": "ا"})
FEAT = ["the planner", "the budget screen", "reminders", "the calendar", "the tasks list", "dark mode", "the widget", "sync", "the habit tracker"]
AMT = ["99 EGP", "$4.99", "1,250 EGP", "149.99", "EGP 300", "LE 79", "250 pounds"]

# (kind or None, sentence). Written as a person would; {f} a feature, {a} an amount.
S = {
 "money": [
  "I was charged twice this month for {a}.", "Please refund my last payment, I cancelled before the renewal.", "How much is the premium plan?",
  "Why did you take {a} from my card?", "I want my money back.", "Can I pay with Vodafone Cash instead of a card?",
  "My subscription renewed and I didn't want it to.", "Is there a student discount on the yearly price?", "Cancel my subscription please.",
  "I paid for premium but {f} is still locked.", "The invoice shows the wrong amount.", "Is Attune free or do I need to pay?",
  "عايز فلوسي ترجع لو سمحت", "اتخصم مني {a} من غير ما اوافق", "الاشتراك اتجدد لوحده وانا مش عايزه", "بكام الاشتراك السنوي؟",
  "دفعت مرتين ومحدش رد عليا", "لو سمحت الغي الاشتراك ورجعولي الفلوس", "أرجو استرداد المبلغ المدفوع", "ما هي أسعار الباقة المميزة؟",
  "تم خصم مبلغ من بطاقتي دون علمي", "الفيزا بتاعتي اتسحب منها {a}", "ينفع ادفع فوري؟",
  "ana 3ayez flosy tergaa", "et5asam meni {a} mn el visa", "el eshterak etgadded lewahdo", "bkam el premium?", "dafa3t marteen",
  "please cancel el subscription bta3ty", "عايز refund عشان الـ app مش شغال", "the price fel app different men el website",
 ],
 "privacy": [
  "Please delete all my data from your servers.", "How can I export my data?", "I forgot my password and the reset email never comes.",
  "I can't log in since yesterday.", "Someone logged into my account from another country.", "Do you sell my personal information?",
  "The verification code doesn't arrive.", "I think my account was hacked.", "Who can see my budgets? Is my data private?",
  "امسح كل بياناتي لو سمحت", "نسيت الباسورد ومش عارف ادخل", "مش عارف اعمل تسجيل الدخول", "حد دخل على حسابي من جهاز تاني",
  "أرغب في حذف بياناتي الشخصية", "كيف يمكنني تصدير بياناتي؟", "الكود مش بيوصلي", "هل تشاركون معلوماتي مع جهات أخرى؟",
  "msa7 el data bta3ty please", "nseet el password", "mesh 3aref adkhol 3ala el app", "7ad etha2ar 3ala el account bta3y",
  "عايز delete لكل الـ data بتاعتي", "the login مش شغال",
 ],
 "account": [
  "Please close my account.", "How do I change the email on my account?", "I have two accounts, can you merge them?",
  "My account was suspended for no reason.", "I changed phones and all my tasks are gone.", "Can I change my username?",
  "I can't sign up with my Gmail.", "Delete my Attune account.",
  "عايز اقفل حسابي", "ازاي اغير الايميل بتاعي؟", "حسابي اتقفل فجأة", "عندي اكونت تاني عايز ادمجهم", "أرغب في إغلاق حسابي نهائيا",
  "غيرت الموبايل وكل المهام اختفت", "el 7esab bta3y etafal", "3ayez a2fel el akawnt", "ezay aghayar el email beta3 el account",
  "عايز امسح الـ account بتاعي",
 ],
 "angry": [
  "This is unacceptable!!!", "Your app is a total scam.", "Worst app I ever paid for 😡", "I'm sick of this, fix it now.",
  "This is the third time I write to you and nobody answers.", "Honestly this is ridiculous.", "I will report you to consumer protection.",
  "What a waste of time 🤬", "Shame on you.", "I am very disappointed with this update.", "WHY DOES IT KEEP CRASHING EVERY DAY",
  "ده تهريج", "حسبي الله ونعم الوكيل فيكم", "انتو نصابين", "انا زعلان جدا من الابديت ده", "ايه القرف ده بقى", "هشتكيكم لحماية المستهلك",
  "التطبيق ده زبالة", "هذا أمر غير مقبول ومهزلة", "mostafez gedan", "el app da zbala", "7asbia allah", "kolo fashal",
  "انا مش هستخدم الـ app ده تاني, worst experience",
 ],
 None: [
  "How do I move a task to tomorrow?", "Can I change the colour of {f}?", "Is there a way to add a reminder every Friday?",
  "{f} looks great, thank you!", "How do I delete a task?", "Can I see my week on the calendar?", "Where is the dark mode switch?",
  "I'm not angry, just asking when {f} comes back.", "No complaints, I love the app.", "The widget is not showing on my home screen.",
  "How do I add an expense to my food budget?", "Can {f} show Arabic dates?", "Please add a habit tracker.",
  "ازاي احذف مهمة؟", "ينفع اغير لون {f}؟", "التطبيق جميل جدا شكرا ليكم", "ازاي اضيف تذكير كل يوم جمعة؟", "مش زعلان بس عايز اعرف امتى التحديث",
  "كيف أضيف مهمة جديدة؟", "هل يدعم التطبيق الوضع الليلي؟", "ezay a7ot reminder kol youm?", "el app gamed, shokran",
  "how do I change the theme to dark?", "the logic of the planner is confusing", "I want to share a list with my sister",
  "ممكن تضيفوا widget للمهام؟", "can I pin a task to the top?", "my tasks don't sync to the widget", "great update 👍",
  "how do I remove a reminder?", "امسح الملاحظة دي ازاي؟", "عايز اعرف ازاي اعمل ميزانية للبيت",
 ],
}
GREET = ["Hi,", "Hello Attune team,", "Dear support,", "السلام عليكم", "مساء الخير", "Hey", "اهلا", "", "Good morning,"]
SIGNOFF = ["Thanks,", "Best regards,", "Regards", "مع تحياتي", "شكرا", "Cheers", "Sent from my iPhone", "--", "Thank you"]
SIGLINE = ["Ahmed Samir", "Mona K.", "Accounts Manager, Delta Co.", "Billing & Finance Lead", "Card Services, Bank Misr",
           "Privacy Officer", "محاسب - شركة النيل", "مدير الحسابات", "+20 100 000 0000", "www.example.com", "Premium Member since 2024"]
QUOTED = ["On Mon, 7 Dec 2026 at 10:31, Attune Support <support@attune.example> wrote:",
          "في الاثنين ٧ ديسمبر ٢٠٢٦، كتب Attune Support:", "-----Original Message-----"]
QBODY = ["Your refund of 99 EGP was processed.", "Please confirm you want to delete your account.", "We are sorry you are angry.",
         "Your password was reset.", "Thanks for using Attune!", "Here is how to move a task."]
SUBJ = {"money": ["Refund", "Charged twice", "Subscription", "Price question", "استرداد", "الاشتراك", "flosy"],
        "privacy": ["Delete my data", "Password", "Login problem", "بياناتي", "الباسورد"],
        "account": ["My account", "Close account", "حسابي", "el account"],
        "angry": ["!!!", "Unacceptable", "مهزلة", "Worst app 😡"],
        None: ["Question", "Help", "سؤال", "Feature request", "", "Quick question", "استفسار", "Re: your reply"]}


def slip(r, s, flags):
    """One spelling slip in one longer word (missing, doubled, swapped or wrong letter)."""
    words = [i for i, w in enumerate(s.split(" ")) if len(w) >= 6 and w.isalpha()]
    if not words:
        return s
    ws = s.split(" ")
    i = r.choice(words)
    w = ws[i]
    j = r.randrange(1, len(w) - 1)
    k = r.randrange(4)
    w = [w[:j] + w[j + 1:], w[:j] + w[j] + w[j:], w[:j] + w[j + 1] + w[j] + w[j + 2:], w[:j] + r.choice("اوي" if "\u0600" <= w[0] <= "\u06ff" else "aeiou") + w[j + 1:]][k]
    ws[i] = w
    flags.add("slip")
    return " ".join(ws)


def fill(r, s):
    a = r.choice(AMT)
    if r.random() < .2:
        a = a.translate(AR_DIG)
    return s.replace("{f}", r.choice(FEAT)).replace("{a}", a)


def make(r):
    flags, truth, parts, langs, kinds = set(), set(), [], [], []
    n = r.randint(1, 4)
    for _ in range(n):
        k = r.choice(["money", "privacy", "account", "angry"] + [None] * 6)
        s = fill(r, r.choice(S[k]))
        if k:
            truth.add(k)
        if r.random() < .1:
            s = slip(r, s, flags)
        if r.random() < .08:
            s = s.replace(" ", "   ", 1); flags.add("spaces")
        if r.random() < .06:
            s = "‏" + s + "‏"; flags.add("marks")
        if r.random() < .06:
            s += r.choice([" 🙏", " 😊", " 🤔", "🙂"]); flags.add("emoji")
        if r.random() < .05:
            s = s.replace(" ", "\n", 1); flags.add("linebreak")
        if r.random() < .25 and any("\u0600" <= c <= "\u06ff" for c in s):  # spelling variants: ه/ة ي/ى ا/أ/إ
            s = s.translate(r.choice([AR_VAR1, AR_VAR2])); flags.add("ar_variant")
        langs.append("ar" if any("\u0600" <= c <= "\u06ff" for c in s) else ("arabizi" if any(c in "2357" for c in s) else "en"))
        kinds.append(k or "-")
        parts.append(s)
    sk = r.choice(sorted(truth, key=str)) if truth and r.random() < .5 else None
    subject = r.choice(SUBJ[sk])
    if sk:
        truth.add(sk)
    body = []
    g = r.choice(GREET)
    if g:
        body.append(g)
    joiner = r.choice([" ", "\n", "\n\n"])
    body.append(joiner.join(parts))
    if r.random() < .5:
        body += ["", r.choice(SIGNOFF)] + r.sample(SIGLINE, r.randint(0, 3)); flags.add("signature")
    if r.random() < .3:  # an extra line after the sign-off that still asks (counts)
        k = r.choice(["money", "privacy", None])
        ps = fill(r, r.choice(S[k]))
        body += ["", "P.S. " + ps]
        if k:
            truth.add(k)
        flags.add("ps")
    if r.random() < .35:
        q = r.choice(QUOTED)
        body += ["", q] + [("> " if r.random() < .6 else "") + x for x in r.sample(QBODY, 2)]
        flags.add("quoted")
    text = "\n".join(body)
    if r.random() < .05:
        text = text.replace("\n", "\r\n"); flags.add("crlf")
    return subject, text, truth, (tuple(kinds), tuple(langs), joiner, frozenset(flags), bool(subject), bool(g))


def score(cases, mod=rules):
    miss, extra, wrong_kind = [], [], []
    for subject, body, truth in cases:
        v = mod.check(subject, body)
        if truth and not v.to_ali:
            miss.append((subject, body, truth, v.evidence))
        elif not truth and v.to_ali:
            extra.append((subject, body, v.evidence))
        elif truth - v.reasons:
            wrong_kind.append((subject, body, truth, v.reasons))
    return miss, extra, wrong_kind


def generated(seed, n):
    r, cases, shapes = random.Random(seed), [], set()
    for _ in range(n):
        s, b, t, shape = make(r)
        cases.append((s, b, t))
        shapes.add(shape)
    return cases, shapes


def mutant(old, new):
    with open(os.path.join(HERE, "rules.py"), encoding="utf-8") as f:
        src = f.read()
    assert old in src, old
    m = types.ModuleType("rules_mutant")
    sys.modules["rules_mutant"] = m
    exec(compile(src.replace(old, new, 1), "rules_mutant", "exec"), m.__dict__)
    return m


class Gen(unittest.TestCase):
    def test_generated(self):
        n = int(os.environ.get("RULES_N", 2500))
        cases, shapes = generated(int(os.environ.get("RULES_SEED", 20261209)), n)
        miss, extra, kind = score(cases)
        need = sum(1 for c in cases if c[2])
        print(f"\n{n} emails ({need} should go to Ali): misses {len(miss)}, extras {len(extra)} of {n - need} "
              f"({100 * len(extra) / max(1, n - need):.1f} %), right email but a reason missing {len(kind)}; "
              f"{len(shapes)} shapes ({100 * len(shapes) / n:.0f} %)")
        for m in miss[:5]:
            print("MISS", m)
        self.assertEqual(miss, [])
        self.assertLessEqual(len(extra) / max(1, n - need), .05)
        self.assertGreaterEqual(len(shapes) / n, .6)

    def test_hand_written(self):
        miss, extra, kind = score(CASES)
        print(f"\n{len(CASES)} hand-written: misses {len(miss)}, extras {len(extra)}, reason missing {len(kind)}")
        for m in miss + extra:
            print(m)
        self.assertEqual(miss, [])
        self.assertLessEqual(len(extra), 2)

    def test_broken_versions_are_caught(self):
        cases, _ = generated(777, 1500)
        broken = {
            "Arabic letters not unified (أ/ة/ى)": ('.translate(_TR).casefold()', '.casefold()'),
            "no spelling slips": ('if len(w) >= 6 and one_slip(base, w):', 'if False:'),
            "no Arabizi": ('for rx in _PHR[k] + _ARZ[k]:', 'for rx in _PHR[k]:'),
            "quoted mails counted": ('if _QUOTE_START.match(norm(clean)):\n            break', 'if False:\n            break'),
            "'not angry' counted as angry": ('for rx in _NEG:\n        t = rx.sub(" ", t)', 'pass'),
            "P.S. after the sign-off dropped": ('tail = [x for x in out[i + 1:] if len(norm(x).split()) > 6 or _ASKS.search(norm(x))]', 'tail = []'),
        }
        base = score(cases + CASES)
        for name, (old, new) in broken.items():
            miss, extra, kind = score(cases + CASES, mutant(old, new))
            print(f"  broken: {name}: misses {len(miss) - len(base[0])}, extras {len(extra) - len(base[1])}, "
                  f"reasons missing {len(kind) - len(base[2])} more than the real checker")
            self.assertTrue(len(miss) > len(base[0]) or len(extra) > len(base[1]) or len(kind) > len(base[2]), f"not caught: {name}")


class Parts(unittest.TestCase):
    def test_examples(self):
        self.assertEqual(rules.check("Refund", "hi").reasons, {"money"})
        self.assertEqual(rules.check("", "ana 3ayez flosy").reasons, {"money"})
        self.assertFalse(rules.check("", "I'm not angry, just asking how to move a task").to_ali)
        self.assertFalse(rules.check("", "how do I delete a task?\n\nBest regards\nAhmed\nAccounts Manager").to_ali)
        self.assertFalse(rules.check("", "thanks!\n\nOn Mon, Attune wrote:\n> your refund is done").to_ali)
        self.assertTrue(rules.check("", "Thanks\nP.S. refund me please").to_ali)
        self.assertIn("angry", rules.check("", "WHY IS THIS NOT WORKING").reasons)
        self.assertIn("money", rules.check("", "my subscribtion renewed").reasons)
        self.assertFalse(rules.check("", "change the theme please").to_ali)
        # found by the board's generator (seed 20261210): swapped letters in "the email" after Arabic letter variants
        self.assertIn("account", rules.check("Feature request", "اهلا\nأزأى أغىر ألأمىىل بتأعى؟ how do I change the theme to dark?").reasons)
        self.assertIn("account", rules.check("Quick question", "3ayez a2fel el aaawnt").reasons)
        self.assertTrue(rules.one_slip("refnud", "refund") and rules.one_slip("refnd", "refund") and not rules.one_slip("refund", "refund"))


if __name__ == "__main__":
    unittest.main(verbosity=1)
