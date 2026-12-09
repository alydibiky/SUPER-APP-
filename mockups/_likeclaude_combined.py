"""Combined page from Ali's picks on like_claude_options (2026-12-09): WL1 + save a password when he says, WT1, WD2,
PL1, SC1, NO1, NO4, OR4-Y (unless he tells it to delete, like Claude), and VI4 explained (he asked "What is that").
  python3 mockups/_likeclaude_combined.py   → writes mockups/like_claude_combined.html
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _phase56_build as B  # noqa: E402

win, phone, chat = B.win, B.phone, B.chat


def item(code, title, desc, desk="", ph="", rec=False):
    return {"code": code, "title": title, "desc": desc, "desk": desk, "phone": ph, "rec": rec}


sites = win("Settings", '<div class="card"><b>Sites the agent may use</b>'
            '<div class="row"><span>Tenders site</span><span class="chip">signed in by you · 30 Nov</span></div>'
            '<div class="row"><span>Spare-parts supplier portal</span><span class="chip">password saved · you asked, 9 Dec</span></div>'
            '<div class="btns"><span class="btn">Add a site</span><span class="btn g">Forget a password</span></div>'
            '<span style="font-size:12px;color:var(--mute)">Passwords are kept by Windows, encrypted. The app’s code types them in on that site only; the AI never sees them.</span></div>')
save_phone = phone(chat([("me", "Save my password for the supplier portal")])
                   + '<div class="card ask"><b>Save the password for the supplier portal?</b><span>Kept by Windows, encrypted. Used on that site only.</span>'
                   '<div class="btns"><span class="btn">Save</span><span class="btn g">No</span></div></div>')

dups = [("Sokhna_RFQ (1).pdf", 125), ("Sokhna_RFQ (2).pdf", 125), ("INV-0147 copy.pdf", 66), ("IMG_4471 (1).jpg", 66)]
tenths = sum(t for _, t in dups)
assert tenths == 382  # 38.2 MB
drows = "".join(f'<tr><td>{n}</td><td class="n">{t / 10:.1f} MB</td></tr>' for n, t in dups)
del_desk = win("Files", chat([("me", "Delete the duplicate files in Downloads")])
               + f'<div class="card warn"><b>Delete {len(dups)} exact copies ({tenths / 10:.1f} MB)?</b>'
               f'<div class="tw"><table class="m"><tr><th>File (same content as one that stays)</th><th>Size</th></tr>{drows}'
               f'<tr><td><b>Total</b></td><td class="n"><b>{tenths / 10:.1f} MB</b></td></tr></table></div>'
               '<span>They go to the Recycle Bin. Undo brings them back.</span><div class="btns"><span class="btn r">Delete</span><span class="btn g">No</span></div></div>')

ffmpeg = ('<div class="card"><b>What VI4 is, in plain words</b>'
          '<span><b>FFmpeg</b> (إف إف إم بيج) is a free program that opens and makes almost every video and audio type. Most video apps use it.</span>'
          '<span><b>The catch is its licence</b> (الرخصة = شروط الاستخدام). Our rule is to use only code under MIT, Apache or BSD, because those let you sell the app freely. FFmpeg uses a different licence, <b>LGPL</b>.</span>'
          '<span><b>LGPL allows it</b> in a paid app if FFmpeg stays a separate program next to the app (not mixed into its code), anyone can swap it for another copy, and we show its licence and where its source code is.</span>'
          '<span><b>What you gain:</b> nearly every video file opens. <b>Without it:</b> Windows’ own engine handles the usual types (MP4, MOV, most phone videos); a few rare types won’t open, and the app says so.</span>'
          '<span><b>VI4-Y</b> = yes, make this one exception (FFmpeg as a separate add-on you add inside the app). <b>VI4-N</b> = no FFmpeg.</span></div>')

L = [
    item("LC1", "Daily agent: you sign in yourself; it saves a password only when you tell it",
         "Normally you sign in once in the app’s own browser and the agent uses that sign-in. If you say “save my password for this site”, it asks once, then Windows keeps it encrypted, the app’s code types it in on that site only, and the AI never sees it. Settings → Sites shows which sites have a saved password and has “Forget a password”.",
         sites, save_phone),
    item("LC2", "Each task at its own time (WT1)",
         "Name, your instruction, the time, the days (every day, working days with Egypt’s weekend and holidays, or days you pick). If the laptop was asleep, it runs once when it wakes and says it ran late."),
    item("LC3", "It does what you told it; asks before send, submit, sign-up or buy (WD2)",
         "Your instruction is the plan. It asks on your phone, with the exact details, before anything goes to people, a form is submitted, an account is made or something is bought. It never pays."),
    item("LC4", "PC control: OK the plan once, then it works (PL1)",
         "Reading never asks. After your OK on the plan it does every step in it. It asks again for anything not in the plan, and always before delete (to the Recycle Bin), send, install, settings or money. Passwords: only the LC1 way. Payments: never."),
    item("LC5", "Changes to the app like Claude (SC1)",
         "You ask → it reads the code → plan + preview page → your OK → it changes a copy → all tests + a new one → it shows what changed → your OK switches it on; “Back to before” undoes it."),
    item("LC6", "Files in the app like Notion (NO1)",
         "Every file is a row with Project, Crane, Type, Date and Tags filled by the AI, changeable by you. Views: Table, Board by project, Gallery. The files stay where they are on disk."),
    item("LC7", "Folders on disk like Claude (NO4)",
         "It looks through the folder, writes the structure it suggests and why, you OK or change it, then it moves (log first, undo all or one file)."),
    item("LC8", "It never deletes, unless you tell it to, like Claude (OR4-Y + your note)",
         f"When you ask, it lists exactly which files and why (for example exact copies: same content checked by fingerprint), with sizes that add up ({' + '.join(f'{t / 10:.1f}' for _, t in dups)} = {tenths / 10:.1f} MB). You press <b>Delete</b>; they go to the Recycle Bin; undo brings them back. It never writes over a file.",
         del_desk, ""),
    item("LC9", "One change to the safety gate",
         "Today the gate (the one place that decides Allow / Ask / Refuse) refuses every password. It will allow exactly one thing: the app’s code typing a password you asked it to save, on that password’s own site. The AI still can’t read or type passwords, and payments stay refused."),
    item("LC-OK", "OK, build these exactly like this", "Tick when every line above is right; untick any line that is wrong and say why in its note."),
]
V = [
    item("VI4-Y", "Yes: FFmpeg as a separate add-on inside the app", "The one exception, explained in the box.", ffmpeg, rec=True),
    item("VI4-N", "No: only Windows’ own video engine", "A few rare video types won’t open; the app says so. Nothing else changes."),
]

SPEC = {
    "file": "like_claude_combined.html", "key": "like_claude_combined_picks",
    "title": "Like Claude: what I understood",
    "search": "Check page for a desktop and phone assistant app: a daily agent that uses websites you signed in to and saves a password only when asked, plan-first PC control, Notion-style file views, delete only when asked, and a plain explanation of a video licence choice. Each line has a mock-up, a checkbox and a note, with a copy-my-picks bar.",
    "idea": "the builder's read-back of the like-Claude picks, each line to tick",
    "h1": "Like Claude: what I understood",
    "lead": "Your picks: WL1 (+ save a password when you tell it), WT1, WD2, PL1, SC1, NO1, NO4, OR4-Y (unless you tell it to delete). Tick each line that is right, then the OK line. At the bottom: VI4 in plain words, with yes / no.",
    "facts": [("WL1 + saved on request", "how it signs in"), ("WT1 · WD2", "when, and what alone"), ("PL1 · SC1", "PC and app changes"),
              ("NO1 · NO4", "files: Notion in the app, Claude on disk"), ("OR4-Y", "deletes only when you say")],
    "hint": "Tick the lines that are right, the OK line, and VI4-Y or VI4-N.",
    "sections": [
        {"h2": "What I will build", "guide": "Each line comes from your pick or your note.", "options": L},
        {"h2": "VI4: the video licence question", "guide": "You asked “What is that”. Read the box, then pick one.", "options": V},
    ],
    "sample": "Sample data: sites, dates and files are examples, not real records.",
}

if __name__ == "__main__":
    with open(os.path.join(B.HERE, SPEC["file"]), "w", encoding="utf-8") as f:
        f.write(B.page(SPEC))
    print("wrote", SPEC["file"])
