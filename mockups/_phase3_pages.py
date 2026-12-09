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
