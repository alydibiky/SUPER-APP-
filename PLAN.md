# Super App — build plan

Tick items as they're done (`- [x]`). Work on the first unticked item.

## Phase 0 — Foundations (no visible app yet)
- [ ] Finish the PX13 setup (security, apps, LM Studio, a first model working).
- [x] Research the best local models that fit 128 GB today: chat, coding, vision, Arabic. → `docs/MODELS.md` (still to do: our own Egyptian-Arabic test on the laptop).
- [ ] Search GitHub for open-source starting points: Tauri + llama.cpp desktop chat apps, model managers, QR phone pairing. Compare their licences.
- [ ] Choose the stack. Write the decision and its reasons here.
- [ ] Mock-ups: 3–4 options for the main screen (chat + command bar + sidebar). Ali picks one.

## Phase 1 — The engine behind the scenes
- [ ] The engine runs as a background service: starts with Windows and restarts itself if it crashes.
- [ ] Models load and unload automatically, and the right ones stay in memory.
- [ ] Hardware check (RAM / GPU memory) → picks and downloads the right models, with a progress bar that can resume.
- [ ] "What happened" activity log.
- [ ] Automatic backups to the PC's HDD or an external SSD.

## Phase 2 — The app Ali sees
- [ ] One installer (.exe / .msi) and a 3-screen first-run wizard (language → what it's for → "Get ready").
- [ ] Main chat and command bar (shortcut key), in Arabic and English, right-to-left ready, with Attune's look.
- [ ] Auto-router: picks the model, skill and module for each request. Everything technical goes under "Advanced".
- [ ] Asks before risky actions: delete, send, pay, install.

## Phase 3 — Phone link
- [ ] "Connect phone" → QR code → paired and encrypted.
- [ ] Works at home over Wi-Fi and away through a built-in secure tunnel.
- [ ] Phone: chat, voice notes, photos, files. Requests wait in a queue while offline.

## Phase 4 — Modules (one at a time, mock-ups first)
- [ ] Sign documents (ideas from SignuDoc, MIT licence).
- [ ] Interior-design studio: kitchen builder → photo placement → photo/video to 3D → house drawings to 3D → smart designer → guided 12-step workflow. Details are in `docs/PRINCIPLES.md` §6.
