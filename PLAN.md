# Super App — build plan

Tick items as they're done (`- [x]`). Work on the first unticked item.
Full details of every item: `docs/FULL_PLAN.md` (§ numbers below point there).

## Phase 0 — Foundations (~1 week)
- [ ] Finish the PX13 setup: security, apps, LM Studio, a first model working, GPU memory tested.
- [ ] Fresh research on the best local models that fit 128 GB today (§4): thinker, Egyptian Arabic, fast + vision, tiny guesser.
- [ ] Search GitHub for open-source starting points: Tauri + llama.cpp chat apps, model managers, skills/MCP hosts, QR pairing. Compare licences.
- [ ] Confirm the stack (§3) and write the decision here.
- [ ] Mock-ups: 3–4 options for the main screen (chat + command bar + sidebar). Ali picks one.

## Phase 1 — Core ⭐ (~4–6 weeks → a usable app)
- [ ] Hidden engine: background service, auto model load/unload, self-restart (§3.1).
- [ ] Installer + 3-screen wizard + hardware check + resumable downloads (§2.1).
- [ ] Chat + command bar, Arabic/English RTL, Attune look, activity log (§2.2).
- [ ] Auto-router (§4.2) and lossless speed-ups (§4.3).
- [ ] Skills system with an "Add skill" button (§5.2).
- [ ] Memory + learning from corrections (§6).
- [ ] Tools: calculator, Excel reader, code runner (§7).
- [ ] File creation: Word, Excel with tested formulas, PowerPoint, PDF, company templates (§7).
- [ ] Backups + update-watcher (§3.1).

## Phase 2 — Knowledge (~4–6 weeks)
- [ ] Library assistant with book + page citations (§9.1).
- [ ] Transcriber (Whisper vs Jais Speech) + chat processing with Syncthing (§9.1).
- [ ] PDF app, converters + OCR, smart PDF → Word (§9.2).

## Phase 3 — Phone + Attune link (~4–6 weeks)
- [ ] QR pairing + encrypted tunnel + phone app + offline queue (§10).
- [ ] Attune agents use the laptop's models; Gmail support agent; Attune auto-testing (§11).

## Phase 4 — Business (~6–10 weeks)
- [ ] Boards, CRM, fleet manager, invoices, quotes, dashboards (§9.4).

## Phase 5 — Power (~6–8 weeks)
- [ ] MCP connections, PC control, personal agent, automation builder (§7, §8).
- [ ] Self-improving app with a safe copy, tests, diff, approval and rollback (§6).

## Phase 6 — Extras (ongoing, one module at a time)
- [ ] Interior-design studio A–G (§9.7).
- [ ] Sign documents (§9.6).
- [ ] Video editing, tutor/flashcards, food assistant, briefs and the rest that Ali picks (§8, §9).
