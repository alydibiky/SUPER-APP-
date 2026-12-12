#!/usr/bin/env python3
"""Builds mockups/duet_combined.html: Ali's Duet picks (DW1, DS1-DS5, DA1, DQ1, DL1+DL2) in one design + What I understood."""
import pathlib, re, sys
ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.argv = [sys.argv[0], str(ROOT / "mockups" / "_duet_tmp.html")]
import importlib.util
spec = importlib.util.spec_from_file_location("m", ROOT / "scripts" / "mock_duet.py"); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
(ROOT / "mockups" / "_duet_tmp.html").unlink()
L, P, msg = m.laptop, m.phone, m.msg

thread = (m.M_RFQ + m.M_INV + m.M_INS
  + msg("2 new support messages", "Attune", "1 answered from an approved answer (14 of the first 20 you check). 1 is new: I drafted a reply.", ("Show the draft", "Not now", "Stop telling me this"))
  + msg("Supplier portal", "Website", "Spare-parts order #5531 shipped; arrives Sunday 13 Dec.", ("Open the page", "OK"), cls="card")
  + '<div class="bub me">send the reminder but make it softer</div>'
  + '<div class="bub ai">Done: softer wording, same numbers (48,450 EGP). It is waiting for your Yes below, I have not sent it.</div>'
  + '<div class="card ask"><div class="row"><b>Waiting for your Yes</b><span class="chip">Gmail · send</span></div><span>To: accounts@deltasteel.example · “Gentle reminder: INV-2026-0212”</span><div class="btns"><span class="btn">Yes, send</span><span class="btn g">No</span></div></div>')
settings = ('<div class="card"><b>Assistant</b><span>On · checks Gmail and Attune every 15 min; files and Excel when they change; websites at the times you set</span></div>'
  '<div class="card"><b>Watching</b><span>✓ Gmail · ✓ Excel folder (money) · ✓ Papers and files · ✓ Attune · ✓ 1 website (supplier portal, 09:00)</span></div>'
  '<div class="card"><b>Quiet times (Egypt time)</b><span>Every night 23:00 → 07:00 · Friday 11:30 → 13:30 · urgent still comes</span></div>'
  '<div class="card"><b>What I learned · 4</b><span>✎ You: Don\'t tell me about newsletters</span><span>✎ You: Late invoices only after 7 days</span>'
  '<span>✦ Learned: Supplier “shipped” notices → once a day (you opened 0 of the last 5) <span class="btn g">Keep</span> <span class="btn g">Remove</span></span>'
  '<span>✦ Learned: RFQs from Nile Build are urgent (you answered 4 of 4 within an hour) <span class="btn g">Keep</span> <span class="btn g">Remove</span></span></div>')
design = ('<h2>The combined design</h2><p class="od">“Needs you” thread (DW1) fed by 5 sources (DS1–DS5); it prepares, you decide (DA1); quiet times (DQ1); rules you make plus rules it learns, all visible (DL1 + DL2).</p>'
  '<div class="dv">' + L(thread) + P(m.M_RFQ + m.M_INV) + '</div>'
  '<div class="dv" style="margin-top:16px">' + L(settings, on="Settings", status="Assistant <b>on</b> · watching 5 sources") + P('<div class="card"><b>Quiet until 07:00</b><span class="gd">3 waiting · one message at 07:00</span></div><div class="card"><b>Rule learned</b><span>Supplier “shipped” notices → once a day</span><span class="btn g">Remove</span></div>') + '</div>')

U = [("DU-U1", "A “Needs you” thread on the laptop (side bar) and the phone. The app writes first; each message says what it noticed, where (Gmail, Excel, Files, Attune, a website — tap to open it), what it already prepared, and buttons. You can also answer in words or voice, like chatting with Claude."),
 ("DU-U2", "It watches what you ticked: Gmail (new mails needing an answer: RFQs, questions, payments), the Excel folder (invoices past due, payments in), papers and files (insurance, licences, inspections ending; new files), Attune support messages, and websites you add with your own sign-in."),
 ("DU-U3", "Websites (DS5) need the in-app browser that signs in like Claude in Chrome (LC1, already approved). I build that as part of this; until it is ready that source shows “coming”."),
 ("DU-U4", "It prepares, you decide (DA1): it drafts the quote, the reminder, the reply. Sending, paying, signing and deleting always wait for your Yes (the action gate); a Yes from the phone runs once."),
 ("DU-U5", "Quiet 23:00–07:00 every night and Friday 11:30–13:30, Egypt time. Urgent ones still come (you choose what is urgent). What waited arrives at 07:00 as one message."),
 ("DU-U6", "Learning (DL1 + DL2): “Stop telling me this” adds a rule in your words. It also learns by itself from what you open, answer and ignore, but every learned thing is written as a rule (✦ Learned) with the reason and numbers, so you can Keep or Remove it — like Claude's memory. Code applies the rules exactly."),
 ("DU-U7", "Like Claude in everything: same chat look, it explains what it did and why, shows where each fact came from, asks before acting, and a skill or tool it uses shows as a chip."),
 ("DU-U8", "Private: the AI runs on the laptop; it reads only what you ticked; nothing is sent by itself. One switch turns the whole assistant off."),
 ("DU-U9", "How often: Gmail and Attune every 15 minutes, files and Excel when they change, websites at the times you set. Numbers in drafts (money, VAT, dates) are checked by code before you see them.")]
ui = "".join(f'<div class="opt"><div class="oh"><label><input type="checkbox" data-c="{c}"> <span class="code">{c}</span></label></div><p class="od" style="color:var(--ink)">{t}</p><textarea class="note" data-n="{c}" placeholder="Your note on {c} (optional)" aria-label="Note on {c}"></textarea></div>' for c, t in U)
ui += '<div class="opt"><div class="oh"><label><input type="checkbox" data-c="DU-OK"> <span class="code">DU-OK</span> OK, build exactly this</label></div><textarea class="note" data-n="DU-OK" placeholder="Anything to change first? (optional)" aria-label="Note on OK"></textarea></div>'

page = (m.ROOT if hasattr(m, "ROOT") else None)
src = (ROOT / "mockups" / "duet_options.html").read_text(encoding="utf-8")
head = src.split("<body>")[0]
script = src[src.index('<div class="pickbar">'):]
codes = [c for c, _ in U] + ["DU-OK"]
script = re.sub(r'const KEY="duet_picks",ORDER=\[[^\]]*\]', 'const KEY="duet_combined",ORDER=[' + ", ".join(f'"{c}"' for c in codes) + "]", script)
script = script.replace("Tick one DW, the DS you want, one DA, DQ and DL, add notes, then press Copy.", "Tick each line you agree with, add notes, tick OK, then press Copy.")
body = ('<div class="band"><div class="wrap"><h1>Your assistant writes first: what I understood</h1>'
  '<p class="lead">Your picks: <b>DW1, DS1, DS2, DS3, DS4, DS5, DA1, DQ1, DL1 + DL2</b>, and your note: “Most important is to be like Claude in everything”. Below is the one design, then each thing I will build. Tick the lines you agree with, add notes, tick OK.</p>'
  '<div class="themes" role="group" aria-label="Theme"><button data-th="auto">Auto</button><button data-th="light">Light</button><button data-th="dark">Dark</button></div>'
  + design + '<h2>What I understood</h2>' + ui +
  '<p class="sample">Sample: clients, invoice and dates are examples (42,500 + VAT 14 % 5,950 = 48,450 EGP; due 2 Dec, 9 days late on 11 Dec; insurance 18 Dec = 7 days away). Learned-rule numbers are examples too.</p></div></div>')
(ROOT / "mockups" / "duet_combined.html").write_text(head.replace("<title>Duet options</title>", "<title>Duet combined</title>") + "<body>" + body + script, encoding="utf-8")
print("ok", len(codes))
