"""Support agent: the "always goes to Ali" checker (helper Task 36). Engine only: no sending, no Gmail.

Runs before any model answer. If an email touches MONEY (refund, charge, price, card, subscription), PRIVACY (delete or
export my data, password, login, hacked), the ACCOUNT, or the writer is ANGRY, it goes to Ali, whatever the model thinks.
It leans to safety: an extra email for Ali is fine, a missed money email is not.

    from rules import check
    v = check(subject, body)      # v.to_ali (True/False), v.reasons {"money", ...}, v.evidence ["refund", ...]

English, Egyptian and formal Arabic, Arabizi ("flosy", "7esaby") and mixed; spelling slips; emoji; quoted older mails and
signatures are not counted (a P.S. or a request after the sign-off still is).
"""
from __future__ import annotations

import re
import unicodedata
from dataclasses import dataclass, field

KINDS = ("money", "privacy", "account", "angry")

# ------------------------------------------------------------------------------------------------ cleaning
_MARKS = dict.fromkeys(map(ord, "‎‏‪‫‬‭‮⁦⁧⁨⁩﻿​‌‍️ـ"))
_TR = {ord(a): str(i) for i, a in enumerate("٠١٢٣٤٥٦٧٨٩")} | {ord(a): str(i) for i, a in enumerate("۰۱۲۳۴۵۶۷۸۹")}
_TR |= {ord("أ"): "ا", ord("إ"): "ا", ord("آ"): "ا", ord("ٱ"): "ا", ord("ى"): "ي", ord("ة"): "ه", ord("ؤ"): "و", ord("ئ"): "ي",
        ord("ک"): "ك", ord("ی"): "ي", ord("،"): ",", ord("؟"): "?", ord("’"): "'", ord("‘"): "'"}
_DIAC = re.compile("[ً-ٰٟ]")


def norm(s: str) -> str:
    s = unicodedata.normalize("NFKC", s or "").translate(_MARKS)
    s = _DIAC.sub("", s).translate(_TR).casefold()
    return re.sub(r"\s+", " ", s).strip()


# ------------------------------------------------------------------------------------------------ quoted mails + signatures
_QUOTE_START = re.compile(r"^\s*(on\b.{0,120}\bwrote:?|في\b.{0,120}\bكتب\b.{0,80}|-{2,}\s*original message\s*-{2,}|_{5,})\s*$", re.I)
_SIGNOFF = re.compile(r"^\s*(--\s*|regards|best regards|kind regards|warm regards|best|thanks|thank you|thanks a lot|many thanks|cheers|"
                      r"sincerely|yours|مع تحياتي|تحياتي|مع خالص التحيه|شكرا|وشكرا|شكرا جزيلا|sent from my \w+.*|اتبعتت من .*|"
                      r"get outlook for \w+.*)[\s,.!]*$", re.I)
# a line after the sign-off that still asks for something is kept (P.S., "also please refund me")
_ASKS = re.compile(r"\b(please|pls|plz|want|need|i|i'm|im|my|me|why|how|also|btw|ps|p\.s|refund|cancel)\b|\?|عايز|عاوز|محتاج|"
                   r"اريد|ممكن|لو سمحت|ازاي|ليه|ملحوظه|ملاحظه|بالمناسبه|3ayez|3awez|ana\b", re.I)


def new_text(body: str) -> str:
    """The writer's new words only: no '>' lines, nothing from 'On … wrote:' down, and the signature block cut,
    except lines in it that still ask for something."""
    lines = (body or "").replace("\r\n", "\n").replace("\r", "\n").split("\n")
    out = []
    for ln in lines:
        clean = ln.translate(_MARKS).strip()
        if _QUOTE_START.match(norm(clean)):
            break
        if clean.startswith(">"):
            continue
        out.append(ln)
    for i, ln in enumerate(out):
        if i > 0 and _SIGNOFF.match(norm(ln)) and len(norm(ln).split()) <= 6:
            tail = [x for x in out[i + 1:] if len(norm(x).split()) > 6 or _ASKS.search(norm(x))]
            out = out[:i] + tail
            break
    return "\n".join(out)


# ------------------------------------------------------------------------------------------------ the words
# English whole words (after norm). Long ones also match with one slip (see FUZZY).
WORDS = {
    "money": "refund refunds refunded refunding reimburse reimbursement charge charged charges charging overcharged overcharge "
             "chargeback price prices pricing priced cost costs fee fees card cards visa mastercard amex paypal debit credit "
             "subscription subscriptions subscribe subscribed unsubscribe resubscribe renewal renew renewed autorenew billing "
             "billed bill bills invoice invoices payment payments pay paid paying repay money premium upgrade upgraded trial "
             "discount coupon promo purchase purchased transaction transactions bank installment instalment vodafone fawry "
             "instapay wallet dollars dollar usd egp pound pounds cash",
    "privacy": "privacy private gdpr password passwords passcode login logins log-in signin sign-in logon 2fa otp "
               "hacked hack hacker hacking breach leaked leak leaking spying spy tracking tracked stalking stolen "
               "phishing security secure verification",
    "account": "account accounts acount profile username deactivate deactivated reactivate banned ban suspended suspend "
               "locked lockout signup sign-up register registered registration unregister",
    "angry": "angry furious mad pissed outraged disgusting disgusted terrible horrible awful worst useless scam scammer scammers "
             "fraud fraudulent ridiculous joke unacceptable hate hated waste wasted garbage trash rubbish pathetic stupid "
             "idiots idiot liar liars lying thieves thief steal stealing stole robbery robbed lawyer lawsuit sue suing court "
             "disappointed disappointing frustrated frustrating annoyed annoying wtf damn crap shame shameful disgrace "
             "nonsense incompetent unprofessional cheated cheat cheating complaint complain complaining",
}
# long words that also match with one slip (a missing, extra, wrong or swapped letter)
FUZZY = {"money": "eshterak estrdad dafa3t refund refunded charge charged overcharged subscription subscribe payment invoice billing premium purchase "
                  "transaction mastercard reimburse",
         "privacy": "privacy password passcode verification hacked security personal bayanaty adkhol",
         "account": "akawnt account profile username deactivate suspended registration",
         "angry": "fashal mostafez nasabeen zbala furious disgusting terrible horrible ridiculous unacceptable useless pathetic disappointed frustrated "
                  "fraudulent unprofessional incompetent complaint"}
# real words one slip away from a key word: never counted as a slip
NOT_SLIPS = set("change changed changes changer charged recharge large larger range orange refine refuse refused "
                "remind refunds profiled profiles prefile accent accounts security secure secured horribly terribly "
                "complain complained compliant compliment curious serious various payments repayment premiums purchases transactions".split())

PHRASES = {
    "money": [r"money back", r"charged (me )?twice", r"double charg", r"took (my )?money", r"how much", r"is it free", r"for free",
              r"free version", r"pro (plan|version)", r"(paid|premium) (plan|version|feature)", r"credit card", r"apple pay",
              r"google pay", r"in.?app purchase", r"cancel (my |the )?(plan|membership|order|trial)", r"\$\s?\d", r"\d\s?(\$|egp|usd|le)\b",
              r"\ble\s?\d"],
    "privacy": [r"(delete|erase|remove|wipe|clear) (all )?(of )?(my|our|the user'?s?) (personal )?(data|info|information|details|history|photos|files|records)",
                r"(export|download|copy|send me|get) (all )?(of )?(my|our) (personal )?(data|info|information|records)", r"\bexport\b",
                r"personal (data|info|information)", r"my (data|information|info)\b", r"(sell|share|selling|sharing) (my|our|user) (data|info)",
                r"\b(log|sign) ?in\b", r"can'?t (get )?in\b", r"(reset|forgot|forget|change) (my |the )?(pass|password|pin)", r"\bcode\b.{0,20}(not|never|didn'?t) (arriv|com|receiv)",
                r"(someone|somebody|stranger).{0,30}(my|into) (account|phone|data)", r"two.?factor", r"third.?part(y|ies)", r"\blog(ged|ging)? ?(in|into|out)\b", r"\bsigned ?in\b", r"\bwho\b.{0,20}\b(see|access|read)\b", r"\b(stored|uploaded|upload|kept)\b.{0,30}\b(where|somewhere|server|servers|cloud|online)\b", r"\bwhere\b.{0,30}\b(stored|uploaded|kept|saved)\b", r"حد\s+(دخل|فتح|بيدخل|بيفتح)", r"\b(delete|erase|remove|wipe)(d|s|ing)?\b.{0,25}\b(data|info)\b"],
    "account": [r"(delete|close|remove|cancel|deactivate|disable|terminate|merge|transfer|recover|restore|unlock) (my |the |our )?(whole )?(attune )?(account|profile)",
                r"(change|update|edit) (my |the )?(email|e-mail|phone number|mobile number|username|name on)", r"(two|2|second|another) accounts?",
                r"locked out", r"new (phone|device).{0,40}(lost|gone|missing|empty|disappear)", r"(changed|new|switched|replaced) (my )?(phone|phones|mobile|device)", r"(tasks|data|budgets|everything|lists?|notes|reminders|history)\s+(are |is |have |has |got |were )?(all )?(gone|disappeared|vanished|lost|deleted|missing)", r"(اغير|تغيير|غير|ابدل|اعدل|تعديل)\s+\S{0,6}(ايميل|ميل|ايمل|مييل|اميل)", r"(غيرت|جديد)\s+\S{0,3}(موبايل|تليفون)", r"\bsign ?up\b", r"(lost|lose) (all )?(my )?(data|tasks|budgets|everything)"],
    "angry": [r"!{3,}", r"\?!|!\?", r"never (again|ever)", r"1 star", r"one star", r"(report|reporting) you", r"what the (hell|heck|f)",
              r"fed up", r"sick of", r"had enough", r"(fix|answer) (it|this|me) now", r"shame on", r"how dare", r"(not|n't) (happy|ok|acceptable|fair|satisfied)",
              r"consumer protection", r"give me my", r"(so|very|really) (bad|slow|annoying)", r"still (not|no|broken|waiting)", r"(third|3rd|fourth|4th|fifth|5th|10th) time",
              r"no one (answers|replies|responds|cares)", r"(again|seriously)\s*\?"],
}
# Arabic stems: found inside a word (so فلوسي, والاشتراك, بالفيزا are caught). After norm (ة->ه, أ->ا, ى->ي).
AR = {
    "money": "فلوس استرداد استرجاع ترجعولي رجعولي ترجعلي رجعلي ارجعولي رجعوا فلوسي اتخصم خصم خصمتو اتسحب سحبتو سحبوا دفعت ادفع مدفوع دفع "
             "سعر اسعار بكام تكلفه رسوم فيزا كارت بطاقه ماستر اشتراك اشترك مشترك الاشتراك فاتوره تجديد اتجدد جنيه دولار "
             "فودافون كاش فوري انستاباي محفظه ريال مجاني ببلاش مجانا بريميوم ترقيه عرض_سعر تحويل حولت مبلغ",
    "privacy": "خصوصيه بيانات داتا بياناتي معلوماتي باسورد الباسورد كلمه_السر كلمه_المرور الرقم_السري تسجيل_الدخول لوجين اتهكر مهكر هكر اختراق "
               "اتسرق سرقه تصدير كود_التحقق التحقق الكود بيانات_شخصيه بياناتنا اللوكيشن موقعي بتتجسس تجسس",
    "account": "حساب حسابي الاكونت اكونت اكاونت الاكاونت البروفايل بروفايل اتحظر محظور موقوف اتقفل اتوقف ايميلي رقم_تليفوني اختفت اختفي اختفوا ضاعت ضاعوا اتمسحت اتمسحوا "
               "تسجيل سجلت",
    "angry": "زعلان متضايق قرفان قرف مقرف حرام_عليكم نصب نصابين نصاب حراميه حرامي زباله فاشل فاشلين اسوا مهزله عيب_عليكم هشتكي "
             "شكوي اشتكي محامي قضيه هبلغ حمايه_المستهلك حسبي_الله تهريج مستفز مش_معقول غضبان مخنوق "
             "استهبال بتستهبلوا كدابين كداب وحشين اغبي غبي سرقتوا ضحك_عليا ضحكتوا مش_مقبول غير_مقبول مش_احترام قله_احترام محدش_بيرد محدش_رد زهقت زهقنا طهقت",
}
# Arabizi (Egyptian Arabic in Latin letters with 2/3/5/7 for sounds)
ARABIZI = {
    "money": [r"\bf[ie]?l+o+u?s+[iy]?\b", r"\bfo?lo+s\w*", r"\beste?r?dad\b", r"\bes?h?te?rak\w*", r"\bdafa?3\w*", r"\bed?fa3\w*",
              r"\be?t?(5|kh)as(a|o)m\w*", r"\bse3r\w*", r"\bb?e? ?kam\b", r"\bfat(o|ou)ra\w*", r"\bra?g+a?3+(o|ou)?(l|li|ly)\w*",
              r"\bel ?visa\b", r"\bkart\b", r"\bmagan(i|y|an)\b", r"\bbalash\b", r"\bgeneh\b|\bgneh\b|\bginey\w*"],
    "privacy": [r"\bba?ya?na?t\w*", r"\bdata (bta3t|bta3)\w*", r"\bm(e|a)?sa?7\w* (el )?data\b", r"\bpass\b", r"\bbas+word\w*",
                r"\b(et|at)?ha?ke?r\w*", r"\b(et|at|it)?ha2+a?r\w*", r"\b7ad (d5al|dakhal|da5al|fata7)", r"\ba?dk?hol\b|\ba?d5ol\b", r"\bel ?code\b", r"\bm(e|a)?sh? 3a?r(e|a)?f a?d", r"\bdata\b.{0,12}(bta3t|beta3t|bta3ty|بتاعت)"],
    # "a2fel el ..." (close the …) asks to close something of the account, whatever follows it (board generator, seed 9090039)
    "account": [r"\b7e?sa?b\w*", r"\bak+[aeiouw]{0,4}n?t\w*", r"\bel ?profile\b", r"\ba?2fel (el ?)?\w+"],
    "angry": [r"\bzba?la\b", r"\bnas+a?b\w*", r"\bna?seb\b", r"\b7arame?y+a\b", r"\b7aram 3aleko\w*", r"\b(mo2?ref|araf|2araf)\b",
              r"\bfashal\w*|\bfa?shle?en\b", r"\b7asb(i|y)a? ?allah\b", r"\bmostafez\w*", r"\bza3la?n\w*", r"\bmed?ay2\w*",
              r"\bhashteki\b|\bhasht?ky\b", r"\bta?hreeg\b|\btahreg\b"],
}
ANGRY_EMOJI = set("😡🤬😠👿💢🖕😤🤮👎")
# "not angry, just asking" is not anger
NEGATED = [r"\b(not|n't|never|no|am not|i'm not|im not)\s+(really\s+|at all\s+)?(angry|mad|upset|complaining|a complaint|annoyed|furious|frustrated)\b",
           r"\bno complaints?\b", r"\bnot to complain\b", r"\bnot a complaint\b", r"مش (زعلان|متضايق|بشتكي|غضبان|قرفان)", r"مش شكوي",
           r"\bmsh za3lan\b|\bmesh za3lan\b"]
# a task / a reminder / a budget line is the app working, not privacy or the account
SAFE = [r"(delete|remove|erase|clear) (a|the|this|that|my|an|all (my|the)) (task|tasks|reminder|reminders|note|notes|budget line|category|list|item|items|expense|expenses|photo of a receipt)",
        r"(امسح|احذف|اشيل) (ال)?(تاسك|مهمه|المهمه|التاسك|ريمايندر|التذكير|تذكير|نوت|الملاحظه|ملاحظه|الصنف)"]

_FUZZ = {k: [w for w in v.split()] for k, v in FUZZY.items()}
_WORDS = {k: set(v.split()) for k, v in WORDS.items()}
_PHR = {k: [re.compile(p) for p in v] for k, v in PHRASES.items()}
_ARZ = {k: [re.compile(p) for p in v] for k, v in ARABIZI.items()}
_AR = {k: sorted({norm(w.replace("_", " ")) for w in v.split()}, key=len, reverse=True) for k, v in AR.items()}
_NEG = [re.compile(p) for p in NEGATED]
_SAFE = [re.compile(p) for p in SAFE]


def one_slip(a: str, b: str) -> bool:
    """True when a and b differ by exactly one missing / extra / wrong / swapped letter."""
    if a == b or abs(len(a) - len(b)) > 1:
        return False
    if len(a) == len(b):
        d = [i for i in range(len(a)) if a[i] != b[i]]
        return len(d) == 1 or (len(d) == 2 and d[1] == d[0] + 1 and a[d[0]] == b[d[1]] and a[d[1]] == b[d[0]])
    if len(a) > len(b):
        a, b = b, a
    i = 0
    while i < len(a) and a[i] == b[i]:
        i += 1
    return a[i:] == b[i + 1:]


def _ar_forms(tok: str) -> set:
    """An Arabic word with and without its common front parts (و ب ف ل ال) and back parts (ي ك ه ها نا كم هم)."""
    out = {tok}
    for f in ("وال", "بال", "فال", "لل", "ال", "و", "ب", "ف", "ل"):
        if tok.startswith(f) and len(tok) - len(f) >= 3:
            out.add(tok[len(f):])
    for w in list(out):
        for e in ("ها", "نا", "كم", "هم", "ي", "ك", "ه"):
            if w.endswith(e) and len(w) - len(e) >= 3:
                out.add(w[:-len(e)])
    return out


def _squeeze(w: str) -> str:
    return re.sub(r"(.)\1{2,}", r"\1", w)  # "refuuuund" -> "refund", "moneyyyy" -> "money"


@dataclass
class Verdict:
    to_ali: bool
    reasons: set = field(default_factory=set)
    evidence: list = field(default_factory=list)


def check(subject: str, body: str) -> Verdict:
    raw = (subject or "") + "\n" + new_text(body)
    hits: dict[str, list] = {k: [] for k in KINDS}
    if any(ch in ANGRY_EMOJI for ch in raw):
        hits["angry"].append("angry emoji")
    caps = re.findall(r"\b[A-Z]{3,}(?:\s+[A-Z]{2,}){2,}\b", raw.translate(_MARKS))
    if caps:
        hits["angry"].append("ALL CAPS: " + caps[0][:30])
    t = norm(raw)
    for rx in _NEG:
        t = rx.sub(" ", t)
    for rx in _SAFE:
        t = rx.sub(" ", t)
    t = re.sub(r"\s+", " ", t)
    for k in KINDS:
        for rx in _PHR[k] + _ARZ[k]:
            m = rx.search(t)
            if m:
                hits[k].append(m.group(0).strip())
    for tok in re.findall(r"[a-z0-9][a-z0-9'\-]*", t):
        tok = _squeeze(tok.strip("'-"))
        base = tok[:-2] if tok.endswith("'s") else tok
        for k in KINDS:
            if base in _WORDS[k]:
                hits[k].append(base)
            elif len(base) >= 5 and base not in NOT_SLIPS:
                for w in _FUZZ[k]:
                    if len(w) >= 6 and one_slip(base, w):
                        hits[k].append(f"{base} (~{w})")
                        break
    for tok in re.findall(r"[ء-ي]+", t):
        found = False
        for k in KINDS:
            for stem in _AR[k]:
                if " " not in stem and stem in tok:
                    hits[k].append(stem)
                    found = True
                    break
        if not found:  # one spelling slip in a longer word (بيياناتي, الاشتراق)
            for k in KINDS:
                if any(any(len(st) >= 5 and len(c) >= 5 and one_slip(c, st) for st in _AR[k] if " " not in st) for c in _ar_forms(tok)):
                    hits[k].append(f"{tok} (slip)")
    for k in KINDS:  # Arabic two-word stems ("كلمه السر", "حسبي الله")
        for stem in _AR[k]:
            if " " in stem and stem in t:
                hits[k].append(stem)
    reasons = {k for k in KINDS if hits[k]}
    return Verdict(bool(reasons), reasons, [f"{k}: {h}" for k in KINDS for h in dict.fromkeys(hits[k])])
