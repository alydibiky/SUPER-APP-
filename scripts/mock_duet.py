#!/usr/bin/env python3
"""Builds mockups/duet_options.html (Claude Duet-like assistant, options for Ali)."""
import pathlib, sys
HERE = pathlib.Path(__file__).parent
# the shared look (copied from mockups/learn_options.html)
head = (HERE.parent / "mockups" / "duet_head.html").read_text(encoding="utf-8")
out = pathlib.Path(sys.argv[1])

SIDE = ["Chat", "Needs you", "Files", "Skills", "Settings"]
def laptop(main, on="Needs you", status="Assistant <b>on</b> · watching 4 sources"):
    sd = "".join(f'<span class="{"on" if s == on else ""}">{s}</span>' for s in SIDE)
    return f'<div><p class="cap">Laptop</p><div class="w"><div class="rl"></div><div class="sd">{sd}</div><div class="mn">{main}</div><div class="st">{status}</div></div></div>'
def phone(body):
    return f'<div><p class="cap">Phone</p><div class="ph"><div class="pt"><span>08:02</span><span>Super App</span><span>●●●</span></div><div class="pb">{body}</div></div></div>'
def opt(code, title, desc, lap, ph, rec=False, nums=""):
    r = '<span class=rec>Recommended</span>' if rec else ""
    n = f'<div class="nums">{nums}</div>' if nums else ""
    return (f'<div class="opt"><div class="oh"><label><input type="checkbox" data-c="{code}"> <span class="code">{code}</span> {title}</label>{r}</div>'
            f'<p class="od">{desc}</p>{n}<div class="dv">{lap}{ph}</div>'
            f'<textarea class="note" data-n="{code}" placeholder="Your note on {code} (optional)" aria-label="Note on {code}"></textarea></div>')

# the shared sample (numbers checked below)
NET, VAT = 42500, 42500 * 14 // 100
assert VAT == 5950 and NET + VAT == 48450
INV = "Invoice INV-2026-0212 · Delta Steel Co. · 48,450 EGP (42,500 + VAT 14 % 5,950) · 9 days late (due 2 Dec)"
RFQ = "RFQ from Nile Build: 100 t crawler, 4 days, Sokhna, from 14 Dec"
INS = "LTM 1100 insurance ends 18 Dec (in 7 days)"
def msg(who, what, sugg, btns=("Do it", "Not now", "Stop telling me this"), cls="card ask"):
    b = "".join(f'<span class="btn{"" if i == 0 else " g"}">{x}</span>' for i, x in enumerate(btns))
    return f'<div class="{cls}"><div class="row"><b>{who}</b><span class="chip">{what}</span></div><span>{sugg}</span><div class="btns">{b}</div></div>'

M_RFQ = msg("Nile Build asked for a price", "Gmail", RFQ + ". I drafted the quote from your price list (code checked the sums). Send it?", ("Show the draft", "Not now", "Stop telling me this"))
M_INV = msg("Delta Steel hasn't paid", "Excel folder", INV + ". I wrote a polite reminder email. Send it?", ("Show the email", "Not now", "Stop telling me this"))
M_INS = msg("Insurance ends soon", "Files", INS + ". The policy PDF is in Papers/Insurance. Remind you on Monday?", ("Remind me Monday", "Not now", "Stop telling me this"))

parts = []
parts.append('<h2>DW · How it reaches you first</h2><p class="od">Today the app answers when you ask. Like Claude Duet, it would write <b>first</b> when something needs you.</p>')
parts.append(opt("DW1", "Messages that write first, like a chat", "A “Needs you” thread on the phone and the laptop. Each message: what it noticed, where it saw it, what it already prepared, and one button to go on. You can answer in words or voice too.",
    laptop(M_RFQ + M_INV), phone(M_RFQ + M_INS), rec=True))
parts.append(opt("DW2", "One morning brief, plus urgent ones only", "At 08:00 one message lists everything; during the day it writes only if something can't wait (a client's reply, a payment).",
    laptop('<div class="card"><b>Good morning · Friday 11 Dec</b><span>3 need you · 2 for your information</span><span>1. ' + RFQ + '</span><span>2. ' + INV + '</span><span>3. ' + INS + '</span><span class="gd">FYI: 2 new support messages (answered from approved answers) · OneDrive synced 14 files</span><div class="btns"><span class="btn">Go through them</span></div></div>'),
    phone('<div class="card"><b>Morning · 3 need you</b><span>Nile Build price · Delta Steel late 9 days · insurance 18 Dec</span><span class="btn">Open</span></div>'),
    nums='<span class="num good"><b>5</b>= 3 need you + 2 FYI</span>'))
parts.append(opt("DW3", "A board: Needs you · I'm on it · Done", "Everything it noticed as cards in three columns; it moves a card when it prepared something or when you said Yes.",
    laptop('<div class="two"><div class="card"><b>Needs you · 3</b><span>Nile Build price</span><span>Delta Steel late</span><span>Insurance 18 Dec</span></div><div class="card"><b>I\'m on it · 1</b><span>Sorting 14 new OneDrive files</span><b>Done today · 2</b><span>2 support replies</span></div></div>'),
    phone('<div class="card"><b>Needs you · 3</b><span>Nile Build price</span><span>Delta Steel late</span><span>Insurance 18 Dec</span></div>')))
parts.append(opt("DW4", "Laptop only, a quiet badge", "Nothing on the phone. A number on “Needs you” in the side bar; it never pops up.",
    laptop('<div class="card"><div class="row"><b>Needs you</b><span class="chip">3</span></div><span class="gd">Open to see them</span></div>'),
    phone('<div class="card"><span class="gd">No messages on the phone</span></div>')))

parts.append('<h2>DS · What it may watch (tick all you want)</h2><p class="od">It only reads what you tick here. Nothing leaves the laptop; the AI runs on the laptop.</p>')
parts.append(opt("DS1", "Gmail", "New mails that need an answer: RFQs, a client's question, a payment. Uses the Gmail sign-in the app already has.",
    laptop(M_RFQ, status="Watching <b>Gmail</b>"), phone(M_RFQ)))
parts.append(opt("DS2", "Money in your Excel folder (OneDrive)", "Invoices past their due date and payments that came in, from the Excel files the app already reads.",
    laptop(M_INV, status="Watching <b>Excel folder</b>"), phone(M_INV)))
parts.append(opt("DS3", "Papers and files", "Papers that end soon (insurance, licences, crane inspections) and new files to sort.",
    laptop(M_INS, status="Watching <b>Files</b>"), phone(M_INS)))
parts.append(opt("DS4", "Attune support messages", "New customer messages; it drafts from your approved answers and asks you for new ones.",
    laptop(msg("2 new support messages", "Attune", "1 answered from an approved answer (you said “ask the first 20 times”: this is 14 of 20). 1 is new: I drafted a reply.", ("Show the draft", "Not now", "Stop telling me this")), status="Watching <b>Attune</b>"),
    phone(msg("2 support messages", "Attune", "1 needs your OK.", ("Show", "Not now")))))
parts.append(opt("DS5", "Websites you give it (daily agent)", "Sites you add with your own sign-in (for example a supplier's portal): it checks them at a time you set and tells you what changed. Needs the in-app browser (approved as LC1, not built yet).",
    laptop(msg("Supplier portal", "Website", "Spare-parts order #5531 shipped; arrives Sunday.", ("Open the page", "OK")), status="Watching <b>1 website</b>"),
    phone(msg("Supplier portal", "Website", "Order #5531 shipped.", ("OK",)))))

parts.append('<h2>DA · What it does before asking</h2><p class="od">Fixed rule, for every option: <b>sending, paying, signing and deleting always wait for your Yes</b> (the app\'s action gate). This only decides what it may prepare first.</p>')
parts.append(opt("DA1", "It prepares, you decide", "It reads, sums up and drafts (quote, reminder email, reply) so one tap finishes the job. Nothing changes until you say Yes.",
    laptop(M_INV), phone(M_INV), rec=True))
parts.append(opt("DA2", "DA1 + small tidy jobs alone", "Also renames and files new files into folders you allowed, without asking (never over a file, never deletes); it tells you after.",
    laptop('<div class="card"><b>Done while you were away</b><span>Filed 14 OneDrive files into Projects/ (4 Sokhna, 6 Port Said, 4 Invoices)</span><span class="btn g">Undo</span></div>'),
    phone('<div class="card"><b>Filed 14 files</b><span>4 + 6 + 4</span><span class="btn g">Undo</span></div>'),
    nums='<span class="num good"><b>14</b>= 4 Sokhna + 6 Port Said + 4 Invoices</span>'))
parts.append(opt("DA3", "Only tells you, prepares nothing", "Just the notice; you ask it to draft.",
    laptop(msg("Delta Steel hasn't paid", "Excel folder", INV, ("Write a reminder", "Not now"))), phone(msg("Delta Steel late", "Excel", "9 days, 48,450 EGP", ("Write a reminder",)))))

parts.append('<h2>DQ · Quiet times</h2>')
parts.append(opt("DQ1", "Quiet at night and Friday prayer, urgent still comes", "No messages 23:00–07:00 and Friday 11:30–13:30. Only what you mark urgent (a client's reply on a running job) comes through.",
    laptop('<div class="card"><b>Quiet times</b><span>Every night 23:00 → 07:00</span><span>Friday 11:30 → 13:30</span><span>Urgent still comes: ✓ client replies on a running job</span></div>', on="Settings", status="Assistant <b>quiet</b> until 07:00"),
    phone('<div class="card"><b>Quiet until 07:00</b><span class="gd">3 waiting for the morning</span></div>'), rec=True))
parts.append(opt("DQ2", "At most 3 messages a day", "It picks the 3 most important; the rest wait in “Needs you”.",
    laptop('<div class="card"><b>Today 2 of 3 sent</b><span class="gd">4 more waiting in Needs you</span></div>', on="Settings"),
    phone('<div class="card"><b>2 of 3 today</b></div>')))
parts.append(opt("DQ3", "No quiet times", "It writes whenever something comes up.",
    laptop('<div class="card"><b>Quiet times</b><span>Off</span></div>', on="Settings"), phone('<div class="card"><b>Quiet times off</b></div>')))

parts.append('<h2>DL · It learns what matters to you</h2>')
parts.append(opt("DL1", "“Stop telling me this” makes a rule you can see", "Each tap adds a plain rule in Settings (“Don't tell me about newsletters from Elsewedy”); you can edit or remove it. Code applies the rules, so they're kept exactly.",
    laptop('<div class="card"><b>Your rules · 3</b><span>Don\'t tell me about newsletters</span><span>Late invoices: only after 7 days</span><span>Insurance: 14 days before</span></div>', on="Settings"),
    phone('<div class="card"><b>Rule added</b><span>Late invoices: only after 7 days</span><span class="btn g">Undo</span></div>'), rec=True))
parts.append(opt("DL2", "It learns by itself, no rules list", "It guesses from what you open and ignore. Less work, but you can't see why it stays quiet.",
    laptop('<div class="card"><span class="gd">Learning from what you open</span></div>', on="Settings"), phone('<div class="card"><span class="gd">Learning</span></div>')))

body = ('<div class="band"><div class="wrap"><h1>Your assistant writes first, like Claude Duet</h1>'
        '<p class="lead">Your ask: “I want my app to have the capabilities and features of Claude Duet”. Claude Duet (Anthropic, October 2026) is an assistant that '
        '<b>messages you first</b>: it reads the apps you connect, decides what needs you, prepares the work, and asks before anything sensitive '
        '(sending, paying, signing, deleting). The app already has most parts (Gmail, Excel folder, files, Attune, phone link, “waiting for your OK”, the action gate). '
        'Pick: <b>DW</b> how it reaches you, <b>DS</b> what it watches, <b>DA</b> what it prepares, <b>DQ</b> quiet times, <b>DL</b> how it learns.</p>'
        '<div class="themes" role="group" aria-label="Theme"><button data-th="auto">Auto</button><button data-th="light">Light</button><button data-th="dark">Dark</button></div>'
        '<div class="facts"><div class="fact"><b>Already built</b>Gmail · Excel folder · Files · Attune · phone link · Yes/No on the phone</div>'
        '<div class="fact"><b>Never alone</b>send · pay · sign · delete</div><div class="fact"><b>Stays on the laptop</b>the AI runs locally; nothing is sent by itself</div></div>'
        + "".join(parts) +
        '<p class="sample">Sample: the clients, invoice and dates are examples (the invoice: 42,500 + VAT 14 % 5,950 = 48,450 EGP; due 2 Dec, 9 days late on 11 Dec; insurance 18 Dec = 7 days away).</p></div></div>')
codes = [c for c in __import__("re").findall(r'data-c="([A-Z]+\d)"', body)]
tail = (HERE.parent.parent / "tail.js").read_text() if False else None
order = ", ".join(f'"{c}"' for c in codes)
script = '''<div class="pickbar"><div class="txt" id="picked"></div><button class="btn" id="copy">Copy my picks</button><textarea id="fallback" readonly aria-label="Picks"></textarea></div><script>
{
const KEY="duet_picks",ORDER=[%s];
let ans={};try{ans=JSON.parse(localStorage.getItem(KEY)||"{}")}catch(e){}
const save=()=>{try{localStorage.setItem(KEY,JSON.stringify(ans))}catch(e){}};
const upd=(c,k,v)=>{ans[c]={...(ans[c]||{}),[k]:v};save();bar()};
document.querySelectorAll("[data-c]").forEach(el=>{el.checked=!!ans[el.dataset.c]?.on;el.addEventListener("change",e=>upd(e.target.dataset.c,"on",e.target.checked))});
document.querySelectorAll("[data-n]").forEach(el=>{el.value=ans[el.dataset.n]?.note||"";el.addEventListener("input",e=>upd(e.target.dataset.n,"note",e.target.value))});
function pickText(){return ORDER.filter(k=>ans[k]&&(ans[k].on||ans[k].note)).map(k=>(ans[k].on?k:k+" (note only)")+(ans[k].note?": "+ans[k].note.trim():"")).join("\\n")}
function bar(){const t=pickText();document.getElementById("picked").textContent=t||"Tick one DW, the DS you want, one DA, DQ and DL, add notes, then press Copy.";document.getElementById("copy").textContent="Copy my picks"}
document.getElementById("copy").addEventListener("click",()=>{const t=pickText()||"No picks yet";const fb=document.getElementById("fallback");const show=()=>{fb.style.display="block";fb.value=t;fb.focus();fb.select()};try{navigator.clipboard.writeText(t).then(()=>{document.getElementById("copy").textContent="Copied ✓";setTimeout(bar,1500)},show)}catch(e){show()}});
let th="auto";try{th=localStorage.getItem(KEY+"_theme")||"auto"}catch(e){}
const setTh=v=>{th=v;if(v==="auto")document.documentElement.removeAttribute("data-theme");else document.documentElement.dataset.theme=v;document.querySelectorAll("[data-th]").forEach(b=>b.setAttribute("aria-pressed",String(b.dataset.th===v)));try{localStorage.setItem(KEY+"_theme",v)}catch(e){}};
document.querySelectorAll("[data-th]").forEach(b=>b.addEventListener("click",()=>setTh(b.dataset.th)));setTh(th);
bar();
}
</script></body></html>''' % order
out.write_text(head + "\n</style></head><body>" + body + script, encoding="utf-8")
print(len(codes), "options")
