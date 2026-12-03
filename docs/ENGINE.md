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
| Supervisor (`supervisor.rs`) | ✅ | ✅ 5 real-process tests: healthy, crash loop, never healthy, hung, missing program | — |
| Start with Windows | ❌ | — | Tauri autostart / Task Scheduler at log-on |
| Load / unload through llama-server router mode | ❌ | — | API to be checked against the real llama-server build |
| Run the probe (start each backend, measure tok/s) | ❌ | — | needs the PX13 |

## Findings so far
- **Bug found by the generator:** when loaded models already used more than the budget (e.g. after a driver update lowers usable memory), the planner could approve a plan that did not fit. Fixed by counting memory still used instead of "free" space. My first test oracle had the same mistake; it was corrected openly (comment in `tests/generators.rs`).
- **Team P reality check (exact MB):**
  - With the brain pinned (Flash-Next 75.8 GB + vision 0.9 GB) and 4 GB kept free, Jais (22.4 GB) and Gemma 4 (18.3 GB) **cannot** sit next to it.
  - To use them, the brain must be unloaded (a swap, ~10 s target) or the plan changes.
  - This must be measured on the laptop in the memory probe.
