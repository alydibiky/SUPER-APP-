# Super App — build plan

Tick items as they're done (`- [x]`). Work on the first unticked item.
**The full plan is in `docs/FULL_PLAN.md`; it wins if anything here differs.** This file is the checklist.
**Order rule:** Attune's launch comes first. The Super App starts after it, or runs slowly in parallel without touching Attune (FULL_PLAN §1).

## Phase 0 — Foundations (~1 week)
- [x] Finish the PX13 setup (security ✅, apps ✅). Ali chose **option B**: no model testing in LM Studio; models are tested and installed through the Super App's own engine in Phase 1.
- [x] Research the best local models for the laptop → `docs/MODELS.md` + `reports/PX13 local AI model setup.md`. Still to do: test them on the PX13, and the Egyptian-Arabic test set.
- [x] Search GitHub for open-source starting points (Tauri + llama.cpp chat apps, model managers, QR pairing, skills/memory systems). Compare their licences. → `docs/GITHUB_SEARCH.md` + `reports/Super App open source starting points.md`.
- [x] Confirm the stack: Tauri + React/TypeScript + Python sidecar + llama.cpp + SQLite (FULL_PLAN §3). Write the decision here.
  **Decision (2026-12-03, Ali: "do what you see best"):** the stack is confirmed. Every part has a tested open-source base (`docs/GITHUB_SEARCH.md`).
  | Layer | Choice | Why |
  |---|---|---|
  | Desktop shell | Tauri 2 (Rust) + Jan's `tauri-plugin-llamacpp` / `tauri-plugin-hardware` (Apache-2.0) | Small installer; Jan already solved starting and stopping llama.cpp from Tauri |
  | Screens | React + TypeScript | Same as Attune → shared look and code |
  | AI engine | llama.cpp `llama-server` (Vulkan build; ROCm build tried by the memory probe), router mode; llama-swap as fallback | Fastest on Strix Halo; loads and swaps models |
  | Python sidecar | Python + PyInstaller: Pydantic AI, semantic-router, `mcp`, Docling, RapidOCR, python-docx, XlsxWriter, python-pptx, WeasyPrint, pypdf | The AI, document and file libraries live in Python |
  | Data | SQLite (+ FTS5 + sqlite-vec) | One file, works offline, easy to back up |
  | Downloads | `hf-hub` (Rust) + HF API checksums | Resume, SHA256 check, licence shown |
  | Speech | whisper.cpp (Vulkan) + sherpa-onnx | Offline transcription and speaker labels |
  | Phone link | iroh (MIT/Apache); Tailscale `tsnet` + Headscale fallback | Encrypted QR pairing, works away from home |
  **Rules for reused code:** lock exact versions, keep our own copy, auto-generate the licences screen (`CLAUDE.md` → Building).
  **Still to prove on the PX13 (Phase 1):** Python sidecar vs Windows Defender, WeasyPrint install size, Vulkan vs ROCm speed.
- [x] Mock-ups: 3–4 options for the main screen (chat + command bar + sidebar). Ali picks one. → **K2 + All + Chat/Organizer + Assistants, look N5** (Ali's OK 2026-12-03). Spec: `docs/MAIN_SCREEN.md`.

**Strength goal (Ali, 2026-12-03): "as strong as possible in everything."** Every feature is built to get as close to the cloud models as the laptop allows, and is **measured**, never just claimed. How:
1. code does exact work (tools); 2. hard jobs are split into small checked steps (planner + worker, FULL_PLAN §5.1 #6, §5.3); 3. self-check and second opinion; 4. Claude only with Ali's approval for the hardest cases. Honest limit: a laptop model can't fully match the biggest cloud models on the hardest reasoning; the strength tests show where.

## Phase 1 — Core ⭐ (~4–6 weeks → usable app)
- [ ] Hidden engine service: starts with Windows, self-repair, loads and unloads models.
  Progress: core built and tested in `app/engine/` (`docs/ENGINE.md`): supervisor, restart rules, memory planner, probe chooser, status line; 40,000+ generated cases at 100 %, 8 real-process tests. App window (`app/desktop/`, step 1) starts it quietly, shows its status, stops it on close. Load/unload through router mode (step 2) done and tested with the real llama-server (swap 713 ms with tiny models). Step 3: start with Windows + Windows installer built and every test passing on real Windows (GitHub). PX13: **Engine ready in 6 s, 0 restarts** (2026-12-03). Still to do: models on the PX13 (needs the Models screen) for the memory probe and ~10 s swap.
- [ ] **Memory probe:** test the ways to use all 96 GB on Windows (`docs/MODELS.md` "Using all 96 GB"); code picks the first that works. Then test teams A/B/C and keep the strongest.
- [ ] **Models screen inside the app:** hardware check → recommended models → download with resume, checksum, licence shown, ask first. No LM Studio needed.
  Progress: design agreed: automatic + "use a model yourself" (`docs/MODELS_SCREEN.md`). Safe downloader built and tested (resume, size check, SHA-256; 22,500 cases 100 %). Auto chooser built and tested (22,500 cases 100 %, 5/5 mutations). Model list built (`app/engine/catalog/team_p.json`): 6 models, pinned commits, real sizes and SHA-256, online-checked against Hugging Face (9/9). **Screen built and wired** (Rust desk `src-tauri/src/models.rs` + `src/ModelsScreen.tsx`): ask-first download with progress/ETA, pause/continue, free-space check, engine restart after a model arrives, "Use a model yourself", decision log (U6), Advanced load/unload; EN/AR, light/dark; 22,500 sentence cases 100 % + 7 desk tests. Still to do before ticking: the hardware check, and a real download + load on the PX13.
- [ ] One installer + 3-screen first-run wizard.
- [ ] Main chat + command bar, Arabic/English RTL, Attune look.
  Progress: chat built (`ChatScreen.tsx`, `src-tauri/src/chat.rs`): job → model → load/swap → word-by-word answer, Stop, history; the type box on every screen sends to the Chat. Tested end to end with the real engine + tiny real models (first word 245 ms, swap 413 ms on the build server). Saved chats built (side list, search in any Arabic spelling, trash with a backup; Lesson 20). Web search built (Ali's P1: asks first when Off, searches by itself when On, private things always ask, sources with "opened" time, "may be old" when offline; Settings → Internet; Lesson 23); then rebuilt free with no key (Ali's S1–S8: the model understands and plans; DuckDuckGo/Wikipedia/Open-Meteo/rates; up to 3 rounds, deep 5; code checks every number; the model spots names and code re-checks; Lesson 24; Brave archived); then R7 engine parts (two search sites merged, saved searches, Speed/Balanced/Deep, find-by-meaning measured 80 % → 97 % top-3; Lesson 25), and its screens (built after Ali's OK, 2026-12-05). R4 accuracy checks built in code and wired into the chat (B2 ✓✓ two different sites, B3 page dates, B4 more reliable value wins, B5 every [n] checked; 120k cases; Lesson 26); their screens built after Ali's OK (plan card before Deep, report card, ✓✓, dates, reliability "Why?", warnings, copies; Lesson 30). T1 tester build built (signed screens, key in Windows' safe store; Lesson 27); the signing key waits for Ali's OK. Still to verify live on the PX13. Still to do: real models on the PX13, Organizer chat, command-bar actions.
- [ ] **Router + model team:** a manager model routes to specialists; switching takes ≤ ~10 s.
  Progress: fast job finder by code (`app/engine/src/jobs.rs`): 20,000 generated + held-out 100 %, 0 wrong while sure; fresh sentences 37/40 → 39/40. Still to do: the manager model for the not-sure cases, and the ≤ 10 s swap measured on the PX13.
- [ ] **Skills** (Claude-format skill files, auto-picked, "Add skill" button).
  Progress: engine built and tested (`app/engine/src/skills.rs`, Lesson 35): reads SKILL.md (exact checks), notices scripts, first pick by words (sure only when one clearly wins; off-topic 0 picks). Screens wait for Ali's pick (K1–K4, five-tools options page). Built after Ali's picks (2026-12-05: AI1, K-AI, K-U1–U5 "exactly like Claude", Lesson 38): the model picks by name + description (word match only a hint), code checks the name; SKILL.md read only when picked, extra files only when the model names them; Skills screen (on/off, show, upload .zip/SKILL.md, remove/replace to trash, download .zip for Claude); built-in skill creator with "Save to my skills"; scripts never run (wait for the code box). 22,500 store + 22,500 reply cases 100 %, 4 pretend-engine chat tests, screenshots EN/AR light/dark 1280/390. Still to do before ticking: the real models' pick rate on the PX13, and running scripts once the code box exists.
- [ ] **Memory** (view / edit / delete everything).
  Progress: store built and tested (`src-tauri/src/memory_store.rs`, Lesson 36): safe file writes + backup, trash/undo, Arabic-spelling search, secrets refused, prices spotted; 22,000 action sequences 100 %. In the chat after Ali's picks (2026-12-05: M-AI, Lesson 39): the model decides what to `remember` (group + wording) and uses `recall`; code stores safely (secrets refused, same fact once, full at 5,000 said plainly); 🧠 line with Undo (to trash); 22,500 memory-call cases 100 %. Still to do: the Memory screen (M-U1–U5 not ticked by Ali yet).
- [ ] **Tools:** calculator, unit converter, Excel/CSV reader, code runner, date and money math.
  Progress: exact calculator with units built and tested (`app/tools/`, `docs/TOOLS.md`): fend-core + our safety rules + our own rounding; 1,000,000 random cases at 100 %. Date maths (Egyptian weekend, holidays, month ends) built and tested, 2,500,000 at 100 %. Excel/CSV reader built and tested (calamine + our own CSV parser), 300,000 at 100 %. Egyptian units + Arabic unit words built and tested, 500,000 at 100 %. Calculator and date questions now answered in the chat by code (Lessons 18–19). Money with Ali's own rates built and tested in the engine (exact, 30,000 cases 100 %; Lesson 29); money in the chat built after Ali's OK (2026-12-05, Lesson 31): the model reads the question, code checks it, the rate comes from the web (direct → opposite → via USD, ✓✓ with a second site), code does the maths; 40,000 generated cases 100 %. Bank buy/sell line built (2026-12-05, Lesson 34): Egyptian bank sites only, buy ≤ sell, both within 3 % of today's rate, amount range by code; 40,000 generated 100 %, 4/4 mutations. Still open: the real Brain's pass rate and a real bank page tried on the PX13. Hijri dates + Egypt holiday list built and tested in the tools (2026-12-05, Lesson 32): Umm al-Qura + tabular, reading Arabic/English, Sham el-Nessim, moon days marked expected; 20,000 cases 100 %; Hijri in the chat built after Ali's OK (2026-12-05, Lesson 33): today's date from the web first (two sites) with the laptop as backup, "Use Egypt's date" (moves forced neighbour months), convert, holidays, working days, Settings → Dates, Hijri line switch off by default; 70,000+ generated cases 100 %. Code runner built after Ali's picks (2026-12-05, C-AI + C-U1–U4 + K-U5, Lesson 40): the AI calls `run_code` itself; locked box `app/codebox` (Windows AppContainer + Job Object; bubblewrap on Linux) + Python wall `runner.py`; internet and saving ask every time; 3 tries; skill scripts only in the box; 22,500 escape/maths cases 100 %, 10 box + 7 chat tests. Still to do: run the Windows wall on Windows (PX13 or one CI run with Ali's OK), pack Python for Windows.
- [ ] **Learning from corrections** (saved examples, approved templates).
- [ ] Word / Excel (tested formulas) / PDF / PowerPoint creation with company templates.
- [ ] "What happened" activity log + automatic backups.
- [ ] Optional "Ask Claude" escalation, only with Ali's approval (strengthener #8).
- [ ] **Maths solver:** SymPy (BSD) in the Python sidecar: equations, systems, algebra, derivatives, integrals, limits, matrices; exact when possible, "approximate" or "can't solve" otherwise. Hard problems: split → solve each step with code → check each step (put the answer back) → explain. The model shows the equation it understood before solving.
  Progress: solver built and tested (`app/sidecar/maths/solver.py`, Lesson 37): solve/systems/diff/integrate/limit/det/inverse/simplify, every answer checked independently, safe reader (20k fuzz, nothing ran), 10 s limit; 30,000 generated + held-out 100 %, 4/4 mutations. In the chat after Ali's picks (2026-12-05: AI1 + X-AI, Lesson 39): the model calls `maths` itself (tool loop like Claude), code checks every number of the answer against the results and makes the model correct it (✎); 3 pretend-engine tests with the real helper, 22,500 number-check cases 100 %. X-U1–U4 built after Ali's word (2026-12-05, Lesson 41): maths card with "I understood" + Edit, ✓ checked with how, teacher steps each checked by code (Show steps), maths panel (∫ d/dx lim matrices, solved by code, "Ask the AI about this"), approximate in coral with real/complex counts. Still to do: the real models' tool-call rate on the PX13, packing Python for Windows.
- [ ] **Strength tests (one per area):** maths (easy → very hard), Egyptian/formal Arabic, documents, coding, Ali's crane work. Each runs the local models with and without tools/splitting, reports the honest pass rate per level, and shows where to ask Claude. Re-run when models change.

## Phase 2 — Knowledge (~4–6 weeks)
- [ ] Libraries with book + page citations.
- [ ] Transcriber + WhatsApp/Telegram chat processing.
- [ ] PDF app (read, edit, write and type on pages, notes saved into an app folder or a library; FULL_PLAN §9.2), converters, smart PDF → Word.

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
