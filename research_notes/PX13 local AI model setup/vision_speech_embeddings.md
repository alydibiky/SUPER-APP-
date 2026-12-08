# Local vision, speech and embedding models for the PX13 (Strix Halo, 128 GB, Windows 11), December 2026

Research note. **Read this first:** the session's network blocked huggingface.co, arxiv.org, docs.cohere.com, amd.com and the-decoder.com. Most findings below come from search-result snippets, not full pages, and the main model cards could not be opened. Anything marked "prior knowledge" was not re-checked in this session. Re-open the cited model cards before committing to a model, especially for licences.

## (a) Vision: which local models are best for photos, floor plans and technical drawings, and Arabic document OCR? Does LM Studio support them on Windows/AMD?

### Takeaway
For general vision and drawing understanding, the leading candidates are **Gemma 4** (AMD and LM Studio supported it from day 0 on Ryzen AI Max), **Qwen3-VL** (32B and smaller sizes are in the LM Studio catalogue, and it is strong at OCR in many languages) and, as a heavy option, **Nemotron 3.5 Super VL** (120B MoE, 12B active, GGUF on LM Studio, needs about 70 GB or more). For Arabic document OCR, the best-evidenced open options are small Qwen-VL fine-tunes made for Arabic (**QARI-OCR**, **Baseer**) and **dots.ocr / dots.mocr** for layout-to-Markdown. Vision for **Qwen3.8-Flash-Next** needs a very recent llama.cpp, and LM Studio support for it is unconfirmed. No public benchmark compares these models on floor plans.

### Cited Findings
- AMD says Ryzen AI Max processors run Gemma 4 through LM Studio, with current Adrenalin drivers (day-0 support article; seen only as a snippet, because amd.com was blocked) — [AMD: Day 0 Support for Gemma 4](https://www.amd.com/en/developer/resources/technical-articles/2026/day-0-support-for-gemma-4-on-amd-processors-and-gpus.html)
- The LM Studio catalogue lists Qwen3-VL (including 32B) as Qwen's vision-language model with vision input and tool use. The model pages list OCR in 32 languages — [LM Studio qwen3-vl-32b](https://lmstudio.ai/models/qwen/qwen3-vl-32b); [LM Studio Hub qwen3-vl-2b](https://lmstudio.ai/gemgenpro/qwen3-vl-2b)
- A GGUF vision model needs an extra projector (mmproj) file. One Strix Halo guide lists "Add 0.931 GB mmproj" for a Qwen vision model (third-party) — [Tokios: Strix Halo model compatibility](https://docs.tokios.com/guides/strix-halo-model-compatibility)
- Blog-style rankings say Gemma 4 is the best overall local vision model, with Qwen3-VL, Qwen3.5 and Qwen3.8 leading document OCR and multilingual text. These have no independent benchmarks behind them — [PromptQuorum: Best Local Vision Models 2026](https://www.promptquorum.com/power-local-llm/local-vision-models-llava-ollama-2026); [InsiderLLM: vision models locally](https://insiderllm.com/guides/vision-models-locally/)
- Nemotron 3.5 Super VL: NVIDIA's 120B vision-language MoE (12B active), up to 1M context, vision input, tool use and reasoning, available as GGUF in LM Studio, with at least about 70 GB RAM for the smallest version — [LM Studio: nemotron-3.5-super-vl](https://lmstudio.ai/models/nemotron-3.5-super-vl)
- Qwen3.8-Flash-Next: many community GGUFs exist (unsloth, bartowski and others). Its vision support reached llama.cpp through a merged Unsloth branch and needed a fresh build from source. Some repos ship a separate projector (`--mmproj`). One repo warns that older llama.cpp, Ollama and LM Studio builds will not load the files — [MindStudio: Qwen 3.8 Flash Next vision local test](https://www.mindstudio.ai/blog/qwen-3-8-flash-next-vision-local-test/); [unsloth/Qwen3.8-Flash-Next-GGUF](https://huggingface.co/unsloth/Qwen3.8-Flash-Next-GGUF); [batiai/Qwen3.8-Flash-Next-GGUF](https://huggingface.co/batiai/Qwen3.8-Flash-Next-GGUF)
- A free-llm.com comparison of Qwen3.8 and Nemotron 3.5 Super VL looks unreliable (it lists 2024 release dates). Do not use it — [free-llm.com compare](https://free-llm.com/compare/qwen3-8-27b-gguf-vs-nemotron-3-5-super-vl)
- **Arabic OCR, dedicated models:**
  - QARI-OCR is built on Qwen2-VL-2B. QARI v0.2 reports WER 0.160 and CER 0.061 on text rich in diacritics (the authors' own evaluation; they claim an open-source state of the art). A newer QARI variant is built on Qwen3-VL-4B — [QARI-OCR arXiv 2506.02295](https://arxiv.org/abs/2506.02295); [When Do VLMs Help Arabic Manuscript OCR? arXiv 2608.22366](https://arxiv.org/pdf/2608.22366)
  - Baseer (Misraj, September 2025) fine-tunes Qwen2.5-VL-3B-Instruct on 500k pairs for Arabic document-to-Markdown and releases the Misraj-DocOCR benchmark. It claims to beat open and commercial alternatives — [Baseer arXiv 2509.18174](https://arxiv.org/pdf/2509.18174)
  - KITAB-Bench (8,809 samples): the best PDF-to-Markdown model, Gemini-2.0-Flash, reached only 65% accuracy. VLMs beat traditional OCR tools on character error rate — [KITAB-Bench arXiv 2502.14949](https://arxiv.org/html/2502.14949v2)
  - Fine-tuning Qwen3-VL-4B-Instruct for Arabic handwriting gave 8.59% CER on the paper's own validation set — [NakbaNLP 2026.42](https://aclanthology.org/2026.nakbanlp-1.42.pdf)
- **dots.ocr / dots.mocr:** community GGUFs need a llama.cpp build with DotsOCR support (`PROJECTOR_TYPE_DOTS_OCR`, b8731 or later for dots.mocr). Some cards point to a fork. Licence sources disagree: dots.ocr GGUF and linagora cards say MIT, the dots.mocr GGUF card says Apache-2.0. Upstream dots.ocr reports leading olmOCR-bench (79.1). Nothing found on its Arabic quality — [anthonym21/dots.ocr-GGUF](https://huggingface.co/anthonym21/dots.ocr-GGUF/blob/main/README.md); [SandLogic dots.mocr-GGUF](https://huggingface.co/SandLogicTechnologies/dots.mocr-GGUF); [linagora/dotsocr](https://huggingface.co/linagora/dotsocr/blob/main/README.md); [prithivMLmods/dots.ocr-GGUF](https://huggingface.co/prithivMLmods/dots.ocr-GGUF)
- Other OCR GGUFs exist (GLM-OCR from ggml-org, DeepSeek-OCR, "Unlimited-OCR"). Their Arabic quality was not checked — [ggml-org/GLM-OCR-GGUF](https://huggingface.co/ggml-org/GLM-OCR-GGUF/discussions); [DeepSeek-OCR-GGUF](https://huggingface.co/sabafallah/DeepSeek-OCR-GGUF)

### Inferences
- A practical stack: **Gemma 4 (26B-A4B) or Qwen3-VL-32B in LM Studio** for photos and drawings; the 26B-A4B MoE is fast on Strix Halo because only about 4B parameters are active per token. Add **a dedicated small Arabic OCR model** (QARI or Baseer, 2–4B, Qwen-VL-based, so likely to convert to GGUF with an mmproj) for scanned Arabic pages. Nemotron 3.5 Super VL fits in 128 GB but leaves little room for other models.
- For floor plans, a general VLM should describe the plan, but **measurements must come from code** (vector PDF parsing or the drawing's dimension text), not from the model's reading of pixels. This fits Ali's rule that code decides exact things.
- The licences of Gemma 4 and Qwen3-VL were not verified here. Prior knowledge, unverified: Qwen3-VL is Apache-2.0; Gemma licences have historically been Google's own terms. Check both.
- Ling-3.2-air: no search results covered it, so it cannot be recommended.

### Gaps
- No floor-plan or architectural-drawing benchmark was found for any local model.
- No shared 2026 Arabic OCR benchmark covers Qwen3-VL, Gemma 4, dots.ocr and QARI together.
- Not confirmed: whether LM Studio for Windows loads vision for Qwen3.8-Flash-Next, dots.ocr or QARI out of the box.
- No tokens-per-second numbers for these vision models on Strix Halo under Windows (Vulkan or ROCm).
- The licences of QARI and Baseer weights were not checked (Hugging Face was blocked).

## (b) Speech: Arabic (incl. Egyptian) and English speech-to-text, and Arabic text-to-speech

### Takeaway
**Cohere Transcribe Arabic** (July 2026, Apache-2.0 open weights) appears to be the most accurate open Arabic ASR model: about 24% average WER on the Open Universal Arabic ASR Leaderboard, against about 37% for Whisper large-v3 (reported second-hand). Its Windows/AMD runtime path is unclear. **Qwen3-ASR-1.7B**, and its Egyptian fine-tune **QwenCleo-ASR**, is the second option. **Whisper large-v3 in whisper.cpp** is the safe, easy-to-run fallback, but weak on Egyptian Arabic (about 50% WER on one Egyptian test). For Egyptian TTS, **NAMAA-Egyptian-TTS** (MIT, 0.5B) and **VoiceTut-TTS** (Apache-2.0) are the open commercial-friendly options, with data-provenance caveats.

### Cited Findings
- **Cohere Transcribe Arabic:** released 7 July 2026 under Apache-2.0. It is on Hugging Face, through the Cohere API with free rate-limited access, and via a paid "Model Vault". An earlier 06-2026 checkpoint also exists. The PyPI `cohere-transcribe` package is unofficial — [HF: CohereLabs/cohere-transcribe-arabic-07-2026](https://huggingface.co/CohereLabs/cohere-transcribe-arabic-07-2026); [HF: 06-2026](https://huggingface.co/CohereLabs/cohere-transcribe-arabic-06-2026); [Cohere blog](https://cohere.com/blog/transcribe-arabic); [Cohere docs](https://docs.cohere.com/docs/transcribe-arabic); [PyPI cohere-transcribe](https://pypi.org/project/cohere-transcribe/); [Middle East AI News](https://www.middleeastainews.com/p/cohere-launches-transcribe-arabic)
  - Licence: Apache-2.0, according to search snippets of Cohere's docs and press coverage. The task's "non-commercial?" worry was not supported by these snippets, but the model card could not be opened to check for gating or an acceptable-use policy.
  - Accuracy: a GitHub issue reports, on the Open Universal Arabic ASR Leaderboard, an average of 24.19% WER for Cohere Transcribe Arabic, against 36.86% for zero-shot Whisper large-v3 and 40.05% for large-v3-turbo. These are second-hand numbers — [Speech-Next issue #2](https://github.com/Speech-Next/voxcpm2-arabic-dialects-turbo/issues/2); [Open Universal Arabic ASR Leaderboard paper](https://arxiv.org/pdf/2412.13788)
  - Not found: parameter count and Windows/AMD runtime support (GGUF, whisper.cpp, ONNX).
- **Qwen3-ASR:** the technical report claims the 1.7B model is state of the art among open-source ASR models and lists Arabic among its languages. No dialect-level Egyptian figure was found — [Qwen3-ASR Technical Report](https://arxiv.org/html/2601.21337); [GitHub QwenLM/Qwen3-ASR](https://github.com/QwenLM/Qwen3-ASR)
  - QwenCleo-ASR (1.7B, fine-tuned for Egyptian and Arabic↔English code-switching) reports 19.85% WER overall and 19.08% on Arabic, on its own 3,699-utterance test set, and claims to beat base Qwen3-ASR — [PyPI qwencleo-asr](https://pypi.org/project/qwencleo-asr/)
  - Lemura Arabic ASR (a LoRA on Qwen3-ASR-1.7B) reports a 22.6% average WER across six Arabic benchmarks and 43.2 on Casablanca Darija — [Friendli: lemura-arabic-asr-qwen3](https://friendli.ai/models/lemuralabs/lemura-arabic-asr-qwen3)
- **Whisper on Egyptian Arabic:** one Egyptian benchmark repo reports Whisper large-v3 at 50.10% WER (RTF 0.156). A "Whisper-v3-turbo Egyptian CS" row shows 55.36% (RTF 0.060), possibly a fine-tune — [Saher-AI-ML Egyptian ASR evaluation](https://github.com/Saher-AI-ML/Egyptian-Arabic-ASR-Evaluation-and-Long-Form-Transcription)
  - Zero-shot WER on Casablanca Egyptian was 65.0%, and 62.7% after a LoRA (n=100 per dialect) — [dev-ahmedhany/whisper-large-v3-turbo-arabic-ft-lora](https://huggingface.co/dev-ahmedhany/whisper-large-v3-turbo-arabic-ft-lora)
  - On the Almieyar multi-dialect benchmark, Whisper large-v3 had 49.5% overall WER, against 35.0% for GPT-4o-transcribe (the source for this was a search snippet citing the Ramsa paper) — [Ramsa arXiv 2603.08125](https://arxiv.org/pdf/2603.08125)
  - A community dialect fine-tune of turbo exists — [oddadmix/whisper-large-v3-turbo-arabic-dialectal](https://huggingface.co/oddadmix/whisper-large-v3-turbo-arabic-dialectal)
- Audar-ASR: no results surfaced. Sada-ASR (a production multidialect Arabic ASR paper, November 2026) appeared in results but was not read — [Sada-ASR arXiv 2611.19512](https://arxiv.org/pdf/2611.19512)
- **Arabic and Egyptian TTS:**
  - NAMAA-Egyptian-TTS: 0.5B, a fine-tune of Chatterbox Multilingual, MIT licence (commercial use allowed with attribution). A 2026 audit flags its training data as undocumented — [HF NAMAA-Egyptian-TTS](https://huggingface.co/NAMAA-Space/NAMAA-Egyptian-TTS); [arXiv 2612.01343](https://arxiv.org/html/2612.01343)
  - VoiceTut-TTS: fine-tuned from OmniVoice on about 380 h of Egyptian podcast speech, with 15 built-in voices, zero-shot cloning and Arabic↔English code-switching. The GitHub repo is Apache-2.0, and the HF card points to the base-model licence — [GitHub VoiceTuT-TTS](https://github.com/MohammedAly22/VoiceTuT-TTS); [HF VoiceTut-TTS](https://huggingface.co/mohammedaly22/VoiceTut-TTS)
  - An Egyptian Arabic fine-tune of Chatterbox is Apache-2.0, following its base model — [HF AliAbdallah/egyptian-arabic-tts-chatterbox](https://huggingface.co/AliAbdallah/egyptian-arabic-tts-chatterbox)
  - NileTTS-XTTS has a 38 h Egyptian dataset; its licence was not found. (Coqui XTTS's licence has historically been non-commercial; prior knowledge, unverified) — [arXiv 2612.01343](https://arxiv.org/html/2612.01343)
  - Fish-Speech / OpenAudio S1 is CC-BY-NC-SA, so it is **not commercial** — [arXiv 2612.01343](https://arxiv.org/html/2612.01343)
  - The arXiv audit "Right Words, Wrong Dialect" (December 2026) found licence problems in the Egyptian-capable candidates, used unmodified **VoxCPM2** weights as its base, and says no licensed Egyptian training data with acceptable provenance exists beyond two synthetic NileTTS voices. It also argues that standard metrics pick the wrong model for Egyptian voice cloning — [arXiv 2612.01343](https://arxiv.org/html/2612.01343)
  - Another paper describes a synthetic-data pipeline for training dialectal TTS — [arXiv 2602.15675](https://arxiv.org/html/2602.15675v1)

### Inferences
- Speech-to-text plan: start with **whisper.cpp (Vulkan build) + ggml large-v3** because it runs reliably on AMD under Windows. Then test **Cohere Transcribe Arabic** and **Qwen3-ASR-1.7B / QwenCleo** in Python (PyTorch on CPU, or ROCm/DirectML if available) on Ali's own Egyptian recordings, and pick by measured WER. All the Egyptian WER numbers above use different test sets and normalisation, so they are **not directly comparable**.
- Prior knowledge, unverified here: Whisper weights are MIT, whisper.cpp is MIT and has a Vulkan GPU backend that works on AMD under Windows, and Qwen3-ASR is Apache-2.0.
- For TTS, NAMAA (MIT) or VoiceTut (Apache-2.0) are the shortlist, but check the licence of their base models (Chatterbox is MIT by prior knowledge; OmniVoice's licence is unknown). Treat training-data provenance as a risk if the app will be sold.

### Gaps
- Not found: Cohere Transcribe Arabic's parameter count, whether it is gated, and whether it has a GGUF, ONNX or whisper.cpp path.
- No whisper.cpp Vulkan speed numbers on the Radeon 8060S were found.
- Nothing found on Audar-ASR.
- No measured, independent Egyptian WER for Cohere Transcribe Arabic or base Qwen3-ASR.
- No Arabic TTS model was found with a confirmed Windows/AMD runtime (most are PyTorch-only).

## (c) Embeddings and rerankers for RAG over Arabic and English books

### Takeaway
**Qwen3-Embedding (0.6B / 4B / 8B, Apache-2.0, official GGUF, runs in llama-server with `--embedding --pooling last`)** is the strongest-documented multilingual option and explicitly covers Arabic dialects including Egyptian. Pair it with **Qwen3-Reranker (0.6B / 4B)**; only community GGUFs were found for the reranker. **BGE-M3 + bge-reranker-v2-m3** is the proven, lighter fallback. **Swan** (Arabic-specific) beats multilingual-e5-large on ArabicMTEB. **Jina v4 is not usable commercially.** No Arabic-specific scores were found for Qwen3-Embedding or BGE-M3.

### Cited Findings
- Qwen3-Embedding-8B scored 70.58 on MTEB Multilingual (as of 5 June 2025, so the ranking may have changed). The series supports more than 100 languages, and the language list names Arabic dialects including Standard, Levantine, Egyptian and Najdi — [Qwen blog: Qwen3 Embedding](https://qwenlm.github.io/blog/qwen3-embedding/); [GitHub QwenLM/Qwen3-Embedding](https://github.com/QwenLM/Qwen3-Embedding); [arXiv 2506.05176](https://arxiv.org/pdf/2506.05176)
- Reranker scores on MMTEB-R: 66.36 for Qwen3-Reranker-0.6B and 72.74 for 4B. There is no Arabic breakdown — [GitHub QwenLM/Qwen3-Embedding](https://github.com/QwenLM/Qwen3-Embedding)
- The official Qwen3-Embedding-0.6B-GGUF is Apache-2.0 and is served with `llama-server --embedding --pooling last`. Community GGUFs exist for the 4B embedding model and the 0.6B reranker — [HF Qwen/Qwen3-Embedding-0.6B-GGUF](https://huggingface.co/Qwen/Qwen3-Embedding-0.6B-GGUF); [README](https://huggingface.co/Qwen/Qwen3-Embedding-0.6B-GGUF/raw/main/README.md); [dengcao/Qwen3-Embedding-4B-GGUF](https://huggingface.co/dengcao/Qwen3-Embedding-4B-GGUF); [Mungert/Qwen3-Reranker-0.6B-GGUF](https://huggingface.co/Mungert/Qwen3-Reranker-0.6B-GGUF)
- Qwen3-VL-Embedding and Qwen3-VL-Reranker exist for multimodal retrieval, for example of scanned pages as images — [arXiv 2601.04720](https://arxiv.org/pdf/2601.04720)
- ArabicMTEB covers 8 tasks and 94 datasets (cross-lingual, multi-dialect, multi-domain). Swan-Large is state of the art on it and beats multilingual-e5-large in most Arabic tasks; Swan-Small beats multilingual-e5-base (NAACL 2025 Findings) — [Swan & ArabicMTEB arXiv 2411.01192](https://arxiv.org/html/2411.01192v3); [ACL Anthology](https://preview.aclanthology.org/moar-dois/2025.findings-naacl.263.pdf)
- jina-embeddings-v4 is under the Qwen Research License, with **no commercial use**. Jina says other current models are CC-BY-NC-4.0, and that Elastic has sold commercial licences for Jina models since 10 August 2026, though this may not cover v4 — [HF jinaai/jina-embeddings-v4](https://huggingface.co/jinaai/jina-embeddings-v4); [Jina contact-sales](https://jina.ai/en-US/contact-sales/)

### Inferences
- Recommended start: **Qwen3-Embedding-4B (Q8 GGUF) in LM Studio or llama-server** + **Qwen3-Reranker-0.6B or 4B**, then test against BGE-M3 on a small hand-labelled set of Arabic and English questions from Ali's own books, and report the honest hit rate. With 128 GB, even the 8B embedder fits easily; the cost is indexing speed.
- Prior knowledge, unverified here: BGE-M3 (about 568M params) is MIT, has dense, sparse and multi-vector modes and an 8k context, and GGUFs exist. bge-reranker-v2-m3 is Apache-2.0. multilingual-e5 is MIT. The Swan licence was not checked.
- Arabic text normalisation (alef and yaa variants, diacritics, tatweel) before indexing is code-side work that likely matters as much as the choice of model.

### Gaps
- No ArabicMTEB or MTEB-Arabic scores were found for Qwen3-Embedding, BGE-M3 or the rerankers.
- Not confirmed: whether LM Studio's embeddings endpoint loads Qwen3-Reranker. Rerankers usually need llama-server's `--reranking` or a separate runtime.
- Not checked: the Swan licence and whether a Swan GGUF exists.
- No embedding-throughput numbers on Strix Halo.
