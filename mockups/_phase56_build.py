"""Builds the six Phase 5/6 options pages (helper Tasks 37, 39, 40, 41, 43, 47) in the agreed look (N5, as
shortcut_options.html): every option = checkbox + code + mock-ups (desktop + phone) + its own note; sticky
"Copy my picks" bar (select-the-text fallback); picks kept in localStorage (try/catch); light + dark; English only.
Numbers on the pages are worked out by the page's own script where they add up (totals shown with their parts).
  python3 mockups/_phase56_build.py      → writes the six HTML files next to this script
"""
import html
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
E = html.escape

CSS = r""":root{color-scheme:light dark;--bg:light-dark(#eef5f2,#081417);--ink:light-dark(#0f2226,#e6f1ef);--mute:light-dark(#4f6467,#8fa9ac);--line:light-dark(rgba(16,38,43,.12),rgba(255,255,255,.1));--win:light-dark(rgba(255,255,255,.92),rgba(13,32,38,.9));--soft:light-dark(rgba(15,94,99,.06),rgba(255,255,255,.05));--gold:light-dark(#946b00,#e9b949);--ongold:light-dark(#fff,#1a1406);--gold2:light-dark(#fbf1d6,rgba(233,185,73,.14));--teal:light-dark(#0f766e,#4fc3c0);--teal2:light-dark(rgba(15,118,110,.12),rgba(79,195,192,.16));--coral:light-dark(#c2410c,#ff9b6a);--coral2:light-dark(#fff0e6,rgba(255,155,106,.13));--rail:#07151a;--side:light-dark(rgba(12,48,54,.95),rgba(8,22,27,.8));--glow:light-dark(radial-gradient(120% 90% at 0% 0%,#9fd6cf 0%,#eef5f2 45%,#f6e7c3 100%),radial-gradient(120% 90% at 0% 0%,#0f4a4f 0%,#0b1d22 55%,#2b230f 100%))}
:root[data-theme=light]{color-scheme:light}:root[data-theme=dark]{color-scheme:dark}
*{box-sizing:border-box;min-width:0}
body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.55 "IBM Plex Sans","IBM Plex Sans Arabic",system-ui,sans-serif;overflow-x:clip;padding-bottom:130px}
.band{padding:clamp(24px,4vw,48px) max(4vw,16px)}.wrap{max-width:1240px;margin:0 auto}
h1{font-size:clamp(30px,4vw,44px);line-height:1.05;letter-spacing:-.02em;margin:0 0 10px;text-wrap:balance}
h2{font-size:26px;margin:48px 0 4px;line-height:1.2}
.gd,.lead{color:var(--mute);margin:0;max-width:80ch}
button{font:inherit;cursor:pointer}
.facts{display:grid;grid-template-columns:repeat(auto-fit,minmax(13em,1fr));gap:10px;margin-top:20px}
.fact{background:var(--win);border:1px solid var(--line);border-radius:12px;padding:10px 14px;font-size:14px}.fact b{display:block;font-size:20px}
.opt{margin-top:34px}
.oh{display:flex;flex-wrap:wrap;gap:10px 16px;align-items:center;margin-bottom:8px}
.oh label{display:flex;gap:10px;align-items:center;font-size:21px;font-weight:600;cursor:pointer}
.oh input{width:22px;height:22px;accent-color:#c99a1d}
.code{font-weight:700;color:var(--gold);white-space:nowrap;flex:none}
.rec{background:var(--gold);color:var(--ongold);border-radius:999px;padding:2px 10px;font-size:13px;font-weight:600}
.od{color:var(--mute);margin:0 0 8px;max-width:80ch}
.nums{display:flex;flex-wrap:wrap;gap:8px;margin:0 0 12px}
.num{border:1px solid var(--line);background:var(--win);border-radius:10px;padding:6px 10px;font-size:13px}.num b{font-size:16px;margin-inline-end:4px}
.num.good b{color:var(--teal)}.num.bad b{color:var(--coral)}
.note{display:block;width:100%;margin-top:10px;min-height:64px;font:16px/1.5 inherit;font-family:inherit;padding:10px 12px;border-radius:10px;border:1px solid var(--line);background:var(--win);color:var(--ink);resize:vertical}
.note:focus,.oh input:focus-visible,#copy:focus-visible,.themes button:focus-visible{outline:3px solid var(--gold);outline-offset:2px}
.dv{display:grid;grid-template-columns:minmax(0,1fr) 280px;gap:16px;align-items:start}
.cap{font-size:12px;color:var(--mute);margin:0 0 4px}
.w{display:grid;grid-template-columns:48px 150px minmax(0,1fr);grid-template-rows:minmax(0,1fr) auto;border-radius:14px;overflow:hidden;background:var(--glow);border:1px solid var(--line);box-shadow:0 10px 30px rgba(0,0,0,.12);font-size:14px;min-height:260px}
.rl{grid-row:1/3;background:var(--rail)}
.sd{background:var(--side);color:#dcecea;padding:12px 10px;display:flex;flex-direction:column;gap:4px;font-size:13px}
.sd span{padding:5px 8px;border-radius:7px}.sd span.on{background:rgba(233,185,73,.18);color:#f3d27a}
.mn{background:var(--win);padding:14px;display:flex;flex-direction:column;gap:10px}
.st{grid-column:2/4;display:flex;flex-wrap:wrap;gap:6px 18px;padding:6px 14px;font-size:12px;background:light-dark(rgba(255,255,255,.6),rgba(7,21,26,.7));border-top:1px solid var(--line);color:var(--mute)}.st b{color:var(--teal)}
.ph{border:8px solid #0b1a1e;border-radius:30px;background:var(--glow);overflow:hidden;font-size:12px;box-shadow:0 10px 24px rgba(0,0,0,.18)}
.ph .pt{display:flex;justify-content:space-between;padding:6px 14px 2px;font-size:11px;color:var(--mute)}
.ph .pb{background:var(--win);margin:4px;border-radius:18px;padding:8px;display:flex;flex-direction:column;gap:6px;min-height:230px}
.btns{display:flex;flex-wrap:wrap;gap:8px}
.btn{border:0;border-radius:9px;padding:6px 12px;min-height:32px;background:var(--gold);color:var(--ongold);font-weight:600;white-space:nowrap;display:inline-flex;align-items:center}
.btn.g{background:transparent;color:var(--ink);border:1px solid var(--line)}.btn.r{background:var(--coral);color:#fff}
.bub{border-radius:12px;padding:7px 10px;max-width:92%;line-height:1.5}.bub.me{background:var(--gold2);align-self:flex-end}.bub.ai{background:var(--soft)}
.ar{font-family:"IBM Plex Sans Arabic","IBM Plex Sans",sans-serif}
.card{border:1px solid var(--line);border-radius:12px;padding:9px 11px;background:var(--win);display:flex;flex-direction:column;gap:6px}
.card.ask{border-color:var(--gold);background:var(--gold2)}.card.warn{border-color:var(--coral);background:var(--coral2)}
.row{display:flex;flex-wrap:wrap;gap:6px 12px;align-items:center;justify-content:space-between}
.chip{border:1px solid var(--teal);color:var(--teal);border-radius:999px;padding:1px 9px;font-size:12px;white-space:nowrap}
.mono{font-family:ui-monospace,Consolas,monospace;font-size:12px}
.del{color:var(--coral);text-decoration:line-through}.add{color:var(--teal)}
table.m{border-collapse:collapse;font-size:13px;width:100%}table.m th,table.m td{padding:5px 8px;border-bottom:1px solid var(--line);text-align:start;vertical-align:top}
table.m th{font-weight:600;color:var(--mute);font-size:12px}table.m td.n{text-align:end;white-space:nowrap}
.tw{overflow-x:auto}
details.rs{margin-top:40px;background:var(--win);border:1px solid var(--line);border-radius:12px;padding:12px 16px}details.rs summary{font-weight:600;cursor:pointer;font-size:18px}
.pickbar{position:fixed;inset-inline:0;bottom:0;background:light-dark(rgba(255,255,255,.96),rgba(8,20,23,.96));border-top:1px solid var(--line);padding:10px max(4vw,16px);display:flex;flex-wrap:wrap;gap:10px;align-items:center;z-index:5;backdrop-filter:blur(10px)}
.pickbar .txt{flex:1 1 16em;font-size:14px;max-height:3.2em;overflow:auto;white-space:pre-wrap}
#copy{min-height:44px}#fallback{display:none;width:100%;min-height:80px;font:14px/1.4 inherit;font-family:inherit}
.sample{font-size:13px;color:var(--mute);margin-top:24px;max-width:90ch}
.themes{display:flex;gap:6px;margin-top:14px}.themes button{border:1px solid var(--line);background:var(--win);color:var(--ink);border-radius:999px;padding:4px 12px;min-height:34px}
.themes button[aria-pressed=true]{background:var(--gold);color:var(--ongold);border-color:var(--gold)}
.ord{width:64px;min-height:40px;font:16px inherit;font-family:inherit;border:1px solid var(--line);border-radius:8px;background:var(--win);color:var(--ink);padding:4px 8px}
.two{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:12px;align-items:start}
@media(max-width:1000px){.dv{grid-template-columns:minmax(0,1fr)}.ph{max-width:300px}}
@media(max-width:700px){.two{grid-template-columns:minmax(0,1fr)}}
@media(max-width:760px){.w{grid-template-columns:40px minmax(0,1fr)}.sd{display:none}.st{grid-column:2/3}}
@media(prefers-reduced-motion:no-preference){.opt{transition:background .2s}}
"""

SIDE = ["Chat", "Libraries", "PDF", "Transcriber", "Automations", "Files", "Settings"]


def win(active, main, status="Engine <b>ready</b> · Big brain loaded · Phone <b>on Wi-Fi</b>"):
    side = "".join(f'<span class="{"on" if s == active else ""}">{s}</span>' for s in SIDE)
    return f'<p class="cap">Desktop</p><div class="w"><div class="rl"></div><div class="sd">{side}</div><div class="mn">{main}</div><div class="st">{status}</div></div>'


def phone(body, title="Super App"):
    return f'<div><p class="cap">Phone</p><div class="ph"><div class="pt"><span>09:41</span><span>{title}</span><span>●●●</span></div><div class="pb">{body}</div></div></div>'


def page(spec):
    secs, order = [], []
    for s in spec["sections"]:
        opts = []
        for o in s["options"]:
            order.append(o["code"])
            nums = "".join(f'<span class="num {c}"><b>{v}</b>{E(t)}</span>' for v, t, c in o.get("nums", []))
            extra = ""
            if spec.get("order_box"):
                extra = f'<label style="font-size:15px;display:flex;gap:8px;align-items:center">Order <input class="ord" type="number" min="1" max="20" inputmode="numeric" data-o="{o["code"]}" aria-label="Order for {o["code"]}"></label>'
            mock = f'<div class="dv"><div>{o["desk"]}</div>{o.get("phone", "")}</div>' if o.get("desk") else ""
            opts.append(f'''<div class="opt"><div class="oh"><label><input type="checkbox" data-c="{o['code']}"> <span class="code">{o['code']}</span> {E(o['title'])}</label>{'<span class="rec">Recommended</span>' if o.get('rec') else ''}{extra}</div>
<p class="od">{o['desc']}</p>{f'<div class="nums">{nums}</div>' if nums else ''}{mock}
<textarea class="note" data-n="{o['code']}" placeholder="Your note on {o['code']} (optional)" aria-label="Note on {o['code']}"></textarea></div>''')
        secs.append(f'<h2>{E(s["h2"])}</h2><p class="gd">{s["guide"]}</p>' + "".join(opts))
    facts = "".join(f'<div class="fact"><b>{b}</b>{t}</div>' for b, t in spec["facts"])
    js = """{
const KEY=%s,ORDER=%s;
let ans={};try{ans=JSON.parse(localStorage.getItem(KEY)||"{}")}catch(e){}
const save=()=>{try{localStorage.setItem(KEY,JSON.stringify(ans))}catch(e){}};
const upd=(c,k,v)=>{ans[c]={...(ans[c]||{}),[k]:v};save();bar()};
document.querySelectorAll("[data-c]").forEach(el=>{el.checked=!!ans[el.dataset.c]?.on;el.addEventListener("change",e=>upd(e.target.dataset.c,"on",e.target.checked))});
document.querySelectorAll("[data-n]").forEach(el=>{el.value=ans[el.dataset.n]?.note||"";el.addEventListener("input",e=>upd(e.target.dataset.n,"note",e.target.value))});
document.querySelectorAll("[data-o]").forEach(el=>{el.value=ans[el.dataset.o]?.ord||"";el.addEventListener("input",e=>upd(e.target.dataset.o,"ord",e.target.value))});
function pickText(){return ORDER.filter(k=>ans[k]&&(ans[k].on||ans[k].note||ans[k].ord)).sort((a,b)=>(+ans[a].ord||99)-(+ans[b].ord||99)).map(k=>(ans[k].ord?"#"+ans[k].ord+" ":"")+(ans[k].on?k:k+" (note only)")+(ans[k].note?": "+ans[k].note.trim():"")).join("\\n")}
function bar(){const t=pickText();document.getElementById("picked").textContent=t||%s;document.getElementById("copy").textContent="Copy my picks"}
document.getElementById("copy").addEventListener("click",()=>{const t=pickText()||"No picks yet";const fb=document.getElementById("fallback");const show=()=>{fb.style.display="block";fb.value=t;fb.focus();fb.select()};try{navigator.clipboard.writeText(t).then(()=>{document.getElementById("copy").textContent="Copied ✓";setTimeout(bar,1500)},show)}catch(e){show()}});
let th="auto";try{th=localStorage.getItem(KEY+"_theme")||"auto"}catch(e){}
const setTh=v=>{th=v;if(v==="auto")document.documentElement.removeAttribute("data-theme");else document.documentElement.dataset.theme=v;document.querySelectorAll("[data-th]").forEach(b=>b.setAttribute("aria-pressed",String(b.dataset.th===v)));try{localStorage.setItem(KEY+"_theme",v)}catch(e){}};
document.querySelectorAll("[data-th]").forEach(b=>b.addEventListener("click",()=>setTh(b.dataset.th)));setTh(th);
%s
bar();
}""" % (json.dumps(spec["key"]), json.dumps(order), json.dumps(spec["hint"]), spec.get("js", ""))
    return f'''<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{E(spec["title"])}</title>
<meta name="claude:search" content="{E(spec["search"])}">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=IBM+Plex+Sans:wght@400;500;600;700&family=IBM+Plex+Sans+Arabic:wght@400;500;600;700&display=swap">
<style>
/* VOICE a product mock-up page in the app's agreed look (N5, same as shortcut_options.html)
   IDEA {E(spec["idea"])}
   PICTURE each option drawn as the real app screen (desktop + phone), Ali's own examples
   COLOUR and TYPE N5: white glass + gold by day, Nile teal-black by night; coral = needs Ali / risky; IBM Plex Sans (+ Arabic)
   LAYOUT question groups, each option = checkbox header + facts + mock-ups + note; sticky picks bar */
{CSS}</style>
</head>
<body>
<div class="band"><div class="wrap">
  <h1>{E(spec["h1"])}</h1>
  <p class="lead">{spec["lead"]}</p>
  <div class="themes" role="group" aria-label="Theme"><button data-th="auto">Auto</button><button data-th="light">Light</button><button data-th="dark">Dark</button></div>
  <div class="facts">{facts}</div>
  {"".join(secs)}
  {spec.get("research", "")}
  <p class="sample">{spec["sample"]}</p>
</div></div>
<div class="pickbar"><div class="txt" id="picked"></div><button class="btn" id="copy">Copy my picks</button><textarea id="fallback" readonly aria-label="Picks"></textarea></div>
<script>
{js}
</script>
</body>
</html>
'''


SPECS = []
exec(open(os.path.join(HERE, "_phase56_pages.py"), encoding="utf-8").read())

if __name__ == "__main__":
    for spec in SPECS:
        with open(os.path.join(HERE, spec["file"]), "w", encoding="utf-8") as f:
            f.write(page(spec))
        print("wrote", spec["file"])
