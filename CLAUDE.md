# Super App — read this first (every session)

1. Read `HANDOFF.md` (the note the last session left), then `docs/FULL_PLAN.md` (the complete plan), then `PLAN.md`, and continue its **first unticked item**.
2. Read `docs/PRINCIPLES.md` for what the app must feel like.
3. The laptop's setup status lives in the claude.ai project **"Asus Px 13 Laptop And PC Setup"** (`claude/PX13_Setup_Status.md`).

**Before you finish every session:** add a new entry at the top of `HANDOFF.md` (done, blocked, waiting on Ali, next step, lesson) and commit it with the work. Work isn't handed off until it is written there.

## Who this is for
Ali (Egyptian, Arabic and English). He is not a developer yet. He is learning to build with AI, so:
- Explain every step simply: what you are about to change and why, in 1–2 lines.
- Give technical terms in English **and** Egyptian Arabic, e.g. function / دالة, server / سيرفر.
- **Teach while building.** A feature or fix is not finished until its lesson is in `docs/LESSONS.md`. Each lesson covers:
  1. What we built and why: an everyday analogy first, then the real explanation.
  2. The key code: 15 lines or fewer, with a note on each important line.
  3. Safety: what could go wrong (data, privacy, permissions, money) and how the code protects against it.
  4. A small practice task for Ali.

## Ali's standing rules
- **Mock-ups before building.** Any visible change needs 3–4 options with phone or desktop mock-ups. Ali picks one, then we build it.
- **Subjective choices are his.** Look, layout, colours, names and wording: show him options and let him pick. Objective bugs: just fix them.
- **Search GitHub before writing from scratch.** Look for open-source projects first. The licence must be safe for commercial use (MIT, Apache-2.0, BSD). Note where each idea came from.
- **Code decides exact things, the model decides fuzzy things.** Money, measurements, cutting lists, dates and file safety are done by code and tested.
- **Test every feature.** Write a generator of many varied, hard cases, and report the honest pass rate.
- **Ask before risky actions** in the app: delete, send, pay, install.
- **Never commit secrets** (keys, tokens, `.env`, passwords).
- Commit as `Claude <noreply@anthropic.com>`. Never put model names in commits or code.
- Make targeted fixes. Don't rewrite things that already work.

## Planned stack (decide for real in Phase 0)
- **Desktop app:** Tauri (Rust + web UI). Small installer and native Windows feel.
- **AI engine:** llama.cpp server (or LM Studio's server) running as a quiet background service.
- **Phone link:** QR pairing, encrypted, with a built-in tunnel for use away from home (Tailscale-style).
- **Look:** shared with Attune.
