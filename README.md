# Super App

Ali's personal local-AI app for the **ASUS ProArt PX13** (Ryzen AI Max+ 395, 128 GB), with a phone link.

- **Everything runs on the laptop.** The AI models run offline, and the hard parts stay hidden behind a clean, simple app.
- **One installer**, a 3-screen first-run wizard, and one button to connect the phone.
- **Same look as Attune.** Arabic and English, right-to-left ready.

## Where things are
| File | What it is |
|---|---|
| `CLAUDE.md` | Rules for every coding session. Read it first. |
| `HANDOFF.md` | The note each session leaves for the next: done, blocked, next step. |
| `docs/FULL_PLAN.md` | The complete plan: every feature, the models, skills, learning, tools, modules, phases. |
| `PLAN.md` | The build phases with ticks. Work on the first unticked item. |
| `docs/PRINCIPLES.md` | The experience principles and saved ideas: SignuDoc and the interior-design studio. |
| `docs/GITHUB_SEARCH.md` | Which open-source projects we reuse for each part, and their licences. |
| `docs/MODELS.md` | Which AI models run on the PX13, for which job, and how to set them up. |
| `docs/MAIN_SCREEN.md` | The agreed main-screen design to build. |
| `MOCKUPS.md` | Every mock-up page shown to Ali and what he picked. |
| `docs/ENGINE.md` | The hidden engine: what it does, what's built and tested. |
| `docs/TEST_STEP3_PX13.md` | Ali's 8-step test of the first Windows installer. |
| `.github/workflows/windows.yml` | Builds and tests the Windows installer on GitHub. |
| `app/engine/` | The engine's code and tests (Rust). |
| `app/desktop/` | The app window: React screens + Tauri (Rust) side that runs the engine. |
| `docs/LESSONS.md` | One short lesson for every feature or fix, so Ali learns while we build. |

## Status
Phase 0 done. Phase 1: engine, app window, model load/unload and the Windows installer are built and tested (`docs/ENGINE.md`). See `PLAN.md`.
