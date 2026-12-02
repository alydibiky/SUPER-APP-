# Best open-weight LLMs for Arabic (MSA, Egyptian, code-switching, classical) on a 128 GB Strix Halo laptop — Dec 2026

> Method note: this session could not open huggingface.co or crfm.stanford.edu directly (blocked by the network settings), so every finding below comes from web-search summaries of those pages, not from reading the pages themselves. Exact numbers should be checked on the live leaderboards and model cards before anything final is decided. Vendor-reported scores are marked as such.

## Draft ranked shortlist (for the report writer; reasoning in sections below)

| Rank | Model | Why | Licence | GGUF | Approx. speed on Strix Halo (llama.cpp, Q4-ish) |
|---|---|---|---|---|---|
| 1 | **Gemma 4 31B Instruct** (dense) | Best open-weight model on HELM Arabic Enterprise; 1st of 67 systems in a 2026 Arabic task-suite paper; Gemma tokenizer is relatively efficient for Arabic | Gemma licence/terms (check the 2026 card; not verified here) | Yes (QAT Q4_0 is widely used) | ~10–11 tok/s plain; ~24 tok/s with MTP (multi-token prediction) |
| 2 | **Fanar-2-27B-Instruct** (QCRI, Gemma-3-27B base) | Arabic-centric; reports best-in-class dialect results among similar sizes, Egyptian listed among its dialects; Islamic-content focus (Fanar-Sadiq is the top Arabic model on IslamicMMLU) | Apache-2.0 | **No official GGUF found**; a third-party site says community GGUFs exist, but I could not confirm any | Not measured; dense 27B, so likely similar to Gemma 4 31B (~10–13 tok/s), which is an inference |
| 3 | **Qwen3.6-35B-A3B** (MoE) or the newer **Qwen3.8-27B** | Fast MoE; Qwen models lead in QIMMA coding and score well overall; good for code-switching or technical English terms | Qwen models are usually Apache-2.0 (not verified for 3.6/3.8 here) | Yes (bartowski Qwen3.8-27B-GGUF exists; Qwen3.6 GGUFs are widely benchmarked) | 35B-A3B: ~55–65 tok/s (up to ~81 at Q4_0); dense 27B: ~11.6 tok/s (~21 with MTP) |
| 4 | **gpt-oss-120b** | 83.5% average on a community Arabic/Islamic (ILMAAM) evaluation; runs fast on 128 GB | Apache-2.0 | Yes | ~40–54 tok/s generation |
| 5 (niche) | **Jais 2 70B Chat / Jais 3 32B** or **Nile-Chat-12B** (Egyptian specialist) | Jais-2-70B tops ArabicMMLU and ArabCulture in QIMMA; Nile-Chat leads Egyptian DialectalArabicMMLU among the models shown | Jais: Apache-2.0; Nile-Chat: Gemma licence | Jais 2: official GGUF (8B confirmed); Nile-Chat: not checked | 70B dense would be slow (~5 tok/s, an inference); 12B fast |

---

## 1. What do the 2026 Arabic benchmarks show, and which open models lead?

### Takeaway
On the newest independent leaderboards, **Gemma 4 31B** is the strongest open-weight general model for Arabic (HELM Arabic 0.823; best open model on HELM Arabic Enterprise at 0.738). Arabic-specialist models (Jais 2 70B, Karnak, Fanar, Falcon-H1 Arabic) win on specific domains such as culture, law and dialect. Qwen leads on Arabic coding and STEM. No single leaderboard tests all of the requested models side by side.

### Cited Findings
- HELM Arabic (Dec 2025, Stanford CRFM and Arabic.AI): the top 10 included four open-weight models: Qwen3-235B-A22B-Instruct-2507, Llama 4 Maverick, Qwen3-Next-80B-A3B and DeepSeek v3.1. Qwen3-235B was reported as the top open model at 0.786 (this figure comes from a secondary blog). — [HELM Arabic blog](https://crfm.stanford.edu/2025/12/18/helm-arabic.html); [HELM Arabic leaderboard](https://crfm.stanford.edu/helm/arabic/latest/)
- The latest HELM Arabic leaderboard lists Gemma 4 31B Instruct at 0.823. The top rows are Arabic.AI's own model and closed Claude, GPT and Gemini models. — [HELM Arabic leaderboard](https://crfm.stanford.edu/helm/arabic/latest/)
- HELM Arabic Enterprise (May 2026; six tasks covering content generation, financial reasoning and legal QA): "Gemma 4 31B Instruct achieved the highest mean score (0.738) among open-weights multilingual models, and the third highest score overall." Qwen3 and Qwen3.5 were also evaluated (scores not retrieved). Models that cannot turn thinking off (for example Gemini 3) were excluded. — [HELM Arabic Enterprise](https://crfm.stanford.edu/2026/05/26/helm-arabic-enterprise.html)
- QIMMA (TII, April 2026; 109 curated subsets, more than 52k samples, 46 models): Jais-2-70B-Chat ranks highest on ArabicMMLU and ArabCulture. Karnak leads on 3LM STEM and ArabLegalQA. Qwen3.5-397B leads HumanEval+ and MBPP+. Smaller specialists (Fanar-1-9B, ALLaM-7B) beat much larger multilingual models in some domains. — [QIMMA HF blog](https://huggingface.co/blog/tiiuae/qimma-arabic-leaderboard); [QIMMA paper](https://arxiv.org/pdf/2604.03395)
- One commentary says a Qwen model scored higher overall on QIMMA than Jais and Egypt's Karnak (which is itself built on Qwen). This conflicts with the blog's emphasis on the specialists. — [Coffee in the Desert](https://jessemarks.substack.com/p/the-rise-of-frontier-arabic-ai)
- A 2026 paper evaluating 67 systems on Arabic tasks and dialects ranks Gemma-4-31B first (mean 71.81). Qwen3.5-27B scores 65.96. — [arXiv 2611.10802](https://arxiv.org/pdf/2611.10802)
- Open Arabic LLM Leaderboard (OALL v2), all vendor or secondary reports: Falcon-H1-Arabic-34B 75.36%, Falcon-H1-Arabic-7B 71.47%, Jais-2-8B 72.40%, Jais-2-70B 79.36%, Fanar-1-9B-Instruct 68.97%. These come from different suite versions and are not directly comparable. — [annota8](https://annota8.ai/blog/arabic-llm-benchmark-landscape-2026.html); [azrty](https://www.azrty.com/blog/best-arabic-llm-for-business-jais-2-falcon-or-gpt-5); [TII](https://tii.ae/insights/uae-built-arabic-ai-model-outperforms-systems-twice-its-size)
- Gemma 4 26B-A4B scores 86.3% on MMMLU (multilingual, not Arabic only) against 85.2% for Qwen3.6-35B-A3B. Gemma 4 31B has the edge on multilingual reasoning. — [Regolo](https://regolo.ai/gemma-4-31b-vs-qwen3-6-35b-a3b-when-to-use-which/)
- gpt-oss: a community evaluation found gpt-oss-120b at an 83.52% average and gpt-oss-20b at 74.88% across MMLU, ArabicMMLU and ILMAAM (Arabic and Islamic knowledge). The gap is largest on ArabicMMLU (more than 16 points). No HELM Arabic result for gpt-oss was found. — [HF community blog (mirror)](https://hf-mirror.492719920.workers.dev/blog/Omartificial-Intelligence-Space/gpt-oss-eval-on-ilmaam-benchamrks)
- Jais 2 (8B and 70B Chat) and Jais 3 (0.9B to 375B-A23B, including a 32B dense and MoVA-36B-A4B; Egyptian named in the announcement) are reported by secondary sources. — [Jais 2 arXiv](https://arxiv.org/abs/2608.13580); [miraflow Jais 3](https://miraflow.ai/blog/jais-3-explained-open-arabic-llm-375b-moe-benchmarks-2026); [Jais 3 paper](https://arxiv.org/pdf/2611.10224)
- Qwen3.8: the official Qwen GitHub lists Qwen3.8-27B (2026-08-14). Qwen3.8-Flash is described as the production version of Qwen3.8-Flash-Next. No Arabic-specific results were found. — [QwenLM/Qwen3.8](https://github.com/QwenLM/Qwen3.8); [Alibaba Qwen3.8-Max](https://home.alibabagroup.com/document-2021044032125272064)
- Horus 1.0-4B (Egyptian startup) is covered by the press only: 88% MMLU, 67% ERQA, and weaker maths (33% against Qwen's 40% on AraMath). No Egyptian-dialect benchmark was reported. — [Middle East AI News](https://www.middleeastainews.com/p/egypt-open-source-llm-horus); [iAfrica](https://iafrica.com/egyptian-startup-releases-open-source-ai-model-that-outperforms-larger-global-rivals-on-key-benchmarks/)
- Karnak (40B, Egypt's national LLM, Feb 2026, Qwen-based) appears in Fanar 2.0's tables (77.83 on one Arabic-knowledge measure). One tracker lists it as Apache-2.0. — [Fanar 2.0 paper](https://arxiv.org/pdf/2603.16397); [Bayanat tracker](https://www.bayanatlabs.com/tools/arabic-ai-model-tracker)

### Inferences
- For general Arabic business work, **Gemma 4 31B** has the strongest independent evidence (two separate HELM boards plus one academic paper). Specialist scores (Falcon-H1 Arabic, Jais) are mostly self-reported on OALL.
- **Gemma 4 26B-A4B** is a likely speed-first alternative (MoE with about 4B active parameters, so probably about 4–5x faster than the 31B), but I found no Arabic-specific score for it.
- Karnak (40B dense) and Jais 2 70B would be slow on Strix Halo. The 70B is probably not worth it for daily chat.

### Gaps
- Exact current HELM Arabic and QIMMA ranks for Qwen3.6, Qwen3.8 or Qwen3.8-Flash-Next, gpt-oss-120b and Fanar-2: the leaderboard pages could not be opened.
- BALSAM and AraGen 2026 results were not found in this pass.
- I found no Arabic benchmark for Gemma 4 26B-A4B and none for Qwen3.8-Flash-Next.

## 2. Fanar-2-27B-Instruct: licence, Egyptian support, GGUF?

### Takeaway
Fanar-2-27B-Instruct is **Apache-2.0** and is continually pre-trained from Gemma-3-27B. Its report claims best-in-class dialect results, and Egyptian is listed among its dialects. However, **I could not confirm any GGUF**. QCRI ships only safetensors (Transformers/vLLM).

### Cited Findings
- The Hugging Face card's metadata says `license: apache-2.0`. — [HF README](https://huggingface.co/QCRI/Fanar-2-27B-Instruct/blob/main/README.md)
- It is continually pre-trained from Gemma-3-27B on 120B curated tokens, using about 8x fewer tokens than Fanar 1. The report claims gains of +9.1 in Arabic knowledge, +7.3 in language, +3.5 in dialects and +7.6 in English. — [arXiv 2603.16397](https://arxiv.org/abs/2603.16397)
- The Fanar 2.0 report says Fanar is "best in class on most dialectal tasks" and compares it with Karnak and others. Per-dialect (Egyptian) numbers were not retrieved. — [Fanar 2.0 PDF](https://arxiv.org/pdf/2603.16397)
- A model tracker lists Fanar 2.0 (27B, Apache-2.0) with Egyptian among its dialects. — [Bayanat tracker](https://www.bayanatlabs.com/tools/arabic-ai-model-tracker)
- GGUF: no repository from bartowski, unsloth or mradermacher was found, and the official card shows Transformers and vLLM only. A hardware site claims community GGUFs exist but names none, and notes that some quant files are missing. — [llmrun.dev](https://llmrun.dev/model/qcri-fanar-2-27b-instruct); [HF card](https://huggingface.co/QCRI/Fanar-2-27B-Instruct)
- Fanar-2 shares a tokenizer with Gemma 4: about 2,105 tokens per 1,000 Arabic words (UN 2015 test set). — (from a search summary; the original paper was not identified, so treat this as unverified)

### Inferences
- Because it uses the Gemma-3 architecture, which llama.cpp supports, converting it yourself (`convert_hf_to_gguf.py`, then quantising to Q4_K_M or Q6_K, about 16–22 GB) should be straightforward. This is an inference and has not been tested.
- Speed should be close to other dense 27–31B models on Strix Halo (about 10–13 tok/s at Q4). This is also an inference.

### Gaps
- Egyptian-specific Fanar-2 scores, and whether an official or community GGUF now exists.

## 3. Which models handle classical Arabic (fiqh) accurately and keep the exact wording?

### Takeaway
**No model, open or closed, can be trusted to quote Quran or hadith text word for word from memory.** The 2026 shared tasks exist precisely because models fabricate, misattribute or alter citations. Arabic-specialist models trail frontier closed models on IslamicMMLU. Among Arabic models, Fanar (and its retrieval-grounded variant Fanar-Sadiq) does best. For exact wording, the app should fetch text from a verified local corpus (RAG, retrieval-augmented generation) and not let the model generate the quotation.

### Cited Findings
- IslamicMMLU (2026): 10,013 questions on Quran, Hadith and Fiqh. The 26 models scored between 39.8% and 93.8% (Gemini 3 Flash was top). Arabic-specific models "all underperform compared to frontier models". — [IslamicMMLU](https://arxiv.org/html/2603.23750)
- On the IslamicMMLU leaderboard, Fanar-Sadiq is the top Arabic model (rank 11), followed by Fanar, Jais, ALLaM and Fanar-C-2. — [SIGARAB announcement](https://groups.google.com/g/sigarab/c/IAlZQIdQiVQ)
- Fanar-Sadiq is a multi-agent architecture for grounded Islamic QA. — [arXiv 2603.08501](https://arxiv.org/pdf/2603.08501)
- IslamicEval 2026 shared task: about 5,000 LLM-generated Arabic answers that contain fabricated, misattributed or altered Quran and Hadith citations. Systems must detect and correct them. The organisers advise always checking citations against authoritative sources. — [ACL Anthology](https://aclanthology.org/2026.arabicnlp-sharedtasks.125/); [GitHub](https://github.com/Watheq9/IslamicEval2026)
- A critical study found incomplete citations, missing hadith identifiers, unverifiable references and occasional fabricated religious claims in generative AI output. — [arXiv 2607.28237](https://arxiv.org/pdf/2607.28237)
- Ansari, a retrieval-grounded Islamic assistant, claims first place on the IslamicMMLU leaderboard. This claim is unverified. — [arXiv 2608.20390](https://arxiv.org/pdf/2608.20390)
- Jais-2-70B leads ArabicMMLU and ArabCulture, and Karnak leads ArabLegalQA on QIMMA. — [QIMMA blog](https://huggingface.co/blog/tiiuae/qimma-arabic-leaderboard)

### Inferences
- For fiqh reading and explanation: Fanar-2-27B (Islamic focus), Gemma 4 31B or gpt-oss-120b. In every case, quotations should come from a local verified text store (for example Tanzil Quran text or hadith collections), with the model only explaining and citing. This fits the project rule "code decides exact things".

### Gaps
- Per-model IslamicMMLU scores for Gemma 4, Qwen3.6/3.8 and gpt-oss were not retrieved.

## 4. Arabic tokenizer efficiency (tokens per word)

### Takeaway
Arabic-trained tokenizers (Jais) need the fewest tokens per word. Gemma's tokenizer (shared by Gemma 4 and Fanar) is a bit more efficient than Qwen's. English-centric tokenizers can need about 3–4x more tokens, which makes Arabic slower and uses up context faster.

### Cited Findings
- FineWeb2 (Arabic Wikipedia) subword fertility: Gemma 2.19, Qwen2.5 2.23, Mistral v3 4.76. — [FineWeb2 arXiv 2506.20920](https://arxiv.org/pdf/2506.20920)
- Jais tokenizer: lowest fertility. Jais 3 7B is reported at about 1.22 tokens per MSA word, against about 4.2 for cl100k (secondary source). — [miraflow](https://miraflow.ai/blog/jais-3-explained-open-arabic-llm-375b-moe-benchmarks-2026)
- Fanar-1-9B uses GemmaTokenizer (Kuwaiti dialect tokenization study). — [BDCC 10(10):356](https://doi.org/10.3390/bdcc10100356)
- Gemma 4 / Fanar-2 tokenizer: about 2.1 tokens per Arabic word and an Arabic/English ratio of about 1.48. The source paper was not identified, so treat this as unverified.
- Bayanat Labs maintains an "Arabic token tax index" dataset. — [HF dataset](https://huggingface.co/datasets/Bayanat-Labs/arabic-token-tax-index)

### Inferences
- At about 2 tokens per word, a Gemma-family model running at 11 tok/s produces about 5 Arabic words per second. Qwen is about the same. gpt-oss (o200k tokenizer) was not measured.

### Gaps
- No single study compares Gemma 4, Qwen3.6/3.8, gpt-oss and Jais on the same Egyptian text. Egyptian-dialect fertility in particular was not found.

## 5. Known weaknesses

### Takeaway
Dialect scores trail MSA everywhere. Egyptian-specific models are small. Islamic citations are often hallucinated. Many scores are self-reported.

### Cited Findings
- Falcon-H1 Arabic scores in the 50s on AraDiCE (its dialect test), well below its formal-Arabic tasks. — [elbetron](https://elbetron.com/blog/posts/best-arabic-ai-models-2026.php)
- DialectalArabicMMLU (LREC 2026; 3K questions in 5 dialects including Egyptian), oracle setting, Egyptian column: Nile-Chat-12B about 60.3, Fanar-1-9B 55.8, gemma-3-12b 52.5, jais-13b 47.0. Only 5 of the 19 models were visible. — [arXiv 2510.27543](https://arxiv.org/html/2510.27543v1)
- Nile-Chat (4B and 12B, Arabic and Latin-script "Franco" Egyptian) beats Llama, ALLaM, Jais and Qwen2.5 on EgyptianBench. These are the authors' own 2025 results. — [arXiv 2507.04569](https://arxiv.org/pdf/2507.04569)
- Older GPT-family studies found dialect performance weaker than MSA. — [GPTAraEval](https://arxiv.org/pdf/2305.14976)
- Licence conflicts for Falcon-H1 Arabic: sources variously call it the Falcon LLM License (not Apache), Apache-based, or say it has not been announced. One source said no HF weights were available as of Oct 2026, which conflicts with others listing the repos tiiuae/Falcon-H1-Arabic-3B/7B/34B. — [Falcon-H1-Arabic blog](https://huggingface.co/blog/tiiuae/falcon-h1-arabic); [whizi](https://whizi.io/resources/best-ai-for-arabic/)
- Some Jais repositories are gated (you must accept terms) even though the licence is Apache-2.0. Jais 2 has official GGUFs (inception42/Jais-2-8B-Chat-GGUF). — [HF Jais-2-8B GGUF](https://huggingface.co/inception42/Jais-2-8B-Chat-GGUF)
- Speed on Strix Halo depends heavily on the llama.cpp build, backend (Vulkan or ROCm), quant and context length. Figures: gpt-oss-120b 27.7–53.7 tok/s; Gemma 4 31B about 11 tok/s (24.5 with MTP); Qwen3.6-35B-A3B about 55–60 tok/s (66 with MTP, 81 at Q4_0); Qwen3.6-27B about 11.6 tok/s. — [strix-halo-llm-speeds](https://github.com/huppiflupp/strix-halo-llm-speeds); [strix-halo-guide](https://github.com/hogeheer499-commits/strix-halo-guide/blob/main/MAX_PERFORMANCE_RESULTS_2026-05-07.md); [soothill](https://www.soothill.io/blog/2026/08/14/coding-model-benchmark-strix-halo/); [datahardware](https://datahardware.ai/blog/strix-halo-tokens-per-second-2026)

### Inferences
- No benchmark tests Egyptian–English code-switching or technical vocabulary for cranes, mechanics or accounting. A small in-house test set from Ali's real messages is the only reliable way to choose between Gemma 4 31B, Fanar-2 and Qwen.
- A practical setup could be a fast MoE (Qwen3.6-35B-A3B or Gemma 4 26B-A4B) for everyday drafting, with Gemma 4 31B or Fanar-2-27B for careful Arabic and fiqh explanation. This should be confirmed with that in-house test.

### Gaps
- Egyptian–English code-switching benchmarks: none found.
- Strix Halo speeds for Fanar-2, Jais 3 and Falcon-H1-Arabic-34B: none found.
