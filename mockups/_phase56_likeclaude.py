"""Options page from Ali's notes on the combined page (2026-12-09): "everything like Claude would do", a daily agent
that signs in to websites he gives it and does what he tells it, PC control and the organizer "like Claude", files in
the app "like Notion", plus the two lines he left unticked (OR4, VI4).
  python3 mockups/_phase56_likeclaude.py   → writes mockups/like_claude_options.html
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _phase56_build as B  # noqa: E402

win, phone, E = B.win, B.phone, B.E


def opt(code, title, desc, desk="", ph="", rec=False, nums=()):
    return {"code": code, "title": title, "desc": desc, "desk": desk, "phone": ph, "rec": rec, "nums": list(nums)}


def ticks(steps):
    return "".join(f'<div style="display:grid;grid-template-columns:1.2em minmax(0,1fr);gap:6px"><span style="color:var(--{"teal" if d else "mute"})">{"✓" if d else "○"}</span><span>{t}</span></div>' for t, d in steps)


# ---------------------------------------------------------------- the daily website task (sample)
tenders = [("Mobile crane hire, 100 t, 14 days", "Port Said", "20 Dec 2026"),
           ("Crawler crane, 250 t, bridge works", "Assiut", "28 Dec 2026"),
           ("Crane + operator, 50 t, 30 days", "10th of Ramadan", "4 Jan 2027")]
trows = "".join(f'<tr><td>{a}</td><td>{b}</td><td class="n">{c}</td></tr>' for a, b, c in tenders)
task_card = ('<div class="card"><div class="row"><b>Every day 08:30 · Tenders check</b><span class="chip">daily · laptop</span></div>'
             '<span>“Open the tenders site, search crane hire, list the new ones with their deadlines, and save the PDFs to D:\\Cranes\\Tenders.”</span>'
             '<div class="row"><span>Sites it may use: <b>tenders site</b> (signed in)</span><span class="btn g">Edit</span></div></div>')
report = (f'<div class="card"><b>Today 08:31 · {len(tenders)} new tenders</b><div class="tw"><table class="m"><tr><th>Tender</th><th>Where</th><th>Deadline</th></tr>{trows}</table></div>'
          f'<span style="font-size:12px;color:var(--mute)">{len(tenders)} PDFs saved to D:\\Cranes\\Tenders · from the tenders site, 08:31</span></div>')
ag_desk = win("Automations", task_card + report)
ag_phone = phone(f'<div class="card"><b>Tenders check done</b><span>{len(tenders)} new, the first closes 20 Dec</span><span class="btn g">Open</span></div>')

login_desk = win("Settings", '<div class="card"><b>Sites the agent may use</b>'
                 '<div class="row"><span>Tenders site</span><span class="chip">signed in by you · 30 Nov</span></div>'
                 '<div class="row"><span>Spare-parts supplier portal</span><span class="chip">signed in by you · 2 Dec</span></div>'
                 '<div class="btns"><span class="btn">Add a site</span></div>'
                 '<span style="font-size:12px;color:var(--mute)">You sign in yourself in the app’s own browser. The agent uses that sign-in; it never sees your password.</span></div>')
login_phone = phone('<div class="card warn"><b>Tenders site signed you out</b><span>Sign in again so tomorrow’s 08:30 check can run.</span><span class="btn">Sign in on the laptop</span></div>')

vault_desk = win("Settings", '<div class="card"><b>Add a site</b><span class="mono">tenders site · user: ali.cranes</span>'
                 '<span class="mono">password: ••••••••••  (kept by Windows, encrypted)</span>'
                 '<span style="font-size:13px">The app fills it in on this site only. The AI never sees it. Codes sent to your phone (2-step) still come to you.</span>'
                 '<div class="btns"><span class="btn">Save</span><span class="btn g">Cancel</span></div></div>')

WL = [
    opt("WL1", "You sign in once yourself; the agent uses that sign-in (like Claude)",
        "Settings → Sites: you open the site in the app’s own browser and sign in yourself. The agent works on that site while it stays signed in. The app never stores your password. When the site signs you out, the agent stops and your phone asks you to sign in again. This is how Claude in Chrome works: it uses your signed-in browser, and passwords go through a password manager, never through the AI.",
        login_desk, login_phone, rec=True),
    opt("WL2", "You give it the username and password; Windows keeps them encrypted",
        "Saved in Windows’ own password store (Credential Manager), encrypted to your Windows account. The app’s code, not the AI, types them in, and only on that site’s address. Signs in again by itself when the site signs you out. 2-step codes still come to you. <b>Risk:</b> anyone using your Windows account could use these sites through the app.",
        vault_desk, ""),
    opt("WL3", "WL1 for most sites; WL2 only for sites you mark",
        "Sign in yourself by default. For a site that signs you out every day and has no money in it, you can tick “keep the password” and it works like WL2."),
]
WT = [
    opt("WT1", "Each task at its own time, every day or on the days you pick",
        "Like Claude’s scheduled tasks: name, the instruction in your words, the time, the days (for example every working day, using Egypt’s weekend and holidays). Runs on the laptop. If the laptop was asleep at that time, it runs once when it wakes and says it ran late.",
        ag_desk, ag_phone, rec=True),
    opt("WT2", "WT1, and it keeps the laptop awake at those times",
        "The app asks Windows to wake the laptop shortly before each task when it is plugged in. A closed lid on battery still sleeps."),
]
WD = [
    opt("WD1", "It reads and reports; changes nothing on the site",
        "Searches, reads, downloads files to your folder, and sends you the report. Never presses submit, send, buy or pay."),
    opt("WD2", "It does what you told it; asks first before sending, submitting, buying or paying",
        "Your instruction is the plan. It does the steps you wrote without asking each one. Before anything that sends something to people, submits a form, signs up, buys or pays, it stops and asks on your phone with the exact details. Payments are never made by it (the app’s rule).",
        rec=True),
    opt("WD3", "WD2, but it never presses submit at all",
        "It fills forms and leaves them ready; you press the last button yourself."),
]
# ---------------------------------------------------------------- PC control like Claude
pl_desk = win("Chat", '<div class="dv" style="grid-template-columns:minmax(0,1fr) minmax(0,1fr)">'
              '<div class="card"><b>Plan: rename 12 site photos by date</b>' + ticks([("Read the 12 photos’ dates", True), ("Rename to 2026-12-02 Sokhna 01…12.jpg", True), ("Check the 12 new names", False)])
              + '<div class="btns"><span class="btn">Do it</span><span class="btn g">Change the plan</span></div></div>'
              '<div class="card ask"><b>Not in the plan: delete 3 blurry photos?</b><span>They go to the Recycle Bin.</span><div class="btns"><span class="btn">Allow</span><span class="btn g">No</span></div></div></div>')
PL = [
    opt("PL1", "Like Claude: you OK the plan once, then it works; it asks again only for something new or risky",
        "Reading and looking never ask. You approve the plan; it does every step in it without asking each one. It asks again for anything not in the plan, and always before delete (to the Recycle Bin), send, install, settings or anything with money. Passwords and payments: refused.",
        pl_desk, "", rec=True),
    opt("PL2", "Every change asks (what PC2 said before)",
        "Safer, slower: 12 renames = 12 questions."),
    opt("PL3", "PL1 + an access level per app, like Claude’s computer use",
        "The first time it needs an app, you pick: <b>view only</b> (it can look), <b>click only</b>, or <b>full</b> (it can type). Browsers start at view only; File Explorer and Excel at full."),
]
# ---------------------------------------------------------------- self-improving like Claude (read-back of SI-2's note)
SC = [
    opt("SC1", "What “do it like Claude” means for changes to the app",
        "1. You ask in words. 2. It reads the app’s code first. 3. It writes the plan and the preview page (“What I understood”). 4. After your OK it changes a copy of the code (its own Git branch). 5. It runs all tests and writes a new one. 6. It shows you what changed, in plain words with before → after. 7. Your OK switches it on; “Back to before” undoes it. Tick if this is right.",
        rec=True),
]
# ---------------------------------------------------------------- organizer like Claude on disk, like Notion in the app
files = [("Sokhna_RFQ.pdf", "Sokhna", "Terex AC 100", "RFQ", "2 Dec"), ("INV-0147.pdf", "Sokhna", "Terex AC 100", "Invoice", "5 Dec"),
         ("IMG_4471.jpg", "Sokhna", "Liebherr LTM 1050", "Site photo", "2 Dec"), ("Load chart AC100.pdf", "—", "Terex AC 100", "Manual", "12 Nov"),
         ("ders_3.mp3", "Turkish", "—", "Lesson audio", "1 Dec")]
frows = "".join(f'<tr><td>{a}</td><td>{b}</td><td>{c}</td><td><span class="chip">{d}</span></td><td class="n">{e}</td></tr>' for a, b, c, d, e in files)
nb_desk = win("Files", '<div class="row"><b>Files</b><span class="btns"><span class="btn">Table</span><span class="btn g">Board by project</span><span class="btn g">Gallery</span></span></div>'
              f'<div class="tw"><table class="m"><tr><th>Name</th><th>Project</th><th>Crane</th><th>Type</th><th>Date</th></tr>{frows}</table></div>'
              '<span style="font-size:12px;color:var(--mute)">The AI fills Project, Crane and Type; you can change any cell. Files stay where they are on disk.</span>')
board = "".join(f'<div class="card"><b>{p}</b><span>{n} files</span></div>' for p, n in [("Sokhna", 3), ("Turkish", 1), ("No project", 1)])
assert 3 + 1 + 1 == len(files)
nb_phone = phone('<div class="row"><b>Files · by project</b></div>' + board)
NO = [
    opt("NO1", "In the app: a Notion-style files database",
        "Every file is a row with properties (Project, Crane, Type, Date, Tags) that the AI fills in and you can change. Views: Table, Board by project, Gallery for photos. Search and filter on any property. The files themselves stay where they are.",
        nb_desk, nb_phone, rec=True),
    opt("NO2", "In the app: Notion-style pages",
        "A page per project or crane, with its files, notes and to-dos inside, and pages inside pages."),
    opt("NO3", "NO1 + NO2",
        "The database for all files, and project pages that show the files of that project from the database."),
    opt("NO4", "On disk: like Claude",
        "It looks through the folder, writes in plain words the folder structure it suggests and why, you OK or change it, then it moves (the organizer already built: log first, undo). This is how it works on Windows folders in every option above; tick if that is right.",
        rec=True),
]
# ---------------------------------------------------------------- the two lines left unticked
Q = [
    opt("OR4-Y", "Keep: the organizer never deletes and never writes over a file",
        "You didn’t tick OR4. This is already the rule in the plan and the built engine (“name (2).pdf” instead of writing over). Tick to keep it.", rec=True),
    opt("OR4-N", "Allow the organizer to delete (to the Recycle Bin), asking first",
        "For example exact duplicates: same content, checked by fingerprint. Each one asks."),
    opt("VI4-Y", "Yes: allow FFmpeg (LGPL) as a separate add-on inside the app",
        "You ticked VI3 (Add FFmpeg… inside the app) but not VI4 (the licence exception). VI3 needs this yes. FFmpeg stays a separate, replaceable program with its licence shown.", rec=True),
    opt("VI4-N", "No: only Windows’ own video engine",
        "No FFmpeg at all. A few rare formats can’t be opened; the app says so."),
]

SPEC = {
    "file": "like_claude_options.html", "key": "like_claude_picks",
    "title": "Like Claude: options",
    "search": "Options page for a desktop and phone assistant app: a daily agent that signs in to chosen websites and does a written instruction at a set time, PC control that works like Claude, files shown like a Notion database, and two open questions. Each option has a mock-up, a checkbox and a note, with a copy-my-picks bar.",
    "idea": "the app working the way Claude works: plan once, then act, ask only for new or risky steps",
    "h1": "“Like Claude”: your notes, drawn",
    "lead": "From your notes on the combined page. Everything else you ticked is OK and goes ahead. Pick in each group, write notes, then press <b>Copy my picks</b>.",
    "facts": [("Daily website agent", "new, from your note on PA1"), ("PL", "PC control like Claude (PC2)"), ("SC1", "changes like Claude (SI-2)"),
              ("NO", "folders like Claude, the app like Notion (OR1)"), ("OR4 · VI4", "you left these unticked")],
    "hint": "Tick one or more in each group.",
    "sections": [
        {"h2": "1 · Daily agent: how it signs in to a website", "guide": "Your note: “an agent that works every day at a specific time with access to certain websites when I give it access via username and password, and does what I tell it.”", "options": WL},
        {"h2": "2 · Daily agent: when it runs", "guide": "Example: every day 08:30, check the tenders site for crane hire.", "options": WT},
        {"h2": "3 · Daily agent: what it may do without you", "guide": "Same rule as the rest of the app: payments are never made by it.", "options": WD},
        {"h2": "4 · PC control like Claude", "guide": "Your note on PC2: “everything like Claude would do”.", "options": PL},
        {"h2": "5 · Changes to the app like Claude", "guide": "Your note on SI-2: “do it like Claude will do”.", "options": SC},
        {"h2": "6 · Folders like Claude, the app like Notion", "guide": "Your note on OR1: “organize folders like Claude would do, and in the app like Notion would do”.", "options": NO},
        {"h2": "7 · Two lines you left unticked", "guide": "OR4 and VI4. Pick one of each pair.", "options": Q},
    ],
    "sample": "Sample data: the tenders, sites, user name and files are examples, not real records.",
}

if __name__ == "__main__":
    with open(os.path.join(B.HERE, SPEC["file"]), "w", encoding="utf-8") as f:
        f.write(B.page(SPEC))
    print("wrote", SPEC["file"])
