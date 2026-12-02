# Handoff — the note each session leaves for the next

**Every session:** read this file first. Before you finish, put a new entry at the **top** of the log below and commit it with your work.
Keep each entry short. A new session should know where to start within one minute.

## Entry template
```
### YYYY-MM-DD — <one-line title>
- **Done:** what was finished, with file paths and commit.
- **Not done / blocked:** what is left, and why.
- **Waiting on Ali:** questions or choices only he can answer.
- **Next step:** the exact first thing the next session should do.
- **Lesson:** the heading of the matching entry in docs/LESSONS.md (or "none, no code changed").
```

## Log (newest first)

### 2026-12-02 — Laptop setup steps 1–4 done; model research written
- **Done:** PX13 Windows updates, security (encryption + recovery key saved), everyday apps and LM Studio are all installed (Ali confirmed). Model research is in `docs/MODELS.md`, and PLAN item 2 is ticked.
- **Not done / blocked:** PLAN item 1 needs step 5, a first model working. Not started yet.
- **Waiting on Ali:** (1) Is the RAM 128 GB or 64 GB (Task Manager → Performance → Memory)? (2) What GPU and runtime does LM Studio show?
- **Next step:** Set VGM (96 GB if 128 GB RAM), then download Qwen3.6-35B-A3B in LM Studio and test Arabic + English. Then tick PLAN item 1 and start item 3 (GitHub search).
- **Lesson:** "Lesson 2 — Why MoE models fit this laptop".
- **Process note:** Ali asked about usage. Update this file once per finished step or at session end, not after every message.

### 2026-12-02 — Ali answered: PX13 setup not done; laptop input problem
- **Done:** Ali answered the four setup questions. Security: **no**. Everyday apps: **unknown**. LM Studio: **no**. First model: **no**.
- **Not done / blocked:** On the PX13 the cursor shows, but mouse clicks and the keyboard do nothing. Ali was sent troubleshooting steps in chat: open the hinge to normal laptop position, try the touchscreen, try a USB keyboard or mouse, Ctrl+Alt+Del → restart Windows Explorer, force restart, check whether the keyboard works in BIOS (F2).
- **Update:** Ali fixed the input problem himself (mouse and keyboard work now). The cause wasn't recorded.
- **Update 2:** Windows updates are done (Ali confirmed).
- **Update 3:** Security is done (Ali confirmed): Windows Security is green, encryption is on, the recovery key is saved, and Hello/PIN sign-in is set up.
- **Update 4:** Everyday apps are done (Ali confirmed): Claude, Chrome, WhatsApp, Git, VS Code, 7-Zip, VLC, Microsoft 365.
- **Waiting on Ali:** The LM Studio install, and what Settings → Hardware / Runtime shows (GPU detected? Vulkan or ROCm?).
- **Next step:** Guide Ali step by step: LM Studio → a first model. Only then tick PLAN.md item 1.
- **Lesson:** none yet. Add one once the setup steps are done.

### 2026-12-02 — Handoff file added; PX13 setup status unknown
- **Done:** Added `HANDOFF.md`, and added the rule to `CLAUDE.md` that every session reads it first and updates it at the end. Added a lesson on handoff notes to `docs/LESSONS.md`.
- **Not done / blocked:** `PLAN.md` item 1, "Finish the PX13 setup", stays **unticked**. The real status is kept in the claude.ai project "Asus Px 13 Laptop And PC Setup" (`claude/PX13_Setup_Status.md`), and cloud coding sessions can't open it.
- **Waiting on Ali:** Paste `PX13_Setup_Status.md` here, or answer these four:
  1. Is security done (Windows updates, BitLocker, antivirus)?
  2. Are your everyday apps installed?
  3. Is LM Studio installed?
  4. Has a first model loaded and answered a question?
- **Next step:** If all four are yes, tick the item in `PLAN.md` and start item 2 (research local models for 128 GB). Otherwise, guide Ali step by step through the missing parts.
- **Lesson:** "Lesson 1 — Handoff notes between sessions".
