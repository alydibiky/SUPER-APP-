"""Options page for X1 Sign documents (Ali's order: first extra; its seal engine is app/sidecar/pdf/seal.py, Lesson 100).
  python3 mockups/_sign_options.py   → writes mockups/sign_options.html
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _phase56_build as B  # noqa: E402

win, phone = B.win, B.phone

days, rate = 6, 45000
sub = days * rate
vat = sub * 14 // 100
total = sub + vat
assert (sub, vat, total) == (270000, 37800, 307800)
money = f"{days} days × {rate:,} = {sub:,} EGP + 14 % VAT {vat:,} = <b>{total:,} EGP</b>"

SIG = ('<svg viewBox="0 0 160 50" width="150" height="46" aria-label="signature"><path d="M6 36 C 18 6, 26 6, 28 30 S 40 44, 48 22 S 60 4, 66 30 '
       'C 70 42, 78 40, 84 24 C 90 12, 96 14, 98 28 C 100 38, 110 36, 118 20 M 112 30 C 124 28, 140 26, 154 22" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/></svg>')


def pdf_page(extra="", sig_here=True, mark=""):
    line = f'<div style="color:var(--teal)">{SIG}</div>' if sig_here else '<div style="height:46px;border:2px dashed var(--gold);border-radius:8px;display:grid;place-items:center;font-size:12px;color:var(--gold)">Sign here?</div>'
    return (f'<div class="card" style="background:#fff;color:#1b2b2e;max-width:360px">{mark}<b>Crane hire agreement · Delta Steel</b>'
            f'<span style="font-size:12px">Terex AC 100 · 17–22 Dec 2026 · {money}</span>'
            '<span style="font-size:12px;color:#5b6d70">Page 4 of 4</span>'
            f'<div class="row" style="align-items:flex-end"><span style="font-size:12px">Signature (lessor):</span>{line}</div>{extra}</div>')


draw_desk = win("PDF", '<div class="two">'
                f'<div class="card"><b>Your signature</b><div style="border:1px solid var(--line);border-radius:10px;padding:10px;color:var(--ink)">{SIG}</div>'
                '<span style="font-size:12px;color:var(--mute)">Draw with the pen or your finger on the screen.</span>'
                '<div class="btns"><span class="btn">Save</span><span class="btn g">Clear</span></div></div>'
                + pdf_page() + '</div>')
draw_phone = phone(f'<div class="card"><b>Draw your signature</b><div style="border:1px solid var(--line);border-radius:10px;padding:8px">{SIG}</div><span class="btn">Send to the laptop</span></div>')
photo_desk = win("PDF", '<div class="card"><b>From a photo of your signature on paper</b><div class="row"><span class="chip">photo 2.1 MB</span><span>→ background removed, ink kept</span></div>'
                 f'<div style="background:#fff;border-radius:8px;padding:6px;color:#1b2b2e">{SIG}</div><div class="btns"><span class="btn">Use this</span><span class="btn g">Try again</span></div></div>')
type_desk = win("PDF", '<div class="card"><b>Typed</b><span style="font-family:cursive;font-size:28px">Ali</span><span style="font-size:12px;color:var(--mute)">Your name in a handwriting font.</span></div>')

place_ai = win("PDF", '<div class="two">'
               + pdf_page(sig_here=False) +
               '<div class="card ask"><b>I found the signature line on page 4 (“Signature (lessor)”).</b><span>Put your signature there?</span>'
               '<div class="btns"><span class="btn">Yes</span><span class="btn g">I’ll place it</span></div></div></div>')
place_drag = win("PDF", pdf_page(extra='<span style="font-size:12px;color:var(--mute)">Drag the signature to move it; corners to resize.</span>'))

trail_rows = [("9 Dec 2026, 10:41", "Created", "Ali", "4 pages"), ("9 Dec 2026, 10:42", "Signed", "Ali", "page 4"),
              ("9 Dec 2026, 10:45", "Sent", "Ali → Delta Steel", "by email, by you"), ("10 Dec 2026, 09:12", "Checked", "Ali", "same as signed")]
trows = "".join(f'<tr><td style="white-space:nowrap">{a}</td><td>{b}</td><td>{c}</td><td style="white-space:nowrap">{d}</td></tr>' for a, b, c, d in trail_rows)
short = "".join(f'<tr><td style="white-space:nowrap">{a.replace(" 2026,", ",")}</td><td>{x}</td><td>{d}</td></tr>' for a, x, c, d in trail_rows[:2])  # the page is added when sending: only Created + Signed exist then
trail_card = f'<div class="card"><b>Signing record</b><div class="tw"><table class="m"><tr><th>When</th><th>What</th><th>Who</th><th>Detail</th></tr>{trows}</table></div></div>'
trail_page = win("PDF", '<div class="two">' + pdf_page()
                 + f'<div class="card" style="background:#fff;color:#1b2b2e"><b>Page 5 · Signing record</b><span style="font-size:12px">Fingerprint of pages 1–4: 3f9a…c21e</span><div class="tw"><table class="m" style="font-size:11px">{short}</table></div></div></div>')
trail_app = win("PDF", '<div class="row"><b>Crane hire agreement · Delta Steel.pdf</b><span class="btn g">Signing record</span></div>' + trail_card)

ok_mark = '<div class="card" style="border-color:var(--teal);background:var(--teal2);color:var(--ink)"><b>✓ Same as signed</b><span style="font-size:12px">Signed by Ali, 9 Dec 2026 10:42 · 4 pages</span></div>'
bad_mark = '<div class="card warn" style="color:var(--ink)"><b>Changed after signing: page 2</b><span style="font-size:12px">Pages 1, 3, 4 are the same. Signed 9 Dec 2026 10:42.</span><span class="btn g">Show the signed copy</span></div>'
check_desk = win("PDF", '<div class="two">' + ok_mark + bad_mark + '</div>')
check_phone = phone(bad_mark)

SPEC = {
    "file": "sign_options.html", "key": "sign_options_picks",
    "title": "Sign documents: options",
    "search": "Options page for signing PDFs inside a desktop and phone assistant app: how the signature is made, how it is placed, how the signing record is kept, and how a changed file is flagged. Each option has a mock-up, a checkbox and a note, with a copy-my-picks bar.",
    "idea": "a signed contract with a tamper stamp: the page, the signature, the record of who did what",
    "h1": "Sign documents: how should it work?",
    "lead": "First of your extras (X1). The part that seals the file and keeps the record is already built and tested (Lesson 100). This page is the screen around it. Example: Delta Steel’s 4-page crane hire agreement, signed on page 4.",
    "facts": [("4 pages", "Delta Steel agreement"), (f"{total:,} EGP", f"{days} days × {rate:,} + 14 % VAT"), ("page 4", "where you sign"), ("0 wrong", "seal engine, 10,000 + held-out")],
    "hint": "Tick one or more in each group.",
    "sections": [
        {"h2": "1 · How you make your signature", "guide": "Made once, kept on the laptop only, used only when you press Sign.", "options": [
            {"code": "SG1", "title": "Draw it on the laptop screen", "rec": True, "desc": "With the pen or your finger on the PX13’s touch screen (or the mouse). Saved once; you can redraw it any time.", "desk": draw_desk, "phone": draw_phone},
            {"code": "SG2", "title": "A photo of your signature on paper", "desc": "Sign on white paper, take a photo (laptop or phone); the app removes the background and keeps the ink.", "desk": photo_desk},
            {"code": "SG3", "title": "Typed, in a handwriting font", "desc": "Fastest; looks less like you.", "desk": type_desk},
        ]},
        {"h2": "2 · How it goes on the page", "guide": "", "options": [
            {"code": "PL1", "title": "The AI finds the signature line; you say yes", "rec": True, "desc": "It reads the PDF, finds “Signature”, “التوقيع” or a signature box, and asks. If it finds none, you place it yourself.", "desk": place_ai},
            {"code": "PL2", "title": "You drag it where you want", "desc": "Drag, resize, and put it on more than one page if needed.", "desk": place_drag},
        ]},
        {"h2": "3 · The signing record (who, when, which pages)", "guide": "The record is key-signed, so a line changed or removed is caught (Lesson 100).", "options": [
            {"code": "RC1", "title": "Kept in the app only", "desc": "The PDF you send looks exactly as signed; the record is in the app (PDF → Signing record).", "desk": trail_app},
            {"code": "RC2", "title": "Also added as a last page of the PDF", "desc": "A “Signing record” page with the fingerprint, so the other side sees it too. The seal covers pages 1–4; the record page is added after.", "desk": trail_page},
            {"code": "RC3", "title": "RC1, and RC2 only when you tick “add the record page” on sending", "rec": True, "desc": "Normal contracts go clean; you add the page when it helps."},
        ]},
        {"h2": "4 · Opening a signed PDF later", "guide": "", "options": [
            {"code": "CK1", "title": "A line at the top: same, or changed with the page", "rec": True, "desc": "Green “Same as signed” or coral “Changed after signing: page 2”, with the signed copy one click away. A re-save with no change is not called changed.", "desk": check_desk, "phone": check_phone},
            {"code": "CK2", "title": "CK1, and check any PDF you drop on the app", "desc": "For example a copy Delta Steel sends back: the app compares it with the one you signed."},
        ]},
    ],
    "research": '<details class="rs"><summary>What a drawn signature is, legally (Egypt)</summary><p class="gd">A drawn signature with this seal is good for everyday agreements and shows clearly if the file was changed after signing. In Egypt, fully binding electronic signatures (the e-signature law, 2004) go through licensed providers with a certificate; the seal proves the file was not changed, not who signed. The screen will say this in one line when you sign.</p></details>',
    "sample": "Sample data: Delta Steel, the dates and the amounts are examples, not real records.",
}

if __name__ == "__main__":
    with open(os.path.join(B.HERE, SPEC["file"]), "w", encoding="utf-8") as f:
        f.write(B.page(SPEC))
    print("wrote", SPEC["file"])
