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

board = ('<div class="card"><div class="row"><b>Your tasks · 3</b><span class="btn g">Add a task</span></div>'
         '<div class="two" style="grid-template-columns:repeat(3,1fr)">'
         f'<div class="card"><b>Coming up · {COMING}</b>'
         f'<div class="row">{dot(GREEN)}<b>Weekly invoice check</b><span class="gd">Sun 08:30</span></div>'
         f'<div class="row">{dot(GREEN)}<b>New crane tenders</b><span class="gd">Sun 09:00</span></div>'
         f'<div class="row">{dot(GREY)}<span class="gd">Supplier order status · off</span></div></div>'
         f'<div class="card"><b>Waiting for you · {WAITING}</b>'
         f'<div class="row">{dot(GOLD)}<b>New crane tenders</b><span class="chip warn">interest email for 311</span></div></div>'
         f'<div class="card"><b>Done · {DONE}</b>'
         f'<div class="row">{dot(GREEN)}<b>New crane tenders</b><span class="gd">Thu 10 Dec · 2 found</span></div></div>'
         '</div></div>')
thread = ('<div class="card"><div class="row"><b>New crane tenders</b><span class="chip">working days · 09:00 · next Sun 13 Dec</span></div>'
          f'<div class="bub me">{INSTR}</div>'
          f'<div class="bub ai"><span class="gd">Thu 10 Dec, 09:02</span> {REPORT}<div class="btns"><span class="btn">Yes, send the email</span><span class="btn g">No</span></div></div>'
          '<div class="bub ai"><span class="gd">Wed 9 Dec, 09:01</span> No new tenders.</div>'
          '<div class="btns"><span class="btn">Run now</span><span class="btn g">Change</span><span class="btn g">Turn off</span><span class="btn g">Delete</span></div></div>')
ph_board = ('<div class="card"><div class="row"><span class="chip">Coming up 2</span><span class="chip warn">Waiting 1</span><span class="chip">Done 1</span></div>'
            f'<div class="row">{dot(GOLD)}<b>New crane tenders</b></div><span class="gd">interest email for 311 · tap to open</span></div>')
ph_thread = (f'<div class="card"><b>New crane tenders</b><div class="bub ai"><span class="gd">Thu 10 Dec, 09:02</span> {REPORT}</div>'
             '<div class="btns"><span class="btn">Yes</span><span class="btn g">No</span></div></div>')

understood = ''.join(f'<li>{x}</li>' for x in [
    "<b>TL5 is the frame:</b> three columns, Coming up · Waiting for you · Done (on the phone they become three tabs).",
    "<b>TL2 inside each column:</b> one short line per task, a coloured dot (green on, grey off, gold waiting for you), name and time. Off tasks sit greyed at the bottom of Coming up.",
    "<b>TL4 when you tap:</b> the task opens as a chat thread: your instruction at the top, each run's report as a message with its time, Yes / No right on the waiting step, and Run now · Change · Turn off · Delete under it.",
    "“Done” keeps a task's report for the day after its run, then it goes back to Coming up only (the thread keeps the last 20 runs).",
    "The rules don't change: send, submit, sign-up and buy still wait for your Yes; it never pays.",
    "English only for now; light and dark; laptop and phone.",
])
answer = ('<div class="card"><b>Your question: “TL2: is this like Claude duet?”</b>'
          '<span>Not quite. <b>Duet</b> (your assistant in <i>Needs you</i>) is a feed of message cards, newest first. '
          '<b>TL2</b> is a plain short list, one line per task, like a settings list. The option that feels like a conversation is <b>TL4</b> '
          '(like Claude\'s scheduled tasks), and in this mix it is what opens when you tap a task, so you get the short list and the chat together. '
          'Anything waiting for your Yes also still shows in <i>Needs you</i>, as now.</span></div>')

body = ('<div class="band"><div class="wrap"><h1>Your tasks: your mix (TL2 + TL4 + TL5)</h1>'
        '<p class="lead">One look made from your three picks. Read “What I understood”; tick <b>OK, build this</b> (or write what to change) and press <b>Copy my picks</b>.</p>'
        '<div class="themes" role="group" aria-label="Theme"><button data-th="auto">Auto</button><button data-th="light">Light</button><button data-th="dark">Dark</button></div>'
        + answer +
        '<div class="opt"><div class="oh"><label><input type="checkbox" data-c="TLX"> <span class="code">TLX</span> OK, build this</label><span class=rec>Your mix</span></div>'
        f'<div class="card"><b>What I understood</b><ol>{understood}</ol></div>'
        f'<div class="nums"><span class="num good"><b>3</b>tasks = Coming up {COMING} + off {OFF}; Waiting {WAITING} and Done {DONE} are runs of “New crane tenders”</span></div>'
        f'<p class="od">1 · The board (what you see first)</p><div class="dv">{laptop(board)}{phone(ph_board)}</div>'
        f'<p class="od">2 · Tap “New crane tenders” → its chat thread</p><div class="dv">{laptop(thread)}{phone(ph_thread)}</div>'
        '<textarea class="note" data-n="TLX" placeholder="Anything to change? (optional)" aria-label="Note on TLX"></textarea></div>'
        '<p class="sample">Sample: tasks, tenders and dates are examples (today Saturday 12 Dec 2026).</p></div></div>')
script = '''<div class="pickbar"><div class="txt" id="picked"></div><button class="btn" id="copy">Copy my picks</button><textarea id="fallback" readonly aria-label="Picks"></textarea></div><script>
{
const KEY="tasks_look_mix",ORDER=["TLX"];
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
html = re.sub(r'<title>.*?</title><meta name="claude:search" content="[^"]*">', '<title>Your tasks: your mix</title><meta name="claude:search" content="A combined mock-up for a task list screen: a three-column board with short rows, where tapping a task opens it as a chat thread, with a What I understood list and an OK checkbox.">', html, count=1)
out.write_text(html, encoding="utf-8")
print("ok")
