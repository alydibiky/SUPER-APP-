"""Combined page from Ali's Phase 5/6 picks (2026-12-09), with a "What I understood" list per part.
Uses the same look and picks bar as _phase56_build.py. Every number is worked out here from its parts.
  python3 mockups/_phase56_combined.py   → writes mockups/phase56_combined.html
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _phase56_build as B  # noqa: E402

win, phone, chat, own, conv_ar = B.win, B.phone, B.chat, B.own, B.conv_ar


def item(code, title, desc, desk="", ph=""):
    return {"code": code, "title": title, "desc": desc, "desk": desk, "phone": ph}


def ok(code, what):
    return item(code, f"OK, build {what} exactly like this", "Tick this when every line above is right. Untick any line that is wrong and say why in its note.")


# ---------------------------------------------------------------- A · personal agent (C3 + D2 + K1)
agent_desk = win("Chat", '<div class="card"><div class="row"><b>Personal agent</b><span class="chip">on · laptop awake</span></div>'
                 '<div class="row"><span>Today: 7 questions answered, 1 waiting for you</span><span class="btn g">Open the list</span></div></div>'
                 + chat(conv_ar[:2]) + '<div class="row" style="font-size:12px;color:var(--mute)"><span>From: Bookings → Terex AC 100</span><span class="btn g">Open</span></div>')
agent_phone = phone(own + chat(conv_ar[2:], "Send the quote to Delta Steel? 307,800 EGP"))

A = [
    item("PA1", "Only through the Super App phone app",
         "You talk to it in the phone app you paired by QR. Messages go straight to your laptop, encrypted. No Telegram, no WhatsApp, no company in the middle. Works at home and away (the tunnel from Phase 3).",
         agent_desk, agent_phone),
    item("PA2", "It reads your data to answer, and changes nothing by itself",
         "Calendar, bookings, libraries and files. Every answer says where it came from, with an <b>Open</b> button (above: Bookings → Terex AC 100)."),
    item("PA3", "Anything that changes or sends: Yes / No buttons",
         "The exact action with its numbers (6 days × 45,000 = 270,000 EGP + 14 % VAT = 307,800 EGP). One press = that one action, once. Answer from the phone or the laptop."),
    item("PA4", "When the laptop is asleep or off",
         "The phone says “Your laptop is asleep. I'll answer when it wakes.” Nothing is answered from anywhere else."),
    ok("PA-OK", "the personal agent"),
]

# ---------------------------------------------------------------- B · PC control (M3 + W2 like Claude + S3 + F2)
steps = [("Read the 12 photos' dates", True), ("Show you the new names", True), ("Rename IMG_4471.jpg → 2026-12-02 Sokhna 01.jpg", True),
         ("Rename IMG_4472.jpg → 2026-12-02 Sokhna 02.jpg", False), ("… 10 more renames", False)]
tick = "".join(f'<div style="display:grid;grid-template-columns:1.2em minmax(0,1fr);gap:6px"><span style="color:var(--{"teal" if d else "mute"})">{"✓" if d else "○"}</span><span>{t}</span></div>' for t, d in steps)
pc_desk = win("Chat", '<div class="dv" style="grid-template-columns:minmax(0,1fr) minmax(0,1fr)">'
              f'<div class="card"><b>Rename the 12 site photos in D:\\Cranes\\Sokhna by date</b><span>3 of 14 steps done</span>{tick}'
              '<div class="btns"><span class="btn r">Stop (Ctrl+Alt+Backspace)</span></div></div>'
              '<div class="card"><b>Live view</b><div style="background:var(--soft);border-radius:8px;min-height:120px;display:grid;place-items:center;color:var(--mute)">File Explorer · D:\\Cranes\\Sokhna</div>'
              '<span style="font-size:12px;color:var(--mute)">Small picture of what it is doing now; click to make it bigger</span></div></div>')
pc_phone = phone('<div class="card ask"><b>This job needs D:\\Cranes\\Sokhna</b><span>Allow this folder for PC control?</span>'
                 '<div class="btns"><span class="btn">Always</span><span class="btn g">Just this job</span><span class="btn g">No</span></div></div>'
                 '<div class="card"><b>Rename 12 photos</b><span>3 of 14 steps ✓</span><span class="btn r">Stop</span></div>')
assert 2 + 12 == 14
P = [
    item("PC1", "The plan, then a ticking step list, like Claude",
         "Before anything: the whole plan (every rename). You press <b>Do it</b>. Then a step list on the side ticks ✓ as each step is done, like Claude's task list, with a small live view of the screen next to it.",
         pc_desk, pc_phone),
    item("PC2", "Any app or folder (M3), every change asks",
         "Looking and reading don't ask. Renaming, moving, typing into an app, sending, installing and settings always ask, with the plan first. Passwords and payments: always refused."),
    item("PC3", "New folder or app: asked the first time (F2)",
         "“This job needs D:\\Cranes\\Sokhna. Always / Just this job / No.” What you allow goes on a list in Settings → PC control, where you can remove it."),
    item("PC4", "Three ways to stop at once (S3)",
         "Ctrl+Alt+Backspace, the red Stop button that stays on top, or pushing the mouse hard into the top-left corner. Any one stops everything straight away."),
    item("PC5", "These rules live in the action gate",
         "The safety part already built and tested (Lesson 100) is kept and used for this. Nothing else decides."),
    ok("PC-OK", "PC control"),
]

# ---------------------------------------------------------------- C · self-improving (SI4 note + P1 + U1)
si_desk = win("Chat", chat([("me", "Make the bookings list show the customer's phone number")])
              + '<div class="card"><div class="row"><b>Preview: Bookings with phone numbers</b><span class="chip">preview, nothing changed yet</span></div>'
              '<table class="m"><tr><th>Crane</th><th>Customer</th><th>Phone</th><th>Days</th></tr>'
              '<tr><td>Terex AC 100</td><td>Delta Steel</td><td class="add">+20 100 000 0001</td><td class="n">6</td></tr>'
              '<tr><td>Liebherr LTM 1050</td><td>Nile Build</td><td class="add">+20 100 000 0002</td><td class="n">3</td></tr></table>'
              '<b style="font-size:13px">What I understood</b><span style="font-size:13px">1. A Phone column after Customer · 2. Number from the customer card · 3. Tap to copy</span>'
              '<div class="btns"><span class="btn">OK, build it</span><span class="btn g">Change something</span></div></div>')
si_phone = phone('<div class="card"><b>Changes</b><div class="row"><span>Phone column in Bookings</span><span class="chip">tests 412/412 ✓</span></div>'
                 '<span class="btn g">Back to before</span></div>')
S = [
    item("SI-1", "Like Claude: a preview first, then it builds it",
         "You ask for a change in words. It first shows a preview page of how it will look, with a short “What I understood” list. You press <b>OK, build it</b>, then it builds exactly that.",
         si_desk, si_phone),
    item("SI-2", "It may change anything",
         "Screens, features, its own skills and templates, and program code. It works on a copy; the app you use is only replaced after the proof below."),
    item("SI-3", "Proof: all tests + its own new test (P1)",
         "If one test fails, the change is not switched on, and it tells you which and why."),
    item("SI-4", "One button: back to before (U1)",
         "Every change is in Settings → Changes with <b>Back to before</b> (a Git rollback, رجوع لنسخة قبل كده)."),
    item("SI-5", "Its own safety rules: a red warning and your OK twice",
         "Changes to the rules that ask before send, pay and delete, or to privacy, show in red and need two OKs. Untick this line if you want them treated like any other change."),
    ok("SI-OK", "the self-improving app"),
]

# ---------------------------------------------------------------- D · organizer (O3 note + V1 + U1 + U2)
groups = [("Sokhna project", 18, 3124), ("Terex AC 100 (crane papers)", 9, 416), ("Invoices", 14, 63),
          ("Site photos, no project", 12, 4862), ("Turkish lessons", 4, 385), ("Left where they are (not sure)", 3, 150)]
nf, tenths = sum(g[1] for g in groups), sum(g[2] for g in groups)
assert nf == 60 and tenths == 9000  # 60 files, 900.0 MB, as on the options page
rows = "".join(f'<tr><td>{"📁 " if i < 5 else ""}{n}</td><td class="n">{f}</td><td class="n">{t / 10:.1f} MB</td></tr>' for i, (n, f, t) in enumerate(groups))
org_desk = win("Files", '<div class="dv" style="grid-template-columns:minmax(0,1fr) minmax(0,1.4fr)">'
               '<div class="card"><b>Before: Downloads</b><span>60 files, no folders</span><span class="mono">IMG_4471.jpg · Sokhna_RFQ.pdf · INV-0147.pdf · ders_3.mp3 · …</span></div>'
               f'<div class="card"><b>After</b><div class="tw"><table class="m"><tr><th>Group</th><th>Files</th><th>Size</th></tr>{rows}'
               f'<tr><td><b>Total</b></td><td class="n"><b>{nf}</b></td><td class="n"><b>{tenths / 10:.1f} MB</b></td></tr></table></div>'
               '<div class="btns"><span class="btn">Move them</span><span class="btn g">Rename a group</span></div></div></div>')
org_phone = phone('<div class="card"><b>Downloads tidied</b><span>57 files moved, 3 left</span><div class="btns"><span class="btn g">Undo all</span><span class="btn g">Undo one file</span></div></div>')
O = [
    item("OR1", "Grouped by title, project, or same kind of thing",
         "The AI reads names (and the first page of PDFs) and suggests groups: a project or site (Sokhna), a crane (Terex AC 100), or the same kind of thing (all invoices, all lesson audio). What it isn't sure of stays where it is. Code does the moving.",
         org_desk, org_phone),
    item("OR2", "Shown as folders before → after (V1)",
         f"Each group with its file count and size; the totals add up ({nf} files, {tenths / 10:.1f} MB). You can rename a group or drag a file to another group before pressing <b>Move them</b>."),
    item("OR3", "Undo all, or one file at a time (U1 + U2)",
         "One button puts everything back; or open the list and put back single files."),
    item("OR4", "Never deletes, never writes over a file",
         "Same name in the new folder: “name (2).pdf”. A file open in another program is skipped and named in the report."),
    ok("OR-OK", "the folder organizer"),
]

# ---------------------------------------------------------------- E · extras order (X1 X2 X3 X4 X5 X7 X8; X2 note: like mymind)
order = ["X1 Sign documents", "X2 Flashcards + Turkish, like mymind", "X3 Kitchen builder", "X4 Video editing",
         "X5 Idea inbox + private diary", "X7 Food assistant", "X8 Screen helper + clipboard magic"]
cards = [("ders", "Türkçe: <b>vinç</b> = crane", "Turkish · word"), ("img", "Photo: Terex AC 100 on site", "crane · Sokhna · photo"),
         ("q", "“Measure twice, cut once.”", "quote"), ("ders", "Türkçe: <b>teklif</b> = quote / offer", "Turkish · word"),
         ("pdf", "Load chart p.12, AC 100", "crane · PDF page"), ("ders", "Türkçe: <b>yarın</b> = tomorrow", "Turkish · word")]
grid = "".join(f'<div class="card" style="{"min-height:90px;background:var(--soft)" if k == "img" else ""}"><span>{t}</span><span class="chip" style="align-self:flex-start">{tag}</span></div>' for k, t, tag in cards)
mind_desk = win("Libraries", '<div class="row"><b>My mind</b><span class="mono">search: “crane words in Turkish”</span></div>'
                f'<div style="display:grid;grid-template-columns:repeat(auto-fill,minmax(130px,1fr));gap:8px">{grid}</div>'
                '<div class="row"><span>3 Turkish cards due today</span><span class="btn">Study now</span></div>')
mind_phone = phone('<div class="card"><b>vinç</b><span style="color:var(--mute)">tap to see the answer</span></div><div class="btns"><span class="btn g">Again</span><span class="btn g">Hard</span><span class="btn">Good</span><span class="btn g">Easy</span></div>')
X = [
    item("EX1", "The order: " + " → ".join(o.split(" ", 1)[0] for o in order),
         "<br>".join(f"{i}. {o}" for i, o in enumerate(order, 1))
         + "<br>X6 Receipt scanner and X9 Offline voice assistant are not in the list now. They stay on the menu for later, nothing is deleted."),
    item("EX2", "X2 like mymind: save anything, the AI tags it, cards in a grid",
         "Save a word, a sentence, a photo, a library page or a link in one click. The AI reads it and tags it by itself (no folders). Everything shows as a grid of cards, searchable by meaning. Any card can become a study card that comes back just before you forget. <b>If you meant the idea inbox (X5) should be like mymind, say so in the note.</b>",
         mind_desk, mind_phone),
    item("EX3", "Each extra still gets its own options page before it is built",
         "One at a time, in the order above, starting with X1 Sign documents (its seal engine is already built and tested)."),
    ok("EX-OK", "the extras in this order"),
]

# ---------------------------------------------------------------- F · video (V1 + V2 + V3 + L3)
parts = [("0:12", "0:24", 12), ("0:51", "1:06", 15), ("1:40", "1:58", 18)]
total = sum(p[2] for p in parts)
assert total == 45
plan = "".join(f'<tr><td>{a} → {b}</td><td class="n">{s} s</td></tr>' for a, b, s in parts)
vid_desk = win("Files", chat([("me", "Make a 45-second post from this 3-minute site video, Arabic subtitles, our logo")])
               + f'<div class="card"><b>Plan: 3:00 → {total} s</b><div class="tw"><table class="m"><tr><th>Part</th><th>Length</th></tr>{plan}'
               f'<tr><td><b>Total</b></td><td class="n"><b>{total} s</b></td></tr></table></div>'
               '<span style="font-size:13px">Silences removed · Arabic subtitles from the Transcriber · logo top right · 1080×1920 for Reels</span>'
               '<div class="btns"><span class="btn">Make it</span><span class="btn g">Open the timeline</span></div></div>')
vid_phone = phone('<div class="card"><b>Video engine</b><span>Built-in (Windows) ✓</span><span>FFmpeg (LGPL): not added</span><span class="btn g">Add FFmpeg…</span></div>')
V = [
    item("VI1", "Say what you want, then fine-tune on a timeline (L3)",
         f"You type or say it; the AI makes the plan with parts and seconds that add up ({' + '.join(str(p[2]) for p in parts)} = {total}&nbsp;s); you press <b>Make it</b>, then adjust on the timeline if you like.",
         vid_desk, vid_phone),
    item("VI2", "Built-in engine first (V1)",
         "Windows' own video engine + the browser engine: cut, join, remove silences, subtitles, logo, music, text, resize per platform, compress. Nothing to download."),
    item("VI3", "FFmpeg as an extra you add inside the app (V2 + V3)",
         "Settings → Video → <b>Add FFmpeg…</b> downloads the official LGPL build (no x264) as its own separate program, shows its licence, and the About screen names it. Offered when a file can't be read. The installer doesn't include it."),
    item("VI4", "You OK the licence exception for FFmpeg",
         "Our rule is MIT / Apache / BSD only. LGPL is allowed here because FFmpeg stays a separate, replaceable program with its licence and source offer. Untick this line if you don't want that."),
    ok("VI-OK", "video editing"),
]

SPEC = {
    "file": "phase56_combined.html", "key": "phase56_combined_picks",
    "title": "Phase 5 and 6: what I understood",
    "search": "A check page for six planned parts of a desktop and phone assistant app: a personal agent, PC control, a self-improving app, a folder organizer, the order of extra modules and video editing. Each part shows a desktop and phone mock-up and a numbered list of what was understood, each line with a checkbox and a note, plus a copy-my-picks bar.",
    "idea": "the builder's read-back: each part drawn once, then the list of what will be built, to tick",
    "h1": "Phase 5 and 6: what I understood from your picks",
    "lead": "Six parts. Each one has its screen, then numbered lines of what I will build. Tick the lines that are right, write a note on any that are wrong, and tick the OK line at the end of each part. Then press <b>Copy my picks</b> and paste them in the chat.",
    "facts": [("C3 · D2 · K1", "Personal agent"), ("M3 · W2 · S3 · F2", "PC control"), ("SI4 · P1 · U1", "Self-improving"),
              ("O3 · V1 · U1 · U2", "Folder organizer"), ("X1→X8, 7 extras", "Extras order"), ("V1 · V2 · V3 · L3", "Video editing")],
    "hint": "Tick the lines that are right; the OK line at the end of each part.",
    "sections": [
        {"h2": "1 · Personal agent", "guide": "Your picks: C3, D2, K1.", "options": A},
        {"h2": "2 · PC control", "guide": "Your picks: M3, W2 (“like Claude”), S3, F2.", "options": P},
        {"h2": "3 · Self-improving app", "guide": "Your picks: SI4 (“like Claude: it makes a preview of how the change will look, then does it; it can change anything”), P1, U1.", "options": S},
        {"h2": "4 · Folder organizer", "guide": "Your picks: O3 (“by title, project, or a group of the same thing”), V1, U1, U2.", "options": O},
        {"h2": "5 · Which extra comes first", "guide": "Your picks in this order: X1, X2 (“make it like my mind app”), X3, X4, X5, X7, X8.", "options": X},
        {"h2": "6 · Video editing", "guide": "Your picks: V1, V2, V3, L3.", "options": V},
    ],
    "sample": "Sample data: crane names, customers, phone numbers (shown as +20 100 000 000x) and files are examples, not your real records.",
}

if __name__ == "__main__":
    with open(os.path.join(B.HERE, SPEC["file"]), "w", encoding="utf-8") as f:
        f.write(B.page(SPEC))
    print("wrote", SPEC["file"])
