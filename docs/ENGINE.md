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
| Windows job object (`winjob.rs`): server dies with the app | ✅ | type-checked for Windows only | must test: end the app in Task Manager → server gone |
| App window (`app/desktop/`, Tauri 2.13) | ✅ | ✅ real window on Linux: ready, self-repair after `kill -9`, not installed, clean close (109 ms, 0 left) | Windows test build (step 3) |
| Start with Windows | ❌ | — | Tauri autostart / Task Scheduler at log-on |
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
