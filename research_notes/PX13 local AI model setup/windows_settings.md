# Windows 11 + LM Studio settings for local LLMs on ASUS ProArt PX13 (HN7306EAC, Ryzen AI Max+ 395, Radeon 8060S, 128 GB) — as of Dec 2026

Research method note: run on 2026-12-02. Direct page fetches to notebookcheck.net, amd.com, jdhodges.com and lmstudio.ai were blocked by this session's network policy, so findings for those sites come from search-result excerpts, not full page reads. GitHub pages and raw.githubusercontent.com could be fetched and were read in full. Findings from Linux-only testing are marked **[Linux]**.

## 1. GPU memory allocation (VGM / "Memory Allocated to GPU"): MyASUS vs Adrenalin vs BIOS; 96 GB dedicated vs small dedicated + shared; 2026 Windows changes

### Takeaway
On a 128 GB Strix Halo machine you can set up to 96 GB as dedicated GPU memory (in MyASUS, or in AMD Adrenalin's Variable Graphics Memory setting). On this chip, dedicated and shared memory are the same physical LPDDR5X and run at the same speed, so the split mostly changes how much memory a model can use and how it loads, not tokens/sec. On Windows there is an unresolved 2026 bug: llama.cpp (Vulkan) allocations stop at about 48–64 GB even with 96 GB set. So setting 96 GB does not reliably let you load models bigger than about 60 GB.

### Cited Findings
- AMD: Ryzen AI Max+ can be configured with up to 96 GB dedicated graphics memory and 112 GB total GPU-addressable memory. AMD says "the highest performance can be unlocked by limiting workloads to 96GB." — [AMD blog: Run up to 128B LLMs on Windows with LM Studio](https://www.amd.com/en/blogs/2025/amd-ryzen-ai-max-upgraded-run-up-to-128-billion-parameter-llms-lm-studio.html)
- The 96 GB VGM option on Windows arrived with Adrenalin 25.8.1 WHQL. AMD's demo used the Vulkan llama.cpp runtime in LM Studio (0.3.21b4) on a ROG Flow Z13. GPT-OSS 120B MXFP4 needs about 61 GB and "fit effortlessly" in 96 GB. — [AMD blog](https://www.amd.com/en/blogs/2025/amd-ryzen-ai-max-upgraded-run-up-to-128-billion-parameter-llms-lm-studio.html); [AMD GPT-OSS blog](https://www.amd.com/en/blogs/2025/how-to-run-openai-gpt-oss-20b-120b-models-on-amd-ryzen-ai-radeon.html)
- AMD's VGM FAQ example: a 128 GB system ships with 512 MB dedicated. Windows also shares about half of RAM with the GPU, so the GPU can address about 64.3 GB in total. AMD recommends the 96 GB setting for the highest-quality (largest) models. — [AMD VGM FAQ](https://www.amd.com/en/blogs/2025/faqs-amd-variable-graphics-memory-vram-ai-model-sizes-quantization-mcp-more.html) (excerpt via search)
- MyASUS path: Device Settings → General → Power & Performance → Memory Allocated to GPU → Shared Memory Size. The default is **Auto**. ASUS warns that large allocations can make the system lag, and that features vary by model. — [ASUS FAQ 1051790](https://www.asus.com/support/faq/1051790/); [ASUS FAQ 1045651](https://www.asus.com/support/faq/1045651/)
- Notebookcheck on the PX13: on the 128 GB configuration, up to 96 GB can be assigned to the GPU, leaving 32 GB for the system. The 64 GB SKU tops out at 48 GB. Memory "is usually allocated automatically," but you can set a fixed amount. — [Notebookcheck news: up to 96 GB VRAM](https://www.notebookcheck.net/Asus-releases-new-13-inch-laptop-globally-with-up-to-96-GB-VRAM.1253561.0.html) (excerpt)
- Adrenalin route: in the Performance → Tuning panel, set Variable Graphics Memory to "Custom" to pick a size, then make sure LM Studio GPU offload is at max. — [jdhodges VRAM allocation guide](https://www.jdhodges.com/blog/amd-strix-halo-vram-allocation-ryzen-ai-max-395/) (excerpt via search; page fetch blocked)
- Speed: AMD's ROCm docs say Strix Halo has no performance gap like discrete GPUs, where dedicated VRAM is much faster than system memory. Shared and dedicated memory run at the same speed. — [AMD ROCm docs: Strix Halo system optimization](https://rocmdocs.amd.com/en/develop/how-to/system-optimization/strixhalo.html) (excerpt; covers ROCm/Linux, but the hardware fact is OS-independent)
- **Windows bug (open):** LM Studio issue #1790, opened 13 Apr 2026. Windows 11, LM Studio 0.4.11, Adrenalin 26.3.1, Vulkan runtime v2.13.0, VGM 96 GB. Loading Nemotron Super 120B fails at about 64 GB. One commenter's allocator test failed beyond about 48 GB even with 96 GB assigned. `vulkaninfo` reported a heap of about 80 GB at VGM 1 GB and about 105 GB at VGM 96 GB, but that memory could not actually be allocated. Commenters think the cause is in the driver or llama.cpp, not LM Studio itself, because transformers and llama.cpp on Windows behave the same way. The issue was reported to AMD via Adrenalin. It is still open with no maintainer reply; last activity was 17 Jun 2026. — [GitHub lmstudio-bug-tracker #1790](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/1790)
- Related llama.cpp issue (Nov 2025): with 64 GB set in UMA, models above 64 GB give "device out of memory" and never spill into Windows shared memory. — [llama.cpp #17122](https://github.com/ggml-org/llama.cpp/pull/17122) (excerpt)
- llama.cpp's reported device memory (`ggml_backend_dev_memory`) counts dedicated memory only, so tools can under-report what Vulkan can use. — [llama.cpp #16092](https://github.com/ggml-org/llama.cpp/issues/16092) (excerpt)
- LM Studio's ROCm runtime does not see the shared/unified pool when the BIOS GPU allocation is set to Auto. It sees only the small dedicated slice. — [lmstudio-ai/lms #589](https://github.com/lmstudio-ai/lms/issues/589) (excerpt)
- A blog reports that the problem of the Vulkan driver preferring shared memory over VRAM (which made large models spill or crash) was caused by an old AMD driver, and was fixed in Adrenalin 26.2.2 or later. This is a single source. — [lilting.ch: Qwen 3.5 failed on 8060S due to outdated driver](https://lilting.ch/en/articles/qwen35-cpu-llama-server-experiment); [lilting.ch: Strix Halo VRAM optimization](https://lilting.ch/en/articles/strix-halo-vram-memory-optimization) (excerpts)
- On a Ryzen AI 300 (not Strix Halo) laptop, AMD measured a 22% average uplift on Llama 3.2 1B after enabling VGM 16 GB. This is AMD's own number on different hardware. — [AMD llama.cpp on Ryzen AI 300 blog](https://www.amd.com/en/blogs/2024/accelerating-llama-cpp-performance-in-consumer-llm.html) (excerpt)
- **[Linux]** On Linux the GPU memory ceiling comes from the kernel TTM page limit, not VGM. Many Linux guides leave BIOS at 512 MB–2 GB dedicated and raise the TTM limit instead. — [AMD ROCm docs](https://rocmdocs.amd.com/en/develop/how-to/system-optimization/strixhalo.html); [strix-halo-llamacpp](https://github.com/Nathanw1014/strix-halo-llamacpp) (excerpts)

### Inferences
- Practical PX13 setting: use **MyASUS or Adrenalin Custom VGM**, not Auto, if you want LM Studio to see a large pool. Use about 64 GB as the everyday setting: it leaves about 64 GB for Windows and apps, and covers models up to about 60 GB, which is all that Windows reliably allocates today. Use 96 GB only when you need it, and test whether the model actually loads. Both MyASUS and Adrenalin set the same firmware VGM value. The PX13 has no separate end-user BIOS option documented in the sources found.
- Because shared and dedicated memory run at the same speed on this chip, the gap between "96 GB dedicated" and "small dedicated + shared" shows up in what loads and how big the model can be, not in tokens/sec. No controlled Windows benchmark confirms this.
- Keep Adrenalin current (26.2.2 or later at minimum), because the shared-memory placement bugs were driver-related.

### Gaps
- No controlled Windows benchmark found comparing 512 MB/Auto against 64 GB or 96 GB VGM for LM Studio speed.
- Whether Adrenalin builds after 26.3.1 (mid/late 2026) fixed the 48–64 GB allocation cap. Issue #1790 shows no fix as of June 2026. Nothing later was found.
- No evidence found of a Windows 11 OS-level unified-memory change in 2026 (e.g., WDDM changes affecting iGPU shared memory). Couldn't confirm either way.
- The PX13-specific MyASUS dropdown values (exact steps, e.g. Auto/4/8/16/32/48/64/96) were not confirmed. ASUS pages were seen only as excerpts.

## 2. Vulkan vs ROCm llama.cpp runtimes in LM Studio on Windows (gfx1151)

### Takeaway
On Windows, use **Vulkan** in LM Studio. It works without extra setup, generates tokens about as fast as or faster than ROCm, and drops far less at long context. ROCm can process long prompts faster (mainly measured on Linux, often with tuned builds), but on Windows it has known load and memory-detection bugs on gfx1151.

### Cited Findings
- **[Linux]** kyuz0 llama-bench, Qwen3-30B-A3B UD-Q4_K_XL, short context: Vulkan RADV pp512 755 / tg128 85.1 t/s; Vulkan AMDVLK 742 / 81.8; ROCm 651–659 / 64–68. At depth 130,560 tokens: RADV pp 17.2 / tg 12.5; AMDVLK 10.8 / 3.5; ROCm untuned pp 40.6 / tg 5.0; ROCm tuned 51.1 / 13.3, "the best long-context results of any backend." Use `-fa 1` for long context. Use `--mmap 0`, because mmap loading is "moderately slower with Vulkan and catastrophically slower for ROCm." — [kyuz0 strixhalo-homelab llamacpp-performance.md](https://raw.githubusercontent.com/kyuz0/strixhalo-homelab/HEAD/AI/llamacpp-performance.md)
- **[Linux, likely]** Level1Techs "Strix Halo LLM inference notes": ROCm is faster at empty context (about 46 vs 32 t/s), but drops 64% at full context against Vulkan's 12% drop. MTP recovers most of ROCm's loss. — [Level1Techs thread](https://forum.level1techs.com/t/strix-halo-llm-inference-notes/249466/9) (excerpt)
- In matched runs, ROCm was about 21% faster at prompt processing and Vulkan about 25% faster at token generation. Another source puts Vulkan's decode lead at 10–19%. — [vdf.ai Strix Halo guide](https://vdf.ai/blog/strix-halo-local-llm/); [visorcraft strix-halo-llm-perf](https://github.com/visorcraft/strix-halo-llm-perf) (excerpts)
- **[Linux]** Phoronix (ROCm 7.0): Vulkan was much faster than ROCm HIP at pp512 on Strix Halo. A later Phoronix Lemonade test showed ROCm with lower latency in some cases. — [Phoronix ROCm 7.0 Strix Halo](https://www.phoronix.com/review/amd-rocm-7-strix-halo/3); [Phoronix Lemonade ROCm vs Vulkan](https://www.phoronix.com/review/lemonade-vulkan-rocm/2)
- Guidance: Vulkan matches or beats ROCm for token generation at normal context and works in LM Studio with no setup. Switch to ROCm only for faster prompt processing on long inputs. — [codersera Strix Halo 2026 guide](https://codersera.com/blog/amd-strix-halo-ryzen-ai-max-local-llm-setup-2026/) (excerpt)
- Windows stability: a community page lists LM Studio on Windows as "Vulkan works (ROCm broken on gfx1151)". The page is undated, possibly January 2026. — [whylucian softab rocm-support](https://whylucian.github.io/softab/docs/rocm-support.html). An LM Studio bug report says the ROCm runtime fails to load models correctly on Windows. — [lmstudio-bug-tracker #1395](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/1395). The ROCm runtime also misreads memory when VGM is Auto. — [lms #589](https://github.com/lmstudio-ai/lms/issues/589)
- Vulkan has failed too: LM Studio 0.4.6 on Windows crashed with Qwen 3.5 on both backends; this was later traced to an outdated AMD driver. — [lilting.ch](https://lilting.ch/en/articles/qwen35-cpu-llama-server-experiment) (excerpt)
- **[Linux]** AMDVLK has a 2 GiB single-buffer limit. RADV is the more stable Vulkan driver. Windows uses AMD's own proprietary Vulkan driver, not RADV. — [Level1Techs/kyuz0 toolbox notes via search](https://forum.level1techs.com/t/strix-halo-llm-inference-notes/249466/9) (excerpt)

### Inferences
- Most published Strix Halo backend benchmarks are from Linux (RADV/AMDVLK). Windows uses AMD's proprietary Vulkan driver, so the Linux RADV long-context advantage may not carry over exactly to Windows.
- Recommended default on the PX13: LM Studio runtime "Vulkan llama.cpp", kept updated. Try ROCm only for workloads with very long prompts (RAG or document summarization), and check that it loads correctly and sees memory.

### Gaps
- No 2026 Windows-only benchmark comparing Vulkan and ROCm runtimes inside LM Studio on gfx1151 was found.
- The current (Dec 2026) state of LM Studio's ROCm runtime on Windows gfx1151 was not confirmed.

## 3. LM Studio load/server settings

### Takeaway
Set all layers to GPU, flash attention on, mmap off, and symmetric KV cache quantization (q8_0 for both K and V) for long context. Use MTP speculative decoding (stable since 0.4.14) on models that ship MTP heads. Note that parallel requests (default 4 slots) multiply KV-cache memory. Run headless with llmster / `lms daemon up` or the app's "run as service on login" option.

### Cited Findings
- GPU offload: use `-ngl 999` (all layers to GPU). — [kyuz0](https://raw.githubusercontent.com/kyuz0/strixhalo-homelab/HEAD/AI/llamacpp-performance.md); AMD advises maxing GPU offload in LM Studio. — [jdhodges via search](https://www.jdhodges.com/blog/amd-strix-halo-vram-allocation-ryzen-ai-max-395/)
- Flash attention: "almost always want" it for long context; small-context speed may dip slightly. **[Linux]** — [kyuz0](https://raw.githubusercontent.com/kyuz0/strixhalo-homelab/HEAD/AI/llamacpp-performance.md). ROCm's prefill (MMQ) advantage fades after 16K, where flash attention dominates. — [strix-benchmarks](https://strix-benchmarks.vercel.app/) (excerpt)
- KV cache: a common Strix Halo setup is `--flash-attn auto --cache-type-k q8_0 --cache-type-v q8_0` at 32–64K context. — [Framework community](https://community.frame.work/t/qwen3-8-please-share-your-t-s-any-quant/84405) (excerpt). On the Vulkan backend, **mixed K/V quantization types** (q8_0/f16, q4_0/q8_0, etc.) "either timed out at 32K or showed severe prefill degradation". Avoid them. — [strix-benchmarks (122B MoE, Vulkan)](https://strix-benchmarks.vercel.app/) (excerpt)
- mmap: turn it off (`--no-mmap`). It is slower to load on Vulkan and much slower on ROCm. **[Linux]** — [kyuz0](https://raw.githubusercontent.com/kyuz0/strixhalo-homelab/HEAD/AI/llamacpp-performance.md). When loads fail on Windows, the workarounds reported were lowering the dedicated slice and turning off mmap and "keep model in memory". — [search summary of lilting.ch / runaihome](https://www.runaihome.com/blog/hip-out-of-memory-amd-local-ai-fix-2026/) (excerpt; weak evidence)
- Speculative decoding: classic draft-model speculative decoding has existed since LM Studio 0.3.10. — [LM Studio 0.3.10 blog](https://www.lmstudio.ai/blog/lmstudio-v0.3.10). **MTP** (multi-token prediction) speculative decoding went stable in **LM Studio 0.4.14 (22 May 2026)**. It needs llama.cpp engine 2.15.0 or later and a manual toggle, and is aimed at models with built-in MTP heads (e.g., Qwen 3.6). — [LM Studio 0.4.14 changelog](https://lmstudio.ai/changelog/lmstudio-v0.4.14); [aiweekly](https://aiweekly.co/alerts/lm-studio-adds-native-mtp-speculative-decoding). Known gap: Gemma MTP drafter files are treated as standalone draft models, which crashes the KV cache. — [lmstudio-bug-tracker #2229](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/2229) (excerpt)
- MTP on Strix Halo: one blog found MTP faster than DFlash speculative decoding on a Gemma 31B. — [sleepingrobots BeeLlama DFlash](https://sleepingrobots.com/dreams/beellama-dflash-strix-halo) (title/excerpt). MTP "recovers most" of ROCm's long-context loss. — [Level1Techs](https://forum.level1techs.com/t/strix-halo-llm-inference-notes/249466/9)
- Parallel requests: LM Studio 0.4.0 (28 Jan 2026) added continuous batching (llama.cpp `n_parallel`). The **Max Concurrent Predictions** setting defaults to **4**, and extra requests queue. — [LM Studio parallel requests docs](https://lmstudio.ai/docs/app/advanced/parallel-requests); [0.4.0 blog](https://lmstudio.ai/blog/0.4.0). A bug: when loading via the SDK/REST with K/V cache quantization, the setting falls back to the default of 4 concurrent predictions, which adds VRAM pressure. — [search excerpt, lmstudio GitHub](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/2024)
- JIT / TTL / Auto-Evict: JIT-loaded models have a default TTL of 60 minutes, which can be set per request with the `ttl` field. Auto-Evict is on by default and keeps at most one JIT-loaded model in memory (toggle it under Developer → Server Settings). `lms load <model> --ttl 3600` sets the TTL from the CLI. Models loaded with `lms load` have no TTL by default (third-party summary). `lms unload --all` unloads everything. — [LM Studio TTL & auto-evict docs](https://lmstudio.ai/docs/developer/core/ttl-and-auto-evict); [DeepWiki summary](https://deepwiki.com/lmstudio-ai/docs/2.1-model-management-and-lifecycle). Bugs: after TTL expiry the same model sometimes loads twice, doubling RAM use. Models loaded via LM Link/mobile skip Auto-Evict. — [lmstudio-bug-tracker #2051](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/2051) (excerpt)
- Headless: since 0.4.0, the standalone daemon **llmster** is the recommended headless mode (installed via PowerShell on Windows, started with `lms daemon up`). The alternative is the desktop app running headless "as a service on login". The official boot-time service guide covers Linux systemd only. On Windows, a third-party tool (AlwaysUp) can run llmster.exe as a service under the user's account, so it can find its private Node.js. — [LM Studio headless docs](https://lmstudio.ai/docs/developer/core/headless); [llmster docs](https://lmstudio.ai/docs/developer/core/headless_llmster); [AlwaysUp guide](https://www.coretechnologies.com/products/AlwaysUp/Apps/RunLMStudioWindowsService/)

### Inferences
- Context length vs memory: each parallel slot needs its own share of KV cache, so 4 slots × long context can use more memory than the weights do. For a single-user app, set Max Concurrent Predictions to 1–2 unless you need concurrency.
- For a background service at startup on Windows Home, the simplest supported route is LM Studio's "run on login" headless option, or a Task Scheduler "at log on" task running `lms daemon up`. A true pre-login Windows service needs a third-party wrapper.
- "Keep model in memory" pins weights in system RAM. On a unified-memory APU this may duplicate memory use, so turn it off for very large models. This is supported only by the weak evidence above.

### Gaps
- No Windows Strix Halo benchmark of q8_0 vs q4_0 vs f16 KV at 32K–128K context was found.
- The official list of MTP-supported models in LM Studio was not found.
- No official Windows-service instructions for llmster were found.

## 4. Running multiple models at once

### Takeaway
LM Studio can keep several models loaded at once, but by default JIT Auto-Evict keeps only one JIT-loaded model. Turn it off and load models explicitly with `lms load` (optionally with `--ttl`) to keep several resident. Total memory = sum of each model's weights + KV cache × parallel slots. On Windows, assume about 48–64 GB is safely usable by the GPU until the allocation bug is confirmed fixed.

### Cited Findings
- Auto-Evict (default on) keeps at most one JIT-loaded model. Turn it off to keep several. Per-model TTL auto-unloads idle models. — [LM Studio TTL & auto-evict docs](https://lmstudio.ai/docs/developer/core/ttl-and-auto-evict)
- Parallel slots default to 4 per model, and continuous batching shares the model. — [LM Studio parallel requests docs](https://lmstudio.ai/docs/app/advanced/parallel-requests)
- Windows allocation ceiling of about 48–64 GB despite VGM 96 GB. — [#1790](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/1790)
- Duplicate load after TTL expiry can double memory use. — [#2051](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/2051) (excerpt)

### Inferences
- Example budget at VGM 64 GB: a ~20–35 GB main model (e.g., a 30B MoE at Q4), plus a ~5–10 GB small/fast or embedding model, plus KV caches. Tune parallel slots down to stay under budget. It is unknown whether the ~64 GB Windows cap applies per process or per allocation; the reports describe single-model loads.
- Each model loaded by the same LM Studio engine shares the GPU's compute, so running models at the same time splits throughput.

### Gaps
- No measurements were found of multi-model concurrency throughput on Strix Halo under Windows.
- Whether the 48–64 GB Windows cap is per allocation, per process, or global is not documented.

## 5. PX13 thermals / power (Creator Hub modes, throttling, battery, fan noise)

### Takeaway
The PX13 power modes are Silent/Whisper (about 50/40 W), Standard (about 65/55 W) and Performance (about 85 W burst / 70 W sustained). Under long combined loads the 395 PX13 holds about 70 W for about 8 minutes, then settles at about 60–61 W. Expect about 50–53 dB(A) of fan noise in Performance mode. No published LLM benchmarks on battery were found.

### Cited Findings
- Notebookcheck PX13 2026 (Ryzen AI Max+ 388, same chassis and power modes as the 395): Silent 50/40 W, Standard 65/55 W, Performance 85/70 W. Fan noise was 40.4 / 47.5 / 50.1 dB(A). In the stress test, power dropped 85 → 70 → about 60 W at about 64 °C. Performance mode was used for benchmarks. — [Notebookcheck PX13 2026 review](https://www.notebookcheck.net/AMD-Strix-Halo-with-32-GB-RAM-for-1899-Asus-ProArt-PX13-2026-Convertible-Review.1352377.0.html) (excerpt)
- Notebookcheck GoPro Edition (Ryzen AI Max+ 395, 128 GB): under combined CPU+GPU load the chip runs at 70 W for about 8 minutes, then about 61 W. Fans reached 53.2 dB(A). The spec sheet lists 85 W PL2 / 70 W PL1. — [Notebookcheck GoPro Edition review](https://www.notebookcheck.net/AMD-Strix-Halo-128-GB-RAM-in-a-13-inch-convertible-Asus-ProArt-PX13-GoPro-Edition-Review.1232755.0.html); [HN7306EA spec page](https://www.notebookcheck.net/Asus-ProArt-PX13-HN7306EA.1241082.0.html) (excerpts)
- TechPowerUp measured 49 dBA in Performance mode. A secondhand summary cites 40.3 / 47.2 / 53.4 dB(A). — [TechPowerUp PX13 noise](https://www.techpowerup.com/review/asus-proart-gopro-edition-px13/11.html); [illgaming](https://illgaming.net/asus-proart-px13-review/)
- The battery is about 70–73 Wh. One reviewer estimates 3–5 h for creative work. Reviewers disagree on battery life. — [ultrabookreview PX13 GoPro](https://www.ultrabookreview.com/74980-asus-proart-px13-gopro-review/); [search summary](https://www.bestlaptop.deals/articles/asus-proart-px13-review)
- **[Mostly desktop Strix Halo]** "120W usually wins for 7B+ models": higher power limits help prompt processing. — [visorcraft strix-halo-llm-perf](https://github.com/visorcraft/strix-halo-llm-perf) (excerpt). The PX13 caps at 70 W sustained, so expect lower prompt-processing speed than 120 W mini-PCs.

### Inferences
- Token generation on Strix Halo is mostly limited by memory bandwidth (LPDDR5X-8000, 256-bit), so it should drop less than prompt processing when power falls from 70 to 60 W, or to Standard mode. Prompt processing is compute-bound and drops more. This is inferred from general LLM behaviour, not measured on the PX13.
- For long LLM sessions: plug in and use Performance mode for speed, or Standard for a quieter (about 47 dB) and cooler machine at a modest prompt-processing cost.
- Battery Care 80% (MyASUS charge limit) only caps how full the battery charges. It should not affect performance while plugged in. No source was found that measured this.

### Gaps
- No published PX13 LLM tokens/sec figures for plugged vs battery, or per power mode.
- Unplugged power limits for the PX13 were not found.
- No evidence was found on whether Battery Care 80% changes power limits.
- Long LLM-run throttling curves for the PX13 specifically (as opposed to Cinebench/stress tests) were not found.
