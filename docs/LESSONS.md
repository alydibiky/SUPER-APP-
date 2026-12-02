# Learn while building — lessons

One lesson for every feature or fix, newest at the bottom. The format is in `CLAUDE.md`.

## Lesson 1 — Handoff notes between sessions (ملاحظة التسليم بين الجلسات)

**1. What and why.** Think of a crane operator handing over at the end of a shift. He writes in the logbook (دفتر الوردية): what was lifted, what's broken, and what the next shift must do first. Without it, the next operator wastes an hour finding out, or makes a dangerous guess.
Every Claude session (جلسة) starts with **no memory** of the last one. `HANDOFF.md` is that logbook. The first thing each session does is read it, and the last thing it does is write a new entry at the top.

**2. The key "code".** This is the template, a Markdown file (ملف ماركداون):
```
### 2026-12-02 — title          ← date + one line: easy to scan
- **Done:** ...                   ← what's finished, with file paths
- **Not done / blocked:** ...     ← honest: what's left and why
- **Waiting on Ali:** ...         ← decisions only you can make
- **Next step:** ...              ← the exact first move for next time
- **Lesson:** ...                 ← link to the lesson here
```
The rule in `CLAUDE.md` makes each session read it first and update it last.

**3. Safety.** A handoff note is committed to Git (جيت), so **never** write secrets in it: no passwords, API keys or tokens. Write "the key is saved in LM Studio settings", never the key itself. Be honest too: if something isn't confirmed (like the PX13 setup), write "unknown", not "done". A false "done" makes the next session build on something broken.

**4. Practice.** Open `HANDOFF.md` and read the newest entry. Answer its four "Waiting on Ali" questions in your next message, then watch the next session use your answers.
