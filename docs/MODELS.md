# AI models for the PX13 — research and setup (v2, 3 Dec 2026)

> **⚠️ Superseded by the deep research (v3):** `reports/PX13 local AI model setup.md`. Where they conflict, v3 wins. The main changes:
> - **gpt-oss-120b** is the big brain. Qwen3.8-Flash-Next is dropped: ~97–115 GB, and its licence blocks AI-assistant businesses.
> - GPU memory is set to **64 GB daily**, because of a Windows bug (LM Studio #1790) that caps loads at ~48–64 GB.
> - Ling-3.2-air now has GGUFs, so it moves to "test".
> - Gemma 4 handles Arabic + vision.
> - Qwen3-Embedding + Reranker are used for RAG.
> - Images: Apache-only models (Qwen-Image-2512, Qwen-Image-Edit-2511, Z-Image Turbo).

## ✅ Re-check results (read from Hugging Face, 3 Dec 2026)
Licences come from each model page's licence field. Sizes are the real file sizes (GB).

| Model | Licence | Commercial? | Real file sizes |
|---|---|---|---|
| Qwen3.6-35B-A3B (unsloth MTP GGUF) | Apache-2.0 | ✅ | UD-Q4_K_M 22.7 · Q6_K 30.0 |
| gpt-oss-120b (ggml-org GGUF) | Apache-2.0 | ✅ | MXFP4 63.4 |
| Gemma 4 31B-it (unsloth GGUF) | **Apache-2.0** | ✅ | Q4_K_M 18.3 · Q6_K 25.2 |
| Gemma 4 26B-A4B-it (unsloth GGUF) | **Apache-2.0** | ✅ | UD-Q4_K_M 16.9 · Q6_K 23.2 |
| Qwen3.8-27B (unsloth GGUF) | Apache-2.0 | ✅ | UD-Q4_K_M 16.6 · UD-Q6_K 22.0 |
| Qwen3-Coder-Next (unsloth GGUF) | Apache-2.0 | ✅ | Q4_K_M 48.5 |
| **Fanar-2-27B-Instruct** (mradermacher GGUF) | Apache-2.0 | ✅ | Q4_K_M 16.5 · Q6_K 22.2 (**a GGUF exists now**) |
| Ling-3.2-air (bartowski GGUF) | MIT | ✅ | IQ4_XS 71.1 · Q4_K_M 80.4 (**above the ~64 GB Windows cap**) |
| Qwen3.8-Flash-Next (unsloth GGUF) | Qwen Community 1.0 | ⚠️ see below | UD-IQ4_XS 93.7 · UD-Q4_K_XL 111.3 |
| Nemotron 3.5 Super VL (unsloth GGUF) | OpenMDW-1.1 | check | UD-Q4_K_XL 86.9 |
| Cohere Transcribe Arabic 07-2026 | Apache-2.0 (gated: auto-accept) | ✅ | 4.1 · community GGUF Q4_K_M 1.6 |
| Qwen3-Embedding-4B (official GGUF) | Apache-2.0 | ✅ | Q8_0 4.3 |
| Qwen3-Reranker 0.6B / 4B | Apache-2.0 | ✅ | 1.2 / 8.0 |
| BGE-M3 | MIT | ✅ | — |
| QARI-OCR v0.3 (2B) | Apache-2.0 | ✅ | 4.4 |
| **Baseer (Misraj)** | **CC-BY-NC-SA-4.0** | ❌ **non-commercial** | 7.5 |
| NAMAA-Egyptian-TTS | MIT | ✅ (data provenance unclear) | 5.4 |
| VoiceTut-TTS | Apache-2.0 | ✅ | 2.5 (GGUF exists) |
| Qwen-Image-2512 / Qwen-Image-Edit-2511 | Apache-2.0 | ✅ | 57.7 BF16 (unsloth GGUFs exist) |
| Z-Image-Turbo | Apache-2.0 | ✅ | 32.8 |

**Qwen Community License 1.0, from the LICENSE file:**
- A **separate licence** is needed only if you run a "Model as a Service" or an **"AI Work Assistant"** business. That means a product *primarily for AI coding or office productivity*.
- **Internal use is free** if no third party gets the model or its outputs.
- So: fine for Ali's personal use; a licence from Qwen is needed if the Super App is ever sold as a coding/office assistant. It's also too big for the Windows cap anyway.

## From the full plan: Jais-3-MoVA-36B-A4B (checked on HF, 3 Dec 2026)
- `IFM/Jais-3-MoVA-36B-A4B-GGUF`: **Apache-2.0**, MoE (4B active → fast), **Q4_K_M 22.4 GB**, Q6_K 30.8 GB. Its architecture is merged into llama.cpp.
- It was **missed by our research rounds**, but it's in the full plan as the Egyptian Arabic model.
- Its card reports **Dialectal Arabic MMLU 87.3**, much higher than the ~60 we found for other open models. That's a vendor number, so verify it with our own test.
- **Add it to the Egyptian-Arabic test** next to Gemma 4 31B and Fanar-2. It's text only.
- **Settings conflict:** the full plan says "never `--no-mmap`", but the Windows research says "mmap off". Test both on the PX13 and keep what loads faster and doesn't crash.

## Gemini cross-check (Ali's Gemini Deep Research, 3 Dec 2026), checked against Hugging Face
**Agrees with us:**
- Apache/MIT picks are commercial-safe.
- Qwen3.8-Flash-Next is blocked for a paid AI work-assistant (same licence text we read).
- Vulkan runtime, flash attention on, KV q8_0, 1 parallel slot.

**New and confirmed:**
- **LM Studio bug #1790 is still OPEN.** Testers hit the same ~**48 GB** cap in llama.cpp and in raw Vulkan, so it's an AMD Windows Vulkan driver limit, not just LM Studio. ⚠️ This means **gpt-oss-120b (63.4 GB) may not load on Vulkan**. Test it (install step 7). If it fails, try LM Studio's ROCm runtime.
- **Nemotron 3.5 Bolt 74B-A9B** (NVIDIA, Oct 2026, OpenMDW-1.1, vision, made for local agents). Native 2-bit build ~24 GB; unsloth UD-Q4_K_XL 50.2 GB. **But its model card does not list Arabic.** Good as an English agent/tool-use model, not for Arabic.
- Fanar-2-27B is fine-tuned from `google/gemma-3-27b-pt` (confirmed on its card). The Gemma 3 terms may carry over, so re-read them before selling.
- AA Intelligence Index v5.0.2 (Gemini's figures, not re-checked):
  - Cloud: Claude Fable 5.2 = 65, Claude Opus 5.5 = 59.
  - Local options: Qwen3.8-Flash-Next = 28, Ling-3.2-air = 23, Nemotron 3.5 Super VL = 14, gpt-oss-120b below 14.
- PX13 power: 85 W short burst, 70 W sustained when plugged in. **On battery it drops to ~15–22 W**, so run long AI jobs plugged in.

**Where Gemini is wrong (real HF sizes win):**
- Ling-3.2-air Q4 is 71–80 GB, not 65–75.
- Nemotron 3.5 Super VL Q4 is 86.9 GB, not 64–70.
- Both are above the Windows cap, so "replace gpt-oss-120b with Ling" isn't possible on Windows today.
- QARI-OCR, Qwen3-Reranker and Qwen-Image-Edit-2511 licences, which Gemini marked "unverified", are confirmed **Apache-2.0** on HF.
- Qwen3.8-27B speed: Gemini's ~8 tok/s is a bandwidth estimate. Community measurements show ~13–14 plain and 18–25 with MTP.

**If the Windows cap really is ~48 GB, the "deep mode" options under it are:**
- Qwen3.8-27B (22 GB)
- Nemotron Bolt 2-bit (24 GB, English)
- Qwen3-Coder-Next IQ4_XS (38–43 GB)

The bigger models need the ROCm runtime to work, or Linux.

**Couldn't check:**
- LM Studio bug #1790 (the ~64 GB Windows cap) and `bailingmoe3` support in LM Studio: github.com refused automated reads (403).
- amd.com timed out.

*PLAN.md Phase 0, item 2. This is the second, deeper research round. Sources are at the bottom. All speeds are community numbers from other Strix Halo machines, not our own tests yet. Model names and licences change fast, so re-check each model card before downloading.*

## 0. The hardware (confirmed)
- ASUS ProArt PX13 HN7306EAC: Ryzen AI Max+ 395, Radeon 8060S, **128 GB RAM** (124 GB usable), 1 TB SSD, Windows 11 Home.
- **GPU memory (VGM / ذاكرة كارت الشاشة):** MyASUS → "Memory Allocated to Integrated GPU" (or AMD Adrenalin → Performance → Tuning → Variable Graphics Memory). It's now 4 GB dedicated, shared up to 124 GB.
  - **Agreed: test in LM Studio first.**
  - The big "smart" model below needs ~80–90 GB, so for it we'll likely need **96 GB GPU / 32 GB Windows**.
- **LM Studio runtime (المحرك):** **Vulkan** for normal chats (faster replies). **ROCm** for very long documents (faster at reading long input).

## 1. Why MoE models win here
The PX13 has lots of memory, but that memory is not very fast. **MoE (خليط خبراء)** models are big but use only a small part per word, so they're fast here. **Dense (كثيف)** models use everything for every word, so they're slow (a 70B runs at ~5 words/s). See Lesson 2.

## 2. The picks (v2)

| Job | Model | Size (Q4) | Speed on Strix Halo | Licence | Runs in LM Studio today? |
|---|---|---|---|---|---|
| **Fast daily chat** | Qwen3.6-35B-A3B | ~22 GB | ~60–77 tok/s | Apache-2.0 | ✅ |
| **Big brain (smart, vision, coding)** | **Qwen3.8-Flash-Next** (125B, 6B active, sees images) | ~75–91 GB | ~20–35 tok/s; up to ~55 with MTP on short prompts | ⚠️ Qwen Community License (check before company use) | ✅ GGUF by unsloth |
| ↳ alternative, fully open | gpt-oss-120b (text only) | ~63 GB | ~35–55 tok/s | Apache-2.0 | ✅ |
| **Best Arabic (MSA + work)** | **Gemma 4 31B** (dense) | ~19 GB | ~10 tok/s (estimate) | Apache-2.0 | ✅ |
| ↳ faster Arabic + vision | Gemma 4 26B-A4B | ~16 GB | fast (MoE) | Apache-2.0 | ✅ |
| **Egyptian dialect** (to test) | Fanar-2-27B-Instruct | ~17 GB | ~10–15 tok/s | Apache-2.0 | ⚠️ GGUF not confirmed |
| **Coding** | Qwen3.8-27B (dense) | ~17–22 GB | ~13–26 tok/s | Apache-2.0 | ✅ |
| **Voice notes → text** | Cohere Transcribe Arabic (2B), Whisper large-v3-turbo as fallback | ~4 GB / ~1.6 GB | — | ⚠️ check Cohere terms / MIT | separate tool |
| **Search books and files (RAG)** | BGE-M3 | ~1.2 GB | — | MIT | ✅ |
| **Images / renders** (Phase 4) | ComfyUI (AMD one-click) + Z-Image / Qwen-Image | 10–20 GB | ~1 min per 1080p image | ⚠️ check each | separate tool |

### Watch list: strong, but not ready for this laptop yet
- **Ling-3.2-air** (Ant Group, 124B / 5.5B active, MIT, sees images and video). Released 23 Nov 2026, and it leads the 40–150B class on Artificial Analysis. **But** it ships only as FP8 safetensors (~120 GB). There's no GGUF and no stock llama.cpp / LM Studio support yet: its family's architecture still needs a patched llama.cpp. **Re-check monthly.** When a Q4 GGUF appears (~70 GB), it becomes the top "big brain" candidate.
- **Nemotron 3.5 Super VL** (NVIDIA, 120B / 12B active, vision). There's a GGUF in LM Studio (~87 GB at Q4), but no measured Strix Halo speed (estimated ~12–18 tok/s). Its licence is NVIDIA OpenMDW, so check it.
- **DeepSeek V4 Flash** (284B / 13B active). Only 1–2-bit versions fit in 128 GB, which is experimental and slow. Skip.

## 3. Memory plan (code decides, not the AI)
At 96 GB of GPU memory, the big brain (~85 GB) can't share with much else. So there are two **modes**:
- **Daily mode (~45 GB):** fast chat + Gemma 4 (Arabic) + BGE-M3 + speech. Everything is instant.
- **Deep mode (~90 GB):** the engine unloads the daily models and loads Qwen3.8-Flash-Next alone, for hard thinking, big documents, drawings and coding.

The Super App's router (Phase 2) will add up the sizes **in code** before loading anything.

## 4. Arabic: our own test decides
Benchmarks disagree. Stanford HELM Arabic ranks **Gemma 4 31B** as the best open multilingual model (0.738), and gpt-oss-20b scored low on QIMMA. None test Egyptian dialect well. Before we choose, we run **our own test**: ~50 prompts (Egyptian work messages, crane terms, accounting, voice-note transcripts, Arabic/English mixed), across Gemma 4 31B, Fanar-2-27B, Qwen3.8-Flash-Next, Qwen3.6-35B-A3B and gpt-oss-120b. We'll report the honest pass rate.

## 5. Install order (laptop setup step 5)
1. **Test with the current GPU memory setting:** download **Qwen3.6-35B-A3B** (~22 GB) in LM Studio and check that it replies in Arabic and English. Note the tok/s.
2. If it's slow or fails, raise GPU memory (section 0) and test again.
3. Then raise it to 96 GB and try **Qwen3.8-Flash-Next** (Q4, unsloth).
4. Then Gemma 4 31B for Arabic. Add the others when a feature needs them.

## Sources
- Strix Halo picks and speeds: [willitrunai](https://willitrunai.com/best-local-llm-for/ryzen-ai-max-plus-395-128gb), [llamabuilds](https://www.llamabuilds.ai/gpus/ryzen-ai-max-plus-395/best-models), [datahardware](https://datahardware.ai/blog/strix-halo-tokens-per-second-2026), [strix-halo-guide benchmarks](https://github.com/hogeheer499-commits/strix-halo-guide/blob/main/BENCHMARKS.md), [soothill coding benchmark](https://www.soothill.io/blog/2026/08/14/coding-model-benchmark-strix-halo/)
- Qwen3.8-Flash-Next: [model card](https://huggingface.co/Qwen/Qwen3.8-Flash-Next), [Raschka gallery](https://sebastianraschka.com/llm-architecture-gallery/models/qwen3-8-flash-next-125b-a6b/), [unsloth discussion: ~40 tok/s](https://huggingface.co/unsloth/Qwen3.8-Flash-Next-GGUF/discussions/45), [flash-next-strix-halo](https://github.com/drluoto/flash-next-strix-halo), [haloq38flash](https://github.com/julianmb/haloq38flash)
- Ling-3.2-air: [explainx](https://explainx.ai/blog/inclusionai-ling-3-2-air-open-weights-november-2026), [llmendpoint](https://llmendpoint.com/models/ling-3-2-air), [Ling 3.0 GGUF needs patched llama.cpp](https://huggingface.co/AtomicChat/Ling-3.0-flash-GGUF), [AA medium open models](https://artificialanalysis.ai/models/open-source/medium)
- Nemotron 3.5 Super VL: [unsloth](https://unsloth.ai/docs/models/nemotron-3.5-super-vl), [runaihome](https://runaihome.com/blog/nemotron-35-super-vl-120b-local-ai-hardware-guide-2026/)
- DeepSeek V4 Flash: [unsloth](https://unsloth.ai/docs/models/deepseek-v4-flash)
- Qwen versions: [QwenLM GitHub](https://github.com/QwenLM/Qwen3.8)
- Arabic: [Stanford HELM Arabic](https://crfm.stanford.edu/2026/05/26/helm-arabic-enterprise.html), [QIMMA](https://arxiv.org/pdf/2604.03395), [promptquorum](https://www.promptquorum.com/local-llms/best-saudi-arabic-local-llms-allam-2026)
- Gemma 4: [model card](https://ai.google.dev/gemma/docs/core/model_card_4.md)
- Speech: [Cohere Transcribe Arabic](https://huggingface.co/blog/CohereLabs/cohere-transcribe-arabic-07-2026-release)
- Embeddings: [GGUF embedding ranking](https://local-ai-zone.github.io/guides/best-ai-embedding-models-ultimate-ranking-2026.html)
- VRAM: [AMD LM Studio guide](https://www.amd.com/en/blogs/2025/amd-ryzen-ai-max-upgraded-run-up-to-128-billion-parameter-llms-lm-studio.html), [jdhodges](https://www.jdhodges.com/blog/amd-strix-halo-vram-allocation-ryzen-ai-max-395/)
- Images: [AMD ComfyUI on Windows](https://rocm.blogs.amd.com/artificial-intelligence/comfyui-windows/README.html)

---

## Using all 96 GB on Windows (3 Dec 2026)
**The problem:** on Windows, AMD's Vulkan driver stops a single program at about **48–64 GB**, even with 96 GB set (LM Studio #1790 is still open; testers see the same in plain llama.cpp). That is a **driver limit, not a hardware one**. Linux doesn't have it.
**The ways around it, in the order the app's engine will try them** (each one is tested on the PX13 in Phase 1; code picks the first that works):

| # | Way | How | Expected result | Confidence |
|---|---|---|---|---|
| 1 | **ROCm/HIP engine instead of Vulkan** | Use llama.cpp's Windows ROCm build for gfx1151 (Lemonade SDK nightly zips, open source) | Different memory path; may load 70–95 GB models. ~15% slower than Vulkan on small models | Medium; no confirmed 80 GB Windows load yet |
| 2 | **Smaller "dedicated" split** | Set dedicated VGM lower (e.g. 16–48 GB) and let the driver use shared memory (same physical RAM, same speed on this chip) | Some users report fewer load crashes than with a maxed split | Medium-low (community reports) |
| 3 | **Split one model between GPU and CPU** | llama.cpp `--n-gpu-layers` / `--n-cpu-moe`: up to ~48–64 GB on the GPU, the rest on the CPU side. It's the same 128 GB of RAM | **Always loads.** Slower on the CPU part (est. 20–40% slower overall for MoE models) | High that it loads; speed unknown |
| 4 | **One process per model** | Run each model in its own engine process. If the cap is per process, 2–3 models can together fill ~96 GB | Use all memory for the team, not one giant model | Unknown: test whether the cap is per process or system-wide |
| 5 | **Linux engine** (dual boot) | The engine runs on Linux, where 96–112 GB works today | Full memory, fastest | High, but breaks "one Windows app" |
| 6 | **Wait for the AMD fix** | The update-watcher tells Ali when a driver fixes it | — | — |

## Model teams: closest to Claude (3 Dec 2026)
Budget: ~110 GB for AI (128 GB minus ~15–18 GB for Windows and apps), using ways 1–4 above. "Resident" = always loaded (no wait). "Swap" = loaded when needed (~3–5 s for 20 GB from the SSD; ~15–20 s for 70–90 GB).

### Team A: "Max strength, sellable" ⭐ recommended to test first
| Role | Model | Size | Licence |
|---|---|---|---|
| Manager + thinker + vision (resident) | **Ling-3.2-air** IQ4_XS | 71.1 GB | MIT |
| Egyptian Arabic (resident) | **Jais-3-MoVA-36B-A4B** Q4_K_M | 22.4 GB | Apache-2.0 |
| Book search (resident) | Qwen3-Embedding-4B Q8 + Qwen3-Reranker-0.6B | ~5.5 GB | Apache-2.0 |
| Coding (swap, replaces Jais) | Qwen3.8-27B Q6_K | 22 GB | Apache-2.0 |
| Photos / Arabic second opinion (swap) | Gemma 4 31B Q4_K_M | 18.3 GB | Apache-2.0 |
| **Total resident** | | **~99 GB + ~8 GB context** | ✅ everything commercial-safe |

Notes: Ling-3.2-air is the strongest MIT model that fits (AA index ~23 vs gpt-oss-120b <14), but one source reports a **49% hallucination rate**, so the **self-check + second opinion + citations** strengtheners are a must. It needs ways 1–4 to load above ~64 GB.

### Team B: "Absolute max, personal use only"
| Role | Model | Size | Licence |
|---|---|---|---|
| Manager + thinker + vision (resident) | **Qwen3.8-Flash-Next** UD-IQ4_XS | 93.7 GB | Qwen Community 1.0 (**not** for a sold AI work-assistant) |
| Book search (resident) | Qwen3-Embedding-4B + Reranker | ~5.5 GB | Apache-2.0 |
| Egyptian Arabic / coding (swap) | Jais-3-MoVA or Qwen3.8-27B | ~22 GB | Apache-2.0 |
Strongest local model (AA ~28). Little room left, so specialists swap in, and swapping back to the thinker takes ~15–20 s (over Ali's 10 s target).

### Team C: "Proven and safe" (fallback if ways 1–4 fail and the cap stays ~64 GB)
| Role | Model | Size | Licence |
|---|---|---|---|
| Thinker (process 1) | gpt-oss-120b MXFP4 | 63.4 GB | Apache-2.0 |
| Manager (process 2) | Qwen3.6-35B-A3B | 22.7 GB | Apache-2.0 |
| Egyptian Arabic (swap with manager) | Jais-3-MoVA | 22.4 GB | Apache-2.0 |
| Book search | Qwen3-Embedding + Reranker | ~5.5 GB | Apache-2.0 |
If even 64 GB fails: Qwen3.8-27B as thinker (22 GB) + Nemotron 3.5 Bolt 2-bit (24 GB, English agent).

### What brings each team closer to Claude (FULL_PLAN §5)
1. **Tools for exact things** (math, money, dates, measurements): these become *as good as or better than* Claude.
2. **Memory + skills + learning from corrections:** repeated jobs get close to Claude over weeks.
3. **Book search with citations:** better than Claude on Ali's own files.
4. **Self-check, then a second opinion** (two different models compare important answers, e.g. Ling vs Jais/Gemma).
5. **Planner + worker:** the thinker plans and the fast model writes. Test-and-fix loops for code.
6. **"Ask Claude"** for the hardest ~10–20%, only with Ali's approval.
**Honest ceiling:** on brand-new hard reasoning, the best local thinker scores ~23–28 vs Claude ~59–65 (AA index). Teams and tools close the gap on *Ali's own repeated work*, not on raw intelligence.

## Decision: personal use → strongest models (3 Dec 2026)
Ali won't sell the Super App, so licence limits for *selling* don't apply. The Qwen Community License allows internal/personal use.
**Exception:** anything that serves **other people** (Attune users, Gmail auto-replies to users, the Attune-agents link in FULL_PLAN §10–11) must use Apache/MIT models. Giving a third party the model's outputs ends the "internal use" exemption.

### B3 — what the app uses now (Ali's pick, 2026-12-06)
The brain is **Qwen3.8-Flash-Next GSQ-RCO IQ3_S + vision** (`app/engine/catalog/team_p.json`, files 54,817,524,224 + 28,800,138,432 + 907,543,008 bytes = 78.7 GB; same commit ed59f92…). Its second file holds only the per-layer lookup table (`per_layer_token_embd.weight`), kept in normal memory by `override-tensor = per_layer_token_embd=CPU`, so 51.9 GB goes on the GPU. Not pinned: at 64 GB GPU memory the brain and Jais take turns; at 96 GB both stay. Egyptian questions: the brain thinks, Jais writes, code checks the numbers (T2, Lesson 59). The table below is the earlier research.

### Team P: "Personal max" ⭐ new recommendation
| Role | Model | Size | Notes |
|---|---|---|---|
| Brain + manager + vision (resident) | **Qwen3.8-Flash-Next, GSQ-RCO IQ3_XXS** (ISTA-DASLab) + mmproj | 75.8 + 0.9 GB | Strongest local model (AA ~28). This 3-bit "smart" quant gives each tensor its own precision. The card reports it **matches the full model on AIME25** and is ~1.5 pts lower on GPQA. Standard GGUF, runs in llama.cpp |
| ↳ if memory is tight | same, **Q2_0** | 66.4 GB | Fastest variant, ~3.5 pts lower than IQ3_XXS |
| ↳ if memory allows | same, **IQ3_S** | 83.6 GB | Card: "matches or exceeds the base model on every task" |
| Egyptian Arabic (resident) | Jais-3-MoVA-36B-A4B Q4_K_M | 22.4 GB | |
| Book search (resident) | Qwen3-Embedding-4B + Reranker-0.6B | ~5.5 GB | |
| Coding (swap) | **Qwen3.8-Flash-Next-GSQ-RCO-Coder** | 58.4 GB | Code-specialised, keeps 256 of 512 experts. Or Qwen3.8-27B (22 GB) for a fast swap |
| Arabic/photo second opinion (swap) | Gemma 4 31B | 18.3 GB | |
| **Resident total** | | **~105 GB + ~6 GB context** (IQ3_XXS) / ~96 GB (Q2_0) | Fits only with the 96 GB plan below |

**Why not Ling-3.2-air:**
- Its intelligence score (~23) is lower than Flash-Next (~28).
- One source reports it **makes up an answer ~49% of the time when it doesn't know** (a "hallucination rate" is separate from intelligence).
- It was only picked because of the selling licence, which no longer matters.

## The 96 GB plan — best, lowest-risk path (3 Dec 2026)
**Risk to the laptop: none for the hardware.** Every step is a reversible software or MyASUS setting. Nothing is flashed, partitioned or overclocked.
1. **One manual step (Ali):** MyASUS → Memory Allocated to GPU → **96 GB**, then restart. If Windows feels slow, set it back.
2. **Automatic (engine):** load the brain fully on the GPU with the **ROCm/HIP** engine build for gfx1151. If it loads → full speed, done.
3. **Automatic fallback:** **split mode**. The GPU holds what the driver allows; the rest of the model stays on the CPU side of the same RAM (`--n-cpu-moe`). It **always loads**, at an est. 20–40% speed cost. The engine also tests whether a 64 GB setting gives more room for split mode, and tells Ali if he should change it once.
4. **Code measures** tokens/sec for each path and keeps the fastest stable one. It re-tests after every AMD driver update, since the update-watcher may find the fix.
5. **Not recommended:** Linux dual-boot. It's higher risk (device encryption + partitioning + two systems to maintain). Only if 2–3 both fail and Ali asks.

### Qwen3.8-Flash-Next vs Claude (from its official model card, read 3 Dec 2026)
**Vendor numbers. Claude column = Claude Opus 4.6 (Max), an early-2026 Claude.**

| Area | Flash-Next | Claude Opus 4.6 |
|---|---|---|
| SWE-bench Pro | 62.5 | 53.4 |
| GPQA Diamond | 91.7 | 91.3 |
| **HLE** | **35.9** | **40.0** |
| IFBench | 81.3 | 62.5 |
| CoWorkBench | 73.9 | 68.2 |
| RealWorldQA (photos) | 88.5 | 73.9 |
| MathVision | 90.6 | 65.5 |
| CharXiv (charts) | 84.6 | 66.0 |
| LVBench (video) | 76.6 | 63.0 |

**Independent:** the Artificial Analysis index (Gemini's figures, not re-checked) gives Flash-Next ~28 vs Claude Opus 5.5 ~59 and Claude Fable 5.2 ~65.

**Reading:** on the vendor's own tests it is near or above early-2026 Claude; on independent tests it is far behind today's Claude. The truth for real messy work is likely in between. Our 3-bit quant loses a little more.

**Photos:** strong (well above Opus 4.6 on the vendor's vision tests). Vision in llama.cpp needs the mmproj file and a recent build. Its Arabic handwriting/OCR is not tested; QARI-OCR covers that. Measurements always come from code.
