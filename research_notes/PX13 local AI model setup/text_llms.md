# Local text LLMs for Strix Halo (Ryzen AI Max+ 395, 128 GB) on Windows 11 + LM Studio — December 2026

> Method note (read first): research done 2 Dec 2026. In this session, direct page fetches to huggingface.co, llamaperf.com and soothill.io were **blocked by the network sandbox**, and GitHub repo reads were not enabled. So every finding below comes from **search-engine summaries of those pages**, not from reading the pages in full. Figures are community measurements unless marked "vendor". Treat exact numbers as approximate and re-check the model card / LICENSE file before download or commercial use. To verify properly, a later session needs huggingface.co, llamaperf.com and soothill.io allowed in the network settings.

## 1. Verifying the earlier-round claims (model by model)

### Takeaway
Most earlier claims hold up roughly, with corrections: Qwen3.8-Flash-Next is real (125B/~6B active) and its licence is **not** plain "commercial OK" — it forbids model-as-a-service / AI-assistant businesses without a separate licence. Ling-3.2-air **does** now have GGUFs (bartowski and others) on llama.cpp's `bailingmoe3` architecture, but LM Studio support is unconfirmed. Nemotron 3.5 Super VL is under **OpenMDW 1.1** (not the old NVIDIA licence), and no Strix Halo speed for 3.5 was found.

### Cited Findings

**Qwen3.8-Flash-Next (Alibaba)**
- 125B-total MoE, ~6B active; community Strix Halo guide runs Unsloth **UD-Q4_K_XL** on ROCm (EngramHalo llama.cpp fork) with an MTP speculative head and 131K context — [unsloth GGUF discussion / guide summary](https://huggingface.co/unsloth/Qwen3.8-Flash-Next-GGUF/discussions/45); [kksoftwareag guide](https://kksoftwareag.github.io/strix-halo-qwen-3.8-flash-next/guide.html)
- GGUF publishers: **unsloth** (main), plus Strix-specific community builds (tawei-amd "strixflash" for Halocpp; EasiiX MTP sidecar `mtp-Qwen3.8-Flash-Next-hc-Q8_0.gguf` — older Q8_0 MTP file deprecated because current llama.cpp refuses to load it; otheru build uses a `.hgn` format that does **not** load in llama.cpp / LM Studio / Ollama) — [EasiiX](https://huggingface.co/EasiiX/Qwen3.8-Flash-Next-MTP-Strix-Halo-GGUF); [tawei-amd](https://huggingface.co/tawei-amd/Qwen3.8-Flash-Next-strixflash-GGUF); [otheru](https://huggingface.co/otheru/Qwen3.8-Flash-Next-Strix-Halo-GGUF)
- Speed: one user reports ~20–25 tok/s normal text generation at 120K+ context on 128 GB (thread title claims "~40 tok/s code at 120K+ context", likely with MTP on code) — [unsloth discussion #45](https://huggingface.co/unsloth/Qwen3.8-Flash-Next-GGUF/discussions/45)
- llamaperf aggregate (llama.cpp, 4-bit): **PP ~1,761 tok/s, TG ~27.2 tok/s, 8 runs**; another snippet of the same site shows ~23 tok/s — [llamaperf Strix Halo 128GB](https://llamaperf.com/gpu/strix-halo-128gb); [llamaperf llama.cpp page](https://llamaperf.com/engine/llama-cpp/strix-halo-128gb)
- A ROCm-vs-Vulkan comparison on the Unsloth UD-Q4_K_XL exists (numbers not retrievable here) — [Soot/Silicon, 27 Aug 2026](https://www.soothill.io/blog/2026/08/27/qwen38-flash-next-rocm-vulkan-strix-halo/)
- Size: guides list **97–115 GB** and "111 GB at Q4" — i.e. a tight fit in ~96 GB GPU memory; conflicts with the earlier-round "75–91 GB" claim — [geotoolbox Nov 2026](https://geotoolbox.ai/blog/best-open-source-llms); [localclaw 128GB](https://localclaw.io/ram/128gb); search summary also says files range "to about 100 GB for full quants" — [unsloth repo summary](https://huggingface.co/unsloth/Qwen3.8-Flash-Next-GGUF/discussions/45)
- Licence: **Qwen Community License 1.0**. Grants use, modify, distribute, sell, host, fine-tune. BUT anyone running a **model-as-a-service or "AI work-assistant" business needs a separate licence from Qwen, whatever their revenue**. **Internal use is exempt** only if the model, its outputs, or its capabilities are not made available to third parties. Products over **100M MAU or US$20M monthly revenue** must show the model name prominently. Keep copyright/licence notices — [ai-opensource.com explainer](https://ai-opensource.com/licenses/qwen-community-1-0/); [inferya guide](https://inferya.com/guides/qwen-community-license-commercial-use/); [localllm](https://localllm.az-arte.com/en/licenses/qwen-community-1.0); licence text referenced in [HF commit](https://huggingface.co/thewhiteambit/Qwen3.8-Flash-Next-nvidia-FP4-Local-ngram-interleaved/commit/b587314ece692b11304f222a350cece260ca6ae5). Sources note launch coverage called it more permissive than the LICENSE file actually is — [inferya](https://inferya.com/guides/qwen-community-license-commercial-use/)
- Vendor benchmarks: SWE-bench Pro **62.5**; SWE-bench Multilingual **81.0**; Toolathlon Verified **73.5** (vs DeepSeek-V4-Flash-0731 70.3) — [Codersera](https://codersera.com/blog/qwen-3-8-flash-complete-guide-2026/); [DataCamp](https://www.datacamp.com/blog/qwen3-8-flash-next)
- Artificial Analysis Intelligence Index figures **conflict by index version**: 28 (AA page), 56 (eesel), 55.8 on v4.1.1 (iamag), **39.82 on v4.3.2 (Oct 2026 rebase)** (Codersera) — [AA](https://artificialanalysis.ai/models/qwen3-8-flash-next); [eesel](https://www.eesel.ai/blog/qwen38-flash-next-review); [iamag](https://iamag.it/en/news/qwen-3-8-flash-next-architecture-benchmarks-pricing); [Codersera](https://codersera.com/blog/qwen-3-8-flash-complete-guide-2026/)
- Described as "Alibaba's open-weight Qwen4 preview" — [eesel](https://www.eesel.ai/blog/qwen38-flash-next)
- Vision: Qwen3.8 MLX checkpoints are VLM-style (relevant to the MTP limitation below) — [HF forum](https://discuss.huggingface.co/t/trying-to-improve-output-speed-with-mlx-models-on-lm-studio/180696)

**Ling-3.2-air (Ant Group / inclusionAI)**
- 124B total / **5.5B active**, hybrid-linear MoE, natively multimodal (text, image, video), 256K context, **MIT licence**, released on HF + ModelScope **23 Nov 2026** (TechNode article dated 25 Nov — minor date conflict) — [ai-tldr](https://ai-tldr.dev/releases/inclusionai-ling-3-2-air/); [TechNode](https://technode.com/2026/11/25/ant-releases-ling-3-2-air-multimodal-model-under-mit-license/); [Pasquale Pillitteri](https://pasqualepillitteri.it/en/news/37600/ant-group-releases-ling-3-2-air-mit-license)
- **GGUFs exist**: bartowski (`llama-server -hf bartowski/Ling-3.2-air-GGUF:Q4_K_M`), vultr, Xylolabs, wren6991, aj9o9, plus abliterated and REAP-pruned variants; vision projector `mmproj-f16.gguf` ~875 MB — [bartowski](https://huggingface.co/bartowski/Ling-3.2-air-GGUF); [vultr](https://huggingface.co/vultr/Ling-3.2-air-GGUF); [Xylolabs](https://huggingface.co/Xylolabs/Ling-3.2-air-GGUF); [wren6991](https://huggingface.co/wren6991/Ling-3.2-Air-GGUF)
- llama.cpp architecture `bailingmoe3`. **Conflict**: one card says build with PR #29151 or newer; another says stock llama.cpp **b11190+** — [same GGUF cards as above]
- Vendor benchmarks: AA Intelligence Index **v5.0.1 = 23**; AutomationBench-AA 61% (from 15.7%); Terminal-Bench 4.0 27%. Critical notes: FrontierCode 2.0 8.1%, 49.3% hallucination rate reported — [ai-tldr model page](https://ai-tldr.dev/models/ling-3-2-air/); [i10x](https://i10x.ai/news/ant-ling-3-2-air-open-weights-124b-workflow-automation); [explainx](https://explainx.ai/blog/inclusionai-ling-3-2-air-open-weights-november-2026)
- Predecessor Ling 3.0 Flash (124B) scored 38 on an earlier AA index version vs gpt-oss-120b 24 on that same version — [AA on X](https://x.com/ArtificialAnlys/status/2085878147782939064)

**gpt-oss-120b (OpenAI)**
- 117B total / 5.1B active (AA) — [Artificial Analysis](https://artificialanalysis.ai/articles/analysis-openai-gpt-oss-models)
- Speed in LM Studio (Vulkan, Windows): ~31 tok/s (early LM Studio), 32.34 tok/s on HP ZBook G1a Win 11 Vulkan, 31.41 tok/s (ServeTheHome, Beelink GTR9 Pro LM Studio). Newer llama.cpp Vulkan RADV (Linux) runs: **~55–56 tok/s decode, ~772 tok/s prefill** — [Kaz Muzik on X](https://x.com/kazmuzik/status/1952914016193659020); [Level1Techs](https://forum.level1techs.com/t/open-ai-gpt-oss-models-120-20b/234692); [willitrunai](https://willitrunai.com/best-local-llm-for/ryzen-ai-max-plus-395-128gb)
- **Windows long-context warning**: one author reports Windows Vulkan gpt-oss-120b collapses at 32K context (tg 4.7 tok/s) while ROCm holds 32.3 tok/s; single source, conflicts with general "use Vulkan" advice — [search summary of Strix Halo guides](https://codersera.com/blog/amd-strix-halo-ryzen-ai-max-local-llm-setup-2026/)
- Licence Apache-2.0 (from training knowledge, not re-verified this round).
- AA Intelligence Index: 58 at launch (Aug 2025, old index), 24 on a later version — scores not comparable across versions — [AA X post](https://x.com/artificialanlys/status/1952887733803991070); [AA on X re Ling 3.0](https://x.com/ArtificialAnlys/status/2085878147782939064)

**Qwen3.6-35B-A3B**
- Q8_0 Vulkan pp512 **1,047**, tg128 **53.5**; ROCm ~45 tg — [Level1Techs Strix Halo notes](https://forum.level1techs.com/t/strix-halo-llm-inference-notes/249466)
- Q4_K_M Vulkan tg128 **76.9**; UD-Q4_K_M prefill 1,014 / decode 62.2; at 64K context ~41 tok/s, 128K ~32 tok/s — [specpicks](https://specpicks.com/reviews/qwen-3-6-35b-a3b-ryzen-ai-max-395-128gb-quant-table-2026); [axjns bench](https://huggingface.co/datasets/axjns/strix-halo-inference-bench)
- MTP: 49.5 → 69.4 tok/s at n=3 (1.40x) — [Caleb Coffie](https://calebcoffie.com/blog/benchmarking-llama-cpp-mtp-on-strix-halo)
- → earlier "60–77 tok/s" claim **confirmed** for Q4 at short context.

**Qwen3.8-27B (dense)**
- **Apache-2.0** (released 5 Aug per one source; another calls it "the first November model" — conflict) — [ai-opensource / search summary](https://ai-opensource.com/licenses/qwen-community-1-0/); [geotoolbox](https://geotoolbox.ai/blog/best-open-source-llms)
- Vendor: SWE-bench Pro **61.7** (vs Qwen3.6-27B 53.5); Toolathlon Verified 67.1 — [kingy.ai](https://kingy.ai/blog/qwen3-8-27b-specs-benchmarks-local-hardware/); [Codersera](https://codersera.com/blog/qwen-3-8-flash-complete-guide-2026/)
- Strix Halo: IQ4_XS no MTP **14.1 tok/s**; FP4 + MTP **38.6 tok/s** (fastest recorded) — [tokenmark](https://tokenmark.app/model/Qwen3.8-27B/strix-halo); Q6 ~8.4 → ~18.7 tok/s with MTP at 16K — [MikeVeerman bench](https://github.com/MikeVeerman/qwen38-27-Strix-Halo-bench/tree/main); Q6_K_XL ~17–21 tok/s sustained; Q6_K + MTP 25.3 tok/s and **8/10 on a 23-deployment coding test** (Q8 tied, slower) — [Soot/Silicon coding benchmark](https://www.soothill.io/blog/2026/08/14/coding-model-benchmark-strix-halo/); "18 t/s with MTP, nearly 2x baseline" — [daily.dev](https://daily.dev/posts/jodyebgl9)
- → earlier "~13–26 tok/s" claim **confirmed** (low end without MTP, high end with MTP).

**Qwen3-Coder-Next 80B-A3B**
- Technical report: SWE-bench Verified **70.6% (SWE-Agent) / 71.1% (MiniSWE-Agent) / 71.3% (OpenHands)**; SWE-bench Pro 44.3%. Third-party pages cite 42.8% or 68.4% — trust the report — [arXiv 2603.00729](https://arxiv.org/html/2603.00729v1)
- GGUF: **unsloth** with run guide — [Unsloth docs](https://unsloth.ai/docs/models/qwen3-coder-next)
- Strix Halo: Q4_K_M ~42.7 tg (Vulkan RADV ~43.5), ROCm 6.4.4 ~581 pp; another setup UD-Q4_K_XL ~62 tg — [visorcraft strix-halo-llm-perf](https://github.com/visorcraft/strix-halo-llm-perf); [strix-halo-guide BENCHMARKS](https://github.com/hogeheer499-commits/strix-halo-guide/blob/main/BENCHMARKS.md)
- Licence: Apache-2.0 (from training knowledge; not re-verified).
- Released early 2026 (report number 2603) — now older than Qwen3.8 models.

**Nemotron 3.5 Super VL 120B-A12B (NVIDIA)**
- 120B total / 12B active, up to 1M context, vision — [NVIDIA model card](https://build.nvidia.com/nvidia/nemotron-3.5-super-vl-120b-a12b/modelcard)
- **Licence: OpenMDW License Agreement v1.1** (older Nemotron 3 Super used NVIDIA Nemotron Open Model License) — [unsloth GGUF](https://huggingface.co/unsloth/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B-GGUF)
- GGUF: **unsloth**. Size listed ~96 GB at 3-bit (one guide) — [localclaw](https://localclaw.io/ram/128gb)
- No Strix Halo speed found for 3.5. Predecessor Nemotron 3 Super UD-IQ4_XS (64.5 GB) ~**18 tok/s** — "runnable, useful, not fast" — [strix-halo-guide CURRENT_MODELS](https://github.com/hogeheer499-commits/strix-halo-guide/blob/main/CURRENT_MODELS.md)

### Inferences
- With 12B active parameters, Nemotron 3.5 Super will likely be ~half the speed of the ~5–6B-active models (consistent with 3 Super's ~18 tok/s).
- Qwen3.8-Flash-Next at Q4 (~100–111 GB) likely does not fit fully in a 96 GB GPU allocation with long context on Windows; a smaller quant (Q3/IQ3) or partial CPU offload may be needed. The earlier "75–91 GB" figure probably refers to a 3-bit or Strix-tuned mix.
- For Ali's app (a commercial product that is literally an AI assistant), the Qwen Community License's "AI work-assistant business needs a separate licence" clause is a **real risk** for shipping Qwen3.8-Flash-Next. MIT (Ling-3.2-air), Apache-2.0 (Qwen3.8-27B, gpt-oss-120b, Qwen3-Coder-Next) are safe.

### Gaps
- Exact Q4/Q5/Q6 file sizes for Qwen3.8-Flash-Next, Ling-3.2-air, Nemotron 3.5 could not be read (HF blocked).
- No Strix Halo tok/s for Ling-3.2-air or Nemotron 3.5 Super VL found.
- Whether LM Studio's bundled llama.cpp runtime (Windows) already includes `bailingmoe3` (Ling-3.2-air) — not confirmed.
- No measurement of Qwen3.8-Flash-Next on Windows/LM Studio specifically (all found numbers are Linux/llama.cpp forks).

## 2. Newer (Oct–Dec 2026) open models that fit 128 GB

### Takeaway
Candidates exist but most are either too big for a comfortable fit (DeepSeek V4-Flash ~104–135 GB at 3-bit, Hy4 flash Q4 ~157 GiB, GLM-5.3-Flash only at 2-bit), small (Inkling 2 Mini), or not supported in stock llama.cpp (Kolibri-1). None clearly beats the Qwen3.8 / Ling-3.2-air / gpt-oss tier for this machine. No "Qwen4" open weights found; Qwen3.8-Flash-Next is called a "Qwen4 preview".

### Cited Findings
- **DeepSeek V4-Flash 0731**: 284B total / 13B active, MIT, ~104–135 GB at 3-bit; runs in mainline llama.cpp at 3-bit on a 128 GB machine (aggregator claims) — [pasqualepillitteri](https://pasqualepillitteri.it/en/news/14005/best-local-llm-2026); [localclaw](https://localclaw.io/ram/128gb); [geotoolbox](https://geotoolbox.ai/blog/best-open-source-llms)
- **Hy4 flash (Tencent)**, 220B: official AngelSlim Q4_K_M = **156.79 GiB** (too big); lightest quant ~84.7 GB. llama.cpp support **conflict**: merged 25 Nov 2026 (PR #32960, release v1.1.0) per ModelFit/Kaitchup vs older cards requiring unmerged PR #32517 — [AngelSlim GGUF](https://huggingface.co/AngelSlim/Hy4-flash-GGUF); [ModelFit](https://modelfit.io/blog/tencent-hy4-flash-open-weights/); [Kaitchup](https://kaitchup.substack.com/p/inkling-2-mini-in-8-gb-and-hy4-flash); [llama.cpp PR #32517](https://github.com/ggml-org/llama.cpp/pull/32517)
- **GLM-5.3-Flash**: fits 128 GB only at 2-bit (quality loss) — [pasqualepillitteri](https://pasqualepillitteri.it/en/news/14005/best-local-llm-2026)
- **Inkling 2 Mini (Thinking Machines, 20 Nov 2026)**: small (runs in ~8 GB); unsloth GGUF; needs llama.cpp b12642+ for partial offload; looped-architecture PR #32695 — [Kaitchup](https://kaitchup.substack.com/p/inkling-2-mini-in-8-gb-and-hy4-flash); [HN](https://news.ycombinator.com/item?id=50581260)
- **Kolibri-1 (Aleph Alpha)**: Apache-2.0; **not supported in stock llama.cpp** — community patch on an old commit only — [Hob-forge GGUF](https://huggingface.co/Hob-forge/Kolibri-1-GGUF)
- **Arete-27B** (Nous Research fine-tune of Qwen3.8-27B) — [geotoolbox](https://geotoolbox.ai/blog/best-open-source-llms)
- MiniMax-M2.7 (230B) scored 39 on an AA index version — too large for 128 GB at good quant — [AA on X](https://x.com/ArtificialAnlys/status/2085878147782939064)

### Inferences
- Inkling 2 Mini could be a "tiny fast helper" model, but no quality data was found to rank it.
- DeepSeek V4-Flash at 3-bit would leave almost no room for context in a 96 GB GPU allocation; not recommended as default.
- **Checked 2026-12-06 (Ali asked "can DeepSeek V4-Flash-0731 run on my laptop?"):**
  - Parameters **284B** total / 13B active (HF model pages), not 304B.
  - Smallest 2-bit file: bullerwins `IQ2_XS-Experts-Q8_0` = **87.90 GB / 81.86 GiB**; it leaves ~14 GiB of a 96 GB carveout, so the 10.15 GiB DSpark drafter (speed-up) does NOT also fit. Quality loss is large: KLD 0.60, same top word 75 % vs 84 % for the 3-bit mix (bullerwins table) — more than "a little weaker". [bullerwins GGUF](https://huggingface.co/bullerwins/DeepSeek-V4-Flash-0731-GGUF)
  - Strix Halo reports are 3-bit (~97–106 GiB) on Linux-style setups (ROCm toolbox, GTT 124 GiB): 11.45 → 15.28 tok/s with DSpark, ~14.1 without; author later said the post was written with an AI and others disputed the numbers. [unsloth discussion #38](https://huggingface.co/unsloth/DeepSeek-V4-Flash-0731-GGUF/discussions/38). German write-up: mainline llama.cpp 11.94 tok/s, fork + DSpark 24–28. [huppiflupp](https://github.com/huppiflupp/strix-halo-deepseek-v4). No Windows and no 2-bit measurement found.
  - Windows >64 GB loads: LM Studio #1790 still open (last comment 17 Jun 2026, no fix). But one user loads 87.2 GB and 101.79 GB models on Windows with llama-server Vulkan after a **fixed 112 GiB pagefile on C:** (driver 32.0.32015.16001). [Shawn206115/strix-halo-windows-llm](https://github.com/Shawn206115/strix-halo-windows-llm)
  - Verdict: possible but unproven on Windows; needs the pagefile fix and a load test on the PX13 itself; not the first model to install.

### Gaps
- No Mistral or GLM "Air"-sized Oct–Dec 2026 release found in search.
- No Strix Halo speeds for any of these newer models.
- Inkling 2 Mini licence and parameter counts not confirmed.

## 3. Speculative decoding / MTP in LM Studio on Windows

### Takeaway
MTP speculative decoding is **stable in LM Studio since 0.4.14 (22 May 2026)** for GGUF/llama.cpp models with MTP heads (e.g. Qwen3.6-35B-A3B-MTP, Qwen3.6-27B-MTP). It gives ~1.4x on MoE and ~2x on dense 27B on Strix Halo. For Qwen3.8 models, MTP drafting in LM Studio is **not confirmed** — most Strix Halo MTP results use llama.cpp forks/PRs outside LM Studio.

### Cited Findings
- LM Studio 0.4.14 moved MTP from beta to stable; enable at model load; example models Qwen3.6-35B-A3B-MTP-GGUF and Qwen3.6-27B-MTP-GGUF — [LM Studio changelog](https://lmstudio.ai/changelog/lmstudio/lmstudio-v0.4.14); [LM Studio on X](https://x.com/lmstudio/status/2057889028578455905)
- Unconfirmed: LM Studio 0.4.22 added MTP assistant-drafter support on llama.cpp path (forum claim only) — [HF forum](https://discuss.huggingface.co/t/trying-to-improve-output-speed-with-mlx-models-on-lm-studio/180696)
- Qwen3.8 MLX + MTP drafter: "No compatible draft models found"; spec decoding not supported for batched vision models (MLX path — Mac only, but shows VLM limitation) — [HF forum](https://discuss.huggingface.co/t/trying-to-improve-output-speed-with-mlx-models-on-lm-studio/180696)
- Qwen3.8 MTP GGUFs need llama.cpp PR #30592 for draft-MTP; target model loads in recent LM Studio — [orcarouter card](https://huggingface.co/orcarouter/Qwen3.8-Flash-Next-Uncensored-GGUF)
- Gains on Strix Halo: Qwen3.6-35B-A3B 49.5 → 69.4 tok/s (1.40x) — [Caleb Coffie](https://calebcoffie.com/blog/benchmarking-llama-cpp-mtp-on-strix-halo); Qwen3.8-27B ~2x (e.g. 8.4 → 18.7 at Q6; IQ4 14.1 → FP4+MTP 38.6) — [MikeVeerman](https://github.com/MikeVeerman/qwen38-27-Strix-Halo-bench/tree/main); [tokenmark](https://tokenmark.app/model/Qwen3.8-27B/strix-halo); [daily.dev](https://daily.dev/posts/jodyebgl9)
- Classic draft-model speculative decoding in LM Studio since 0.3.10 — [LM Studio blog](https://lmstudio.ai/blog/lmstudio-v0.3.10)

### Inferences
- Dense models gain most (Qwen3.8-27B becomes usable for coding at ~18–25 tok/s). MoE gains are smaller.

### Gaps
- No Windows-specific MTP measurements found.
- Unclear whether LM Studio's current runtime includes the Qwen3.8 MTP PR (#30592).

## 4. Best local models for agentic tool use (function calling) + summary picks

### Takeaway
On vendor tool-use benchmarks, **Qwen3.8-Flash-Next (Toolathlon 73.5)** leads, then **Qwen3.8-27B (67.1)**; Ling-3.2-air is pitched for office automation (AutomationBench 61%) but has a reported high hallucination rate. gpt-oss-120b is a fast, Apache-licensed generalist.

### Cited Findings
- Toolathlon Verified: Qwen3.8-Flash-Next 73.5, DeepSeek-V4-Flash-0731 70.3, Qwen3.8-27B 67.1, Qwen3.7-Plus 50.6 (vendor) — [Codersera](https://codersera.com/blog/qwen-3-8-flash-complete-guide-2026/)
- Ling-3.2-air: AutomationBench-AA 61%, Terminal-Bench 4.0 27%; 49.3% hallucination rate noted — [ai-tldr](https://ai-tldr.dev/models/ling-3-2-air/); [i10x](https://i10x.ai/news/ant-ling-3-2-air-open-weights-124b-workflow-automation)
- Qwen3-Coder-Next: SWE-bench Verified ~71% with agent scaffolds (OpenHands etc.) — [arXiv](https://arxiv.org/html/2603.00729v1)

### Inferences (candidate shortlist — needs Ali's choice and local testing)
| Job | Candidate | Total/active | Licence | Strix Halo speed (found) |
|---|---|---|---|---|
| Daily chat (fast) | Qwen3.6-35B-A3B Q4 | 35B/3B | Apache-2.0 (training knowledge) | 62–77 tg, ~1,000 pp; ~70 with MTP |
| Daily chat | gpt-oss-120b MXFP4 (~63 GB, earlier round) | 117B/5.1B | Apache-2.0 | 31–56 tg; watch Windows Vulkan long-context |
| Big brain | Qwen3.8-Flash-Next Q4 / Q3 | 125B/~6B | Qwen Community 1.0 (assistant-business restriction!) | ~23–27 tg, ~1,760 pp |
| Big brain (MIT) | Ling-3.2-air Q4_K_M | 124B/5.5B | MIT | not measured |
| Big brain | Nemotron 3.5 Super VL | 120B/12B | OpenMDW 1.1 | not measured (3 Super ~18) |
| Coding | Qwen3.8-27B Q6 + MTP | 27B dense | Apache-2.0 | ~14 base, ~18–25 MTP |
| Coding | Qwen3-Coder-Next Q4 | 80B/3B | Apache-2.0 (training knowledge) | ~43–62 tg |

- For an app Ali may sell as an AI assistant, MIT/Apache models are the safe default; Qwen3.8-Flash-Next would need legal check or a separate licence.

### Gaps
- No independent (non-vendor) tool-calling benchmark comparison across these local models found (e.g. BFCL for Dec 2026).
- OpenMDW 1.1 terms not read in full.
- Quality of Qwen3.6-35B-A3B and gpt-oss-120b on current AA index not retrieved.
