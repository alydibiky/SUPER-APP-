# AI models for the PX13 — research and setup (v2, 3 Dec 2026)

> **⚠️ Superseded by the deep research (v3):** `reports/PX13 local AI model setup.md`. Where they conflict, v3 wins. The main changes:
> - **gpt-oss-120b** is the big brain. Qwen3.8-Flash-Next is dropped: ~97–115 GB, and its licence blocks AI-assistant businesses.
> - GPU memory is set to **64 GB daily**, because of a Windows bug (LM Studio #1790) that caps loads at ~48–64 GB.
> - Ling-3.2-air now has GGUFs, so it moves to "test".
> - Gemma 4 handles Arabic + vision.
> - Qwen3-Embedding + Reranker are used for RAG.
> - Images: Apache-only models (Qwen-Image-2512, Qwen-Image-Edit-2511, Z-Image Turbo).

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
