#!/usr/bin/env python3
"""Builds mockups/erp_options.html: the Super App enters things into Ali's ERP website like an employee (2026-12-12).
Same sample in every option: 3 crane-hire invoices from delivery notes; every total re-worked here (asserts)."""
import pathlib, re, sys
HERE = pathlib.Path(__file__).parent
head = (HERE.parent / "mockups" / "duet_head.html").read_text(encoding="utf-8")
out = pathlib.Path(sys.argv[1])
SIDE = ["Chat", "Needs you", "Automations", "Your tasks", "Settings"]
def laptop(main, on="Your tasks", status="Engine ready · ERP site: signed in as you"):
    sd = "".join(f'<span class="{"on" if s == on else ""}">{s}</span>' for s in SIDE)
    return f'<div><p class="cap">Laptop</p><div class="w"><div class="rl"></div><div class="sd">{sd}</div><div class="mn">{main}</div><div class="st">{status}</div></div></div>'
def phone(body):
    return f'<div><p class="cap">Phone</p><div class="ph"><div class="pt"><span>18:02</span><span>Super App</span><span>●●●</span></div><div class="pb">{body}</div></div></div>'
def opt(code, title, desc, lap, ph, rec=False, nums=""):
    r = '<span class=rec>Recommended</span>' if rec else ""
    n = f'<div class="nums">{nums}</div>' if nums else ""
    return (f'<div class="opt"><div class="oh"><label><input type="checkbox" data-c="{code}"> <span class="code">{code}</span> {title}</label>{r}</div>'
            f'<p class="od">{desc}</p>{n}<div class="dv">{lap}{ph}</div>'
            f'<textarea class="note" data-n="{code}" placeholder="Your note on {code} (optional)" aria-label="Note on {code}"></textarea></div>')
def q(code, title, desc):
    return (f'<div class="opt"><div class="oh"><label><input type="checkbox" data-c="{code}"> <span class="code">{code}</span> {title}</label></div>'
            f'<p class="od">{desc}</p><textarea class="note" data-n="{code}" placeholder="Note on {code}: the address, what you enter there (optional)" aria-label="Note on {code}"></textarea></div>')

# the sample: 3 invoices for crane hire, VAT 14 %
ROWS = [("INV-2026-0418", "Sokhna Port Co.", "Liebherr LTM 1100", 6, 18_500),
        ("INV-2026-0419", "Orascom site 7", "Grove GMK5250L", 3, 32_000),
        ("INV-2026-0420", "El-Sewedy Cables", "XCMG QY50", 10, 7_250)]
calc = []
for no, cust, crane, days, rate in ROWS:
    net = days * rate; vat = net * 14 // 100; calc.append((no, cust, crane, days, rate, net, vat, net + vat))
assert [c[5] for c in calc] == [111_000, 96_000, 72_500]
assert [c[6] for c in calc] == [15_540, 13_440, 10_150]
assert [c[7] for c in calc] == [126_540, 109_440, 82_650]
TOTAL = sum(c[7] for c in calc); assert TOTAL == 318_630
f = lambda n: f"{n:,}"
def table(status=None):
    st = status or ["", "", ""]
    rows = "".join(f'<tr><td>{c[0]}</td><td>{c[1]}</td><td>{c[2]}</td><td class="r">{c[3]} × {f(c[4])}</td><td class="r">{f(c[7])}</td><td>{st[i]}</td></tr>' for i, c in enumerate(calc))
    return (f'<table class="mt"><tr><th>Invoice</th><th>Customer</th><th>Crane</th><th class="r">Days × rate</th><th class="r">With VAT 14 %</th><th></th></tr>{rows}'
            f'<tr><td colspan="4"><b>Total · 3 invoices</b></td><td class="r"><b>{f(TOTAL)} EGP</b></td><td></td></tr></table>')
ERPFORM = ('<div class="card"><b>Your ERP · New sales invoice</b><span>Customer: <u>Sokhna Port Co.</u></span><span>Item: <u>Crane hire · Liebherr LTM 1100</u></span>'
           '<span>Qty (days): <u>6</u> · Rate: <u>18,500</u></span><span>VAT 14 %: <u>15,540</u> · Total: <u>126,540</u></span><span class="chip">typed by the Super App · not saved yet</span></div>')

parts = ['<h2>ES · Where the things to enter come from</h2><p class="od">Same sample everywhere: 3 crane-hire invoices to enter into your ERP. Net 111,000 + 96,000 + 72,500 = 279,500; VAT 14 % 15,540 + 13,440 + 10,150 = 39,130; total <b>318,630 EGP</b>.</p>']
parts.append(opt("ES1", "You say it in the chat", "“Enter an invoice: Sokhna Port, LTM 1100, 6 days at 18,500.” The AI understands; code works out VAT and the total before anything is typed.",
    laptop('<div class="card"><span class="gd">You: enter an invoice for Sokhna Port, LTM 1100, 6 days at 18,500</span><b>I’ll enter this in your ERP:</b><span>6 × 18,500 = 111,000 · VAT 15,540 · total <b>126,540 EGP</b> ✓ checked by code</span><div class="btns"><span class="btn">Enter it</span><span class="btn g">Edit</span></div></div>', on="Chat"),
    phone('<div class="card"><span class="gd">You: invoice Sokhna Port, LTM 1100, 6 days × 18,500</span><b>126,540 EGP ✓</b><span class="btn g">Enter it</span></div>')))
parts.append(opt("ES2", "From an Excel sheet (your OneDrive folder)", "Point at a sheet (e.g. “Delivery notes Dec”); each new row becomes one entry. Rows already entered are remembered and never entered twice.",
    laptop('<div class="card"><b>From Excel · Delivery notes Dec.xlsx › Sheet1</b>' + table(["new", "new", "new"]) + '<span class="chip">3 new rows · 41 already entered (skipped)</span></div>'),
    phone('<div class="card"><b>3 new rows in Excel</b><span>318,630 EGP</span><span class="btn g">Review</span></div>')))
parts.append(opt("ES3", "From papers: a photo or PDF of a delivery note", "Take a photo or drop the PDF; the AI reads it, code checks the sums on the paper, then it becomes an entry. A number it can’t read clearly is asked, never guessed.",
    laptop('<div class="card"><b>Delivery note (photo) → invoice</b><span>Customer: Sokhna Port Co. · LTM 1100 · 6 days</span><span>Rate 18,500 · total on the paper 111,000 ✓ (6 × 18,500)</span><span class="chip warn">Can’t read the PO number clearly: 45?1 — type it</span></div>', on="Chat"),
    phone('<div class="card"><b>📷 Delivery note</b><span>6 days × 18,500 = 111,000 ✓</span><span class="chip warn">PO number?</span></div>')))
parts.append(opt("ES4", "From Gmail", "An email with an order or a delivery note (attachment) becomes a ready entry in Needs you; nothing is entered until you say so.",
    laptop('<div class="card"><b>Needs you · from Gmail</b><span>Orascom: “confirming 3 days GMK5250L at 32,000”</span><span>→ invoice 96,000 + VAT 13,440 = <b>109,440</b> ✓</span><div class="btns"><span class="btn">Enter in ERP</span><span class="btn g">Not now</span></div></div>', on="Needs you"),
    phone('<div class="card"><b>From Gmail · Orascom</b><span>109,440 EGP ✓</span><span class="btn g">Enter in ERP</span></div>')))
parts.append(opt("ES5", "All of these", "ES1–ES4 together: whatever the source, the same review table and the same checks.",
    laptop('<div class="card"><b>To enter · 3</b><span>Chat · Excel row 45 · Gmail (Orascom)</span><span>Total 318,630 EGP ✓</span></div>'),
    phone('<div class="card"><b>To enter · 3</b><span>318,630 EGP</span></div>'), rec=True))

parts.append('<h2>EM · How it learns your ERP’s screens</h2><p class="od">It uses the app’s browser with your own sign-in (Settings → Sites), the same as the supplier portal.</p>')
parts.append(opt("EM1", "The AI finds the boxes by itself each time", "It reads the page and picks “Customer”, “Qty”, “Rate” by their labels. Nothing to set up; slower, and a renamed box can confuse it (it then stops and asks).",
    laptop('<div class="card"><b>Reading the ERP page…</b><span>Found: Customer · Item · Qty · Rate · Save</span><span class="chip">15 steps max per go</span></div>'),
    phone('<div class="card"><span>Reading the ERP page…</span></div>')))
parts.append(opt("EM2", "Show it once, it repeats like an employee", "You enter ONE invoice yourself while it watches (Record). It saves the steps as a recipe (“Sales → New invoice → Customer → …”). After that it repeats the recipe for every row, fast; the AI only steps in if the page looks different.",
    laptop('<div class="card"><div class="row"><b>● Recording · New sales invoice</b><span class="btn g">Stop</span></div><span>1. click Sales</span><span>2. click New invoice</span><span>3. type Customer ← <i>customer</i></span><span>4. type Qty ← <i>days</i></span><span>5. type Rate ← <i>rate</i></span><span>6. click Save (asks you)</span></div>'),
    phone('<div class="card"><b>Recipe: New sales invoice</b><span>6 steps · learned 12 Dec</span></div>'), rec=True))

parts.append('<h2>EK · How much it does without asking</h2><p class="od">Always: it never pays, never types a password itself (a saved one is typed only by code, only on its own site), never deletes.</p>')
parts.append(opt("EK1", "It fills the form; you press Save yourself", "Safest and slowest: it types everything and stops; you look and press the ERP’s Save.",
    laptop(ERPFORM), phone('<div class="card"><b>Filled, waiting for you</b><span>Open the laptop to press Save</span></div>')))
parts.append(opt("EK2", "It asks Yes before every Save", "Each invoice: it fills, shows what it typed, and waits for your Yes (laptop or phone).",
    laptop(ERPFORM + '<div class="card"><b>Save invoice 1 of 3 in your ERP?</b><span>Sokhna Port Co. · 126,540 EGP</span><div class="btns"><span class="btn">Yes, save</span><span class="btn g">No</span></div></div>'),
    phone('<div class="card"><b>Save in ERP?</b><span>Sokhna Port · 126,540 EGP</span><div class="btns"><span class="btn">Yes</span><span class="btn g">No</span></div></div>')))
parts.append(opt("EK3", "One OK for the whole batch", "You see the full table first (sums checked by code). One OK, then it enters them one by one; it stops at the first problem and tells you which row.",
    laptop('<div class="card"><b>Enter these 3 in your ERP?</b>' + table() + '<div class="btns"><span class="btn">OK, enter all 3</span><span class="btn g">Edit</span></div></div>'),
    phone('<div class="card"><b>Enter 3 invoices?</b><span>318,630 EGP ✓</span><div class="btns"><span class="btn">OK all</span><span class="btn g">Open</span></div></div>'), rec=True,
    nums='<span class="num good"><b>318,630</b>= 126,540 + 109,440 + 82,650</span>'))

parts.append('<h2>EC · Checking what it entered</h2>')
parts.append(opt("EC1", "It reads every saved record back and compares it", "After each Save it opens the record in the ERP and code compares every field with the source (customer, days, rate, VAT, total). A difference is shown in coral with both values; nothing is fixed silently.",
    laptop('<div class="card"><b>Entered · checked against the ERP</b>' + table(["✓ saved · matches", "✓ saved · matches", "✗ ERP shows 82,560"]) + '<span class="chip warn">INV-2026-0420: ERP total 82,560 ≠ 82,650 (the ERP rounded VAT). Open it</span></div>'),
    phone('<div class="card"><b>2 ✓ · 1 differs</b><span class="chip warn">INV-0420: 82,560 ≠ 82,650</span><span class="btn g">Open</span></div>'), rec=True))

parts.append('<h2>ET · When it works</h2>')
parts.append(opt("ET1", "Only when you ask", "You say “enter today’s delivery notes”, it does it.",
    laptop('<div class="card"><span class="gd">You: enter today’s delivery notes in the ERP</span><span>3 found · 318,630 EGP ✓</span></div>', on="Chat"),
    phone('<div class="card"><span class="gd">You: enter today’s delivery notes</span></div>')))
parts.append(opt("ET2", "A daily task, like an employee’s shift", "In Your tasks: “Every working day 18:00: enter today’s delivery notes into the ERP.” It prepares the batch, asks as you chose in EK, and reports in Needs you.",
    laptop('<div class="card"><div class="row"><b>ERP: enter today’s delivery notes</b><span class="chip">Egypt working days · 18:00</span></div><span>Last run today 18:00 · 3 entered · 2 ✓ 1 differs</span></div>'),
    phone('<div class="card"><b>ERP task · 18:00</b><span>3 entered · 1 needs you</span></div>'), rec=True))

parts.append('<h2>EQ · Your ERP (so it is built for the real one)</h2><p class="od">Tick yours and write its address and what you enter there in the note. A web ERP works; a Windows-only ERP program goes through PC control instead.</p>')
for code, name in [("EQ1", "Odoo"), ("EQ2", "SAP (web / Fiori)"), ("EQ3", "ERPNext"), ("EQ4", "Microsoft Dynamics 365"), ("EQ5", "Our own / another ERP website"), ("EQ6", "A Windows ERP program (not a website)")]:
    parts.append(q(code, name, ""))

body = ('<div class="band"><div class="wrap"><h1>Your ERP: the app enters things like an employee</h1>'
        '<p class="lead">Yes, it can. The app already opens your sites with your own sign-in and can click and type (website actions, built today). This page is how it should work for your ERP. Tick one or more per group, add notes, press <b>Copy my picks</b>.</p>'
        '<div class="themes" role="group" aria-label="Theme"><button data-th="auto">Auto</button><button data-th="light">Light</button><button data-th="dark">Dark</button></div>'
        '<div class="facts"><div class="fact"><b>Asks first</b>every Save (or one OK per batch)</div><div class="fact"><b>Never</b>pays, deletes, or types a password itself</div><div class="fact"><b>Example</b>3 invoices · 318,630 EGP</div></div>'
        + "".join(parts) +
        '<p class="sample">Sample: customers, invoices and numbers are made up to show the screens; the sums are real and checked.</p></div></div>')
extra_css = '.mt{width:100%;border-collapse:collapse;font-size:12px}.mt td,.mt th{padding:3px 4px;border-bottom:1px solid color-mix(in srgb,currentColor 15%,transparent);text-align:start}.mt .r{text-align:end;white-space:nowrap}'
codes = re.findall(r'data-c="([A-Z]+\d)"', body)
order = ", ".join(f'"{c}"' for c in codes)
src = (HERE / "mock_attune_test.py").read_text(encoding="utf-8")
script = re.search(r"script = '''(.*?)''' % order", src, re.S).group(1).replace('"attune_test_picks"', '"erp_picks"') % order
script = script.replace("\\\\n", "\\n")
html = head + extra_css + "\n</style></head><body>" + body + script
html = re.sub(r'<title>.*?</title><meta name="claude:search" content="[^"]*">', '<title>Your ERP: the app enters things like an employee</title><meta name="claude:search" content="Options for a desktop assistant that enters invoices into a web ERP like an employee: where the data comes from, learning the screens, how much it does without asking, checking each saved record, and daily runs; each option with a laptop and phone mock-up, a checkbox and a note.">', html, count=1)
out.write_text(html, encoding="utf-8")
print(len(codes), "options")
