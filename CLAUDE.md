# Super App — read this first (every session)

1. Read `HANDOFF.md` (the note the last session left), then `docs/FULL_PLAN.md` (the complete plan), then `PLAN.md`, and continue its **first unticked item**. Tick an item only when it is built **and** tested.
2. Read `docs/PRINCIPLES.md` for what the app must feel like.
3. The laptop's setup status lives in the claude.ai project **"Asus Px 13 Laptop And PC Setup"** (`claude/PX13_Setup_Status.md`).
4. Use a task list for anything with more than 2 steps. Answer **every** point Ali asks; skip none.
5. Don't stop to ask unless the step is irreversible or risky (delete, send, publish, pay, install, uninstall). Otherwise do it, then report.

**Before you finish every session:** add a new entry at the top of `HANDOFF.md` (done, blocked, waiting on Ali, next step, lesson) and commit it with the work. Work isn't handed off until it is written there.

## Ali's top rules (2026-12-03)
- **Finish quickly and accurately, with no mistakes.** Speed never beats correctness; tests decide "done".
- **Everything happens inside the Super App. No external apps.** Models, downloads, PDFs, notes, files and settings are all done in the app. If something truly can't be done in the app (a one-time Windows, driver or BIOS setting), say so plainly, and have the app guide Ali step by step from inside the app.

## Who this is for
Ali (Egyptian, Arabic and English). He is not a developer yet. He is learning to build with AI, so:
- Explain every step simply: what you are about to change and why, in 1–2 lines.
- Give technical terms in English **and** Egyptian Arabic, e.g. function / دالة, server / سيرفر. No jargon without its meaning.
- **Teach while building.** A feature or fix is not finished until its lesson is in `docs/LESSONS.md`. Each lesson covers:
  1. What we built and why: an everyday analogy first, then the real explanation.
  2. The key code: 15 lines or fewer, with a note on each important line.
  3. Safety: what could go wrong (data, privacy, permissions, money) and how the code protects against it.
  4. How it looks: a screenshot or a simple diagram.
  5. A small practice task for Ali.
  6. The new terms in English + Egyptian Arabic.
- **Report honestly:** what was done, what failed, what is still open, with numbers before → after. Never call something done that isn't tested.

## Who decides what
- **Objective bugs and measurable fixes:** just fix them.
- **Subjective choices are Ali's:** look, layout, colours, names, wording, which of several good designs. Show options and mark one **"Recommended"**. Build only what he picks.
- **Mock-ups before building** (any change people will see):
  1. 4–6 options as mock-ups (desktop, and phone once the phone app exists) on one published page, using Ali's real examples and numbers (numbers must add up).
  2. Ali picks one, or several to combine.
  3. One combined mock-up with a short **"What I understood"** list next to it.
  4. His OK → build exactly that.
  5. Log the links and his picks in `MOCKUPS.md`.
- **No idea without its look.** Every idea, option or research result offered to Ali comes with a mock-up of its screen on the same page.
- **Every options page:** each option has a checkbox and its own note box. A sticky bottom bar collects the ticked codes with their notes and has one "Copy my picks" button (with a select-the-text fallback). Picks are kept in the browser's localStorage, wrapped in try/catch.
- **Targeted fixes, no rewrites**, unless Ali asks for a redesign.

## Quality — "ready = no mistakes"
- **The AI does the work; code checks the exact things (Ali's pick AI1, 2026-12-05).** The model understands, plans, picks tools and skills, and writes answers and files, like Claude. Code checks money, measurements, cutting lists, dates, lookups in Ali's data and file safety; on a mismatch the model is told and fixes it before Ali sees the answer. Checkers are tested. An answer from Ali's data says where it came from, with a way to open it.
- **Every mistake Ali finds gets a test** so it can never come back. Fix first, then add the test that would have caught it.
- **Fix the cause in the one shared place** that decides it. Never patch one screen.
- **10,000 scenarios per feature:** a generator of 10,000 different cases that checks the details (the right number, date, name), plus:
  - a **held-out set** (new random seeds) run only after the fixes;
  - a unit test that keeps a 2,500-case sample above its mark on every run.
- **Hard, varied tests:** compose cases from random parts with many phrasings; a HARD mode (extra spaces, line breaks, invisible direction marks, Arabic/Eastern digits, spelling variants, Egyptian vs formal Arabic, mixed Arabic/English, cut-off text, emoji); report the share of different shapes (aim ≥ 60 %). **Never "fix the test"**: a failure is a real bug, or an unrealistic case that you fix in the generator and say so openly.
- **AI answers are measured too:** for model features (router, tool calls, Arabic answers), report the honest pass rate per model on the generator.
- **Test on the real PX13 at real speed** with the real models loaded, not just single functions. Measure before saying "fast" (e.g. "question → first word: 4,200 ms → 900 ms").
- **Run all tests before anything goes to main.** Re-run a failing test alone before calling it flaky; investigate anything that still fails.
- **Freeze when it matters:** before a release, no new features until the list of open problems is clear.

## Every change, everywhere
- **English interface first (Ali, 2026-12-05): "English interface only, the Arabic later, but save the already made pages."** New user-visible lines are written in English only (in `i18n.ts` `EN`); the Arabic already made (607 lines) is kept, still shown, and checked by tests, never deleted. A line with no Arabic shows its English; `arabicLater()` lists them for the Arabic pass later. New screenshots and mock-ups: English only. Chat answers still understand and reply in Arabic (that is the AI, not the interface). Placeholders (`{n}`, `{p}`…) kept exactly; checked by a test.
- **Light and dark** for every visible change.
- **Desktop and phone:** once the phone app exists (Phase 3), every improvement goes to both in the same change, tested at both sizes.
- **Keep the user's own words.** Show what Ali typed; only the code underneath uses the cleaned version.

## Building
- **Search GitHub before writing from scratch.** The licence must be safe for commercial use (MIT, Apache-2.0, BSD — not GPL/AGPL). Note where each idea came from. See `docs/GITHUB_SEARCH.md`.
- **Reused open-source code:**
  - Lock exact versions (no "latest").
  - Keep a copy (fork or vendored copy) of each important project, so it survives if the original is deleted or goes private.
  - Keep their LICENSE/NOTICE files. The app's "About → Open-source licences" screen is generated automatically from them.
- **Never delete a removed feature's code:** archive it in `archive/<name>/` with a README, so one prompt brings it back.
- **Keep looking** for ways to make the app lighter, faster and more accurate, without losing anything.
- **Privacy:** Ali's data stays on his devices unless he sends it. Nothing is sent by itself. Never invent data.
- **Ask before risky actions** in the app: delete, send, pay, install.

## Git, builds, releases
- Commit as `Claude <noreply@anthropic.com>`. Never put model names in commits or code.
- **Never commit secrets** (keys, tokens, `.env`, passwords, signing keys). Never change a signing key.
- Push to the work branch. Merge to main only after all tests pass and with Ali's OK. Once a build pipeline exists, watch the build and give Ali the run link.
- A session that changed code ends with: tests green → handoff updated → lesson written.

## When something goes wrong on Ali's device
- Ask for a screenshot, reproduce it, and find the root cause. Fix it in the shared place, add the test, then tell Ali in plain words what was wrong, why, and what changed.
- Never tell him to uninstall, reset or delete data without a backup first.

## Planned stack (decide for real in Phase 0)
- **Desktop app:** Tauri (Rust + web UI). Small installer and native Windows feel.
- **AI engine:** llama.cpp server running as a quiet background service.
- **Phone link:** QR pairing, encrypted, with a built-in tunnel for use away from home (iroh; Tailscale-style fallback).
- **Look:** "Nile · your mix" (N5): light = white glass + gold buttons, dark = Nile teal-black, frosted glass; IBM Plex Sans + IBM Plex Sans Arabic. Spec: `docs/MAIN_SCREEN.md`.
