# The hidden engine (PLAN Phase 1, item 1)

Code: `app/engine/` (Rust, no outside libraries). Run the tests with `cargo test --release` in that folder.
Ideas from llama-swap (MIT: unload least-recently-used models) and Jan's tauri-plugin-llamacpp (Apache-2.0: process lifecycle). No code copied.

## What it does
```
 Super App window ──asks──▶ Engine (supervisor) ──starts & watches──▶ llama-server (127.0.0.1 only)
                               │  every 2 s: GET /health
                               │  crash / no answer 3× → restart after 1 s, 2 s, 4 s … (max 30 s)
                               │  > 5 crashes in 10 min → stop, tell Ali in "What happened"
                               ├─ memory planner: which models to unload before loading one (exact MB)
                               └─ memory probe: Vulkan / ROCm / split → keep the fastest stable one
```

## Status
| Part | Built | Tested here (Linux) | Tested on the PX13 |
|---|---|---|---|
| Restart rules (`backoff.rs`) | ✅ | ✅ 10,000 + 10,000 held-out + 2,500 per run, 100 % | — |
| Memory planner (`memory.rs`) | ✅ | ✅ same, 100 % after 1 real bug fix; Team P real sizes | — |
| Probe chooser (`probe.rs`) | ✅ | ✅ same, 100 % | needs the real probe runs |
| Health check (`health.rs`) | ✅ | ✅ with the fake server | — |
| Supervisor (`supervisor.rs`) | ✅ | ✅ 8 real-process tests: healthy, crash loop, never healthy, hung, missing program, live hook, stop switch (also during a 30 s wait) | — |
| Status line (`status.rs`) | ✅ | ✅ 10,000 + held-out + 2,500, 100 % (shapes 91 %) | — |
| Windows job object (`winjob.rs`): server dies with the app | ✅ | ✅ real Windows test on GitHub's Windows machine | Ali: end the app in Task Manager → engine gone |
| App window (`app/desktop/`, Tauri 2.13) | ✅ | ✅ real window on Linux: ready, self-repair after `kill -9`, not installed, clean close (109 ms, 0 left) | Windows test build (step 3) |
| Start with Windows (`tauri-plugin-autostart` 2.7.0, flag `--background`, window hidden) + one copy only (`tauri-plugin-single-instance` 2.5.5) | ✅ | builds on Windows | Ali: restart the laptop → engine running, no window |
| Load / unload through llama-server router mode (`router.rs`, `http.rs`) | ✅ | ✅ generator 10,000 + held-out + 2,500 → 100 %; real llama-server (CPU) + 2 tiny models: load 409 ms, swap 713 ms (721 ms through the app), pinned protected, broken file reported | real sizes and the ~10 s swap with the big models |
| Run the probe (start each backend, measure tok/s) | ❌ | — | needs the PX13 |

## Findings so far
- **Bug found by the generator:** when loaded models already used more than the budget (e.g. after a driver update lowers usable memory), the planner could approve a plan that did not fit. Fixed by counting memory still used instead of "free" space. My first test oracle had the same mistake; it was corrected openly (comment in `tests/generators.rs`).
- **Team P reality check (exact MB):**
  - With the brain pinned (Flash-Next 75.8 GB + vision 0.9 GB) and 4 GB kept free, Jais (22.4 GB) and Gemma 4 (18.3 GB) **cannot** sit next to it.
  - To use them, the brain must be unloaded (a swap, ~10 s target) or the plan changes.
  - This must be measured on the laptop in the memory probe.

## The app window (step 1, 2026-12-03)
- `app/desktop/`: React + TypeScript screens (N5 look, Arabic RTL + English, light/dark) and a Tauri 2 Rust side (`src-tauri/`).
- The engine is found in this order: `SUPERAPP_LLAMA_SERVER` (development) → `<app data>/engine/llama-server.exe` → `<app folder>/engine/llama-server.exe`. If none exists, the screen says "Engine not installed yet".
- Settings for development: `SUPERAPP_LLAMA_ARGS` (extra server flags), `SUPERAPP_BUDGET_GB` (default 96).
- Run it here: `npm run dev` in `app/desktop`, then start `src-tauri/target/debug/superapp-desktop` with `SUPERAPP_LLAMA_SERVER` pointing at `app/engine/target/debug/fake_llama`.
- Tests: `cargo test` in `app/engine` and `app/desktop/src-tauri`; `npm test` in `app/desktop`; `npm run shot` for screenshots (EN/AR × light/dark, checks RTL and sideways scrolling).
- Known open points:
  - The status bar shows model memory as 0 until router load/unload exists (step 2).
  - Windows Mica glass is not switched on yet; it needs to be seen on the real PX13.
  - The app icon is a placeholder until Ali picks the name and icon.

## Models: load and unload (step 2, 2026-12-03)
- llama-server runs in **router mode**: `--models-dir <app data>/models --models-max 0 --no-models-autoload`.
  - The router's own unloading is switched off. The app's planner (`memory.rs`) is the only decider, because it knows which models are pinned and says an honest "no".
  - Without this, the router loads a model "anyway" when nothing is left to unload.
- `Manager::ensure_loaded(id)`:
  1. list the models (`GET /models`);
  2. plan;
  3. unload the planned models (`POST /models/unload`) and wait until each is unloaded;
  4. load (`POST /models/load`; it answers at once) and wait until the model is "loaded" or "failed".
- Size of a model: the router's own measurement (`memory.min`, graphics memory only) when it has one (GPU builds); otherwise the file size on disk. On the PX13 the measurement will be used. Unknown size → honest error, never "0".
- A model that is still loading counts as using memory and can't be unloaded halfway.
- Unknown status words from a future llama-server count as "using memory" (the safe guess).
- When the router is killed, its model processes close too: checked on Linux. On Windows they are in the same job object.
- llama.cpp used for tests: commit `75d911fff3e880fda4d5eadb3bba22bcebbb7293` (MIT), built for CPU. Test models: SmolLM2-135M/360M-Instruct Q4_K_M (Apache-2.0); SHA-256 checked against Hugging Face.
- Real-engine tests run when `SUPERAPP_REAL_LLAMA` and `SUPERAPP_REAL_MODELS` are set; otherwise they print SKIPPED.
- App commands: `models_list`, `model_load`, `model_unload` (they run off the screen thread). The status bar and the memory card show real loaded models and MB.
- Still open:
  - the Models screen with buttons (needs mock-ups first);
  - keeping our own copy of llama.cpp and shipping its licence with the installer;
  - who pins the brain model (a setting; for now `SUPERAPP_PINNED`).

## Windows build (step 3, 2026-12-03)
- `.github/workflows/windows.yml` runs on GitHub's Windows machine for every push to `claude/**` and `main`:
  1. downloads llama.cpp `b12966` (CPU zip for tests, Vulkan zip for the app), with SHA-256 locked;
  2. downloads the two test models, SHA-256 checked;
  3. runs every test **on real Windows**, including the real engine;
  4. puts the Vulkan engine inside the app (`src-tauri/engine/`, via `tauri.windows.conf.json`);
  5. builds the NSIS installer `Super App_0.1.0_x64-setup.exe` (20.8 MB) and uploads it.
- Windows results (run 47165015075): engine 8 + 3 + 9 tests, app host 8 tests, screens 16 → all pass. Real engine on Windows: load 413 ms, swap 1,708 ms (925 ms through the app). The job object test passed.
- Windows-only problems found by this build (all in test tools, fixed openly):
  1. the fake server's "hang" timer started before Windows had even started it;
  2. a stand-in crash time shorter than Windows' ~0.33 s start-up;
  3. a Linux-only `pgrep`;
  4. the engine folder was copied after the app tests that need it.
- The installer is **not signed** yet, so Windows SmartScreen warns ("Windows protected your PC"). Code signing is a later decision; it costs money.
- The local Windows check (`cargo clippy --target x86_64-pc-windows-gnu`) needs an `engine/` folder in `src-tauri` (create an empty one); the real build makes it.

## PX13 test of step 3 (2026-12-03)
- Installer, window, Arabic/English and themes: OK (Ali's photos).
- **Engine never ready:** in the app it closes ~3 s after every start (restarts 2 s, 4 s, 8 s …).
- Started **by hand** from a console with the app's exact arguments, the same engine runs fine: `listening on http://127.0.0.1:8799`. It took ~21 s before its second log line (Vulkan / backend loading).
- Started the app's way (no console, `CREATE_NO_WINDOW`) on GitHub's Windows machine (**no graphics chip**): healthy and stays up (test `shipped_engine_starts_like_in_the_app`).
- So the crash needs the PX13: likely graphics chip + no console. Not proven yet.
- Added: `engine.log` in `<app data>/logs/` (engine output + exit code, 2 MB rotation).
- Fixed on the way: the memory planner's saturating sum (see Lesson 7).
- **Start-up ladder (2026-12-03):** rung 0 normal → rung 1 without the job object → rung 2 CPU build (`engine-cpu/`, shipped in the installer). 2 start-up failures per rung; stays on a rung once ready; every rung starts in the engine's folder. Tests: 5 new supervisor tests + 1 host test. The build also starts the shipped CPU engine the app's way.
- `GGML_DISABLE_VULKAN` only works in static builds; the Windows release loads `ggml-vulkan.dll` dynamically, so the CPU fallback is a separate CPU build.
- **Compared with Jan (janhq/jan, Apache-2.0), which already starts llama.cpp on AMD Windows PCs:** same job object and no-window flag as ours; differences were (1) Jan pins the current folder to the engine's folder (llama.cpp loads every `ggml-*` file in the current folder, even foreign ones), and (2) Jan adds `CREATE_NEW_PROCESS_GROUP`. Both now match. Strongest suspect for the PX13 crash: the current folder (when Windows starts the app at login it is not the app's folder). Not proven until the PX13 runs it.


## Safe model downloads (`app/engine/src/download.rs`), 2026-12-03
For the agreed Models screen (`docs/MODELS_SCREEN.md`, U4).
- **Libraries:** `ureq` 3.5.2 (web client, HTTPS + redirects) and `sha2` 0.11.3 (SHA-256), both MIT OR Apache-2.0, pinned exactly.
- **Rules:**
  - bytes go to `<name>.part`; the real name appears only after the SHA-256 matches (one rename);
  - a dropped connection resumes from the last byte (HTTP Range); a server that ignores Range is handled (restart from 0, overwriting);
  - a wrong size from the server stops at once (probably another file); a wrong checksum deletes the `.part`;
  - Pause/Cancel keeps the `.part`, so the next start resumes;
  - free disk must cover the rest + 2 GB; 8 tries in a row without a new byte → stop and report;
  - an old wrong file under the real name is never trusted and never deleted early: it is replaced only by a checked file.
- **Tests** (`tests/download.rs`): a fake unreliable server (random failed connects, cuts mid-file, ignored Range, random read sizes, lies about the size, corrupt bytes; leftover half files, too-long half files, old wrong files; cancel then resume). Oracle: the file equals the source byte for byte, or the right error with no broken file under the real name. Main 10,000/10,000, held-out 10,000/10,000, sample 2,500 every run; shapes 91 %. Plus a real local web server that cuts the first answer: resumed and correct.
- **Mutation check:** 4 of 5 deliberate bugs caught (no restart when Range is ignored, no checksum, broken `.part` kept, size not checked: 233 to 586 failing cases). The 5th (not trimming the `.part` after a restart) changed no result, because the bytes are overwritten anyway; it stays as an extra safety line.


## Automatic model chooser (`app/engine/src/choose.rs`), 2026-12-03
For the agreed Models screen (U1 automatic + "use a model yourself", U2 fit check).
- **Split of work:** the manager model decides WHICH JOB a message is (fuzzy, later with the router). This code decides WHICH MODEL and WHAT TO UNLOAD (exact).
- **Rules:**
  1. Ali's own pick wins if downloaded; if it can't fit, the answer says why (never swapped for another silently). A pick that isn't downloaded falls back to automatic and says so (`manual_missing`).
  2. Otherwise the job's list in order, then the Brain's (general) list. The first model that is downloaded **and** fits (via the memory planner, which may unload least-recently-used, never pinned) is used.
  3. If the job's first choice is not downloaded, it is offered for download (asked first).
- **Tests** (`tests/choose.rs`): random teams (empty lists, duplicates), downloads, loaded and pinned models, memory sizes (HARD: near-overflow sizes), manual picks (including unknown ids). The oracle checks the rules on its own: feasibility, preference order, unload only unpinned, least recently used first, minimal, fits after. Main 10,000/10,000, held-out 10,000/10,000, sample 2,500; shapes 77 %; all 6 outcomes reached. Plus Ali's real Team P example (Jais fits: 72.8 + 22.4 = 95.2 of 96 GB).
- **Mutation check:** 5 of 5 deliberate bugs caught (manual swapped silently, fit not checked, no Brain fallback, always "Best", no download hint: 155 to 2,860 failing cases).


## Model list (`app/engine/catalog/team_p.json`, `src/catalog.rs`), 2026-12-03
- **What:** Team P's 6 models (brain, jais, search, rerank, coder, gemma), each with jobs, licence (English + Arabic note) and every file with its exact size and SHA-256, **pinned to a Hugging Face commit**. Read from the HF API (`/api/models/<repo>` and `/tree/main?recursive=1`); how in `catalog/README.md`.
- **Real sizes:** brain 67.33 GB (2 parts + vision file), jais 22.37, search 4.28 + rerank 0.64, coder 21.98, gemma 19.52 (with vision).
- **Licence note:** the brain's quant repo says Apache-2.0, but its base model is Qwen Community 1.0; the stricter one is shown (fine for Ali's own use).
- **Folders:** download to `<data>/downloads/<id>/`, then one rename to `<data>/models/<id>/` only when every file has the exact size and was SHA-256-checked, with no stray files. llama.cpp b12966 router rules: multi-file models in their own folder, vision files start with `mmproj`; the engine sees new models after a restart.
- **Rules checked when reading the list:** ids are folder-safe and unique; commit 40 hex; SHA-256 64 lower-case hex; size > 0; plain `.gguf` paths (no `..`); one main file or a complete set of parts; at most one vision file; licence note in both languages; helpers exist.
- **Tests** (`tests/catalog.rs`): Ali's real list (sizes add up, one pinned model, every job has a model); 10,000 + 10,000 + 2,500 randomly broken lists (15 kinds of break; every broken one refused, every valid one accepted); 10,000 random folder states for "installed" and "move in" (all 8 situations reached); **online: all 9 files match Hugging Face's own size and SHA-256** (run by hand, `--ignored`). Shapes are counted as kinds of break (22), not 60 %: the variety is in the breaks, reported openly.
- **Found by the generator:** a list with only "part 2 of 2" was accepted → refused now, with its own test. **Test bug fixed openly:** a stray `!` mislabelled the "two vision files" case.
- **Mutation check:** 5 of 5 deliberate bugs caught (SHA not checked, parts not checked, stray files moved in, size ignored, path not checked).
