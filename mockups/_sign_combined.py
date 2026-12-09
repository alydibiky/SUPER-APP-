"""Combined page from Ali's Sign documents picks (2026-12-09): SG1 + SG2 + SG3, PL1 + PL2, RC3, CK1 + CK2.
  python3 mockups/_sign_combined.py   → writes mockups/sign_combined.html
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _phase56_build as B  # noqa: E402
import _sign_options as S  # noqa: E402

win, phone, SIG = B.win, B.phone, S.SIG

tabs = '<div class="btns"><span class="btn">Draw</span><span class="btn g">From a photo</span><span class="btn g">Type</span></div>'
saved = ('<div class="two"><div class="card"><div class="row"><b>Drawn</b><span class="chip">used last</span></div>'
         f'<div style="color:var(--ink)">{SIG}</div></div>'
         '<div class="card"><b>Typed</b><span style="font-family:cursive;font-size:26px">Ali</span></div></div>')
sig_desk = win("Settings", f'<div class="card"><b>Settings → My signature</b>{tabs}{saved}'
               '<span style="font-size:12px;color:var(--mute)">Kept on this laptop only. Used only when you press Sign; every use goes in the signing record.</span></div>')
sig_phone = phone(f'<div class="card"><b>Draw your signature</b><div style="border:1px solid var(--line);border-radius:10px;padding:8px">{SIG}</div>'
                  '<div class="btns"><span class="btn">Send to the laptop</span><span class="btn g">Photo of paper</span></div></div>')

place_desk = win("PDF", '<div class="two">' + S.pdf_page(sig_here=False)
                 + '<div class="card ask"><b>I found the signature line on page 4 (“Signature (lessor)”).</b><span>Put your drawn signature there?</span>'
                 '<div class="btns"><span class="btn">Yes</span><span class="btn g">I’ll place it</span></div>'
                 '<span style="font-size:12px">After it is placed you can drag it, resize it, or add it on another page.</span></div></div>')

send_desk = win("PDF", '<div class="card"><b>Send the signed agreement</b><span>Crane hire agreement · Delta Steel.pdf · 4 pages</span>'
                '<label style="display:flex;gap:8px;align-items:center"><input type="checkbox"> Add the signing record as page 5</label>'
                '<span style="font-size:12px;color:var(--mute)">Off by default. The seal covers pages 1–4 either way; the record stays in the app.</span>'
                '<div class="btns"><span class="btn">Send</span><span class="btn g">Cancel</span></div></div>')

drop_rows = [("Delta Steel agreement (their copy).pdf", "Your signed agreement with Delta Steel", "changed: page 2", "bad"),
             ("Delta Steel agreement.pdf", "Your signed agreement with Delta Steel", "same as signed", "good"),
             ("Nile Build quote.pdf", "Not a file you signed in the app", "—", "")]
drows = "".join(f'<tr><td>{a}</td><td>{b}</td><td style="color:var(--{"coral" if k == "bad" else "teal" if k == "good" else "mute"})">{c}</td></tr>' for a, b, c, k in drop_rows)
drop_desk = win("PDF", f'<div class="card"><b>Check PDFs</b><span style="font-size:12px;color:var(--mute)">Drop PDFs here: each is compared with the ones you signed.</span>'
                f'<div class="tw"><table class="m"><tr><th>File</th><th>Is it one you signed?</th><th>Result</th></tr>{drows}</table></div></div>')


def item(code, title, desc, desk="", ph=""):
    return {"code": code, "title": title, "desc": desc, "desk": desk, "phone": ph}


L = [
    item("SD1", "Three ways to make your signature, all kept (SG1 + SG2 + SG3)",
         "Settings → My signature: draw it on the screen (pen, finger or mouse), make it from a photo of your signature on paper (background removed), or type it in a handwriting font. Keep one or more; when you sign you pick which, and the last one used comes first. On the phone you can draw it or take the photo and send it to the laptop.",
         sig_desk, sig_phone),
    item("SD2", "The AI finds the signature line; you can always place it yourself (PL1 + PL2)",
         "It reads the PDF, finds “Signature”, “التوقيع” or a signature box and asks “put it there?”. After that, or if it finds none, you drag it, resize it, or add it on more pages.",
         place_desk, ""),
    item("SD3", "The signing record stays in the app; page 5 only if you tick it (RC3)",
         "Every time: created, signed, sent and checked, with who, when and which pages, kept in the app and key-signed so a changed line is caught. When sending, a tick adds it as a last page; off by default.",
         send_desk, ""),
    item("SD4", "Opening a signed PDF: a line at the top (CK1)",
         "Green “Same as signed”, or coral “Changed after signing: page 2” with the signed copy one click away. A re-save with no change is not called changed.",
         '<div class="two">' + S.ok_mark + S.bad_mark + '</div>', S.check_phone),
    item("SD5", "Check any PDF you drop on the app (CK2)",
         "PDF → Check PDFs: drop one or more; each is matched to the documents you signed and shows same / changed (with pages) / not one you signed.",
         drop_desk, ""),
    item("SD6", "One line about the law, when you sign",
         "“This signature shows if the file is changed later. For a fully binding e-signature in Egypt, use a licensed provider.”"),
    {"code": "SD-OK", "title": "OK, build Sign documents exactly like this", "desc": "Tick when every line above is right; untick any line that is wrong and say why in its note."},
]

SPEC = {
    "file": "sign_combined.html", "key": "sign_combined_picks",
    "title": "Sign documents: what I understood",
    "search": "Check page for signing PDFs in a desktop and phone assistant app: three ways to make a signature, AI placement with manual adjusting, a signing record kept in the app, and checks on opening or dropping a PDF. Each line has a mock-up, a checkbox and a note, with a copy-my-picks bar.",
    "idea": "the builder's read-back of the sign picks, each line to tick",
    "h1": "Sign documents: what I understood",
    "lead": "Your picks: SG1, SG2, SG3, PL1, PL2, RC3, CK1, CK2. Tick each line that is right, then the OK line.",
    "facts": [("SG1 · SG2 · SG3", "all three ways to make it"), ("PL1 + PL2", "AI finds the line, you adjust"), ("RC3", "record in the app, page 5 if ticked"), ("CK1 + CK2", "check on open, and dropped PDFs")],
    "hint": "Tick the lines that are right, and the OK line.",
    "sections": [{"h2": "What I will build", "guide": "Example: Delta Steel’s 4-page agreement, 307,800 EGP.", "options": L}],
    "sample": "Sample data: Delta Steel, Nile Build, the dates and the amounts are examples, not real records.",
}

if __name__ == "__main__":
    with open(os.path.join(B.HERE, SPEC["file"]), "w", encoding="utf-8") as f:
        f.write(B.page(SPEC))
    print("wrote", SPEC["file"])
