# Open-source desktop local-LLM apps and llama.cpp engine managers (as of 2026-12-03)

Target stack: Windows desktop app, Tauri + React/TypeScript + Python sidecar + llama.cpp + SQLite, on AMD Ryzen AI Max+ 395 (Strix Halo, gfx1151, 128 GB unified memory).

Method note: licences were checked by downloading each repo's LICENSE file directly from raw.githubusercontent.com on 2026-12-03 (HEAD branch). Activity data comes from web search snippets, changelogs and third-party sites, because github.com and api.github.com were not reachable; star counts were mostly not obtainable and are listed as gaps.

## Summary comparison table

| Repo | What it does | Licence (checked 2026-12-03) | Usable for code reuse? | Activity | Windows + AMD | What we could reuse |
|---|---|---|---|---|---|---|
| [janhq/jan](https://github.com/janhq/jan) | Tauri 2 desktop chat app with bundled llama.cpp engine | Apache-2.0 (relicensed from AGPL in May 2025) | YES | Very active: v0.8.0 (May 2026), v0.8.2 (Jun 2026); HEAD tauri.conf.json says 0.8.8 | Windows 10+, NVIDIA/AMD/Intel; engine variants cpu/vulkan/cuda/hip | Best fit. `tauri-plugin-llamacpp` (Rust process manager for llama-server), `tauri-plugin-hardware` (GPU/VRAM detection via Vulkan/NVML), model-load planning (GPU layers/ctx from VRAM), router-mode support, OpenAI/Anthropic proxy, React web-app UI patterns |
| [mostlygeek/llama-swap](https://github.com/mostlygeek/llama-swap) | Go single-binary proxy that hot-swaps models behind one OpenAI/Anthropic endpoint | MIT | YES | Active (nightly containers, many recent issue numbers >1200) | Windows amd64 binaries; WinGet; works with any llama-server build (Vulkan/ROCm) | Run as-is as engine manager (TTL unload, groups/swap matrix, preload hooks, `/running`, unload API, web UI). Ideas for our own Python/Rust manager |
| [lemonade-sdk/lemonade](https://github.com/lemonade-sdk/lemonade) | AMD-backed local AI server (C++), OpenAI/Anthropic/Ollama APIs, MSI installer, multi-backend (llama.cpp Vulkan/ROCm, NPU, etc.) | Apache-2.0 | YES | Very active: v10.8 (Jun 2026), 11.7, 11.9 (Sep 2026) | Best AMD story: Windows MSI; Vulkan + ROCm (gfx1151) on Windows; NPU backends | Run as background service; LRU multi-model with pinning, `max_loaded_models`; backend recipe system; prebuilt gfx1151 binaries |
| [lemonade-sdk/llamacpp-rocm](https://github.com/lemonade-sdk/llamacpp-rocm) | Nightly llama.cpp builds with ROCm 7 for gfx1151 etc., Windows + Ubuntu | MIT | YES | Build dated 2026-08-22 seen | Windows gfx1151 ROCm | Download/bundle these binaries; copy the CI build recipe |
| [ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp) | The engine; `llama-server` now has router mode (multi-model) | MIT | YES | Extremely active (b9xxx–b10xxx builds in 2026) | Windows Vulkan + HIP builds | Router mode (`--models-dir`, `--models-max`, `/models/unload`) may remove need for a separate proxy |
| [ollama/ollama](https://github.com/ollama/ollama) | Go server wrapping llama.cpp/ggml with model registry, tray app | MIT | YES (code), but different engine layer | Very active (0.30.x in 2026) | Windows; Vulkan backend (default state disputed) | Architecture ideas: scheduler, keep_alive TTL, model registry, tray service |
| [mudler/LocalAI](https://github.com/mudler/LocalAI) | Go OpenAI-compatible multi-backend server | MIT | YES | Active (docs pages on VRAM management) | Mainly Linux/Docker; Windows weaker (unverified) | VRAM-management/watchdog ideas |
| [lmstudio-ai/lms](https://github.com/lmstudio-ai/lms) | CLI for LM Studio | MIT (CLI only) | CLI only; LM Studio app itself is closed-source | Active | Windows; Vulkan (AMD blog features it) | TTL/auto-evict API design ideas only |
| [Mintplex-Labs/anything-llm](https://github.com/Mintplex-Labs/anything-llm) | RAG/agent workspace app; Docker + desktop | MIT | YES | Active | Windows desktop (Electron, not Tauri) | RAG/document workspace patterns, agent UI, vector DB integration |
| [danny-avila/LibreChat](https://github.com/danny-avila/LibreChat) | Web multi-provider chat UI (server) | MIT | YES | Active (2026 copyright) | Web app, no desktop | Chat UI patterns (React), conversation branching, presets |
| [ItzCrazyKns/Perplexica](https://github.com/ItzCrazyKns/Perplexica) | Local AI search engine | MIT | YES | Active (2026 copyright) | Web/Docker | Search+cite UX ideas |
| [nomic-ai/gpt4all](https://github.com/nomic-ai/gpt4all) | Qt desktop chat app with LocalDocs | MIT | YES | Uncertain: last release v3.10.0 (dated Feb 2025 per my knowledge; one wiki says Feb 2026) — looks stagnant | Windows; Vulkan (Kompute) | LocalDocs RAG ideas; Qt/C++ so little direct code reuse |
| [CherryHQ/cherry-studio](https://github.com/CherryHQ/cherry-studio) | Electron multi-provider desktop chat client | AGPL-3.0 | NO (flag) | Active (v2.2.6 in package.json) | Windows; Electron 45 | UI ideas only (look, not code) |
| [open-webui/open-webui](https://github.com/open-webui/open-webui) | Web chat UI | "Open WebUI License" (BSD-3-based + branding clause) | NO for us (flag: branding-retention restriction) | Very active | Web/Docker | UI ideas only |
| [LostRuins/koboldcpp](https://github.com/LostRuins/koboldcpp) | Single-exe llama.cpp fork with UI | AGPL-3.0 | NO (flag) | Active | Windows single exe, Vulkan | Ideas only (single-exe packaging) |
| [oobabooga/text-generation-webui](https://github.com/oobabooga/text-generation-webui) | Gradio web UI, many backends | AGPL-3.0 | NO (flag) | Active | Windows portable builds | Ideas only |
| Msty (msty.app) | Desktop chat app | Closed source (not verified this session) | NO | n/a | Windows | UX ideas only |
| LM Studio (lmstudio.ai) | Desktop app + server | Closed source app | NO | Active | Windows Vulkan; AMD partner | UX + "guardrails"/TTL design ideas only |

## Which desktop chat apps on llama.cpp are Tauri-based and permissively licensed? Has Jan changed licence?

### Takeaway
Jan is the only major desktop local-LLM chat app that is both Tauri-based and permissively licensed (Apache-2.0 since May 2025); it is the strongest starting point and already contains Rust Tauri plugins for llama-server process management and GPU/VRAM detection. Cherry Studio, koboldcpp and text-generation-webui are AGPL; Open WebUI has a custom licence with a branding clause; AnythingLLM and GPT4All are MIT but Electron/Qt, not Tauri.

### Cited Findings
- Jan's current LICENSE file (fetched 2026-12-03) reads "Copyright 2025 Menlo Research ... Licensed under the Apache License, Version 2.0" — [Jan LICENSE](https://raw.githubusercontent.com/janhq/jan/HEAD/LICENSE)
- Jan announced the change from AGPL to Apache-2.0 in May 2025, saying AGPL made it hard for teams to use it; some commenters questioned whether all ~72 contributors consented (opinion, not resolved) — [r/LocalLLaMA "Jan is now Apache 2.0"](https://redlib.ssps.io/r/LocalLLaMA/comments/1ksjkhb/jan_is_now_apache_20)
- Jan's README says it requires Rust (for Tauri), bundles a llama.cpp engine built with Ninja + clang-cl on Windows, and picks engine variants via `JAN_ENGINE_VARIANT` (`cpu`, `vulkan`, `metal`, `cuda12`, `cuda13`, `hip`/`rocm`); supports Windows 10+ with NVIDIA/AMD/Intel Arc GPUs — [Jan README](https://raw.githubusercontent.com/janhq/jan/HEAD/README.md)
- Jan's `src-tauri/plugins/tauri-plugin-llamacpp` crate is Apache-2.0, "Tauri plugin for managing Jan LlamaCpp server processes and model loading"; uses tokio, random bearer tokens for the worker on an OS-assigned port, and depends on `tauri-plugin-hardware` — [Cargo.toml](https://raw.githubusercontent.com/janhq/jan/HEAD/src-tauri/plugins/tauri-plugin-llamacpp/Cargo.toml)
- Jan's `tauri-plugin-hardware` (v0.8.3, Apache-2.0) is "for hardware information and GPU monitoring" and uses `sysinfo`, `vulkano`/`ash` (Vulkan device queries), `nvml-wrapper`, and `libloading` on Windows — [Cargo.toml](https://raw.githubusercontent.com/janhq/jan/HEAD/src-tauri/plugins/tauri-plugin-hardware/Cargo.toml)
- Jan HEAD `tauri.conf.json` shows productName Jan, version 0.8.8, Tauri v2 schema, frontend at `../web-app/dist` — [tauri.conf.json](https://raw.githubusercontent.com/janhq/jan/HEAD/src-tauri/tauri.conf.json)
- Jan v0.8.0 (22 May 2026) added llama.cpp Router Mode, Multi-Token Prediction (bundled llama.cpp b9193+), per-model reasoning toggle; reverted KV cache default to f16 — [Jan changelog v0.8.0](https://www.jan.ai/changelog/2026-05-22-jan-v0.8.0)
- Jan v0.8.2 (Jun 2026) detects AMD GPUs and offers a HIP (ROCm) llama.cpp backend on Linux, ranked above Vulkan when VRAM suffices — [Jan changelog v0.8.2](https://www.jan.ai/changelog/2026-06-01-jan-v0.8.2)
- Jan moved GPU-layer / context-length / offload planning (`planModelLoad`, `isModelSupported`) into Rust in `tauri-plugin-llamacpp`, with improved usable-VRAM logic for unified-memory systems (via a third-party mirror of Jan's repo) — [mirror commit](https://git.biohazardvfx.com/Nicholai/jan/commit/11b3a60675fea113a60b9a1c9f95eaecdf38aba6)
- Jan's proxy to llama.cpp supports the Anthropic Messages API format (Jan 2026) — [Jan changelog 2026-01-27](https://www.jan.ai/changelog/2026-01-27-jan-unified-ui-anthropic-api)
- Cherry Studio is AGPL-3.0 ("Community Edition is governed by the standard GNU AGPL-3.0"; separate commercial licence offered) and is Electron (package.json: electron 45.2.2, version 2.2.6) — [Cherry Studio LICENSE](https://raw.githubusercontent.com/CherryHQ/cherry-studio/HEAD/LICENSE), [README](https://raw.githubusercontent.com/CherryHQ/cherry-studio/HEAD/README.md), [package.json](https://raw.githubusercontent.com/CherryHQ/cherry-studio/HEAD/package.json)
- Open WebUI uses the "Open WebUI License", a BSD-style licence with an added clause forbidding removal/alteration of "Open WebUI" branding (with an exception tied to a number of end users) — [Open WebUI LICENSE](https://raw.githubusercontent.com/open-webui/open-webui/HEAD/LICENSE)
- AnythingLLM is MIT and ships a desktop app for Mac/Windows/Linux — [LICENSE](https://raw.githubusercontent.com/Mintplex-Labs/anything-llm/HEAD/LICENSE), [README](https://raw.githubusercontent.com/Mintplex-Labs/anything-llm/HEAD/README.md)
- GPT4All is MIT (Copyright 2023 Nomic) — [LICENSE.txt](https://raw.githubusercontent.com/nomic-ai/gpt4all/HEAD/LICENSE.txt)
- GPT4All: one wiki claims v3.10.0 released 25 Feb 2026 and ~77,400 stars; 2026 reviews say it has been surpassed by Ollama/LM Studio — [aiwiki](https://www.aiwiki.ai/wiki/gpt4all), [mljourney review](https://mljourney.com/gpt4all-review-2026-is-it-still-worth-using/)
- koboldcpp is AGPL-3.0 — [koboldcpp LICENSE.md](https://raw.githubusercontent.com/LostRuins/koboldcpp/HEAD/LICENSE.md)
- text-generation-webui is AGPL-3.0 — [LICENSE](https://raw.githubusercontent.com/oobabooga/text-generation-webui/HEAD/LICENSE)
- LibreChat is MIT (Copyright 2026) — [LICENSE](https://raw.githubusercontent.com/danny-avila/LibreChat/HEAD/LICENSE)
- Perplexica is MIT (Copyright 2026) — [LICENSE](https://raw.githubusercontent.com/ItzCrazyKns/Perplexica/HEAD/LICENSE)
- LM Studio's `lms` CLI repo is MIT (the LM Studio app itself is not in that repo) — [lms LICENSE](https://raw.githubusercontent.com/lmstudio-ai/lms/HEAD/LICENSE)

### Inferences
- Forking Jan wholesale is possible (Apache-2.0 requires keeping NOTICE/attribution), but Jan is large; the most valuable, separable pieces are the two Rust Tauri plugins (`tauri-plugin-llamacpp`, `tauri-plugin-hardware`). Lifting those into our Tauri app would give us llama-server lifecycle + VRAM detection without writing from scratch. Keep Apache NOTICE and note source per CLAUDE.md.
- The contributor-consent question on Jan's relicensing is a residual legal risk; low for borrowing small pieces (most plugin code was written after May 2025 by Menlo staff), but worth noting.
- Cherry Studio, Open WebUI, koboldcpp, text-gen-webui: look at for UI ideas only; do not copy code.
- GPT4All's "Feb 2026" date conflicts with my prior knowledge that v3.10.0 shipped Feb 2025; treat GPT4All as likely stagnant.

### Gaps
- Star counts and exact last-release dates for most repos (github.com/api blocked).
- Msty licence not verified this session (believed closed-source/proprietary).
- Whether Jan's Windows build ships a ROCm/HIP llama.cpp backend (v0.8.2 note says Linux only for HIP).

## Engine management: which can run as a Windows background service, auto-restart, load/unload by TTL, and route to multiple models?

### Takeaway
Three permissive options cover this: (1) llama.cpp's own `llama-server` router mode (MIT) now does multi-model routing and load/unload in one process tree; (2) llama-swap (MIT, Go, single binary, Windows builds, WinGet) adds TTL unload, groups/concurrent models, preload hooks and a web UI; (3) Lemonade (Apache-2.0, C++, Windows MSI service) adds LRU multi-model with pinning plus the best AMD (Vulkan/ROCm gfx1151/NPU) backend coverage. None of the three is itself a Windows Service manager — wrap with Shawl/NSSM or have our Tauri app supervise the process.

### Cited Findings
- llama-server router mode: start without `-m` to enter router mode; discovers GGUFs from cache or `--models-dir`, or presets from `--models models.ini`; `--models-max N` caps loaded models; `--models-autoload`/`--no-models-autoload`; requests routed by `model` field; each model is a child llama-server on an ephemeral 127.0.0.1 port; `POST /models/unload`, `/models/unload-all` — [glukhov.org router mode](https://glukhov.org/llm-hosting/llama-cpp/llama-server-router-mode/), [DeepWiki llama.cpp router](https://deepwiki.com/ggml-org/llama.cpp/6.3-router-mode-and-model-management), [dev.to unload-all](https://dev.to/rosgluk/unload-all-llamacpp-router-models-without-restarting-8dj)
- Known bug report: concurrent loads can exceed `--models-max` because the LRU check is unsynchronised (fix status unverified) — [llama.cpp issue #20137](https://github.com/ggml-org/llama.cpp/issues/20137)
- llama.cpp is MIT — [LICENSE](https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/LICENSE)
- llama-swap: MIT; "Built in Go ... zero dependencies ... one binary and one configuration file"; works with any OpenAI/Anthropic-compatible server (llama.cpp + forks, vllm, stable-diffusion.cpp, ComfyUI...); features `ttl` automatic unloading, concurrent models via swap-matrix DSL, preload `hooks`, `/running`, `POST /api/models/unload[/:model_id]`, `POST /api/models/pause`, `/upstream/:model_id`, real-time web UI with playground; Windows amd64 release binaries; WinGet install (community-maintained) — [llama-swap LICENSE.md](https://raw.githubusercontent.com/mostlygeek/llama-swap/HEAD/LICENSE.md), [README](https://raw.githubusercontent.com/mostlygeek/llama-swap/HEAD/README.md)
- llama-swap nightly unified containers exist for CUDA 12/13 and Vulkan — [README](https://raw.githubusercontent.com/mostlygeek/llama-swap/HEAD/README.md)
- Lemonade: Apache-2.0; "Lemonade Server installs a service" exposing OpenAI, Anthropic and Ollama APIs; Windows install via `lemonade.msi` — [Lemonade LICENSE](https://raw.githubusercontent.com/lemonade-sdk/lemonade/main/LICENSE), [README](https://raw.githubusercontent.com/lemonade-sdk/lemonade/main/README.md), [Windows install doc](https://raw.githubusercontent.com/lemonade-sdk/lemonade/main/docs/guide/install/windows.md)
- Lemonade backend table: llamacpp `vulkan` (AMD iGPU/dGPU) and `rocm` on Windows+Linux; `loom` (hrx) for Strix Halo gfx1151 on Windows+Linux; `flm` and `ryzenai-llm` NPU backends (Windows); Strix-Halo-specific forks `nathanw` and `halobox` and `llamacpp-hrx` are Linux-only — [README](https://raw.githubusercontent.com/lemonade-sdk/lemonade/main/README.md)
- Lemonade multi-model: LRU eviction with `max_loaded_models` / `--max-loaded-models` (−1 disables), per-model-type LRU caches, pinning (`lemonade pin/unpin`), and per-request override via `/api/v1/load` — [Lemonade multi-model docs](https://lemonade-server.ai/docs/guide/multi-model/), [DeepWiki load/unload](https://deepwiki.com/lemonade-sdk/lemonade/5.4-loading-and-unloading-models)
- Lemonade 11.9 (Sep 2026) added experimental llamacpp-hrx backend for gfx1100/gfx1151, Linux only — [Phoronix](https://www.phoronix.com/news/Lemonade-11.9-ROCm-HRx)
- Lemonade dropped Electron in 10.3, becoming ~10x smaller — [Phoronix](https://phoronix.com/news/amd-lemonade-10.3)
- Phoronix Oct 2026 benchmark: Vulkan still faster than ROCm for llama.cpp in Lemonade — [Phoronix review](https://www.phoronix.com/review/lemonade-vulkan-rocm/2)
- lemonade-sdk/llamacpp-rocm: MIT; ROCm builds for gfx1151, gfx1150, gfx110X, gfx120X... for Windows and Ubuntu; a build dated 2026-08-22 — [LICENSE](https://raw.githubusercontent.com/lemonade-sdk/llamacpp-rocm/HEAD/LICENSE), [repo](https://github.com/lemonade-sdk/llamacpp-rocm)
- Ollama is MIT — [LICENSE](https://raw.githubusercontent.com/ollama/ollama/HEAD/LICENSE). Ollama on Windows has a Vulkan backend, but sources conflict on whether it is on by default (one says default-on in 0.30; another tested on 0.30.6 says set `OLLAMA_VULKAN=1`) and when it arrived (0.12.6 vs 0.12.11) — [webscraft](https://webscraft.org/en/blog/ollama-030-scho-novogo-gguf-vulkan-llamacpp-i-tool-calling); contradicted by [administrator.de](https://administrator.de/tutorial/ollama-amd-radeon-890m-gpu-beschleunigung-ryzen-ai-678152.html)
- LocalAI is MIT and documents VRAM management — [LICENSE](https://raw.githubusercontent.com/mudler/LocalAI/HEAD/LICENSE), [LocalAI VRAM docs](https://localai.io/docs/advanced/vram-management/)
- LM Studio documents TTL and auto-evict for its API (closed app; design reference) — [LM Studio docs](https://lmstudio.ai/docs/app/api/ttl-and-auto-evict)
- Windows service wrappers: Shawl wraps any program as a Windows service (program only needs to handle Ctrl-C), per-service log file; NSSM monitors and restarts child processes — [Shawl README](https://github.com/mtkennerly/shawl/blob/master/README.md), [NSSM usage](https://nssm.cc/usage)

### Inferences
- Simplest robust design for Super App: Tauri app (or a tiny service via Shawl) supervises ONE engine manager process. Choose between: (a) llama-server router mode directly (fewest moving parts, MIT, Jan already uses it), or (b) llama-swap in front of llama-server (more mature TTL/groups/UI), or (c) Lemonade as a separate install (best AMD backend coverage incl. NPU, but larger and its own service/installer).
- Recommendation to test in Phase 0: llama-server router mode + Vulkan build first; keep llama-swap as fallback if router-mode TTL/eviction is insufficient (router mode has `--models-max` LRU but TTL idle-unload was not confirmed in sources).
- Auto-restart: none of the engines restart themselves after a crash; Shawl/NSSM or our own supervisor (Jan's Rust plugin pattern) must do it.

### Gaps
- Whether llama-server router mode supports idle TTL unload (only `--models-max` and manual unload were confirmed).
- Lemonade's Windows service behaviour (true Windows Service vs tray app at login) not confirmed from primary docs.
- Exact latest release numbers/dates for llama-swap, Ollama, LocalAI.

## Projects handling the Windows AMD Vulkan memory limit or detecting VRAM/VGM

### Takeaway
AMD says Adrenalin 25.8.1+ lets Vulkan llama.cpp on Windows use the full 96 GB VGM on a 128 GB Ryzen AI Max+ 395, but users still report ~64 GB ceilings and per-buffer allocation-limit errors. Jan's `tauri-plugin-hardware` (Vulkan/NVML queries) and its Rust load planner are the reusable permissive code for VRAM detection; no project found that explicitly works around the Windows cap.

### Cited Findings
- AMD: Variable Graphics Memory upgrade in Adrenalin 25.8.1 WHQL lets Ryzen AI Max+ 395 (128 GB) run up to 128B-parameter models in Vulkan llama.cpp on Windows, using up to 96 GB VGM — [AMD blog](https://www.amd.com/en/blogs/2025/amd-ryzen-ai-max-upgraded-run-up-to-128-billion-parameter-llms-lm-studio.html), [AMD VGM FAQ](https://www.amd.com/en/blogs/2025/faqs-amd-variable-graphics-memory-vram-ai-model-sizes-quantization-mcp-more.html)
- AMD has a driver release note specifically about Ryzen AI Max+ 395 Vulkan llama.cpp — [AMD RN 25.10 RC24](https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-25-10-RC-24-RYZEN-AI-MAX-395-VULKAN-LLAMA.html)
- A Framework Desktop user reports llama.cpp maxing out at 64 GB VRAM on Windows — [Framework community](https://community.frame.work/t/maxed-out-minimax-m2-5-on-framework-desktop/80639)
- "Requested buffer size exceeds device memory allocation limit" Vulkan error even when the device reports ~123 GB (Linux RADV) — [llama.cpp issue #15120](https://github.com/ggml-org/llama.cpp/issues/15120)
- ROCm users report only half of unified memory usable on Strix Halo — [Level1Techs](https://forum.level1techs.com/t/rocm-can-only-use-half-of-the-unified-memory-on-my-strix-halo/253152); AMD ROCm docs have a Strix Halo system-optimisation page — [ROCm docs](https://rocm.docs.amd.com/en/docs-7.2.0/how-to/system-optimization/strixhalo.html)
- Jan `tauri-plugin-hardware` uses vulkano/ash/NVML/sysinfo for GPU monitoring; Jan's planner computes usable VRAM with special handling for unified memory — [Cargo.toml](https://raw.githubusercontent.com/janhq/jan/HEAD/src-tauri/plugins/tauri-plugin-hardware/Cargo.toml), [mirror commit](https://git.biohazardvfx.com/Nicholai/jan/commit/11b3a60675fea113a60b9a1c9f95eaecdf38aba6)
- Lemonade can free VRAM based on idle time and global GPU memory pressure (third-party summary) — [DeepWiki](https://deepwiki.com/lemonade-sdk/lemonade/5.4-loading-and-unloading-models)
- Lemonade fixed AMD APU model streaming in a 2026 RC (title only seen) — [Phoronix](https://www.phoronix.com/news/Lemonade-2026.40-RC)

### Inferences
- Our app should: (1) detect GPU heap size via Vulkan (copy Jan's approach), (2) check Adrenalin driver version ≥ 25.8.1 and warn, (3) show the VGM setting to Ali with guidance, (4) compute layer/ctx fits in code (deterministic) with a safety margin, since per-buffer allocation limits can fail even below reported VRAM.
- The ~64 GB reports may be from older drivers or VGM not set to 96 GB — unconfirmed.

### Gaps
- No open-source project found that reads AMD VGM setting directly on Windows.
- Whether Windows Vulkan maxAllocation limits are hit for single tensors in very large models on Strix Halo is not confirmed.

## Tauri sidecar patterns for bundling llama-server.exe and a Python sidecar

### Takeaway
Tauri v2 `externalBin` bundles each sidecar as `name-<target-triple>.exe` (e.g. `llama-server-x86_64-pc-windows-msvc.exe`); llama.cpp DLLs must ship beside it; PyInstaller sidecars need custom spec files and Windows UTF-8 env vars; NSIS reinstall can silently fail to replace a running sidecar, so kill sidecars pre-install. Jan avoids the plain sidecar by building llama.cpp itself and managing it from a Rust plugin; some apps download llama-server on first run instead of bundling.

### Cited Findings
- Tauri sidecar docs: configure `bundle.externalBin`; binary file must carry the target-triple suffix (from `rustc -vV`); call via `sidecar("name")` without path/suffix — [Tauri v2 sidecar docs](https://v2.tauri.app/develop/sidecar), [dev.to moonproxy lessons](https://dev.to/chenxxpro/bundling-a-cli-binary-as-a-tauri-v2-sidecar-architecture-and-lessons-from-building-moonproxy-21n3)
- Tutorial bundling `llama-server` as a Tauri sidecar — [Medium: Building Local LM Desktop Applications with Tauri](https://medium.com/@dillon.desilva/building-local-lm-desktop-applications-with-tauri-f54c628b13d9); Rust+Tauri+llama.cpp private app — [dev.to](https://dev.to/santoshpremi/building-a-private-ai-desktop-app-with-rust-tauri-and-llamacpp-13ha)
- Tauri + FastAPI + PyInstaller: `--onefile` crashed loading models due to missing llama.cpp DLLs; fixed with custom spec collecting dynamic libs/hidden imports; Windows encoding crash fixed via `PYTHONUTF8`/`PYTHONIOENCODING` — [aiechoes Substack](https://aiechoes.substack.com/p/building-production-ready-desktop)
- Tauri v2 NSIS: PyInstaller sidecar not replaced on same-version reinstall if still running (no version resource); workaround: pre-install hook that kills sidecar — [tauri issue #15134](https://github.com/tauri-apps/tauri/issues/15134)
- Jan builds the llama.cpp engine as part of `tauri-plugin-llamacpp(build)`, relocates build tree to avoid Windows MAX_PATH, and spawns workers on OS-assigned ports with CSPRNG bearer tokens — [Jan README](https://raw.githubusercontent.com/janhq/jan/HEAD/README.md), [Cargo.toml](https://raw.githubusercontent.com/janhq/jan/HEAD/src-tauri/plugins/tauri-plugin-llamacpp/Cargo.toml)
- Tauri ships a Node.js sidecar guide as an official pattern — [Tauri sidecar-nodejs](https://v2.tauri.app/ja/learn/sidecar-nodejs/)

### Inferences
- For Super App: bundle Python sidecar via PyInstaller `--onedir` (not onefile, faster start, fewer DLL issues) as `externalBin`; download llama-server Vulkan/ROCm builds at first run into app data (keeps installer small, lets us swap Vulkan vs lemonade ROCm builds), supervised from Rust. Bind to 127.0.0.1 with a random token (Jan pattern) for safety.

### Gaps
- No single open-source reference app found that bundles BOTH llama-server.exe and a PyInstaller Python sidecar in Tauri.
- Code-signing/Defender false-positive behaviour for PyInstaller sidecars not researched.
