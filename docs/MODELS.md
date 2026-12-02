# AI models for the PX13 — research and setup (2 Dec 2026)

*PLAN.md Phase 0, item 2. The research comes from web sources dated up to Dec 2026, listed at the bottom. Speeds are community numbers, not our own tests yet. Re-check on the laptop.*

## 0. Check the hardware first
- **RAM:** ✅ Ali's PX13 (HN7306EAC) has **128 GB** (124 GB usable).
- **GPU memory (VGM / ذاكرة كارت الشاشة):** Set in MyASUS → "Memory Allocated to Integrated GPU" (or AMD Adrenalin → Performance → Tuning → Variable Graphics Memory). It's now 4 GB dedicated, shared up to 124 GB.
  - **Agreed: test in LM Studio first, before changing it.**
  - If big models fail to load or run slowly, try **96 GB GPU / 32 GB Windows**. If Windows then feels short of memory, use 64 / 64.
- **LM Studio runtime (المحرك):** **Vulkan** for normal chats (faster replies). **ROCm** for very long documents (faster at reading long input). Both are under Settings → Runtime.

## 1. Why "MoE" models win on this laptop
The PX13 has a lot of memory, but that memory is slower than a desktop graphics card's. A **dense (كثيف)** model reads all its weights for every word, so a dense 70B runs at only ~5 words/s. A **MoE (خليط خبراء)** model only uses a small part of itself per word (e.g. 122B total, 10B active), so it's big *and* fast here.

## 2. The model setup (one model per job)

| Job | Model | Size on disk | Speed (approx.) | Licence |
|---|---|---|---|---|
| **Fast daily chat** (always loaded) | Qwen3.6-35B-A3B (Q4_K_M–Q6) | ~22–28 GB | ~60–75 tok/s | Apache-2.0 |
| **Smart / deep thinking** | gpt-oss-120b (MXFP4) | ~63–72 GB | ~35–55 tok/s | Apache-2.0 |
| ↳ alternative to test | Qwen3.5-122B-A10B (Q4) | ~77 GB | ~18–23 tok/s | Apache-2.0 |
| ↳ alternative to test | Ling-3.2-air (124B / 5.5B active) | check | fast (MoE) | check card |
| **Coding** | Qwen3.8-27B (Q6_K) | ~22 GB | ~13–26 tok/s | Apache-2.0 |
| ↳ for coding agents | Qwen3-Coder-Next (80B-A3B, Q4) | ~46 GB | fast (MoE) | check card |
| **Egyptian Arabic** (to test) | Fanar-2-27B-Instruct | ~17 GB at Q4 | dense, ~15 tok/s | Apache-2.0 |
| **Photos, drawings, PDFs** (vision) | Gemma 4 26B-A4B | ~16 GB | fast (MoE) | Apache-2.0 |
| **Voice notes → text** (Arabic + English) | Cohere Transcribe Arabic (2B) | ~4 GB | — | ⚠️ check terms |
| ↳ fallback | Whisper large-v3-turbo | ~1.6 GB | — | MIT |
| **Search his books / files (RAG)** | BGE-M3 (embeddings) | ~1.2 GB | — | MIT |
| **Images / renders** (later, Phase 4) | ComfyUI (AMD one-click) + Z-Image / Qwen-Image | 10–20 GB | ~1 min per 1080p image | ⚠️ check each |

**For a 64 GB laptop:** skip the 120B models. Use Qwen3.6-35B-A3B for chat and Qwen3.8-27B for smart work and coding.

## 3. What stays loaded (memory plan — code decides this, not the AI)
With 96 GB of GPU memory:
- **Always loaded (~30 GB):** fast chat + embeddings + speech.
- **Loaded when needed, one at a time (~65–77 GB):** the smart model *or* coding *or* vision. The engine unloads one before it loads the next.
- The Super App's router (Phase 2) will add up model sizes **in code** before loading anything, so the laptop never runs out of memory.

## 4. Arabic: test, don't trust the leaderboards
No source benchmarks Egyptian dialect well. Before choosing, we run **our own test**: about 50 Egyptian prompts (work messages, crane terms, accounting, jokes, voice-note transcripts), scored on every candidate (Fanar-2-27B, Qwen3.8-27B, Gemma 4 31B, gpt-oss-120b). We report the honest pass rate.

## 5. Install order (step 5 of the laptop setup)
1. Check RAM, then set VGM (section 0).
2. In LM Studio, download **Qwen3.6-35B-A3B** as the first model, and test that it replies in Arabic and English.
3. Then the smart model (gpt-oss-120b), then the others when a feature needs them.

## Sources
- Strix Halo picks and speeds: [willitrunai](https://willitrunai.com/best-local-llm-for/ryzen-ai-max-plus-395-128gb), [llamabuilds](https://www.llamabuilds.ai/gpus/ryzen-ai-max-plus-395/best-models), [openclawdc](https://openclawdc.com/blog/best-models-amd-ryzen-ai-max-395/), [runaihome](https://runaihome.com/blog/best-local-llm-128gb-unified-memory-2026/), [fromthematrix benchmark](https://fromthematrix.dev/posts/local-llm-speed-benchmark-strix-halo/), [datahardware](https://datahardware.ai/blog/strix-halo-tokens-per-second-2026), [bogdanvarlamov laptop test](https://www.bogdanvarlamov.com/blog/local-llms-strix-halo/)
- Qwen versions: [QwenLM GitHub](https://github.com/QwenLM/Qwen3.8), [HF state of open source](https://huggingface.co/blog/huggingface/state-of-os-hf-fall-2026); Qwen on Strix Halo: [soothill coding benchmark](https://www.soothill.io/blog/2026/08/14/coding-model-benchmark-strix-halo/), [strix-halo-guide](https://github.com/hogeheer499-commits/strix-halo-guide/blob/main/BENCHMARKS.md), [strixhaloguide.com](https://strixhaloguide.com/qwen38-strix-halo/)
- Coding: [digitalapplied](https://www.digitalapplied.com/blog/best-open-weight-coding-models-self-host-hardware-match-2026), [gpuwerk](https://gpuwerk.com/blog/best-open-weight-coding-models/)
- Gemma 4: [model card](https://ai.google.dev/gemma/docs/core/model_card_4.md)
- Arabic: [promptquorum](https://www.promptquorum.com/local-llms/best-saudi-arabic-local-llms-allam-2026), [elbetron](https://elbetron.com/blog/posts/best-arabic-ai-models-2026.php), [Horus](https://www.middleeastainews.com/p/egypt-open-source-llm-horus)
- Speech: [Cohere Transcribe Arabic](https://huggingface.co/blog/CohereLabs/cohere-transcribe-arabic-07-2026-release), [freedom251 comparison](https://freedom251.com/falcon-asr-alternatives-which-arabic-speech-to-text-model-fits-your-recordings/)
- Embeddings: [GGUF embedding ranking](https://local-ai-zone.github.io/guides/best-ai-embedding-models-ultimate-ranking-2026.html), [Swan / ArabicMTEB](https://arxiv.org/html/2411.01192v3)
- VRAM: [AMD LM Studio guide](https://www.amd.com/en/blogs/2025/amd-ryzen-ai-max-upgraded-run-up-to-128-billion-parameter-llms-lm-studio.html), [jdhodges VRAM guide](https://www.jdhodges.com/blog/amd-strix-halo-vram-allocation-ryzen-ai-max-395/), [Notebookcheck PX13](https://www.notebookcheck.net/Asus-releases-new-13-inch-laptop-globally-with-up-to-96-GB-VRAM.1253561.0.html)
- Images: [AMD ComfyUI on Windows](https://rocm.blogs.amd.com/artificial-intelligence/comfyui-windows/README.html), [kyuz0 toolboxes](https://github.com/kyuz0/amd-strix-halo-comfyui-toolboxes)
