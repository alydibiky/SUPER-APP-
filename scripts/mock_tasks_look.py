#!/usr/bin/env python3
"""Builds mockups/tasks_look_options.html (Your tasks card: look options for Ali, LC2)."""
import pathlib, re, sys
HERE = pathlib.Path(__file__).parent
head = (HERE.parent / "mockups" / "duet_head.html").read_text(encoding="utf-8")
out = pathlib.Path(sys.argv[1])

SIDE = ["Chat", "Needs you", "Automations", "Files", "Settings"]
def laptop(main, on="Automations", status="Engine ready · 3 tasks · next Sun 13 Dec 09:00"):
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

# the sample (Saturday 12 Dec 2026): working days = Sun–Thu, no holiday that week
T1 = ("New crane tenders", "Check the tenders site for new crane tenders (mobile or crawler, 50 t and up). List them with closing dates; draft an interest email for any that fit. Don't send it.", "working days · 09:00", "Sun 13 Dec, 09:00")
T2 = ("Weekly invoice check", "Read the Excel folder and list invoices more than 7 days late, with the total.", "Sun · 08:30", "Sun 13 Dec, 08:30")
T3 = ("Supplier order status", "Read the spare-parts supplier portal and tell me which orders shipped.", "Wed, Sun · 17:00", "off")
REPORT = "2 new tenders: 311/2026 Port Said, 100 t crawler, closes 20 Dec; 318/2026 Suez, 60 t mobile, closes 24 Dec. Drafted an interest email for 311."
RUNS = {"New crane tenders": 5, "Weekly invoice check": 1}  # this week, Sun 13 – Sat 19 Dec (Supplier is off)
assert sum(RUNS.values()) == 6
WAIT = '<span class="chip warn">1 waiting for your Yes</span>'

def full_card(t, on=True, report=False):
    btns = '<div class="btns"><span class="btn">Run now</span><span class="btn g">Change</span><span class="btn g">Delete</span></div>'
    rep = f'<span class="gd">Last run Thu 10 Dec, 09:02:</span><span>{REPORT}</span>{WAIT}' if report else ""
    nxt = f' · next {t[3]}' if on else ""
    return f'<div class="card"><div class="row"><b>{t[0]}</b><span class="chip">{"On" if on else "Off"}</span></div><span>{t[1]}</span><span class="gd">{t[2]}{nxt}</span>{rep}{btns}</div>'

def line(t, dot, extra=""):
    return f'<div class="row"><span>{dot}</span><b>{t[0]}</b><span class="gd">{t[2]}</span><span class="chip">{"next " + t[3] if t[3] != "off" else "Off"}</span>{extra}</div>'

parts = ['<h2>TL · How “Your tasks” looks (Automations)</h2><p class="od">Same tasks, same rules in every option: your instruction is the plan; send, submit, sign-up or buy wait for your Yes; it never pays. Only the look changes.</p>']
parts.append(opt("TL1", "One card per task (as built now)", "Each task is a full card: instruction, days and time, next run, the last report and its buttons. Everything visible; long when you have many tasks.",
    laptop(full_card(T1, report=True) + full_card(T2)), phone(full_card(T1, report=True))))
parts.append(opt("TL2", "A short list; tap a task to open it", "One line per task: a dot (green on, grey off, gold waiting for you), name, days and time, next run. Tap opens the full card with the instruction, the last report and the buttons. Stays short with 20 tasks.",
    laptop('<div class="card"><div class="row"><b>Your tasks · 3</b><span class="btn g">Add a task</span></div>'
           + line(T1, "<span style=\"color:#c9971c\">●</span>", WAIT) + line(T2, "<span style=\"color:#1f9d6b\">●</span>") + line(T3, "<span style=\"color:#9aa\">●</span>") + '</div>'
           + '<div class="card"><b>New crane tenders</b><span>' + T1[1] + '</span><span class="gd">Last run Thu 10 Dec, 09:02</span><span>' + REPORT + '</span><div class="btns"><span class="btn">Run now</span><span class="btn g">Change</span><span class="btn g">Delete</span></div></div>'),
    phone('<div class="card"><b>Your tasks · 3</b>' + line(T1, "<span style=\"color:#c9971c\">●</span>") + line(T2, "<span style=\"color:#1f9d6b\">●</span>") + line(T3, "<span style=\"color:#9aa\">●</span>") + '</div>'), rec=True))
parts.append(opt("TL3", "A week strip: when each task runs", "Seven days across (Sun → Sat, Friday and Saturday greyed as the weekend, holidays marked). Each task is a row of dots on the days it runs. The list sits under it.",
    laptop('<div class="card"><b>This week · 6 runs</b><div class="row"><span class="gd">Task</span><span>Sun 13</span><span>Mon 14</span><span>Tue 15</span><span>Wed 16</span><span>Thu 17</span><span class="gd">Fri 18</span><span class="gd">Sat 19</span></div>'
           '<div class="row"><b>Tenders 09:00</b><span>●</span><span>●</span><span>●</span><span>●</span><span>●</span><span class="gd">–</span><span class="gd">–</span></div>'
           '<div class="row"><b>Invoices 08:30</b><span>●</span><span>·</span><span>·</span><span>·</span><span>·</span><span class="gd">–</span><span class="gd">–</span></div>'
           '<div class="row"><b class="gd">Supplier (off)</b><span class="gd">○</span><span>·</span><span>·</span><span class="gd">○</span><span>·</span><span class="gd">–</span><span class="gd">–</span></div></div>'),
    phone('<div class="card"><b>This week · 6 runs</b><span>Sun: Tenders 09:00, Invoices 08:30</span><span>Mon–Thu: Tenders 09:00</span><span class="gd">Fri, Sat: weekend</span></div>'),
    nums='<span class="num good"><b>6</b>= Tenders 5 (Sun–Thu) + Invoices 1 (Sun); Supplier is off</span>'))
parts.append(opt("TL4", "Like a chat: each task is a thread of its reports", "Each task looks like a conversation: your instruction at the top, then each run's report as a message with its time; the waiting step has Yes / No right there. Like Claude's scheduled tasks.",
    laptop('<div class="card"><div class="row"><b>New crane tenders</b><span class="chip">working days · 09:00</span></div>'
           '<div class="bub me">' + T1[1] + '</div><div class="bub ai"><span class="gd">Thu 10 Dec, 09:02</span> ' + REPORT + '<div class="btns"><span class="btn">Yes, send the email</span><span class="btn g">No</span></div></div>'
           '<div class="bub ai"><span class="gd">Wed 9 Dec, 09:01</span> No new tenders.</div></div>'),
    phone('<div class="card"><b>New crane tenders</b><div class="bub ai">' + REPORT + '</div><div class="btns"><span class="btn">Yes</span><span class="btn g">No</span></div></div>')))
parts.append(opt("TL5", "A board: Coming up · Waiting for you · Done", "Three columns. A task moves to “Waiting for you” when a run left something for your Yes, and to “Done” for the day after.",
    laptop('<div class="two"><div class="card"><b>Coming up · 2</b><span>Weekly invoice check · Sun 08:30</span><span>New crane tenders · Sun 09:00</span></div>'
           '<div class="card"><b>Waiting for you · 1</b><span>Tenders: interest email for 311/2026</span><b>Done · 1</b><span>Tenders Thu 10 Dec: 2 found</span></div></div>'),
    phone('<div class="card"><b>Waiting for you · 1</b><span>Interest email for 311/2026</span><span class="btn">Show</span></div>')))

body = ('<div class="band"><div class="wrap"><h1>Your tasks: pick the look</h1>'
        '<p class="lead">The daily agent (LC2 + LC3) is built and tested; its screen was approved as words only, so here are 5 looks for it. '
        'Same three sample tasks in each. Tick one (or several to mix), add notes, then press <b>Copy my picks</b>.</p>'
        '<div class="themes" role="group" aria-label="Theme"><button data-th="auto">Auto</button><button data-th="light">Light</button><button data-th="dark">Dark</button></div>'
        '<div class="facts"><div class="fact"><b>Each task</b>name · your instruction · time · days</div>'
        '<div class="fact"><b>Asks first</b>send · submit · sign-up · buy</div><div class="fact"><b>Never</b>pays</div></div>'
        + "".join(parts) +
        '<p class="sample">Sample: tasks, tenders and dates are examples (today Saturday 12 Dec 2026; this week Sun 13 – Sat 19 Dec has no Egyptian holiday).</p></div></div>')
codes = re.findall(r'data-c="([A-Z]+\d)"', body)
order = ", ".join(f'"{c}"' for c in codes)
script = '''<div class="pickbar"><div class="txt" id="picked"></div><button class="btn" id="copy">Copy my picks</button><textarea id="fallback" readonly aria-label="Picks"></textarea></div><script>
{
const KEY="tasks_look_picks",ORDER=[%s];
let ans={};try{ans=JSON.parse(localStorage.getItem(KEY)||"{}")}catch(e){}
const save=()=>{try{localStorage.setItem(KEY,JSON.stringify(ans))}catch(e){}};
const upd=(c,k,v)=>{ans[c]={...(ans[c]||{}),[k]:v};save();bar()};
document.querySelectorAll("[data-c]").forEach(el=>{el.checked=!!ans[el.dataset.c]?.on;el.addEventListener("change",e=>upd(e.target.dataset.c,"on",e.target.checked))});
document.querySelectorAll("[data-n]").forEach(el=>{el.value=ans[el.dataset.n]?.note||"";el.addEventListener("input",e=>upd(e.target.dataset.n,"note",e.target.value))});
function pickText(){return ORDER.filter(k=>ans[k]&&(ans[k].on||ans[k].note)).map(k=>(ans[k].on?k:k+" (note only)")+(ans[k].note?": "+ans[k].note.trim():"")).join("\\n")}
function bar(){const t=pickText();document.getElementById("picked").textContent=t||"Tick one TL (or several to mix), add notes, then press Copy.";document.getElementById("copy").textContent="Copy my picks"}
document.getElementById("copy").addEventListener("click",()=>{const t=pickText()||"No picks yet";const fb=document.getElementById("fallback");const show=()=>{fb.style.display="block";fb.value=t;fb.focus();fb.select()};try{navigator.clipboard.writeText(t).then(()=>{document.getElementById("copy").textContent="Copied ✓";setTimeout(bar,1500)},show)}catch(e){show()}});
let th="auto";try{th=localStorage.getItem(KEY+"_theme")||"auto"}catch(e){}
const setTh=v=>{th=v;if(v==="auto")document.documentElement.removeAttribute("data-theme");else document.documentElement.dataset.theme=v;document.querySelectorAll("[data-th]").forEach(b=>b.setAttribute("aria-pressed",String(b.dataset.th===v)));try{localStorage.setItem(KEY+"_theme",v)}catch(e){}};
document.querySelectorAll("[data-th]").forEach(b=>b.addEventListener("click",()=>setTh(b.dataset.th)));setTh(th);
bar();
}
</script></body></html>''' % order
html = head + "\n</style></head><body>" + body + script
html = re.sub(r'<title>.*?</title><meta name="claude:search" content="[^"]*">', '<title>Your tasks: pick the look</title><meta name="claude:search" content="Look options for the Your tasks card of a desktop and phone app: five mock-ups (cards, short list, week strip, chat thread, board), each with a checkbox and a note box, and a bar that copies your picks.">', html, count=1)
out.write_text(html, encoding="utf-8")
print(len(codes), "options")
