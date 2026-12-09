# Content of the six Phase 5/6 options pages; read by _phase56_build.py (which defines win, phone, E, SPECS).
# Every total below is worked out here from its parts, so the pages' numbers always add up.

# ======================================================================================= Task 37: personal agent
conv_ar = [("me", "عندنا ونش ١٠٠ طن فاضي من ١٧ لـ ٢٢ ديسمبر؟"),
           ("ai", "أيوه، الـ Terex AC 100 فاضي من ١٧ لـ ٢٢ ديسمبر (٦ أيام). محجوز بعدها من ٢٣ لمشروع السخنة."),
           ("me", "احجزه لدلتا ستيل وابعتلهم عرض السعر"),
           ("ai", "هحجزه مبدئياً ١٧–٢٢ ديسمبر لدلتا ستيل. عرض السعر جاهز (٦ أيام × ٤٥٬٠٠٠ = ٢٧٠٬٠٠٠ جنيه + ١٤٪ ضريبة = ٣٠٧٬٨٠٠ جنيه). أبعته؟")]
assert 6 * 45000 == 270000 and 270000 * 114 // 100 == 307800


def chat(lines, ask=None):
    out = "".join(f'<div class="bub {w} ar" dir="rtl">{t}</div>' for w, t in lines)
    if ask:
        out += f'<div class="card ask"><b>{ask}</b><div class="btns"><span class="btn">Yes, send</span><span class="btn g">No</span></div></div>'
    return out


tg = '<div class="row" style="background:#2aabee;color:#fff;border-radius:10px;padding:4px 10px"><b>Super App bot</b><span>Telegram</span></div>'
wa = '<div class="row" style="background:#128c7e;color:#fff;border-radius:10px;padding:4px 10px"><b>Super App (business number)</b><span>WhatsApp</span></div>'
own = '<div class="row" style="background:var(--side);color:#f3d27a;border-radius:10px;padding:4px 10px"><b>Super App</b><span>direct to your laptop 🔒</span></div>'
desk_agent = win("Chat", '<div class="card"><div class="row"><b>Personal agent</b><span class="chip">on · laptop awake</span></div>'
                 '<div class="row"><span>Today: 7 questions answered, 1 waiting for you</span><span class="btn g">Open the list</span></div></div>'
                 + chat(conv_ar[:2]))
SPECS.append({
    "file": "personal_agent_options.html", "key": "personal_agent_picks",
    "title": "Personal agent: options", "idea": "a helper you message from the phone like a person, which asks before acting",
    "search": "Options page for an always-on personal AI agent you message from your phone: which channel (Telegram bot, WhatsApp Business, the app's own phone app), what it may do alone, and how it asks before acting. Mock-ups of desktop and phone chats about a crane booking.",
    "h1": "Your personal agent on the phone",
    "lead": "FULL_PLAN §8: an agent that is always on, remembers you, works in the background and answers you on the phone. Three choices: <b>C</b> where you talk to it, <b>D</b> what it may do alone, <b>K</b> how it asks before acting. Tick any, add notes, press Copy.",
    "hint": "Tick one C, one D and one K (or more), add notes, then press Copy.",
    "facts": [("3 questions", "channel · what it does alone · how it asks"), ("Nothing is sent", "by itself, on every option (asks first)"), ("Example", "Terex AC 100, 17–22 Dec, 307,800 EGP")],
    "sections": [
        {"h2": "C · Where you talk to it", "guide": "Each answer comes from your laptop's models. The difference is which company's servers carry the messages.",
         "options": [
            {"code": "C1", "title": "A Telegram bot", "desc": "You chat with your own bot in Telegram. Free. The laptop asks Telegram for new messages (no public address needed). <b>Privacy:</b> bot chats pass through Telegram's servers and are not end-to-end encrypted.",
             "nums": [("0 EGP", "a month", "good"), ("Telegram", "can read the messages", "bad")], "desk": desk_agent, "phone": phone(tg + chat(conv_ar, "Send the quote to Delta Steel?"), "Telegram")},
            {"code": "C2", "title": "WhatsApp Business", "desc": "The agent has its own business number on Meta's WhatsApp Business Platform. Needs a Meta business account and a number not used in normal WhatsApp. <b>Costs:</b> Meta charges per message it starts (templates); replies within 24 h of your message are free. <b>Privacy:</b> messages are handled on Meta's servers. Receiving needs a public web address, which the laptop doesn't have, so it needs a small relay first.",
             "nums": [("per message", "Meta's price for messages it starts", "bad"), ("relay", "needed to receive", "bad")], "desk": desk_agent, "phone": phone(wa + chat(conv_ar, "Send the quote to Delta Steel?"), "WhatsApp")},
            {"code": "C3", "title": "The Super App's own phone app only", "rec": True, "desc": "You talk to it in the phone app you already paired by QR. Messages go straight to your laptop, encrypted end to end (the link built in Phase 3). No outside account, no company in the middle, works away from home. Notifications come from the app.",
             "nums": [("0 EGP", "a month", "good"), ("nobody", "in the middle", "good"), ("0", "new accounts", "good")], "desk": desk_agent, "phone": phone(own + chat(conv_ar, "Send the quote to Delta Steel?"))},
            {"code": "C4", "title": "Several: the phone app first, Telegram as a spare", "desc": "C3 every day; C1 only if you turn it on (for example on a phone without the app). Each channel has its own switch in Settings → Personal agent.",
             "desk": win("Settings", '<div class="card"><b>Settings → Personal agent</b><div class="row"><span>Super App phone app</span><span class="chip">on</span></div><div class="row"><span>Telegram bot (messages pass through Telegram)</span><span class="btn g">Turn on…</span></div><div class="row"><span>WhatsApp Business</span><span class="chip">not set up</span></div></div>'),
             "phone": phone(own + chat(conv_ar[:2]))},
         ]},
        {"h2": "D · What it may do alone", "guide": "Whatever you pick: send, pay, delete and install always ask (the safety gate already built and tested: 10,000 + 10,000 cases, 0 wrong).",
         "options": [
            {"code": "D1", "title": "Nothing alone", "desc": "Every answer that uses your data waits for you to open it on the laptop.", "desk": win("Chat", chat([("ai", "عندك ٣ أسئلة مستنية من الموبايل.")])), "phone": phone(own + '<div class="card">Waiting for you on the laptop</div>')},
            {"code": "D2", "title": "Answers from your data, read only", "rec": True, "desc": "It may read your calendar, bookings, libraries and files to answer you, and say where each answer came from. It changes nothing; anything that would change or send asks first.",
             "nums": [("read", "only", "good"), ("with sources", "📖 opens the booking", "good")], "desk": desk_agent, "phone": phone(own + chat(conv_ar[:2]) + '<span class="chip">📖 Bookings · AC 100</span>')},
            {"code": "D3", "title": "Small tasks you list", "desc": "D2, plus a short list you write once, for example: “make a draft quote”, “add a reminder”, “add an RFQ to the board”. Anything not on the list asks.",
             "desk": win("Settings", '<div class="card"><b>It may do alone</b><div class="row"><span>✓ Draft quotes (not send)</span></div><div class="row"><span>✓ Add reminders</span></div><div class="row"><span>✓ Add RFQs to the board</span></div><span class="btn g">+ Add a task</span></div>'),
             "phone": phone(own + chat(conv_ar[:3]) + '<div class="card">✓ Draft quote made (not sent)</div>')},
         ]},
        {"h2": "K · How it asks before acting", "guide": "One yes is for one exact action, used once (the same rule as sending email).",
         "options": [
            {"code": "K1", "title": "Yes / No buttons in the chat", "rec": True, "desc": "The exact action with its numbers, then two buttons. Answer from the phone or the laptop.", "desk": win("Chat", chat(conv_ar[2:], "Send the quote to Delta Steel? 307,800 EGP")), "phone": phone(own + chat(conv_ar[3:], "Send the quote to Delta Steel?"))},
            {"code": "K2", "title": "Only on the laptop", "desc": "The phone says “waiting for you on the laptop”; you approve there, with the full card in front of you.", "desk": win("Chat", '<div class="card ask"><b>From your phone: send the quote to Delta Steel?</b><span>Q-2026-0147 · 307,800 EGP · samir@deltasteel.example</span><div class="btns"><span class="btn">Send</span><span class="btn g">No</span></div></div>'), "phone": phone(own + '<div class="card">Waiting for you on the laptop</div>')},
            {"code": "K3", "title": "A list to approve once a day", "desc": "Actions wait in a list; every evening at 20:00 you approve or refuse them together. Slower, but fewer interruptions.", "desk": win("Chat", '<div class="card"><b>To approve today (3)</b><div class="row"><span>Send quote Q-2026-0147</span><span class="btn">Yes</span></div><div class="row"><span>Book AC 100, 17–22 Dec</span><span class="btn">Yes</span></div><div class="row"><span>Reply to Nile Cement</span><span class="btn g">No</span></div></div>'), "phone": phone(own + '<div class="card"><b>3 waiting · 20:00</b></div>')},
         ]},
    ],
    "research": '''<details class="rs"><summary>Research notes (checked 2026-12-09; re-check before building)</summary><div class="tw"><table class="m"><tr><th>Channel</th><th>What it needs</th><th>Costs</th><th>Who can read the messages</th></tr>
<tr><td>Telegram Bot API</td><td>A bot token from Telegram's @BotFather; the laptop polls for messages (no public address)</td><td>Free</td><td>Telegram's servers (bot chats are not end-to-end encrypted)</td></tr>
<tr><td>WhatsApp Business Platform (Cloud API)</td><td>Meta business account, a phone number not on the normal WhatsApp app, a public web address (webhook) to receive</td><td>Meta charges per message the business starts (templates); replies in the 24-hour window are free</td><td>Meta's servers handle the messages</td></tr>
<tr><td>Super App phone app</td><td>Already built: QR pairing + encrypted link (iroh, MIT/Apache)</td><td>Free</td><td>Only your phone and your laptop (a relay, if used, sees only encrypted bytes)</td></tr></table></div>
<p class="gd">When the laptop is off or asleep, messages wait on the phone and go when it is back (the same waiting list as the phone app, U7).</p></details>''',
    "sample": "The example is your crane booking: 6 days × 45,000 EGP = 270,000 EGP; + 14 % VAT = 307,800 EGP (worked out by the page builder). Prices are an example.",
})

# ======================================================================================= Task 39: PC control
photos = [("IMG_2041.jpg", "2026-12-01 08:14", 3.2), ("IMG_2042.jpg", "2026-12-01 08:15", 3.4), ("IMG_2043.jpg", "2026-12-01 09:02", 2.9),
          ("IMG_2047.jpg", "2026-12-02 10:31", 3.1), ("IMG_2048.jpg", "2026-12-02 10:33", 3.3), ("IMG_2050.jpg", "2026-12-02 14:20", 3.0),
          ("IMG_2055.jpg", "2026-12-03 07:45", 3.6), ("IMG_2056.jpg", "2026-12-03 07:46", 3.5), ("IMG_2060.jpg", "2026-12-04 11:10", 3.2),
          ("IMG_2061.jpg", "2026-12-04 11:12", 3.1), ("IMG_2066.jpg", "2026-12-05 16:05", 3.4), ("IMG_2067.jpg", "2026-12-05 16:06", 2.7)]
total_mb = round(sum(p[2] for p in photos), 1)
renames = []
seen = {}
for name, when, mb in photos:
    day = when[:10]
    seen[day] = seen.get(day, 0) + 1
    renames.append((name, f"{day} Sokhna {seen[day]:02d}.jpg", mb))
plan_rows = "".join(f'<tr><td class="mono">{a}</td><td class="mono add">{b}</td><td class="n">{mb:.1f} MB</td></tr>' for a, b, mb in renames[:5])
plan_tbl = f'<div class="card"><div class="row"><b>Plan: rename 12 site photos by date</b><span class="chip">nothing done yet</span></div><div class="tw"><table class="m"><tr><th>Now</th><th>New name</th><th>Size</th></tr>{plan_rows}<tr><td colspan="3">… 7 more · {len(photos)} photos · {total_mb} MB · nothing deleted</td></tr></table></div><div class="btns"><span class="btn">Do it</span><span class="btn g">Change</span><span class="btn g">Cancel</span></div></div>'
stopbar = '<div class="row" style="background:var(--coral2);border:1px solid var(--coral);border-radius:10px;padding:5px 10px"><b>PC control running · step 4 of 12</b><span class="btn r">■ Stop (Ctrl+Alt+Backspace)</span></div>'
SPECS.append({
    "file": "pc_control_options.html", "key": "pc_control_picks",
    "title": "PC control: options", "idea": "an assistant with its hands on your PC, on a short leash, with a big red stop",
    "search": "Options page for letting a desktop AI app control the Windows PC: what it may control, how you watch it work, the emergency stop key, and how allowed folders are chosen. Mock-ups show renaming 12 site photos by date with the plan shown first.",
    "h1": "Letting the app work on your PC",
    "lead": "FULL_PLAN §7 and §12: least privilege, allowed apps and folders only, read-only by default, an <b>emergency stop</b>, and it always asks before delete, send, pay, install or system settings. Four choices: <b>M</b> what it may control, <b>W</b> how you watch, <b>S</b> the stop, <b>F</b> how allowed folders are chosen.",
    "hint": "Tick one M, W, S and F (or more), add notes, then press Copy.",
    "facts": [("Example", f"rename {len(photos)} site photos by date ({total_mb} MB)"), ("Already built", "the safety gate: Allow / Ask / Refuse, 0 wrong in 20,000 cases"), ("Never", "passwords, payments, Windows' admin prompts")],
    "sections": [
        {"h2": "M · What it may control", "guide": "Commands and files first (reliable); clicking on the screen only where there is no other way.",
         "options": [
            {"code": "M1", "title": "Nothing until you ask, each time", "desc": "PC control is off. When a job needs it, the chat asks “Allow PC control for this job?” and it ends with the job.", "desk": win("Chat", '<div class="card ask"><b>This job needs PC control: rename 12 files in D:\\Cranes\\Sokhna</b><div class="btns"><span class="btn">Allow for this job</span><span class="btn g">No</span></div></div>')},
            {"code": "M2", "title": "Only the apps and folders you list", "rec": True, "desc": "You list them once (for example Excel, File Explorer, D:\\Cranes). Anything else is refused, not asked. Changes still ask, with the plan first.", "nums": [("3", "apps listed", "good"), ("2", "folders listed", "good")],
             "desk": win("Settings", '<div class="card"><b>Settings → PC control</b><div class="row"><span>Apps: Excel · File Explorer · Notepad</span><span class="btn g">Change</span></div><div class="row"><span>Folders: D:\\Cranes · Documents\\Super App</span><span class="btn g">Change</span></div><div class="row"><span>Everything else</span><span class="chip">refused</span></div></div>')},
            {"code": "M3", "title": "Everything, with asks", "desc": "Any app or folder, but every change asks first. More useful, more risk: one wrong “Yes” reaches anywhere on the PC.", "nums": [("any", "app", "bad")], "desk": win("Chat", '<div class="card ask"><b>Open “Control Panel” and change the power plan?</b><span>System settings · asks every time</span><div class="btns"><span class="btn">Yes</span><span class="btn g">No</span></div></div>')},
         ]},
        {"h2": "W · How you watch it work", "guide": "Every option keeps a full action log (“What happened”) with undo where possible.",
         "options": [
            {"code": "W1", "title": "Live view", "desc": "A small window shows the screen it is working on, with the mouse it moves.", "desk": win("Chat", stopbar + '<div class="card" style="min-height:90px;background:repeating-linear-gradient(45deg,var(--soft),var(--soft) 8px,transparent 8px,transparent 16px)"><b>Live: File Explorer · D:\\Cranes\\Sokhna</b></div>')},
            {"code": "W2", "title": "The plan first, then a ticking step list", "rec": True, "desc": "Before anything: the whole plan (every rename, with sizes). After “Do it”: each step ticks ✓ as it is done, with Stop always visible.", "desk": win("Chat", plan_tbl), "phone": phone('<div class="card"><b>PC control · 4 of 12 done</b><span>✓ IMG_2041.jpg → 2026-12-01 Sokhna 01.jpg</span><span class="btn r">■ Stop</span></div>')},
            {"code": "W3", "title": "A report at the end", "desc": "It works quietly and gives a report: what it did, what it skipped, and Undo.", "desk": win("Chat", f'<div class="card"><b>Done: {len(photos)} photos renamed ({total_mb} MB)</b><span>0 skipped · nothing deleted</span><div class="btns"><span class="btn g">Undo all</span><span class="btn g">Show list</span></div></div>')},
         ]},
        {"h2": "S · The emergency stop", "guide": "Stopping ends the job at once and keeps the log; finished steps can be undone.",
         "options": [
            {"code": "S1", "title": "A key: Ctrl + Alt + Backspace", "desc": "Works from any program. Free on Windows (Ctrl+Alt+Space is your ask box).", "desk": win("Chat", stopbar)},
            {"code": "S2", "title": "A red Stop button always on top", "desc": "A small floating button at the top of the screen while it works.", "desk": win("Files", '<div style="align-self:center" class="btn r">■ Stop PC control</div>')},
            {"code": "S3", "title": "All three: the key, the button, and the mouse in a corner", "rec": True, "desc": "Any one stops it: the key, the button, or pushing the mouse hard into the top-left corner (the method many automation tools use).", "desk": win("Chat", stopbar + '<span class="chip">or move the mouse to the top-left corner</span>')},
         ]},
        {"h2": "F · How the allowed folders are chosen", "guide": "Folders inside allowed ones are allowed; “..” tricks and look-alike names (D:\\Cranes2) are refused (tested).",
         "options": [
            {"code": "F1", "title": "You pick them in Settings", "desc": "Windows' own folder picker; the list is shown on the PC control page.", "desk": win("Settings", '<div class="card"><b>Allowed folders</b><div class="row"><span>D:\\Cranes</span><span class="btn g">Remove</span></div><span class="btn g">+ Add a folder…</span></div>')},
            {"code": "F2", "title": "Asked the first time a job needs a folder", "rec": True, "desc": "“This job needs D:\\Cranes\\Sokhna. Allow this folder: just this time / always?” Then it is on the Settings list too.", "desk": win("Chat", '<div class="card ask"><b>Allow the folder D:\\Cranes\\Sokhna?</b><div class="btns"><span class="btn">Always</span><span class="btn g">Just this time</span><span class="btn g">No</span></div></div>')},
            {"code": "F3", "title": "Only the Super App folder", "desc": "Only Documents\\Super App, nothing else. Safest, but you must copy files there first.", "desk": win("Files", '<div class="card"><b>Documents\\Super App</b><span>Only this folder can be changed</span></div>')},
         ]},
    ],
    "research": '''<details class="rs"><summary>Research notes: ways to control Windows (licences checked 2026-12-09)</summary><div class="tw"><table class="m"><tr><th>Way</th><th>Licence</th><th>Good for</th><th>Risk</th></tr>
<tr><td>Commands and files (PowerShell, file moves)</td><td>Part of Windows</td><td>Renames, moves, folders: exact and undoable</td><td>Low: plan shown first</td></tr>
<tr><td>Windows UI Automation (reads buttons and fields by name)</td><td>Part of Windows; Rust bindings by Microsoft (MIT/Apache-2.0)</td><td>Pressing a named button, reading a field; knows which fields are passwords (refused)</td><td>Medium: apps change their screens</td></tr>
<tr><td>Office scripting (COM: Excel, Word)</td><td>Part of Office/Windows</td><td>Filling a sheet, saving as PDF</td><td>Low–medium</td></tr>
<tr><td>Keyboard and mouse (SendInput; enigo crate, MIT)</td><td>Windows / MIT</td><td>Last resort for apps with no other way</td><td>High: a click in the wrong place. Windows' admin prompts can't be clicked by programs (good: they stay yours)</td></tr></table></div>
<p class="gd">Not used: libraries under GPL/LGPL (e.g. pynput is LGPL). The rules (allowed, ask, refuse, stop) are already built: <span class="mono">action_gate.rs</span>.</p></details>''',
    "sample": f"The example: {len(photos)} photos from the Sokhna site, {total_mb} MB in all (sum of the 12 sizes, worked out by the page builder), renamed to the day they were taken.",
})

# ======================================================================================= Task 40: self-improving app
diff = '<div class="card mono"><span class="del">- columns: ["Crane", "Days", "Rate", "Total"]</span><span class="add">+ columns: ["Crane", "Days", "Rate", "VAT 14 %", "Total"]</span></div>'
proof = '<div class="row"><span class="chip">✓ 297 / 297 tests</span><span class="chip">✓ its new test: VAT on 270,000 = 37,800</span><span class="chip">✓ safe copy</span></div>'
assert 270000 * 14 // 100 == 37800
SPECS.append({
    "file": "self_improve_options.html", "key": "self_improve_picks",
    "title": "Self-improving app: options", "idea": "a workshop where the app repairs its own copy, and you sign off each change",
    "search": "Options page for a desktop app that can change itself when asked: what it may change (nothing, its skills and templates, small screen fixes, code), how each change is proven with tests, and one-button rollback. Mock-ups of a change preview with a code difference and test results.",
    "h1": "When you ask the app to change itself",
    "lead": "FULL_PLAN §6: you say “show VAT in the quotes table”; the app changes its own copy, runs every test plus a new one, shows you the change, and only then uses it. <b>Undo is one button</b> (every change is saved, like Git). Three choices: <b>SI</b> what it may change, <b>P</b> how a change is proven, <b>U</b> how you undo it.",
    "hint": "Tick one SI, one P and one U (or more), add notes, then press Copy.",
    "facts": [("Example", "add a VAT 14 % column to quotes"), ("Never changed by it", "money checks, file safety, the safety gate, keys, updates"), ("Plainly", "a local model can write wrong code; tests catch most, not all")],
    "sections": [
        {"h2": "SI · What it may change", "guide": "Locked whatever you pick: the money and maths checkers, file safety, the Allow/Ask/Refuse gate, signing and keys, the updater, and these rules themselves.",
         "options": [
            {"code": "SI1", "title": "Nothing", "desc": "It writes the change as a prompt for Claude (as “Ask Claude” does today); you decide what to do with it.", "desk": win("Chat", '<div class="card"><b>I can\'t change myself. Here is a prompt for Claude:</b><span class="mono">Add a “VAT 14 %” column to the quotes table…</span><span class="btn g">Copy prompt</span></div>')},
            {"code": "SI2", "title": "Its own skills, templates and settings", "rec": True, "desc": "It may change skill files, quote and invoice templates, and settings, never code. Small risk: these are checked files, not programs. Good for “use our new logo on quotes”.", "nums": [("no code", "changed", "good")],
             "desk": win("Chat", '<div class="card"><b>Change: quote template “Adrighem & Aldibiki”</b><span>VAT 14 % row added under the subtotal</span>' + proof.replace("297 / 297 tests", "template check") + '<div class="btns"><span class="btn">Use it</span><span class="btn g">Discard</span></div></div>')},
            {"code": "SI3", "title": "SI2 + small screen fixes", "desc": "Also words, colours and layout of a screen (not what the screen calculates). Each fix is made in a safe copy and shown as before/after pictures.", "desk": win("Chat", '<div class="card"><b>Before → after</b><div class="row"><span class="chip">Quotes table: 4 columns</span><span>→</span><span class="chip">5 columns (VAT)</span></div>' + proof + '</div>')},
            {"code": "SI4", "title": "SI3 + code, with your OK each time", "desc": "It may change program code in a safe copy. Every change: all tests + its own new test, the difference shown, your OK. Bigger changes are better done by Claude until local models are stronger.", "nums": [("higher", "risk", "bad")],
             "desk": win("Chat", diff + proof + '<div class="btns"><span class="btn">Use this change</span><span class="btn g">Discard</span></div>'), "phone": phone('<div class="card ask"><b>Change ready: VAT column</b><span>✓ 297 / 297 tests</span><span>Approve on the laptop</span></div>')},
         ]},
        {"h2": "P · How a change is proven", "guide": "A failing test means the change is thrown away and you are told why.",
         "options": [
            {"code": "P1", "title": "All tests + its own new test", "rec": True, "desc": "Every existing test must still pass, and the change brings a test that would fail without it (for the example: VAT on 270,000 = 37,800).", "desk": win("Chat", proof)},
            {"code": "P2", "title": "P1 + you try it first", "desc": "After the tests, the changed copy opens beside the real app for you to try; only “Use it” switches.", "desk": win("Chat", proof + '<div class="btns"><span class="btn g">Try the changed copy</span><span class="btn">Use it</span></div>')},
         ]},
        {"h2": "U · How you undo it", "guide": "Undo never loses your data (quotes, chats, files): only the app's own change goes back.",
         "options": [
            {"code": "U1", "title": "One button: back to before", "rec": True, "desc": "Settings → Changes lists each change with its date; “Undo” puts the app back as it was before it.", "desk": win("Settings", '<div class="card"><b>Changes the app made to itself</b><div class="row"><span>9 Dec · VAT column on quotes</span><span class="btn g">Undo</span></div><div class="row"><span>8 Dec · New logo on invoices</span><span class="btn g">Undo</span></div></div>')},
            {"code": "U2", "title": "U1 + automatic undo if something breaks", "desc": "If the app fails to start or a test fails after a change, it goes back by itself and tells you.", "desk": win("Chat", '<div class="card warn"><b>The last change broke the PDF screen: undone automatically</b><span>9 Dec · VAT column · back to 8 Dec</span></div>')},
         ]},
    ],
    "research": '''<details class="rs"><summary>Plainly: what is risky</summary><ul class="gd">
<li>A local model can write code that passes the tests and is still wrong where no test looks. That is why code changes (SI4) are the last step, and why money, files and safety parts are locked.</li>
<li>A change could try to weaken a safety rule. The rules are locked files; a change that touches them is refused before any test runs.</li>
<li>Changes are made in a separate copy; the running app is never edited while you use it.</li>
<li>Undo is a saved version of the app's own files (like Git): your quotes, chats and files are separate and are not touched.</li></ul></details>''',
    "sample": "The example: a VAT 14 % column on quotes; VAT on 270,000 EGP = 37,800 EGP (worked out by the page builder). Test count 297 is today's desktop test count.",
})

# ======================================================================================= Task 41: folder organizer
groups = [("PDFs", 14, 52.6), ("Images", 22, 88.0), ("Documents", 7, 3.5), ("Spreadsheets", 6, 1.8), ("Videos", 3, 412.0),
          ("Archives", 4, 96.4), ("Installers", 2, 245.0), ("Other", 2, 0.7)]
n_files = sum(g[1] for g in groups)
mb = round(sum(g[2] for g in groups), 1)
assert n_files == 60
tree_after = "".join(f'<div class="row"><span>📁 {g}</span><span>{n} files · {s:.1f} MB</span></div>' for g, n, s in groups)
moves = [("Quote Q-2026-0147.pdf", "PDFs"), ("IMG_2041.jpg", "Images"), ("عرض سعر ونش 350 طن.docx", "Documents"), ("rates.xlsx", "Spreadsheets"), ("site video.mp4", "Videos")]
move_rows = "".join(f'<tr><td class="mono">{a}</td><td>→ {b}\\</td></tr>' for a, b in moves)
by_project = [("Sokhna site", 19, 301.2), ("Delta Steel", 11, 40.3), ("Nile Cement", 8, 22.5), ("Not sure (left in place)", 22, 536.0)]
assert sum(x[1] for x in by_project) == 60 and round(sum(x[2] for x in by_project), 1) == mb
SPECS.append({
    "file": "organizer_options.html", "key": "organizer_picks",
    "title": "Folder organizer: options", "idea": "a tidy-up crew that shows the plan on paper first and never throws anything away",
    "search": "Options page for a folder organizer that sorts a messy Downloads folder by type, date, project or your own rules, shows the plan first, never deletes and can undo. Mock-ups show 60 files and their sizes before and after.",
    "h1": "Tidying a messy folder",
    "lead": f"FULL_PLAN §8: shows the plan first, keeps an undo log, <b>never deletes</b>. The engine is already built and tested (plan → apply → undo: 10,000 folders, 0 files lost). Three choices: <b>O</b> how files are sorted, <b>V</b> how the plan is shown, <b>U</b> how you undo. Example: your Downloads folder, {n_files} files, {mb} MB.",
    "hint": "Tick one O, one V and one U (or more), add notes, then press Copy.",
    "facts": [("Example", f"Downloads: {n_files} files, {mb:,.1f} MB"), ("Never", "deletes or overwrites (“name (2).pdf”)"), ("Skipped and said", "files open in another program, links")],
    "sections": [
        {"h2": "O · How the files are sorted", "guide": "Only the files directly in the folder are moved, into new folders inside it.",
         "options": [
            {"code": "O1", "title": "By type", "rec": True, "desc": "PDFs, Images, Documents, Spreadsheets, Videos, Archives, Installers, Other.", "nums": [(str(n), g, "") for g, n, s in groups[:4]], "desk": win("Files", f'<div class="card"><b>Downloads after: {n_files} files in {len(groups)} folders</b>{tree_after}</div>')},
            {"code": "O2", "title": "By date", "desc": "Year → month of each file (2026 → 12 …).", "desk": win("Files", '<div class="card"><b>Downloads after</b><div class="row"><span>📁 2026 › 12</span><span>31 files</span></div><div class="row"><span>📁 2026 › 11</span><span>18 files</span></div><div class="row"><span>📁 2026 › 10</span><span>11 files</span></div></div>')},
            {"code": "O3", "title": "By project, crane or site", "desc": "The AI reads names (and the first page of PDFs) to group by project; anything it isn't sure of stays where it is.", "nums": [(str(n), p, "") for p, n, s in by_project],
             "desk": win("Files", '<div class="card"><b>Downloads after</b>' + "".join(f'<div class="row"><span>📁 {p}</span><span>{n} files · {s:.1f} MB</span></div>' for p, n, s in by_project) + '</div>')},
            {"code": "O4", "title": "Your own rules", "desc": "“Names with quote or عرض سعر → Quotes; ونش, AC100 → Cranes; else leave”. Saved and used again.", "desk": win("Settings", '<div class="card"><b>My sorting rules</b><div class="row"><span>quote · عرض سعر</span><span>→ Quotes</span></div><div class="row"><span>ونش · AC100 · site</span><span>→ Cranes</span></div><div class="row"><span>everything else</span><span>→ leave</span></div></div>')},
         ]},
        {"h2": "V · How the plan is shown", "guide": "Nothing moves until you press “Do it”.",
         "options": [
            {"code": "V1", "title": "Folders before → after", "rec": True, "desc": "The folder as it is, and as it will be, side by side, with counts and sizes.", "desk": win("Files", f'<div class="row" style="align-items:start"><div class="card" style="flex:1"><b>Now</b><span>📁 Downloads · {n_files} files · {mb:,.1f} MB</span></div><div class="card" style="flex:2"><b>After</b>{tree_after}</div></div><div class="btns"><span class="btn">Do it</span><span class="btn g">Cancel</span></div>'),
             "phone": phone(f'<div class="card"><b>Plan for Downloads</b><span>{n_files} files → {len(groups)} folders</span><span>Approve on the laptop</span></div>')},
            {"code": "V2", "title": "A list of every move", "desc": "One line per file: name → folder. Untick any line to leave that file.", "desk": win("Files", f'<div class="card"><b>{n_files} moves</b><div class="tw"><table class="m">{move_rows}<tr><td colspan="2">… 55 more</td></tr></table></div><div class="btns"><span class="btn">Do it</span></div></div>')},
         ]},
        {"h2": "U · How you undo it", "guide": "Undo checks each file is the same as before (SHA-256) and never overwrites a file you saved meanwhile.",
         "options": [
            {"code": "U1", "title": "One button: Undo all", "rec": True, "desc": "Every file goes back where it was; the folders it made are removed if empty.", "desk": win("Files", f'<div class="card"><b>Organized Downloads · 9 Dec 10:32</b><span>{n_files} moved · 0 skipped</span><span class="btn g">Undo all</span></div>')},
            {"code": "U2", "title": "Undo per file too", "desc": "Undo all, or open the list and put back single files.", "desk": win("Files", '<div class="card"><div class="row"><span class="mono">Quote Q-2026-0147.pdf</span><span class="btn g">Put back</span></div><div class="row"><span class="mono">IMG_2041.jpg</span><span class="btn g">Put back</span></div><span class="btn g">Undo all</span></div>')},
         ]},
    ],
    "sample": f"The example folder: {' + '.join(str(n) for _, n, _ in groups)} = {n_files} files; {' + '.join(f'{s:.1f}' for _, _, s in groups)} = {mb:,.1f} MB (worked out by the page builder; the by-project numbers add up to the same).",
})

# ======================================================================================= Task 43: extras menu
EXTRAS = [
    ("X1", "Sign documents", "Draw your signature once, place it on a PDF, and a tamper seal says “changed after signing, page 3”.", "Engine built (seal + trail, 20,000 PDFs 0 wrong). Screen: 2–3 days.", "Nothing new: the PDF app already places pictures", True,
     '<div class="card"><b>Hire agreement.pdf · signed by Ali, 9 Dec</b><span class="chip">✓ unchanged since signing</span></div>'),
    ("X2", "Flashcards + Turkish practice", "Cards that come back just before you forget (like Anki); make them from a CSV or a library page.", "Engine built (FSRS, 20,000 study days 0 wrong). Screen: 3–4 days; Turkish speaking practice later.", "py-fsrs (MIT), already kept", False,
     '<div class="card"><b>Turkish · 24 due today</b><span>vinç → crane</span><div class="btns"><span class="btn g">Again</span><span class="btn g">Hard</span><span class="btn">Good</span><span class="btn g">Easy</span></div></div>'),
    ("X3", "Kitchen builder", "Units with real sizes → an exact cutting list and Excel; 3D view and the AI layout come after.", "Cutting list built (20,000 kitchens 0 wrong). Screen with a simple 3D view: 2–3 weeks.", "three.js (MIT) for 3D", False,
     '<div class="card"><b>Kitchen · 9 units</b><span>Board 18 mm: 7.4 m² → 3 sheets · banding 41.2 m</span></div>'),
    ("X4", "Video editing", "Cut, remove silences, subtitles, logo, resize for each platform.", "Licence decision first (see the video page). Then 2–3 weeks.", "A video engine: Windows' own, or FFmpeg (LGPL, your decision)", False,
     '<div class="card"><b>Site video 3:00 → post 0:45</b></div>'),
    ("X5", "Idea inbox + private diary", "Throw in ideas by voice or text; it groups, links and reminds.", "About 1 week.", "Nothing new", False, '<div class="card"><b>Ideas · 12 this week</b></div>'),
    ("X6", "Receipt scanner → Attune", "Photo of a receipt → amount, shop, date → sent to Attune money after you OK it.", "About 1 week (the phone photos and the reader exist).", "Attune link (Phase 3)", False, '<div class="card"><b>Receipt · 1,250 EGP · Spinneys</b><span class="btn">Send to Attune</span></div>'),
    ("X7", "Food assistant", "Suggests by taste and budget, opens Talabat on the restaurant; you order and pay yourself.", "About 1 week.", "Internet; never pays", False, '<div class="card"><b>3 ideas under 400 EGP</b></div>'),
    ("X8", "Screen helper + clipboard magic", "Explain, translate or reply to what is on screen or what you copied.", "About 1 week (the ask box exists).", "Nothing new", False, '<div class="card"><b>Copied text → translate to Arabic</b></div>'),
    ("X9", "Offline voice assistant", "Talk to the app in Egyptian Arabic, it answers by voice.", "2–3 weeks (a voice model to choose and measure).", "A speech-out model (licence to check)", False, '<div class="card"><b>🎙 “فكرني بكرة الساعة ٩”</b></div>'),
]
SPECS.append({
    "file": "extras_menu.html", "key": "extras_menu_picks", "order_box": True,
    "title": "Extras: which comes first", "idea": "a menu card: each dish with what it takes to cook, and you number your order",
    "search": "A menu page of optional modules for a desktop AI app (sign documents, flashcards, kitchen builder, video editing, idea inbox, receipt scanner, food assistant, screen helper, voice assistant), each with a one-line description, honest build time, what it needs, a mini mock-up, and a box to number the order.",
    "h1": "Phase 6 extras: which first?",
    "lead": "One module at a time (FULL_PLAN §13). Tick the ones you want and write <b>1, 2, 3…</b> in the Order box. Each gets its own options page with mock-ups before it is built.",
    "hint": "Tick modules and number them 1, 2, 3…, add notes, then press Copy.",
    "facts": [("3 engines", "already built: signing seal, flashcards, cutting list"), ("Recommended first", "X1 Sign documents: smallest screen, daily work use"), ("Honest", "times are for building + testing, part-time")],
    "sections": [{"h2": "The menu", "guide": "Build times are estimates; each one ends with its tests and a lesson.",
                  "options": [{"code": c, "title": t, "rec": r, "desc": f"{d}<br><b>Time:</b> {tm}<br><b>Needs:</b> {nd}", "desk": win("Chat", m)} for c, t, d, tm, nd, r, m in EXTRAS]}],
    "sample": "Why X1 first: its engine is built and tested, the PDF app already places pictures, and it is useful for hire agreements every week.",
})

# ======================================================================================= Task 47: video editing
clips = [("Crane arrives", 9), ("Outriggers out", 8), ("Lift of the tank", 14), ("Set down", 8), ("Logo + phone", 6)]
post = sum(c[1] for c in clips)
src = 180
silence = 38
assert post == 45
bars = "".join(f'<div style="flex:{s};background:var(--teal2);border:1px solid var(--teal);border-radius:6px;padding:4px;font-size:11px">{n} · {s}s</div>' for n, s in clips)
timeline = f'<div class="card"><b>Site video 3:00 → post 0:{post}</b><div style="display:flex;gap:4px">{bars}</div><div class="row"><span class="chip">Subtitles AR + EN</span><span class="chip">9:16 for reels</span><span class="chip">{silence} s of silence removed</span></div></div>'
steps = '<div class="card"><b>Step 3 of 5 · Subtitles</b><span>Made from the Transcriber (SRT) · Arabic + English</span><div class="btns"><span class="btn g">Back</span><span class="btn">Next: size</span></div></div>'
say = '<div class="bub me">Make a 45-second reel from this site video, with Arabic subtitles and our logo at the end</div><div class="card"><b>Plan: 5 parts, 9 + 8 + 14 + 8 + 6 = 45 s</b><span>9:16 · subtitles AR · logo last 6 s</span><div class="btns"><span class="btn">Make it</span><span class="btn g">Change</span></div></div>'
SPECS.append({
    "file": "video_options.html", "key": "video_picks",
    "title": "Video editing: options", "idea": "an editing bench: first choose the machine (its licence), then how you drive it",
    "search": "Options page for video editing in a desktop AI app: first the engine choice and its licence (FFmpeg under LGPL, Windows' own Media Foundation, the browser engine's WebCodecs), then the layout (timeline, steps, or say what you want). Example: a 3-minute site video cut to a 45-second post.",
    "h1": "Video editing: the engine first, then the look",
    "lead": f"FULL_PLAN §9.3 names FFmpeg, but <b>FFmpeg is LGPL (and GPL with the best H.264 encoder, x264)</b>, which the app's rules don't allow inside it. So first <b>V</b>: which video engine (your decision on the licence). Then <b>L</b>: how you edit. Example: a {src // 60}-minute site video → a {post}-second post.",
    "hint": "Tick one V and one L (or more), add notes, then press Copy.",
    "facts": [("Example", f"{src} s → {post} s ({' + '.join(str(c[1]) for c in clips)})"), ("The rule", "MIT, Apache, BSD only; LGPL needs your decision"), ("Already there", "subtitles from the Transcriber (SRT)")],
    "sections": [
        {"h2": "V · Which video engine", "guide": "All three can cut, join, resize, compress and put subtitles and a logo on; they differ in licence, size and formats.",
         "options": [
            {"code": "V1", "title": "Windows' own video engine + the browser engine", "rec": True, "desc": "Windows 11 has an H.264/AAC encoder (Media Foundation; Microsoft's Rust bindings are MIT/Apache) and the app's web engine (Edge WebView2) can encode video frames (WebCodecs). No new licence, nothing big to ship. Formats: MP4 (H.264 + AAC), the one every platform takes. Can't: rare formats (old AVI codecs, some phone HEVC files may need Windows' HEVC extension).", "nums": [("0 MB", "extra to download", "good"), ("no new licence", "", "good"), ("MP4 only out", "", "")], "desk": win("Chat", timeline), "phone": phone('<div class="card"><b>Reel ready · 0:45 · 9:16</b><span>made on your laptop</span></div>')},
            {"code": "V2", "title": "FFmpeg, LGPL build, as a separate program", "desc": "An LGPL-only FFmpeg (no GPL parts, so no x264) shipped next to the app as its own program. Allowed for selling under LGPL if: it stays a separate, replaceable file, its licence and source offer ship with the app, and the About screen names it. Reads almost every format. <b>Needs your OK</b> to make an exception to the MIT/Apache/BSD rule.", "nums": [("≈ 80–120 MB", "extra", "bad"), ("LGPL", "your decision", "bad"), ("every format", "in", "good")], "desk": win("Settings", '<div class="card warn"><b>About → Open-source licences</b><span>FFmpeg (LGPL-2.1) · separate program · source offer included</span></div>' + timeline)},
            {"code": "V3", "title": "V1 now; FFmpeg only if you download it yourself later", "desc": "The app ships V1. If a file can't be read, it says so and offers a guide to get the official LGPL FFmpeg yourself (the app never ships it). Keeps the rule; you choose case by case.", "desk": win("Chat", '<div class="card warn"><b>This .avi uses an old format Windows can\'t read</b><span>Option: get FFmpeg yourself (LGPL) · guide inside the app</span></div>')},
         ]},
        {"h2": "L · How you edit", "guide": "Every way shows the plan first; your original video is never changed (a new file is made).",
         "options": [
            {"code": "L1", "title": "A timeline", "desc": "Parts on a line you drag and trim, like CapCut.", "desk": win("Chat", timeline)},
            {"code": "L2", "title": "Steps", "desc": "Cut → silences → subtitles → logo/music → size, one screen each.", "desk": win("Chat", steps)},
            {"code": "L3", "title": "Say what you want, then fine-tune on a timeline", "rec": True, "desc": "Type or say it; the AI makes the plan (parts and seconds that add up), you press Make it, then adjust on the L1 timeline if you like.", "desk": win("Chat", say + timeline), "phone": phone('<div class="bub me">45 s reel, Arabic subtitles, logo at the end</div><div class="card"><b>9 + 8 + 14 + 8 + 6 = 45 s</b><span>Making on the laptop…</span></div>')},
         ]},
    ],
    "research": '''<details class="rs"><summary>Licence research (2026-12-09; re-check before building)</summary><div class="tw"><table class="m"><tr><th>Engine</th><th>Licence</th><th>Selling the app with it</th></tr>
<tr><td>FFmpeg (default build)</td><td>LGPL-2.1 or later</td><td>Possible as a separate, replaceable program, with its licence, source offer and credit. Needs Ali's exception to the MIT/Apache/BSD rule.</td></tr>
<tr><td>FFmpeg with x264 / x265</td><td>GPL</td><td>Would put the whole app under the GPL: <b>not usable</b>.</td></tr>
<tr><td>Windows Media Foundation</td><td>Part of Windows (H.264/AAC encoders licensed by Microsoft); bindings MIT/Apache</td><td>Fine.</td></tr>
<tr><td>WebCodecs in Edge WebView2</td><td>Part of Windows/Edge</td><td>Fine. MP4 writing in the page needs a small muxer: mp4-muxer (MIT).</td></tr>
<tr><td>openh264 (Cisco)</td><td>BSD-2</td><td>The code is fine; the free patent cover only applies to Cisco's own downloaded binary.</td></tr></table></div></details>''',
    "sample": f"The example: a {src}-second site video; {silence} s of silence removed; kept parts {' + '.join(str(c[1]) for c in clips)} = {post} s (worked out by the page builder).",
})
