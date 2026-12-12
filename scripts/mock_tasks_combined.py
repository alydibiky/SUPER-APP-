#!/usr/bin/env python3
"""Builds mockups/tasks_look_combined.html: Ali's picks TL2 + TL4 + TL5 combined into one look, with 'What I understood'."""
import pathlib, re, sys
HERE = pathlib.Path(__file__).parent
head = (HERE.parent / "mockups" / "duet_head.html").read_text(encoding="utf-8")
out = pathlib.Path(sys.argv[1])

SIDE = ["Chat", "Needs you", "Automations", "Files", "Settings"]
def laptop(main, status="Engine ready · 3 tasks · next Sun 13 Dec 08:30"):
    sd = "".join(f'<span class="{"on" if s == "Automations" else ""}">{s}</span>' for s in SIDE)
    return f'<div><p class="cap">Laptop</p><div class="w"><div class="rl"></div><div class="sd">{sd}</div><div class="mn">{main}</div><div class="st">{status}</div></div></div>'
def phone(body, cap="Phone"):
    return f'<div><p class="cap">{cap}</p><div class="ph"><div class="pt"><span>08:02</span><span>Super App</span><span>●●●</span></div><div class="pb">{body}</div></div></div>'

GOLD, GREEN, GREY = "#c9971c", "#1f9d6b", "#9aa"
dot = lambda c: f'<span style="color:{c}">●</span>'
INSTR = "Check the tenders site for new crane tenders (mobile or crawler, 50 t and up). List them with closing dates; draft an interest email for any that fit. Don't send it."
REPORT = "2 new tenders: 311/2026 Port Said, 100 t crawler, closes 20 Dec; 318/2026 Suez, 60 t mobile, closes 24 Dec. Drafted an interest email for 311."
# the board's numbers: coming up 2 (on tasks with a next run) + 1 off; waiting 1; done 1 → 3 tasks
COMING, OFF, WAITING, DONE = 2, 1, 1, 1
assert COMING + OFF == 3

# "exactly like Claude Duet in everything" (Ali, 2026-12-12): Duet's Tasks tab, from its public guides:
# lists Waiting on you · Active · Upcoming · Resolved · All (All holds Scheduled with a switch per task, and Archived);
# a decision is a card with the recommendation and "Allow once"; only you mark a task complete.
CHIPS = [("Waiting on you", 1), ("Active", 1), ("Upcoming", 2), ("Resolved", 1), ("All", 5)]
assert CHIPS[4][1] == sum(n for _, n in CHIPS[:4])
chips = lambda on: '<div class="row" style="justify-content:flex-start;gap:6px;flex-wrap:wrap">' + "".join(f'<span class="chip{" warn" if c == on else ""}">{c} · {n}</span>' for c, n in CHIPS) + '</div>'
row = lambda d, name, sub, right="": f'<div class="row">{d}<b>{name}</b><span class="gd">{sub}</span>{right}</div>'
board = ('<div class="card"><div class="row"><b>Tasks</b><span class="btn g">New task</span></div>' + chips("Waiting on you")
         + '<span class="gd">Waiting on you · 1</span>' + row(dot(GOLD), "New crane tenders", "interest email for 311 is ready", '<span class="btn">Review</span>')
         + '<span class="gd">Active · 1</span>' + row(dot(GREEN), "Supplier order status", "reading the supplier portal now…")
         + '<span class="gd">Upcoming · 2</span>' + row(dot(GREEN), "Weekly invoice check", "Sun 13 Dec, 08:30") + row(dot(GREEN), "New crane tenders", "Sun 13 Dec, 09:00")
         + '<span class="gd">Resolved · 1</span>' + row(dot(GREY), "Weekly invoice check", "Sun 6 Dec · 2 late, 48,450 EGP") + '</div>')
sched = ('<div class="card"><div class="row"><b>Tasks</b><span class="btn g">New task</span></div>' + chips("All")
         + '<span class="gd">▾ Scheduled · 3</span>'
         + row("", "New crane tenders", "working days · 09:00", '<span class="chip">● On</span>')
         + row("", "Weekly invoice check", "Sundays · 08:30", '<span class="chip">● On</span>')
         + row("", "Supplier order status", "Wed, Sun · 17:00", '<span class="chip">○ Off</span>')
         + '<span class="gd">▸ Resolved · 1   ▸ Archived · 0</span>'
         + '<span class="gd">Settings → Account: <b>Pause all scheduled tasks</b></span></div>')
thread = ('<div class="card"><div class="row"><b>New crane tenders</b><span class="chip">working days · 09:00</span></div>'
          f'<div class="bub me">{INSTR}</div>'
          f'<div class="bub ai"><span class="gd">Thu 10 Dec, 09:02</span> {REPORT}</div>'
          '<div class="card" style="border-color:#c9971c"><b>Needs your decision · Send the interest email for 311/2026?</b>'
          '<span>My recommendation: send it — it fits (100 t crawler, closes 20 Dec). To: tenders@portsaid.example · Subject: Interest in tender 311/2026</span>'
          '<div class="btns"><span class="btn">Allow once</span><span class="btn g">Edit first</span><span class="btn g">Not now</span></div></div>'
          '<div class="bub ai"><span class="gd">Wed 9 Dec, 09:01</span> No new tenders.</div>'
          '<div class="row"><span class="gd">Reply to Claude about this task…</span><span class="btn g">Mark complete</span></div></div>')
ph_board = '<div class="card"><b>Tasks</b>' + chips("Waiting on you") + row(dot(GOLD), "New crane tenders", "email ready") + row(dot(GREEN), "Supplier order status", "working…") + '</div>'
ph_thread = (f'<div class="card"><b>New crane tenders</b><div class="bub ai">{REPORT}</div>'
             '<div class="card" style="border-color:#c9971c"><b>Send the email for 311?</b><div class="btns"><span class="btn">Allow once</span><span class="btn g">Not now</span></div></div></div>')
ph_sched = '<div class="card"><b>All · Scheduled · 3</b>' + row("", "Crane tenders", "09:00", '<span class="chip">On</span>') + row("", "Invoice check", "Sun 08:30", '<span class="chip">On</span>') + row("", "Supplier status", "off", '<span class="chip">Off</span>') + '</div>'

understood = ''.join(f'<li>{x}</li>' for x in [
    "<b>Like Claude Duet's Tasks tab:</b> one <b>Tasks</b> screen with lists <b>Waiting on you · Active · Upcoming · Resolved · All</b>, opening on Waiting on you.",
    "<b>All</b> holds <b>Scheduled</b> (your daily tasks, each with an On/Off switch) and <b>Archived</b>; <b>Pause all scheduled tasks</b> sits in Settings.",
    "<b>Tap a task → its thread</b> (like a chat): your instruction, each run's report, and you can reply to Claude about the task.",
    "<b>A decision is a card</b> with Claude's recommendation and exactly what will be sent: <b>Allow once</b> · Edit first · Not now. It never pays.",
    "<b>Only you mark a task complete</b> (Mark complete); then it moves to Resolved.",
    "Your Duet messages (Needs you) and these tasks become one place, like Duet: a message that needs a step shows as a task in Waiting on you.",
    "<b>Question for you:</b> Duet can also learn “always allow this step”. Your earlier pick DA1 says send/pay/sign/delete always ask, so I left it out. Keep it out?",
    "English only for now; light and dark; laptop and phone.",
])
answer = ('<div class="card"><b>Your note: “I want it exactly like Claude Duet in everything”</b>'
          '<span>Done in this version: the Tasks tab, its lists, the thread, the decision card and the words follow Claude Duet. '
          'Honest note: I built it from Duet\'s public guides (I can\'t open the Duet app from here). '
          '<b>For “exactly”, send me a screenshot of your Duet Tasks tab and one opened task</b>, and I\'ll match every label and spacing.</span></div>')
body = ('<div class="band"><div class="wrap"><h1>Your tasks: like Claude Duet (v2)</h1>'
        '<p class="lead">Rebuilt after your note: like Claude Duet in everything. Read “What I understood”; tick <b>OK, build this</b> (or write what to change) and press <b>Copy my picks</b>.</p>'
        '<div class="themes" role="group" aria-label="Theme"><button data-th="auto">Auto</button><button data-th="light">Light</button><button data-th="dark">Dark</button></div>'
        + answer +
        '<div class="opt"><div class="oh"><label><input type="checkbox" data-c="TLD"> <span class="code">TLD</span> OK, build this</label><span class=rec>Like Duet</span></div>'
        f'<div class="card"><b>What I understood</b><ol>{understood}</ol></div>'
        '<div class="nums"><span class="num good"><b>5</b>in All = Waiting 1 + Active 1 + Upcoming 2 + Resolved 1</span></div>'
        f'<p class="od">1 · Tasks (opens on Waiting on you)</p><div class="dv">{laptop(board)}{phone(ph_board)}</div>'
        f'<p class="od">2 · Tap “New crane tenders” → its thread, with the decision card</p><div class="dv">{laptop(thread)}{phone(ph_thread)}</div>'
        f'<p class="od">3 · All → Scheduled (a switch per task)</p><div class="dv">{laptop(sched)}{phone(ph_sched)}</div>'
        '<textarea class="note" data-n="TLD" placeholder="Anything to change? (optional)" aria-label="Note on TLD"></textarea></div>'
        '<p class="sample">Sample: tasks, tenders and dates are examples (today Saturday 12 Dec 2026).</p></div></div>')
script = '''<div class="pickbar"><div class="txt" id="picked"></div><button class="btn" id="copy">Copy my picks</button><textarea id="fallback" readonly aria-label="Picks"></textarea></div><script>
{
const KEY="tasks_look_duet",ORDER=["TLD"];
let ans={};try{ans=JSON.parse(localStorage.getItem(KEY)||"{}")}catch(e){}
const save=()=>{try{localStorage.setItem(KEY,JSON.stringify(ans))}catch(e){}};
const upd=(c,k,v)=>{ans[c]={...(ans[c]||{}),[k]:v};save();bar()};
document.querySelectorAll("[data-c]").forEach(el=>{el.checked=!!ans[el.dataset.c]?.on;el.addEventListener("change",e=>upd(e.target.dataset.c,"on",e.target.checked))});
document.querySelectorAll("[data-n]").forEach(el=>{el.value=ans[el.dataset.n]?.note||"";el.addEventListener("input",e=>upd(e.target.dataset.n,"note",e.target.value))});
function pickText(){return ORDER.filter(k=>ans[k]&&(ans[k].on||ans[k].note)).map(k=>(ans[k].on?k+" OK":k+" (note only)")+(ans[k].note?": "+ans[k].note.trim():"")).join("\\n")}
function bar(){const t=pickText();document.getElementById("picked").textContent=t||"Tick OK (or write a note), then press Copy.";document.getElementById("copy").textContent="Copy my picks"}
document.getElementById("copy").addEventListener("click",()=>{const t=pickText()||"No picks yet";const fb=document.getElementById("fallback");const show=()=>{fb.style.display="block";fb.value=t;fb.focus();fb.select()};try{navigator.clipboard.writeText(t).then(()=>{document.getElementById("copy").textContent="Copied ✓";setTimeout(bar,1500)},show)}catch(e){show()}});
let th="auto";try{th=localStorage.getItem(KEY+"_theme")||"auto"}catch(e){}
const setTh=v=>{th=v;if(v==="auto")document.documentElement.removeAttribute("data-theme");else document.documentElement.dataset.theme=v;document.querySelectorAll("[data-th]").forEach(b=>b.setAttribute("aria-pressed",String(b.dataset.th===v)));try{localStorage.setItem(KEY+"_theme",v)}catch(e){}};
document.querySelectorAll("[data-th]").forEach(b=>b.addEventListener("click",()=>setTh(b.dataset.th)));setTh(th);
bar();
}
</script></body></html>'''
html = head + "\n</style></head><body>" + body + script
html = re.sub(r'<title>.*?</title><meta name="claude:search" content="[^"]*">', '<title>Your tasks: like Claude Duet</title><meta name="claude:search" content="A task screen mock-up with lists (waiting, active, upcoming, resolved, all), a thread per task with a decision card, and scheduled tasks with switches, with a What I understood list and an OK checkbox.">', html, count=1)
out.write_text(html, encoding="utf-8")
print("ok")
