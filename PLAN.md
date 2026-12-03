# Super App — build plan

Tick items as they're done (`- [x]`). Work on the first unticked item.
**The full plan is in `docs/FULL_PLAN.md`; it wins if anything here differs.** This file is the checklist.
**Order rule:** Attune's launch comes first. The Super App starts after it, or runs slowly in parallel without touching Attune (FULL_PLAN §1).

## Phase 0 — Foundations (~1 week)
- [x] Finish the PX13 setup (security ✅, apps ✅). Ali chose **option B**: no model testing in LM Studio; models are tested and installed through the Super App's own engine in Phase 1.
- [x] Research the best local models for the laptop → `docs/MODELS.md` + `reports/PX13 local AI model setup.md`. Still to do: test them on the PX13, and the Egyptian-Arabic test set.
- [x] Search GitHub for open-source starting points (Tauri + llama.cpp chat apps, model managers, QR pairing, skills/memory systems). Compare their licences. → `docs/GITHUB_SEARCH.md` + `reports/Super App open source starting points.md`.
- [ ] Confirm the stack: Tauri + React/TypeScript + Python sidecar + llama.cpp + SQLite (FULL_PLAN §3). Write the decision here.
- [ ] Mock-ups: 3–4 options for the main screen (chat + command bar + sidebar). Ali picks one.

## Phase 1 — Core ⭐ (~4–6 weeks → usable app)
- [ ] Hidden engine service: starts with Windows, self-repair, loads and unloads models.
- [ ] **Memory probe:** test the ways to use all 96 GB on Windows (`docs/MODELS.md` "Using all 96 GB"); code picks the first that works. Then test teams A/B/C and keep the strongest.
- [ ] **Models screen inside the app:** hardware check → recommended models → download with resume, checksum, licence shown, ask first. No LM Studio needed.
- [ ] One installer + 3-screen first-run wizard.
- [ ] Main chat + command bar, Arabic/English RTL, Attune look.
- [ ] **Router + model team:** a manager model routes to specialists; switching takes ≤ ~10 s.
- [ ] **Skills** (Claude-format skill files, auto-picked, "Add skill" button).
- [ ] **Memory** (view / edit / delete everything).
- [ ] **Tools:** calculator, unit converter, Excel/CSV reader, code runner, date and money math.
- [ ] **Learning from corrections** (saved examples, approved templates).
- [ ] Word / Excel (tested formulas) / PDF / PowerPoint creation with company templates.
- [ ] "What happened" activity log + automatic backups.
- [ ] Optional "Ask Claude" escalation, only with Ali's approval (strengthener #8).

## Phase 2 — Knowledge (~4–6 weeks)
- [ ] Libraries with book + page citations.
- [ ] Transcriber + WhatsApp/Telegram chat processing.
- [ ] PDF app, converters, smart PDF → Word.

## Phase 3 — Phone + Attune link (~4–6 weeks)
- [ ] "Connect phone" → QR → paired and encrypted; tunnel for use away from home.
- [ ] Phone app: chat, voice notes, site photos, files; offline queue.
- [ ] Attune agents use the laptop's models; Gmail support agent; Attune auto-testing.

## Phase 4 — Business (~6–10 weeks)
- [ ] Boards, CRM, crane fleet manager, invoices, quotes, dashboards.

## Phase 5 — Power (~6–8 weeks)
- [ ] MCP connections, PC control, personal agent, automation builder, self-improving app.

## Phase 6 — Extras (one module at a time, mock-ups first)
- [ ] Interior-design studio (`docs/PRINCIPLES.md` §6), sign documents, video editing, tutor/flashcards, food assistant, and more (FULL_PLAN §9).
