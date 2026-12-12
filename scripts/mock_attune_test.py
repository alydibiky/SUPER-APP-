#!/usr/bin/env python3
"""Builds mockups/attune_test_options.html: how Attune auto-testing looks inside the Super App (Phase 3), 5 options."""
import pathlib, re, sys
HERE = pathlib.Path(__file__).parent
head = (HERE.parent / "mockups" / "duet_head.html").read_text(encoding="utf-8")
out = pathlib.Path(sys.argv[1])
SIDE = ["Chat", "Needs you", "Automations", "Attune tests", "Settings"]
def laptop(main, on="Attune tests", status="Engine ready · phone connected (USB) · Attune 2.4"):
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

STEPS = ["open Budgets", "tap Add", "type 250", "tap Save", "check the total says 1,250", "go back", "open Tasks", "tap Add task", "type Buy safety shoes", "tap Save", "check the screen shows Buy safety shoes"]
FAIL = 4  # step 5
assert len(STEPS) == 11 and 1000 + 250 == 1250
def steplist(done=11, ticks=True):
    rows = []
    for i, s in enumerate(STEPS):
        mark = "○" if i >= done else ("✗" if i == FAIL else "✓")
        cls = ' style="color:#c0502e"' if i == FAIL and i < done else ""
        rows.append(f'<span{cls}>{mark} {i+1}. {s}</span>')
    return "".join(rows)
WHY = '<span class="chip warn">Step 5: expected 1,250 · the screen said “Total: 1,025 EGP”</span>'
SHOT = '<div class="card" style="min-height:120px;align-items:center;justify-content:center"><span class="gd">📱 screenshot of step 5<br>Budgets · Total: 1,025 EGP</span></div>'

parts = ['<h2>QA · Attune auto-testing in the Super App</h2><p class="od">The engine is built and tested (helper Task 34): a test in plain words → taps on your Android phone → a report with a screenshot per step. Same example in every option: 11 steps, 10 pass, step 5 fails (expected 1,000 + 250 = 1,250; the screen showed 1,025). Only the look and the way you start a test change.</p>']
parts.append(opt("QA1", "A test list + Run + the report", "Your tests in a list (name, last result). Run → the phone does the steps → a report table: step, ✅/❌, screenshot, note. Simple, like a checklist.",
    laptop('<div class="card"><div class="row"><b>Attune tests · 2</b><span class="btn g">New test</span></div><div class="row"><b>Budget total</b><span class="chip warn">failed 10/11 · today 07:40</span><span class="btn">Run</span></div><div class="row"><b>Add a task</b><span class="chip">passed 5/5</span><span class="btn">Run</span></div></div>'
           '<div class="card"><b>Report · Budget total · FAILED: 10 of 11 passed</b>' + steplist() + WHY + '</div>'),
    phone('<div class="card"><b>Attune tests</b><span>Budget total · ❌ 10/11</span><span>Add a task · ✅ 5/5</span><span class="btn">Run all</span></div>')))
parts.append(opt("QA2", "Like Claude: say what to test → its steps → OK → it runs, ticking, with the phone's screen", "You write “check adding 250 to the budget gives the right total”. The AI writes the steps (you can edit them), you press Run, and the step list ticks ✓ live with a small view of the phone; a failure shows its screenshot and what differed. Like Claude's step list (PC1).",
    laptop('<div class="card"><span class="gd">You: check adding 250 to the budget gives the right total, then add a task “Buy safety shoes”</span><b>The test (11 steps) — edit if you like</b>' + steplist(done=6) + '<div class="btns"><span class="btn">Stop</span></div></div>' + SHOT),
    phone('<div class="card"><b>Budget total · 6 of 11</b>' + steplist(done=6) + '</div>'), rec=True,
    nums='<span class="num good"><b>11</b>steps = 6 done (5 ✓, 1 ✗) + 5 still to run</span>'))
parts.append(opt("QA3", "Show it once: it records your taps", "Press Record, use Attune on the phone as usual; it writes the steps for you (tap Budgets, tap Add, type 250…). You add the checks (“the total says 1,250”). Run it again any time.",
    laptop('<div class="card"><div class="row"><b>● Recording · 4 steps</b><span class="btn">Stop recording</span></div><span>1. open Budgets</span><span>2. tap Add</span><span>3. type 250</span><span>4. tap Save</span><span class="btn g">+ Add a check</span></div>'),
    phone('<div class="card"><b>● Recording</b><span>4 steps so far</span><span class="btn">Stop</span></div>')))
parts.append(opt("QA4", "Every morning by itself; only failures reach you", "Your tests run each morning (a daily task, like Your tasks) with the phone plugged in. All good: one quiet line. A failure: a message in Needs you with its screenshot and Open the report.",
    laptop('<div class="card"><b>Needs you</b><div class="row"><b>Attune test failed: Budget total</b><span class="chip warn">07:40</span></div><span>Step 5: expected 1,250 · the screen said “Total: 1,025 EGP”</span><div class="btns"><span class="btn">Open the report</span><span class="btn g">Not now</span></div></div>'),
    phone('<div class="card"><b>Attune test failed</b><span>Budget total · step 5</span><span class="btn">Open</span></div>')))
parts.append(opt("QA5", "QA2 + QA4: write it like Claude, then it runs every morning", "Make tests the QA2 way; tick “every morning” on the ones you want; failures arrive in Needs you (QA4).",
    laptop('<div class="card"><div class="row"><b>Budget total</b><span class="chip">every morning 07:40</span><span class="chip warn">❌ today</span></div><div class="row"><b>Add a task</b><span class="chip">every morning 07:40</span><span class="chip">✅ today</span></div><span class="btn g">New test (say it)</span></div>'),
    phone('<div class="card"><b>Attune tests</b><span>❌ Budget total (today)</span><span>✅ Add a task</span></div>')))

body = ('<div class="band"><div class="wrap"><h1>Attune auto-testing: pick the look</h1>'
        '<p class="lead">Phase 3’s last item. The engine works (tested on a made-up app, not Attune). It needs Android’s <b>adb</b> tool (Google’s, downloaded only after you say yes) and your phone with USB debugging on. Tick one or more, add notes, press <b>Copy my picks</b>.</p>'
        '<div class="themes" role="group" aria-label="Theme"><button data-th="auto">Auto</button><button data-th="light">Light</button><button data-th="dark">Dark</button></div>'
        '<div class="facts"><div class="fact"><b>Asks first</b>downloading adb · installing on the phone</div><div class="fact"><b>Never</b>sends, pays or deletes in Attune by itself</div><div class="fact"><b>Example</b>11 steps · step 5 fails</div></div>'
        + "".join(parts) +
        '<p class="sample">Sample: the steps and numbers are the engine’s own example app, not your real Attune data.</p></div></div>')
codes = re.findall(r'data-c="([A-Z]+\d)"', body)
order = ", ".join(f'"{c}"' for c in codes)
script = '''<div class="pickbar"><div class="txt" id="picked"></div><button class="btn" id="copy">Copy my picks</button><textarea id="fallback" readonly aria-label="Picks"></textarea></div><script>
{
const KEY="attune_test_picks",ORDER=[%s];
let ans={};try{ans=JSON.parse(localStorage.getItem(KEY)||"{}")}catch(e){}
const save=()=>{try{localStorage.setItem(KEY,JSON.stringify(ans))}catch(e){}};
const upd=(c,k,v)=>{ans[c]={...(ans[c]||{}),[k]:v};save();bar()};
document.querySelectorAll("[data-c]").forEach(el=>{el.checked=!!ans[el.dataset.c]?.on;el.addEventListener("change",e=>upd(e.target.dataset.c,"on",e.target.checked))});
document.querySelectorAll("[data-n]").forEach(el=>{el.value=ans[el.dataset.n]?.note||"";el.addEventListener("input",e=>upd(e.target.dataset.n,"note",e.target.value))});
function pickText(){return ORDER.filter(k=>ans[k]&&(ans[k].on||ans[k].note)).map(k=>(ans[k].on?k:k+" (note only)")+(ans[k].note?": "+ans[k].note.trim():"")).join("\\n")}
function bar(){const t=pickText();document.getElementById("picked").textContent=t||"Tick one (or more), add notes, then press Copy.";document.getElementById("copy").textContent="Copy my picks"}
document.getElementById("copy").addEventListener("click",()=>{const t=pickText()||"No picks yet";const fb=document.getElementById("fallback");const show=()=>{fb.style.display="block";fb.value=t;fb.focus();fb.select()};try{navigator.clipboard.writeText(t).then(()=>{document.getElementById("copy").textContent="Copied ✓";setTimeout(bar,1500)},show)}catch(e){show()}});
let th="auto";try{th=localStorage.getItem(KEY+"_theme")||"auto"}catch(e){}
const setTh=v=>{th=v;if(v==="auto")document.documentElement.removeAttribute("data-theme");else document.documentElement.dataset.theme=v;document.querySelectorAll("[data-th]").forEach(b=>b.setAttribute("aria-pressed",String(b.dataset.th===v)));try{localStorage.setItem(KEY+"_theme",v)}catch(e){}};
document.querySelectorAll("[data-th]").forEach(b=>b.addEventListener("click",()=>setTh(b.dataset.th)));setTh(th);
bar();
}
</script></body></html>''' % order
html = head + "\n</style></head><body>" + body + script
html = re.sub(r'<title>.*?</title><meta name="claude:search" content="[^"]*">', '<title>Attune auto-testing: pick the look</title><meta name="claude:search" content="Five looks for running app tests on an Android phone from a desktop app: test list, say-it-like-Claude steps, recording, every morning, combined; each with a checkbox and note.">', html, count=1)
out.write_text(html, encoding="utf-8")
print(len(codes), "options")
