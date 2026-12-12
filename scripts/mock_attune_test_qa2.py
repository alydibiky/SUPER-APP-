#!/usr/bin/env python3
"""Builds mockups/attune_test_qa2.html: Ali's pick QA2 as one design + What I understood + OK."""
import pathlib, re, sys
sys.argv = [sys.argv[0], "/dev/null"]
src = (pathlib.Path(__file__).parent / "mock_attune_test.py").read_text()
ns = {"__file__": str(pathlib.Path(__file__).parent / "mock_attune_test.py")}
exec(src.split("parts = [")[0], ns)   # laptop, phone, steplist, SHOT, WHY, head
laptop, phone, steplist, SHOT, WHY, head = ns["laptop"], ns["phone"], ns["steplist"], ns["SHOT"], ns["WHY"], ns["head"]
out = pathlib.Path(__file__).parent.parent / "mockups" / "attune_test_qa2.html"

list_screen = ('<div class="card"><div class="row"><b>Attune tests · 2</b><span class="btn g">New test (say it)</span></div>'
               '<div class="row"><b>Budget total</b><span class="chip warn">❌ 10/11 · today 07:40</span><span class="btn">Run</span></div>'
               '<div class="row"><b>Add a task</b><span class="chip">✅ 5/5 · today 07:41</span><span class="btn">Run</span></div>'
               '<span class="gd">Phone: Honor (USB) · adb ready</span></div>')
write = ('<div class="card"><span class="gd">You: check adding 250 to the budget gives the right total, then add a task “Buy safety shoes”</span>'
         '<b>The test the AI wrote · 11 steps — change any line</b>' + steplist(done=0) +
         '<div class="btns"><span class="btn">Run</span><span class="btn g">Save without running</span></div></div>')
running = '<div class="card"><b>Budget total · running 6 of 11</b>' + steplist(done=6) + '<div class="btns"><span class="btn">Stop</span></div></div>' + SHOT
report = ('<div class="card"><b>Budget total · FAILED: 10 of 11 passed</b>' + steplist() + WHY +
          '<div class="btns"><span class="btn">Run again</span><span class="btn g">Open the screenshots</span></div></div>')
ask = ('<div class="card"><b>Step 7 taps “Send” in Attune</b><span>This can send something to a customer. Run this step?</span>'
       '<div class="btns"><span class="btn">Allow once</span><span class="btn g">Skip it</span></div></div>')
und = [
    "A new <b>Attune tests</b> screen in the side bar: your saved tests with their last result and Run.",
    "<b>New test (say it)</b>: you write what to check in words; the AI writes the steps (open, tap, type, check, go back, wait); you can change any line before it runs.",
    "<b>Run</b>: your Android phone does the steps; the list ticks ✓ / ✗ live, with a small picture of the phone's screen.",
    "A failure shows <b>its screenshot and what differed</b> (step 5: expected 1,250, the screen said “Total: 1,025 EGP”); every step's screenshot is kept with the report.",
    "Code checks the exact things: a “check” step passes only if the exact words or number are on the screen (Arabic digits read too); the step list adds up (11 = 10 ✓ + 1 ✗).",
    "Safety: a step that taps Send, Pay, Delete, Approve or Confirm in Attune <b>asks you first</b> (Allow once / Skip it); passwords are never typed; nothing runs without your Run.",
    "Set-up inside the app: Android's adb tool (Google's, 8.2 MB, checked by fingerprint) downloads only after you say yes; a step-by-step card shows how to turn on USB debugging on the phone.",
    "English, light and dark, laptop and phone.",
]
items = "".join(f'<li><label><input type="checkbox" data-c="QU{i+1}" checked> <span class="code">QU{i+1}</span> {u}</label>'
                f'<textarea class="note" data-n="QU{i+1}" placeholder="Note on QU{i+1} (optional)" aria-label="Note on QU{i+1}"></textarea></li>' for i, u in enumerate(und))
body = ('<div class="band"><div class="wrap"><h1>Attune tests: your pick QA2</h1>'
        '<p class="lead">One design from your pick. Untick any line that is wrong and say why, then tick <b>OK, build it</b> and press <b>Copy my picks</b>.</p>'
        '<div class="themes" role="group" aria-label="Theme"><button data-th="auto">Auto</button><button data-th="light">Light</button><button data-th="dark">Dark</button></div>'
        '<div class="opt"><div class="oh"><b>1 · Your tests</b></div><div class="dv">' + laptop(list_screen) + phone('<div class="card"><b>Attune tests</b><span>❌ Budget total 10/11</span><span>✅ Add a task 5/5</span></div>') + '</div></div>'
        '<div class="opt"><div class="oh"><b>2 · Say it → the steps (change any line) → Run</b></div><div class="dv">' + laptop(write) + phone('<div class="card"><b>New test</b><span>11 steps</span><span class="btn">Run</span></div>') + '</div></div>'
        '<div class="opt"><div class="oh"><b>3 · Running: ticks live, with the phone\'s screen</b></div>'
        '<div class="nums"><span class="num good"><b>11</b>steps = 6 done (5 ✓, 1 ✗) + 5 to run</span></div><div class="dv">' + laptop(running) + phone('<div class="card"><b>6 of 11</b>' + steplist(done=6) + '</div>') + '</div></div>'
        '<div class="opt"><div class="oh"><b>4 · The report</b></div><div class="nums"><span class="num good"><b>11</b>= 10 ✓ + 1 ✗ · expected 1,000 + 250 = 1,250</span></div><div class="dv">' + laptop(report) + phone('<div class="card"><b>FAILED 10/11</b>' + WHY + '</div>') + '</div></div>'
        '<div class="opt"><div class="oh"><b>5 · A step that could send asks first</b></div><div class="dv">' + laptop(ask) + phone(ask) + '</div></div>'
        '<div class="card"><b>What I understood</b><ol class="und">' + items + '</ol></div>'
        '<div class="opt"><div class="oh"><label><input type="checkbox" data-c="QA2-OK"> <span class="code">QA2-OK</span> OK, build it exactly like this</label><span class=rec>Your pick</span></div>'
        '<textarea class="note" data-n="QA2-OK" placeholder="Anything to change? (optional)" aria-label="Note on QA2-OK"></textarea></div>'
        '<p class="sample">Sample: the engine\'s own example app, not your real Attune data.</p></div></div>')
codes = re.findall(r'data-c="([A-Z0-9-]+)"', body)
order = ", ".join(f'"{c}"' for c in codes)
script = '''<div class="pickbar"><div class="txt" id="picked"></div><button class="btn" id="copy">Copy my picks</button><textarea id="fallback" readonly aria-label="Picks"></textarea></div><script>
{
const KEY="attune_qa2_picks",ORDER=[%s];
let ans={};try{ans=JSON.parse(localStorage.getItem(KEY)||"{}")}catch(e){}
const save=()=>{try{localStorage.setItem(KEY,JSON.stringify(ans))}catch(e){}};
const upd=(c,k,v)=>{ans[c]={...(ans[c]||{}),[k]:v};save();bar()};
document.querySelectorAll("[data-c]").forEach(el=>{const a=ans[el.dataset.c];if(a&&"on" in a)el.checked=a.on;el.addEventListener("change",e=>upd(e.target.dataset.c,"on",e.target.checked))});
document.querySelectorAll("[data-n]").forEach(el=>{el.value=ans[el.dataset.n]?.note||"";el.addEventListener("input",e=>upd(e.target.dataset.n,"note",e.target.value))});
function pickText(){const box=k=>document.querySelector('[data-c="'+k+'"]');return ORDER.map(k=>{const on=box(k).checked,n=(ans[k]?.note||"").trim();if(k.startsWith("QU")&&on&&!n)return null;if(k==="QA2-OK"&&!on&&!n)return null;return (on?k:k+" (unticked)")+(n?": "+n:"")}).filter(Boolean).join("\\n")}
function bar(){const t=pickText();document.getElementById("picked").textContent=t||"All lines ticked. Tick OK, build it, then press Copy.";document.getElementById("copy").textContent="Copy my picks"}
document.querySelectorAll("[data-c]").forEach(el=>el.addEventListener("change",bar));
document.getElementById("copy").addEventListener("click",()=>{const t=pickText()||"No changes";const fb=document.getElementById("fallback");const show=()=>{fb.style.display="block";fb.value=t;fb.focus();fb.select()};try{navigator.clipboard.writeText(t).then(()=>{document.getElementById("copy").textContent="Copied ✓";setTimeout(bar,1500)},show)}catch(e){show()}});
let th="auto";try{th=localStorage.getItem(KEY+"_theme")||"auto"}catch(e){}
const setTh=v=>{th=v;if(v==="auto")document.documentElement.removeAttribute("data-theme");else document.documentElement.dataset.theme=v;document.querySelectorAll("[data-th]").forEach(b=>b.setAttribute("aria-pressed",String(b.dataset.th===v)));try{localStorage.setItem(KEY+"_theme",v)}catch(e){}};
document.querySelectorAll("[data-th]").forEach(b=>b.addEventListener("click",()=>setTh(b.dataset.th)));setTh(th);
bar();
}
</script></body></html>''' % order
html = head + "\n.ph .chip{white-space:normal}.und{display:grid;gap:10px;padding-inline-start:20px}.und li label{display:block}.und .note{margin-top:4px}\n</style></head><body>" + body + script
html = re.sub(r'<title>.*?</title><meta name="claude:search" content="[^"]*">', '<title>Attune tests: your pick QA2</title><meta name="claude:search" content="One combined design for testing a phone app from a desktop app in plain words, with a What I understood list, a note per line and an OK.">', html, count=1)
out.write_text(html, encoding="utf-8")
print(len(codes), "boxes")
