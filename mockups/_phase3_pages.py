# Content of the Phase 3 options pages (helper Tasks 33 and 35); read by _phase3_build.py (defines win, phone, E, SPECS).
# Example data only (the repository is public). Every total is worked out here from its parts and checked with assert.

# ======================================================================================= Task 33: the Attune link
tasks = [("Call Delta Steel about the 100 t crane", "Today"), ("Send the Sokhna site report", "Tomorrow"),
         ("Renew the crane insurance", "15 Dec"), ("Buy safety shoes for the site team", "16 Dec"),
         ("Pay the workshop rent", "20 Dec")]
receipts = [("Diesel, Sokhna site", 1250), ("Safety shoes ×4", 2370), ("Lunch for the crew", 480)]
rec_total = sum(r[1] for r in receipts)
budget, spent_before = 12000, 6200
spent_after = spent_before + rec_total
left = budget - spent_after
assert rec_total == 4100 and spent_after == 10300 and left == 1700
fmt = "{:,}".format

ATT = '<div class="row" style="background:#6d4bd8;color:#fff;border-radius:10px;padding:4px 10px"><b>Attune</b><span>planner · money</span></div>'
LINK = '<div class="row" style="background:var(--side);color:#f3d27a;border-radius:10px;padding:4px 10px"><b>Super App ↔ Attune</b><span>🔒 paired link</span></div>'


def task_rows(n=5):
    return "".join(f'<div class="row"><span>☐ {E(t)}</span><span class="chip">{d}</span></div>' for t, d in tasks[:n])


def rec_rows():
    return "".join(f'<div class="row"><span>🧾 {E(t)}</span><span class="mono">{fmt(v)} EGP</span></div>' for t, v in receipts) + \
        f'<div class="row"><b>Total</b><b class="mono">{fmt(rec_total)} EGP</b></div>'


budget_card = (f'<div class="card"><div class="row"><b>Budget · Site materials (Dec)</b><span class="mono">{fmt(budget)} EGP</span></div>'
               f'<div class="row"><span>Spent before</span><span class="mono">{fmt(spent_before)}</span></div>'
               f'<div class="row"><span>+ 3 receipts from phone photos</span><span class="mono">{fmt(rec_total)}</span></div>'
               f'<div class="row"><b>Spent now · left</b><b class="mono">{fmt(spent_after)} · {fmt(left)} EGP</b></div></div>')


def send_card(what, n):
    return (f'<div class="card ask"><div class="row"><b>Send to Attune?</b><span class="chip">{n}</span></div><span>{what}</span>'
            '<div class="btns"><span class="btn">Send</span><span class="btn g">Not now</span><span class="btn g">See each</span></div></div>')


w_desk = lambda body: win("Settings", '<div class="card"><b>Settings → Attune link</b><div class="row"><span>Attune on this phone</span><span class="chip">paired · Wi-Fi</span></div></div>' + body)
SPECS.append({
    "file": "attune_link_options.html", "key": "attune_link_picks",
    "title": "Attune link: options", "idea": "the Super App and Attune share tasks, budgets and receipts, and Attune's agents borrow the laptop's models",
    "search": "Options page for linking the Super App on the laptop with the Attune phone app: what goes to Attune (tasks, budgets, receipts), how Attune's agents reach the laptop (the paired encrypted link or a Wi-Fi API), public Attune users on their own computers, and who approves each item. Desktop and phone mock-ups.",
    "h1": "The Attune link",
    "lead": "FULL_PLAN §10–11: the Super App sends tasks, budgets and receipts to Attune, and Attune's agents use the laptop's strong models. Public Attune users connect to <b>their own</b> computer, never yours. Four choices: <b>W</b> what goes, <b>H</b> how Attune reaches the laptop, <b>P</b> public users, <b>A</b> who approves. Tick any, add notes, press Copy.",
    "hint": "Tick one W, one H, one P and one A (or more), add notes, then press Copy.",
    "facts": [("4 questions", "what · how · public users · who approves"), ("0 changes to Attune", "now: we write the request format, the Attune team adds it later"),
              ("Laptop off?", "items wait in the waiting list and go when it is back"), ("Example", f"5 tasks · budget {fmt(budget)} EGP · 3 receipts = {fmt(rec_total)} EGP")],
    "sections": [
        {"h2": "W · What goes to Attune", "guide": "Nothing goes by itself: what you pick here is only what is <i>allowed</i> to go; question A decides how it is approved.",
         "options": [
            {"code": "W1", "title": "Tasks only", "desc": "Tasks made in the Super App (from chat, email, voice notes) appear in Attune's planner. Money stays in the Super App.",
             "nums": [("5", "tasks this week", "good"), ("0", "money items", "good")],
             "desk": w_desk('<div class="card"><b>Goes to Attune</b>' + task_rows() + '</div>'), "phone": phone(ATT + '<div class="card"><b>Planner</b>' + task_rows(3) + '</div>', "Attune")},
            {"code": "W2", "title": "Tasks + budgets", "desc": "W1, plus each budget's total and what is spent, so Attune's money screen and the Super App show the same numbers.",
             "nums": [("5", "tasks", "good"), (f"{fmt(budget)} EGP", "budget, one source of truth", "good")],
             "desk": w_desk(budget_card), "phone": phone(ATT + budget_card, "Attune")},
            {"code": "W3", "title": "Tasks + budgets + receipts from the phone photos", "rec": True,
             "desc": "W2, plus the receipts you photograph on the phone: the Super App reads the amount (OCR, already built) and Attune adds it to the right budget. The photo itself stays on your laptop unless you tick “send the photo too”.",
             "nums": [(f"{fmt(rec_total)} EGP", "3 receipts", "good"), (f"{fmt(left)} EGP", "left in the budget", "good"), ("photo stays", "on the laptop", "good")],
             "desk": w_desk('<div class="two"><div class="card"><b>Receipts read from photos</b>' + rec_rows() + '</div>' + budget_card + '</div>'),
             "phone": phone(ATT + '<div class="card"><b>Receipts</b>' + rec_rows() + '</div>', "Attune")},
            {"code": "W4", "title": "Everything, asked each time", "desc": "Anything may go (tasks, budgets, receipts, notes, files), but every single item asks you first. Most freedom, most questions.",
             "desk": w_desk(send_card("Receipt “Diesel, Sokhna site” · 1,250 EGP → budget Site materials", "1 of 9")), "phone": phone(LINK + send_card("Receipt · 1,250 EGP", "1 of 9"))},
         ]},
        {"h2": "H · How Attune's agents reach the laptop", "guide": "When an Attune agent needs a strong model, it sends the question to your laptop and gets the answer back. The laptop's models never leave the laptop.",
         "options": [
            {"code": "H1", "title": "Through the same paired, encrypted phone link", "rec": True,
             "desc": "Attune uses the link the phone app already has (QR pairing, iroh, encrypted end to end). Works at home and away (tunnel). Only paired devices can ask; remove one with a tap.",
             "nums": [("1", "link to keep safe", "good"), ("home + away", "", "good"), ("encrypted", "end to end", "good")],
             "desk": win("Settings", '<div class="card"><b>Paired devices</b><div class="row"><span>Honor phone · Super App</span><span class="chip">paired</span></div><div class="row"><span>Honor phone · Attune</span><span class="chip">paired</span></div><span class="btn g">Remove…</span></div>'),
             "phone": phone(ATT + '<div class="bub ai">Attune coach (using your laptop’s model): You have 1,700 EGP left in Site materials for December.</div><span class="chip">🔒 via the paired link</span>', "Attune")},
            {"code": "H2", "title": "A local web address on Wi-Fi only", "desc": "The laptop opens an address on your home/office Wi-Fi (like 192.168.1.20:8787) with a key. Simple for the Attune team, but only works on the same Wi-Fi, and anyone on that Wi-Fi can try the address (the key protects it).",
             "nums": [("Wi-Fi", "only", "bad"), ("open port", "on the laptop", "bad")],
             "desk": win("Settings", '<div class="card"><b>Local address for Attune</b><span class="mono">http://192.168.1.20:8787 · key ••••••</span><div class="row"><span>Only on Wi-Fi “Home”</span><span class="chip">on</span></div></div>'),
             "phone": phone(ATT + '<div class="card warn">Laptop not on this Wi-Fi: the agent uses the phone’s small model.</div>', "Attune")},
            {"code": "H3", "title": "Both: Wi-Fi address at home, the link away", "desc": "H2 when on the same Wi-Fi, H1 otherwise. Two doors to keep safe and test.",
             "desk": win("Settings", '<div class="card"><div class="row"><span>At home: local address</span><span class="chip">on</span></div><div class="row"><span>Away: paired link</span><span class="chip">on</span></div></div>'),
             "phone": phone(ATT + '<span class="chip">Wi-Fi · local</span><span class="chip">4G · paired link</span>', "Attune")},
         ]},
        {"h2": "P · Public Attune users", "guide": "Never your laptop: each public user could only ever connect to a computer they own and paired themselves.",
         "options": [
            {"code": "P1", "title": "Not now", "rec": True, "desc": "Only you. Build and test the link for one person first; nothing about public users is built.",
             "desk": win("Settings", '<div class="card"><b>Attune link</b><span>Only Ali’s devices · public users: off</span></div>'), "phone": phone(ATT + '<div class="card">Laptop link: owner only</div>', "Attune")},
            {"code": "P2", "title": "Their own laptop with the same pairing", "desc": "A public user installs the Super App on their own computer and pairs their own phone by QR. Your laptop never sees them.",
             "desk": win("Settings", '<div class="card"><b>This laptop belongs to: you</b><span>Paired: your phones only. Other people pair their own computers.</span></div>'),
             "phone": phone(ATT + '<div class="card"><b>Use your own computer</b><span>Install the Super App on it, then scan its QR code.</span><span class="btn">Scan QR</span></div>', "Attune")},
            {"code": "P3", "title": "Later, as a paid feature", "desc": "P2, sold later inside Attune. Needs payment, support and a privacy page first; decided after Attune launches.",
             "desk": win("Settings", '<div class="card"><b>Attune Plus (later)</b><span>Use your own computer’s models</span></div>'),
             "phone": phone(ATT + '<div class="card"><b>Attune Plus</b><span>Coming later</span></div>', "Attune")},
         ]},
        {"h2": "A · Who approves what goes", "guide": "Whatever you pick: money items show their numbers, and you can stop the link with one switch.",
         "options": [
            {"code": "A1", "title": "Each item asks", "desc": "A card for every task, budget change and receipt.", "nums": [("9", "questions for this example (5 + 1 + 3)", "bad")],
             "desk": win("Chat", send_card("Task “Call Delta Steel about the 100 t crane” → Attune planner", "1 of 9")), "phone": phone(LINK + send_card("Task → planner", "1 of 9"))},
            {"code": "A2", "title": "A daily batch to approve", "desc": "Items wait in one list; at 20:00 you approve them together (tick off any you don't want).",
             "nums": [("1", "question a day", "good")],
             "desk": win("Chat", '<div class="card ask"><b>To Attune today (9)</b><span>5 tasks · 1 budget change · 3 receipts = 4,100 EGP</span><div class="btns"><span class="btn">Send all 9</span><span class="btn g">See each</span></div></div>'),
             "phone": phone(LINK + '<div class="card ask"><b>9 waiting · 20:00</b><span class="btn">Review</span></div>')},
            {"code": "A3", "title": "Rules you set once", "rec": True, "desc": "Default: tasks go by themselves; budgets and receipts (money) always ask, each with its numbers. You can change each rule in Settings.",
             "nums": [("5", "tasks go by the rule", "good"), ("4", "money items ask (1 budget + 3 receipts)", "good")],
             "desk": win("Settings", '<div class="card"><b>Attune link rules</b><div class="row"><span>Tasks</span><span class="chip">go by themselves</span></div><div class="row"><span>Budgets</span><span class="chip">ask</span></div><div class="row"><span>Receipts</span><span class="chip">ask</span></div></div>'),
             "phone": phone(LINK + send_card("Receipt “Safety shoes ×4” · 2,370 EGP", "1 of 4"))},
         ]},
    ],
    "research": '''<details class="rs"><summary>Research notes (2026-12-09)</summary>
<p class="gd"><b>Without changing Attune now.</b> We write a small, versioned request format and keep it in the Super App. The Attune team adds it later. Each message is one JSON object: <span class="mono">{"v":1, "kind":"task|budget|receipt|ask_model", "id":"…", "made":"2026-12-09T10:31+02:00", "body":{…}, "approved_by":"rule|ali"}</span>. Answers carry the same id, so nothing is done twice. On H1 it travels on the paired link as its own channel name (like the phone's <span class="mono">superapp/phone/1</span>, a new <span class="mono">superapp/attune/1</span>), so only paired devices can use it.</p>
<div class="tw"><table class="m"><tr><th>Item</th><th>What goes</th><th>What stays on the laptop</th><th>Privacy note</th></tr>
<tr><td>Task</td><td>title, due date, done/not done</td><td>the email or voice note it came from</td><td>low: no names unless in the title</td></tr>
<tr><td>Budget</td><td>name, month, total, spent</td><td>each line's source file</td><td>money: asks by default (A3)</td></tr>
<tr><td>Receipt</td><td>shop/what, amount, date, budget</td><td>the photo (unless you tick “send the photo too”)</td><td>money: asks; photos may show card numbers</td></tr>
<tr><td>Agent question</td><td>the question and the answer</td><td>the models, your libraries</td><td>Attune can't search your files unless you allow it</td></tr></table></div>
<p class="gd"><b>Laptop off or asleep.</b> Items wait in the waiting list on the phone (the same list as the phone app's U7) and go when the laptop is back, oldest first, each once. An Attune agent's question that can't wait gets a plain line: “Your laptop is off; I'll answer when it's back” (or the phone's small model, if you allow it).</p>
<p class="gd"><b>Public users.</b> Each user pairs their own computer by QR; there is no shared server and nothing reaches your laptop. A paid version (P3) needs payment and support, so it waits until after Attune launches.</p></details>''',
    "sample": f"Example numbers: receipts 1,250 + 2,370 + 480 = {fmt(rec_total)} EGP; budget {fmt(budget)} EGP, spent {fmt(spent_before)} + {fmt(rec_total)} = {fmt(spent_after)}, left {fmt(left)} EGP; 5 tasks + 1 budget change + 3 receipts = 9 items (worked out by the page builder). Example data only.",
})

# ======================================================================================= Task 35: Gmail support agent for Attune
kinds = [("Answered with an approved answer", 14, "good"), ("Drafts waiting for you", 11, ""), ("Always you: money, privacy, account, angry", 9, "bad"),
         ("Hard: you, then Claude", 2, "bad"), ("No reply needed (spam, thanks)", 4, "")]
always = [("Money", 4), ("Privacy", 2), ("Account", 2), ("Angry", 1)]
day_total = sum(k[1] for k in kinds)
assert day_total == 40 and sum(a[1] for a in always) == kinds[2][1]
mails = [  # (who, subject, kind, why) — made-up Attune users
    ("Mona K.", "I was charged twice this month", "Always you", "money: charge"),
    ("Youssef A.", "عايز امسح حسابي وكل البيانات", "Always you", "privacy: delete my data"),
    ("Sara M.", "How do I move a task to tomorrow?", "Approved answer", "matches “Move a task” (approved)"),
    ("Omar H.", "The budget screen is empty after the update", "Draft", "no approved answer; draft ready"),
    ("Hany R.", "This app is a joke!!! nothing works 😡", "Always you", "angry"),
    ("Laila F.", "Can I share a budget with my husband?", "Draft", "close to “Sharing” but not exact"),
    ("Karim S.", "ازاي اغير لون التطبيق؟", "Approved answer", "matches “Change the theme” (approved)"),
]
TAG = {"Always you": "warn", "Draft": "", "Approved answer": "ask"}


def mail_row(m, short=False):
    who, subj, kind, why = m
    ar = ' class="ar" dir="rtl"' if any("؀" <= c <= "ۿ" for c in subj) else ""
    return (f'<div class="card {TAG[kind]}"><div class="row"><b>{E(who)}</b><span class="chip">{kind}</span></div>'
            f'<span{ar}>{E(subj)}</span>' + ("" if short else f'<span class="gd" style="font-size:12px">{E(why)}</span>') + '</div>')


counts = "".join(f'<div class="row"><span>{E(t)}</span><b class="mono">{v}</b></div>' for t, v, _ in kinds) + \
    f'<div class="row"><b>Emails today</b><b class="mono">{day_total}</b></div>'
always_row = " · ".join(f"{t} {v}" for t, v in always)
SUP = '<div class="row" style="background:#6d4bd8;color:#fff;border-radius:10px;padding:4px 10px"><b>Attune support</b><span>support@attune.example</span></div>'
board_cols = [("Needs you (11)", [mails[0], mails[1], mails[4]]), ("Drafts (11)", [mails[3], mails[5]]), ("Answered (14)", [mails[2], mails[6]])]
board = '<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:8px">' + "".join(
    f'<div class="card" style="background:var(--soft)"><b>{h}</b>' + "".join(mail_row(m, True) for m in ms) + '</div>' for h, ms in board_cols) + '</div>'
approved_card = ('<div class="card ask"><div class="row"><b>Approved answer → Sara M.</b><span class="chip">“Move a task” · used 7 times</span></div>'
                 '<span>Hi Sara, press and hold the task, then choose “Move to tomorrow”. …</span>'
                 '<div class="btns"><span class="btn">Send</span><span class="btn g">Edit</span><span class="btn g">Don\'t send</span></div></div>')
safety = f'<div class="card warn"><b>Always you ({kinds[2][1]})</b><span>{always_row}</span><span class="gd" style="font-size:12px">Checked by code before any AI answer; never answered alone.</span></div>'

SPECS.append({
    "file": "support_agent_options.html", "key": "support_agent_picks",
    "title": "Attune support agent: options", "idea": "a support helper that sorts Attune's emails, answers only approved matches and drafts the rest",
    "search": "Options page for a Gmail support agent for the Attune app: inbox look (list, board by kind, Needs you first), how an approved answer is shown before it goes, and the daily summary. Example day of 40 emails with counts per kind. Money, privacy, account and angry users always go to the owner.",
    "h1": "Attune's support helper",
    "lead": "FULL_PLAN §8: it reads and sorts Attune's support emails, answers <b>only approved matches</b>, and drafts the rest. <b>Money, privacy, account and angry users always go to you</b>; hard ones go to you, then Claude. Three choices: <b>IN</b> the inbox look, <b>AS</b> how an approved answer is shown before it goes, <b>DS</b> the daily summary. Nothing is sent from this page.",
    "hint": "Tick one IN, one AS and one DS (or more), add notes, then press Copy.",
    "facts": [(f"{day_total} emails", "an example day (made-up users)"), (f"{kinds[2][1]} always you", always_row),
              ("0 sent alone", "on any option unless you allow exact matches (AS3)"), ("Same rule", "as Connections: read first, sending is a separate OK")],
    "sections": [
        {"h2": "IN · How the support inbox looks", "guide": "Every option has the same safety lane: the code that decides “always you” runs first (helper Task 36).",
         "options": [
            {"code": "IN1", "title": "One list, newest first", "desc": "Like Gmail: one line per email with its kind and why. Simple; the urgent ones are mixed in.",
             "desk": win("Chat", '<div class="card"><b>Attune support · today</b></div>' + "".join(mail_row(m) for m in mails[:5])), "phone": phone(SUP + "".join(mail_row(m, True) for m in mails[:4]))},
            {"code": "IN2", "title": "A board by kind", "desc": "Columns: Needs you · Drafts · Answered. Drag a card to move it. Good on the laptop, tight on the phone (one column at a time).",
             "desk": win("Chat", board), "phone": phone(SUP + '<div class="row"><span class="chip">Needs you 11</span><span class="chip">Drafts 11</span><span class="chip">Answered 14</span></div>' + "".join(mail_row(m, True) for m in mails[:2]))},
            {"code": "IN3", "title": "“Needs you” first, the rest folded", "rec": True,
             "desc": "At the top only what needs you (always-you + hard = 11), each with why. Drafts and answered ones are folded underneath with their counts.",
             "nums": [("11", "need you (9 always + 2 hard)", "bad"), ("11", "drafts", ""), ("14", "answered", "good"), ("4", "no reply needed", "")],
             "desk": win("Chat", safety + mail_row(mails[0]) + mail_row(mails[1]) + mail_row(mails[4]) + '<div class="row"><span class="btn g">Drafts (11) ▸</span><span class="btn g">Answered (14) ▸</span><span class="btn g">No reply (4) ▸</span></div>'),
             "phone": phone(SUP + '<b>Needs you · 11</b>' + mail_row(mails[0], True) + mail_row(mails[4], True) + '<span class="btn g">Drafts 11 · Answered 14</span>')},
         ]},
        {"h2": "AS · How an approved answer is shown before it goes", "guide": "An “approved answer” is one you wrote or OK'd once (e.g. “Move a task”). It is used only when the email matches it exactly and is not an always-you email.",
         "options": [
            {"code": "AS1", "title": "Always ask", "desc": "Every approved answer waits for your Send, Edit or Don't send. Safest; 14 taps on this example day.",
             "nums": [("14", "taps today", "bad"), ("0", "sent alone", "good")], "desk": win("Chat", approved_card), "phone": phone(SUP + approved_card)},
            {"code": "AS2", "title": "Ask the first 20 times for each answer, then send", "rec": True,
             "desc": "Each approved answer asks for its first 20 uses. After 20 OKs without an edit, it goes by itself for exact matches; one edit or “Don't send” resets the count. You can stop any answer with one switch.",
             "nums": [("20", "OKs before it trusts an answer", "good"), ("7 of 20", "“Move a task” so far", "")],
             "desk": win("Chat", approved_card + '<div class="card"><div class="row"><span>“Move a task”</span><span class="chip">asks · 7 of 20</span></div><div class="row"><span>“Change the theme”</span><span class="chip">sends alone · 20 of 20 ✓</span></div></div>'),
             "phone": phone(SUP + approved_card)},
            {"code": "AS3", "title": "Never ask for exact matches", "desc": "Exact matches go at once; you see them in the summary. Fastest, but a wrong match reaches a user before you see it.",
             "nums": [("0", "taps", "good"), ("risk", "a wrong match goes out", "bad")],
             "desk": win("Chat", '<div class="card"><div class="row"><b>Sent alone today (14)</b><span class="btn g">See each</span></div><span>Move a task 6 · Change the theme 5 · Reminders 3</span></div>'),
             "phone": phone(SUP + '<div class="card">Sent alone today: 14</div>')},
         ]},
        {"h2": "DS · The daily summary", "guide": f"The same numbers in every option: {day_total} emails = " + " + ".join(f"{v} {t.split(':')[0].lower()}" for t, v, _ in kinds) + ".",
         "options": [
            {"code": "DS1", "title": "A morning card in the app", "desc": "At 08:00 a card on the main screen with yesterday's counts and the ones still waiting.",
             "desk": win("Chat", '<div class="card"><b>Attune support · yesterday</b>' + counts + '</div>'), "phone": phone(SUP + '<div class="card"><b>Yesterday</b>' + counts + '</div>')},
            {"code": "DS2", "title": "An email to you", "desc": "One email to your own address each morning. This is a send, so it needs your one-time OK and goes only to you.",
             "desk": win("Chat", '<div class="card"><span class="gd">To: you · Subject: Attune support, 9 Dec</span>' + counts + '</div>'), "phone": phone('<div class="card"><b>Gmail</b><span>Attune support, 9 Dec: 40 emails, 11 need you</span></div>', "Gmail")},
            {"code": "DS3", "title": "Inside the morning brief", "rec": True, "desc": "A short section of the morning brief you already get (tasks, emails, crane bookings, Attune reports): counts + “11 need you” with Open.",
             "desk": win("Chat", '<div class="card"><b>Morning brief · Wed 9 Dec</b><span>☐ 3 tasks today · 2 crane bookings</span><b>Attune support</b><span>40 emails · 11 need you · 14 answered · 11 drafts · 4 no reply</span><span class="btn">Open the 11</span></div>'),
             "phone": phone('<div class="card"><b>Morning brief</b><span>Attune: 40 emails · 11 need you</span><span class="btn">Open</span></div>')},
         ]},
    ],
    "research": f'''<details class="rs"><summary>How it decides (notes)</summary>
<p class="gd">1. <b>Code first</b> (helper Task 36, <span class="mono">app/sidecar/support/rules.py</span>): money (refund, charge, price, card, subscription), privacy (delete my data, export, password, login), the account, or an angry writer → <b>always you</b>, before any AI answer. It leans to safety: an extra email for you is better than a missed money email.</p>
<p class="gd">2. <b>Approved match?</b> Only an exact match to an answer you approved is answered (with AS1–AS3 deciding if it asks). 3. <b>Otherwise a draft</b> for you. 4. <b>Hard</b> (the AI isn't sure) → you, with “Ask Claude” to get a second opinion.</p>
<p class="gd"><b>Gmail access</b> (from the Connections page): read with <span class="mono">gmail.readonly</span>; <span class="mono">gmail.send</span> only when sending is allowed, as a separate OK. Emails stay on the laptop; the AI that reads them runs on the laptop.</p>
<div class="tw"><table class="m"><tr><th>Kind</th><th class="n">Today</th></tr>{"".join(f'<tr><td>{E(t)}</td><td class="n">{v}</td></tr>' for t, v, _ in kinds)}<tr><td><b>Total</b></td><td class="n"><b>{day_total}</b></td></tr></table></div></details>''',
    "sample": f"Example day: 14 + 11 + 9 + 2 + 4 = {day_total} emails; always-you 4 money + 2 privacy + 2 account + 1 angry = 9; needs you = 9 + 2 hard = 11 (worked out by the page builder). Made-up users; nothing is sent from this page.",
})
assert 9 + 2 == 11
