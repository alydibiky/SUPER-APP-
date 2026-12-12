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

### 2026-12-12 (85) — Merge to main (Ali: "yes"), video timeline + music, library answers as Markdown, ERP options, PX13 test guide
- **Done:** Ali OK'd merging `claude/zen-allen-ucpdcd` to main once its Windows build is green (see the Main line below).
  Branch audit (unshallowed clone): of 43 branches only zen-allen held work not in main; the rest are in main or are
  notes only (the old public-build-copy tool on `ccr-1f9ea950-txv7fj` is not needed now that the repo is public).
  Built: Video drag timeline (`video.ts` `dragPart`, one rule; grips in `VideoScreen.tsx`), music picker
  (`video_desk::video_music_pick`; **real bug:** the plan's `music` was never given to the engine, so nothing was
  mixed), Show in folder (`fileOpen`). Library answers (`LibAnswer.tsx` CitedAnswer) drawn with `Markdown` and the 📖
  chips as private-use tokens (`markdown.tsx` `tokenOf`, `tok`). Tests: tests/videoDrag.test.ts (10k + held-out 2.5k,
  0 wrong, 2/2 mutations), tests/citedMarkdown.test.ts (10k HARD + held-out 2.5k, 0 wrong, mutation caught),
  shot_video (real mouse drag, music, folder; all passed), shot_library passed; vitest 81 files / 534; cargo check ok.
  ERP options page (Ali: can the app input into his ERP like an employee?): https://claude.ai/artifact/Er7MSi6UjLuEHvPzCJAgc9
  (`scripts/mock_erp.py`, MOCKUPS.md). PX13 test guide: `docs/TEST_ON_PX13.md`. Lesson 169.
- **Not done / blocked:** PX13-only checks (memory probe, ≤10 s switch, strength run, live sites, toasts, PC typing,
  video music on Windows, Attune with the phone, RR4 Blender). Arabic typing through adb (needs an input app on the
  phone; ADBKeyboard is GPL → not used). Phase 4 business screens: Ali did not pick BZ1–BZ4 (2026-12-11).
- **Waiting on Ali:** ERP picks (ES/EM/EK/EC/ET + which ERP and its address); the PX13 test (docs/TEST_ON_PX13.md);
  the Claude Duet screenshot.
- **Next step:** after Ali's ERP picks → combined page → OK → build on `sites_desk` + `site_act` (recipe recording
  EM2, batch OK EK3, read-back compare EC1, a Your-tasks run ET2). Merge this branch's own commits to main after
  their Windows build is green.
- **Lesson:** Lesson 169.

### 2026-12-12 (84) — QA2 Attune tests built (side bar → Attune tests)
- **Done:** the auto-tester moved into the app: `app/sidecar/attune_test/` (probe.py + tests + sample app + the runner
  `attune_test_app.py`: step lines, ask before marked steps, devices); old folder keeps a README pointer; packed for
  Windows (pack_python_windows HELPERS). Rust `attune_test_desk.rs`: `step_flag` (sites_store::act_kind rules: send /
  submit / approve / confirm / delete / pay ask; passwords + card numbers refused), `check_steps`, `write_steps`
  (model + one retry), store, run in the background with ask/answer/stop, last result kept, screenshots only from its
  own folder, adb download (8,188,601 bytes, SHA-256 pinned) after Yes. Screen `AttuneTestsScreen.tsx` + `attuneTests.ts`
  (preview = the approved example). Tests: tests/attune_tests.rs (10k + held-out 0 wrong, 62 %; whole path on the
  sample app), Python 7 + 3, attune_tests.test.ts, shot_attune_tests (all checks passed). Lesson 168.
- **Not done / blocked:** a real run with Ali's phone + Attune on the PX13; Arabic typing through adb (adb can't).
- **Next step:** after the Windows build: report to Ali; what's left needs the PX13 (RR4, real runs) or his picks.
- **Lesson:** Lesson 168.

### 2026-12-12 (83) — Attune auto-testing: options page for its look (engine already built)
- **Done:** checked Phase 3's last item: Attune ask_model answers are built (attune_link.rs); the auto-tester engine is
  built (app/attune-test-probe, helper Task 34) but its screen was never designed → options page QA1–QA5 (QA2
  recommended) https://claude.ai/artifact/T7RytW9iLp1i7LrbexSLAL, logged in MOCKUPS.md.
- **Waiting on Ali:** QA picks; the Claude Duet screenshot; trying the newest installer; RR4 needs the PX13.
- **Next step:** when Ali picks QA: combined page → OK → build (adb download asks first; Google licence, not shipped).
- **Lesson:** none (options page only).

### 2026-12-12 (82) — Windows build found a real LC5 bug: Git rewrote line endings → fixed
- **Done:** Windows build 48973812651 failed `git_copy_switch_on_and_back`: with Windows' usual Git setting
  (core.autocrlf=true) the switched-on file had \r\n, not the bytes that were tested. Fixed in the one place the app
  runs Git (`self_change::git_in`: `-c core.autocrlf=false`), and "Get the code" clones with it. New: a source folder
  with changes not saved in Git is refused in words (`source_has_changes: <files>`) before any copy is made. The test
  now turns autocrlf on (reproduced on Linux first, then fixed); it also checks the refusal. My own first try cut the
  first letter of the file name (git_in trims its output) — caught by the new test, fixed.
- **Next step:** watch the new Windows build; then RR4 (PX13), Phase 3 rest, Phase 6 extras — not Phase 4.
- **Lesson:** Lesson 164 (added: line endings).

### 2026-12-12 (81) — Loose ends: shot_js3 and shot_r7 pass again (script fixes, said openly)
- **Done:** `shot_js3.cjs`: at phone width the side bar is folded, so Settings is pressed at desktop width (like the other
  scripts). `shot_r7.cjs`: the repeat question is checked on Balanced (R6 saved search: "saved … ago" + Search again
  ✓), because since R4 (Ali's A3 "plan first") Deep is a fresh research with its plan; Deep is checked separately
  (plan → Start → "Deep (your pick)"); the "ask first" internet card is pressed again for the 2nd question; the
  Eastern-digit check reads R7's Internet section only (Ali's English-first rule makes newer sections English).
  Nothing in the app changed. Full Rust suite: 79 ok, 0 failed. vitest 78 / 524.
- **Next step:** RR4 (needs the PX13), Phase 3 rest (Attune agents on the laptop's models, Attune auto-testing), Phase 6
  extras — not Phase 4. Check PLAN.md for what's approved before building.
- **Lesson:** none (test scripts only).

### 2026-12-12 (80) — VI1 video editor (Windows' own engine, no FFmpeg): say it → checked plan → Make it → timeline
- **Done:** `video_plan.rs` (checks: parts inside / ≥ 0.5 s / sorted / no overlap / add up to the asked length ±0.5 s,
  `asked_length` (EN + AR + 1:30), `silences`, `without_silences`, `retime` subtitles, `cover` crop, `make_edit`,
  `plan_with` = model + one retry). `video_desk.rs` (video_pick / source (picked only) / transcribe (Transcriber) /
  plan / check / save (new name, MP4 only) / logo). Screen `VideoScreen.tsx` + `video.ts` + engine `videoEngine.ts`
  (mp4box 2.6.0 BSD-3 + mp4-muxer 5.2.2 MIT, kept copies in app/desktop/vendor/npm, SHA-512 = lock). Side bar: Video.
  Tests: tests/video_plan.rs (10k + held-out 0 wrong), scripts/test_video_engine.cjs (real WebCodecs: 135/135 right
  frames, 4.50 s, 360×640, silence 4.00–5.50), scripts/shot_video.cjs (all checks passed). Lesson 167.
- **Not done / blocked:** real phone videos + the real model on the PX13; music picker on the screen; a drag timeline
  (numbers for now); "Show in folder" after saving.
- **Next step:** loose ends (shot_r7, shot_js3), RR4 (PX13), Phase 3 rest (Attune agents on the laptop's models,
  Attune auto-testing), Phase 6 extras — not Phase 4.
- **Lesson:** Lesson 167.

### 2026-12-12 (79) — PC control types into other apps (type / key steps; Enter asks; passwords and cards never)
- **Done:** `pc_desk.rs`: steps `type` (app + text ≤ 2000) and `key` (KEYS list); `gate_step` → `type_text` /
  `press_key` (covered by the plan's OK) / `press_send` (Enter, Ctrl+Enter: asks on its own); `no_type_window`
  (sign-in/password/bank/payment titles), secrets in text refused; typing apps need the first-time app OK too.
  `win_type.rs` (Windows only): finds the window by title, brings it in front, SendInput Unicode in pieces of 40,
  checks the same window is still in front before each piece, else stops. Compiles for x86_64-pc-windows-msvc (checked
  with a small crate). `memory_store::card_like` fixed (a card next to other numbers). Screens: pc.ts step lines,
  typing preview, `shot_pc_typing.cjs` (all checks passed); shot_pc still passes. Tests: typing_exact,
  typing_generator (10k + held-out 0 wrong, 72 %), card_next_to_other_numbers, pc_typing.test.ts. Lesson 166.
- **Not done / blocked:** real typing on the PX13 (a window running as administrator refuses keys: said in words).
- **Next step:** VI1 video editor (Windows' own engine, VI4-N: no FFmpeg) — check its approved mock-up first; then
  loose ends (shot_r7, shot_js3), RR4 (PX13) — not Phase 4.
- **Lesson:** Lesson 166.

### 2026-12-12 (78) — LC5 last step: "Make the new app" (tools, get the code, build, install — each risky step asks)
- **Done:** `self_change.rs`: `TOOLS` + `winget_line` (fixed lines), `build_steps` (copy engine/engine-cpu/engine-jais
  from the running app, pack Python with `scripts/pack_python_windows.py`, `npm ci` if needed, `npx tauri build`),
  `newest_installer`, `clone_url` (https GitHub owner/repo only). `self_desk.rs`: `changes_tools`,
  `changes_install_tool`, `changes_clone` (empty folder only → becomes the source), `change_make_app` (background, step
  shown), `change_install_app` (opens the installer). Screen: Settings → Changes → Make the new app (tools with Install
  asking first, Get the app's code, Make the new app, Install the new app asking first). no_black_windows allows the
  installer window. Tests: make_app_exact, changes.test.ts (6), shot_changes (all checks passed). Lesson 165.
- **Not done / blocked:** a real build on the PX13 (20–40 min, ~15 GB). Not tried here (Linux has no Windows build).
- **Waiting on Ali:** the Claude Duet screenshot; trying the newest installer.
- **Next step:** PC typing into other apps, VI1 video editor (Windows' own engine), RR4, loose ends (shot_r7,
  shot_js3) — not Phase 4.
- **Lesson:** Lesson 165.

### 2026-12-12 (77) — LC5: the app changes itself like Claude (plan + preview → copy → all tests → OK → back to before)
- **Done:** LC5 was already approved (LC1–LC9 OK, 2026-12-09; SI-1…SI-5 on phase56_combined), so no new mock-up.
  `self_change.rs`: `check_path` (inside the source only; no .git, secrets, build folders, `..`, `C:`, `:`),
  `check_edits` (never delete a file, never remove a test, at least one new test = P1), `is_red` (SI-5 safety files →
  two OKs), `read_run` (cargo + vitest summaries), `Changes` stages (plan → building → tested → on → undone / failed /
  dropped), `Repo` (Git branch `change/<id>` in `.changes/<id>`, fixed test commands, `merge --ff-only`, `revert`),
  model steps `plan_change` (pick files → understood + preview, preview may not run code) and `write_change` (one
  retry with the refusal told). `self_desk.rs` + Settings → Changes (`ChangesSection.tsx`, `changes.ts`): source folder,
  ask → Plan it, preview in a no-script frame (fits its height), OK, build it / Change something, What changed, red
  warning + second OK, Switch it on, Back to before. Tests: tests/self_change.rs (exact, stages, stand-in model, a real
  Git run, 10k + held-out 0 wrong, 71.7 %), tests/changes.test.ts, shot_changes (all checks passed). The generator found a
  real bug (an invisible mark + spaces hid a red file), fixed. Also: DA1/DW1 committed (411c740); licences.json updated.
  Full Rust suite after fixes: 78 ok, 0 failed (`no_black_windows` first caught the new Git start without `quiet`). vitest 77 / 522.
  Main build 48965292244 (merge of ea6861f): success.
- **Not done / blocked:** on the PX13 LC5 needs a Git copy of the source + Rust/Node build tools, and making the new
  installer after "Switch it on" is not automatic yet (next LC5 step: a "Make the new app" button that runs the build and
  offers Restart). Not tried with the real model.
- **Waiting on Ali:** a screenshot of his Claude Duet Tasks tab + one opened task; trying the newest installer.
- **Next step:** LC5 "Make the new app" step (or ask Ali first whether the app should clone its own source); then PC
  typing into other apps, VI1 video, RR4, loose ends (shot_r7, shot_js3) — not Phase 4.
- **Lesson:** Lesson 164.

### 2026-12-12 (76) — The assistant drafts replies first (DA1) + Windows notifications (DW1)
- **Done:** `duet_desk.rs`: `draft_reply` (the model drafts a reply for rfq/payment/question mails right after judging;
  `check_draft`: whole numbers and addresses must be in the mail; one rewrite with the problem told; else no draft),
  `reply_card` (to the sender, "Re:" once), `FILL_IN` ("[Ali: fill in]" drafts open in the chat, never to sending).
  `tool_box.rs` run_pending "mail_send" → `send_mail` (lib.rs: Connections press_send + take_approval + Gmail send).
  DW1: `duet::toast_text` + `DuetDesk::to_toast` (each message once, titles only, off switch `duet_toast`; seeded at
  start), shown with tauri-plugin-notification =2.8.1 from the 5-minute loop and after each task run. Screens:
  NeedsYou shows "Ready for you: …" with the draft; Settings → Assistant has the notification switch. Tests:
  tests/duet_drafts.rs (10k + held-out 0 wrong), duet.test.ts, shot_duet (all checks passed). Lesson 163.
- **Not done / blocked:** real Windows notification + real Gmail send need the PX13 with Gmail connected. Late-invoice
  reminders are not pre-drafted (no customer address in the sheet): Do it still drafts them in the chat.
- **Waiting on Ali:** same as (75).
- **Next step:** #11: LC5 self-improving app (needs a mock-up first), PC typing into other apps, VI1 video editor,
  RR4, loose ends (shot_r7, shot_js3), Phase 3 rest, Phase 6 extras — not Phase 4.
- **Lesson:** Lesson 163.

### 2026-12-12 (75) — Website actions (site_act) + Tasks like Claude Duet (TLD)
- **Done:** Website actions: `sites_store.rs` `Act`, `act_kind`/`check_acts` (click, type, select, enter, go same
  site only; send/submit/sign-up/order/buy/confirm/delete → wait for Yes; payments and password boxes refused; longest
  phrase wins), `act_script` (does the steps in the page, stops at a missing target, returns missed + steps done);
  `sites_desk::act_on` (hidden window, signs in once, checks the host); `tool_box.rs` `site_act` (laptop → "On <site>:
  send?" card with Allow once; phone/daily task → waits in the list; `run_pending("site")` checks again). Chat card +
  progress lines (`ChatScreen.tsx`, `toolsText.ts`). Tests `tests/site_acts.rs`: steps 10k + held-out 0 wrong (70.8 %
  shapes), page script in Node 10k + held-out exact, the tool through the tool box. Lesson 161.
  TLD (Ali: "exactly like Claude Duet", then "TLD OK"): `TasksBoard.tsx` replaces the card list (old one archived in
  `archive/agent-tasks-cards/`): Waiting on you · Active · Upcoming · Resolved · All (Scheduled with switches,
  Resolved, Archived, Pause all), thread per task with decision cards (Allow once · Edit first · Not now), Mark
  complete, reply to Claude. Rust: `agent_tasks::board`/`run_waits`, Run.actions/done_ms, Task.archived,
  State.paused; commands tasks_archive/complete/pause_all; Settings → Assistant has "Pause all scheduled tasks".
  Tests: board 10k + held-out 0 wrong (94.4 % shapes), agent.test.ts, shot_tasks (all checks passed). Lesson 162.
  Look options: mix page v1 → v2 like Duet (https://claude.ai/artifact/BUqywFwJY11oU3Fd7WZtZC), logged in MOCKUPS.md.
- **Not done / blocked:** the real WebView2 window (clicking on a live site) is untested until the PX13. The tasks
  thread's "Edit first" opens the run's chat (no in-card editor).
- **Waiting on Ali:** a screenshot of his Claude Duet Tasks tab + one opened task, to match labels exactly; whether to
  keep "always allow this step" out (his DA1 says send/pay/sign/delete always ask).
- **Next step:** #10 Windows toast notifications for new notices + AI-prepared drafts for Needs you; then LC5, PC
  typing, VI1, RR4, loose ends (not Phase 4).
- **Lesson:** Lessons 161 (website actions) and 162 (Tasks like Claude Duet).

### 2026-12-12 (74) — Your tasks: the daily agent (LC2 + LC3) + read_site tool
- **Done:** `agent_tasks.rs` (name + instruction + time + days: every day / Egypt working days with Friday, Saturday
  and official holidays off (tools/hijri.rs + Settings → Dates) / days you pick; asleep → once when it wakes, "ran
  late"; marked before running; engine busy → tried again each minute for 2 h). `agent_desk.rs`: every minute, a due
  task runs as one chat turn with defer on (outward steps wait for Ali's Yes, like the phone; payments refused);
  report → Needs you (new Duet source "tasks", existing assistants get it on, Ali's own choices kept); commands
  tasks_view/save/switch/delete/run_now. `tool_box.rs`: `read_site` (reads a Settings → Sites site with Ali's sign-in;
  only listed sites; sign-in page → "sign in once"). Screen: Automations → Your tasks (`AgentTasks.tsx`, `agent.ts`),
  NeedsYou opens a task's chat, Settings → Assistant lists "Your tasks". Form inputs styled (Sites form too).
  Tests: tests/agent_tasks.rs (10k + held-out 0 wrong, 97.5 % shapes; read_site through the tool box; Duet
  migration), tests/agent.test.ts, scripts/shot_tasks.cjs (light/dark 1280/390, all checks passed). Lesson 160.
- **Not designed with its own mock-up:** LC2's screen was OK'd as words on the like-Claude page (no picture). I built it
  in the Settings → Sites style; Ali may want options for its look.
- **Not done / blocked:** acting on websites (clicking, filling forms) is not built: read_site only reads; LC3's
  "submit asks first" applies once that exists. Real runs need the PX13's model.
- **Waiting on Ali:** try a task on the PX13; say if the Your tasks card's look is OK or wants options.
- **Windows builds: green.** 48935721530 (Sites) and 48942465736 (Sites + Your tasks, commit deeb66d): all Windows tests pass. Installer: https://github.com/alydibiky/SUPER-APP-/actions/runs/48942465736 → Artifacts → SuperApp-Windows-installer.
- **Next step:** Ali tries the installer on the PX13; then LC5 (changes to the app like Claude) or website actions.
- **Lesson:** 160.

### 2026-12-12 (73) — In-app browser with your own sign-in (LC1 + LC9) → the assistant's websites work (DU-U3)
- **Done:** `sites_store.rs` (https-only addresses through the gate's `site_host`; daily time in Egypt time, once when
  the laptop wakes = "ran late"; new lines only, clocks ignored, Eastern digits/spaces/invisible marks = same line;
  notice where the AI's one line is kept only if every number is on the page; the read and password-typing scripts).
  `sites_desk.rs`: Settings → Sites commands, the site window (NO permissions: label in no capability file, test
  `site_windows_have_no_permissions`), page text back through `https://superapp-return.invalid/<nonce>`, passwords in
  Windows Credential Manager `SuperApp/site/<host>` only when Ali presses Save, typed only after
  `fill_saved_password` passes; hidden check window signs in with a saved password, else "Signed out of …".
  `duet_desk.rs`: websites source now checks the watched sites (was "coming"). Screen: `SitesSection.tsx`,
  `sites.ts`, `sitesText.ts`, Needs you "Where I saw it" on a website opens it in the app's browser. 40 new EN lines.
  Tests: tests/sites.rs 10k + held-out ×4 generators + 10k password-typing in Node + desk test; tests/sites.test.ts;
  shots `scripts/shot_sites.cjs` (light/dark 1280/390, all checks passed); duet sample now has the website message
  (tests/duet.test.ts and shot_duet.cjs updated to 5 messages, said openly). Lesson 159.
- **Not done / blocked:** the window path (WebView2 open/read/type) is not run in this Linux container; it needs the
  Windows build and a try on the PX13. "Check now" uses the code line, not the AI's (the 5-minute loop uses the AI).
  Windows toasts still open (from 72).
- **Waiting on Ali:** try Settings → Sites on the PX13: Add the supplier portal, Open, sign in, set 09:00.
- **Next step:** dispatch/watch the Windows build for this branch; then the daily agent LC2/LC3 (tasks at their own
  time that act on a site, asking before send/submit/buy) on top of `sites_desk::look_at`.
- **Lesson:** 159.
- **Note:** this container needed `apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev
  librsvg2-dev libxdo-dev` and `npm ci` in app/desktop before building/testing.

### 2026-12-12 (72) — The assistant that writes first (Claude Duet-like, DU-U1…U9) + Windows case-rename fix
- **Done:** Ali picked DW1, DS1–DS5, DA1, DQ1, DL1 + DL2 and OK'd the combined page (DU-U1…U9 + DU-OK, no notes).
  `duet.rs` (notices told once, quiet times in Egypt time with urgent passing, your rules + learned rules with reasons,
  removed learned rules never return), `duet_watch.rs` (late invoices from Excel with money checked; papers ending from
  file names), `duet_desk.rs` (checker every 5 min: Excel when changed, papers every 30 min, Attune board, Gmail every
  15 min with the AI judging and code checking numbers; websites show "coming" until LC1), screens: Needs you (side bar +
  number), Settings → Assistant, phone cards (Do it puts the request in a new phone chat). Tests: tests/duet.rs
  (10k + held-out invoices and papers 100 %), tests/duet_desk.rs (real .xlsx), phonelink/tests/duet_phone.rs (10k +
  held-out), tests/duet.test.ts, scripts/shot_duet.cjs. Lesson 158.
  Windows build 48897655986 failed: pc_desk refused a rename that only changes capitals ("Report.pdf" → "report.pdf")
  because Windows says the name exists. Fixed (same file, nothing written over); the existing generator covers it.
- **Not done / blocked:** websites source needs the in-app browser (LC1); Windows toast notifications (only the badge
  and the phone for now); a prepared draft by the AI before Ali presses (today Do it opens the chat to draft it).
- **Windows build 48909715230:** the case-rename fix works there (10k pass); one test check was blind on Windows ("is_file" ignores capitals, so a broken model that skips a case-only rename wasn't caught). The disk check now compares exact names from the folder listing.
- **Windows build 48913992331: green** (all tests pass on Windows). Installer: https://github.com/alydibiky/SUPER-APP-/actions/runs/48913992331 → Artifacts → SuperApp-Windows-installer (72 MB).
- **Waiting on Ali:** try the installer on the PX13.
- **Next step:** LC1 (in-app browser sign-in) so the websites source works.
- **Lesson:** 158.
- **Note:** the disk filled up (target/debug/incremental 14 GB): build with CARGO_INCREMENTAL=0.

### 2026-12-11 (71) — PC control (PC1–PC5, LC4) + skill library (173 skills) + Claude Duet options
- **Done:** PC control: `pc_desk.rs` plan → permit (Always / Just this job / No) → one OK → run with ✓ per step; Stop
  three ways (always-on-top Stop window, Ctrl+Alt+Backspace, mouse in the top-left corner); never overwrites or deletes.
  tests/pc_desk.rs 10k + held-out (63 % shapes). Real bugs found: a No inside an Always folder was ignored; the
  "screen" window was missing from capabilities/default.json (tests/window_permissions.rs). Lesson 156.
  studioCut generator: seed mixed so the 60 % shape check passes in every clock window (min 49.3 % → 90.3 %, said
  openly: a generator fix, 0 wrong answers before or after).
  Skill library (Ali: "download these skills to my app"): `scripts/vendor_skills.py` copies 13 collections at pinned
  commits into `app/sidecar/skills-library/` (LICENSE + SOURCE.md each, library.json): 173 skills; 6 left out with the
  reason (claude-api description 1,071 letters; doc-coauthoring + template-skill licence not MIT/Apache; claude-mem
  do + make-plan are links; openclaw no header). `install_library` adds them once, OFF, source "library:<collection>",
  never over Ali's own (his humanizer kept), never back after removal. Licences screen: new "skills" group (478 parts,
  0 not safe). Packing copies the library (skill scripts incl. .cjs); the authors' own test_*.py files are left out, so the "no test file shipped" check is unchanged. Lesson 157.
  Claude Duet options page (DW/DS/DA/DQ/DL, 17 options): https://claude.ai/artifact/SvpkxQBNiyKUz9RVPaLhTX
- **Not done / blocked:** Duet build waits for Ali's picks. Still approved and open: daily agent LC1–LC3 (in-app
  browser sign-in), typing into other apps (PC control), self-improving app LC5/SI, video VI1, RR4 Blender (PX13).
  Old shot scripts: shot_t2, shot_library, shot_licences fixed (stale selector / sample from the OCR pack / counts now read
  from licences.json). Still failing: shot_r7 (Deep now always runs a fresh plan, so no "saved … ago" + Search again;
  Arabic Settings shows Western digits since English-first lines) — check against Ali's R7 picks before changing
  the app or the check; shot_js3 (feat-settings never becomes clickable, not looked into yet).
  The (70) "Open" line about studioCut was not updated by the last session's sed: it is solved (see above).
- **Waiting on Ali:** picks on the Duet page; which library skills to switch on (recommended: frontend-design,
  humanizer, security-audit, diagram-design).
- **Next step:** build Ali's Duet picks (reuse pending_actions.rs, gmail_desk, excel_folder, phone link).
- **Lesson:** 156 (PC control), 157 (skill library).

### 2026-12-11 (70) — Personal agent waiting actions (PA3/PA4) + Files like Notion (LC6)
- **Done:** `pending_actions.rs` + tool box "defer" for phone turns: a step that changes something (outside tool, a
  price to remember) waits as one exact action; Yes/No on the phone (phone_side `actions:*` polls, MobileApp cards) or
  the laptop (WaitingActions card above the chat); runs once, the gate checks again; phone says "Your laptop is asleep
  or off · I'll answer when it wakes" (PA4). Tests: tests/pending_actions.rs 10k + held-out + e2e through the tool box;
  phonelink/tests/actions_phone.rs 10k + held-out. Lesson 154.
  LC6: Files → Library (Table / Board by project / Gallery), `files_rows` / `files_set` in organize_desk.rs, AI fill
  never over Ali's own values and never a crane not in the name; invisible-mark bug fixed. Lesson 155.
- **Main:** a16c858, Windows build GREEN: run 48867365051, installer https://github.com/alydibiky/SUPER-APP-/actions/runs/48867365051/artifacts/16570448536
  (two Windows-only bugs found by the build and fixed: the organizer refused any path containing AppData; Home3D.tsx
  vs home3d.ts clash ignoring case — renamed, plus a test that no two files differ only by case).
- **Not done yet (approved):** daily agent LC1–LC3 (needs an in-app browser that signs in like Claude in Chrome),
  PC control PC1–PC5/LC4 (Windows UI automation; the action gate rules are ready), self-changing app LC5/SI, video
  editor VI1 (Windows' own engine), Blender comparison RR4. All need Windows/the PX13 to build and test properly.
- **Next step:** PC control on the PX13 session: a Windows UI Automation helper behind `action_gate` (plan → Do it →
  ticking steps, Ctrl+Alt+Backspace stop), then the daily agent.
- **Lesson:** 154, 155.

### 2026-12-11 (69) — Finish-the-app picks + whole home steps 2–6 + files organizer built and merged
- **Done (claude/studio → main in this entry's merge; all tests green, numbers below):**
  - Idea inbox IB1/IB2 (Lesson 147), Food FO1–FO3 (143), Screen helper SC1/SC2 (144), Automations AE1–AE3 (141–142).
  - LP1 Learn on the phone (145): `answer_phone` (first answer wins, reviewed at the time Ali tapped), phone polls,
    morning card + Practice on the phone; tests/learn_phone.rs 10k + held-out.
  - MC1 outside tools / MCP (146): `mcp_desk.rs` (stdio + HTTP, keys in Credential Manager, OK once, action gate,
    stop survives restart), chat tool `outside_tool` + Allow-once card, Settings → Outside tools.
  - Whole home: step 2 furniture + one cutting list (148), step 3 3D/doors/dollhouse/walk (149), step 4 room renders
    with the shared path-tracing loop `renderWith` (150), step 5 PDF + DXF drawings (151), step 6 say it + trace (152).
  - Files organizer OR1–OR4 + LC8 (153): `organizer.py` (groups rule, undo one, exact copies, Recycle Bin + restore),
    `organize_desk.rs` (only Ali's own folders; logs named by the app), Files screen.
- **Test numbers:** vitest 497 passed / 10 skipped before the organizer (+organize test); cargo desktop 379/0 (+organize_desk 3,
  studio_desk 5); phonelink 37/0; mobile 2/0; engine 212/0; all Python helpers OK (2 pytest-style files pass under
  pytest); licences 465 parts, 0 not safe; generators 10k + held-out for every new part (numbers in each lesson).
- **Found and fixed by tests today:** the MCP stop was lost on restart; walking stopped at a wall's END but not its
  side; the PDF title overlapped the plan; the walls page ran off the paper with many walls; my own example sofa stood
  in a door swing. Generator fixes said openly: learn-phone stand-in laptop ignored time; shape signatures enriched.
- **Pre-existing, same on main (not fixed yet):** shot_library.cjs (8 problems: book-row text), shot_licences.cjs
  (16: expected counts/groups), shot_js3.cjs (feat-settings not visible at its width), shot_t2.cjs (looks for the old
  answer `.ans > p.pre`; answers are Markdown `md-answer` now, as fixed in shot_corr), shot_r7.cjs (waits for `web-search`).
  shot_own / shot_pdf failed only in the full loop under load and pass alone. Their expected texts are older
  than the screens; check each against the screen, then update or fix the screen.
- **Not done yet (approved):** video editor VI1 (Windows' own engine), personal agent PA/LC, PC control, self-improving
  app; RR4 Blender comparison (needs the PX13); the PDF has no Arabic font (Arabic room names show "?" in the PDF only).
- **Must check on the PX13:** render quality/time (here only software graphics), the real Recycle Bin restore, MCP
  Notion (needs Node.js), the Ctrl+Shift+Space screen helper.
- **Next step:** the personal agent (PA1–PA4 + LC1–LC9), then PC control (PC1–PC5), video editor (VI1), self-improving app.
- **Lesson:** 141–153.

### 2026-12-11 (68) — Whole home step 1 built; "finish the app" picks + combined page
- **Done:** `src/home/plan.ts` (walls, doors, windows, rooms, exact areas, snap + typed lengths, checks; 10k + held-out
  0 wrong, 99 %), `src/home/HomeScreen.tsx` (Design → Whole home: draw, click to change, Undo one step per field, Delete
  asks, rooms bring their walls), `shot_home.cjs`. Bugs found by tests: overlap check missed rooms sharing a side;
  example window id equal to a wall id; Undo per keystroke. Options page "finish the app" → Ali picked IB1, IB2, FO1–3,
  SC1, SC2, AE1–3, LP1, MC1 → combined page https://claude.ai/artifact/UdDkko6a6ak82Bd1PtRs7x (waiting for OK).
- **Not merged to main yet:** whole home step 1 (on claude/studio). Windows build 48770358401 (Learn + Automations)
  still running.
- **Next step:** after Ali's OK on the combined page: AE1–AE3 (Gmail/file triggers, real sending), then whole home
  step 2 (furniture + cutting lists), idea inbox, food, screen helper, LP1, MC1; video/PA/PC/SI/organizer as approved.
- **Lesson:** none new yet for step 1 (write it with step 2).

### 2026-12-11 (67) — Automations built (AU-U1–U5)
- **Done:** `sidecar/automation/automation_app.py` (save/switch/delete, dry run with an example event and real dates,
  risky steps ask or "Do everything", never pretended while not connected, runs + log + Undo, `due` for time rules and
  reminders), `auto_desk.rs` (automations / auto_ask, a once-a-minute ticker → "auto" events), `auto.ts`,
  `AutomationsScreen.tsx` (say it → check → dry run → save off; blocks; run log with Yes/No and Undo; per-automation
  switch asks twice), Settings → Automations "Do everything without asking me" (off, asks twice), reminders pop up.
  Tests: test_automation_app.py (page dates; risky; undo; time rules 10k + held-out checks, each run exactly once vs a
  separate model; broken check caught), tests/auto_desk.rs, shot_autos.cjs. Installer packs automation_app.py.
- **Not connected yet (said in the log):** email and file triggers (time rules run now; email/file run with "Run now"
  until Gmail/Files events are wired), risky steps' real sending (Gmail send through Connections next).
- **Next step:** wire Gmail arrivals → automations; then the whole home (Ali OK'd), step 1: walls, rooms, doors,
  windows, plan drawing, areas.
- **Lesson:** Lesson 141 — An assistant that does the safe jobs and asks before the risky ones.

### 2026-12-11 (66) — Learn built (LN-U1–U6); Windows installer was missing pdf/ and transcribe/; whole-home picks
- **Done:**
  - Learn: `sidecar/learn/learn_app.py` (lessons checked: one right answer each; grading right/almost/wrong; cards
    from anything checked; tags + search; streak + today in Cairo time; FSRS button times), `starter_tr.json`
    (4 Turkish lessons, checked), `learn_desk.rs` (learn / learn_ask / learn_read_photo via the OCR pack),
    `learn.ts`, `LearnScreen.tsx` (path, player with sound, My cards + save anything + photo, Practice),
    `MorningCard.tsx` on the main screen. Sidebar "Learn".
  - Tests: test_learn_app.py (lessons 10k + held-out 0 wrong 89 %, grades 10k + held-out 0 wrong, streak over 60
    days × 30 seeds across summer time, broken checker caught), tests/learn_desk.rs (end to end), shot_learn.cjs.
    Real bug found and fixed: "İki" vs "iki" (Python lowercases İ with a hidden dot).
  - Windows installer: `pack_python_windows.py` now packs pdf/, transcribe/ and learn/ (the app looked for pdf/ and
    transcribe/ but they were never packed); new test `test_every_helper_the_app_uses`.
  - Whole home: options page (Ali picked all ten) + combined page https://claude.ai/artifact/XNMyvJuBmehLEJYyQUikHm.
- **Not done yet (said honestly):** the morning card on the phone (desktop only now); voice notes into cards (text +
  photo now); OCR's Turkish letters with the Arabic reading model may miss ş/ğ — the card is shown to Ali before saving.
- **Ali OK'd** the whole-home combined page ("Confirm the whole home combined").
- **Next step:** Automations screen (AU-U1–U5), then the whole home after Ali's OK.
- **Lesson:** Lesson 140 — A language teacher that never marks a right answer wrong.

### 2026-12-11 (65) — Real materials, your own library, render with camera angles (Ali: "build everything then merge")
- **Done (Ali's picks RM1 + note, RM2, RM3, RM4, RR1, RR2, RR3 added, RR4 note; OK "build everything then merge"):**
  - Own materials: `units.ts` `materialProblems` / `ownFrom` / `setOwnMaterials` / `sheetOf` (each material's sheet);
    `nest` packs on that sheet. Saved on the laptop (`studio.rs` `studio_materials(_save)`: ≤ 200, ≤ 8 MB, own-ids only).
  - Materials tab `studio/MaterialsPanel.tsx`: real-look tiles (`textures.ts`, photos of samples shrunk to 512 px),
    sample board (door / worktop / floor, 4 floors), say it → only library ids (`ai.ts` `parseMaterials`), Add / Edit /
    Delete (asks; refused while used). 3D view shows the real look (switch, `View3D` `real`).
  - Render tab `studio/RenderPanel.tsx` + `render.ts`: camera Corner / Facing the sink wall / From the island; Quick
    (64 passes) / Best (2,000 passes, 10 bounces, 2× size, MIS); progress, Stop keeps the picture, Save picture (PNG
    checked by its first bytes, `studio_export_image`); Compare 2–4 doors, Keep this. Plinths under floor units.
  - Tests: studioMaterials (10k + held-out, 0 wrong, 97.6 %, broken check caught), studioCut now with own materials
    (10k + held-out 0 wrong, 86–96 %), studioRender (angles, quality, RM3 ids), studio_desk (+PNG, +materials).
    `shot_studio.cjs`: materials, Add refused then added, delete asks, render + stop + save, compare + keep.
- **Not measured yet:** render speed and quality on the PX13 (here: software graphics only). **RR4:** render the same
  kitchen in the app and in Blender on the PX13 and show Ali both; Blender only if clearly better (optional download).
- **Open (honest):** studioCut's 2,500 sample failed twice in ~15 full parallel runs, never alone; all 25 M seeds pass.
  The failure message wasn't captured; next time copy the "seed …" line from the output.
- **Next step:** home-map options page (DS-U1 note), then Learn X2.
- **Lesson:** Lesson 139 — Real materials, your own library, and a picture made of light.

### 2026-12-11 (64) — Design studio built (kitchen), real materials + render shown for Ali's pick
- **Done (Ali: DS-OK, LN-OK, AU-OK; "ok continue with that order"):**
  - Studio engine `src/studio/` (units, nest, layout, scene, ai, bridge) + screen `StudioScreen.tsx` (sidebar Design):
    plan + three.js 3D, say it (3 checked tries), units edit/drag, materials, cutting list + hardware + CSV export,
    sheets drawn. Laptop side `studio.rs` (save/load/list/export). Corner rule made exact (a real clash the test found).
  - Tests: studioCut / studioLayout / studioScene / studioTextures (vitest), `studio_desk.rs` (20,000 export names; fixed
    "../...CSV" losing .csv). Generators 10k + held-out, 0 wrong. `shot_studio.cjs` light/dark × 1280/390 OK.
    Full run: desktop 358/0, engine 212/0, phonelink 33/0, vitest 462 passed / 4 skipped, tsc ok, licences 465 / 0 unsafe.
  - Real-look materials (`textures.ts`) + path-traced render (`render.ts`, three-gpu-pathtracer 0.0.28 MIT) — built and
    used for the options page, **not on the screen yet** (waiting for Ali's picks).
  - Windows build 48671971445 (main 5611c54) green; installer artifact 16470823978.
- **Not done:** render button on the screen; home map (DS-U1 note); Learn X2; Automations; X4/X5/X7/X8.
- **Open question (honest):** studioCut's 2,500 sample failed once in a full parallel run; not seen again in 10 re-runs
  and a scan of all 10,000 windows (25 M kitchens) is clean. If it comes back, keep the printed seed.
- **Waiting on Ali:** picks on https://claude.ai/artifact/Ur4mWxS8PaX55Re9BAKE2D (RM1–RM4, RR1–RR4).
  His DS-U1 note asks for an AutoCAD-like whole-home plan, whole-room renders, everything clickable/editable → needs
  its own options page (next).
- **Next step:** home-map options page (rooms, walls, doors, windows, furniture of every kind; plan + 3D + render),
  then Learn X2 screen (LN-U1–U6).
- **Lesson:** Lesson 138 — A kitchen drawn by the AI, measured by code.
### 2026-12-10 (63) — Ali's PX13: "777 times 276 divided by 3.5" showed 61272.0000000000 ≈ (approximate); chat showed through the typing box
- **Done:** maths reads decimals exactly (`rationalize`; 3.5 = 7/2), no `nsimplify` on exact fractions (it made roots of
  498380/9333 — found by the generator), "I understood" = the sum as typed, terminating results as decimals, the
  screen groups evaluate results (61,272). `.composewrap` = near-solid full-width strip (`--composebg`, light/dark,
  phone `--padb`). Tests: `test_solver.py::test_decimals` (Fraction oracle, HARD Arabic digits/× ÷; 0 of 42,500 wrong;
  old code 2,500/2,500 wrong), `mathsText.test.ts`, `shot_scroll.cjs` (nothing shows through; old 8 px phone gap
  caught). Lesson 137. Merged main (Gmail GG2/SH2/PQ2 from the other session, clean).
- **Tests on the merged code:** Rust engine 34, phonelink 13, desktop 59 groups; vitest 454; tsc clean (after `npm ci` for the
  other session's 2 phone plugins); pytest maths 18, support 21, transcribe 28. Windows build 48680633137 (4dd0636) ✅,
  installer 68.8 MB.
- **Waiting on Ali:** picks on the Kitchen, Learn and Automations options pages (in MOCKUPS.md); try the installer.
- **Next step:** Ali tests the installer + the Brain (checklist given in chat); then library answers (CitedAnswer) as markdown.
- **Lesson:** a "simplify" step on a number that is already exact can only make it worse — skip it.

### 2026-12-10 (62) — Gmail sign-in (GG2), phone share destinations (SH2), Attune cards on the phone (PQ2)
- **Done (Ali: SH2 · PQ2 · GG2, then "Ok build like that"):**
  - GG2: `google.rs` (PKCE + 127.0.0.1 sign-in, exact-permission check, Gmail reading; generators 10k + held-out, 0 wrong,
    82–89 % shapes, broken rules caught), `gmail_desk.rs` (keys in Windows Credential Manager, browser sign-in end to
    end, the email can't grow headers, real mailbox for the support board), Settings → Connections → Gmail 6-step guide
    (`GmailGuide.tsx`, drawn step pictures, `shot_gmail.cjs`). Allow sending on Gmail asks Google again. Lesson 135.
  - SH2: shared files carry a place (`phone_side::add_file_to`, `share_in::take_to`); the laptop checks it fits
    (`phone_inbox::file_dests`, same list in `mobile.ts`) and does it (library "From the phone", Transcriber); Open in
    PDF / Ask about it buttons on Settings → Phone link. Generator 10k + held-out, 0 wrong, 86 %. Lesson 136.
  - PQ2: phone asks the laptop each round for Attune cards (`attune_asks` / `attune_answer`), one notification per new
    card (no amounts), Send asks the phone's unlock (tauri-plugin-biometric 2.5.0, -notification 2.8.1, phone only).
    Generator 10k + held-out, 0 wrong, 97 %; broken versions caught. `shot_attune_phone.cjs`.
- **Not done / can't be tested here:** the real Google sign-in (needs Ali's Google Cloud registration on the PX13),
  the Android notification and fingerprint (needs the real phone build), "Open in PDF" end to end in the Windows app.
- **Waiting on Ali:** do the 6 Gmail steps on the PX13 when he wants Gmail; try a share + an Attune card on the phone.
- **Lesson:** Lessons 135–136.

### 2026-12-10 (61) — Ali's PX13: black console window, maths "x − 20480 = 0", raw `**`/tables, whole window scrolling; merged main + helper drafts
- **Done (Ali OK'd "merge to main … best"):**
  - Merged origin/main (8 conflicts, see the merge commit) and `helper/drafts-answers` (clean).
  - Black window: every `Command::new` now goes through `code_tool::quiet` / `creation_flags(CREATE_NO_WINDOW)`
    (py_cmd, PowerShell, msiexec, codebox python_dirs). Test `tests/no_black_windows.rs` (old code fails at 4 places). Lesson 130.
  - Maths: `evaluate` with `exprs:[one]` → that one expression (2+ → refused `one_expr`); checker accepts a number the
    answer shows worked out from known numbers (`tool_box::worked_out`, strict: 1+2×3=6 refused, decimals as written).
    Tests `test_solver.py::test_list_of_one`, `tests/worked_out.rs` (10k + held-out + fresh held-out, 0 wrong). Lesson 131.
  - Answers drawn like Claude: `src/markdown.tsx` (React elements only, no innerHTML, links never live). Tests
    `tests/markdown.test.ts` (Ali's gold example; 2,500 every run; MD_FULL=1: 4 × 10k, 0 wrong; shapes 42 % < 60 % aim)
    and `scripts/shot_markdown.cjs` (found "Kara / t" header split on the phone, fixed). Preview: "Explain gold karats". Lesson 132.
  - Scroll like Claude: was already fixed by (59)'s `minmax(0,1fr)`; Ali's build predates it (the whole window scrolled,
    sidebar moved 1,559 px). New test `scripts/shot_scroll.cjs` (4 sizes × light/dark; the old styles fail 46 checks). Lesson 133.
  - support.test.ts on Windows (python vs python3, "/D:/" path) — the cause of main's failed Screen tests run.
- **Tests:** Rust engine/desktop/phonelink/codebox green; vitest 442 passed / 2 skipped; tsc clean; pytest transcribe 28,
  support 14, calc 6, organizer 2, library 24, pdf 25, maths 17, automation 3 (+ files/design/learn/codebox: see the
  final run in this entry's commit message); shot scripts all pass. `shot_wizard` failed once while cargo loaded the
  machine ("Check again" button kept re-rendering), passed alone — watch it.
  - Web citation check: a heading ("**The context [3]**", Ali's gold screenshot) is a label, not a claim →
    `trust::is_label`; test `app/engine/tests/cite_labels.rs` (4 × 10k, 0 wrong; old code fails 2). Lesson 134.
- **Not done / open:** (b) CitedAnswer (library answers) still plain text, not markdown; (c) main's
  e5d5011 Windows run: code_chat "starting Python in the box failed (2)" — the next Windows build will show whether
  main's SETUP mutex fixed it; (d) the first Brain answer took ~1 min = first load from disk (78.7 GB) + thinking; later
  answers are faster ("first word 14.5 s" was after loading).
- **Helpers:** idle ~4 h. Done: Tasks 25, 32, 50, drafts-answers. Not started: 48, 49, 51, 52.
- **Windows build:** run 48654265937 on main (2c8fe32) ✅ all steps green, incl. App host tests (code box Python) and
  Screen tests that failed before; installer artifact SuperApp-Windows-installer (68.8 MB).
- **Next step:** Ali tries the installer on the PX13 (black window gone? Brain loads? answers drawn? scroll?); then (b).
- **Lesson:** a layout fix can fix a second bug by accident — still add that bug's own test, or a later change brings it back unseen.

### 2026-12-10 (60) — Ali's PX13: Brain downloaded, chat said "No model fits in memory" → the chooser counted the whole download
- **Done:** root cause: `catalog::installed` gave the chooser `size_mb()` (78.7 GB download) against the 64 GB GPU
  budget; the Brain's 26.8 GB `per_layer_token_embd` stays in normal memory (`override-tensor …=CPU`). New catalog field
  `cpu_bytes` (measured from the GGUF tensor table with `scripts/gguf_cpu_bytes.py`: brain 28,800,138,240 = all of
  part 2; qwen4 11,520,258,048) and `Model::gpu_mb()`; the chooser and models.rs use it, the disk still uses size_mb.
  Parse refuses cpu_bytes without a "=CPU" rule or ≥ the model. Tests `app/engine/tests/gpu_size.rs` (Ali's exact case;
  10k + 10k held-out 0 wrong, 5 shapes; broken version fails 3 tests). Lesson 129, catalog README.
- **Not done:** not on main, not tried on the PX13. The first chat message "No model is downloaded yet" was probably sent before
  the Brain finished (Models showed it installed later) — check on the PX13 that it doesn't come back.
- **Also seen:** main's last 2 Windows builds failed (e5d5011: App host tests with real llama-server; dbefb36: Screen
  tests). Main has moved (helper merges done there by another session) — merge before pushing.
- **Waiting on Ali:** OK to merge main into this branch, run all tests and push to main (one Windows build).
- **Lesson:** two sizes for one model (disk vs GPU) must have two names; a single "size" let the wrong one leak into
  the memory planner.

### 2026-12-10 (59) — Ali's PX13 screenshot: bottom bar wrapped and was cut off; "Loading models comes in the next step" was stale
- **Done:** cause 1, a class-name clash: the bar's items used `wide`, which the gold buttons already use for width 100 %,
  so "Engine ready" was squeezed onto 2 lines → renamed to `sb-wide`, and every bar item stays on one line at every width.
  Cause 2: the grid row `1fr` grew with its content and pushed the bar below the window → `minmax(0, 1fr)`, and the
  sidebar scrolls. The memory card now says "Open Models (on the left) to download one." (EN + the existing AR line
  corrected). The test is in `shot_phone.cjs` (8 sizes × light/dark; the old code fails it, the new code passes). Lesson 128.
- **Not on main yet:** on branch ccr-ad7ecc60-0hbac6 with the rest (main has the helper's be33604 + e5d5011; merge needed).
- **Waiting on Ali:** OK to merge main + both helper branches and push to main (one Windows build).
- **Next step:** merge origin/main (keep one fold: mine has 22,500 generated cases; one WhatsApp fix), renumber
  the clashing lessons, run all tests, then push with Ali's OK.
- **Lesson:** a generic class name (`wide`) used with two meanings breaks layouts far from where it was written. Prefix
  per-area names (`sb-`, `cn-`).

### 2026-12-10 (58) — Helper's finished work merged; Ali's waiting picks built ("do what's best"); calc tool; fsrs packed
- **Merged (Ali: "Merge what was done"):** `helper/skills-screen` (SK-U1–U6), `helper/attune-support` (Part 1, the
  support helper board), `helper/tasks-25-32` (Tasks 26–31 done; 25 and 32 still running on the helper's side).
  Conflicts (HELPER_NOTES, styles.css) kept both sides. Helper lessons copied in (after the 2026-12-10 merge with main: main's 111–119 kept; the ones main lacked are 120–122).
- **Helper Task 32 bug fixed:** a WhatsApp zip holding a name Windows refuses ("Quote? v2.pdf", "aux.opus") stopped the
  whole export opening on Windows. `chat_export.safe_part`/`safe_rel` (the phone's rule). The new generator found a
  2nd real bug: any ":" in a name's first part silently dropped the file ("Quote 10:30.pdf"); only real drive letters
  are skipped now. run_names 10,000 + 3 held-out × 10,000: 0 wrong (81 % shapes); old code: 2,247 / 2,500 wrong. Lesson 123.
- **Ali: "For the waiting on me, do what's best"** (chosen for him, logged in MOCKUPS.md):
  - every answer's steps fold like Claude's; results, Undo lines, failures and "Answered without the skill" stay shown
    (`foldSteps`, 22,500 generated answers 0 wrong). Lesson 124. My own first version folded "Answered without the
    skill" away: caught by shot_skills, fixed.
  - phone "📥 Shared with Super App" (Task 26 screen) = the S5 photo sheet + one Add for files (`sharedPlan`, 22,500
    inboxes 0 wrong; shot_shared.cjs). Looking at the screenshot caught sizes shown ×100,000 and a non-gold Add: fixed + checked. Lesson 125.
  - wizard IN3 + WZ3: choose the models' drive before any download (`models_place.rs`, app restarts, wizard reopens
    on the models screen), "Next: …" under the step bar. 20,000 cases 0 wrong; a version that moves downloaded models
    is caught. Lesson 126.
- **Calc tool (Task 28 wired in):** the model's `calc` (units, Egypt working days, EGP VAT) through the real calc.py;
  never folded; packed for Windows (calc + automation holiday list) and its tests run on the packed Python. Lesson 127.
- **fsrs + tzdata** (flashcards) had no Windows file in the lock: added with PyPI sha256 = our kept copies;
  test_pack_python_windows 5/6 → 6/6; the build's import check loads them.
- **Tests before the push (Linux):** desktop Rust **321 passed** (was 317), engine 204, vitest **418** / 1 skipped
  (was 392), tsc clean; pytest transcribe 26, support 14, calc 6, files 39, organizer 2, library 24, pdf 30, probe 7;
  shot_skills, shot_support, shot_tools, shot_mobile, shot_shared, shot_wizard all pass; file names + workflows OK.
- **Helper:** next round written as Tasks 48–52 in HELPER_TASKS.md (it starts again ~2 h after 14:00).
- **Not done / open:** Task 30 memory probe is not called by the desktop yet (needs PX13 numbers); IN3 + the share
  sheet not tried on the real PX13 / phone; Windows run of this push to read.
- **Next step:** read the Windows run; merge the helper's Tasks 48–52 branches when it reports them done.
- **Lesson:** look at every screenshot yourself: twice today the checks passed and my eyes found the mistake.
### 2026-12-10 (57) — Support helper + Attune link on main; Tasks 25–32 merged; Jais engine portable; Windows Python fixed
- **Done:** support helper (SU-U1..U5) + Attune link (AT-U1..U6) merged (main 27b4a64): engine 198/0, phonelink 29/0,
  desktop 320/0, vitest 425 passed / 1 skipped, pytest support + probe + pack 27 passed. Tasks 25–32 merged with two
  fixes by the main session: WhatsApp export names Windows refuses are cleaned on unzip and matched the same way
  (Task 32's real bug), and lim (1+a/x)^x at ∞ is solved + checked (Task 27). Windows: Jais engine built with
  GGML_NATIVE=OFF (run 48581529678 died with 0xC000001D illegal instruction; the cached copy was tuned to the build
  machine's CPU) + test; fsrs + tzdata Windows wheels added to the lock (flashcards would have broken); calc tests and
  -X utf8 in the Windows Python step. Lessons 112–119.
- **Not done:** support AI drafts (button only), Attune ask_model answers, Gmail real sign-in (Connections U9), phone
  screens for share-in and the Attune ask card (need a mock-up), Task 25 speed on the PX13 GPU, Jais U5/U7.
- **Next step:** watch the Windows build for e5d5011+; installer link to Ali; then the items above.
- **Lesson:** Lessons 112–119 (support board, money to Attune, Windows names, picture model, share-in, maths test,
  memory probe, calculator).

### 2026-12-10 (56) — Claude-like Skills on main; every answer folds its steps; Change colour on main
- **Done:** merged helper/skills-screen (SK-U1..U6: same SKILL.md as Claude, AI sees only names + descriptions and opens
  a skill with read_skill, programs only after Ali's OK in the code box, grouped cards + skill page + "+ Add skill" menu,
  chip + Not this skill). Ali: "fold every answer like claude" → any finished answer folds its steps into "✓ N steps";
  results he reads or presses stay in sight (`keepsInSight`, toolsText.ts). First try hid them and broke 6 screen
  checks; fixed; all 10 chat screen checks pass. Fixed tests/host.rs: it builds fake_llama with --target-dir where it
  looks for it. Merged helper/hs2-hs5 Change colour (Windows run 48524824579 green).
  Tests: engine 198/0, desktop 313/0, vitest 408 passed / 1 skipped, tsc clean. Lesson 111.
- **Not done:** support helper + Attune link (helper branch helper/attune-support, stopped by the usage limit,
  resumes after reset). Tasks 25, 29, 32 (helper/tasks-25-32, same). Not tried on the PX13 with real models.
- **Next step:** resume both helpers; merge after full tests; watch the Windows build; installer link to Ali.
- **Lesson:** Lesson 111 — Skills like Claude, and answers that fold their steps.

### 2026-12-10 (55) — Helper's finished work merged into main (Ali: "Take the things that the helper finished and merge it to main")
- **Merged:** `helper/tasks-33-36` (Phase 3: Attune link options page, Attune auto-tester probe, Gmail support-agent options
  page, the "always goes to Ali" checker `app/sidecar/support/`) and `helper/hs2-hs5` (includes `helper/pdf-handwriting`:
  PDF handwriting HS2 + HS5, `inkState.ts` one place for the ink tag / card / menu).
- **Conflicts:** HANDOFF, HELPER_NOTES, LESSONS: both sides kept. The helper's handwriting lesson was 109 like main's JS3
  lesson: **renumbered to Lesson 110** (HELPER_NOTES says so).
- **Tests before the push (Linux):** vitest **392 passed** / 1 skipped (was 373), tsc clean; pytest support 4, attune probe 7,
  pdf 30 (with the browser); `shot_hs.cjs` and `shot_phone.cjs` all checks pass; file-name and workflow tests OK.
  No Rust changed. Windows build starts on this push.
- **Not merged (not finished):** `helper/skills-screen` (SK-U2 in progress, SK-U3 to do); `helper/tasks-25-32` (Task 25
  still measuring, Task 32 still running and it holds a test that fails on purpose for a real bug, the WhatsApp zip names,
  not fixed yet: merging it now would turn main red). Tasks 26–31 on that branch are done; they come with the branch.
- **Not published yet:** the helper's options pages (Attune link, support agent) are in `mockups/`; MOCKUPS.md has Ali's picks.
- **Windows build of this push: GREEN**, run 48441570441, installer artifact 16355851847 (69 MB, kept until 2027-03-10).
- **Next step:** merge the two other helper branches when the helper says they are done.
- **Lesson:** none new here (the helper's Lesson 110 came with it).

### 2026-12-09 (54) — JS3 in the app: Jais-ASR writes Arabic voice notes; picks for 4 new features OK'd
- **Done:** JS3 helper (`transcribe.py` two_models, dialect label, test_js3 10,000 + held-out 0 wrong), engine
  catalog `speech_jais.json` (sizes + SHA-256 checked against Hugging Face), `jais_engine.rs` (starts on need, stops
  after 2 idle min), Transcriber card / "Written by" line / dialect label, Settings → Speech "Always use Qwen".
  Real engine test: an Egyptian clip → model "Jais-ASR Q8_0 (Arabic)", dialect "egyptian", no tag in the text.
  vitest 373 passed, tsc clean. Lesson 109.
- **Picks:** 4 options pages published (handwriting, Attune link, support helper, skills); Ali picked and OK'd every
  line of the combined page https://claude.ai/artifact/GKVriQv8bJ9t1HfAAgNaJc (HS, AT, SU, SK; see MOCKUPS.md).
  Helpers building HS2+HS5 (branch helper/hs2-hs5) and the Claude-like Skills screen (helper/skills-screen).
- **Not done:** U5 (tune Jais's own "not sure" cut-off on FLEURS dev 295) and U7 (test on the PX13). Attune link (AT)
  and support helper (SU) builds not started. Old JS3 copy in the main checkout is in `git stash` (safe, not needed).
- **Next step:** merge helper branches (pdf-handwriting + hs2-hs5, tasks-33-36, tasks-25-32, skills-screen) after
  tests; then AT and SU; watch the Windows build for the installer link.
- **Lesson:** Lesson 109 — Two ears for one voice note.
### 2026-12-09 (helper) — Tasks 33–36 (Phase 3, Attune) on branch `helper/tasks-33-36` (not on main)
- **Done:** Task 33 `mockups/attune_link_options.html` (W/H/P/A, recommended W3/H1/P1/A3) and Task 35
  `mockups/support_agent_options.html` (IN/AS/DS, recommended IN3/AS2/DS3), both built by `mockups/_phase3_build.py`, not
  published. Task 34 `app/attune-test-probe/` (plain-words script → adb taps → report; 10,000 + held-out 0 wrong).
  Task 36 `app/sidecar/support/rules.py` (always-to-Ali checker; 0 misses on 10,000 + held-out + 50 hand-written).
- **Not done / blocked:** Task 34's real emulator / phone run needs the PX13 (no KVM / Android tools in the cloud).
- **Waiting on Ali:** picks on the two options pages (after the main session publishes them).
- **Next step:** main session: review and merge `helper/tasks-33-36`, publish the two pages, log them in `MOCKUPS.md`.
- **Lesson:** two lessons in `docs/HELPER_NOTES.md` (Tasks 34 and 36), for the main session to number.

### 2026-12-09 (53) — Windows run 48376843459: the Jais engine check failed (cache hit, no Vulkan loader); narrow status bar
- **Run 48376843459 (main 8e14f90) failed before the tests**, at "Put the Jais-ASR engine inside the app":
  the engine came from GitHub's cache, so the Vulkan SDK step did not run, the runner had no `vulkan-1.dll`, and
  `llama-server.exe --version` could not load (no output, exit ≠ 0). The green run 48364313300 built it fresh (SDK installed).
  **Not fixed:** a workflow change (start it only where `vulkan-1.dll` exists, else check its files) was **refused
  by the session's permission check** as weakening a check; not worked around. Options for Ali/next session:
  (a) install only the Vulkan runtime on the runner before the check, (b) the change above, (c) cache the SDK too.
- **Done (Ali: "do what u see best"):** narrow-window status bar (≤ 760 px) keeps engine, OCR, phone, demo; memory,
  models, mode and version hidden; one line, phone never shrinks. `scripts/shot_phone.cjs` checks it (390 light/dark:
  phone whole, details hidden, nothing wraps; 1280: details shown); the wrap check caught the first try (3 items).
  vitest 373 passed, tsc clean. Lesson 108.
- **Ali picked (a): "Do option a and build".** New step "Vulkan runtime for the Jais-ASR engine check" runs only on a
  cache hit: the same SDK installer, the same locked SHA-256, then it requires `System32/vulkan-1.dll`. The check that
  starts the engine is unchanged (still strict). The small runtime-only installer could not be used: lunarg.com is
  blocked from this cloud box, so its SHA-256 could not be taken.
- **Run 48382194649:** the runtime step worked (`vulkan-1.dll` present), but `llama-server.exe --version` from the
  cache still stopped with no message. My own run 48364313300 had built a working engine and saved this cache, so the
  copy looks complete (9 files). Now the step prints the files, the Windows exit code (hex) and every part's DLLs
  (dumpbin /dependents) when it fails; still strict.
- **Run 48386438567 (main 5670dbb): GREEN.** Cache hit + the runtime step, and the engine started (`version: 0.3.0-dev
  (build 10671, commit 35999d10)`). Installer: https://github.com/alydibiky/SUPER-APP-/actions/runs/48386438567/artifacts/16327634387
  (65 MB, until 2027-03-09). **Said openly:** run 48382194649 had the same cache and runtime and still failed with no
  message; the cause is not proven (a timing issue with the SDK installer is likely). The step now prints the exit
  code and every DLL's needs if it ever fails again.
- **Next step:** JS3 in the app (U1–U6, HANDOFF 50/51b), then U7 on the PX13 with this installer.
- **Lesson:** Lesson 108 — A narrow window keeps what matters.
### 2026-12-09 (51b) — Windows build GREEN with the Jais-ASR engine inside; installer ready
- **Done:**
  - Run https://github.com/alydibiky/SUPER-APP-/actions/runs/48366781510 (main b465aae): every step green, incl.
    code_chat on Windows.
  - Installer artifact 16322339640 (SuperApp-Windows-installer, 68.5 MB):
    https://github.com/alydibiky/SUPER-APP-/actions/runs/48366781510/artifacts/16322339640.
  - The Jais engine was built in run 48359180803 (0.3.0-dev, build 10671, commit 35999d10, MSVC). Its step is now strict;
    Vulkan SDK 1.4.313.2 SHA-256 34A921D9…500E is locked; cached for the next runs.
  - Licences test fixed (3 engine parts; the test held the old list, said openly).
  - code_tool keeps the box's own error in the note on "refused:nobox".
- **Next step:** JS3 in the app (U1–U6), then U7 on the PX13 with this installer. Ali can install this build now (Jais is
  not used by the app yet: the engine is inside, the switch comes next).
- **Lesson:** none new.

### 2026-12-09 (52) — Helper branch merged into main (Ali: "Ok merge and build"): Phases 5/6 engines + Sign documents
- **Done:** `ccr-21df769a-tg6aii` (HANDOFF 48, 49, 51: action gate, automation, organizer, seal, cutting list,
  flashcards, 6 options pages + combined pages, Sign documents screen) merged into main with no conflicts.
  Before the push, all on Linux: Rust desktop `cargo test` 47 files, **302 passed / 0 failed** / 10 ignored; vitest
  **373 passed** / 1 skipped, tsc clean; pytest automation 3, organizer 2, pdf 23 (5 skipped), design 3, learn 3;
  `scripts/test_file_names.py`, `test_workflows.py`, `test_licences.py` OK. Windows build started on the push.
- **Gap found (not blocking):** `fsrs` (flashcards) and its `tzdata` are vendored as wheels but **not in the
  Windows packed Python** (`python-windows.lock.json`). Nothing uses them in the app yet; add them before the
  flashcards screen is built, or that screen fails on Windows.
- **Waiting on Ali:** nothing new for this merge.
- **Next step:** read the Windows run of this push; if green, give Ali the installer link.
- **Lesson:** none new (merge only; the helper's Lessons 100–107 came with it).

### 2026-12-09 (51) — Sign documents built (Ali's OK on the combined page: SD1–SD6 + SD-OK)
- **Done (branch `ccr-21df769a-tg6aii`, not on main):**
  - `app/sidecar/pdf/signing.py` on the seal engine: records in `<store>/signed/`, this laptop's key, which signed
    document a PDF is (exact file → most page fingerprints in common → same name), "before signing" for the unsigned
    original, the signature line chosen from "Signature / التوقيع…", the record page HTML.
  - `pdf_app.py`: ops `sign_spot`, `sign_check` (several files), `sign_record`. Save records a signing when there are
    signature marks ("(signed).pdf", `record_page` tick). Open returns `signed` for the line at the top.
  - Rust `pdf_app.rs` allows the new ops (+ test).
  - Screen: `src/sign.ts` + `PdfScreen.tsx` (Sign panel with Draw / Photo of paper / Type, kept list, law line;
    "Put it there?"; drag + resize; record tick; green/coral line + "Open the signed copy" + record table; Check
    PDFs from the empty screen and ⋯). Phone: Files → "Signature for the laptop" (draw or photo, sent as a file).
  - Two older bugs found and fixed in their shared place, each with a test:
    - a second save overwrote the first "(edited)" copy (`pdf_notes.out_name` now takes the tag);
    - Save within 0.5 s of a change saved the copy without it (`flushKeep`, also before "add to library" and "Ask").
  - Tests:
    - match 10,000 (seed 20261209) + held-out 10,000 (4242017): 0 wrong, 270 shapes;
    - placements 10,000 + 10,000: 0 wrong;
    - photos (vitest, SIGN_N=10000 + seeds 31337, 4711): 0 wrong;
    - mutants caught;
    - a real save/open/check with the browser engine;
    - pytest app/sidecar/pdf 28 passed (PDF_BROWSER set);
    - vitest 371 passed;
    - cargo `pdf_app` 7 passed;
    - screenshots + checks `scripts/shot_sign.cjs` (light/dark, 1280/390, phone), `shot_pdf_app`, `shot_mobile`,
      `shot_ink` all pass.
- **Not done / blocked:**
  - Dropping files onto Check PDFs: dropped files go to the chat's attach desk today, so for now Ali picks files.
  - The PX13 run (Edge printing the record page; Segoe Script for typed signatures; this container has no
    handwriting font).
  - `tests/licences.test.ts` fails 2 on this branch **before and after** this work: the other session's Jais-ASR
    commit 8207e0b added two llama.cpp-fork parts, and the test still expects one. That session's area; not changed
    here.
- **Waiting on Ali:** "OK merge" for this branch to main (then a Windows run).
- **Next step:** Ali's OK merge → merge + Windows build. Then the next extra from Ali's Task 43 order.
- **Lesson:** Lesson 107 — Signing a PDF, and knowing later if it was changed.

### 2026-12-09 (49) — Ali: "I want u to finish the tasks": helper Tasks 37–47 (Phases 5 and 6) done here
- **Done (branch `ccr-21df769a-tg6aii`, not on main):** 5 engines, each with 10,000 cases + a held-out seed (0 wrong)
  and broken versions that the tests catch. No screens yet: screens wait for Ali's picks.
  - Task 38: `app/sidecar/automation/` "when X → do Y" rules, checker (send/pay/delete/install must ask), dry run,
    Egypt working days + holidays (copied from `app/tools`, kept equal by `app/tools/tests/holidays_for_python.rs`),
    run + undo. Lesson 105.
  - Task 42: `app/sidecar/organizer/` plan → apply (log first, never overwrite, never delete) → undo (SHA-256). Lesson 104.
  - Task 44: `app/sidecar/pdf/seal.py` per-page seal + key-signed trail. Lesson 101.
  - Task 45: `app/sidecar/design/cutlist.py` kitchen cutting list, CSV + Excel with formulas. Lesson 103.
  - Task 46: `app/sidecar/learn/cards.py` flashcards with FSRS (py-fsrs 6.3.0 MIT + tzdata, vendored, pinned). Lesson 102.
  - Tasks 37, 39, 40, 41, 43, 47: 6 options pages published (links in `MOCKUPS.md`), built from
    `mockups/_phase56_build.py` + `_phase56_pages.py`; Playwright: 0 errors, no overflow at 390/1280, picks bar works.
  - `docs/HELPER_TASKS.md` marks 37–47 "done by the main session, don't redo"; `docs/HELPER_NOTES.md` has the numbers,
    the Egypt e-signature legal note and the FFmpeg licence note. Merged main 5a50c7e (same Windows-case test fix as
    mine; kept main's wording).
- **Tests (after merging main):** pytest automation 3, organizer 2, seal 4, cards 3, cutlist 3, vendor 3: **18 passed, 0 failed**.
  Rust `cargo test` desktop + tools: **340 passed, 0 failed, 20 ignored**. Linux only; Windows needs a run after merge.
- **Not done:** screens for any of these (they need Ali's picks). The AI that turns Ali's words into an automation rule
  (the rule format it must produce is in `automation.py`'s docstring).
- **Waiting on Ali:** "OK merge" to main (then a new Windows run). (Picks, extras order, FFmpeg = no, keep the gate: all answered.)
- **Later the same day:** Ali picked (see MOCKUPS.md). Combined page published: https://claude.ai/artifact/RpAC85W5vSYR6ZkXnEmhG7
  (`mockups/_phase56_combined.py` → `phase56_combined.html`). X2's note “like my mind app” was read as the mymind app
  (save anything, AI tags, card grid); EX2 asks Ali if he meant X5 instead.
- **Then:** Ali OK'd all 6 parts with notes (“like Claude”, a daily website agent with logins, the app like Notion) and left
  OR4 + VI4 unticked. New options page: https://claude.ai/artifact/4iua7YBVZqMXXYQDGfRduK (`mockups/_phase56_likeclaude.py`).
  Passwords: the action gate refuses them today; WL2 would mean code (not the AI) fills a Windows-encrypted password.
- **Then:** Ali picked (MOCKUPS.md); combined page https://claude.ai/artifact/MKZjAhwGUGcPGQhJ41meZW (`mockups/_likeclaude_combined.py`).
- **Then:** Ali OK'd LC1–LC9 and picked **VI4-N (no FFmpeg)**. Built: the gate keeps (PC5) and gains LC4 "OK the plan
  once" (`press_plan`) and LC9 saved passwords on their own https site only (`save_password_site`,
  `fill_saved_password`, `site_host`). action_gate 6/6; 10,000 + held-out 4242003: 0 wrong; 5 broken versions caught.
  Lesson 106.
- **Then:** X1 Sign documents options page published: https://claude.ai/artifact/3KJRnxKA5f5tEhBVwJZtYG
  (`mockups/_sign_options.py`; shared CSS gained `.two`, two columns that stack under 700 px).
- **Then:** Ali picked SG1–3, PL1–2, RC3, CK1–2; combined page https://claude.ai/artifact/HodjUnAPQhB3inv9WN2HB8 (`mockups/_sign_combined.py`).
- **Next step:** Ali's ticks + SD-OK on sign_combined → build the Sign screen on the seal engine (Lesson 101).
- **Old next step (done):** read Ali's LC ticks + VI4 answer on like_claude_combined; meanwhile the OK'd parts can start (X1 Sign documents options page first) → build exactly the parts he OKs (start with X1 Sign
  documents screen if he OKs the order; PC control uses the parked action gate).
- **Lesson:** Lessons 101–105. Process: `git fetch` before starting *and* before wrapping up (main had moved again).

### 2026-12-09 (48) — "Do phase 5 and 6": stopped, because the helper already has them; one safety engine parked
- **What happened:** Ali asked this session to "do phase 5 and 6". The session started from an old copy of the branch
  and did **not** `git fetch` first, so it missed main's HANDOFF 45 / helper Tasks 37–47 (Ali gave Phases 3, 5, 6 to
  the helper). It began duplicating them; Ali said "it's on the branch in helper tasks", and it stopped.
  - **Dropped:** a Rust signing seal (same job as helper **Task 44**, which is Python in `app/sidecar/pdf/seal.py`).
    It was never committed. No options pages were made (the helper's Tasks 37, 39, 40, 41, 43, 47).
  - **Parked here, NOT on main:** `src-tauri/src/action_gate.rs` + `tests/action_gate.rs`, the one place that
    decides Allow / Ask / Refuse for every MCP-tool or PC-control step (passwords and payments never; off by
    default; read-only servers never write; folders/apps on Ali's list only; emergency stop; one press = that exact step,
    once; database backup before delete/schema; live vs staging deploy). Branch `ccr-21df769a-tg6aii`, on top of main 8a71106.
- **Tests:** action_gate 3/3; 10,000 at seed 20261209: 0 wrong (1,297 shapes); held-out 10,000 at seed 4242002:
  0 wrong (1,318 shapes); 4 broken gates caught (trusts the "read-only" label, ignores the stop, unknown = read, no
  backup). It found a real bug on the way: `D:\Cranes\..\Windows\…` counted as inside `D:\Cranes` (fixed). Whole
  desktop `cargo test` on this branch: **297 passed / 0 failed / 10 ignored** (main had 294 + these 3).
- **Waiting on Ali:** the gate: keep it for the helper's Tasks 38/39 to use (it already covers "send, pay, delete,
  install" asks), give it to the helper to change, or drop it (it would go to `archive/action-gate/`).
- **Next step:** nothing of Phase 5/6 in main sessions unless Ali says so; the helper does Tasks 33–47. Read the Windows
  run of main 8a71106 (HANDOFF 45's next step).
- **Lesson:** Lesson 100 — A guard at the door for connected tools. Process lesson (again, after 45): **`git fetch` and
  read main's HANDOFF + `docs/HELPER_TASKS.md` before starting anything.**
### 2026-12-09 (50) — Option A: the Jais-ASR engine added to the Windows build; this session's work is on main
- **Done:**
  - Ali: "ok merge" + JS3 option **A**. Main is now 8207e0b, checked after the push. An earlier "merged" (24c48fd) had
    not landed because main moved; it is now dropped (the other session's d760259 is the same fix).
  - The other session ("Super App 9-12-2026 Phase 5 and 6") works on main at the same time. It was sent a note
    about what this session pushed and the workflow change.
  - `.github/workflows/windows.yml`:
    - env `JAIS_FORK`/`JAIS_FORK_COMMIT`/`JAIS_PATCH_URL`/`JAIS_PATCH_SHA256`/`VULKAN_VERSION`;
    - steps "Cache the Jais-ASR engine" (actions/cache, key = fork commit + patch sha + Vulkan version), "Build the
      Jais-ASR engine" (Vulkan SDK 1.4.313.2 from LunarG, its SHA-256 printed so it can be locked after the first run;
      fork clone + checkout; patch download + SHA-256 check + apply; cmake Vulkan build of llama-server; LICENSE +
      SOURCE.txt), and "Put the Jais-ASR engine inside the app" (`engine-jais/`, always created; NOT_BUILT.txt if
      the build failed);
    - the build step is `continue-on-error` while new.
  - `tauri.windows.conf.json`: `engine-jais/` packed. `.gitignore` adds it. `docs/licences_extra.json`: the fork
    (MIT) and the patch (Apache-2.0); `licences.json` regenerated: 455 parts, 0 not safe; `test_licences.py` OK.
- **Not done yet (JS3, after the engine builds on Windows):**
  - the app side: download Jais from Models (asks first, U4); per note, the first seconds → Arabic or English (U2);
    Arabic → engine-jais with Jais; dialect tag → label (U3); Jais's own "not sure" cut-off on FLEURS dev 295 (U5);
    "Always use Qwen3-ASR" (U6);
  - U7 on the PX13.
- **Next step:** read run 48353798921. If the Jais step built, lock the Vulkan SDK SHA-256 and make the step strict.
  If not, read its log.
- **Lesson:** none new yet (it comes with the app side of JS3).

### 2026-12-09 (47) — JS3 OK'd (U1–U7); U5 check: Jais gives per-word "how sure" scores; one decision needed (second engine)
- **Done:**
  - Ali: OK + U1–U7 on https://claude.ai/artifact/3VaNczewFAFixPhYz86rH6 (MOCKUPS.md).
  - U5 checked in this box: the patched Jais server answers the app's own call (`transcribe.ask_chat`, chat endpoint +
    logprobs). It gives mean/low/least and doubted words. Example: clip 2 doubts words 22 and 28.
- **Found:**
  1. Jais's text starts with the dialect tag ("[EG]", "[msa]"). It must be cut off before the words are counted, so
     the doubt positions match, and shown as the label (U3).
  2. WORD_SURE 0.42 was tuned on Qwen; Jais needs its own cut-off, tuned on FLEURS ar_eg dev 295 (not the test set).
  3. **Jais runs only on the patched llama.cpp fork (MBZUAI-IFM, 35999d10 + patch).** The installer ships upstream
     llama.cpp, so JS3 needs a second engine program built for Windows (Vulkan) in the build workflow, which we have
     not been editing. Ali decides.
- **Waiting on Ali:** OK to add the patched engine's Windows build to the workflow (or wait for upstream llama.cpp
  to support Jais). U7: PX13 measure (needs the PX13).
- **Next step:** with Ali's OK: workflow step for the fork + patch (pinned commit, sha256 of the patch), the tag/label
  handling, the Jais cut-off on dev 295, then the per-note choice (U2).
- **Two sessions on main:** the session "Super App 9-12-2026 Phase 5 and 6" also pushes to main. Its code-box fix d760259 is
  the same as this session's 24c48fd (lock + grant Python once, plus an 8-boxes-at-once test), so 24c48fd was dropped;
  this session's other commits were put on top of its main. Earlier "Merged into main" (for 24c48fd) was wrong: the push
  had stopped because main had moved; said to Ali.
- **Lesson:** none new.

### 2026-12-09 (46) — Task 16 measured: Jais-ASR 7.29 % vs Qwen3-ASR 9.35 % word errors (FLEURS ar_eg test 428)
- **Done:**
  - Jais-ASR (Q8_0 + mmproj F16, the patched llama.cpp fork 35999d10 built with `-DLLAMA_USE_PREBUILT_UI=OFF`) on the same
    428 clips as Qwen3-ASR, same `asr_eval` scoring: **WER 7.29 %, CER 4.19 %**, about 6.7 s per clip on this cloud CPU
    (Qwen about 4.3 s). Qwen's 9.35 % is on the same test 428; its 11.41 % was train 300 (not run for Jais).
  - Every Jais output starts with a dialect tag ([EG]/[msa]); `clean` drops a leading tag (said openly).
  - The server was killed twice by this box's memory limit, so the run moved to `scripts/measure/run_jais.sh` +
    `resume_eval.py` (one slot, one clip at a time, saved as it goes, resumes).
  - Results: `docs/measures/jais_asr_fleurs_ar_eg_test428.jsonl`.
  - Options page https://claude.ai/artifact/2nxXPFR4hcEwcp9dKVkxRx (`mockups/speech_model_options.html`):
    JS1 switch / JS2 keep / JS3 Jais for Arabic + Qwen for English (recommended).
- **Not checked:** Jais's per-word "how sure" scores (needed by the N-E marks), English accuracy, speed and memory on the PX13.
- **Waiting on Ali:** JS pick; "OK merge" for the code-box fix (entry 45).
- **Lesson:** none new (a measure, no app code).

### 2026-12-09 (45) — All sessions' work merged into main (Ali: "OK to merge"); duplicate U4 archived; helper Task 32
- **Done:** three sessions had worked in parallel. Main now holds all of it: `claude/windows-line-endings` (already on
  main: code box line ends, Connections), `ccr-f1e0b890-sxka2i` (phone app, QR scan, U4 Wi-Fi/tunnel, licences screen)
  and `ccr-7bdf4205-ndo9me` (phone photos and files PF1–PF9, helper Tasks 24–31). Conflicts: both-added code kept both
  sides; `offline_search_big.rs` and the quote/connect mock-ups keep main's newer copies; a merge border had cut the
  end of `the_index_follows_the_libraries` in `phone_side.rs` (put back); lessons renumbered so no number repeats
  (95 line ends, 96 Connections key).
  - This session's own code-box fix (undo `\r\n` in Rust on Windows) was **dropped**: main's `runner.py` fix writes
    `\n` at the source, which is better; both together would be wrong.
  - This session's U4 (three ways: Wi-Fi / away · direct / away · tunnel) duplicated the phone branch's U4
    (`link::way_of`, Wi-Fi / tunnel): **archived** in `archive/phone-bar-3ways/` with a README (branch
    `ccr-ad7ecc60-0hbac6`, commit 9f9320e). The kept one also treats 4G (100.64/10) as away: checked.
  - `docs/HELPER_TASKS.md`: base branch is `main`, Task 24 marked done, new **Task 32** (find Windows-only failures
    before the build). No `[skip ci]` in commits: the permission check refuses it, and only `main` starts a build.
- **Tests on the final merge (with main's Excel / zip-names commits):** desktop `cargo test` 294 passed / 0 failed / 10 ignored; engine 193 / 0 / 7 (service tests archived with Task 22); vitest 363 / 1 skipped; tsc clean. Earlier on this merge: codebox 12 passed / 1 ignored; phonelink 25 / 0 failed / 2 ignored;
  engine 198 / 0 / 7; desktop `cargo test` 287 / 0 / 10; vitest 43 files 363 passed / 1 skipped; tsc clean; pytest
  library 24 / 2 skipped, transcribe 17 / 1, pdf 15 / 4, maths 12, files 39; phone shell `cargo check` compiles (needs
  `npx vite build --mode phone --outDir dist-phone` first). A fresh container needs: bubblewrap, GTK/WebKit dev
  packages, `npm ci`, `pip install sympy==1.14.0 mpmath==1.3.0`.
- **Windows run 48319283199 (main 8a71106):** everything passed up to `excel_chat`, which failed on Windows: the test looked for the folder path inside the JSON *text*, where a Windows `\\` is written `\\\\`. **Test rule corrected openly** (the app does tell the AI the folder): it now reads the decoded text. No other test searches JSON text for a path. Fix pushed to main; next run started.
- **Windows run 48325118655:** `excel_folder` failed 60 of 2,500 on upper-case names (`PRICE LIST 2026.XLSX`). Windows names ignore case, so the app opened the right file (inside the folder, a spreadsheet); the test rule assumed Linux. **Test rule corrected openly** (on Windows it compares names without case). Linux run unchanged and green. Pushed to main; next Windows run started.
- **Windows run 48333476550:** excel_folder passed; `code_chat` failed 2 of 9 at random: the code box didn't start (error 2). The run before passed with the same box code, so it was a race: each start rewrote the shared Python folder's permissions while another start was using it. **Fix in the shared place:** `app/codebox/src/windows.rs` gives them once per app run, behind a lock. New test `eight_boxes_at_once_all_start` (in code_chat.rs, so it runs on Windows, and in the box's own tests). Builds for Windows here; Linux green. Lesson 99.
- **Windows run 48338911853:** the box now starts every time (`the_box_starts_here` and `eight_boxes_at_once_all_start` passed). Two *later* runs inside `fails_fixes_itself_at_most_3_tries` (try 2 `print(5)` not ok) and `saving_asks_and_never_replaces` (`out/x.txt` not made) went wrong, and the tests didn't show what Python said. **Not fixed yet:** both assertions now print the whole tool note (stderr, exit code). The next Windows run will say why. Not reproducible on Linux (green).
- **Windows run 48345588260 (main 57542b3):** `code_chat` all passed this time (10/10, incl. the two that failed before): those were random, still unexplained; the tests now print Python's own message if it happens again. New failure further on: `phone_inbox` › `a_real_report` said `report_failed:failed`. Cause: the test started plain `python3` (no `pypdf` on the Windows runner) instead of the app's packed Python. **Test fixed** to use `code_tool::python_for_tests()` (the one shared place). Green on Linux (5/5, real 159,584-byte PDF). On the work branch, **not on main yet**: Ali asked to be asked before each Windows run.
- **Two sessions fixed the same code-box race.** Entry 45 (branch `claude/windows-line-endings`, 24c48fd) also locks the shared `runner.py` and run-folder grants, mine locked only the Python folder. Main now takes their `windows.rs` **exactly** (so the branches merge cleanly); Lesson 99 shows it. That session also finished Task 16 (Jais 7.29 % vs Qwen 9.35 %, JS3 OK'd); my own Jais run adds train 300 + bad clips + memory. Static sweep of the test files Windows hasn't reached yet (phone_requests … wizard): no python3, no unix-only calls, paths compared after `\\`→`/`: nothing found.
- **Windows run 48352972571 (main caacb8c): every test passed on Windows** (code_chat, phone_inbox and all the files after it). Only the installer step failed: `Wizard.tsx`/`wizard.ts` and `Palette.tsx`/`palette.ts` differ only in case, so on Windows `./Wizard` opened `wizard.ts` (TS1149). Renamed the data files to `wizardData.ts` / `paletteItems.ts`, imports fixed, `npm run build` OK, vitest 363 passed. New guard `scripts/test_file_names.py` (git ls-files, any two names that differ only in case; caught both pairs before the rename). Lesson 99 point 7.
- **Windows run 48364313300 (main 051b9a1): GREEN**, every test and the installer (with engine-jais). Installer: https://github.com/alydibiky/SUPER-APP-/actions/runs/48364313300/artifacts/16318931083 (65 MB, kept until 2027-03-09). Jais re-run here (one slot, resumes): test 428 = 7.29 % WER / 4.19 % CER again (same as entry 46), **18 bad clips** (≥ 30 % words wrong), 8.1 s per clip on this CPU, ~12–14 GB memory; **train 300: 9.42 % WER / 5.64 % CER vs Qwen 11.41 %, 23 bad clips, 7.4 s/clip**. Task 16 is done (HELPER_NOTES table; `docs/measures/…_train300.jsonl`).
- **Not done / blocked:** Task 16 (Jais-ASR
  build) still needs Ali's OK. At 390 px the laptop status bar is too crowded (older than today): Ali's choice.
- **Waiting on Ali:** paste the helper message (Tasks 25–47; Ali gave Phases 3, 5, 6 to the helper: Tasks 33–47); which status-bar items a narrow window keeps; FFmpeg licence choice (Task 47).
- **Next step:** read the Windows run. If red, read the log first, fix in the shared place, add the test.
- **Lesson:** none new (merge only). Note for every session: before building, `git fetch` and check every `ccr-*`
  branch for the same feature (two U4s were built in one night).
### 2026-12-09 (44) — Windows run: code_chat fixed (9/9); a new Windows-only bug fixed (zip names); tests green
- **Done:**
  - Windows run 48304601498 (main 210d3b9): **code_chat 9/9 passed on Windows** (the \r\n fix works).
  - The run failed later in `ocr_pack.rs` name tests: "a/NUL/ " and "lib/ /f.py" gave raw OS errors on Windows.
    Fixed in one shared rule `src-tauri/src/winname.rs` (`windows_can_hold`), used by `ocr_pack::safe_rel` and
    `skills_store::safe_rel`. The older copies of the reserved-name rule in `library_desk.rs` and `phone_app.rs` are
    left as they are (still correct); they can move to winname later.
  - Disk was full (desktop `target` 50 GB): `target/debug` and `target/release` deleted and rebuilt.
- **Tests:** desktop `cargo test` **287 passed / 0 failed** (fresh build), incl. winname, ocr_pack, excel_folder,
  excel_chat, connections. vitest 353 passed / 1 skipped.
- **Waiting on Ali:** "OK merge" to put Excel X1–X5 + this fix on main (starts the Windows build).
- **Next step:** with OK merge: merge and watch the run. Read the Jais result.
- **Lesson:** Lesson 98 — Names Windows won't accept.

### 2026-12-09 (43) — Excel from the OneDrive folder built (Ali's OK2, X1–X5); Task 16 built and measuring
- **Done:**
  - `src-tauri/src/excel_folder.rs` (the one place):
    - finds the folder: Ali's choice, else the OneDrive/OneDriveConsumer/OneDriveCommercial variables, else a OneDrive… folder in the user folder;
    - `list` / `find` / `read` with file › sheet › cell (find skips the title row and gives it with each hit);
    - the guard `resolve`: no "..", full paths, links, ~$ temp or hidden files;
    - read only, through `superapp_tools::sheets` (calamine).
  - Chat tool `excel_folder` in `tool_box.rs` (offered only when a folder exists). ToolNote `excel` lists the sources;
    the chat shows them with Open (`excel_open`, only inside the folder).
  - Commands `excel_view` and `excel_choose` (picker / back to OneDrive's folder). The Connections Excel card shows "reading the
    folder", the folder, the file count and the newest 3. Choose another folder… EN keys `cn.xl.*`, `tools.excel.*`.
  - Words matched with the phone search's `offline::words` (one shared place).
  - Dev-dependency `rust_xlsxwriter =0.105.0` (tests only; same version as the tools crate).
  - Task 16: Ali gave permission; the build worked with `-DLLAMA_USE_PREBUILT_UI=OFF` (the web page download was
    refused; it's not needed). Weights Q8_0 + mmproj F16 downloaded; 428-clip FLEURS ar_eg run started.
    `asr_eval.py` `clean` now drops a leading engine label like "[EG]"/"[msa]" (not speech; said openly).
- **Tests:**
  - `tests/excel_folder.rs`:
    - 2,500 names by default;
    - 10,000 at seed 20261209 and 10,000 at held-out seed 4242001: 0 wrong, 130 shapes of 140;
    - a broken guard (follows links) was caught;
    - find/read cells checked on real .xlsx files.
  - Shape count fixed openly: names were squashed together at first (77); now (kind of name × kind of change).
  - `tests/excel_chat.rs` 3/3: rate found with its source; a wrong number caught; nothing outside the folder.
  - vitest 353 passed / 1 skipped; tsc clean; `shot_connections.cjs` all checks pass.
- **Not done:** the chat note with sources has no screenshot yet (needs a chat preview). Main waits for Ali's OK merge.
- **Next step:** read the Jais result (`scratchpad/jais/jais_428.json`) vs Qwen3-ASR 9.35 % / 11.41 %; read Windows run 48304601498.
- **Lesson:** Lesson 97 — Reading Excel from the OneDrive folder, with the cell for every number.

### 2026-12-09 (42) — Start with Windows: Ali said no; Task 22 archived
- **Done:** Ali (after the plain-words explanation on https://claude.ai/artifact/AuEjsUPNs4gL7sLLRV7Q6J v2): "No, I
  want it to open when I open it, not when Windows starts." Nothing starts with Windows. Task 22's code moved to
  `archive/engine-service/` (README says why, and how to bring it back in one prompt); `pub mod service` and the
  test-only quick-xml removed from `app/engine`. Engine `cargo test --release`: 193 passed / 0 failed (198 − the 5
  archived service tests).
- **Waiting on Ali:** OK2 for Excel (X1–X5: read the OneDrive folder on the laptop now, OD1; Microsoft sign-in
  later only if needed, OD2). Task 16 build permission.
- **Next step:** read Windows run 48304601498. Build Excel X1–X5 once Ali OKs.
- **Lesson:** none new (archive only).

### 2026-12-09 (41) — Merged to main (Ali's OK); options page for engine start + Microsoft guide; Task 16 refused again
- **Done:**
  - Ali: "ok merge" → main fast-forwarded to 210d3b9. Windows run https://github.com/alydibiky/SUPER-APP-/actions/runs/48304601498
    (result: see below). The same work is on `ccr-f1e0b890-sxka2i` (2efa671, [skip ci], Lesson 95 there).
  - Ali: build order "do as u see" → Excel/OneDrive first; the Microsoft calls will be written in Rust (no Node.js
    to ship, U8).
  - Options page https://claude.ai/artifact/UHPyLYnzxwSJjnkKTVE48k (`mockups/engine_ms_options.html`):
    - SA1/SA2: what starts at sign-in (whole app hidden by the clock (recommended) / engine alone);
    - ST1–ST3: how it is turned on (Settings switch that asks (recommended));
    - RG1–RG3: the one-time Microsoft registration guide (step list beside drawn pages (recommended)).
    Why a page first: Task 22's engine-only start would need the app to find an engine already running (a new port
    hand-over). SA1 (start the whole app hidden) avoids that, and the switch is visible, so Ali picks first.
- **Not done / blocked:**
  - **Task 16 (Jais-ASR):** fork cloned at 35999d10, patch downloaded (sha256 e195f6b4…419ec, matches) and applied.
    `cmake` build refused by the session's permission check again ("Undermining Oversight"). Not worked around; the
    download was stopped and the model files deleted. Ali can allow it with a permission rule for Bash in the
    project's settings, or run it on another machine.
  - Task 22 code waits for Ali's SA/ST pick; Excel/OneDrive waits for his RG pick and the registration itself.
- **Waiting on Ali:** SA + ST + RG picks; whether to allow the Task 16 build.
- **Next step:** read run 48304601498 (if red: the job log first). Then build Ali's SA/ST/RG picks.
- **Lesson:** none new (no new app code since Lesson 91).

### 2026-12-09 (40) — Connections: Ali's picks combined and OK'd; rules + Settings screen built; pathlib in the box
- **Done:**
  - Ali's picks: FL3 note only "I won't do cranes now"; quotes (18), customers (20), dashboard (21) saved for later;
    **AP1–AP5, CN1–CN4, AF1** → combined page https://claude.ai/artifact/9fVyFsAwcLKJYUtrrqnrhq
    (`mockups/connect_combined.html`) → **Ali OK + U1–U9** (U10 not ticked; CN5/AF2 not built anyway).
  - Built: `src-tauri/src/connections.rs` (the one place for the rules):
    - the five apps;
    - states off → reading only → sending allowed (always asks);
    - permissions per state;
    - `may` (what an app may do) and `offer` (what the chat offers, CN3);
    - the AF1 approval: a SHA-256 fingerprint of the exact email, used once;
    - today's read/sent;
    - Disconnect removes the key.
    Commands `connections_view`, `connections_sending`, `connections_disconnect`. Screen
    `src/ConnectionsSection.tsx` in Settings (Cards | Table; phone table shows App · Read · Send), `src/connections.ts`,
    EN keys `cn.*`. `phone_app::write_atomic` is now shared (`pub(crate)`).
  - `pathlib` works in the code box: refused modules raise ModuleNotFoundError (Python's own fallbacks work), still
    never loaded. Test `everyday_modules_load_but_refused_ones_never_do` (fails on the old code).
- **Tests:**
  - `tests/connections.rs` (separate model):
    - 2,500 by default: 0 wrong;
    - 10,000 at seed 12345: 0 wrong; held-out seed 777001 (10,000): 0 wrong;
    - shapes 100 %;
    - 3 broken versions caught.
  - Shape measure fixed openly: the first count (which kinds of steps happened) gave 22 %. It now counts the order of
    the steps, since the same steps in another order are another day of use.
  - Screen check: `the_screen_lists_the_same_apps` (the screen's copy = Rust's; a wrong flag is caught).
  - vitest `tests/connections.test.ts` (10,000 rows; only 15 possible shapes, said openly). Totals: vitest 43 files,
    353 passed / 1 skipped; tsc clean.
  - `scripts/shot_connections.cjs`: all checks pass, 1280/390 light/dark.
  - codebox 12 passed / 1 ignored; code_chat 9/9.
- **Not done / blocked:**
  - No app can really connect yet: each sign-in needs the Super App's own Google / Microsoft registration (U9) and an
    in-app guide for Ali. The key store is `NoKeys` until the Windows Credential Manager store is added with the first
    app. Connect says so plainly.
  - U7's "removed at Google / Microsoft / Meta" (token revoke) must be built with each sign-in.
  - The AF1 card on screen and the chat offer (CN3) are wired when the first app connects; the rules are built and tested.
  - Main still waits for Ali's "OK merge" (the Windows line-ending fix is on `claude/windows-line-endings`).
  - Task 22 (engine-service start) not started.
- **Waiting on Ali:** "OK merge" to main (starts the Windows build); build order (U10 unticked; suggested: Excel/OneDrive first).
- **Next step:** with OK merge, merge and watch the Windows run. Then the first real connection (Excel/OneDrive):
  registration guide in the app, Credential Manager key store, the MCP helper (pinned, copy kept), the AF1 card in chat.
- **Lesson:** Lesson 96 — A key that opens one door once.

### 2026-12-09 (39) — Windows line endings fixed in the code box; helper Tasks 17–23 brought in; phone search index
- **Done:**
  - **Windows build (run 48187221462):** 5 `code_chat.rs` tests failed because Python on Windows ends lines with "\r\n".
    Fixed in the box, the one shared place: `app/sidecar/codebox/runner.py` makes print and text files use "\n"
    (a file opened with its own `newline=` keeps it), and `read_capped` in `app/codebox/src/lib.rs` turns any "\r\n"
    left into "\n" (`one_line_end`). New test `one_line_end_everywhere` (`app/codebox/tests/codebox.rs`): fixed
    cases + 10,000 generated lines + files written inside the box.
  - **Helper pages published** (Tasks 17, 18, 20, 21, 23), logged in MOCKUPS.md, files in `mockups/`:
    fleet https://claude.ai/artifact/UkK1z6FNf3BWUm6mrz5SCf · quotes https://claude.ai/artifact/HL2STWj2GkZtcBzXu4LqCd ·
    customers https://claude.ai/artifact/UovPH3xKywWAKMeSDtmayb · dashboard https://claude.ai/artifact/Qg2Td6gHukA44JpHvoK8es ·
    connections https://claude.ai/artifact/JkhgYdQDRnfCPoEhLScTMm.
    Two mismatches between pages fixed before publishing: the quote said 14–19 Dec, but C05 is on J-119 until 16 Dec
    (now 17–22 Dec, as on the customers page); the connections email said "2 cranes" (the quote has 1).
  - **Task 19 proposal built:** `offline::Index` + `search_in` (word → passages, built once). Same hits as before:
    `tests/offline_search_big.rs` runs the old full scan beside it (all queries at 1,000; every 10th at 20k/50k).
    10,000 queries seed 1919: 0 wrong (71 % shapes); held-out seed 808080: 0 wrong (72 %). A broken index was caught.
    Speed (cloud box, release): 50,000 passages p95 176 ms → 0.6 ms; memory 111.8 → 145.9 MB.
    On this branch the phone app (`phone_side.rs` `PhoneCore`) keeps one index, built at the first search and dropped
    when a library comes or goes (`on_sync`, `drop_lib`); test `the_index_follows_the_libraries` (a missing reset is caught).
  - **Task 22 code brought onto main:** `app/engine/src/service.rs` + `tests/service.rs` (5/5 pass), `quick-xml =0.42.0`
    for tests only. Licence check still passes (444 parts, 0 not safe).
- **Tests:** codebox 11 passed / 1 ignored (bwrap had to be installed in this new container); phonelink all pass;
  engine 198 passed / 0 failed (incl. service 5/5); desktop `cargo test` 277 passed / 0 failed (code_chat 9/9 on Linux; Windows is the real check).
- **Not done / blocked:**
  - Task 16 (Jais-ASR measure): building the patched speech server was refused by the permission check. Needs Ali's OK.
  - Task 22 still open: the app's `--engine-service` start (no window), and a Settings switch "Start the engine with
    Windows" (a visible change, so it needs a mock-up first). A real `schtasks` test on a Windows runner needs a
    workflow change (we don't edit workflows).
  - Found, not fixed: `import pathlib` fails inside the box ("the locked box doesn't allow the module _winapi"),
    because the box refuses `_winapi` and pathlib imports it. This was already true before today.
    Next session: decide whether pathlib's import may pass.
  - The phone search index is not yet used by a screen (the phone screens use example data until the phone shell
    reads the saved copy).
- **Waiting on Ali:** picks on the 5 pages (FL, QT, CR, DB, AP/CN/AF); OK for Task 16's build; the open points in
  each helper note (where fleet data comes from, Egypt e-invoice (ETA), Node for the Microsoft helper).
- **Not pushed to main yet:** the push to main (which starts the Windows build) was refused by the permission check; it needs Ali's OK. Work is on `claude/windows-line-endings` and `ccr-f1e0b890-sxka2i`.
- **Next step:** with Ali's OK, merge `claude/windows-line-endings` into main, then read the Windows run. If green, give Ali the installer link. If red, read the job log first.
- **Lesson:** Lesson 95 — Two ways to end a line, and a phone index.
- **Lesson:** Lesson 94 — Two ways to end a line, and a phone index.

### 2026-12-08 (38) — Open-source licences list built and checked; options page for 2 small screens
### 2026-12-09 (39) — Helper work merged and tested; helper Tasks 24–31; 5 options pages published
- **Done:** merged helper branches (Tasks 16 licence part, 17, 18, 19, 20, 21, 22, 23) and `ccr-f1e0b890-sxka2i` (licences screen, old-copies line, code box fix). Their "Lesson 93" → Lesson 94, their entry (38) → (38b). Published the helper's 5 options pages and logged them in `MOCKUPS.md` (fleet, quotes, customers/jobs, dashboard, connections). Wrote helper Tasks 24–31 in `docs/HELPER_TASKS.md`.
- **Tests after the merge:** engine 219 passed / 0 failed / 7 ignored; phonelink `offline_search_big` 3 passed / 1 ignored; desktop `cargo test` 284 passed / 0 failed / 10 ignored; vitest 361 passed / 1 skipped; licences 4/4.
- **Real gap found:** `licences.json` didn't list the `image` crate + 4 parts it pulls in (added by the phone photos work). All MIT/Apache/BSD; list regenerated: 453 parts, 0 not safe.
- **Waiting on Ali:** picks on the 5 options pages; paste "do Tasks 24–31" to the helper; OK to merge to main; old branch `ccr-1f9ea950-txv7fj`. Ali said to wait for his instructions; no new building started.
- **Next step:** whatever Ali says. Otherwise: first APK on the PX13 with Ali.
- **Lesson:** a new library in the app also changes the licences list: run `scripts/licences.py --check` after adding any crate.

### 2026-12-08 (38) — Photos and files from the phone built (Ali's PF1–PF9 OK)
- **Done:**
  - **Phone core** (`app/phonelink/src/phone_side.rs`): batches of photos with the site name and a choice, the last choice per site, files, smaller copies (2048 px, JPEG 80, EXIF kept aside), D5 `go_rule`, "Send all now", files back with the answer (B4), at most 60 photos per batch, 22 MB per file.
  - **Laptop** `app/desktop/src-tauri/src/phone_inbox.rs` + `phone_app.rs` (`photo` / `file` requests):
    - photos saved in `Documents/Super App/Phone/<date> <site>/NN name`;
    - the choice is done when the last photo arrives: report PDF (`sidecar/files/photo_report.py`, browser engine), library "Sites" (made if missing; the old copy is taken out when the report is made again; OCR if the pack is installed), save, or ask (note `no_picture_model`);
    - the PDF is made again once when the originals arrive;
    - files go to `Phone/Files` and are never put over another file;
    - B4 attaches made files (stored as paths; read again when an answer is sent again).
  - **Arrived from the phone** (Settings › Phone link): Open · Open folder · Add to library · Save a copy… The row is found by its id, never by a path from the screen; a runnable file only opens its folder (`may_open`).
  - **Phone shell commands:** `mobile_photos`, `mobile_last_choice`, `mobile_file`, `mobile_outs`, `mobile_send_all`, `mobile_backs`, `mobile_back`. The round sets the Wi-Fi / tunnel way on the core.
  - **Screens** (`MobileApp.tsx`): Photos and Files tiles; the 4 choices, with "Ask about it" saying it needs the picture model; the waiting list ("smaller sent · original on Wi-Fi", "Send all now on 4G (22.8 MB)"); the chat's files with "tap to open". English strings only.
  - Lesson 93. MOCKUPS row marked OK → built. PLAN progress updated.
- **Bug found by the new test and fixed:** a site typed "Giza/plant" made the folder "plant", losing the date and "Giza". Now "2026-12-08 Giza plant". The check "nothing typed is lost" is in the generator.
- **Test mistakes, stated openly** (fixed in the tests, not the app): the examples counted 6 batches where 5 are right; the report check compared against the photos at the end instead of the ones the PDF was made from; the folder check mishandled the "(2)" added for a second batch from the same site.
- **Tests:**
  - `tests/phone_inbox.rs`: generator 10,000 days 0 wrong (97.8 % shapes) + held-out seed 900001 10,000 0 wrong (97.6 %).
  - Mutation check: removing the "make again" rule fails 893/1,000. (Removing only `!made_full` changed nothing, because nothing can trigger the batch after the last original; noted honestly.)
  - Real report printed through photo_report.py + Chromium; phone core + laptop together (real 3000×2000 JPEGs: copies on the tunnel, originals on Wi-Fi, report made twice); B4 incl. a replayed answer.
  - Unit `only_safe_files_open`.
  - Vitest 41 files 356 passed / 1 skipped: new 10,000 waiting lists + held-out, Ali's numbers 14.4 / 3.1 / 22.8 MB, notes, and 10,000 arrived files where Open is never offered for a runnable file (mutation: dropping .lnk fails 273).
  - `shot_mobile.cjs` and `shot_phone.cjs`: all checks pass (light/dark, 390/1280).
  - photo_report pytest 4 passed. Phone core: 10,000 + held-out 777777 0 wrong. Mobile shell `cargo check` clean.
  - Full suites on the final code: desktop `cargo test` 42 test binaries, 278 passed / 0 failed / 10 ignored; phonelink `cargo test` 10 binaries, 20 passed / 0 failed / 1 ignored (incl. 2,500 phone days in debug).
- **Rare failure found and fixed (after the first commit):** 40,000 more phone days (seeds 100001+, 200001+, 300001+, 400001+) failed on 4 days, all "lost something over a restart". The message now says which part differs: the waiting list's retry time. **Cause:** when the line came back, `pump` made everything ready to send (`queue.online`) in memory only. A file kept for Wi-Fi isn't sent, so nothing saved it, and a restart brought back its old retry time. **Fix** in the one shared place: `PhoneCore::online` saves when anything changed (`queue.online` now says whether it did). New test `line_back_is_saved_for_what_waits_for_wifi`, which fails with the old code. The 4 seeds now pass. After the fix: 10,000 days × 4 (seeds 100001, 200001, 1, held-out 777777) 0 wrong; whole phonelink suite 21 passed / 0 failed / 1 ignored.
- **Not done:**
  - Android "Share › Super App" target: needs the Android project (gen/android), PX13.
  - Opening a returned file on a real phone (`mOpenBack` uses a download link): try it on the first APK.
  - The picture model for "Ask about it".
  - HEIC photos are refused as `not_image`. A phone camera or picker gives JPEG; check this on the phone.
- **Waiting on Ali:** paste the helper message (Tasks 16–23); OK to merge this branch to main; older branch `ccr-1f9ea950-txv7fj` (public build copy tool), merge or not.
- **Next step:** first APK on the PX13 with Ali: pairing by camera, photos from the real camera, share target.
- **Lesson:** a mutation that "survives" can be a rule that is truly redundant. Check whether anything could ever reach that state before adding a test for it.

### 2026-12-08 (38b) — Open-source licences list built and checked; options page for 2 small screens
- **Done:** Ali said "do the other tasks" (he will save the signing key later).
  - `scripts/licences.py` lists every open-source part the Windows app ships: Rust from cargo metadata, npm, Python wheels downloaded by pinned URL with SHA-256 checked, and llama.cpp from `docs/licences_extra.json`. Texts come from each part's own files; standard texts in `docs/licence_texts/` are the fallback.
  - Output `app/desktop/public/licences.json`: 443 parts (rust 421, python 15, screen 6, engine 1), 318 texts, **0 not safe**. `--check` fails when it is out of date or any licence is unsafe or unknown.
  - pypdfium2 got its full licence list in `python-windows.lock.json`. `.wheels/` is gitignored.
  - Options page for 2 screens (A1–A4: where the licences are shown; F1–F4: free the 66.4 GB old model copy): https://claude.ai/artifact/Tr3reGLRxC9Hsggar9DN2q, logged in MOCKUPS.md.
- **Tests:** `python3 scripts/test_licences.py` passes 4 tests. Generator: 2,500 cases with 0 wrong and 76 % shapes; 10,000 with seed 24680, 0 wrong. Two mutations were caught. Generator fix stated openly: "A/B AND C" without brackets was unrealistic, so the generator now writes brackets.
- **Windows build:** run 48173160537 (merge 656b957) passed the engine tests this time and was still running at the time of writing.
- **Not done / blocked:** neither screen is built (needs Ali's picks). The licence check is not yet in the Windows workflow (we don't edit `.github/workflows`).
- **Waiting on Ali:** picks A? + F? on the options page. The `SCREENS_SIGNING_KEY` secret (later, his choice). PX13 checks.
- **Next step:** read run 48173160537. If red: log → fix in the shared place → test → merge. If green: give Ali the installer link. Then build Ali's picks.
- **Lesson:** Lesson 89 — Whose code is inside the app, and is it safe to sell?

- **Lesson:** Lesson 93 — Whose code is inside the app, and is it safe to sell?

### 2026-12-08 (36) — Merged the other session's work; ONE phone app (no duplicates)
- **Done:** merged `ccr-f1e0b890-sxka2i` (shortcut K1+Q1 ask box, Python UTF-8 on Windows `py_cmd`, phone `voice`/`result`/`sync`, Settings kept/arrived; Lessons 86–88). Two sessions had built phone parts twice; now ONE of each: laptop protocol = the other session's (`phone_app.rs` + `PhoneExtras`), phone core = `app/phonelink/src/phone_side.rs` (switched to that protocol: `voice` → `{"voice":rec}`, poll with `result`, `sync {libs}` by name), phone screen = `MobileApp.tsx` (+ the other design's 4 home tiles and waiting list, `mobile_queue`). Duplicates archived: `archive/phone-dup-main/`, `archive/phone-ui-example/` (README each). `mmss` fixed (59.6 s showed 0:00) in `phone.ts` with a test. Contract test `tests/phone_requests.rs` `the_phone_app_and_the_laptop_agree`. A merge slip in `test_library.py` (lost `finally:`) fixed. Lesson 90 updated. **QR scan on the phone** (Lesson 91): gold "Scan the laptop's QR code" button, `mScan` → Tauri barcode-scanner 2.5.3 (phone builds only, `capabilities/scan.json`), clear failure lines (`pairWhyKey`), preview `?phone&line=unpaired`; the real camera can only be tried on the phone (first APK). **U4 Wi-Fi vs tunnel** (Lesson 92): `link::way_of` + `Phone::request_on`; phone line "Connected · Wi-Fi / tunnel"; laptop status bar "📱 Phone: Wi-Fi / tunnel" (`PhoneBar`, `phoneBarKey`, device `way`). **Bug fixed:** a 5-s round that sent nothing said "no line" (phone would show No line between the 1-minute syncs) → `Line::Quiet`, checked in the 10,000-day test.
- **Tests:** see the commit; vitest 41 files 345 passed / 1 skipped; `shot_mobile.cjs` all pass (home, chats, voice, libraries; light/dark; 390/1280); library pytest 11 pass; phonelink 10,000 + held-out 777777 after the protocol switch; desktop `cargo test`.
- **Owner note for the other session:** phone app, `phone_app.rs`, `app/phonelink` and the phone screens are owned by the main session now — please send phone changes as notes in HANDOFF, not new copies.
- **Unused but kept:** `library.py` op `export` (my old paged copy; the laptop now uses `offline`), tested, left in place.
- **Not done:** older branch `ccr-1f9ea950-txv7fj` (public build copy tool, 13 commits, 2026-12-07) is NOT in main or here — check with Ali before merging. First APK (PX13; then try the camera scan for real), the relay case of U4 (tunnel) only tried for real away from home.
- **Waiting on Ali:** OK on the photos and files combined page (https://claude.ai/artifact/8uSq9r8dx8zLydr8nT4Gxu; picks S5, U3, B4, D5); paste the helper message (Tasks 16–23; no helper branch for them yet). OK to merge this branch to main.
- **Next step:** after Ali's OK on PF1–PF9, build photos and files; first APK on the PX13 with Ali.
- **Lesson:** after a merge, compile every touched language (a Python file lost one line and only pytest's collection showed it).

### 2026-12-08 (35) — Phone app built (U5–U7); helper's N-E merged (A + W archived); helper Tasks 16–23
- **Done:** merged helper Tasks 13–15 and its N-E "not sure" build (Ali's later OK); A + W archived in `archive/notsure-aw/` (Lesson 89). Phone app: `app/phonelink/src/phone_side.rs` (`PhoneCore`: ask, voice notes, sync, kept libraries in pieces, offline search, waiting list; `pump`: one round of sending), screens `app/desktop/src/MobileApp.tsx` + `mobile.ts` (preview `?phone`, build `--mode phone`), shell `app/mobile/src-tauri` (`mobile_*` commands, 5 s send loop, phone key kept on the phone). Lesson 90. Helper Tasks 16–23 written (`docs/HELPER_TASKS.md`).
- **Tests:** `tests/phone_side.rs` 10,000 days 0 wrong (99.9 % shapes) + held-out seed 777777 10,000 0 wrong; mutation check (laptop without "never twice") fails 105/300 — the test bites; `phone_side_link.rs` over the real link passes; whole phonelink suite green; vitest 40 files 340 passed / 1 skipped; `shot_mobile.cjs` all checks pass (light/dark, 390/1280); desktop `cargo test` green after the N-E merge.
- **Not done:** first APK (Gradle blocked here → PX13, `app/mobile/README.md`); QR camera screen; Wi-Fi vs tunnel label (status says Connected / No line); photos, files.
- **Waiting on Ali:** paste the helper message (Tasks 16–23).
- **Next step:** QR scanning screen on the phone (Tauri barcode-scanner plugin, check licence), then the status bar "Phone: …" on the laptop.
- **Lesson:** a test stuck at 0 % CPU is waiting on itself (a lock taken twice), not slow: check CPU before waiting longer.

### 2026-12-08 (34) — W built: the doubtful word marked inside coral lines; accuracy measured
- **Done:** Ali OK'd NS-U1–U6 → built W. `transcribe.py` `word_scores` + `doubt_words` (at most 2 words under 75 %, only in "not sure" lines, nothing when the words don't line up); `transcriber_desk.rs` `Line.doubt` (kept only for coral lines, ≤ 2, in range; left out of the file when empty, so old recordings and Word/PDF/SRT are unchanged); `transcriber.ts` `lineParts` + `TranscriberScreen.tsx` `<mark class="trdoubt">` (light + dark, 1280 + 390 screenshots `docs/img/transcriber_doubt_*`). Lesson 85. Numbers in `docs/HELPER_NOTES.md` "Speech accuracy and word marks".
- **Measured (NS-U6):** held-out 428 clips: 138/153 = 90.2 % of wrong coral lines get a mark on the real mistake; 56.6 % of marks sit on a wrong word; 171/171 coral lines line up. Accuracy options on train 300: current Q8 11.41 % (kept), dialect fine-tune 13.02 %, Egyptian hint 11.77 %, BF16 11.43 % but 47 % slower. Held-out WER with the current model 9.35 %.
- **Tests:** `test_doubt.py` 10,000 0 wrong (84 % shapes) + held-out seeds 900000+ 10,000 0 wrong; Rust `tests/transcriber_desk.rs` 9/9; vitest 39 files 333 passed / 1 skipped (new: 10,000 HARD lines + held-out seed 777001, 0 wrong); `shot_transcriber.cjs` all checks pass.
- **Waiting on Ali:** helper message for Tasks 13 and 15 (unchanged).
- **Next step:** phone screens U5/U6/U7 once helper Task 13's Android guide is in; then status bar "Phone: Wi-Fi / tunnel".
- **Lesson:** a background watcher that waits on a file can sit forever if the next step's output is buffered: when the data is there, run the measurement directly.

### 2026-12-08 (33) — "Not sure": Ali picked A + W; accuracy measurement running; phone voice notes
- **Done:** A/B/W options page (https://claude.ai/artifact/FSBzxWKfN1bdRAAMxPon7i) → **Ali: A + W**. Combined page with NS-U1–U6 + OK (https://claude.ai/artifact/1nyYU9Qao66yrEPnX9eDZ6) — **waiting for his OK**. `sure_words.py` (W measured before building: does the marked word hit the real mistake). `sure_runs.py` takes an optional `SURE_CONTEXT` hint. Phone: `voice {id,name,data}` / `voice_state {rec}` in `phone_app.rs` (test in `tests/shared_chat.rs`, 8/8 pass); kept copies base64 0.22.1 + unicode-normalization 0.1.26.
- **Ali also asked:** "make it as accurate as possible so we don't need these things often" → measuring, on FLEURS ar_eg train 300 (tune) then test 428 (held-out), 4 options: (1) current Q8_0; (2) `oddadmix/qwen3-asr-1.7b-arabic-dialectal-v2` (Apache-2.0, rev db4253ae…, trained on lahgtna-v3, not FLEURS; converted to Q8_0 through a renamed copy because b12966's converter can't read the "-hf" layout: `shim/`, sizes match the original within 160 bytes); (3) context hint "كلام باللهجة المصرية."; (4) BF16. Rejected: lemura (trained on FLEURS = unfair test), UAE model (wrong dialect).
- **Sandbox setup (not in the repo):** `/home/user/work`: llama.cpp b12966 built, models, FLEURS clips, `run_set.sh`, `queue.sh` (runs all four; results in `runs/*.jsonl`, resumable), venv for the converter. ~10–13 s per clip on 4 CPU threads.
- **Next step (exact):** when `runs/queue.done` exists: compare WER per option on train 300 (`asr_eval.score` lines in the jsonl: mean `wer`); run the best + current on test 428; then `sure_words.py runs/base_q8_train.jsonl runs/base_q8_test.jsonl` for W. Report numbers to Ali; change the catalog model only with his OK (download size, licence).
- **Waiting on Ali:** OK on the A + W combined page; helper message for Tasks 13 and 15.
- **Lesson:** a converted model that loads is not yet a working model: check a few clips against the original before spending hours on it (the first conversion failed to load; the second matched).
### 2026-12-08 (33h) — Helper Tasks 13–15 done on `ccr-f1e0b890-sxka2i`; "not sure" N-E picked, combined page out
### 2026-12-08 (37) — Windows: Arabic through the Python pipes fixed (all helpers); build re-run
- **Done:** Windows run 48160129825 got past the engine tests, then failed at "Put Python and the helpers inside the app". The maths tests' "✓" could not be printed in cp1252. Looking closer, this was a **real app bug**: on Windows every Python helper read and wrote its pipe as cp1252. The library, Transcriber, PDF, files and speaker helpers all print Arabic (`ensure_ascii=False`), so on Windows they crashed or garbled any Arabic answer. Setting PYTHONIOENCODING didn't help, because `-I` ignores it.
  - Fixed in one place: `code_tool::py_cmd` (`-X utf8 -I`), used by all 10 starts: chat_exports, file_tool, lib.rs PDF count, library_desk, own_tool, pdf_app, speaker_pack ×2, tool_box, transcriber_desk.
  - The code box (`codebox/src/windows.rs`, `linux.rs`) gets `-X utf8` too.
  - `maths/test_solver.py` writes its own report as UTF-8 (the build console is cp1252). This is a test-output change, stated openly; the solver is unchanged.
- **Tests:**
  - New `tests/python_utf8.rs`. With a Windows-like Latin-1 setting (made with `localedef`), Arabic and ✓ come back exactly; the old way fails. Every helper must start through `py_cmd` (source check). A broken `py_cmd` makes both tests fail.
  - Maths tests under Latin-1: old file 7 errors (the same 7 as Windows), now OK.
  - Desktop `cargo test` 271 passed / 0 failed; codebox 9 passed; clippy 7 → 7.
- **Not done / blocked:** later Windows steps (app host tests, installer) have not run since early December. They may show more Windows-only problems.
- **Then (run 48166550899):** the app tests ran on Windows for the first time in weeks. `assistants_chat` failed: tests started Python as "python3", which Windows doesn't have. New `code_tool::python_for_tests()` (SUPERAPP_PYTHON, else the Python packed into src-tauri/python, else the system one) is used by every desktop test (9 files). Desktop `cargo test` 271 passed here. Ali gave "OK build" (the main build packs Python into the installer).
- **Next step:** read the new run. If red, read the log first, fix the cause in the shared place, and add the test.
- **Lesson:** Lesson 88 — Arabic through a pipe on Windows.

### 2026-12-08 (36) — Shortcut K1 + Q1 built (Ali ticked S1–S9); a chat-id clash fixed; Windows build test fixed
- **Done:**
  - Ctrl+Alt+Space from any program opens a small ask box (own window, 600 × 440, always on top). Enter asks, and the answer appears in the box: the same `send_with`, models and checks as the app. Esc, the keys again, or a click outside hides it. "Open in the app" opens its chat in the main window. The box has its own chat desk, so the main window's open chat is untouched; each opening starts a new saved chat. Files:
    - Rust: `src-tauri/src/shortcut.rs` (keys rules, `shortcut.json`, `ShortcutDesk` + `Registrar`), `ask_box.rs` (`AskBox`), `shortcut_app.rs` (plugin, ask window, the icon by the clock with Open / Ask… / Shortcut settings… / Quit, tooltip warning when the keys are taken, commands).
    - `lib.rs`: closing the main window hides it, so the app keeps running by the clock (S1).
    - `capabilities/default.json`: the "ask" window gets core:default only.
    - Dependencies: `tauri-plugin-global-shortcut =2.4.1` (MIT/Apache), and the tauri feature `tray-icon`.
    - Screens: `src/AskBox.tsx`, `src/ShortcutSection.tsx` (Settings → Shortcuts: keys, state, Change… records the pressed keys, Turn off/on, Try again, Back to Ctrl+Alt+Space), `src/shortcut.ts`, App listens for `open_chat` / `open_settings`, EN keys `sc.*` / `ask.*`, styles `.askbox*` / `.sc-*`.
  - **Bug found and fixed (real):** two chat stores on one folder (window / phone / ask box) could give two new chats the same id in the same ms, and the second overwrote the first. Fixed in the one place, `chats.rs` `new_id` (a shared counter, never an id already on disk). New test `stores_on_one_folder_never_give_the_same_id`: fails on the old code, passes now.
  - **Windows build 48154679640 (merge b91d18d) failed** in `app/engine/tests/catalog.rs` `router_presets_10k_folders`. It is the known test-rule mistake from entry (~30): the app writes `/` on purpose, and the test expected `\` on Windows. **Fixed in the test, stated openly** (the app is right). New merge + build started.
- **Tests:**
  - `tests/shortcut.rs`: HARD written keys 10,000 (0 wrong, 87 % shapes), held-out seed 8080801 10,000 (0 wrong); 2,000 random change runs held-out (0 wrong); 2 broken versions caught (Alt+Space allowed; old keys not given back).
  - vitest `tests/shortcut.test.ts`: 10,000 key presses, 0 wrong. That input has only 224 possible shapes, all covered, so the 60 % share can't apply (said openly).
  - Totals: vitest 41 files 346 passed / 1 skipped; tsc clean; desktop `cargo test` 269 passed / 0 failed; clippy 7 warnings before and after (none new); `scripts/shot_shortcut.cjs` all checks pass (ask box 600 × 440 light/dark; Settings 1280/390 light/dark; taken state).
- **Not done / blocked:** the real shortcut, tray and ask window can only be tried on Windows (the PX13 / the installer): global keys can't be pressed in this container. Things to check on the PX13: the keys work over Excel; a click outside hides the box; the tray menu; Quit.
- **Waiting on Ali:** save `SCREENS_SIGNING_KEY` (file sent); "OK build" for the installer with packed Python; try the shortcut on the PX13 once the build is green.
- **Next step:** read the new Windows run (link in the chat). If green, Ali installs it and tries Ctrl+Alt+Space over Excel. If red, read the log first; never "fix the test" unless the test's rule is wrong, and say so.
- **Lesson:** Lesson 87 — One shortcut from any program, and two chats that got the same name.

### 2026-12-08 (35) — Phone link voice/sync + phone screens U5–U7; signing key; shortcut K1+Q1 combined; merge to main
- **Done:**
  - Phone link (Rust `phone_app.rs`): requests `voice` (sound file in base64, safe file name, written once per id via `queue::Seen`, saved in `data/phone/voice`), `result` (the transcript back), `sync` (saved chats + the ticked libraries' passages, `library.py op_offline`). Settings → Phone: "Kept on the phone" (tick libraries, sizes add up: 3.1 + 84.2 + 9.6 = 96.9 MB) and "Arrived from the phone" (done / failed / waiting / being written). Commands `phone_keep_view`, `phone_keep_set`, `phone_arrived`.
  - Phone screens (`src/PhoneApp.tsx`, logic in `src/phoneMode.ts`), opened with `?phone` (`&net=off`, `&screen=queue`): home tiles, ask, saved chats, library search offline (U5), waiting list waiting → sent → done with the 🔔 told once (U6/U7). Example data until the phone shell exists.
  - Signing key: new Ed25519 pair; public half in `app/desktop/src-tauri/tester_public_key.txt` (test checks it's valid and a signed bundle verifies). Private half given to Ali as a file to save as GitHub secret `SCREENS_SIGNING_KEY` (never committed).
  - Shortcut: options page (K/Q) → Ali picked **K1 + Q1** → combined page with What I understood S1–S9: https://claude.ai/artifact/SW3ZxUHVfzFBn5iL2ctcvy (`mockups/shortcut_combined.html`).
  - Bug found and fixed: the example link in phone mode stopped after React's development re-start (timers cleared but ids kept as "on the way") → the cleanup now forgets both. Test-rule correction stated openly: the phoneMode generator called sent → failed "backwards"; failure is a real side branch, so the rule was wrong, not the code.
- **Tests:** vitest 40 files 342 passed / 1 skipped (phoneMode: 10,000 + held-out seed 55501 pass, 2 broken versions caught); tsc clean; desktop `cargo test` 263 passed / 0 failed (phone_requests generator + real library); pytest transcribe 17 passed / 1 skipped, library 23 passed / 2 skipped; `scripts/shot_phone_screens.cjs` all checks pass (390 light/dark + Settings 1280/390).
- **Not done / blocked:** the real phone shell/APK (needs the PX13 + Android build); the phone screens use example data until then. PX13 real-speed checks still open.
- **Waiting on Ali:** (1) ~~OK on the shortcut page~~ given: Ali ticked S1–S9; (2) save the private key file as GitHub secret `SCREENS_SIGNING_KEY`, then delete the file; (3) "OK build" for the Windows installer with packed Python.
- **Next step:** if Ali OKs S1–S9, build the system-wide shortcut (Tauri global-shortcut plugin, pinned version, MIT/Apache) + the ask box window + Settings → Shortcuts; tests for "keys taken".
- **Lesson:** Lesson 86 — A waiting list that never loses or repeats a question.

### 2026-12-08 (34) — "Not sure" marks N-E built (Ali's OK U1–U8)
- **Done:** doubted words (chance < 42 %) are coral + underlined, and pressing one plays its line. A thin coral edge with no fill marks lines the line rule doubts; Arabic has its own rule (−0.07 / 0.04). The whole-line fill and the "not sure" tag are gone, and the key above the text explains both marks. The list says "N to check". Word/PDF/SRT stay plain. Files:
  - helper: `app/sidecar/transcribe/transcribe.py` (`doubted_words`, `is_sure` per language, `doubt` in pieces);
  - Rust: `transcriber_desk.rs` (`Line.doubt`, `to_check`; the chat model is told "(not sure of: words)");
  - screen: one shared `src/LineText.tsx` used by the Transcriber, `ChatHeard.tsx` and `ChatExportView.tsx` (`splitLine`, `toCheck` in `transcriber.ts`).
  - Bug found and fixed: Python, Rust and the screen didn't agree on what a space is (Python `split()`/`strip()` also cut \x1c–\x1f; JS `\s` cuts U+FEFF and misses U+0085). Now all three use one written-out list, checked by a test.
- **Tests:**
  - `test_doubt.py`: 10,000 HARD transcripts 0 wrong + held-out 10,000 (seed 7000001) 0 wrong, 80 % shapes; 2,500 sample in pytest. Two broken versions (50 % cut-off, an extra word) fail as they should.
  - Real model, saved tokens: the app's code colours exactly the words `sure_words.py` measured, on 895/895 clips. Held-out Arabic: good lines marked 12/138, wrong 18/19.
  - Real model, end to end through `transcribe()`: 20 Arabic + 10 English clips; 6 coloured words, all odd or misheard.
  - Totals: pytest transcribe 17 passed / 1 skipped; vitest 39 files 335 passed / 1 skipped (N-E 10,000 + held-out seed 99887766 pass; the old `\s` version fails); desktop `cargo test` 260 passed / 0 failed (held-out `TR_SEED=424242` passes); clippy: no new warnings (10 before, 10 after).
  - Screenshots: `scripts/shot_transcriber.cjs` all checks pass, light/dark at 1280/390. New `docs/img/transcriber_marks_*`.
  - Engine untouched (not re-run).
- **Not done / blocked:** not measured on the PX13 yet (cloud box only). The phone app doesn't exist yet: it should use `LineText` (U6). The APK from Task 13 still needs the PX13 (`app/mobile-probe/GUIDE.md` step 4).
- **Waiting on Ali:** nothing for N-E. To check on the PX13: a real voice note in the Transcriber.
- **Next step (exact):** on the PX13, transcribe 2–3 of Ali's real voice notes and count the coloured words that were really wrong; then continue PLAN.md's first unticked item.
- **Lesson:** Lesson 85 (mark the doubtful word, and agree on what a "word" is). When two programs share numbers that point into a text, they must split the text the same way: write the rule down once and test that every side uses it.

### 2026-12-08 (33) — Helper Tasks 13–15 done on `ccr-f1e0b890-sxka2i`; "not sure" N-E picked, combined page out
- **Done:** Task 13 Android probe (`app/mobile-probe/`, guide `app/mobile-probe/GUIDE.md`): `app/phonelink` cross-compiles for arm64 Android (55 s), the Tauri 2 probe's Rust part builds, release `.so` 9.3 MB stripped (≈ 3.5 MB compressed). Task 15: test `speech_preset_holds_cache_ram_0`; 300 clips through the router: engine 4.6 → 11.1 GB without `cache-ram 0`, flat 4.8 GB with it, same accuracy (WER 9.31 / 9.37 %); `speech.json` note corrected (25/300 texts differ with the cache on). Task 14: options page (https://claude.ai/artifact/PTZ9hdyAL8jjeR7fgTfYRr), word marking measured (`sure_words.py`, 81 % of coloured words really wrong); **Ali picked N-E**; combined page https://claude.ai/artifact/Q1Q9CX8hfocSaCMwRkocp6. Download test generator fixed openly (seed 9392332: a lying server that never connected → honest "could not connect" now accepted for kinds 4/5; fixed-seed test added). Lessons 82–84.
- **Tests:** engine `cargo test --no-fail-fast` 192 passed / 0 failed (before the download fix; download + catalog re-run after: 6 + 10 passed); pytest transcribe 14 passed / 1 skipped (incl. `test_sure_words.py` 10,000 + 2,500 held-out, 0 wrong).
- **Not done / blocked:** the debug APK: Gradle can't download its plugins in this box (Maven Central answers 429; a mirror was refused by the safety check). Run `app/mobile-probe/GUIDE.md` step 4 on the PX13. The probe's one unit test needs GTK (not here).
- **Waiting on Ali:** OK on the N-E combined page (U1–U8).
- **Next step (exact):** after Ali's OK, build N-E: `transcribe.py` keeps per-word sureness (`words: [{text, sure}]`, chance < 0.42) + the per-language line rule; Transcriber/chat/record screens draw `.wd` words + thin edge, no fill; tests like `test_sure_words.py`.
- **Lesson:** Lessons 82 (cross-compiling), 83 (point at the word), 84 (a cache that never helps only eats memory). A test that changes its seeds with the clock can fail "once in a while": find the seed window, then the seed, before calling it flaky.

### 2026-12-08 (32) — One chat on the laptop and the phone, like Claude (Ali's ask)
- **Done:** chats are shared: the phone's questions are answered on the laptop by a second chat desk made from the same recipe as the window's (`lib.rs` `recipe`), so it uses the same chats, memory, libraries and settings. `chat.rs`: `refresh()` (re-read the open chat before each answer), `keep()` merges the other side's turns under one app-wide lock, `store()`. `memory_store.rs`: one write lock for all saves. `phone_app.rs` `PhoneChat`: requests `chats`, `chat {id}`, `ask {id, chat?, text}` (answer in pieces, never answered twice, ids kept in `phone/asked.json`); the window gets `chats_changed` and updates the list and the open chat (`App.tsx`, `ChatScreen.tsx`, `chat.ts onChatsChanged`). `CodeTool` is `Clone`. Lesson 81.
- **Tests:** `tests/shared_chat.rs` (6): two desks 10,000 runs 0 wrong (seed 77) + held-out 0 (seed 9191), ~70 % shapes; laptop+phone 10,000 0 wrong (seed 5) + held-out 0 (seed 31337), 60 % shapes; memory test fails 3/3 with the lock off, passes with it. vitest 39 files 331 passed / 1 skipped. Two generator mistakes fixed openly (its laptop never opened a chat the phone started).
- **Later the same day:** full desktop `cargo test` re-run: **260 passed / 0 failed / 10 ignored** (built with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`: target 3.1 GB instead of 50 GB — use these in this sandbox). Offline copy built: `library.py` op `export` (pieces of passages with their words, pytest) + `PhoneChat` requests `sync` (every chat + library list) and `lib {id, after}`; end-to-end test: the phone assembles chats + a real library and its own search finds the page ("610 Nm"). "Not sure" options page A/B/W made and published (was helper Task 14): https://claude.ai/artifact/FSBzxWKfN1bdRAAMxPon7i. Still not built: `voice` request → Transcriber.
- **Waiting on Ali:** paste the helper message (Tasks 13 and 15; 14 done by me); his pick on the "not sure" page (A recommended).
- **Next step (exact):** request `voice {id, name, bytes}` → the Transcriber worker (pieces, `Seen`), then then the phone screens U5/U6/U7 at 390 px light/dark after the helper's Task 13 Android guide.
- **Lesson:** a test generator must act like Ali does (he opens a chat before writing in it); when it doesn't, fix the generator and say so. Keep build caches small in the sandbox: debug info made the test programs 50 GB.

### 2026-12-08 (31) — Phone link: pairing + encrypted link + Settings screen; "not sure" re-checked
- **Done:** Ali OK'd the phone combined page: U1, U3, U4, U5, U6, U7 + OK (U2 "phone finds the laptop on Wi-Fi by itself" **not ticked → not built**; logged in MOCKUPS.md).
  - `app/phonelink` (new crate): `pairing.rs` (QR + 6-digit code changing every 60 s with 20 s grace, 5 wrong tries in all, 10-min invite, 4 emojis from both keys + sealed random numbers, paired list, safe names) and `link.rs` (iroh 1.6.0 endpoint, framed JSON, pairing with Allow, requests only from paired phones, answers in pieces). Tests: 10,000 pairings 0 wrong (seed 41) + held-out seed 8080 0 wrong, 51 % shapes; `tests/link_local.rs` real link on one machine (2 tests); `tests/link_relay.rs` (ignored: sandbox blocks relay hosts).
  - Desktop: `src-tauri/src/phone_app.rs` (phone_view/on/pair/cancel/answer/remove; key + on switch + devices.json in app data `phone/`), `src/phone.ts` (+ preview), `src/PhoneSection.tsx` in Settings, styles, EN strings `phone.*`. `scripts/shot_phone.cjs` all checks pass; `docs/img/phone_*` (24). Lesson 78.
  - Speech "not sure": re-ran 1,128 Arabic + 300 English FLEURS clips; current rule is the best that keeps catching bad lines (Arabic held-out: 26/27 caught, 11.8 % good flagged; English 3.1 %). Kept; tools `sure_runs.py`, `sure_check.py`; numbers in docs/HELPER_NOTES.md.
  - Tests: vitest 39 files 328 passed / 1 skipped; desktop cargo 135 passed / 0 failed / 5 ignored; phonelink 6 passed / 1 ignored.
- **Not done / blocked:** relay (away from home) not tested — this sandbox's proxy blocks iroh's relay/DNS hosts; test on PX13 + phone. Status bar "Phone: Wi-Fi / tunnel" not built. Phone app side (U5 saved chats/libraries, U6 Chat + Voice notes + Libraries + Old chats, U7 offline queue) not started — needs an Android build setup (Tauri mobile) decided.
- **Helper merged (evening):** Tasks 10–12 (`helper/pdf-fast-open`: PDF re-runs, notes → a library asked first, 800-page PDF opens 38.5 s → 0.59 s) and Task 9 (`helper/sure-per-language`, numbers only). Conflicts with handwriting/OCR resolved keeping both (`inkReading`; handwriting waits for its page's lazy layout). `speech.json` `cache-ram 0` (helper: engine grew to 13.7 GB and was killed). After merge: vitest 330; desktop cargo 254 / 0 failed; engine 190; pytest pdf 15, library 22, transcribe 11; shot_ink + shot_pdf_app pass. Lessons 79, 80 copied. New helper Tasks 13 (Android build probe), 14 (not-sure options page), 15 (speech memory via router) in `docs/HELPER_TASKS.md`.
- **Phone app groundwork (late):** `app/phonelink/src/queue.rs` (waiting → sent → done, first in first out, retry 5 s…5 min, ids so the laptop never does an item twice, "3 voice notes written · 1 answer ready"): 10,000 days 0 wrong + held-out 0 wrong, 77 % shapes. `offline.rs` (saved chats + libraries; the phone's word rules = library.py `words`: 10,000 messy strings 0 different, held-out 0, 74 % shapes; search weighs rare words like the laptop: 10,000 + held-out 0 wrong, 10 % shapes — under the aim). Real bug found by the harder search questions and fixed: a 60 % rule let words like "where/فين/صفحة" hide the right page (605/10,000 missed) → rarity weights as `op_search`.
- **Waiting on Ali:** the "not sure" choice A (keep) / B (Arabic its own rule) — helper's Task 14 page will show it; PX13 measurements later.
- **Next step (exact):** the laptop answering the phone in `phone_app.rs` `AppHost::handle`: (1) a **second `ChatDesk` for phone chats** so they never mix with the laptop screen's chat — first make the stores it shares (ChatStore, MemoryStore, CorrectionStore, SkillStore, LibraryDesk, activity) one `Arc` each, built once in `lib.rs` setup, because two owners of one file can overwrite each other; (2) requests `ask {id,text}` (answer in pieces, `queue::Seen` so a repeat never runs twice), `voice {id,name,bytes}` → Transcriber worker, `result {id}`, `sync {since, libs}` → `offline::Saved` built with library.py `words`; (3) phone screens (U6 home, U5 offline banner + saved chats + library search, U7 queue) in the React app's phone mode, 390 px light/dark; (4) the Android build from the helper's Task 13 guide.
- **Earlier next step:** task "Phone app first version": decide the phone build (Tauri 2 Android reusing the React screens + the same `superapp_phonelink` crate as the client), then build U6 home, chat over the link, offline copy (U5) and the queue (U7).
- **Lesson:** `#[derive(Clone)]` on a struct with a generic `H` asks `H: Clone`; without it `.clone()` copies the reference, and `tokio::spawn` then fails with "borrowed data escapes". Write `Clone` by hand when only `Arc`s are copied.

### 2026-12-08 (30) — Handwriting → typed text in the PDF app (U7, Ali: "yes I want it")
- **Done:** Draw strokes written close together (≤ 2.5 s, ≤ 36 pt) join one writing (`src/ink.ts`). After a pause it is drawn black on white and read by the installed Photos (vision) model (`pdf_read_ink` → `ChatDesk::read_ink` → `ink_read.rs`; code cleans the answer, and "not writing" or "can't read" add nothing). The result is a "Handwritten" note card beside the nearest sentence with "check it" and "See my handwriting". Erasing the ink removes its card. **Bug fixed:** the "Restored" line vanished at the first edit and moved the page under the pen. Lesson 77. The OCR work (entry 29) is now committed and pushed (833899d).
- **Tests:** ink generator 10,000/10,000 (seeds 777 and 9001 held-out); answer cleaner 10,000/10,000 (seeds 31 and 99); vitest 38 files 325 passed / 1 skipped; cargo 249 passed / 0 failed / 10 ignored; shot_ink + shot_pdf_app all checks pass.
- **Not done:** the real reading quality on Ali's handwriting (Arabic and English) is not measured: it needs the PX13 with a vision model loaded. Ali said PX13 measuring is for later.
- **Waiting on Ali:** nothing new.
- **Next step:** Task "not sure" marks (Ali: "try to improve it as much as u can"). Build llama-server, get Qwen3-ASR + FLEURS clips, make per-clip jsonl with asr_eval.py, then use sure_pick.py per-language thresholds with tune and held-out sets.
- **Lesson:** look at the screenshot, not just the checks. The picture showed only one stroke in the card, which led to the page-jump bug.

### 2026-12-08 (29) — OCR pack + screens built (Ali: "OK combined build"); phone page re-published; helper PDF fixes merged
- **Done:** OCR-U1–U8 exactly as the combined page: `ocr.json` (16 pinned files, 122.6 MB, made by `scripts/make_ocr_catalog.py`), `ocr_pack.rs` (checked download, safe unzip in Rust, `installed.json` last, Remove), `ocr_app.rs` (download → read at once, read/pause/resume, events), `library.py` (`unread` per book; stand-ins for requests/tqdm; letter list from the model's `inference.yml`), chat `Citations.unread`, screens `OcrParts.tsx` + `ocrText.ts` (gold line, chat line, after-adding card, one ask sheet + failed-check sheet, progress + bottom bar + done note, Settings · Add-ons). Lesson 76. Screenshots `docs/img/ocr_*`.
- **Measured:** RapidOCR 3.9.2 kept (3.10.1 came out today, ~1 page better: re-measure in 2 weeks). 60 books: found 79.8 %, words 83.4 %, numbers 53.8 %; held-out 30: 84.5 / 83.7 / 59.6 %. Real wheels unpack: 1,937 files, ~290 MB on disk (page said 380).
- **Tests:** Rust 246 passed / 0 failed (new `ocr_pack` 10: 10,000 + 2,500 held-out zip names, 0 escaped; `library_chat` scanned book end to end with the real reader); vitest 37 files, 321 passed (new `ocrText` 10,000 + held-out); pytest library 15 passed / 1 skipped; `scripts/shot_ocr.cjs` all checks pass (4 sizes/themes).
- **Also:** phone options page re-published in Ali's account https://claude.ai/artifact/8677uz6dYXF1kvYW8JWpvm (the helper's link said "page not found"); helper `pdf-app` fixes merged (pytest pdf+library 29 passed / 6 skipped, pdf screen 19/19).
- **Ali said (2026-12-08):** OCR "OK combined build"; handwriting → typed text "yes I want it"; "not sure": "try to improve it as much as u can"; Qwen4 + tabs on the PX13 "later when the laptop is with me".
- **Next step:** handwriting reader for the PDF app (research + measure, then build); "not sure" improvement (needs the speech model run here).
- **Lesson:** Lesson 76 — The scanned-page reader as a download you say yes to.

### 2026-12-08 (28) — Tabs check numbers + language (measured on a real model); helper merged: PDF screen, licences, phone options (Ali: "U continue")
- **Done:** `tabs.rs`: every number in a point must be in the line it cites (digits, Arabic digits, words like عشر/ten), a translated line keeps its original's numbers; the fix message says where the number really is; a list in the wrong language is asked once more; a short chat time "[09:33]" is written out when one line has it; a second answer is kept only if not worse. Screen shows why (`a number not in that line`, `numbers differ from the original` + the original). Lesson 73f. Real-model test `tabs_real_model` (env TAB_PORT/TAB_MODEL/TAB_REAL_N, TAB_SRC=1 prints the cases).
- **Measured (small stand-in model, not the PX13):** fresh seed 2027: 27 tabs, all right in the end, 0 of 175 points ⚠, 93 % in the text's language. Before today, 8 wrong numbers/lines in 12 cases were shown as checked.
- **Helper merged:** Task 4 + 8 PDF app steps 2–3 (📄 PDF screen, Word/Excel; Lesson 75), Task 5 licences (CAM++ is Apache-2.0, not CC-BY-4.0: speaker card, preview, test changed), Task 7 phone options page (MOCKUPS). My changes to its work: made files checked by real path (`..`), preview date 10-12 → 07-12-2026 and "Handwritten" → "Typed" (handwriting → text isn't built).
- **Tests:** Rust 235 passed / 0 failed; vitest 310 passed / 1 skipped; sidecar pytest 38 passed / 7 skipped; tabs 10,000 (519 shapes) + held-out 2,500; tabsText 10,000 + held-out; PDF + transcriber shot checks pass.
- **Not done:** the helper's ⏳ re-runs (Task 10); notes → library (Task 11); large PDFs (Task 12); Task 9 (per-language "not sure") running; no About screen yet (credits wait in `speakers.json`).
- **Waiting on Ali:** phone options picks (https://claude.ai/artifact/CAJjm464nhLacfHovRJpUc); handwriting → typed text in the PDF app (needs a model = his decision); Qwen4 + tabs measured on the PX13; OCR combined page OK.
- **Next step:** fetch `helper/*`, merge Task 9/10 when done; then the next item that needs no Ali.
- **Lesson:** Lesson 73f (numbers), Lesson 75 (PDF screen, helper).

### 2026-12-08 (27) — Tabs built (TR-U5, TR-U10); helper merged (Ali asleep: "do things that don't need me, check the other AI")
- **Done:** tabs engine `src-tauri/src/tabs.rs` (+ `chat::ask_long`, commands `transcriber_tab`, `chatx_tab`; cached per text hash) and the screen: `TabsView.tsx`, `tabsText.ts`, EN strings `tab.*`, styles `.trtabs/.trpoints`. Recording: Text | Summary | To do | Translate (▶ on each time plays that line). Chat: Chat with text | Summary | To do | Decisions. Lesson 73e. Screenshots `docs/img/transcriber_{tabs,translate,decisions}_*`.
- **Tests:** Rust tabs 10,000 (7,292 bad planted → 3,970 fixed, 2,974 marked ⚠) + held-out 2,500; screen `tests/tabsText.test.ts` 10,000 + held-out seed 8675309; vitest 294 pass; shot checks pass.
- **Done later:** a chat's Word/PDF now ends with its To do and Decisions, only if they were written from the same text (a stale one is left out; tested inside the 10,000-case record run). Repo-public check: no keys or tokens in any commit (only a "PRIVATE KEY" check message in `screens_bundle.cjs`). The Transcriber's lines card is now one shared piece (no copy).
- **Not done:** "not sure" thresholds (calibration waits on Ali's OK to the helper); U1 own 30-voice-note test; PX13 runs.
- **Helper merged (02:30):** Task 1 calibration (`SURE_MEAN` −0.35 → −0.06, `SURE_LOW` 0.12 → 0.04; 600 real FLEURS clips; held-out bad lines caught 1/9 → 9/9, but good Arabic lines flagged 0 % → 19.7 %) and PDF step 1 (notes engine `app/sidecar/pdf/`, + 4 fixes in the shared `library.py` `pdf_page_text()`: an emoji no longer reverses a page's Arabic). Re-run here: sidecar pytest 34 passed / 4 skipped, `notes_layout` 10,000/10,000. PDF step 2 (Word/Excel) is still work in progress on `helper/pdf-app`, not merged. New helper Tasks 8 (PDF screen) and 9 (per-language "not sure", measure only).
- **Waiting on Ali:** Qwen4 PX13 measure; confirm U6/U7 readings for the PDF app (the helper says you OK'd the combined page in its chat); whether 1 in 5 good Arabic lines marked "not sure" is too many (Task 9 measures a fix); OCR combined page OK.
- **Next step:** fetch `helper/*` branches, merge finished work, add tasks to `docs/HELPER_TASKS.md` if it nears the end; then the next PLAN item that needs no Ali.
- **Lesson:** Lesson 73e — Summary, To do, Translate and Decisions tabs.

### 2026-12-07 (26) — 🎙 Transcriber built (screen, worker, speech model, sound reader); Qwen4 added as second choice (Ali: "TR-U1–U11 OK", "Qwen if truly good, small and fast", "I will turn the repo public")
- **Done:** speech model list `app/engine/catalog/speech.json` + `speech.rs` (Qwen3-ASR 1.7B Q8_0, pinned commit + SHA-256, router preset); sound reader `app/engine/src/audio.rs` (WAV 16/float, Ogg/CAF Opus via opus-pure 0.2.6 BSD-3, vendored in `app/vendor-crates/`); `transcribe.py` per-line sureness (`ask_chat`, logprobs); Rust `transcriber_desk.rs` + `transcriber_app.rs` (queue, worker, live lines, restart-safe, Remove never touches the original, safe file names, SRT/txt/Word/PDF, Add to a library, speech download asks first); screen `TranscriberScreen.tsx` + `transcriber.ts` (● Record, add/folder/drop, list with progress, ▶ per line, coral "not sure", rename speakers, Save, Copy), sidebar "Transcriber", EN strings `tr.*`, styles light/dark/phone. Qwen4-35B-A3B in `team_p.json` (2nd choice for General + Photos; per_layer_token_embd on CPU); Models screen now says "Everyday questions (second choice)" for it (bug: both said "the Brain"; test added). Lesson 73. Screenshots `docs/img/transcriber_*`.
- **Measured:** Opus readers vs the official libopus on 9,609 generated voice notes: opus-pure 99.50 % (48 with bursts of wrong sound, mostly FEC/6 kbps/60 ms); Chromium (= WebView2) **100 %**, 0 errors → Ogg Opus now goes to the window's reader; opus-pure is the backup + cut-short check (test changed openly: a broken .opus now fails after the window's try). Screen helpers 10,000 + held-out seed 9182736: all pass. Front end 278 tests pass; screenshot checks pass (4 sizes/themes).
- **Done later the same day:** TR-U2/U3 recordings in the chat (`hear_for_chat`, `ChatHeard.tsx`, `sa_hear_later`; Lesson 73b). Tests: heard note 10,000 + held-out, waiting questions 10,000 + held-out, chat screenshots pass.
- **Done later (2):** WhatsApp/Telegram chats U8–U10: `chat_export.py` op open, Rust `chat_exports.rs` + `chatx_*` commands, `ChatExportView.tsx` + `chatExport.ts`, EN strings `cx.*`, Lesson 73c, screenshots `docs/img/transcriber_whatsapp_*`. Tests: Python 10k + held-out, Rust record 10k + held-out, screen helpers 10k + held-out, screenshots pass.
- **Done later (3):** speaker names TR-U6: `speaker_pack.rs` + `speakers_*`/`transcriber_name` commands, `speakers.py` install/name, the ask card (real 54 MB, rows add up), state "naming"; tests `tests/speaker_pack.rs` (incl. a real recording with SPK_* env), Lesson 73d, screenshots `transcriber_speakers_*`.
- **Not done:** speaker pack U6 + Summary/To do/Translate tabs (#19), "not sure" thresholds (`SURE_MEAN`/`SURE_LOW` in transcribe.py are placeholders; calibration run `asr_eval.py chat:` was still running in this cloud box), U1's own 30-voice-note test (needs Jais-ASR in the build). Opus decoding on the real PX13's WebView2 not yet checked (expected same as Chromium).
- **Waiting on Ali:** measure Qwen4 vs the Brain on the PX13 with Models → Compare models (it becomes first only if better); whether he wants fewer pushes; repo public: he does it himself (advice given in chat: names of clients/company/fleet in docs become public; add a LICENSE or it stays "all rights reserved"; turn on secret scanning + push protection; require approval for outside contributors' workflow runs).
- **Next step:** #19 the Summary / To do / Decisions / Translate tabs (the AI writes them from the saved lines; code checks every quoted time and name exists in the transcript), for recordings and chat records; then merge the helper's `helper/*` branches (speaker names engine, calibration) when they appear.
- **Lesson:** Lesson 73 — The 🎙 Transcriber screen, and choosing the right sound reader by measuring.
- **Helper merged (2026-12-08):** `helper/speaker-names` (speakers.py assign/diarize, 10k + held-out 100 %, real 2-person mixes: 98 % count right, 97.7 % lines named right, 0 % mixed up; pack 53.97 MB) and `helper/pdf-options` (PDF options + combined page, logged in MOCKUPS.md) merged into the work branch; tests: Python 11 passed, engine 190 passed. New helper Tasks 4–7 in `docs/HELPER_TASKS.md` (PDF → Word/Excel engine, speaker licences, PDF notes after Ali's OK, phone options page). Calibration still waits for Ali's clear OK in the helper's chat.
- **Parallel:** Ali uses his OWN second AI as the helper (not a session started from here: "usage will get burned"). Its tasks: `docs/HELPER_TASKS.md` (calibration, speaker-names engine, PDF app options page), on `helper/<topic>` branches, results in `docs/HELPER_NOTES.md`; the main session merges them. A helper session started from here was stopped and archived after ~1 min (nothing pushed). Repo is now public (Ali). Ali: update .md more often (small edits with each finished piece).

### 2026-12-07 (25) — Transcriber engine + WhatsApp/Telegram chat reader built and tested; speech models measured; options page (Ali: "continue with the other things in phase 2")
- **Done:** `app/sidecar/transcribe/transcribe.py` (RIFF WAV reader 16-bit + float32/extensible, resampling, cut at pauses ≤ 28 s with 0.2 s margins, `/v1/audio/transcriptions`, SRT), `chat_export.py` (WhatsApp Android/iPhone/EN/AR, date order + honest `date_guess`, attachments, Telegram `result.json`, `match_voice` close/unsure/none), `asr_eval.py` (WER/CER, FLEURS loader, llama.cpp or faster-whisper). Tests `test_transcribe.py`, `test_chat_export.py` (6 passed). Options page E/T/R/W https://claude.ai/artifact/1XfD9kwoYy7FHCfnowJ1Y5 (`mockups/transcriber_options.html`, MOCKUPS.md). Lessons 71, 72; PLAN progress.
- **Numbers:** cutting 10,000: 0 wrong (91.6 % shapes), held-out 2,500 (seed 9,200,001): 0 wrong. Chats 10,000/10,000 exact (63.1 % shapes), held-out 2,500/2,500 (seed 5,000,001); 23 % of chats get an honest date guess. Voice-note "close" match right 99.79 % (13 wrong of 6,250), held-out 99.81 %. Speech, 150 FLEURS clips each, 4-core CPU (WER / CER / s per clip): Qwen3-ASR Q8 Egyptian speakers 10.89 / 4.55 / 4.1, English 4.28 / 2.18 / 4.6; Whisper turbo int8 12.42 / 4.51 / 9.8, English 4.97 / 2.28 / 9.6. One clip: Qwen invented a sentence, Whisper wrote nonsense.
- **Said openly (test/design fixes):** the cutting test now checks forced cuts at FORCED (27.6 s) instead of 28 s, because margins were added (design change). A time match that was called "sure" was wrong 2 of 2,000 times → renamed "close"; exact matching needs the export with media.
- **Blocked:** Jais-ASR needs the MBZUAI-IFM llama.cpp fork + `llama.cpp-jais-asr.patch`; our b12966 says "unknown projector type: jais-asr". Compiling the fork in this cloud session was refused by the safety check (not worked around) → the build pipeline (other chat) must add it; then measure on the PX13. opus/m4a → WAV is not built yet (needs a licence-safe decoder: libopus BSD, or Windows Media Foundation; no LGPL/GPL).
- **Waiting on Ali:** OK on the OCR combined page (https://claude.ai/artifact/51rQtZ6xWEX7fFRW7fxpbz); he picked E4, T3, R3, W3 → combined page TR-U1–U11 https://claude.ai/artifact/7UrcpAgJ2sTdwoq3Mj1EXB (`mockups/transcriber_combined.html`) waits for his OK (speaker-part sizes on it are approximate until the pack is pinned); whether he wants fewer pushes (asked "why did you push").
- **Next step:** after his transcriber picks: combined page → OK → screens. After the OCR OK: the OCR pack + screens. Otherwise the next PLAN item: PDF app (FULL_PLAN §9.2).
- **Lesson:** Lesson 71 — Turning long recordings into text, and measuring speech models honestly; Lesson 72 — Reading a WhatsApp chat export.

### 2026-12-07 (24) — Meaning search for libraries built; scanned-page reader engine built; OCR options page (Ali: "do the still-open that doesn't need my laptop")
- **Done:** meaning search: `library.py` (`fuse_scores` blend, `passage_keys`/`passage_texts`, `COMMON` everyday-word cap 0.3, missing-from-list floor fix), Rust `library_meaning.rs` (fingerprints in `<lib>/meaning.bin`, 8 s sync per search), `library_desk.rs` `meaning_list`, `chat.rs` (`found_by`, model loaded only if it fits). OCR engine: `library.py` schema 3 (`pages.ocr`), `op_ocr`, `ocr_line` (Arabic order without python-bidi, LGPL; numbers glued to Arabic split off; o→0 inside numbers), results from scanned pages carry `"scanned": true` and the AI is told to flag their numbers. Tests `test_meaning.py`, `test_ocr.py` (+ fake-reader tests, old-library migration). Options page S/D/P https://claude.ai/artifact/817Ly7jAWp6UB1XjNR8KMm (`mockups/ocr_options.html`, MOCKUPS.md). Lessons 69, 70; PLAN progress. Commits 6deb8f6, 744ac92 + this one.
- **Tests:** Rust: whole `cargo test` green, clippy clean (4 "complex type" warnings of mine fixed with type names); pytest test_library 9 passed (LIB defaults), test_meaning + test_ocr all pass (real-model/real-OCR ones skipped without env).
- **Numbers:** meaning (real model) 10,000 HARD top1/top3 words 35.8/43.3 → blend 41.3/54.3 %; held-out 2,500: 34.9/41.2 → 41.9/54.9 % (same after the floor fix). Word find with the cap: 98.7 % / 99.95 % (unchanged). OCR main 60 books/110 pages: fact first 80.9 %, words 83.3 %, numbers 54.8 %; new held-out 30/63 after the fix: 82.5 / 78.8 / 48.2 % (first held-out 68.3 % was used to find the 487→784 bug, said openly). Scale 3 beats 4.
- **Said openly (test fixes):** a test line in test_meaning expected "nothing" for a broken meaning list; the right behaviour is "words only" → line corrected. The one-item-list case it then exposed was a real bug (fixed in `fuse_scores`).
- **Known limits:** e5-small weak English→Arabic (a bigger meaning model is an option for Ali); the Arabic OCR model drops some numbers in long Arabic lines (a second digit reader misread "6" as "2", not used); OCR 10,000 not run (≈1 min/book on CPU) → on the PX13.
- **Waiting on Ali:** picks on the OCR options page (S, D, P).
- **Next step:** after his picks: combined page → OK → build the pack (pinned win_amd64 wheels + model, SHA-256, tqdm/requests stubbed, asks first) and the screens. Else the next unticked PLAN item.
- **Lesson:** Lesson 69 — Finding a library page by meaning; Lesson 70 — Reading scanned pages (OCR) on the laptop.

### 2026-12-07 (23) — Libraries screens built (LIB-U1–U12, Ali's OK)
- **Done:** Rust `src-tauri/src/library_desk.rs` (libraries, add with progress, remove, watch folder + 60 s scan, page, check) + 11 Tauri commands; chat: `library_search` tool, citation check loop (3 tries) → `library` / `citations` events, saved with the chat. Front end: `library.ts`, `libraryText.ts`, `LibAnswer.tsx` (chips, notes, page viewer, picker, add card), `LibrariesScreen.tsx`, sidebar 📚 Libraries, ChatScreen wiring, styles (light + dark, phone). Python `library.py`: progress lines, `scan`, per-citation `cites`, `split_lines` + `column_order`. Lesson 68 (+ Lesson 67's final numbers), PLAN progress, MOCKUPS.
- **Tests:** vitest 269 passed (new `tests/library.test.ts`: chips / orders / lines, each 10,000 HARD + 2,500 held-out: 0 wrong; shapes 69 / 89 / 81 %); Rust all desktop tests pass, clippy clean; pytest library 9 passed; picture 1,002: 0 wrong, held-out 300: 0 wrong, PDF 109/109; `scripts/shot_library.cjs` 4 × all checks passed → `docs/img/library_*`.
- **Real bugs found and fixed:** check's `"ok"` overwritten by main's `"ok"` (wrong citations hidden); "ممكن تضيف" not understood as add; "1 citations"; spaces inside the quoted sentence; a Libraries question took the files waiting in the chat box.
- **Not done:** real run on the PX13 with a real model and Ali's manuals; OCR for scanned pages (counted, asks before download); meaning search. The build is the other chat's; untouched here.
- **Waiting on Ali:** nothing to pick. Note for him: a question from the Libraries ask box is also saved as a chat.
- **Next step:** Phase 2 next unticked item in PLAN.md (after Libraries: PDF app); Libraries ticks after the PX13 run.
- **Lesson:** Lesson 68 — The 📚 Libraries screens, and 📖 chips that open the real page.

### 2026-12-07 (22) — Libraries: Arabic PDFs read in printed order; page picture with the cited sentence marked (LIB-U3 engine part)
- **Done:** `app/sidecar/library/library.py`: `pdf_page_text` rebuilds lines from letter positions (PDFium gave Arabic backwards, mixed word order, cut lines); second reading (pypdf) kept per page for search + check; `readings()` accepts both orders of a number between Arabic and Latin text; new op `picture` (page PNG cached in `<lib>/pages/`, gold boxes per line, rewording → shortest stretch of rare words, < half → no mark; readings agree < 80 % → `unsure`, no mark; book changed → refused). `test_library.py`: `run_picture` generator (checks by position). Lesson 67, `docs/img/library_page_mark.png`.
- **Tests:** pytest (LIB_N=300, LIB_PIC_N=20, LIB_PDF_N=10): 7 passed. Earlier 60-case picture run: 0 wrong, 10 unsure (all vowelled). **Still running at commit time:** picture 1,002 + held-out 300, pdf 60, find 2,500, check 2,500, find held-out 1,000 (scratchpad r3). Final numbers go in the next entry.
- **Known limits:** fully vowelled Chrome/Edge PDFs are shown unmarked (`unsure`); a number between Arabic and Latin words can't be ordered from the PDF (both orders accepted).
- **Waiting on Ali:** OK on the combined page https://claude.ai/artifact/9ytadEf24Uo8apvVJ8mNdD (LIB-U1–U12) before screens.
- **Next step:** read the r3 results, fix any real failure, put the numbers in PLAN + Lesson 67; then library tools in the chat loop, then Phase 2 item 2 (transcriber research).
- **Lesson:** Lesson 67 — Reading Arabic from a PDF the way it's printed, and marking the cited sentence.

### 2026-12-07 (21) — Phase 2 started: Libraries engine (book + page citations) + options page
- **Done:** Ali: "keep running the build and do phase 2"; then: "another chat is doing the build, you keep on Phase 2" → this session doesn't touch the build. `app/sidecar/library/library.py` (add / search / by_book / check / list / remove; JSON on stdin like own_files.py) + `test_library.py` (generator: find, check, real PDFs). Options page `mockups/library_options.html` → https://claude.ai/artifact/X37umUU4K3Qtcorc7Aciwd (logged in MOCKUPS.md). PLAN progress line, Lesson 66.
- **Tests:** find 10,000 HARD: 98.7 % first, 99.95 % top 3 (5 misses = near-identical decoys); held-out 1,000 (1,000,001+): 98.5 % / 99.9 %; check 10,000 + held-out 1,000: 0 wrong; 4/4 mutations caught (quote check, number check, title match, Arabic digits); 20 real Chromium-printed PDFs (38 facts) 38/38; pytest `LIB_N` default 2,000.
- **Real bugs found and fixed:** "p. 42" ended a sentence and dropped every citation; "hoses" → "hos"; "luffings" ≠ "luffing"; too few candidates looked at.
- **Seen in passing (for the build chat, not changed here):** Windows run 47798929761 failed in `app/engine/tests/catalog.rs` `router_presets_10k_folders`: the app writes model paths with `/` (on purpose) but the test expects `\` on Windows (17,434 "wrong", all this). Fix: `.replace('\\', "/")` on `want_model` (tried on Linux: passes). Left to the build chat.
- **Not done:** screens (wait for Ali's picks), meaning search, OCR for scanned pages, wiring into the chat's tool loop (`library_search` / `library_check` tools).
- **Waiting on Ali:** picks on the Libraries page (L, C, B).
- **Next step:** after his picks: combined page with "What I understood" → OK → build. Meanwhile: Phase 2 item 2 (transcriber) research: Whisper vs Jais Speech, licences.
- **Lesson:** Lesson 66 — A library that answers with the book and the page.

### 2026-12-07 (20) — One Windows build started (Ali: "Ok build")
- **Done:** started by hand: https://github.com/alydibiky/SUPER-APP-/actions/runs/47798929761 (commit a1403b9). The manual "Run" (workflow_dispatch) is refused while windows.yml isn't on main, so the work branch was added to the push list for one push, then removed again ([skip ci]). **Bug found:** windows.yml couldn't be read by GitHub since the T1 change (4f80923): a step name holding ": " (first try, run 47798776338, failed with no job: 0 minutes). Fixed by quoting it; new test `scripts/test_workflows.py` (every build file reads; Windows only on main or by hand), which catches the old file.
- **Waiting on Ali:** nothing; he does the MyASUS GPU-memory step and checks ~100 GB free on C: while it builds.
- **Next step:** watch the run; when green, give Ali the installer link + a PX13 checklist (wizard, model downloads, speed, switches, Jais, Organizer, Ctrl K). If red, read the log, fix on Linux first, and ask before a second run.
- **Lesson:** none new (build-file fix; noted in Lesson 64's spirit: every mistake gets a test).

### 2026-12-07 (19) — Phase 1 work that needs no laptop: Python inside the app, router manager, orders + Organizer + project pages, Ctrl K command bar
- **Done:** Ali: "Finish phase 1 and install what you need without building, then report". **P1 Python inside the app (Lesson 62):** `scripts/pack_python_windows.py` + `app/sidecar/python-windows.lock.json` (Python 3.13.17 from the PSF's NuGet package, SHA-512 = NuGet catalog; 14 win_amd64/none-any wheels, SHA-256 = PyPI; Pillow 13.0.0 on Windows because .post1 has no Windows wheel); `requirements.txt` + typing_extensions 4.16.0, charset-normalizer 3.5.3 (missing before); `code_tool::python_for` (setting → `<app>/python/python.exe` → system), MathsHelper uses it; `tauri.windows.conf.json` resources `python/`, `sidecar/`; `.gitignore`; `windows.yml` step "Put Python and the helpers inside the app" (**not run**). **P2:** Arabic in PDF checked earlier this session (no lesson: no code change). **P3 router manager (Lesson 63):** `app/engine/src/manager.rs` (WAIT_MS 4000, 24 tokens, strict one-name parse, `decide`), `chat.rs` `ask_manager` (own thread + recv_timeout, Stop cancels), log `manager` + its line. **P4 orders + Organizer (Lesson 64):** Rust `chats.rs` `project`, `PROJECTS`, `clean_title`; `ChatDesk::rename/move_to` via one `change()` (refuses while busy); commands `chat_rename`, `chat_move`. Front end `src/orders.ts` (the one order reader), `src/organizer.ts` (carries out + lines in localStorage), `src/OrganizerScreen.tsx` (Organizer + ProjectScreen), type box + Chat box + command bar all use it, Organizer pinned in ChatList, project pages list their chats. **P5 command bar (Lesson 65):** `src/palette.ts` + `src/Palette.tsx`, Ctrl K anywhere except the Chat page (there it still focuses Search chats, Lesson 20), "Search everything" opens it. Skill scripts: already run only inside the code box (K-U5), PLAN line fixed. PLAN lines updated (installer, chat, router, skills).
- **Tests:** engine **183 passed**, desktop **200 passed** (+ manager_chat 4, organizer_desk 3, code_chat python choice), vitest **255 + 1 skip** (31 files), tsc clean, clippy clean both crates, pack tests 6 OK. Generators: manager 10,000 HARD 0 wrong (83 %) + held-out; clean_title 10,000 (94.6 %); orders 10,000 HARD 0 wrong (90.3 %) + held-out, 8 mutations caught; command bar 10,000 HARD 0 wrong (72.7 %) + held-out, 4/4 mutations. Screens `scripts/shot_organizer.cjs` → `docs/img/organizer_*`, `project_*`, `palette_*` (light/dark, 1280/390), all checks pass.
- **Real bugs found and fixed:** manager 4 s limit didn't work before the first word; "The job is General" not read; clean_title left a double space; a chat title holding "to" was cut wrongly on rename; "what's waiting" said the engine needed Ali while it was ready (state is "ready", not "running"); phone "Which one?" card squeezed by the old `.pick` style (now `is-*` classes); command bar "الخ" found nothing; two missing Python libraries; sympy's man page broke the packer.
- **Said openly (test/generator fixes):** order generator first dropped every word after the first (my bug); command-bar generator once glued words with a lone invisible mark (unrealistic); manager generator glued the name to the next word (290 false "wrong"); a dead step in the cut choice was removed after its mutation survived; my Organizer test renamed a chat then used its old name; screenshot script compared lines with their ✓ mark.
- **Not done / needs the PX13 or CI:** running the packed Windows python.exe (Wine crashes here; the CI step does it); the manager's real pass rate; all PX13 measurements from entry 18. Free-form orders understood by the model (code reads only clear ones). Arabic for the new lines comes in the Arabic pass (`arabicLater()`).
- **Waiting on Ali:** (1) OK for **one** hand-started Windows build (≈35–40 min of ~190 free minutes); (2) a system-wide Windows shortcut (works when the app is in the background): does he want one, and which key? (Ctrl K already works inside the app.)
- **Next step:** whatever Ali says next. After "OK build": start one Windows run by hand, give him the link, then the PX13 checks.
- **Lesson:** Lessons 62–65 (Python inside the app; the router's manager; order anything + the Organizer chat; the command bar).

### 2026-12-07 (18) — Models screen: an older version is moved aside, never in the way; kept copies of pypdf/pypdfium2 (item 7)
- **Done:** Ali: "Do the next; I will open my laptop tomorrow". **Models (#33):** after B3 the brain's files changed but its name stayed `brain`, so an old 2-bit folder on the PX13 would have blocked the new one (78.7 GB downloaded, then "already in the models folder"), and an old half file showed the new brain as "Paused". `catalog.rs`: `old_dir` (`old_models/` beside the models folder; the engine never reads it), `stray_files`, `set_aside` (new folder each time, names kept, sizes counted, nothing deleted), `move_in(…, old, stamp) -> MovedIn{to, kept}` (today's installed copy still never replaced). `models.rs`: strays in the download folder kept aside before a download; `partial_bytes` counts only today's files (**real bug found by the new test**); log kind `old_kept` (+ size); error `old` when a file is in use. Screen: `log.oldKept` ("…Nothing was deleted."), `fail.old` (EN only). Hardware check counted as built in the wizard (Lesson 58); PLAN progress line updated, item still unticked (real download + load on the PX13). **Item 7 (#34):** `app/sidecar/vendor/python/`: pypdf 6.17.0 wheel, pypdfium2 5.14.0 Windows + Linux wheels + source, all four = PyPI's published SHA-256; every licence file (PDFium parts: all allow commercial use; ICU's GPL text is only its build macros); `SHA256SUMS`, README; `files/test_vendor.py`; noted in `docs/GITHUB_SEARCH.md`.
- **Tests:** engine `catalog.rs`: move-in 10,000 folders × 20 situations (every byte still exists after each), stray files 10,000 on the real list (0 wrong, 110 shapes); 4/4 mutations caught (one as a hang). Desktop `models_desk::older_version_is_kept_aside_not_deleted`. Vitest `modelsText` generator now covers `old_kept`/`old`. Full: engine 27 suites / **180 passed**, desktop 29 / **192 passed**, vitest **243 + 1 skip**, tsc clean, clippy clean (both). Vendor: 3 checks + 3/3 deliberate breaks caught; a fresh venv installed both **from the copies only** (no internet) and `test_own_files` + `test_pdf_pages` passed 5/5.
- **Said openly:** my test mistakes, fixed in the tests: `Rng::range` is inclusive (index out of range), a generator case marked an unchanged name as old, the log order I expected was wrong. My mutation script ran while I built the desktop test, so one run saw broken engine code (a "hang"); re-run clean after. The first vendor install did nothing (the machine already had both); forced a fresh install.
- **Not done:** a "free the old copy's space" button (move `old_models/…` to the Recycle Bin, asks first) is not built: it is a visible change, so it needs Ali's look pick (mock-ups first). Python is still not packed into the Windows installer (the vendored wheels are ready for that step).
- **Waiting on Ali:** to try all of this on the PX13 tomorrow he needs a new installer: OK for **one** hand-started Windows CI run (≈35–40 min, about 70–80 of the ~190 free minutes left this month; $0 budget means it stops rather than bills)? No run started.
- **Next step:** after his OK, start one Windows build by hand and give him the run link; on the PX13: download the IQ3_S brain (the old folder, if any, is kept aside), measure speed / GPU memory / switch times / Jais pass rate. Then mock-ups for the "free the old copy's space" button.
- **Update (Ali, 2026-12-07):** he never downloaded a model on the PX13, so there is no old copy; the "free the old copy's space" button is dropped for now (the protection stays for future model updates).
- **Lesson:** Lesson 60 — An old copy is moved aside, never deleted, never in the way; Lesson 61 — Kept copies of the libraries we rely on.

### 2026-12-06 (17) — B3 (3.5-bit brain, lookup table off the GPU) + T2 (brain thinks, Jais writes), built
- **Done:** Ali: "✓ B3-U3 — switching by itself, the big brain thinks but just Jais writes the answer in Arabic" + "✓ T2" (other B3 lines taken as OK, told him). **B3:** `team_p.json` brain → IQ3_S (3 files, sizes + SHA-256 from the HF API, same commit), `"engine": {"override-tensor": "per_layer_token_embd=CPU"}`, not pinned. `catalog.rs`: `engine` settings (checked: plain keys, never the app's own like model/port/host/models-*/hf-*, one plain line) + `router_presets` (one section per installed model: part-1 file, mmproj, engine settings) + `ini_safe` (`;`/`#` start a comment in llama.cpp's reader, from b12966 `common/preset.cpp`); a `[brain]` section merges with the `--models-dir` folder of the same name (`server-models.cpp:777`). `host.rs` writes them with the meaning model's section. `hardware::engine_budget_mb`: the plan uses Windows' GPU memory (setting wins; unknown → 64 GB). **T2:** `app/engine/src/two_step.rs` (thinker, brain note with a RESULT line, writer messages, number check with the shared `research::numbers`, fix message, `shown_work`); `chat.rs`: Egyptian question → brain step (tokens become `Work` events) → `load_writer` → `write_reply` (Jais streams; check; one fix; else the brain's own answer) → `Writer` event; `Route.step` 0/1/2; `SavedTurn.think/writer`. Screen: `twoStepLines`, `workText`, `writerLine` (chatText), step lines + "The big brain's working" box + check note (ChatScreen), preview plays Ali's Al-Sayer quote; `routeLine`/`metaLine` say nothing twice. Screens `docs/img/t2_*`, script `scripts/shot_t2.cjs`; `shot_route.cjs` updated for T2.
- **Tests:** engine `tests/two_step.rs` (10,000 HARD 0 wrong, 83 % shapes; held-out 10,000: 0; 5 mutations caught), `tests/catalog.rs` (+4 broken-list kinds; preset file 10,000 folders read back with a llama.cpp-rules reader: 0 wrong; 4 mutations), `tests/hardware.rs` budget; desktop `tests/two_step_chat.rs` (pretend engine: ok / fixed / brain / load / saved), `chats_store` with think/writer, `chat_real.rs` updated for T2 (**skipped here: no real llama-server**; runs on CI/PX13); vitest `tests/twoStep.test.ts` (10,000 HARD 0 wrong, 83.4 % shapes; held-out 7,500; 5 mutations) → 243 pass + 1 skip, tsc clean; clippy clean; shots T2, route, wizard OK.
- **Bugs found and fixed:** decimal pieces counted as known numbers (a new "45" slipped through); RESULT marker shown mid-line; switch time said twice under a T2 answer. **Said openly:** test fixes (my rounded-reply example also dropped 10 %; cleanup of a folder never made; a test that used the code's own safe-check; a broken mutation script); vitest limit 5 → 30 s in `vite.config.ts` (a generator timed out while Rust tests ran; checks unchanged); total is **99.6 GB** (the combined page said 99.5).
- **Not done / needs the PX13:** IQ3_S speed, that the lookup table really stays off the GPU, real switch times, Jais's real pass rate on the number check, 96 GB both-resident (B3-U5), re-run strength tests (B3-U6). If an old Q2_0 brain folder exists on the PX13, `move_in` refuses ("already in the models folder"): it needs Ali's yes to move the old one to the trash (not built yet).
- **Waiting on Ali:** nothing new.
- **Next step:** the Models screen (#33, `docs/MODELS_SCREEN.md` U1–U5), then item 7 (vendored pypdf/pypdfium2). On the PX13: download the IQ3_S brain, measure the above.
- **Lesson:** Lesson 59 — A stronger brain that fits, and "the big brain thinks, Jais writes".

### 2026-12-06 (16) — A stronger big brain: research + options page; MyASUS path fixed
- **Done:** Ali asked for a stronger model that fits. Research on one independent scale (Artificial Analysis v5.0.2, read 6 Dec): Qwen3.8-Flash-Next 28 is still the strongest open model that fits (Hy4 Flash 24, Ling-3.2-air 23, gpt-oss-120b 4; Kimi K3.1 Pro 47 / DeepSeek V4.1 Flash / Amazon Ergo are 550 GB–2.8 TB). The same Qwen less squeezed is stronger (ISTA-DASLab card, test average: Q2_0 89.1, IQ3_XXS 92.6, IQ3_S 93.3, full 93.1); its second file (28.8 GB lookup table) can stay in normal memory, so the GPU part is 35.9 / 44.6 / 51.9 GB. Options page B1–B4 (B3 Recommended): `mockups/brain_options.html`, https://claude.ai/artifact/Mk2qQKndchDt3muy28VSV2, logged in MOCKUPS.md.
- **Bug found and fixed:** the wizard's MyASUS step said "Customization"; ASUS's own help page (asus.com/support/FAQ/1051790) says Device Settings → General → Power & Performance → Memory Allocated to GPU. Fixed in `i18n.ts` (wiz.step2/3), test added in `tests/wizardText.test.ts`, shot script + Lesson 58 updated, screenshots retaken (shot_wizard OK).
- **Not done:** the engine does not yet keep the lookup table off the GPU (needed for B2–B4; to build after Ali's pick, e.g. `-ot` the per-layer table to CPU, then measure on the PX13). Note: `docs/MODELS.md` top still says "superseded: gpt-oss-120b is the big brain" while the later Team P decision (personal use) picked the Qwen; the page above is the current research.
- **Waiting on Ali:** ~~his pick B1–B4~~ → **picked B3** (will try 96 GB later). Combined page with B3-U1–U6 + T1–T4 (thinking + Arabic in one question; today one model per question, so Egyptian questions go all to Jais): https://claude.ai/artifact/YJuc35mscUELMSrmU1rvY1. Waiting for his OK + T pick.
- **Next step:** if Ali picks: combined mock-up + "What I understood" → OK → change `team_p.json` (pin the new files' sizes + SHA-256), engine flag for the lookup table, tests. Meanwhile: the Models screen (#33), then item 7 (vendored pypdf/pypdfium2).
- **Lesson:** none new (research + a fix inside Lesson 58).

### 2026-12-06 (15) — First-run wizard, built from Ali's OK (W-U1–W-U5)
- **Done:** engine `app/engine/src/hardware.rs` (installed memory, graphics name + GPU memory from the Display adapters registry, free disk; `check` ok/low/unknown with 2 % slack; `need_for` = models still to come + 10 %; `GPU_TARGET_GB = 64` in one place; windows-sys features SystemInformation + Registry; Windows code type-checked in a scratch crate). Desktop `src-tauri/src/wizard.rs` (store `settings/wizard.json` `.tmp`/`.bak`, name trimmed to 60; `order` = Arabic model then big brain; `view`; `run_queue` one after the other, stops at the first failure) + `lib.rs` `WizardDesk`, commands `wizard_view/save/download/pause`. Screen: `wizard.ts` (preview stand-in = mock-up laptop, real list sizes; shown in previews only with `window.__previewWizard`), `wizardText.ts`, `Wizard.tsx` (3 screens, MyASUS guide one step at a time, Check again, sizes + licences, nothing before the tap, Pause/Continue, Start chatting), `App.tsx` shows it until done, Settings card "Open the setup wizard again", EN keys `wiz.*` + `set.wizard*`; `stateChip`/`licenceLine` take only the fields they use. Screenshots `docs/img/wizard_*`, script `scripts/shot_wizard.cjs`.
- **Tests:** engine `tests/hardware.rs` (10,000 HARD 0 wrong, 76.7 % shapes; held-out 7,500: 0; 4 mutations caught); `tests/wizard.rs` (order on the real list, store + broken file, disk line counts only what is left); `models_desk::wizard_queue_one_after_the_other` (order, skip installed, checksum stops the queue, Pause keeps the part); `tests/wizardText.test.ts` (10,000 HARD 0 wrong, 90.8 % shapes; held-out 7,500: 0; 8 mutations caught after 2 generator additions); shot_wizard OK (light/dark, 1280/390).
- **Said openly:** test fixes: my short-name expectations for "Mistral-7B"/"Qwen3-Embedding-4B" broke my own rule; shape keys widened (hardware 28.1 → 76.7 %, wizard 50.4 → 90.8 %). Sizes differ from the mock-up (real list: 20.8 + 62.7 = 83.5 GB; 1 GB = 1024 MB like the Models screen) and the brain's licence is Qwen Community 1.0, shown as is. Clippy's `any()` would pause only the first download: kept a loop.
- **Not done yet:** real readings on the PX13's Windows (does the registry give the Radeon's GPU memory as MyASUS sets it?), the real installer's first run.
- **Waiting on Ali:** nothing.
- **Next step:** the Models screen (#33, `docs/MODELS_SCREEN.md` U1–U5: compare with `ModelsScreen.tsx`/`models.rs`), then item 7 (vendored pypdf/pypdfium2 with LICENSE files, noted in `docs/GITHUB_SEARCH.md`).
- **Lesson:** Lesson 58 — The first-run wizard: check the laptop, then fetch the models.

### 2026-12-06 (14) — Strength tests, built from Ali's OK (S-U1–S-U5)
- **Done:** engine `app/engine/src/strength.rs` (question maker: 5 areas × 5 levels from random parts, exact answers; `grade` by code: "Answer:" line, last-k results counted once, signs, Eastern digits, Arabic answers for the Arabic area) + `scripts/strength_answers.py` (a second calculation of every answer; coding questions really run). Desktop: `src-tauri/src/strength_store.rs` (runner with and without tools, per model; store `.tmp`/`.bak`, last 10 runs; reminder when models/app change; minutes from the last run), `chat.rs` `answer_once` + `quick_answer_with`, `lib.rs` `StrengthDesk` (separate desk: maths + code tools only, own work folder, no internet), commands `strength_view/run/stop`, chat says `busy_test` while a run goes, activity line, backups part "strength". Screen: `strength.ts`, `strengthText.ts` (example = the mock-up; weak list; area/level guess), `StrengthScreen.tsx`, sidebar "Strength tests", EN keys `str.*`; the chat's coral "Ask Claude?" now gets real results (`strengthFor`), never the example. Screenshots `docs/img/strength_*`, script `scripts/shot_strength.cjs`.
- **Bugs found and fixed:** grader: change of mind to a question number; x = y counted once; "7, 6? No, 7"; "is −9" read as 9. Question maker: "0.10 t" rigging added as 1 t (found by the Python check). Guess: Arabic crane questions → Crane work; words inside a document read as the question; a quote mentioned without a document → Documents. Look: buttons pushed right, phone table hid level 5, long model names clipped.
- **Tests:** engine `tests/strength.rs` (grader 10,000 HARD: 0 wrong of 10,000 right + 32,319 wrong, 67.9 % shapes; held-out 7,500: 0; 4 mutations caught) + Python check 2,500 / 0 different; `tests/strength_store.rs` (10,100 answers, tables exact; mutation caught; stop; store/reminder/minutes/broken file); `tests/strengthText.test.ts` 7 (example word for word, colours, weak list 10,000 random tables 0 wrong, guess 250/250 on generator questions (tuned on them: said openly), Ali-style questions). vitest 237 pass (1 skip), tsc clean, cargo all green, clippy clean (engine + desktop); shot_strength, route, claude, corr, activity OK.
- **Said openly:** generator fix (a near miss equal to the other result says nothing wrong); the example numbers are the mock-up's, marked, until a real run.
- **Not done yet:** the first real run on the PX13 (real scores, real minutes).
- **Waiting on Ali:** nothing.
- **Next step:** W (installer + 3-screen wizard W-U1–W-U5; Windows parts need the PX13), then the Models screen (#33), item 7 (vendored pypdf/pypdfium2).
- **Lesson:** Lesson 57 — Strength tests: how strong is the laptop, honestly?

### 2026-12-06 (13) — Which model answers: the router line, built from Ali's OK (R-U1–R-U3)
- **Done:** Rust `chat.rs`: new `ChatEvent::Route {model, job, load_ms, other}` after the load step; `set_model_once` (one question only, `take()`); `models.rs`: `view_for(.., once)` + `brain()`; `chats.rs` SavedTurn `other`; `lib.rs` `chat_send model` (checked against the list). Screen: `routeLine`/`offerBrain` in `chatText.ts` (one shared place), 🔀 line before the answer, "Answer with the big brain instead" (`brainAgain` in `ChatScreen.tsx`), EN keys `route.*`, preview stand-in `previewRoute` (load times 6.1 s / 9.4 s are examples). Screenshots `docs/img/route_*`, script `scripts/shot_route.cjs`.
- **Bugs found and fixed:** "loaded in 0.0 s"; a stand-in model given the expert's title; live vs reopened chat said the load time in different places.
- **Tests:** `tests/routeText.test.ts` (10,000 HARD: 0 wrong, 81.2 % shapes; held-out 9,000 + 2,500: 0; 3 mutations caught: 1,968 / 216 / 1,265 wrong); `models_desk::brain_and_one_question_pick`; `chat_real` checks route + one-question pick (runs with the real engine only: not here); event shape test. vitest 230 pass (1 skip), tsc clean, cargo all green, clippy clean, shot_route OK.
- **Said openly:** one old expectation in `chatText.test.ts` changed by design (the load time moved to the 🔀 line); my first generator expected English digits on Arabic screens (test fixed).
- **Not done yet:** R-U4 (switch ≤ ~10 s) needs the PX13 with real models.
- **Waiting on Ali:** nothing.
- **Next step:** S (strength tests screen + generators; feed results into `suggestClaude` via `AnswerActions strength`), then W, Models screen, item 7.
- **Lesson:** Lesson 56 — Which model answers, and "the big brain instead".

### 2026-12-06 (12) — Ask Claude by copying a prompt, built from Ali's OK (Q-U1–Q-U5)
- **Done:** `app/desktop/src/claudeText.ts` (one shared place: `suggestClaude` Q-U1, `claudePrompt` Q-U3, `mask`/`unmask`/`promptParts` with client names from Memory (clients/companies/people, "Name: …" facts + core without Group/Company/مجموعة), prices (10+ currencies, rate words, Eastern digits, and the same price written bare elsewhere), phones, e-mails; `checkSums` with exact fractions, `sumsLine`). `ChatScreen.tsx`: `AnswerActions` (Copy + ✦ Ask Claude under every answer, coral hint), `ClaudeCard` (hide switch, marked labels, Copy prompt with select fallback, Edit, paste box → names back + sums + Save as a correction via `correction_add`). Preview stand-in for Ali's discount example (`previewDiscount` in `chat.ts`). EN keys `claude.*`; tools check line now says "aren't" for several numbers (`tools.check.*N`). Screenshots `docs/img/claude_*`; `docs/img/corr_*` retaken (now with Copy / Ask Claude).
- **Bugs found and fixed:** sign put on the wrong number in the sum checker; floats let wrong billions pass (now exact fractions); letters by name length not reading order; "للساير" not hidden; negative results; **bare prices leaked in the maths tool line and code's check line** (seen on the screenshot); list comma before a bare price; "isn't" for several numbers.
- **Tests:** `tests/claudeText.test.ts` 13 (hiding 10,000 HARD: 0 wrong, 72.0 % shapes; held-out 5,000: 0; sums 10,000 HARD: 0 wrong, 95.5 % shapes; held-out 5,000: 0; mutations caught: 2,224 and 4,283 wrong); vitest 224 pass (1 skip); tsc clean; `shot_claude.cjs`, `shot_corr.cjs`, tools, maths, code, memory shots OK. Rust unchanged since entry (11) (all green there).
- **Said openly:** generator fixes (float expected sums, bare number also meaning tonnes, a fake `seed % 97` shape part, a coarse hiding shape key); totals worked out by the laptop stay visible (as in the mock-up); a client not in Memory is not hidden. The mock-up's example line said "74 %" while the rule is "below 70 %": the app follows the rule.
- **Not done yet:** the "below 70 %" trigger needs S (strength results); `AnswerActions` gets `strength={null}` until then.
- **Waiting on Ali:** nothing.
- **Next step:** R (router line R-U1–R-U4), then S (feed its results into `suggestClaude`), W, Models screen, item 7.
- **Lesson:** Lesson 55 — "Ask Claude" without sending anything.

### 2026-12-06 (11) — Learning from corrections, built from Ali's OK (L-U1–L-U5)
- **Done:** Ali's "do all 7" → item L first, exactly the OK'd lines on the combined Phase 1 page. Rust: new `src-tauri/src/corrections_store.rs` (store: add/dedupe/secret refusal/edit/on-off/delete → trash/restore, `.tmp` + `.bak`; `relevant` picks ≤ 3 by key words, follow-ups use the question before, a sibling model "LTM 1300" ≠ "LTM 1100" is not given; `verdict` used / contradicts / unclear by code; `recheck` = L-U4 tests). `chat.rs`: corrections given as examples, `check_corrections` (one rewrite on a repeated mistake, `ChatEvent::Corrections`, saved on the turn), `quick_answer` for the re-check. `lib.rs`: commands `corrections_list/correction_add/edit/on/delete/restore/corrections_recheck`, activity line "Correction saved", auto re-check after an update (app version + models changed) in a quiet moment. `backup_store::PARTS` + corrections, assistants, brand (assistants and brand kit were not in the backups before). Screen: `corrections.ts`, `corrText.ts`, `CorrectionsScreen.tsx`, "✎ Correct this" card + 📘 chip in `ChatScreen.tsx`, sidebar "Corrections", EN keys `corr.*`, styles light/dark/phone. Screenshots `docs/img/corr_*`.
- **Bugs found and fixed:** (1) a no-number correction's re-check passed even when the AI repeated the mistake; (2) the sibling model was given (found by the generator); (3) "these 1 questions"; (4) "What happened" had no line for the new event → a test now reads every event Rust records; (5) preview stand-in read "GMK 900 day" as 900 days.
- **Tests:** `tests/corrections_store.rs` 7 (10,000 HARD: 0 wrong, 99.9 % shapes; held-out 2,500 HARD + 2,500 plain: 0 wrong; proven to fail with the sibling rule off); all cargo suites green; clippy `-D warnings` clean; vitest 211 pass (1 skip); tsc clean; `scripts/shot_corr.cjs` OK and older shots (memory, tools, own, maths, activity) still OK.
- **Said openly:** a total made only from the old wrong number (3 × 1,200 = 3,600, without "1,200") is not caught by code; the answer then shows no 📘 chip.
- **Not tested here (needs the PX13):** the real models following corrections, the re-check timing (~40 s a question).
- **Waiting on Ali:** nothing.
- **Next step:** Q (Ask Claude copy-prompt card, Q-U1–U5; Q-U5 "save as a correction" uses `correction_add`), then R, S, W, Models screen, item 7.
- **Lesson:** Lesson 54 — Teaching the app with your corrections.

### 2026-12-06 (10) — Your own files in the chat, built from Ali's OK (DOC-U5, U1–U8)
- **Done:** Ali's picks F1–F5 + R1–R3 (F2 note: any type, whole folders) → combined page → his "U1 U2 U3 U4 U5 U6 U7 U8 OK" → built exactly that. Rust: `src-tauri/src/attach.rs` (chips, folder walk ≤ 200 files / 12 levels, hidden + links + `~$` skipped, recent files in `<data>/recent_files.json`, labels "Folder/sub/name", the AI's note: names only), `own_tool.rs` reworked (given chips per chat; a plain name in Documents/Super App → "Use these?" card via the CodeAsk channel `why:"use_files"`; `refused_code`), `chat.rs`/`chats.rs` (`files` on each saved turn; reset on new/open chat), `lib.rs` (tauri-plugin-dialog =2.9.0 picker, window drag-drop, commands `attach_pick/pending/remove/recent/add_recent`, `chat_send attach`, `chat_open` strips paths). Screen: `attach.ts`, `ownText.ts`, `ChatScreen.tsx` (📎 menu + type table, drop area, chips, recent row, chips on the message, Use-these card, OwnCard R1–R3), EN keys `attach.*`/`own.*`, styles light/dark/phone. Screenshots `docs/img/own_*` (light/dark, 1280/390).
- **Bugs found and fixed:** (1) a drop sent full file paths to the screen (now names only, like the picker); (2) a refusal starting with a path became a fake code; (3) **replace applied pairs one after another**, so "day" broke "Monday" and the answer depended on the AI's pair order → now one pass, longest first, same for Word fill; duplicate old texts refused (seed 502089, unit test `test_pair_order_never_matters`); (4) 📎 menu see-through in dark and too tall on the phone.
- **Tests:** engine generator (wider ranges: 1–30 PDF pages, 1–20 paragraphs, 1–8 headings) 10,000: 0 wrong, 65.8 % shapes; held-out 2,500 (9,500,001+): 0 wrong, 84.0 % shapes; unit sample 2,500: 1 wrong (seed 502,089, bug 3) → 0 after the fix; card-lines generator 10,000: 0 wrong, 79.7 % shapes, held-out 2,500: 0 wrong; D2 re-run 10,000: 0 wrong (548 shapes), held-out 2,500: 0 wrong; `tests/own_tool.rs` 6/6; all cargo suites green; clippy `-D warnings` clean; vitest 204 pass (1 skip); tsc clean; pytest own_files + files + paper 20 pass; `scripts/shot_own.cjs` OK.
- **Said openly:** the generator's shape key was too coarse (27 shapes), refined to the files' real make-up; then the 10,000 had 46.6 % shapes (below the 60 % aim), so the generator's ranges were widened (real variety) — that found bug (3). The read edge case for a fake ".pdf" now expects "listed, can't open yet" because of U3 (any type accepted).
- **Not tested here (needs the PX13):** the Windows file/folder picker and drag-drop from Explorer, Open/Folder on Windows, the LibreOffice download steps.
- **Waiting on Ali:** nothing.
- **Next step:** L (learning from corrections: "Correct this", screen, used chip, tests), then Q, R, S, W, Models screen.
- **Lesson:** Lesson 52 (engine, results updated) and Lesson 53 — Giving the chat your files.

### 2026-12-06 (9) — Word page pictures with LibreOffice, asked first (DOC-U4); your own files engine (DOC-U5)
- **Done (D2, DOC-U4):** `app/sidecar/files/office_pages.py`: LibreOffice draws a COPY of each saved Word file (headless, throw-away profile, 90 s limit) → `pages.check` → page pictures + problems on the card. The page pictures found real bugs, all fixed in `maker.py`: Arabic Word paragraphs sat on the LEFT (since Lesson 42: `jc=right` means "end" on RTL; now no alignment on RTL), small non-bold Arabic title (`szCs`/`bCs`), black table grids (light borders), equal column widths split numbers and later "KWD" → "KW/D" (content widths with wide-letter estimate + padding), A4. `src-tauri/src/office.rs` + commands `office_status/offer/get/cancel`: LibreOffice 26.8.3 (MPL-2.0) offered on the Word file card, downloaded only after Download (size + SHA-256 from LibreOffice's .meta4/.sha256, ≥4× free space, Windows signature must be Valid + The Document Foundation, `msiexec /a` into `<data>/tools/libreoffice`, old copy kept on failure, installer deleted). Card: `OfficeOffer` in `ChatScreen.tsx`, lines in `officeText.ts`, EN keys `office.*`. Screenshots `docs/img/office_*` (light/dark, 1280/390) + real page `docs/img/office_word_page.png`.
- **Done (D3 engine, DOC-U5):** `app/sidecar/files/own_files.py` (read, merge, split, pages, fill, replace; always a new copy; originals' SHA-256 checked; result read back and compared; a wrong copy is deleted; Arabic PDF form values printed by the browser engine because PDF readers draw them backwards), `src-tauri/src/own_tool.rs` (only files Ali gave or files directly in Documents/Super App; no paths, "..", folders or links), shared `file_tool::run_json`. pypdf 6.17.0 (BSD-3) added to requirements. Options page for how Ali gives the file: https://claude.ai/artifact/RqyeYecMNDW3MHsR9ZoNY4 (F1–F5, R1–R3; F5 Recommended).
- **Tests:** first D2 10,000: 10 of 10,000 wrong ("KWD" broken over 2 lines, a real bug, fixed; the 8 shown cases now pass); D2 10,000 + held-out 2,500 and D3 10,000 + held-out 2,500 re-running on the fixed code (results to add); D3 400 cases: 0 wrong, 27 shapes; deliberate breaks caught; tests/office.rs 8/8, tests/own_tool.rs 2/2; all cargo suites green, clippy -D warnings clean; vitest 194 pass (r4Text failed only under full CPU load, passes alone 12/12); tsc clean; pytest test_paper + test_files 16/16, test_design + test_slide_svg 8/8, own_files/office unit tests pass; screenshots OK.
- **Said openly:** my own test mistakes (dead code in the RTL check; a circular status assertion in tests/office.rs) fixed; the first D2 run's "10 false alarms" were a real layout bug (KWD broken), fixed in the maker and run again in full.
- **Not tested here (needs the PX13):** the real LibreOffice download, its Windows signature check, `msiexec /a` unpack; a Word file opened in real Word.
- **Not done:** D3's visible part (attach a file + result card) and registering `own_file` in the chat: waits for Ali's picks. Vendored copies of pypdfium2/pypdf for packaging.
- **Waiting on Ali:** picks on the DOC-U5 options page (F1–F5, R1–R3).
- **Next step:** if Ali picked: build the picked way + result card, register `own_file` in the chat; else continue with L (corrections).
- **Lesson:** Lesson 51 — Word pages as pictures, and LibreOffice only after your yes; Lesson 52 — Your own files.

### 2026-12-06 (8) — Three looks for every deck (DS3/DS3b), DS-M measured, Word/PDF in the same look (DS-W)
- **Done:** DS3/DS3b: before every designed deck Ali sees its first slide in 3 looks (assistant's look first; AI's own colours first if it gave them), Use this / 3 more / Mix (colours of A + style of B), Stop makes nothing. Pictures drawn from the REAL saved pptx (`app/sidecar/files/slide_svg.py`, SVG in `<img>`, text escaped, only PNG/JPEG/GIF inside); file card shows the first 4 real slides. `design.looks_for/apply_look/valid_look`, `maker --looks=`, Rust `FileTool.pick_look` + `ChatEvent::LooksAsk` + `looks_answer` command (answers checked against what was shown), `LooksCard` + `looksText.ts`. Bugs fixed: Arabic decks set every line RTL ("500 t" → "t 500"; now only lines with Arabic), string `parts` crashed the maker (`tidy_slides`), long tables touched the bottom margin (`lay_table`). DS-M: `measure_ds.py` 200 decks same content: average 72.0 → 99.9, lowest 66 → 95, pass 11 → 200/200, cut 200 → 0 (target ≥85 and 0 cut: met). DS-W: `design.paper_look` (header band, heading colour that reads on white, accent rules, total rows on panel colour, fonts, brand name/contact, logo via the shared `design.logo_file`), used by `make_pdf` (pdf_html band/footer, CSP img-src data:) and `make_docx` (styles, shaded band, total rows) when there is no template; card line "… · Nile gold look" (`FileDetail.paper`). DS4b research in `research_notes/DS4b_picture_model.md` (stable-diffusion.cpp MIT; FLUX.2-klein-4B / Z-Image-Turbo / FLUX.1-schnell Apache-2.0; sizes listed; nothing downloaded).
- **Tests:** slide pictures 10,000 (seeds 1–10,000) 0 wrong, 608 shapes; held-out 2,500 (3,000,001+) 0 wrong, 511 shapes. Paper colours 10,000 + held-out 2,500: 0 unreadable. Word designed 2,500: 0 wrong. PDF generator (now 2/3 designed) 10,000: 0 false alarms, 0 not caught, 2,334 shapes; held-out 2,500 (9,000,001+): 0 false alarms, 0 not caught, 1,264 shapes. Python suites 17/17 + test_paper 7/7; cargo 156 pass, 0 fail (10 long runs ignored as before); vitest 190 pass, 1 skip (FULL run); r4Text 10k passes with the CPU free (the earlier failure was CPU load); tsc clean; clippy `-D warnings` clean. Screenshots `docs/img/looks_*`, `pdf_card_*`, `paper_pdf_*` OK.
- **Said openly:** my own checks were wrong 4 times (latin_rtl rule, regex safety check, PDF generator removing brand-name words the AI never wrote, Word test that missed totals/crashed on no band) — fixed in the tests, each deliberate break now caught.
- **Not done:** DS4b speed on the PX13 + ask-before-download card; DS5b vision check (PX13); D2 (DOC-U4 LibreOffice pictures, ask first); D3 (DOC-U5 your own files: change/fill/merge/split as a new copy).
- **To check on the PX13:** a designed Word file opened in real Word (band table, styles, Arabic), PDF printed by Edge.
- **Waiting on Ali:** nothing.
- **Next step:** D2 (DOC-U4): LibreOffice for Word/PowerPoint page pictures, the app asks before the download.
- **Lesson:** Lesson 49 — Three looks before the deck; Lesson 50 — Word and PDF in the same look.

### 2026-12-06 (7) — Assistants + brand kit (DS2, DS2a–c)
- **Done:** Ali said "Do the not built yet"; DS2 is the first part. New `src-tauri/src/assistants_store.rs`: assistants (`<data>/assistants/assistants.json`, trash, written via `.new` + rename) and brand kit (`<data>/brand/brand.json` + logo, PNG/JPEG ≤ 5 MB, old logo kept). Code picker `pick()`: Arabic folding, ال/و/ب/ل prefixes, plural → singular; One / Ask on a tie / None; off assistants never picked; duplicate names refused (`exists`). Chat: `assistant_step` before skills → "Using: … · Change" chip, "Which assistant?" on a tie, the look forced into `FileTool.theme` (the AI's colours removed), answer style added to the AI's notes; tool `save_assistant` → Save card (Save / Change / Not now), logged in What happened with Undo. design.py: brand fonts win. Front end: `AssistantsScreen.tsx` (sidebar "Assistants"), `assistants.ts`, `assistantsText.ts`, chat card/chip/menu; EN only, light/dark, phone. Screenshots `docs/img/assistant*`.
- **Tests:** matcher generator 10,000 (seed 1) 0 wrong, 10,000 (seed 20,001) 0 wrong, held-out 2,500 (seed 9,000,001) 0 wrong, 138/144 shapes (96 %); `assistants_chat` 5/5; all cargo suites green, clippy `-D warnings` clean; vitest 184 pass (1 skip = FULL=1 run); tsc clean; Python test_design incl. BrandKit OK.
- **Bugs found and fixed:** "theses" ≠ "thesis" (singular step; generator also had a "thesiss" bug, fixed openly); nested phrases double-counted; "Quotes"/"quote" not deduped; preview-only money misroute (Rust was right); duplicate names → endless asking; light-mode Change menu text nearly invisible.
- **Not done:** DS3/DS3b three looks (next), DS-M 200 files, DS4b picture model (licence + PX13 measure, ask before download), DS5b vision check (PX13), DS-W Word/PDF design, D2 (DOC-U4), D3 (DOC-U5).
- **Waiting on Ali:** nothing.
- **Next step:** DS3/DS3b: three looks for every deck, the assistant's look first.
- **Lesson:** Lesson 48 — Assistants and the brand kit.

### 2026-12-06 (6) — Designed PowerPoint: design brief, layouts, charts, crane art, design check (DS1/DS1b/DS4/DS5)
- **Done:** Ali's OK on every DS line. New `app/sidecar/files/design.py` (themes nile/steel/blueprint/desert/plain/brand/custom, brief, 8 layouts, native editable charts, Lucide 1.75.0 icons (ISC) + crane SVGs in `files/art/`, logo from the brand folder, RTL mirroring), `fit.py` (text-fit estimate), `design_check.py` (score /100: fit 25, words 15, contrast 15, fonts 10, margins 10, variety 10, visuals 15; pass 85; HARD problems always back to the AI). `maker.py` uses it when there is no template; the template path is unchanged. Rust `file_tool.rs`: `design_failed` retry within the 3 tries, `DesignView` on the card, `--brand=` folder (`<data>/brand`). Card: score line, problems, Design fold with swatches (EN only, light/dark, phone). Tests: Python 11 (incl. 2,500-deck sample), vitest 176, cargo 21 suites, clippy clean. Generator `test_design.py`: 10,000 decks 10 wrong → 0; held-out 2,500 (seeds 4,000,001+) 0 wrong; clean average 99.7, min 85; 308 shapes.
- **Bugs the generator found (fixed in the shared place):** closing slide was the title slide's twin (now has its own accent bar); 41–80 words on a slide passed (now hard over 40). Arabic sums forced left-to-right rendered differently in LibreOffice vs PowerPoint; now plain RTL like Arabic school maths (old code in `archive/rtl_sum_ltr/`).
- **Not done:** DS2 brand kit + Assistants screen/store, chat Save card, "Using:" chip (DS2a–c); DS3 three looks (DS3b); DS4b picture model (find a commercial-safe licence, measure on PX13, ask before download); DS5b vision check (PX13); DS-M 200-file before→after; design for Word/PDF; D2 (DOC-U4), D3 (DOC-U5); L, Q, R/S/W.
- **To check on the PX13:** open a designed Arabic deck in real PowerPoint (sum lines, chart order, table columns right to left, Segoe UI Arabic).
- **Waiting on Ali:** nothing.
- **Next step:** DS2: brand kit (`<data>/brand/brand.json` + logo) and the Assistants store (look + answer style + "used when" words), then the screens from `mockups/design_combined/`.
- **Lesson:** Lesson 47 — Slides with a designer and an art director. Also: a renderer can ignore a direction flag; trust the picture, not the XML.

### 2026-12-06 (5) — Creative design: Ali ticked all DS lines; combined page waiting for his OK
- **Done:** combined page `mockups/design_combined/index.html` → https://claude.ai/artifact/UU99M2uq9myC7qj9f6Pzd2 (localStorage `designc_picks`), with his DS2 note turned into DS2a Assistants screen, DS2b "say it in chat" Save card (Undo in What happened), DS2c auto-pick with a "Using: …" chip. Checked 1280 light / 390 dark, no errors. MOCKUPS logged.
- **Waiting on Ali:** ticks + OK on the combined page.
- **Next step:** on OK build in order DS2 (brand kit + assistants store, shared with memory) → DS1/DS1b → DS4 → DS5 → DS3/DS3b → DS-M; DS4b only after a licence + PX13 measurement. Meanwhile D2 (DOC-U4).
- **Lesson:** a note on one option can mean two ways of doing it; show both on one store instead of guessing.

### 2026-12-06 (4) — Creative design options page (DS1–DS6), waiting on Ali's picks
- **Done:** Ali asked for designs "creative like Gemini, better than Claude" in documents and PowerPoint. Options page `mockups/design_options/index.html` → https://claude.ai/artifact/71uT8w3s9y4NBAUg9o4bsU: DS1 design brief + layout library (DS1b), DS2 brand kit, DS3 three looks to pick (DS3b always), DS4 charts/icons/crane drawings (DS4b AI pictures, download asks first), DS5 design check in code with a score (DS5b model looks at pictures), DS6 all together (Recommended) + DS-M "better than Claude" measured on 200 test files. Real slides and quote page drawn from the Al-Sayer quote (6,350.000 KWD) and fleet facts; per-brand counts are marked sample. Checked at 1280 light and 390 dark (no sideways scroll, no script errors). Logged in MOCKUPS.md. localStorage key `design_picks`.
- **Not done / blocked:** nothing built for DS yet (needs Ali's picks → combined page → OK). D2 (DOC-U4 LibreOffice) and D3 (DOC-U5) still open.
- **Waiting on Ali:** his ticks on the DS page.
- **Next step:** when picks arrive, make the combined page with "What I understood"; meanwhile continue D2 (DOC-U4).
- **Lesson:** count the numbers drawn on a mock-up too (the "before" slide said 71 words; a count gave 86).

### 2026-12-06 (3) — Documents like Claude, part 1: PDFs printed by the browser engine, every page checked (D1)
- **Ali's ticks:** DOC-U1, DOC-U2, DOC-U3, DOC-U4, DOC-U5, PDF-U1, PDF-U2. He did **not** tick PDF-U3 (backup maker), P2a, P2b, PDF-U4 (setting) or OK, so: no P2 backup maker is built; only the ticked lines. (Told him in chat.)
- **Done (D1 = PDF-U1, PDF-U2, DOC-U1–U3):**
  - `app/sidecar/files/pdf_html.py`: spec → escaped HTML (CSP: only the app's fonts), Arabic right to left, number columns lined up, bold cells, optional accent colour; printed by the browser engine (`--browser=`; Edge on Windows via `file_tool::find_browser`, Chromium here). Fonts vendored in `files/fonts/` (IBM Plex 5.3.0, OFL, licences kept).
  - `app/sidecar/files/pages.py`: reads the PDF back (pypdfium2 5.14.0, BSD-3/Apache-2.0): lines rebuilt from letter baselines and full-width boxes, whole words per line both ways, numbers whole and exact, edges, empty pages; page pictures (JPEG data URLs, first 4) for the card.
  - `maker.py`: `pdf_page` + `make_pdf`; old ReportLab maker archived in `archive/reportlab_pdf/`. **Bug fixed:** number formats lost decimals in Word/PDF/PowerPoint tables (`#,##0.000` showed 2 decimals) → fixed in `display`.
  - Rust `file_tool.rs`: `browser`, `fixed`; `FileDetail.pages/pictures/checked/problems/fixed`; page problems go back to the AI (3 tries, output `pages_failed`); AI instructions say Arabic PDFs work. Front end: card shows page pictures, "✓ Page looked at…", "✎ Fixed before showing you…", coral problems; preview + `scripts/shot_pdf.cjs` → `docs/img/pdf_card_*`.
  - Tests: Python 10/10 (`test_files.py`, `test_pdf_pages.py` 2,500 sample); generator 10,000 real PDFs: 0 false alarms / 7,500 clean, 0 missed / 2,500 broken (1,300 word removed, 1,200 tables too wide), 12,028 pages, 311 shape signatures (coarse; below the 60 % aim as a share); fresh held-out 2,500 (seeds 1,700,001+): 0 / 0. Rust all green + clippy clean (3 new file_chat tests). Vitest 171 pass.
  - The generator found 5 real checker bugs (numbers inside numbers; Arabic pieces out of order; words glued across lines "Dec"; gaps after non-joining letters; Arabic touching Latin) and 2 generator bugs (cut text not in the spec's words; a no-wrap line the real page never makes): all fixed and said openly in Lesson 46.
- **Not done / blocked:** DOC-U4 (LibreOffice for Word/PowerPoint pictures; asks before download), DOC-U5 (your own files: change/fill/merge/split), the AI looking at page pictures (needs a model that sees images; PX13), Edge printing tried on the real PX13, vendored copy of pypdfium2 for packaging.
- **Waiting on Ali:** nothing new (L, Q, R, S, W already OK'd).
- **Next step:** D2 = DOC-U4 (LibreOffice: Word/PowerPoint → PDF → same page checks; download asks first), then D3 = DOC-U5, then L.
- **Lesson:** Lesson 46 — Documents like Claude: print, then look at every page.

### 2026-12-06 (2) — A built: "What happened" + backups every morning (A-U1–U5)
- **Done:** Ali ticked every line of the combined page + OK. Group A is built and tested:
  - `src-tauri/src/activity_store.rs`: one JSONL file per local month, kept 12 months; `from_note` = the one place a tool result becomes a log line; the chat also logs model loads and web look-ups.
  - `src-tauri/src/backup_desk.rs`: daily backup at 09:15 local time (`jiff` 1.1.0, MIT/Unlicense) or the first 5-minute check after it; a backup before every screen update (the update is refused if it fails); 14 days + 8 weeks, older deleted; every backup logged.
  - Commands `activity_list`, `backups_list`, `backup_now`, `backup_restore` (`lib.rs`).
  - Front end: `src/activity.ts`, `src/actText.ts`, `src/ActivityScreen.tsx`, sidebar "What happened" (`feat-activity`).
  - Tests: `src-tauri/tests/activity_store.rs` (7, incl. a 120-day timer run and a 2,500-case filter generator, 0 wrong, 84 shapes), `tests/actText.test.ts` (6, incl. a 2,500-case generator, 0 wrong, 43 shapes). `scripts/shot_activity.cjs` → `docs/img/activity_*` (light/dark, 1280/390, all checks OK).
  - Lesson 45; PLAN ticked; MOCKUPS records Ali's OK.
- **Not done / blocked:** not tried on the PX13 yet (real Documents path, a real 09:15). No Windows CI (Ali: "not now").
- **Waiting on Ali:** Arabic in PDF: he picked "P1 and P2". Combined page https://claude.ai/artifact/EAVDG2aC7pmnWz2tjPx2fv (`mockups/pdf_combined/`): P1 main, P2 backup. I mis-described P2 in chat as WeasyPrint (the earlier page's P2 was arabic-reshaper + font), so he must tick P2a (small, recommended) or P2b (WeasyPrint) + OK. He then asked for documents "like Claude": the same page now has DOC-U1–U5 (render every page to a picture and check it, like Claude's own Apache-2.0 document skills; LibreOffice MPL-2.0 for Word/PowerPoint pictures, asks first; editing his own files). Build nothing for PDF before that.
- **Note:** the mock-up said restore sends newer facts "to the trash". In truth restore replaces memory, and today's data is kept in the "before restore" backup; the screen says that.
- **Next step:** task L (corrections store, "Correct this", Corrections screen, "📘 Used 1 of your corrections" chip, a test per correction, in backups), then Q, R, S, W.
- **Lesson:** Lesson 45 — "What happened" and backups every morning.

### 2026-12-06 — Phase 1 picks combined (waiting for Ali's OK)
- **Done:** Ali picked A4, W4, Q4, L4, S4 and R4 (all Recommended). The combined page with "What I understood" lines (A-U1–5, W-U1–5, Q-U1–5, L-U1–5, S-U1–5, R-U1–4 + OK) is published: https://claude.ai/artifact/WPGjioi34USVzLCW4faNQc (`mockups/phase1_combined.html`). It was checked at 1280 light and 390 dark, with no errors and no sideways scroll. Logged in MOCKUPS.md.
- **Not done / blocked:** nothing for these screens is built until Ali's OK. The backup engine is already built and tested (previous entry).
- **Waiting on Ali:**
  - OK on the combined page (A-U5's 12 months is my suggestion);
  - Arabic PDF (P1 recommended);
  - one hand-started Windows CI run (he said no Windows runs until he says so).
- **Next step:** after his OK, build in this order:
  1. activity-log store + "What happened" screen + Backups card, with the daily timer (A);
  2. corrections store + "Correct this" + Corrections screen + test per correction (L);
  3. the Ask Claude prompt card (Q);
  4. the router switch line (R);
  5. the strength-test runner + screen (S);
  6. the wizard (W).
  A, L and Q can be fully tested here; R, S and W need the PX13 for the real numbers.
- **Lesson:** none, no code changed.

### 2026-12-05 (night, 6) — Memory screen + asks (M-U1–U5), backup engine, Phase 1 options page
- **Done:**
  - Files work (previous entry) committed after the full Rust run: all green, clippy clean (`5947f2a`). Python `__pycache__` was committed by mistake and removed; it is now in `.gitignore` (`11bcfea`).
  - M-U2: a fact with a number + currency asks first ("A price: remember it?" Remember / No) through the shared ask channel (`CodeAsk.why = "price"`, new `CodeAsk.facts`). Secrets, repeats and bad groups never ask. `ToolBox::exec_asking` in `tool_box.rs`; chat routing in `chat.rs`.
  - M-U4: new tool `forget`. Code finds the facts, Ali sees the list ("Forget these 2 facts about Al-Sayer?" Forget them / Keep). Only "Forget them" moves them to the trash; Undo on the line (`ToolNote.forgot`). An empty forget is refused.
  - M-U3: Memory screen in the sidebar (`src/MemoryScreen.tsx`, `src/memory.ts`, `src/memText.ts`): groups, search, + Add, Edit, Delete → trash with Undo, Trash with Put back, Empty the trash asks. Commands `memory_list/add/edit/delete/restore/empty_trash` (`MemError::code`, new `MemError::Same`, `MemoryStore::view`). New i18n keys use `facts.*` (`mem.*` was already model memory).
  - Tests: `tests/memory_chat.rs` (6). Its generator ran 2,500 remember calls through the chat per run; also 10,000 (0 wrong, 376 shapes) and held-out 2,500 from 900001 (0 wrong, 331 shapes). `tests/memText.test.ts` covers Ali's examples plus a 2,500-case generator (0 wrong). The first shape count (60) only counted 5 flags, so the HARD features were added to it (said openly). Screens: `docs/img/memory_*`.
  - Backups engine `src-tauri/src/backup_store.rs` + `tests/backup_store.rs` (4):
    - backs up Ali's data only (chats, settings, memory, skills, Templates; never models, cache or logs);
    - never overwrites a backup; a SHA-256 manifest is checked before any restore;
    - a restore backs up *now* first and can be undone;
    - `../` entries are refused;
    - `prune` keeps 14 daily + 8 weekly.
    It is not wired to a screen or a timer yet: that waits for Ali's pick A1–A4.
  - Found by the full run: `tests/tools_chat.rs` hung for 17 min. It remembers prices, which now wait for Ali's tap, and its helper never answered. The helper now answers "Remember" (the No / no-ask cases live in `memory_chat.rs`). In the app, Stop ends such a wait. Lesson: when a tool starts asking, every test helper that drives the chat must answer `CodeAsk`.
  - Options page for the Phase 1 screens without a mock-up (English only): https://claude.ai/artifact/WWnf7HuSRkmaGvgA4cx87X (`mockups/phase1_options.html`). Groups: A log + backups, W wizard, Q Ask Claude copy-prompt, L corrections, S strength tests, R router line. Recommended: A4 W4 Q4 L4 S4 R4.
- **Not done / blocked:** Memory, Files and Code are not yet run on the PX13 with the real model. Models screen finish, router and strength tests need the PX13. Arabic PDF waits for Ali.
- **Waiting on Ali:**
  - his picks on the Phase 1 options page;
  - Arabic PDF (P1 recommended);
  - OK for one hand-started Windows CI run.
- **Next step:** if Ali has picked, build his picks (combined mock-up + "What I understood" first). If not, invisible Phase 1 work: the activity-log store (events from tools, files, memory, backups) and a daily backup timer behind a setting that stays off until the pick.
- **Lesson:** Lesson 43 — Memory you control.

### 2026-12-05 (night, 5) — Files like Claude (F-AI + F-U1–U4)
- **Done:**
  - Maths held-out run (from the previous entry): 16,000 new cases, 0 wrong, every step ✓.
  - `app/sidecar/files/formulas.py`: our own Excel formula checker (exact fractions, Excel rules: −2^2 = 4, ROUND half away from zero, text in ranges skipped, "10%" / "1,200" read like Excel, Arabic sheet names, #CIRCULAR!, unknown functions = "not checked").
  - `app/sidecar/files/maker.py`: spec → xlsx / docx / pptx / pdf (openpyxl, python-docx, python-pptx, reportlab), RTL, templates (plain name in Documents/Super App/Templates only), safe file names, money lines. Tests `test_files.py`: Ali's quote (total 9,834.23), Excel rules, safe names/templates, RTL, money safety net; generator 2,500 per run; 10,000 + 2,000 real files, held-out 5,000 + 1,000: 0 wrong. Bugs found by it: "10%" text refused, Arabic sheet names refused (both fixed in formulas.py).
  - App: `src-tauri/src/file_tool.rs` (`make_file`, 3 tries for failed formulas, money ask before saving via the code-ask channel with `CodeAsk.money`, `save_unique`, `open_saved` only inside Documents/Super App, command `file_open`). `ToolNote.file` (boxed). Tests `tests/file_chat.rs` (6): money first then save, "(2)", wrong total in the AI's words rewritten, Edit = nothing saved, failed formulas back to the AI then stop, Arabic Word ok / Arabic PDF says why, Open refuses outside, templates listed. Bug found: a 4th call after the last saved try made another file (fixed).
  - Screen: `src/filesText.ts`, FileCard (XLSX/DOCX icons, "5 formulas · ✓ all checked", Open / Folder), money card ("Money document → check the numbers first", Looks right, make it / Edit). Bug found: "Checked by code: all 0 numbers" for answers with no numbers (fixed in `toolCheckLine`, test added). Front end 151 passed; screenshots `docs/img/files_*` (English, light/dark, phone). `shot_tools.cjs` updated to the maths card.
- **Not done / blocked:** Arabic in PDF (installing arabic-reshaper was blocked: installs need Ali's OK); Open / Folder never run on Windows; Python + these libraries not yet packed for Windows.
- **Waiting on Ali:** Arabic PDF choice: P1 print through the app's own browser engine (recommended: no new library, full Arabic), P2 install arabic-reshaper (MIT) + bundle the Plex Arabic font (OFL), P3 Word only for Arabic.
- **Next step:** task 17 M-U1–U5 (Memory screen as on the approved page `mockups/five_tools_combined.html` M4 + memList; prices ask first; "forget everything about X"), then the Phase 1 list (new screens without a mock-up get one first).
- **Lesson:** Lesson 42 — Files like Claude.

### 2026-12-05 (night, 4) — Maths lines X-U1–U4: steps, Edit, maths panel, approximate in coral
- **Done:**
  - `solver.py`: teacher steps `{say, math, ok}` for every operation, each with its own check by code (expand back, put back, remainder 0, differentiate back, second method, printed maths reads back). Steps never hide an answer. `real_count` + `complex_count` for approximate answers.
  - Tests (`test_solver.py`): every generated case must have steps all ✓; 5 mutation tests (a wrong factor, answer, derivative, area or determinant loses its ✓); Ali's examples. 10,000 run: 53,333 cases, 0 wrong, 0 steps not ✓ (it found one real bug: the "each factor = 0" check couldn't confirm a degree-4 factor, so it now uses the exact remainder check). Held-out seeds (from 90417, 16,000 cases): still running at this commit; result added in the next commit.
  - App: `ToolNote.maths` (`MathsDetail`, boxed) + `maths_detail()` (one shared place) + command `maths_run` (the panel solves with the helper, no AI). Screen: `src/mathsText.ts` (every line), `MathsResult` card (I understood + Edit, ✓ checked (how), Show steps (n), Open in maths panel), `MathsPanel` (ops ∫ d/dx lim det…, √ ^ π ∞, Solve, "Ask the AI about this" fills the box), 🧮 button by Send. Preview uses REAL helper results (`src/mathsPreview.ts`).
  - Tests: `tests/mathsText.test.ts` (Ali's examples, every step word has its sentence, 2,500 panel cases half HARD, 0 wrong, 121 shapes; found a real bug: a `[[1, 2], [3, 4]]` matrix was refused). `tools_chat.rs` checks steps + counts reach the chat. Front end 144 passed, all desktop tests + clippy green. Screens `docs/img/maths_*` (English, light/dark, phone).
- **Not done / blocked:** same as before (Windows box run, Python packing, real-model rates on the PX13).
- **Waiting on Ali:** nothing new.
- **Next step:** task 16 F-AI + F-U1–U4 (files). Plan: tool `make_file` (AI writes a spec: docx/xlsx/pptx/pdf, RTL, tables, Excel formulas) → Python sidecar builds it with openpyxl / python-docx / python-pptx (MIT) / reportlab (BSD); our own formula evaluator recalculates (F-U2 "14 formulas ✓"); money documents show code numbers first (F-U3); save via `save_unique` (F-U4); file card Open / Folder. Avoid fpdf2 and python-bidi (LGPL). Arabic PDF shaping needs a decision (arabic-reshaper MIT + our own simple bidi, or the WebView's print-to-PDF).
- **Lesson:** Lesson 41 — Maths you can check.

### 2026-12-05 (night, 3) — Locked code box (C-AI + C-U1–U4 + K-U5) and hold-until-checked
- **Done:**
  - Hold the answer until it is checked (Ali: "Yes"): text after a tool call is held, "Checking…" shows, a wrong number is never shown; the AI rewrites the whole answer if code finds a mismatch (commit bf1b0dc).
  - New crate `app/codebox` (fresh run folder, read-only copies in `in/`, writes only in `out/`, 10 s / 1 GB / 64 KB). Walls: Windows AppContainer + Job Object (`src/windows.rs`), Linux bubblewrap, plus `app/sidecar/codebox/runner.py` (audit hook). Tests: every escape refused, OS wall holds alone, 2,500 per run, 10,000 + held-out: 0 failures (seeds 12, 88001).
  - `run_code` tool in the chat (`src-tauri/src/code_tool.rs`): asks every time for internet or saving (Allow once / No), saved files never replace ("(2)"), only files Ali named, 3 tries then stop, skill scripts run only in the box. Screen: "Ran code in the locked box" + "Show code + output", ask card. Tests `tests/code_chat.rs` (7), all desktop tests + clippy green, front end 130 passed. Screens `docs/img/code_*` (English, light/dark, desktop/phone).
- **Not done / blocked:** the Windows wall is compiled (`cargo check --target x86_64-pc-windows-msvc`) but never RUN on Windows: needs the PX13 or one hand-started Windows CI run (Ali's OK; Actions minutes low). Python is not yet packed with the Windows installer (the box needs `python` on PATH or SUPERAPP_PYTHON). Real-model tool-call rates not measured (PX13).
- **Waiting on Ali:** OK to run the Windows CI once by hand; real test on the PX13.
- **Next step:** task 15 X-U1–U4 (maths lines: "I understood", ✓ checked + Show steps, maths panel, approximate in coral), then F-AI files, M-U lines, Phase 1 list (8 = copy-prompt card).
- **Lesson:** Lesson 40 — The locked code box.

### 2026-12-05 (late night, 2) — English interface first (Ali's rule)
- **Done:** Ali: "English interface only, the Arabic later, but save the already made pages". `i18n.ts`: `EN` required, `AR` optional per line (falls back to English), `arabicLater()` lists lines waiting for Arabic (0 today). All 607 Arabic lines kept; `tests/i18n.test.ts` now checks none is lost (≥ 607), placeholders match, Arabic is Arabic, missing Arabic shows English. Rule written in `CLAUDE.md` ("Every change, everywhere"). Front end 124 passed.
- **Not done / blocked:** nothing new.
- **Waiting on Ali:** what to build next (options given in chat: C-AI code box, F-AI files, Models screen finish, Memory screen, Word/Excel/PDF).
- **Next step:** build what Ali picks, English lines only.
- **Lesson:** none (a rule change; no new feature).


### 2026-12-05 (late night) — The AI calls its own tools (AI1 + X-AI maths + M-AI memory): built
- **Done:**
  - Tool loop like Claude: `app/engine/src/agent.rs` (+ `stream.rs` reads streamed `tool_calls`; text `<tool_call>` fallback hidden while streaming). Tests `engine/tests/agent.rs` (20k tag-filter, loop 2,500 + 10,000 + held-out, 3/3 mutations).
  - Tools: `src-tauri/src/tool_box.rs` (`maths` → SymPy helper process, `remember`, `recall`; number check `unknown_numbers`, `check_message`, `fix_of`). `chat.rs` `answer_with_tools`: loop → code checks numbers → one correction round (✎). Events `tool` / `tool_check`, saved in chats. `lib.rs`: tools wired at start + `memory_undo`.
  - Screen: `src/toolsText.ts` (🧮/🧠/🔎 lines, check line, EN/AR), ChatScreen `ToolLine` with Undo, preview examples, `scripts/shot_tools.cjs`.
  - Bugs fixed: full memory (5,000) was reported as "disk"; preview money trigger grabbed "افتكر … دينار"; phone split "x = 10" across lines.
  - Tests: `tests/tools_chat.rs` (real helper + real memory; generators 45,000/45,000), `tests/toolsText.test.ts` (22,500). Rust all green, clippy 0, front end 122 passed, screenshots EN/AR light/dark 1280/390 OK. 2/2 mutations caught. Lesson 39.
- **Not done / blocked:**
  - Real models' tool-call rate and speed (PX13). Whether llama-server router mode has `--jinja` (needed for native tool calls; the text fallback works without it) — check on the PX13.
  - ✎ arrives after streaming (the wrong number is visible for a moment). Holding the answer back until checked would slow the first word; ask Ali if he wants that.
  - The maths helper starts a fresh Python per question (sympy import each time): measure; packing Python for Windows.
  - C-AI (code box exactly like Claude) and F-AI (files): need the locked Windows code box.
- **Waiting on Ali:** the unticked U-lines (C-U1–4, X-U1–4, F-U1–4, M-U1–5 — so no Memory screen yet). Whether ✎-after-streaming is OK.
- **Next step:** C-AI: the locked code box (Windows sandbox) as a `run_code` tool in the same loop; then F-AI.
- **Lesson:** Lesson 39 — The AI calls its own tools, like Claude.


### 2026-12-05 (night) — Ali's picks AI1 + skills exactly like Claude: built
- **Done:**
  - AI1 written into `CLAUDE.md` + `docs/PRINCIPLES.md` (the AI does the work, code checks exact things).
  - Skills like Claude (K-AI, K-U1–U5; Lesson 38):
    - `src-tauri/src/skills_store.rs`: safe .zip/SKILL.md import, on/off, trash, export .zip, built-in `skills/skill-creator/SKILL.md`;
    - `engine/src/skills.rs`: pick_messages, parse_pick, files_messages, parse_files, skill_note, created_in;
    - `chat.rs` `skill_step`: model picks by description, code checks, SKILL.md only then, files only if named, scripts never run; events `skill` / `skill_made`, saved in chats;
    - Tauri commands `skills_*`;
    - `SkillsScreen.tsx` + "Skills" in the side list;
    - chat 📖/📄/⏳ lines + "Save to my skills" card (the ```skill block is hidden from the answer and shown left-to-right in the card).
  - Fixed an older layout bug: narrow windows scrolled sideways on every screen (`styles.css` media rule).
  - Tests:
    - Rust all green; clippy 0.
    - Store generator 22,500/22,500; reply checker 22,500/22,500; 4 pretend-engine chat tests.
    - Front end 115 passed; `npm run build` OK.
    - `scripts/shot_skills.cjs`: EN/AR, light/dark, 1280/390, all checks OK.
- **Not done / blocked:**
  - The real models' skill-pick rate (needs the PX13 with real models; the log line `skill <name> pick_ms:` measures it).
  - Skill scripts wait for the code box (C).
  - The pick adds one short model call per message while any skill is on (skill-creator is on by default): measure `pick_ms` on the PX13.
- **Waiting on Ali:**
  - He ticked only the AI lines for C/X/F/M, not their U-lines and not OK. Ask whether the AI lines replace the U-lines, or whether he wants all of them.
  - C-AI note: "I want it exactly like Claude".
- **Next step:** after his answer, build memory (M-AI + his M lines), then maths in the chat (X-AI: the model calls the solver as a tool), the code box like Claude (C-AI), and files (F-AI).
- **Lesson:** the generator found a real bug (two removes in the same millisecond) that a hand test missed; and a slow test (71 s) was made fast (4.8 s) by fixing the test's own O(n²) checking, not by testing less.

### 2026-12-05 (end, 2) — Ali: "I want the AI to do most things, not everything is code"
- **Done:** added section 0 "Who does the work" to the combined page (`mockups/five_tools_combined.html`, same link https://claude.ai/artifact/XWvrewPkDc6qaaWeLYu4i9): AI1 Recommended (the AI understands, plans, picks tools/skills and writes answers and files; code only checks numbers, dates, money and file safety, and the AI fixes mismatches), AI2 (AI does everything, numbers unchecked), AI3 (keep code-first). One AI-role line per group: C-AI, X-AI, F-AI, M-AI, K-AI. 30 lines to check. Checked in a browser: EN/AR, light/dark, 1280 and 390 px, no overflow, no console errors, picks copy.
- **Not done:** nothing built from this yet; it changes CLAUDE.md's "Code decides exact things, the model decides fuzzy things", so that rule is updated only after Ali picks.
- **Waiting on Ali:** tick AI1/AI2/AI3 and the group lines, then OK.
- **Next step:** after his OK, update CLAUDE.md/PRINCIPLES to his pick, then build: memory (M + M-AI), skills like Claude (K + K-AI: the model picks by description), maths in the chat (X + X-AI: the model calls the solver as a tool), code box (C), files (F).
- **Lesson:** a new wish that conflicts with a written rule goes on the options page first, with the honest risk shown in the mock-up.

### 2026-12-05 (end) — Ali's five-tools picks → combined page
- **Done:** Ali picked C4, X4, F4, M4, K4 (note only: "I want exactly like Claude"). Combined page with 22 "What I understood" lines + OK: https://claude.ai/artifact/XWvrewPkDc6qaaWeLYu4i9 (`mockups/five_tools_combined.html`, MOCKUPS.md). K4's box was not ticked, so skills are planned "like Claude" (K-U1–U5), not K4's chip.
- **Not done / blocked:** nothing built for these screens until his OK. Code runner box and file tools still not started (see the entry below).
- **Waiting on Ali:** tick the lines + OK on the combined page; earlier items.
- **Next step:** on OK, build in this order: memory screens (M-U1–U5; store ready), skills like Claude (K-U1–U5; engine ready, add progressive loading + upload + creator), maths in the chat (X-U1–U4; solver ready), then the Windows code box (C-U1–U4) and files (F-U1–U4).
- **Lesson:** none, no code changed.

### 2026-12-05 (late night) — Ali: "Do these 6 choices": bank line built; options page for 5; skills, memory and maths engines built
- **Done:**
  - Work branch `ccr-1f9ea950-txv7fj` now continues from `claude/determined-fermi-a2pehf` (the newest work).
  - **Bank buy/sell line** (U1, already OK'd): `money_turn.rs` `bank_quote` / `bank_line` / `find_bank` (Egyptian bank sites only, buy ≤ sell, both within 3 % of today's rate, codes only sent), 🏦 line on the money card (EN/AR), screenshots refreshed. 40k generated + 4/4 mutations. Lesson 34. Commit ac37203.
  - **Options page** for the other five (C code runner, X maths, F files, M memory, K skills; 4 options each): https://claude.ai/artifact/PhPPMYJkbFSEwpuVxfhrzk (`mockups/five_tools_options.html`, MOCKUPS.md).
  - **Skills engine** `app/engine/src/skills.rs`: Claude-format SKILL.md reading (strict), `has_scripts`, word pick (sure only when clear; off-topic 0). 45k reads, 5/5 mutations. Lesson 35.
  - **Memory store** `src-tauri/src/memory_store.rs`: safe writes + .bak, trash/undo, Arabic search, secrets refused, `is_price`. 22k action sequences vs a model, 5/5 mutations. Lesson 36.
  - **Maths solver** `app/sidecar/maths/solver.py` (+ `requirements.txt`, SymPy 1.14.0): exact + checked, safe reader, 10 s limit. 30k + 20k fuzz, 4/4 mutations. Lesson 37.
- **Not done / blocked:**
  - **Code runner:** not started. Its locked box (no internet, read-only file copies, time/memory limits) must be built with Windows' own tools (AppContainer / job objects) and proven on Windows; a Linux-only box would give false confidence. Needs Ali's C pick, then a Windows test run (his OK for CI minutes).
  - **Word/Excel/PDF/PowerPoint:** not started (needs the F pick; plan: python-docx / XlsxWriter / python-pptx / WeasyPrint in the sidecar, formulas re-checked after writing).
  - Screens for skills, memory and maths wait for Ali's picks. The maths helper is not wired to the chat, and Python is not yet packed for Windows.
  - Bank pages couldn't be opened from the build server; the reader follows the usual "Buy … Sell …" / "شراء … بيع …" wording. Try it on the PX13.
- **Waiting on Ali:** picks on the five-tools page; earlier items (signing key "saved", PX13 tests, Windows runs).
- **Next step:** read Ali's picks → combined page → build screens (memory and skills first, their engines are ready). Then the code runner safety design on Windows, and the file tools.
- **Lesson:** Lessons 34, 35, 36, 37. Also learned: commit messages must not carry a model name (CLAUDE.md); a commit with one was blocked.

### 2026-12-05 (night) — Hijri dates in the chat built after Ali's OK (U1–U7)
- **Done:**
  - Engine: `tools/src/hijri.rs` `Fixes::set_deduced` / `align` / `check` (a fix moves the neighbour months it forces, never one Ali set; "Use Egypt's date" handles day 30 of a 29-day month). `hijri_quick.rs`: two Hijri dates in a row no longer share a year; `month_year` + `quick.rs` read "working days in March 2027" / "في يونيه سنة 2033".
  - Desktop: `src-tauri/src/date_turn.rs` (web check: today's date named, one date within a day, two sites agree, none against; laptop fallback with the reason; card; Settings store; `today_mine`), commands `dates_view/set_calc/set_line/set_fix/plan_fix/use_egypt`.
  - Screen: `src/dateText.ts` (all wording), `DateBox` in `ChatScreen.tsx`, Settings → Dates in `SettingsScreen.tsx`, i18n EN/AR, styles, preview with the real engine's numbers. Screenshots `docs/img/dates_*` (EN/AR, light/dark) via `scripts/shot_dates.cjs`.
  - Tests, all green: tools + desktop Rust suites; generators main 10k + held-out 10k + 2.5k sample: fixes, questions, web pages (all 100 %); front end 104 tests incl. a 10k + 10k card-text generator; mutations 5/5 (fixes), 5/5 (card text), reader pass caught. Clippy clean. Lesson 33; TOOLS.md, PLAN.md, MOCKUPS.md updated.
  - Commits 3f5be46 (engine/chat), a layout restore, and this one.
- **Not done / blocked:** nothing for Hijri. The real web check runs only on the laptop with internet (tested here with fake pages).
- **Waiting on Ali:** save `SCREENS_SIGNING_KEY` in GitHub → Settings → Secrets and variables → Actions, then say "saved"; earlier items (PX13 tests, bank buy/sell line, $0 budget).
- **Next step:** after "saved": put scratchpad `k/pub.hex` into `app/desktop/src-tauri/tester_public_key.txt` (if the scratchpad is lost, make a new pair and send Ali the new private key), run the tester tests, commit, delete the scratchpad key folder. Then the code runner (PLAN).
- **Lesson:** Lesson 33 — Hijri dates in the chat: Egypt's date from the web, the laptop as backup. Also learned: don't run `cargo fmt` on a whole crate here (the code isn't rustfmt-styled; it re-wrapped 24 untouched files, put back in a separate commit).

### 2026-12-05 (late) — Hijri dates + Egypt holidays engine; signing key made
- **Done:**
  - `app/tools/src/hijri.rs`: Hijri ↔ Gregorian (Umm al-Qura + tabular, `icu_calendar` =2.4.0, Unicode-3.0), reading typed Hijri dates (AR/EN, many spellings), `egypt_holidays(year)` with Sham el-Nessim and moon days marked expected. `dates::digits_to_ascii` is now shared.
  - Tests `tools/tests/hijri_generators.rs`: 10k + 10k held-out (ignored, run with `--ignored`) + 2.5k every run, 100 %; 10 reading bugs found and fixed; 9/10 mutations caught (survivor explained in docs/TOOLS.md).
  - Options page H1–H6 published: https://claude.ai/artifact/EKx1zJp9r6JUXi9LonKJqC (logged in MOCKUPS.md). Lesson 32.
  - Signing key for T1 screens made (Ed25519). Private key sent to Ali as a file only; NOT committed. GitHub refused to let this server save the secret (403).
- **Not done / blocked:** Hijri in the chat (waits for Ali's pick). The public key is not yet in `app/desktop/src-tauri/tester_public_key.txt`.
- **Waiting on Ali:** save `SCREENS_SIGNING_KEY` in GitHub → Settings → Secrets and variables → Actions, then say "saved"; Ali picked H1 (internet first, offline backup), H2–H5 → OK on the combined page https://claude.ai/artifact/Bw8kAxmCztJgaqBVpotLQX; earlier items (PX13 tests, bank buy/sell line, $0 budget).
- **Next step:** after "saved": put the public key hex (scratchpad `k/pub.hex`; if lost, make a new pair and send Ali the new private key) into `tester_public_key.txt`, run the tester tests, commit, delete the scratchpad key. After Ali's Hijri pick: combined mock-up → build in `quick.rs` + chat. Then the code runner.
- **Lesson:** Lesson 32 — Hijri dates and Egypt's holidays by code.

### 2026-12-05 (evening) — money in the chat built after Ali's OK
- **Done:**
  - Ali's OK on the money page: OK, U1, U2, U5, U6; U3 "yes if it's sure it can do the maths" (maths by code); U4 note "Google gives euro → SAR" (direct rate first). Logged in MOCKUPS.md.
  - Plan step (`engine/src/research.rs`): `money: Option<MoneyRead>` (amount_text, amount, read, sure), with prompt rules. Generator updated: 10k + held-out + 2.5k pass, variety OK.
  - `tools/src/money.rs`: reading checks (`readings`, `check_read`, `check_currency`, `FAMILIES`), `plain_number`, `near`, `positive`, `div`; 10 more currencies.
  - New `src-tauri/src/money_turn.rs`:
    - reads and checks; asks with buttons when unsure; Ali's Change button wins;
    - fetches the rate from er-api: direct → opposite → via USD;
    - ✓✓ from a second site within 0.5 %;
    - the card; offline → saved rate "may be old", else "won't guess".
  - Wired into `chat.rs` (Money / MoneyAsk events, saved in `chats.rs`, `money` option on `chat_send`).
  - Screen (`chat.ts`, `chatText.ts`, `ChatScreen.tsx`, i18n EN/AR + 19 currency names, `styles.css`): Money card and ask box. Preview example = Ali's "1.500 يورو".
  - Tests:
    - `tests/money_turn.rs`: 8 exact tests, a whole-turn test, and 40k generated (normal, HARD, held-out) at 100 % vs an independent reference, variety 99 %; 9/9 mutations caught.
    - `tools/tests/money_reading.rs`: 30k at 100 %.
    - Front end: 92/92 (`tests/moneyText.test.ts`, 20k generated cards, 4/4 mutations).
    - All Rust suites green; clippy clean.
    - Screenshots: `scripts/shot_money.cjs` → `docs/img/money_*` (EN/AR, light/dark).
  - Bugs found by tests:
    - rates with 3 decimals ("7.245", "0.709") were refused;
    - a zero amount could be converted;
    - Arabic changed Ali's "1.500" into "١٫٥٠٠".
- **Not done / blocked:**
  - The bank buy/sell line (U1 mock-up) is not built.
  - The real model's pass rate: the tiny test models wrote no readable plan (0 % read by the model, 0 % wrong, 100 % safe), so it must be measured on the PX13 with the real Brain:
    `SUPERAPP_MONEY_N=200 cargo test --test chat_real real_money -- --ignored --nocapture`.
  - The full chat_real suite was not re-run (only the new measurement).
- **Waiting on Ali:** signing key "OK key"; is the $0 budget set?; Windows runs (later); on the PX13: try "قطعة الغيار بـ 1.500 يورو، يعني كام جنيه؟" and Deep → Save as PDF.
- **Next step:** if Ali wants it, a bank buy/sell line (needs a mock-up first); else the Hijri dates options page.
- **Lesson:** "Lesson 31" in docs/LESSONS.md.

### 2026-12-05 (afternoon) — money picks → combined page
- **Done:** Ali's money picks: M2 (note: rate by web search, not by code), M5, M6 (note only: an AI model should understand, like Claude/ChatGPT). Combined page U1–U7 + OK: https://claude.ai/artifact/YUgHK8StyxHGTAY8VGzm15 (`mockups/money_combined.html`, MOCKUPS.md). U3 recommends keeping only × ÷ in code (CLAUDE.md rule); Ali decides.
- **Not done:** nothing built for money screens until his OK.
- **Waiting on Ali:** OK on the money page (esp. U3), signing key "OK key", $0 budget set?, Windows runs later.
- **Next step:** on OK: route money questions through the plan step (model reads amount/from/to + what it understood), code checks the amount is in Ali's words, rate via the existing "rate" search (≥2 sites, bank buy/sell), `money.rs` computes; generator for the model's reading with pass rate per model.
- **Lesson:** none, no code changed.

### 2026-12-05 (day) — R4 screens built (U1–U11) after Ali's "ok"
- **Done:**
  - Ali answered: 1 "ok" (R4 page) · 2 "what is that" (signing key: explained in the chat, asked again) · 3 "0" ($0 Actions budget: steps given; he sets it in GitHub billing) · 4 Windows runs "I will tell u later" (none run).
  - Screens (`ChatScreen.tsx`, `chatText.ts`, `chat.ts`, i18n EN/AR, `styles.css`): U2 plan card before every Deep search (tick/edit/add ≤ 6, Start; private 🔒 card still first); U1 report card + stats + "Save as PDF" (print CSS, only this report); U3 ✓✓/✓ + key; U4 kind + page date / "date unknown" + "old"; U5 reliability tag + "Why?"; U7/U10/U11 "⚠ Check these" warnings; U9 "[3] is a copy of [2]".
  - Backend: `crosscheck::copies`; Checked event + saved chat carry `copies`; saved web keeps `depth` (reopened report stays a report); `WebChoice::lines` cap 4 → 6 (`MAX_LINES`), Ali's lines not truncated by depth.
  - Fixes found by tests: 5th plan line was cut (real-engine test); "1 rounds"/"١ جولات" → plural forms (screenshot check); tiny model called "rate" a private name → `public_name` knows everyday words (real web test 8/8, was ~1 in 5 failing).
  - Tests: front end 82/82 (new `tests/r4Text.test.ts`: 12 exact + 30k generated incl. HARD + held-out, 100 %, variety 100 %, 7/7 mutations); engine + desktop all green, clippy clean; public names 30k + held-out 100 %, mutation caught. Screenshots: `scripts/shot_r4.cjs` → `docs/img/r4_*` (EN/AR, light/dark), old shots refreshed.
- **Not done / blocked:** "Save as PDF" not tested on Windows (needs the PX13). Full chat_real suite: last full run 7/8 before the "rate" fix; the fixed test then 8/8 alone.
- **Waiting on Ali:** signing key OK (explained again); confirm $0 budget is set; Windows runs ("later"); money picks M1–M6.
- **Next step:** on the PX13: try Deep → plan card → report → Save as PDF. Else Hijri dates options page.
- **Lesson:** "Lesson 30" in docs/LESSONS.md.

### 2026-12-05 (after midnight) — no-laptop steps: plan-step bug fixed, money tool built, money options page
- **Done:**
  - Ali: "when you finish, continue with the next steps that don't need my laptop".
  - Root cause of the real-engine flake: the planning model listed "ليبهير" / "LTM 1100" as private names → the search stopped to ask. `research::public_name` drops makers/models (Latin + Arabic spellings, with ال/و/ب prefixes, "شركة"). Prompt says so too. 30k generated + held-out 100 %, mutation caught; real chat 6/6 full runs (commit 92a7690).
  - Money with Ali's own rates (engine): `app/tools/src/money.rs` (ba1873c): exact fractions; newest direct → opposite → via EGP → via USD; half-up to currency decimals (KWD 3); EN/AR parsing; asks back (1.500, دينار alone, no target). 30k + held-out 100 %, 5/5 mutations. docs/TOOLS.md updated. Lesson 29.
  - Options page for money screens M1–M6: https://claude.ai/artifact/CNZrSD8ga3QXkctchG28QV (MOCKUPS.md).
- **Not done:** money not wired into the chat yet (screens wait for picks). Hijri dates + official holidays: need Egypt's official lists (never invent); code runner: needs a safety design.
- **Waiting on Ali:** R4 page OK (incl. U9–U12), money picks M1–M6, signing key, budget, Windows runs, repo stays private.
- **Next step:** whichever page Ali answers; else Hijri conversion (tabular, marked "± 1 day, check the official announcement") as an options question first.
- **Lesson:** "Lesson 29" in docs/LESSONS.md.

### 2026-12-05 (late night) — Claude's own source checks (C1–C3); R4 page updated, still waiting for OK
- **Done:**
  - Ali: "OK (note only): I want also the criteria u use in Claude" → the OK box was NOT ticked (note only). So R4 screens are still not OK'd.
  - Built in code (587a588): `app/engine/src/crosscheck.rs`: C1 copies count once (8-word runs, half shared → copy) used for ✓✓ in chat.rs via `independent_sites`; C2 number must sit next to the exact model asked (`codes`, `other_thing`); C3 "up to / about / from" kept (`dropped_qualifier`). New CiteState OtherThing / QualifierDropped → saved as `other_thing` / `qualifier_dropped` (detail "n|model", "n|up_to"). Model told the two rules in research.rs. 90k generated + held-out 100 %, 7/7 mutations; 5 real bugs fixed. B5 generator answer changed openly (dropped "تقريبا" → "حوالي"). Lesson 28.
  - R4 combined page: added U9–U12 (C1, C2, C3, all criteria + 3 fuzzy ones not built), republished same link https://claude.ai/artifact/GUf8xXSwTRXceuTvJwzTyf.
  - Real-engine chat tests: 7/9 full runs green on the new code; the 2 failures were in different tests at the tiny model's plan step (garbled plan), before any code changed today; old code 3/3. Watch it; if it repeats, make the plan step's fallback stricter.
- **Waiting on Ali:** OK (tick the box) on the R4 page incl. U9–U12, and whether he wants U12's fuzzy criteria; signing key OK; $0 budget; Windows run OK; answer on public/private repo (I advised against it).
- **Next step:** on OK, build R4 screens exactly as the page (incl. warning lines for other_thing / qualifier_dropped). No CI runs without Ali's OK.
- **Lesson:** "Lesson 28" in docs/LESSONS.md.

### 2026-12-05 (night) — R4 accuracy checks + T1 tester build; GitHub minutes saved
- **Done:**
  - Ali's picks: A1 A3 B2 B3 B4 (note: "only if sure of both, accurate from the first time, tools to say which is more reliable") B5, T1 OK. R4 combined page published: https://claude.ai/artifact/GUf8xXSwTRXceuTvJwzTyf (MOCKUPS.md, "Waiting for Ali's OK").
  - **Accuracy (engine, by code)** `app/engine/src/trust.rs` (4d3bd59) + wired into the chat (1943534): most reliable pages read first; each source's kind/date/reliability told to the model; ✓✓ only from 2 different sites; page dates (never from the text); more reliable value wins, both only when both high; every [n] sentence checked (number_missing / words_missing / unchecked). 120k generated + held-out 100 %, 7/7 mutations; real-engine chat 8/8. One real bug fixed: "[1][2]" after a full stop glued sentences. Lesson 26.
  - **T1 tester build** (5f3da88 → 9dbaf13): `tester.rs` (verify signed bundle: signature, SHA-256 of every file, no extra/missing/doubled, safe paths, API level, 60 MB/3,000 files; install via .part; fetch newest "screens" artifact, key only to api.github.com, none to storage), `tester_desk.rs` (key in Windows Credential Manager, check/use/back), `tester://` screens with the same CSP, only with `--features tester`. Settings → Tester section (EN/AR, light/dark, `docs/img/tester_*`). Build side: `scripts/screens_bundle.cjs`, `.github/workflows/screens.yml` (by hand only). 32.5k bundles 100 %, 6+2 mutations caught, real dist packed by the script accepted end to end. Lesson 27.
  - **GitHub minutes** (Ali: 1,807/2,000 used, resets 2027-01-01): `windows.yml` runs only on main (not for docs/mockups) or by hand; every commit ends with `[skip ci]`; no CI run this session. Cancelled 2 doc-only runs.
- **Not done / blocked:**
  - Tester window + IPC never run on Windows (no minutes spent; needs a Windows build). WinStore only compile-checked in a scratch crate.
  - `screens.yml` with workflow_dispatch must be on main to be started by hand (or switch to a push trigger on screen paths).
  - R4 screens (report card, plan, ✓✓, dates, "Why?", cite states) not built: wait for Ali's OK.
  - S7/S8, R7 live check on the PX13.
- **Waiting on Ali:** (1) OK to create the Ed25519 signing key (private half → GitHub secret SCREENS_SIGNING_KEY, never committed; public hex → `app/desktop/src-tauri/tester_public_key.txt`, now "none"). (2) OK on the R4 combined page. (3) Set a $0 Actions budget in GitHub billing (his setting). (4) OK before any Windows CI run (~20+ min each).
- **Next step:** read Ali's answers. On key OK: make the key, put the secret, write the public hex, run the end-to-end tester test. On R4 OK: build the screens exactly as the combined page.
- **Lesson:** "Lesson 26" and "Lesson 27" in docs/LESSONS.md.

### 2026-12-05 (end) — R7 screens built (Ali's OK); option 2 + R4/accuracy options pages published
- **Done:**
  - R7 screens (commit 323443d): depth row (Auto/Speed/Balanced/Deep), "what each search site did" lines, saved tag + "Search again now", Settings → saved pages size + "Move to trash…", meaning model 127 MB download (asks first, progress, pause, restarts the engine). EN/AR, light/dark, screenshots `docs/img/r7_*`. Front-end 65 tests, tsc clean. Lesson 25 covers it.
  - Bugs found while building: a missing `web_saved` case would have blanked the turn; Ali's depth pick was lost when he answered the web card; size showed 133 MB (MiB twice) instead of 127; steps were left-aligned in Arabic. All fixed with tests.
  - CI green on Windows: 07ca963 https://github.com/alydibiky/SUPER-APP-/actions/runs/47452849036 · e4d9f0d https://github.com/alydibiky/SUPER-APP-/actions/runs/47455096335 · 323443d https://github.com/alydibiky/SUPER-APP-/actions/runs/47457140287
  - Options pages (logged in MOCKUPS.md): tester build "option 2" (T1–T4) and R4 report + accuracy (A1–A3, B1–B5).
- **Not done / blocked:** S7/S8 and R7 live check on the PX13 (needs the device); speed of meaning ranking not measured on the PX13.
- **Waiting on Ali:** picks on the two pages. For T1 he will also need to make a read-only GitHub key once (the app will guide him); a signing key for screens must be added to GitHub secrets — ask him before creating it.
- **Next step:** read his picks; build B-items first (accuracy is his top priority), each with the 10k generator; then A-items; then T1.
- **Lesson:** "Lesson 25" in docs/LESSONS.md (no new code in this last part).

### 2026-12-05 (later) — R3 "find by meaning" built, measured, switched on (with a safe fallback to words)
- **Done:**
  - **Measured first** (`app/engine/tests/meaning.rs`, real e5 model, router + preset exactly as the app starts it). 10k cases from Ali's world + 2.5k held-out. Top-3 on held-out: words 80.3 % → meaning+2 % words 97.2 %; cross-language 62.0 % → 94.8 %; same-language 99.7 → 99.8 %. Half-and-half RRF was worse (93.9 %). The rule was written before the numbers. `meaning::USE_MEANING` is asserted against the measurement.
  - Engine: `meaning.rs` (embed via `/v1/embeddings`, `cosine`, `blend`, `router_preset`, `installed_file`); `research.rs` (`scored_chunks` + `select`, so `best_chunks` is unchanged; `meaning_candidates` ≤ 64 paragraphs; `best_chunks_by_meaning`, Err → caller uses words). `catalog/meaning.json`: TwinSunsLLC/multilingual-e5-small-gguf @ b6cac961, 132,439,008 B, sha256 e011debc… (matched a real download), MIT, kept apart from Team P so it's never chosen to chat.
  - App: `host.rs` writes `router_preset.ini` + `--models-preset` only when the model is installed (a preset for a missing model shows a broken "ghost" model; checked live). `web_turn::meaning_fits`: it is used only if it fits **without unloading anything**. `chat.rs` passes the meaning fn to `research`. New step "meaning" (on / off:reason) is hidden on screen until Ali's OK.
  - Tests: engine meaning 10 (choosing 10k + held-out + 2.5k with a fake model; real comparison); desktop web_turn 23, chat_real 8/8 with the real engine + real e5 (300 MB → words and brain stays; 700 MB → meaning on). Mutations caught: words-instead-of-meaning, no cap, "always fits" (real test shows the chat model pushed out → "model is not loaded"). All suites green; clippy clean; front-end 52; tsc clean.
  - CI (`windows.yml`) now downloads the e5 model (pinned, SHA-checked) and sets `SUPERAPP_E5_MODEL`. I fixed a Linux-only symlink in the test before it reached Windows.
  - Lesson 25 written (R1, R6, R2, R3).
- **Not done / blocked:**
  - The screens for R7 (incl. Settings → "Meaning model 127 MB · Download…", which must ask first and then restart the engine so the preset is read) wait for Ali's OK.
  - Speed is measured only here: ~25 ms per paragraph on 4 CPU threads (64 paragraphs ≈ 1.6 s). Not yet on the PX13.
  - The test paragraphs are short fixtures. Real pages are longer, so the gain needs checking on real searches on the PX13.
  - The tiny test models write poor search lines (seen in the real test); that's expected for 135M/360M stand-ins.
- **Waiting on Ali:** OK (or changes) on the R7 combined page https://claude.ai/artifact/3xBjK4K6XrresfaViU87aA.
- **Next step:** check the CI run for this commit. Then, after Ali's OK, task #25: the screens (depth row, engines line, saved tag + "Search again now", Settings size/trash/meaning download + engine restart), EN/AR, light/dark, screenshots. Then R4 options page.
- **Lesson:** "Lesson 25 — Two search sites, saved answers, how deep to dig, and finding by meaning (R7: بحث أعمق وأذكى)".

### 2026-12-05 — R7 (Ali's pick from "how other apps search"): engine parts R1, R6, R2 built; screens wait for his OK
- **Done:**
  - Ali picked **R7** ("as long as it is accurate and very thorough"). Combined page with "What I understood": https://claude.ai/artifact/3xBjK4K6XrresfaViU87aA (`mockups/web_r7_combined.html`). Not OK'd yet.
  - **R1:** `freesearch::search` asks DuckDuckGo + Yahoo (Bing's results) side by side. Results are merged by reciprocal-rank fusion (`merge`, `same_page_key`). Mojeek takes a refusing site's place; Wikipedia comes last.
    - Why not Bing's own page: ddgs turned its Bing reader off in Nov 2025 ("irrelevant results").
    - Tests: freesearch 30 (Yahoo / Mojeek / merge, each 10k + held-out + 2.5k; Yahoo shapes ≥ 60 %). Mutation check: the ads-area test was missing a case and now catches it.
  - **R6:** `webcache.rs` saves to `web_saved/`.
    - Fresh times: rates and weather 1 h; result lists 1 day; pages 7 days.
    - Offline → an old copy, marked stale. "Search again now" = `ChatDesk::search_again`.
    - Size cap 200 MB; "move to trash" keeps a backup.
    - Tests: 6 (10k model-checked); 2 mutations caught.
  - **R2:** `research::Depth` (speed / balanced / deep: rounds 1/3/5, pages 3/4/8, budget 5k/8k/24k).
    - Balanced stops without the model only after 4 pages from 4 different sites.
    - Ali's tap = `ChatDesk::set_depth` (this question only).
  - Desktop tests: web_turn 21, chats_store 9, chat_real 7/7 (real llama, before R2). Engine all green; front-end 52; clippy clean.
- **Not done / blocked:**
  - **R3** (meaning model), in progress:
    - `cstr/multilingual-e5-small-GGUF` fails in llama.cpp b12966 ("bert model needs to define token type count").
    - `TwinSunsLLC/multilingual-e5-small-gguf` @ b6cac961 (q8_0, 132,439,008 B, sha256 e011debc…) loads and works: 384-dim, 16 long paragraphs in 0.9 s on this CPU.
    - It must beat word ranking on an Arabic ↔ English test before it is switched on.
  - Screens for R7 (depth row, "engines" line, saved tag + "Search again now", Settings size / trash / Download) wait for Ali's OK. The "engines" step is hidden until then (`shownSteps`).
  - HuggingFace rate-limits this container after a few API calls (it returned a 191-byte text instead of the file). The app's downloader checks size + SHA-256, so it would reject such a file.
- **Waiting on Ali:** OK (or changes) on the R7 combined page.
- **Next step:** R3: an evaluation set (Arabic/English questions × relevant/distractor paragraphs, 10k compositions) run against the real e5 server; hybrid ranking only if it wins; then router preset + catalog entry + download asking first.
- **Lesson:** to come as Lesson 25 when R7 is finished (R1/R6/R2/R3 together).

### 2026-12-04 (free smart search) — S1–S8 built: free search with no key, the model plans, code checks numbers
- **Done:**
  - Engine:
    - `app/engine/src/freesearch.rs`: DuckDuckGo html, Wikipedia, Open-Meteo, open.er-api. No key; the `Web` trait lets tests use a fake internet.
    - `app/engine/src/research.rs`: plan JSON, `safe_queries`, "enough?", best paragraphs, `check_numbers`.
  - Desktop:
    - `web_turn::research`: known source → parallel searches → read 4 pages (deep 8) → ≤ 3 rounds (deep 5). Live steps, Stop.
    - Chat: 💡 "Understood" line, "How it searched", ✓/⚠ number lines.
    - Settings: the switch only.
  - Brave archived in `archive/brave_search/` (code, tests, screens, README).
  - Tests: engine all green (freesearch 18, research 15, webpage 9); desktop web_turn 18, chats_store 9, chat_real 7/7 with real llama; front-end 52; tsc and clippy clean.
  - Web turn on CPU: 110 s → 4.9 s (stop after 2 pages read, plan ≤ 400 tokens, 8k budget).
  - CI 13efabb passed.
- **Not done / blocked:**
  - This cloud container can't reach DuckDuckGo, Wikipedia or Open-Meteo. Ali's approval card didn't show on mobile. So the readers are verified only against known page shapes plus 10k fake pages each, not live.
  - S7 (speed) and S8 (pass rate per model) need the PX13.
  - Also still open: K1 hidden window and K2 visible panel for when DuckDuckGo blocks, and a deep-research report screen (needs a mock-up).
- **Waiting on Ali:**
  - His picks on the "how other apps search" options page (R-codes, see MOCKUPS.md).
  - Optionally, adding the hosts in the environment settings himself, so I can test live.
- **Next step:** build Ali's R picks. On the PX13, run one real search per route and fix the readers if the live pages differ.
- **Lesson:** Lesson 24 — Smart free search: the model plans, code checks the numbers.

### 2026-12-04 (no Brave) — Ali doesn't want a key: no-key search options shown
- **Done:**
  - Ali said "I don't want Brave because it needs API" → options page K1–K4: https://claude.ai/artifact/AF2xqGZWQYLMVVKXLAjZfo (`mockups/web_nokey_options.html`), EN/AR, light/dark, desktop/phone checked.
  - Facts checked:
    - DuckDuckGo: its terms point to an acceptable-use policy; scraping guides say it forbids scraping and blocks repeated automatic requests.
    - Open-Meteo: free, no key, non-commercial, <10k calls a day.
    - SearXNG: AGPL (not allowed).
    - Mojeek: needs a key and a card.
  - Ali also asked whether the model should spot client names instead of code. My answer: yes; the local model marks names and rewrites the search, and code stays as the safety net (exact parts, re-check, ask if unsure).
- **Waiting on Ali:** his ticks + OK on the combined page https://claude.ai/artifact/SrqmJFDi7DyN6R5D1EY5pe (S1–S8: the model as the brain + K4 free search + 2-source checks + model name spotting). He answered the K page in words: "smart as u… no Brave; free, fast, strong, accurate".
- **Next step:** on his pick, add a new `Searcher` (web_turn.rs trait) for it. Move the Brave code to `archive/brave_search/` with a README (never delete), and update Settings → Internet (no key field). Then build the model name check.
- **CI:** builds 582df0f and b75ffcc failed. My two real-engine tests shared one temp folder, so the web test wiped the swap test's models on Windows. Fixed: each test now gets its own folder (`setup(name)`); 7/7 pass in parallel here. ba903c6 passed.
- **Lesson:** none new (no code changed).

### 2026-12-04 (web search built, P1) — Ask first / search by itself / private / sources, EN+AR, light+dark
- **Done:**
  - Ali picked **P1**: Brave from the normal connection, only the search words leave; recorded in MOCKUPS.md + docs/WEB_SEARCH.md.
  - `engine/src/websearch.rs`: request (words only), result reader, page text, sources note. Tests `engine/tests/websearch.rs`: 10k pages, 10k answers, 10k search words, held-out, 2.5k, no network.
  - `desktop/src-tauri/src/web_turn.rs`: `decide()` (U1–U5), settings store (Off at start, key on the laptop, never shown or logged), `run()` (pages side by side, Stop). It is wired into `chat.rs` (`send_with`, events `web_ask/searching/sources/web_failed`, `messages()`); sources are kept in the saved chat (`SavedWeb`). Commands `web_settings`, `web_set_auto`, `web_set_key`; `chat_send` takes `clock` + `web`.
  - Tests:
    - `tests/web_turn.rs`: 10k decision matrix + held-out + 2.5k, settings, run, chat flows, shapes.
    - `chat_real.rs::real_chat_with_web_search`: real engine + fake web, passes locally.
    - `chats_store` generator now includes web data.
  - Screens: cards A/B/C, sources with copy link, "may be old" line by code, Settings → Internet (`SettingsScreen.tsx`). `tests/webText.test.ts`: 10k + held-out + 2.5k. Screenshots `docs/img/web_*`, `settings_internet_*` (checks: no sideways scroll, Arabic digits, key never shown).
  - Real bugs fixed, each with a test:
    - a script holding `<` hid the page;
    - an email was read as a link;
    - **a phone typed with two spaces wasn't private**;
    - `[1]` showed instead of `[١]` in Arabic.
  - Mutation checks done (the phone rule, "may be old", the card not being busy).
- **Not done / blocked:**
  - No real Brave call has been made yet: there is no key. The real request path is only tested against a fake.
  - **Client names aren't caught yet**: `WebDesk.names` is empty (no client list exists), so "Hassan Allam" stays in the "without them" words. Amounts, phones, emails and IDs are caught.
  - The key file is plain JSON in the app folder (not Windows-encrypted yet).
  - Sources are "copy link" only (no in-app page viewer yet).
- **Waiting on Ali:**
  - create and pay for his own Brave key (Settings → Internet shows the steps), then paste it in;
  - choose how client names get known (e.g. a Clients list, names from Adrighem files, or the card lets him edit the words): needs a mock-up.
- **Next step:**
  1. Check CI for this push.
  2. Mock-up options for "client names + edit the words before sending".
  3. Encrypt the key with Windows DPAPI.
  4. With Ali's key: one real search on the PX13, timing question → first word.
- **Lesson:** Lesson 23 — Web search: ask first, search, and say where every fact came from.

### 2026-12-04 (web search OK) — Spec written; anonymity options shown
- **Done:**
  - Ali OK'd U1–U7 → `docs/WEB_SEARCH.md`.
  - He asked "can u make the web search anonymous?" → options page P1–P4: https://claude.ai/artifact/ASbv9KwTaeE6Aqrxmp5w8h (`mockups/web_anonymous_options.html`).
  - Facts checked 2026-12-04:
    - Brave Search API: $5 per 1,000 searches, $5 free credit monthly; keeps records up to 90 days (zero retention only for Enterprise).
    - Arti 2.6.0 (Tor in Rust, MIT/Apache-2.0).
- **Waiting on Ali:**
  - his anonymity pick;
  - a Brave key, which only he can create and pay for (never by me).
- **Next step:** build the approved parts that don't depend on the pick: the Settings toggle (U2, Off), the A/C cards in the chat wired to `needs_web` + `private_parts` with "Answer without internet", and the Activity log of searches. Then the search service per his pick.
- **Lesson:** none new (no code changed in this entry).

### 2026-12-04 (later still) — Web search: Ali's picks, combined page, and the two detectors
- **Done:**
  - Ali picked **W1; W2 (to be togglable in the settings); W3**. Combined page with "What I understood" U1–U7 + OK: https://claude.ai/artifact/TcUiNiqmx2jwfGLLxn2VST (`mockups/web_search_combined.html`), logged in MOCKUPS.md.
  - Built the code under it, with no network and no screen yet: `app/engine/src/web.rs` has `needs_web` (Asked, Link, Rate, PriceNow, Weather, Results, News, Latest), `private_parts` (Phone, Money, Email, NationalId, Name) and `without_private`.
  - Tests `app/engine/tests/web.rs`, all passing:
    - 10k + held-out + 2.5k for each detector;
    - not-private list and merge test;
    - fresh sentences 36/40 → 40/40 (two of my labels were wrong at first and are corrected, said in the test);
    - per-day rule checked by mutation.
  - Generator fix, said openly: currency-first amounts are not dropped right after a bare number.
  - Lesson 22.
- **Waiting on Ali:** OK on U1–U7 (and Off as the starting setting).
- **Next step:** after the OK:
  1. research search services (licence, cost, privacy) and show them as options;
  2. the Settings toggle;
  3. the A/B/C cards in the chat, wired to `needs_web` and `private_parts`;
  4. names from Ali's data.
- **Lesson:** Lesson 22.

### 2026-12-04 (later) — Today's date to the model; web-search options page
- **Done:**
  - Every chat message now carries today's date from the laptop clock (`chat.ts today()` → `chat_send` → `chat.rs system_prompt`). An unreadable date is left out, never guessed. The model is also told to say when something may have changed since its training. Tests: `todays_date_goes_to_the_model`, `today()` in vitest (40 pass). Lesson 21.
  - Ali asked: "the app should tell me if the question needs internet and switch to web search". Options page W1–W5: https://claude.ai/artifact/EogE9utZg1SXB6WkpJnQMe (`mockups/web_search_options.html`), logged in MOCKUPS.md.
- **Waiting on Ali:** his pick from W1–W5.
- **Next step:** after his pick: (1) build the "needs internet" detector in code with a 10k generator (prices/rates/news/weather/links/"latest" vs sums/dates/files); (2) research search services (licence, cost, privacy) and show them as options. Both need no web access to start except (2).
- **Lesson:** Lesson 21.

### 2026-12-04 — Saved chats + a download-order bug fixed
- **Done:**
  - **Windows build failure found and fixed (real bug):** a download was marked finished before its model had arrived and the engine had restarted (models.rs). The new test `finished_means_arrived_and_engine_restarted` (slow engine restart) fails on the old order every time. Build 47230226125 failed on this; 47228490819 (963c9ee) passed.
  - **Saved chats** `src-tauri/src/chats.rs`: one JSON per chat in `<app data>/chats/`; write-then-swap saves; safe ids; broken files skipped and untouched; delete = move to `chats/trash/`. Search matches Arabic spelling variants. `chat.rs` saves every finished turn; open/list/current/trash commands.
  - Screen (`ChatList.tsx` in the side panel, per the approved prototype `sideChat`): + New chat, Search chats (Ctrl K), Recent list, × asks before trash. EN/AR, light/dark screenshots `docs/img/chats_*`.
  - Tests: 22,500 chats saved and read back exactly; 10,000 searches in 1,181 different spellings (search cleaning checked by mutation); safety tests; desk test; 22,500 screen turns identical after reopening; browser check (new chat, switch, search, trash).
  - Honest notes: my screenshot check first read the screen too early ("new chat not empty"); a 3 s wait fixed the check, not the app. The trash question was unreadable in light mode (class clash with the Models `ask` box) and is now fixed.
- **Not done:** the Organizer chat (pinned in the prototype; not shown until it works), renaming chats, official holidays, Hijri dates.
- **Waiting on Ali:** nothing.
- **Next step:** check the CI run for this push, then photos in chat (has_image) or money with Ali's exchange rates.
- **Lesson:** Lesson 20.

### 2026-12-03 (late) — Dates answered in the chat by the calendar
- **Done:**
  - `app/tools/src/quick.rs` `quick_date`: answers days between, working days between (Fri+Sat weekend, both days counted), add/subtract days, weeks, months, years and working days, and "what day is…". It answers in the language Ali wrote in, and asks about 2-digit years and impossible days.
  - `chat.rs` runs it first (before the calculator, before any model). The screen says "Calendar · computed exactly by code" in English and Arabic.
  - Tests `app/tools/tests/quick_dates.rs`: 10,000 + 10,000 held-out + 2,500, all 100 %, across 8 question shapes; 16 date mentions are never caught; whole-word rule checked by mutation (3 tests fail without it). Plus `calendar_answers_without_any_model_in_alis_language` and front-end tests (37 pass).
  - Generator fix, said openly: "0 working days after a Saturday" is not a real question; the generator now starts at 1.
  - Small lint fixes in old tests (`calc_generators.rs`).
- **Not done:** official holidays (needs Ali's holiday list), Hijri dates.
- **Waiting on Ali:** nothing. CI for 963c9ee was still running at the end of this session.
- **Next step:** check the CI runs (47228490819 and the next one); then saved chats (keep the history on disk), then photos in chat.
- **Lesson:** Lesson 19.

### 2026-12-04 (night) — Calculator answers in the chat
- **Done:**
  - `app/tools/src/quick.rs` + `ChatEvent::Ask`: pure calculations are answered exactly by code, with no model and even with no engine. Ambiguous units are asked about instead of guessed.
  - Tests: 22,500 generated 100 %; 21 normal sentences never caught; date guard checked by mutation; `calculator_answers_without_any_model`.
  - Real chat test re-run: Brain first word 280 ms, swap 408 ms.
  - Lesson 18.
- **Next step:** dates in chat (days between, add working days with Egyptian weekends), then saved chats.
- **Lesson:** Lesson 18.

### 2026-12-03 (after midnight) — Chat works end to end (ready for the real models)
- **Done:** Ali was busy, so I prepared everything the models need once they are downloaded:
  - **Job finder** `app/engine/src/jobs.rs`. Generator results: 93.8 % on the first run, 100 % after the fixes it found:
    - Franco digit words (far2, yesht8al);
    - the Arabic article ("الكود");
    - a line break inside a phrase;
    - mixed Arabic and Franco.
    Fresh sentences: 37/40 → 39/40.
  - **Stream reader** `app/engine/src/stream.rs`: 22,500 random streams 100 %, including Arabic letters cut across network pieces.
  - **Chat desk** `src-tauri/src/chat.rs`: commands `chat_send`, `chat_stop`, `chat_clear`, sent as events "chat". **Real test** `tests/chat_real.rs` with the real llama-server b12966 and SmolLM2 135M/360M:
    - load 420 ms, first word 245 ms;
    - Egyptian question → swap to Jais 413 ms;
    - manual pick, Stop and engine-stopped error all work.
  - **Chat screen** `src/ChatScreen.tsx` + `chatText.ts` + `chat.ts`. The type box on every screen sends to the Chat. 22,500 generated turns 100 %. Screenshots `docs/img/chat_*`.
  - New log kinds: answered, unloaded, answer_failed.
  - Commits d26e800, 9d6c309, 5a1ed81.
- **Not done:**
  - The manager model for not-sure jobs.
  - Saved chats (they are lost when the app closes).
  - Photos in chat (has_image is always false for now).
  - Tools inside chat.
- **Waiting on Ali:** the first real download on the PX13 (the Brain, 62.7 GB) when he has time.
- **Next step:**
  - Tools in chat: code answers exact maths, units and dates directly, with the source shown.
  - Then saved chats.
- **Lesson:** Lesson 17 (from your message to the first word).

### 2026-12-03 (late night) — Models screen built and wired
- **Done:**
  - Rust desk `app/desktop/src-tauri/src/models.rs` with Tauri commands `catalog_view`, `model_download`, `model_download_pause` and `model_pick`. It covers: downloads in a background thread, the free-space check (Windows `GetDiskFreeSpaceExW`), move-in followed by an engine restart, the Brain pinned from the model list, and a decision log capped at 200. 7 tests with a stand-in web (`tests/models_desk.rs`). Commit 99848e1.
  - React screen `src/ModelsScreen.tsx` + `src/modelsText.ts` + `src/models.ts`, opened from the sidebar's "Models" button. The status bar shows Automatic or the pick. 62 new EN/AR strings.
  - Generator `tests/modelsText.test.ts`: 10k + 10k held-out + 2.5k sample, all 100 %.
- **Bugs found and fixed:**
  - Arabic digits leaked into model names ("Qwen٣٫٨") and full stops became "٫". Fixed in the shared `t()`/`localDigits`, with a test.
  - A model with no job showed a blank or id label. Fixed.
  - The memory bar label had Western digits on Arabic screens. Fixed.
  - The preview showed "0 GB in use" next to loaded models. Fixed.
  - Screenshot check `npm run shot` now covers the Models screen (EN/AR × light/dark, no sideways scroll, no Western digits in Arabic outside names). Its first version wrongly flagged "Gemma 4 31B"; that was my check's mistake and is fixed openly.
- **Not done:**
  - Real download + load on the PX13 (60 GB Brain; needs Ali's laptop and his OK to download).
  - Hardware check.
  - "Not now" is remembered only until the screen is closed.
  - The time column in the Arabic log shows `٠٠:٠٤` inside left-to-right text; check it looks right on the PX13.
- **Waiting on Ali:**
  - Install the next build, open Models, and say whether to download the Brain first (62.7 GB, licence: free for personal use, not for a paid assistant product).
  - U6 is still kept unless he says no.
- **Next step:**
  - Check CI for the latest pushes (runs 47219652815, 47220047090, 47222115332 were still running).
  - Give Ali the installer link and guide the first download on the PX13. Measure download speed and load time.
  - Then the router/manager model (job classification) feeding `choose::decide`.
- **Lesson:** Lesson 16 (the Models screen).

### 2026-12-03 (night) — Models screen agreed; safe downloader
- **Done:** Ali approved the automatic Models screen (U1–U5; U1 note "but the option to do so also" → "Use a model yourself" added, v2). Spec `docs/MODELS_SCREEN.md`. Downloader `app/engine/src/download.rs` (ureq 3.5.2 + sha2 0.11.3): resume, size check, SHA-256, cancel/resume; 22,500 cases 100 % + real web server; 4/5 mutations caught (5th has no effect, explained in ENGINE.md). Lesson 13.
- **Also done:** auto chooser `app/engine/src/choose.rs` (manual pick wins or says why; job list → Brain fallback; fit via memory planner; download hint): 22,500 cases 100 %, 5/5 mutations. Lesson 14.
- **Also done:** model list `app/engine/catalog/team_p.json` + `src/catalog.rs` (pinned commits, sizes, SHA-256; downloads/ → models/ move-in); online check 9/9 files match HF; lone-part bug found and fixed. Lesson 15.
- **Not done:** the screen itself and wiring into the app (Tauri commands: list, download with progress, cancel, choose).
- **Waiting on Ali:** U6 (decision log in "What happened") was not ticked; kept unless he says no.
- **Next step:** the Models screen in the app (spec `docs/MODELS_SCREEN.md`): Tauri commands over catalog.rs + download.rs + choose.rs + router.rs, then the React screen (EN/AR, light/dark), then restart the engine after a move-in so it sees the new model.
- **Lesson:** Lesson 13 (downloads).

### 2026-12-03 (evening) — ENGINE READY on the PX13; Egyptian units
- **Done:**
  - **PX13: "Engine ready" in 6 s, restarted 0 times** (Ali's screenshot, installer of run 47206005163). Zero restarts = the first rung (Vulkan, normal start) worked, so the real cause was the start-up settings now copied from Jan (engine folder as current folder + `CREATE_NEW_PROCESS_GROUP`). The ladder stays as a safety net.
  - Units (`app/tools/src/calc.rs`): feddan/qirat/sahm, short/long ton, Arabic unit words, "ton" and "كيلو" refused when ambiguous. Sweep 500,000 at 100 %, 4 mutations caught. `docs/TOOLS.md`, lesson 12.
- **Not done:** confirm the rung from engine.log (optional; 0 restarts already says rung 0). Ardeb left out (sources disagree).
- **Waiting on Ali:** nothing (feddan: he left it to us → 4,200 m²).
- **Models screen mock-ups:** https://claude.ai/artifact/SbhzB97Ufx9h4eeXNTLztu (M1–M5); Ali wants it easy and automatic → https://claude.ai/artifact/4JFzt1K13peqzEH2RdyXrQ (U1–U6), waiting for his OK. Meanwhile build the non-visible part (downloads with resume + SHA-256, fit check) which every option needs.
- **Next step:** Ali's Models pick → combined mock-up → build; then money with Ali's exchange rates, Hijri dates + holidays, maths solver.
- **Lesson:** Lesson 12 (units).

### 2026-12-03 (later) — Jan's start-up settings, CPU fallback, dates tool, Excel/CSV reader
- **Done:**
  - Engine start-up now copies Jan's proven settings (engine folder as current folder, `CREATE_NEW_PROCESS_GROUP`) + the ladder ends with the CPU engine (shipped in `engine-cpu/`). Installer with all of this: run 47206005163 (link given to Ali).
  - Date maths tool (`app/tools/src/dates.rs`, jiff 1.1.0): Egyptian weekend, holidays, month ends; 2,500,000 sample seeds 100 % (commit bd8d89c). Lesson 10.
  - Excel/CSV reader (`app/tools/src/sheets.rs`, calamine 0.39.0 + own CSV parser): main 10k, held-out 10k, sample 2,500, sweep 300,000 all 100 %; 4 mutations caught. Fixed: blank lines lost by the `csv` crate (dropped it), `;` files read as `,` (stray-quote rule). Generator fixed openly for one-column CSVs with unquoted commas (genuinely ambiguous). `docs/TOOLS.md`, lesson 11.
- **Not done / blocked:** the PX13 engine result (needs Ali's one screenshot from the new installer).
- **Waiting on Ali:** install the run-47206005163 installer; one screenshot saying whether it shows "Engine ready".
- **Next step:** when the screenshot arrives, read `%APPDATA%\app.superapp.desktop\logs\engine.log` lines ("start-up ladder: trying rung N", "ready on rung N", "exited, code …") and fix rung 0's real cause. Meanwhile: next Tools item (Egyptian units, money with Ali's exchange rates, Hijri dates + holidays), then the maths solver (PLAN).
- **Lesson:** Lesson 10 (dates), Lesson 11 (Excel/CSV).

### 2026-12-03 — PX13 step-3 test: engine closes in the app; engine log; exact calculator
- **Done:**
  - Ali's PX13 photos: installer, window, languages, themes OK. **Engine never ready:** it closes ~3 s after every start inside the app.
  - By hand (cmd, app's exact arguments, `C:\Users\alydi\Super App\engine\llama-server.exe`) the same engine **runs fine** on the PX13; it needs ~21 s to set up the graphics chip (Vulkan).
  - Engine log: `<app data>/logs/engine.log` (output + exit code, 2 MB rotation), commit e20d371. GitHub Windows test `shipped_engine_starts_like_in_the_app`: healthy in 0.2 s (no graphics chip there). So the crash needs the PX13's graphics chip + the app's way of starting (no console, job object).
  - Memory planner: saturating sum could approve a plan that did not fit; exact u128 now; 2,500,000 sample seeds 100 % (75aef6d).
  - Tools: exact calculator with units, `app/tools/` (fend-core MIT + num-bigint; our safety rules + own rounding). 1,000,000 sample seeds 100 %. Bugs found in fend: "1,5" = 16, wrong rounding (32739.00000000009 → 32740), complex answers slipping through; all blocked and tested. `docs/TOOLS.md`.
- **Start-up ladder built** (lesson 9): normal → without job object → CPU engine (shipped). Tests green. Still unknown: the real cause on the PX13 (read `engine.log` once Ali installs).
- **Matched Jan's proven start-up settings** (current folder = engine folder, `CREATE_NEW_PROCESS_GROUP`). Strongest suspect: the current folder.
- **Not done / blocked:** confirming on the PX13.
- **Waiting on Ali:** nothing now. Ali does NOT want to run commands; later only "install the update and say if it shows Engine ready". The new log is in the installer of run 47193840300.
- **Next step:** Ali installs the new build. If it says Engine ready: ask for one screenshot; then read why rung 0 failed (engine.log) and fix the real cause so the fast graphics engine works.
- **Lesson:** Lesson 7 (engine log, stuck counter), Lesson 8 (calculator).

### 2026-12-03 — Step 3: Windows installer, every test green on real Windows
- **Done:**
  - start with Windows (`--background`, window hidden) and one copy only (official Tauri plugins, exact versions);
  - `.github/workflows/windows.yml`: Windows tests with the real engine, the Vulkan engine b12966 inside the app (SHA-256 locked), NSIS installer `Super App_0.1.0_x64-setup.exe` (20.8 MB);
  - option A permissions (`.claude/settings.json`), Ali's OK.
- **Windows results** (run 47165015075): every test passes. Real engine: load 413 ms, swap 1,708 ms (925 ms through the app). The job-object test (server dies with the app) passed on real Windows.
- **Found by the Windows build, fixed openly:** 4 test-tool problems (slower Windows start-up ×2, Linux-only `pgrep`, step order). No app bug.
- **Not done:**
  - Ali's PX13 test (`docs/TEST_STEP3_PX13.md`);
  - installer not signed (SmartScreen warns);
  - Models screen (download inside the app), then the memory probe and the ~10 s swap with the real big models on the PX13;
  - our own copy of llama.cpp + the licences screen.
- **Waiting on Ali:**
  - run the 8-step test and send ✓/✗ + screenshots;
  - optional: add the 7 download hosts in Edit environment (needs signing in again on the phone).
- **Next step:** the Models screen. Mock-ups first (4–6 options with real model names and sizes from `docs/MODELS.md`, sizes must add up to 96 GB), then build: hardware check → recommended models → download with resume + SHA-256 + licence → load/unload buttons using `model_load`.
- **Lesson:** "Lesson 6 — Building for Windows on GitHub's computers".

### 2026-12-03 — Step 2: load and unload models (router mode)
- **Ali's new top rules** (in `CLAUDE.md` + `docs/PRINCIPLES.md` §0): finish fast and accurately with no mistakes; **everything inside the app, no external apps**. Also added to the plan: the PDF reader saves typed and written notes into an app folder or library (FULL_PLAN §9.2).
- **Environment:** a setup script was saved (Tauri libraries, mingw, Windows Rust target, `npm ci`), and `us.aws.cdn.hf.co` was allowed, so Hugging Face files can download. Both approved by Ali.
- **Done:**
  - `app/engine/src/router.rs` + `http.rs`: the Manager plans with `memory.rs`, unloads, loads, waits, and gives honest errors (unknown, size unknown, won't fit, pinned in the way, broken, timed out).
  - App commands `models_list`, `model_load`, `model_unload`. The status bar and memory card show real MB and model names.
  - llama-server starts in router mode with its own unloading switched off.
- **Tests:**
  - router generator: 10,000 + held-out + 2,500 → 100 % (shapes 90–96 %);
  - real llama-server (built from source here, commit 75d911f) + SmolLM2 135M/360M: load 409 ms, swap 713 ms, through the app 721 ms; pinned → honest no; broken file → "broken"; nothing left running after close;
  - front end 16; host 8; engine 8 + 8 + 3; clippy clean on Linux and Windows.
- **Tests fixed openly (the test was wrong, not the app):** "something changed" in a pretend router where time passes; "unloaded for nothing" judged with hindsight (held-out seed 909622). App bug fixed: "1 models loaded".
- **Not done:**
  - step 3: Windows build, start with Windows, Mica, job-object test, PX13 speed;
  - the Models screen with buttons (mock-ups first);
  - our own copy of llama.cpp and the licences screen;
  - a setting for which model is pinned.
- **Waiting on Ali:**
  - "add option A" (optional permission rules);
  - at step 3: install the test build (he presses Yes himself) and set MyASUS to 96 GB.
- **Next step:** step 3. Build the Windows installer, preferably with a GitHub Actions Windows runner (MSVC + NSIS) since this container is Linux. Bundle llama-server (Vulkan build) and add start-with-Windows. Then give Ali the download link and a short test list.
- **Lesson:** "Lesson 5 — Loading and swapping models".

### 2026-12-03 — Step 1: the app window runs the engine
- **Done:** `app/desktop/` (Tauri 2.13 + React 19 + TypeScript, exact versions, fonts bundled):
  - it starts llama-server quietly in a background thread (no console window);
  - it shows "Engine ready / restarting / stopped / not installed" in a card and the status bar, plus model memory "0 GB of 96 GB" and "What happened";
  - "Try again" after a give-up; it stops the server when the window closes;
  - N5 look in English + Arabic RTL, light + dark.
  - Engine additions: live event hook, stop switch, `status.rs`, Windows job object (`winjob.rs`, the server dies with the app).
- **Tests:**
  - engine 7 generator tests (+ status 10,000 / held-out / 2,500 → 100 %) and 8 process tests;
  - app host 6 process tests; front end 15 tests (both languages, placeholders, plurals, GB numbers 10,000 + held-out + 2,500 → 100 %, shapes 77–86 %);
  - Windows type-check (mingw) clean; clippy clean on Linux and Windows.
  - Real window on Linux/Xvfb: ready ✓, `kill -9` the server → back to ready in ~1 s ✓, not installed ✓, close → 0 servers left in 109 ms ✓.
- **Bugs found and fixed:** "Try again" would have stayed stuck on "gave up"; all three Arabic project letters were "ا"; "Restarted 1 times". Each now has a test.
- **Not done:** router load/unload (step 2); start with Windows, Windows build, Mica glass, job-object test in Task Manager (step 3); the auto-generated "Open-source licences" screen and kept copies of Tauri/React (before the first installer). PLAN item 1 stays unticked.
- **Waiting on Ali:** look at the screenshots (`docs/img/step1_*`). App name and icon are still open (the icon is a placeholder).
- **Next step:** step 2: get a llama-server build in this container (CPU, tiny GGUF model), check its router-mode API (`/models`, load/unload), and add load/unload + real memory numbers to the engine and the status bar.
- **Lesson:** "Lesson 4 — The app window that watches the engine".

### 2026-12-03 — Phase 1 started: engine core built and tested
- **Ali confirmed** the combined look N5 ✓ (with N1, N3 and N4). `CLAUDE.md` now names N5 as the look, not Attune.
- **Done:** `app/engine/` (Rust, standard library only):
  - supervisor: start, health check, restart with doubling waits, give up after 5 crashes in 10 min, kill hung servers;
  - memory planner: unload LRU unpinned models in exact MB, honest errors;
  - probe chooser: fastest stable strategy, the safer one wins ties;
  - a fake llama-server for tests.
- **Tests:**
  - backoff, memory and probe: 10,000 main + 10,000 held-out + 2,500 per run → **100 %**; different shapes 79–100 %.
  - 5 real-process supervisor tests: all pass, repeated 3×; clippy has 0 warnings.
  - The generator found **1 real bug** (over-budget memory, fixed in `memory.rs`) and **1 oracle mistake** (fixed openly in the test).
- **Finding:** with the Flash-Next brain pinned, Jais and Gemma 4 can't fit beside it on 96 GB; they need a swap. Measure in the memory probe.
- **Not done:** start with Windows; router load/unload (check llama-server's real API); PX13 tests. PLAN item 1 stays unticked.
- **Next step:** wrap the engine in a small Tauri app shell (window + engine started in the background), add router-mode load/unload against a real llama-server build in this container (CPU, tiny model), then a Windows test build for Ali.
- **Lesson:** "Lesson 3 — The engine that never sleeps".

### 2026-12-03 — Main screen approved (PLAN Phase 0 done)
- **Ali said OK** to U1–U14. Looks: he ticked N1, N3 and N4, combined into **N5 "Nile · your mix"**: light = N4 white glass + gold buttons, dark = N1, glass from N3. U12 note: "most important, they can answer follow-ups, not like Gemini" → follow-ups are two-way conversations (demo added to the Turkish tutor).
- **Done:** `docs/MAIN_SCREEN.md` (the spec to build), PLAN item 5 ticked, so **Phase 0 is complete**. Prototype v7 published at the same link. MOCKUPS.md updated.
- **Waiting on Ali:** a final name for "Assistants" (optional); FULL_PLAN §15 decisions (module order, app name/icon, when to start vs Attune).
- **Next step:** PLAN Phase 1 item 1: the hidden engine service. First a short design note (llama-server supervisor in Rust/Tauri: start with Windows, health check, restart, load/unload, router mode, memory probe), then code + tests that can run in this Linux container, then testing on the PX13.
- **Lesson:** none yet. Phase 1 adds lessons with each feature.

### 2026-12-03 — C2 picked as "least bad"; 4 deeper C2 versions
- **Ali said:** "C2 — all shit but this is the best one". His paste had U1–U9 only (U6/U8 notes were his old saved ones); **U10–U14 and OK are not answered yet.**
- **Done** (same link): the looks are now C2 + 4 versions that change structure as well as colour:
  - **N1 Nile night · dark** (recommended): the whole app is dark, gold for "needs you".
  - **N2 Nile sand:** a deep-teal sidebar next to warm sand pages.
  - **N3 Nile glass:** frosted panels over a teal-to-gold glow, like Windows 11 Mica.
  - **N4 Nile gold:** a solid teal side, white pages, gold buttons.
  - Fixed: the window text colour now follows the theme.
- **Asked Ali:** screenshots of 1–3 apps or sites he finds beautiful, so the next round matches his taste.
- **Waiting on Ali:** an N pick or references; U10–U14 + OK.
- **Next step:** after OK, tick PLAN item 5 → Phase 1 item 1.
- **Lesson:** none yet.

### 2026-12-03 — New looks (Ali not impressed with T1–T5)
- **Done** (same link https://claude.ai/artifact/Jq24oavkUXVSojJ7mSDxkq): T1–T5 replaced by 6 full looks.
  - Each colours everything: a gradient side column, pages, lines, the "needs you" colour, the "working" colour and all 5 project colours, in light and dark (button contrast fixed for dark).
  - Each card has a mini app preview. "Preview on the app" re-colours the live prototype.
  - **C2 Nile at night is recommended:** deep teal + Egyptian gold, IBM Plex in matching Arabic and English.
- **Waiting on Ali:** a C pick + U6, U10–U14 + OK.
- **Next step:** after OK, tick PLAN item 5 → Phase 1 item 1.
- **Lesson:** none yet.

### 2026-12-03 — K2 prototype v4: Assistants (like Gems) with voice and follow-ups
- **Ali asked:** something like Gemini's Gems that he can also speak with, and that has follow-ups.
- **Done** (same link https://claude.ai/artifact/Jq24oavkUXVSojJ7mSDxkq): ✧ Assistants on the rail.
  - Each assistant has Talk / Setup / Follow-ups tabs.
  - **Setup:** name, instructions, knowledge files, voice, model team, allowed actions.
  - **Talk:** a mic button — listening → it transcribes → it answers aloud. Demo: a Turkish tense correction.
  - **Follow-ups:** set by the assistant or by Ali, toggles, "notify only, never act without asking"; also listed in "Follow-ups today".
  - Examples: Turkish tutor, Crane engineer, Quote checker, Attune support writer. Reachable from Ctrl+K and the order box.
  - Checklist lines U12–U14.
- **To research in Phase 1:**
  - A local text-to-speech engine with good Egyptian Arabic and Turkish voices; the licence matters less (personal use) but check it.
  - whisper.cpp for speech-to-text.
  - A scheduler for follow-ups (code, not the model).
- **Waiting on Ali:** T pick + U6, U10–U14 + OK. "Assistants" is a working name — he picks the final name.
- **Next step:** after OK, tick PLAN item 5 → Phase 1 item 1.
- **Lesson:** none yet.

### 2026-12-03 — K2 prototype v3: looks, order-anything box, Organizer chat
- **Ali answered:** U1–U5, U7, U8, U9 ✓. On U6: "use other colours/fonts/design, suggest". On U8: chat and sessions must redirect him to anything or do anything he orders, plus an Organizer chat that commands the other chats.
- **Done** (same link https://claude.ai/artifact/Jq24oavkUXVSojJ7mSDxkq):
  - "Pick a look": 5 themes with a live preview on the prototype — T1 Nile green, T2 Site yellow, T3 Graphite, **T4 Turquoise office (recommended; navy + turquoise, Rubik for both languages)**, T5 Midnight mint (dark only).
  - Every screen has a type box that takes orders. "open fleet", "افتح الموديلات" and "take me to the quote" were tested and open the right screen.
  - The Organizer chat is pinned in Chat. It moves chats into projects, starts sessions, summarises what's waiting and opens anything; delete asks first.
  - New checklist lines U10–U11; U6 changed.
- **Note for the build:** the command matcher in the mock-up is a demo (word match). In the app, the manager model understands orders; code does the actual navigation/actions.
- **Waiting on Ali:** the T pick, U6/U10/U11 and OK.
- **Next step:** after OK, tick PLAN item 5 → Phase 1 item 1.
- **Lesson:** none yet.

### 2026-12-03 — K2 prototype v2: All view, Chat, images
- **Ali asked:** something that combines everything, a chat place like Claude, and how to choose image generation.
- **Done:** same artifact updated (https://claude.ai/artifact/Jq24oavkUXVSojJ7mSDxkq, `mockups/workspace_k2_combined.html`):
  - An **All** icon at the top of the rail: needs-you, working and done across all projects, today's counts and recent files.
  - A **Chat** icon: a Claude-like chat with its own history, one centred column, no project needed.
  - **Images:** 3 ways — just ask (the manager routes to the image model, ~10 s swap), + Tools → Create an image (size/style/4 results on the type box), or /image.
  - New checklist lines U7–U9.
- **Open technical point:** the image model is not chosen yet. Earlier research says ComfyUI ROCm; memory must fit next to Flash-Next (82.2 GB) or swap. Test in Phase 1.
- **Waiting on Ali:** U1–U9 + OK; Attune's colours and fonts.
- **Next step:** after OK, tick PLAN item 5 → Phase 1 item 1.
- **Lesson:** none yet.

### 2026-12-03 — Ali picked K2; combined clickable prototype published
- **Ali said:** "K2 — make each thing smooth and each feature with its footprint and opens in a good way in the app".
- **Done:** `mockups/workspace_k2_combined.html` (https://claude.ai/artifact/Jq24oavkUXVSojJ7mSDxkq) is a clickable K2:
  - The project rail switches projects; each feature has its own icon, colour and screen (fleet table, models memory bar 82.2/96 GB, Turkish tense corrections, manuals with page sources, Attune support inbox).
  - Sessions have status dots, folded steps, a to-do list and an Allow/Don't card that writes to Activity.
  - Panel tabs slide; Ctrl+K search; 0.2 s transitions (off with reduce-motion); Arabic RTL toggle.
  - A "What I understood" checklist (U1–U6 + OK). Interpretation of "footprint" is U2 and of "smooth" is U3 — confirm with Ali.
- **Waiting on Ali:** his U1–U6 + OK answer; Attune's colours and fonts.
- **Next step:** once he ticks OK, tick PLAN item 5 and start Phase 1 item 1 (hidden engine service).
- **Lesson:** none yet (nothing built).

### 2026-12-03 — Ali rejected M1–M5; Claude Code–style workspace options
- **Ali said:** none of M1–M5. He wants it like Claude Code, but more organised, with no feature lost.
- **Done:** `mockups/main_screen_claude_code.html`, published at https://claude.ai/artifact/MvXaFkYLyVhedohe8YGK4e. It has 8 organising rules (projects, status dots + "Needs you" filter, folded steps, pinned to-do, one side panel with Preview/Files/Sources/Activity, ask-first cards, one type box with team/mode/attach and "/" skills, Ctrl+K search + status bar) and 5 layouts K1–K5. K2 (project rail + sessions + panel) is recommended. Logged in `MOCKUPS.md`.
- **Waiting on Ali:** his K picks + notes; Attune's colours and fonts.
- **Next step:** one combined mock-up + "What I understood" list → his OK → tick PLAN item 5.
- **Lesson:** none yet (nothing built).

### 2026-12-03 — Stack confirmed; main-screen mock-ups published
- **Decided:** Ali said "do what you see best", so the stack is confirmed. The table is in `PLAN.md` Phase 0 item 4 (ticked).
- **Done:** 5 main-screen layouts in `mockups/main_screen_options.html`, published at https://claude.ai/artifact/WgRqJFcoqK2Q7vBKEZh6pf. Each has a checkbox, a note box, "Copy my picks", and an Arabic RTL toggle. One crane-quote example runs through all of them: 3 × 18,000 + 6,000 = 60,000; VAT 8,400; total 68,400 EGP. Logged in `MOCKUPS.md`. M2 is recommended.
- **Waiting on Ali:** his picks from the page; Attune's colours and fonts (to apply to the chosen layout).
- **Next step:** after his pick, make one combined mock-up with a "What I understood" list, get his OK, then tick PLAN item 5.
- **Lesson:** none yet (nothing built).

### 2026-12-03 — Ali's Attune rules merged into CLAUDE.md
- **Done:** Ali shared his rules from Attune. The ones that fit are now in `CLAUDE.md`: a 10,000-case generator plus a held-out set; 4–6 mock-ups with checkboxes, notes and "Copy my picks"; "What I understood"; `MOCKUPS.md`; Arabic + English + light/dark in every change; archive instead of delete; lessons now include a picture and terms. New rule for reused open source: lock exact versions, keep a copy, auto-generate the licences screen.
- **Adapted:** the handoff file stays `HANDOFF.md` (not `NEXT_CHAT.md`). "Phone AND computer in every change" starts in Phase 3. "Real device at real speed" means the PX13 with real models.
- **Waiting on Ali:** confirm the stack (PLAN item 4).
- **Next step:** PLAN Phase 0 item 4.
- **Lesson:** none (rules only).

### 2026-12-03 — GitHub search done (PLAN Phase 0 item 3)
- **Done:** Five-part search for open-source starting points. Summary + one pick per area: `docs/GITHUB_SEARCH.md`. Full report: `reports/Super App open source starting points.md`. Notes: `research_notes/Super App open source starting points/`. PLAN item 3 ticked.
- **Key picks:** Jan's Tauri llama.cpp plugins + llama-server router (Vulkan); hf-hub downloads; Pydantic AI + semantic-router + own SQLite memory + own SKILL.md loader; Docling + SQLite FTS5/sqlite-vec + BGE-M3; PaddleOCR/QARI; whisper.cpp + sherpa-onnx; python-docx/XlsxWriter/python-pptx/WeasyPrint/pypdf; iroh for the phone.
- **Not done / blocked:** GitHub API was blocked, so no star counts. No open-source way to read AMD VGM on Windows; the app will measure it.
- **Waiting on Ali:** FULL_PLAN §15 decisions; confirm the stack (PLAN item 4).
- **Next step:** PLAN Phase 0 item 4 — confirm the stack and write the decision in PLAN.md; then item 5 (3–4 main-screen mock-ups).
- **Lesson:** none (research only).

### 2026-12-03 — Personal-use decision; Team P; 96 GB plan simplified
- **Decided by Ali:** personal use only, so he wants the strongest models.
- **Done:**
  - Team P is now recommended (`docs/MODELS.md`): Qwen3.8-Flash-Next GSQ-RCO IQ3_XXS (75.8 GB) + Jais-3-MoVA + embeddings.
  - Ling-3.2-air dropped (lower score, high hallucination).
  - The 96 GB plan is now one manual MyASUS step + automatic engine tries (ROCm → split mode), with code measuring speed.
- **Licence note:** Attune-facing features must use Apache/MIT models, not Flash-Next.
- **Waiting on Ali:** the FULL_PLAN §15 decisions; OK to start the GitHub search.
- **Next step:** PLAN Phase 0 item 3 (GitHub search).
- **Lesson:** none (planning).

### 2026-12-03 — Option B + 96 GB plan + model teams
- **Decided by Ali:**
  - **Option B:** no LM Studio testing; models install and are tested via the Super App only. PLAN Phase 0 item 1 is ticked.
  - Ali wants **the best models and all 96 GB used**, and teams as close to Claude as possible.
- **Done:** `docs/MODELS.md` has new sections: "Using all 96 GB" (6 ways around the Windows driver cap) and "Model teams" (A sellable max, B personal max, C safe fallback). PLAN Phase 1 has a new "memory probe" item.
- **Waiting on Ali:** The 6 open decisions in FULL_PLAN §15 (listed to him in chat).
- **Next step:** PLAN Phase 0 item 3 (GitHub search for starting points).
- **Lesson:** none (planning).

### 2026-12-03 — Full plan added to the repo
- **Done:**
  - Ali uploaded the complete plan → `docs/FULL_PLAN.md`; it is now the source of truth.
  - `PLAN.md` was rewritten to match its phases 0–6.
  - `CLAUDE.md` now says to read FULL_PLAN; README links it.
  - Added Jais-3-MoVA-36B-A4B (Apache-2.0, 22.4 GB, strong dialect score) to `docs/MODELS.md`.
- **Answered by the plan:**
  - The "Ask Claude" button = strengthener #8 (only with approval).
  - Models install from the app, no LM Studio (§2.1).
  - Tools, skills and learning (§5–6).
  - Attune's launch comes first (§1).
- **Waiting on Ali:** Test models in LM Studio now (option A) or wait for the app's Models screen (option B)? Also the 6 open decisions in FULL_PLAN §15.
- **Next step:** Finish Phase 0 item 1 (GPU memory test + first model), then the GitHub search.
- **Lesson:** none (planning).

### 2026-12-03 — Design decision: team of models + manager
- **Decided by Ali:**
  - A **manager model** (always loaded) routes each question to specialists: Arabic/vision, book search, and code tools for exact math, measurements and dates. It then combines the parts into one answer.
  - Ali also wants to install models **from the Super App itself** (hidden llama.cpp engine + a Models screen), not from LM Studio.
  - Model switching up to **~10 s** is acceptable.
- **Waiting on Ali:** A) test models in LM Studio now and reuse the files later, or B) wait for the Super App's Models screen.
- **Next step:** Record the design in PLAN.md Phase 1–2 once A/B is chosen.
- **Lesson:** none yet.

### 2026-12-03 — Gemini cross-check
- **Done:** Compared Ali's Gemini Deep Research report with ours and checked the new claims on HF. Results are in `docs/MODELS.md` → "Gemini cross-check".
- **Key change:** LM Studio bug #1790 is still open, and the cap may be ~48 GB (an AMD Vulkan driver limit), so gpt-oss-120b (63.4 GB) may fail on Vulkan. New candidate: Nemotron 3.5 Bolt 74B-A9B (24 GB at 2-bit, OpenMDW, no Arabic).
- **Next step:** Ali runs install steps 1–3. At step 7, test whether gpt-oss-120b loads on Vulkan; if not, try the ROCm runtime.
- **Lesson:** none (research only).

### 2026-12-03 — Licence and size re-check done
- **Done:**
  - Ali approved a new environment, **"SUPER-APP- research"**, that allows Hugging Face, arXiv, LM Studio, AMD and other research sites.
  - Licences and real file sizes were checked on Hugging Face; results are in `docs/MODELS.md` → "Re-check results".
  - Changes: Gemma 4 is Apache-2.0 ✅; Fanar-2 has a GGUF ✅; Baseer is non-commercial ❌ (use QARI-OCR); Ling-3.2-air Q4 is 71–80 GB (over the Windows cap).
- **Not done / blocked:** LM Studio bug #1790 status. github.com returns 403 to automated reads; Ali can open it in a browser.
- **Next step:** Ali runs install steps 1–3 from the report.
- **Lesson:** none (research only).

### 2026-12-03 — Deep model research (v3)
- **Done:** Five-part deep research. The notes are in `research_notes/PX13 local AI model setup/`, and the final report is in `reports/PX13 local AI model setup.md`. `docs/MODELS.md` is marked as superseded.
- **Key decisions (to confirm on the laptop):**
  - Daily mode at VGM 64 GB: Qwen3.6-35B-A3B + Gemma 4 + Qwen3-Embedding/Reranker, with Whisper.
  - Deep mode: gpt-oss-120b, or Qwen3.8-27B for coding.
  - Image mode: ComfyUI ROCm with Apache-only models.
  - Vulkan runtime.
- **Not done / blocked:** The research session couldn't open huggingface.co, amd.com or lmstudio.ai, so licences and sizes came from search summaries. Re-check the list at the end of the report.
- **Waiting on Ali:** Install order step 1–3 from the report (Adrenalin/LM Studio update, VGM 64 GB, then Qwen3.6-35B-A3B). Report tok/s and Arabic quality.
- **Next step:** Help Ali through the report's install order. Then build the ~50-prompt Egyptian Arabic test.
- **Lesson:** Lesson 2 still covers it.

### 2026-12-03 — Model research v2
- **Done:**
  - Ali confirmed that **security and apps are done** (this chat is right; the project handoff was older).
  - Redid the model research in `docs/MODELS.md`:
    - New big-brain pick: **Qwen3.8-Flash-Next**. Its licence is the Qwen Community License, so check it before company use.
    - Best Arabic: **Gemma 4 31B**.
    - Ling-3.2-air is on the watch list (no GGUF / LM Studio support yet).
- **Not done / blocked:** Step 5 (first model) isn't started yet.
- **Waiting on Ali:** Download Qwen3.6-35B-A3B in LM Studio with the current GPU memory setting, and report its tok/s and whether it handles Arabic + English.
- **Next step:** Install order in `docs/MODELS.md` §5. Then build the ~50-prompt Egyptian Arabic test.
- **Lesson:** Lesson 2 still covers it (MoE vs dense).

### 2026-12-03 — Context from the claude.ai project handoff (pasted by Ali)
- **Laptop:** ASUS ProArt PX13 HN7306EAC, **128 GB RAM confirmed** (124 GB usable), 1 TB SSD, **Windows 11 Home** (so "Device encryption", not BitLocker Pro). Device name `Alydibiky-px13`.
- **GPU memory:** MyASUS → "Memory Allocated to Integrated GPU". Currently 4 GB dedicated, shared up to 124 GB. **Agreed: test with LM Studio before changing it.**
- **Hibernation:** `hiberfil.sys` is ~50 GB. Turning it off frees the space; check with Ali first.
- **Input bug cause (solved):** an admin window was in front, and Windows blocks normal apps from controlling it (UIPI). The permanent fix (PowerToys run as admin + Mouse Without Borders "Use Service") is still to finish on both machines.
- **Still open from that handoff** (not covered in this repo's chat): Node.js, Python, Claude Code; Recall snapshots off, privacy toggles, Find my device, remove the MaxAI Chrome extension; AOC monitor settings; Wi-Fi set to Private; backups to the PC's 2 TB HDD.
- **Another model to test:** Ling-3.2-air (124B total / 5.5B active). The project chat rated it the strongest model that fits.
- **How Ali works:**
  - He sends photos of each screen; reply with exactly what to click.
  - Never ask for passwords, OTPs, recovery or security keys in chat.
  - Check with him before installing, paying, or changing security.
  - Admin (UAC) windows: Ali clicks them himself.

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
