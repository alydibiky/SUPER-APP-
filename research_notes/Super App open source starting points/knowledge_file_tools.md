# Knowledge and file tools: open-source building blocks (as of 3 Dec 2026)

Scope: offline, Windows-friendly Python, Rust or JS parts for (a) RAG over about 50 Arabic and English books per library, with book and page citations, (b) Arabic and English OCR, (c) transcription with diarization and SRT, (d) creating Word, Excel, PowerPoint and PDF files with Arabic RTL, (e) PDF to Word conversion and PDF editing.

How the facts were checked: each licence was read from the repo's own LICENSE file at `raw.githubusercontent.com/{owner}/{repo}/HEAD/LICENSE` on 2026-12-03. The latest version and release date come from the PyPI JSON API (`pypi.org/pypi/{pkg}/json`) on the same day. Model licences come from the Hugging Face API tags (`huggingface.co/api/models/{id}`). github.com HTML and api.github.com were blocked, so I could not see star counts, open issues or commit graphs. In the tables, **"Activity" means the date of the latest PyPI release**.

Licence key: OK = MIT, Apache-2.0 or BSD. FLAG = AGPL, GPL, LGPL, MPL, EUPL, OpenRAIL or custom terms.

---

## (a) RAG: which parsers and frameworks give page-level citations and handle Arabic?

### Takeaway
Use **Docling (MIT) as the parser**, because every chunk it produces keeps its page number and bounding box. Store chunks in **SQLite: FTS5 for keyword search plus sqlite-vec (MIT/Apache) for vectors**, or use LanceDB (Apache) if you want vector, full-text and hybrid search in one embedded library. Rank results with **BGE-M3 embeddings (MIT) and bge-reranker-v2-m3 (Apache)**, both multilingual. Build the pipeline ourselves and borrow ideas from Kotaemon and PaperQA2, rather than shipping a heavy framework. Marker and Surya have Apache code but **OpenRAIL-M model weights with a revenue cap**, so they are flagged.

### Comparison table

| Repo | What it does | Licence | Activity (latest PyPI) | Arabic / RTL | Windows | What to reuse |
|---|---|---|---|---|---|---|
| docling-project/docling | PDF, DOCX, PPTX, XLSX, HTML, EPUB, images and audio into one DoclingDocument. Handles layout, reading order, tables, OCR, and VLMs such as GraniteDocling-258M (Apache) | **MIT** (OK) | 2.156.0, 2026-12-02 (very active) | OCR language is configurable (`OcrOptions.lang`). Engines: RapidOCR, EasyOCR, Tesseract (CLI or tesserocr), Nemotron-OCR, ocrmac, auto. Arabic reading-order quality not verified | Yes: "macOS, Linux and Windows, x86_64 and arm64" | **Primary parser.** Use `HybridChunker` plus per-chunk provenance (page_no, bbox) for citations |
| datalab-to/marker | PDF to Markdown/JSON with layout | Code Apache-2.0. **Model weights: modified OpenRAIL-M (FLAG)** | 2.2.1, 2026-11-27 | Uses Surya OCR | Python, yes | Avoid for commercial use unless licensed |
| datalab-to/surya | OCR, layout, reading order | Code Apache-2.0. **Weights: modified AI Pubs OpenRAIL-M, free only for research, personal use, and startups under $5M funding or revenue (FLAG)** | 0.24.0, 2026-11-13 | Its README table lists `ar` at 46.0% / 45.4% (low) | yes | Avoid |
| opendatalab/MinerU | PDF to Markdown/JSON | **Apache-2.0 plus extra terms (FLAG)**: separate licence needed above 100M MAU or $20M monthly revenue, attribution required for online services, licence ends on breach | n/a | not checked | yes | Fallback only; extra terms need review |
| Unstructured-IO/unstructured | Partitions many file types into elements with `page_number` metadata | Apache-2.0 (OK) | 0.27.39, 2026-12-02 | Uses Tesseract for OCR | yes, heavy dependencies | Alternative parser |
| run-llama/llama_index | RAG framework | MIT (OK) | 0.14.26, 2026-11-13 | Depends on the parser and embeddings | yes | Optional glue; we can do without it |
| Cinnamon/kotaemon | RAG web app: hybrid search (full-text plus vector), re-ranking, citations shown in a PDF viewer with highlights, local LLMs through Ollama or llama-cpp-python | Apache-2.0 (OK) | Not on PyPI; docker image `ghcr.io/cinnamon/kotaemon` | not checked | Docker or Python | **Reference design** for the citation UX (PDF preview with highlight, relevance score, low-relevance warning) |
| infiniflow/ragflow | Full RAG server with grounded, traceable citations | Apache-2.0 (OK) | active (has an Arabic README) | Arabic README exists | **Docker-first** (heavy: Elasticsearch/Infinity, MySQL and so on) | Ideas only. Too heavy to embed in a desktop app |
| Future-House/paper-qa (PaperQA2) | Agentic QA over PDFs that cites "(Doc pages 1-2)" | Apache-2.0 (OK) | 2026.8.12, 2026-08-12 | not checked | Python; local LLM and SentenceTransformers embeddings supported | Reuse its **citation format and answer-with-evidence prompting** |
| neuml/txtai | Embeddings database with hybrid search, SQLite-backed | Apache-2.0 (OK) | 9.15.0, 2026-11-23 | depends on the model | yes | Alternative all-in-one store |
| asg017/sqlite-vec | SQLite extension for vector search | **MIT or Apache-2.0** dual (OK) | 0.1.9, 2026-03-31. **Pre-v1, "expect breaking changes"** | n/a | Yes (Linux, macOS, Windows, WASM) | **Primary vector store.** Pair with SQLite FTS5 for BM25, then fuse the two (e.g. RRF) |
| lancedb/lancedb | Embedded columnar vector DB with vector, full-text and SQL search | Apache-2.0 (OK) | 0.42.1, 2026-11-30 | n/a | yes, runs in-process | Strong alternative if sqlite-vec proves limiting |
| BAAI/bge-m3 (model) | Multilingual embeddings (dense, sparse, multi-vector) | MIT (OK) | HF, last update 2024-07 | Multilingual, Arabic included | via ONNX or llama.cpp | **Primary embedder** |
| BAAI/bge-reranker-v2-m3 (model) | Multilingual cross-encoder reranker | Apache-2.0 (OK) | HF, 2024-06 | Multilingual | yes | **Primary reranker** |
| Qwen/Qwen3-Embedding-0.6B / Qwen3-Reranker-0.6B | Newer multilingual embedder and reranker | Apache-2.0 (OK) | HF, updated 2026-04 | Multilingual | GGUF-friendly | Alternative pair (A/B test against BGE) |

### Cited findings
- Docling is MIT-licensed ([LICENSE](https://raw.githubusercontent.com/docling-project/docling/HEAD/LICENSE)). Its latest PyPI release is 2.156.0, dated 2026-12-02 ([PyPI](https://pypi.org/project/docling/)).
- Docling parses PDF, DOCX, PPTX, XLSX, HTML, EPUB, images, audio and more. It "works on macOS, Linux and Windows", offers "extensive OCR support for scanned PDFs", and supports VLMs such as GraniteDocling ([README](https://raw.githubusercontent.com/docling-project/docling/HEAD/README.md)). The granite-docling-258M model is Apache-2.0 ([HF API](https://huggingface.co/api/models/ibm-granite/granite-docling-258M)).
- Docling's pipeline options define these OCR engines: auto, rapidocr, nemotron-ocr, easyocr, tesseract (CLI), tesserocr and ocrmac. Each takes a `lang` list "in order of preference" ([pipeline_options.py](https://raw.githubusercontent.com/docling-project/docling/HEAD/docling/datamodel/pipeline_options.py)).
- Docling has native chunkers, including `HybridChunker`, which return chunks "accompanied by respective metadata" ([chunking docs](https://raw.githubusercontent.com/docling-project/docling/HEAD/docs/concepts/chunking.md)).
- Marker's code is Apache-2.0, and its README badge says the model is under OpenRAIL-M ([README](https://raw.githubusercontent.com/datalab-to/marker/HEAD/README.md), [LICENSE](https://raw.githubusercontent.com/datalab-to/marker/HEAD/LICENSE)).
- Surya's README says: "The model weights use a modified AI Pubs Open Rail-M license (free for research, personal use, and startups under $5M funding/revenue)." Its language table shows `ar` at 46.0% / 45.4% ([README](https://raw.githubusercontent.com/datalab-to/surya/HEAD/README.md)).
- MinerU is "Apache License 2.0 … subject to the additional terms", with thresholds of 100M MAU or USD 20M monthly revenue and an attribution duty ([LICENSE.md](https://raw.githubusercontent.com/opendatalab/MinerU/HEAD/LICENSE.md)).
- Kotaemon offers a "Hybrid RAG pipeline … (full-text & vector) retriever and re-ranking" and "citations … in the in-browser PDF viewer with highlights". It supports local LLMs through ollama and llama-cpp-python. Licence: Apache-2.0 ([README](https://raw.githubusercontent.com/Cinnamon/kotaemon/HEAD/README.md), [LICENSE](https://raw.githubusercontent.com/Cinnamon/kotaemon/HEAD/LICENSE.txt)).
- PaperQA2 answers cite pages, e.g. "(Qian2011Neural pages 1-2 …)", and it supports locally hosted models and local SentenceTransformers embeddings. Licence: Apache-2.0 ([README](https://raw.githubusercontent.com/Future-House/paper-qa/HEAD/README.md)).
- RAGFlow is Apache-2.0, offers "grounded citations" and is deployed mainly through Docker ([README](https://raw.githubusercontent.com/infiniflow/ragflow/HEAD/README.md)).
- sqlite-vec is "pre-v1, so expect breaking changes!" and runs on Linux, macOS, Windows and WASM ([README](https://raw.githubusercontent.com/asg017/sqlite-vec/HEAD/README.md)). PyPI 0.1.9 (2026-03-31) lists "MIT License, Apache License, Version 2.0" ([PyPI](https://pypi.org/project/sqlite-vec/)).
- LanceDB supports "vector similarity search, full-text search and SQL". The open-source embedded version "runs in your application's process" ([README](https://raw.githubusercontent.com/lancedb/lancedb/HEAD/README.md)).
- Model licences from the HF API: bge-m3 MIT, bge-reranker-v2-m3 Apache-2.0, Qwen3-Embedding-0.6B and Qwen3-Reranker-0.6B Apache-2.0, multilingual-e5-large MIT ([bge-m3](https://huggingface.co/api/models/BAAI/bge-m3), [reranker](https://huggingface.co/api/models/BAAI/bge-reranker-v2-m3), [Qwen3-Emb](https://huggingface.co/api/models/Qwen/Qwen3-Embedding-0.6B)).
- Other licences: LlamaIndex MIT, Unstructured Apache-2.0, txtai Apache-2.0 (LICENSE files at raw.githubusercontent.com/{repo}/HEAD).

### Inferences
- **Primary pick: Docling, then our own chunk table in SQLite (book_id, page_no, bbox, text), then FTS5 BM25 plus sqlite-vec, fused with RRF, then the bge-reranker-v2-m3 reranker.** Every answer cites "Book title, p. N", and the bbox lets the UI highlight the passage the way Kotaemon does. Everything stays in one SQLite file per library. That is simple to back up, and it matches the rule that file safety is done by code.
- SQLite FTS5's default `unicode61` tokenizer is not tuned for Arabic, so we should **normalise Arabic in code before indexing and before querying**: strip tashkeel and tatweel, unify أ/إ/آ to ا, ى to ي, ة to ه. This is common Arabic IR practice rather than a sourced fact here, so test it with a generator of query variants.
- sqlite-vec is pre-v1. Pin its version and keep the embeddings re-buildable. LanceDB is the fallback.
- RAGFlow and Kotaemon are complete apps. Copy their ideas, not their code, since a Docker stack does not fit a small Tauri installer.

### Gaps
- Docling's RTL reading order and Arabic table quality on real scanned books was not verified. Needs a hands-on test with 5–10 of Ali's books.
- Star counts and commit activity were not visible (github.com and the API were blocked). Activity is judged only by PyPI release dates.
- I found no benchmark comparing these RAG stacks on Arabic books.
- docling-project.github.io was blocked in this session, so the full chunk-metadata schema was not read.

---

## (b) OCR for Arabic and English scanned PDFs

### Takeaway
Classic engines are weak on book Arabic. In QARI-OCR's own test, Tesseract's CER was about 0.44. KITAB-Bench finds that VLMs beat EasyOCR, PaddleOCR and Surya by about 60% CER. **Primary pick: PaddleOCR PP-OCRv5 Arabic (Apache-2.0)** as the fast, offline default, usable through Docling's RapidOCR path or directly. **Add QARI-OCR (Qwen2-VL-2B fine-tune, Apache-2.0 tag, GGUF builds exist) through llama.cpp** as a "high-quality" mode for hard pages. Tesseract (Apache) stays as a lightweight fallback, and OCRmyPDF (MPL-2.0, flag) can add text layers.

### Comparison table

| Repo / model | What it does | Licence | Activity | Arabic quality | Windows | What to reuse |
|---|---|---|---|---|---|---|
| PaddlePaddle/PaddleOCR (PP-OCRv5 `arabic_PP-OCRv5_mobile_rec`) | Detection and recognition, 100+ languages | Apache-2.0 (OK) | 3.8.0, 2026-12-03 (very active) | Docs list the Arabic mobile recogniser at **81.27** accuracy. Arabic is **not** in the unified PP-OCRv6 model; only a community v6 fine-tune exists | Yes. ONNX exports exist (RapidOCR) | **Primary OCR** (fast, CPU) |
| RapidOCR | ONNX runtime for PaddleOCR models; Docling backend | Apache-2.0 (OK) | 3.10.0, 2026-10-08 | Same models as PaddleOCR | Yes, light | How we run PaddleOCR models without PaddlePaddle |
| QARI-OCR (NAMAA-Space) | Qwen2-VL-2B fine-tuned for Arabic OCR with diacritics | HF tag Apache-2.0, but the card says it "follows the licensing terms of the original Qwen2 VL model" (check) | v0.1, v0.2.2.1 and v0.3 on HF. Community GGUF builds (mradermacher) | Paper: QARI v0.2 **CER 0.061** vs Tesseract 0.436 and Mistral OCR 0.210 on 200 traditional pages (self-reported). v0.1 card: CER 0.019 | Via llama.cpp (Vulkan) since Qwen2-VL is a llama.cpp vision model. Running these GGUFs is **untested** | **High-quality mode** for difficult pages |
| tesseract-ocr/tesseract | Classic LSTM OCR, `ara` traineddata | Apache-2.0 (OK) | mature | Weak on book Arabic (CER 0.436 in the QARI paper) | Yes (UB Mannheim builds) | Fallback; fine for clean English |
| mindee/doctr | Detection and recognition (PyTorch) | Apache-2.0 (OK) | 1.2.0, 2026-11-24 | Arabic support not verified | yes | Not primary |
| JaidedAI/EasyOCR | 80+ languages | Apache-2.0 (OK) | **1.7.2, 2024-09-24 (stale)** | Weak in KITAB-Bench and the QARI paper | yes | Avoid |
| datalab-to/surya | OCR and layout | Weights **OpenRAIL-M, revenue-capped (FLAG)** | 0.24.0 | README `ar` ≈ 46% | yes | Avoid |
| ocrmypdf/OCRmyPDF | Adds a searchable text layer to scanned PDFs (Tesseract) | **MPL-2.0 (FLAG, weak copyleft at file level; usually fine if unmodified)** | 17.14.2, 2026-11-16 | Limited by Tesseract | Works on Windows with dependencies | Optional "make PDF searchable" tool |

### Cited findings
- QARI-OCR paper: on a 200-page test of traditional Arabic print, Tesseract CER 0.436, QARI v0.2 CER 0.061, Mistral OCR 0.210. Base model is Qwen2-VL-2B ([arXiv 2506.02295](https://arxiv.org/pdf/2506.02295)). The Hugging Face version of the table lists some different WER/BLEU values ([HF papers](https://huggingface.co/papers/2506.02295)).
- QARI v0.1 card: Apache-2.0 metadata, "follows the licensing terms of the original Qwen2 VL model", WER 0.068, CER 0.019 ([HF card](https://huggingface.co/NAMAA-Space/Qari-OCR-0.1-VL-2B-Instruct)). v0.3 exists and is tagged Apache-2.0 ([HF API](https://huggingface.co/api/models/NAMAA-Space/Qari-OCR-v0.3-VL-2B-Instruct)). Community GGUF builds exist, e.g. `mradermacher/Qari-OCR-0.2.2.1-VL-2B-Instruct-merged-GGUF` and `mradermacher/Qari-OCR-0.3-SNAPSHOT-VL-2B-Instruct-merged-GGUF` ([HF search](https://huggingface.co/api/models?search=Qari-OCR)).
- KITAB-Bench (8,809 samples, 9 domains): VLMs (GPT-4o, Gemini, Qwen) beat EasyOCR, PaddleOCR and Surya by about 60% in CER ([arXiv 2502.14949](https://arxiv.org/html/2502.14949v2)).
- PaddleOCR multilingual docs list the Arabic PP-OCRv5 mobile recogniser at 81.27 accuracy ([PaddleOCR docs](https://www.paddleocr.ai/v3.7.0/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5_multi_languages.html)). A community PP-OCRv6 Arabic fine-tune says no official Arabic v6 recogniser existed ([HF](https://huggingface.co/medyas/arabic_PP-OCRv6_small_rec)). PaddleOCR is Apache-2.0 ([LICENSE](https://raw.githubusercontent.com/PaddlePaddle/PaddleOCR/HEAD/LICENSE)), latest 3.8.0 on 2026-12-03 ([PyPI](https://pypi.org/project/paddleocr/)).
- Licences: Tesseract Apache-2.0, docTR Apache-2.0, EasyOCR Apache-2.0 (last release 2024-09-24), OCRmyPDF MPL-2.0, RapidOCR Apache-2.0 (LICENSE files and PyPI).

### Inferences
- Plan a **two-tier OCR**: PP-OCRv5 Arabic plus English through RapidOCR/Docling for bulk pages. Pages with low confidence are sent to QARI-OCR (GGUF on the same llama.cpp server the app already runs). Code picks the tier using confidence and character-ratio checks.
- Before relying on QARI, confirm the Qwen2-VL-2B base licence (Qwen2-VL-2B was released under Apache-2.0 to my knowledge, but this was not verified here).

### Gaps
- No independent head-to-head of PP-OCRv5 Arabic vs QARI vs Tesseract on the same book scans. Build our own test set (pages plus ground truth) and report CER.
- QARI GGUFs running in llama.cpp's multimodal mode on Vulkan has not been tested.

---

## (c) Transcription, diarization and SRT

### Takeaway
**Primary: whisper.cpp (MIT)** built with `-DGGML_VULKAN=1` for AMD on Windows. It writes SRT natively (`-osrt`) and supports `-l ar` or auto language. Its own diarization is weak: stereo-only `-di`, or the experimental English-only tinydiarize. For speaker labels, use **sherpa-onnx (Apache-2.0)** speaker diarization, which is ONNX, offline and Windows-friendly, and merge by timestamps. pyannote community-1 is better known but the model is **CC-BY-4.0 and gated** (needs an HF token once, attribution required). WhisperX (BSD-2) depends on pyannote and PyTorch, which is heavy on AMD Windows.

### Comparison table

| Repo | What it does | Licence | Activity | Arabic | Windows / AMD | What to reuse |
|---|---|---|---|---|---|---|
| ggml-org/whisper.cpp | C/C++ Whisper inference. Outputs SRT/VTT/JSON. Vulkan, CUDA, OpenVINO and AMD NPU backends | **MIT** (OK) | Copyright 2023-2026, active | Whisper is multilingual; Arabic dialect quality not measured | Windows MSVC/MinGW; **Vulkan via `cmake -DGGML_VULKAN=1`** | **Primary ASR** (run as a sidecar like llama.cpp) |
| SYSTRAN/faster-whisper | CTranslate2 Whisper | MIT (OK) | **1.2.1, 2025-10-31** | same | CPU or NVIDIA CUDA only (no AMD GPU) | CPU fallback only |
| m-bain/whisperX | Word alignment plus diarization | BSD-2-Clause (OK) | 3.8.6, 2026-05-25 | Alignment models per language | PyTorch, poor AMD on Windows | Ideas (word-level alignment) |
| pyannote/pyannote-audio | Diarization toolkit | Code **MIT** (OK). Model `speaker-diarization-community-1` **CC-BY-4.0, gated (FLAG: attribution plus HF token on first download)** | 4.1.1, 2026-11-19 | language-agnostic | PyTorch CPU OK | Alternative diarizer; can run offline after one download |
| k2-fsa/sherpa-onnx | ONNX ASR (incl. Whisper), VAD, **speaker diarization**, TTS | Apache-2.0 (OK) | 2.0.3, 2026-11-22 | language-agnostic diarization | Windows listed. ONNX Runtime, no PyTorch | **Primary diarizer** |
| pywhispercpp | Python bindings for whisper.cpp | MIT (OK) | 1.5.1, 2026-08-22 | — | yes | Optional binding |

### Cited findings
- whisper.cpp is MIT, "Copyright (c) 2023-2026 The ggml authors" ([LICENSE](https://raw.githubusercontent.com/ggml-org/whisper.cpp/HEAD/LICENSE)). Its README has a "Vulkan GPU support" section (`cmake -B build -DGGML_VULKAN=1`), lists Windows MSVC and MinGW builds, and has an AMD Ryzen AI NPU section ([README](https://raw.githubusercontent.com/ggml-org/whisper.cpp/HEAD/README.md)).
- whisper-cli options include `-osrt` (SRT), `-ovtt`, `-ojf`, `-l LANG` ('auto' allowed), `-di` "stereo audio diarization" and `-tdrz` "enable tinydiarize (requires a tdrz model)" ([CLI README](https://raw.githubusercontent.com/ggml-org/whisper.cpp/HEAD/examples/cli/README.md)). Tinydiarize is labelled experimental and uses `small.en-tdrz`, an English model ([README](https://raw.githubusercontent.com/ggml-org/whisper.cpp/HEAD/README.md)).
- pyannote community-1 is CC-BY-4.0 and gated (accept conditions, HF token). It can be cloned and loaded from a local directory offline ([HF card](https://huggingface.co/pyannote/speaker-diarization-community-1)). pyannote.audio code is MIT ([LICENSE](https://raw.githubusercontent.com/pyannote/pyannote-audio/HEAD/LICENSE)). The premium `precision-2` is a paid API ([README](https://raw.githubusercontent.com/pyannote/pyannote-audio/HEAD/README.md)).
- sherpa-onnx lists speaker diarization and Whisper ASR, with Windows in its platform table ([README](https://github.com/k2-fsa/sherpa-onnx)). It is Apache-2.0 ([LICENSE](https://raw.githubusercontent.com/k2-fsa/sherpa-onnx/HEAD/LICENSE)).
- WhisperX is BSD-2-Clause, faster-whisper is MIT (LICENSE files). faster-whisper's latest is 1.2.1 (2025-10-31) ([PyPI](https://pypi.org/project/faster-whisper/)).

### Inferences
- Pipeline: whisper.cpp (Vulkan) produces segments with timestamps. sherpa-onnx diarization produces speaker turns. **Code** assigns each segment to the speaker with the most time overlap and writes SRT as `[Speaker 1] text`. The timing maths and SRT formatting are exact jobs, so they belong in tested code.
- If we ship pyannote community-1, the app must show the CC-BY attribution, and Ali has to accept the HF gate once to download it.

### Gaps
- No measured Arabic (Egyptian dialect) WER for whisper large-v3 or turbo in whisper.cpp. Needs a local test.
- Vulkan speed on the PX13's AMD GPU is not measured.
- I did not confirm which sherpa-onnx diarization models (segmentation plus embedding) carry which licences. Check each model card.

---

## (d) Creating Word, Excel, PowerPoint and PDF with Arabic RTL and templates

### Takeaway
**Word: python-docx (MIT)**, with RTL set through raw XML (`w:bidi` on paragraphs, `w:rtl` on runs) and company `.dotx`/`.docx` used as the base. docxtpl is handy but **LGPL-2.1 (flag)**. **Excel: XlsxWriter (BSD-2)** to create new files and openpyxl (MIT) to edit existing ones. Verify formulas by **recalculating with LibreOffice headless and then comparing against values computed in Python**. The `formulas` library is **EUPL (flag)**. **PowerPoint: python-pptx (MIT)** with the company `.potx`. **PDF: WeasyPrint (BSD-3)**, HTML/CSS with `dir="rtl"`, shaped through Pango/HarfBuzz. ReportLab 4.4+ (BSD) added experimental RTL shaping through uharfbuzz. arabic-reshaper (MIT) is only needed for tools without shaping. **python-bidi is LGPL (flag)**.

### Comparison table

| Repo | What it does | Licence | Activity | Arabic / RTL | Windows | What to reuse |
|---|---|---|---|---|---|---|
| python-openxml/python-docx | Create and edit .docx; open a template as the base | MIT (OK) | 1.2.0, 2025-06-16 | No high-level RTL API; set `w:bidi`/`w:rtl` through oxml (inference) | yes | **Primary Word** |
| elapouya/python-docx-template (docxtpl) | Jinja2 tags inside a .docx template | **LGPL-2.1 (FLAG)** | 0.20.2, 2025-11-13 | inherits the template | yes | Use unmodified as a library, or copy the idea (placeholders in company templates) |
| jmcnamara/XlsxWriter | Writes new .xlsx: formulas, charts, formats, `right_to_left()` worksheets | BSD-2-Clause (OK) | 3.3.5, 2026-11-29 | Worksheet RTL option (from my knowledge; not re-verified here) | yes | **Primary Excel writer** |
| openpyxl | Read and edit .xlsx; formulas are stored as text and never evaluated | MIT (OK) | 3.1.5, 2024-06-28 (slow) | `sheet_view.rightToLeft` | yes | Editing existing workbooks |
| vinci1it2000/formulas | Pure-Python Excel formula evaluator | **EUPL 1.1+ (FLAG)** | 1.3.4, 2026-03-11 | — | yes | Avoid, or ask a lawyer |
| LibreOffice headless (`soffice`) | Recalculates xlsx, converts DOCX/XLSX/PPTX to PDF | MPL-2.0 (run as a separate program, not linked) | — | Good RTL | yes (installer) | **Formula verification and Office-to-PDF** |
| scanny/python-pptx | Create and edit .pptx from a template | MIT (OK) | 1.0.2, 2024-08-07 | RTL via `a:pPr rtl="1"` XML (inference) | yes | **Primary PowerPoint** |
| Kozea/WeasyPrint | HTML/CSS to PDF | BSD-3-Clause (OK) | 70.0, 2026-09-08 | Shapes through Pango/HarfBuzz (from my knowledge; supports `direction: rtl`) | Needs the GTK/Pango runtime on Windows (extra install) | **Primary PDF** (same HTML templates as the UI) |
| ReportLab | Programmatic PDF | BSD (OK) | 5.1.3, 2026-12-01 | 4.4.0 added **experimental** RTL plus shaping (uharfbuzz) | yes, pure pip | Fallback PDF without GTK |
| mpcabd/python-arabic-reshaper | Joins Arabic letter forms | MIT (OK) | 3.1.0, 2026-11-02 | yes | yes | Only for engines without shaping |
| MeirKriheli/python-bidi | Unicode BiDi reordering (Rust-based in new versions) | **LGPL (FLAG)** (PyPI classifier LGPL; the repo's COPYING holds the GPL text) | 0.6.12, 2026-10-20 | yes | yes | Avoid if possible; WeasyPrint/HarfBuzz do the BiDi work |
| harfbuzz/uharfbuzz | Python HarfBuzz bindings | Apache-2.0 (OK) | 0.57.0, 2026-10-23 | text shaping | yes | Used by ReportLab RTL |
| fpdf2 | Simple PDF with HarfBuzz text shaping | **LGPL-3.0 (FLAG)** | 2.9.0 | yes | yes | Avoid |

### Cited findings
- Licences: python-docx MIT, python-pptx MIT, XlsxWriter BSD-2, WeasyPrint BSD-3, arabic-reshaper MIT, uharfbuzz Apache-2.0 (LICENSE files at raw.githubusercontent.com). docxtpl is LGPL-2.1-only and formulas is EUPL 1.1+ ([PyPI docxtpl](https://pypi.org/project/docxtpl/), [formulas LICENSE](https://raw.githubusercontent.com/vinci1it2000/formulas/HEAD/LICENSE.txt)). fpdf2 is LGPL-3.0-only ([PyPI](https://pypi.org/project/fpdf2/)).
- python-bidi's PyPI classifier says "GNU Library or Lesser General Public License (LGPL)". It now wraps the Rust `unicode-bidi` crate ([pyproject](https://raw.githubusercontent.com/MeirKriheli/python-bidi/HEAD/pyproject.toml), [README](https://raw.githubusercontent.com/MeirKriheli/python-bidi/HEAD/README.rst)). The repo's COPYING file holds the GPLv3 text (LGPLv3 builds on GPLv3), so the exact licence needs confirming.
- ReportLab 4.4.0 added "experimental foundational support for Arabic/Hebrew, Persian…" with RTL and shaping ([mailing list](https://pairlist2.pair.net/pipermail/reportlab-users/2025-April/012355.html), [ReportLab substack](https://reportlab.substack.com/p/reportlab-440-arabic-accessible-tables)). Its Arabic test needs `uharfbuzz` ([Debian source](https://sources.debian.org/src/python-reportlab/4.4.9-1/tests/test_arabic.py)).
- openpyxl writes formulas as text and never evaluates them; `data_only=True` returns None until the file is recalculated. The usual fix is `soffice --headless --calc --convert-to xlsx`. Saving in data_only mode destroys formulas. LibreOffice's default for Excel files is "Never recalculate", which can leave stale values ([HackerNoon](https://hackernoon.com/how-to-generate-recalculate-and-validate-excel-workbooks-with-python), [ask.libreoffice.org](https://ask.libreoffice.org/t/export-from-xlsx-to-pdf-dont-recalculate-all-cells/97587)).

### Inferences
- **Excel verification recipe (code, tested):** (1) write with XlsxWriter. (2) Copy the file and recalculate the copy with `soffice --headless`. Force "always recalculate" through a profile setting or a macro, because of the stale-value default. (3) Load the copy with openpyxl `data_only=True`. (4) Scan for `#DIV/0!`, `#REF!`, `#NAME?`, `#VALUE!`. (5) Compare key cells against values computed independently in Python. (6) Ship the original file, which still has its formulas.
- **Company templates:** keep `.dotx`, `.xltx` and `.potx` per company. Open them with python-docx, openpyxl or python-pptx and fill named placeholders or styles. This avoids the LGPL docxtpl dependency, or we can use docxtpl unmodified.
- Arabic in PDFs is shaped best by a real shaping engine (HarfBuzz through WeasyPrint or ReportLab 4.4+). The reshaper plus bidi trick is a fallback that breaks text copy/search order.

### Gaps
- WeasyPrint's Windows packaging (GTK runtime size) and its exact Arabic justification quality were not verified in this session.
- XlsxWriter's `right_to_left()` and python-docx/python-pptx RTL behaviour come from prior knowledge, not re-read docs.

---

## (e) PDF to Word conversion and PDF editing, merging and splitting

### Takeaway
**pdf2docx's own licence is now MIT (copyright Artifex 2026), but it requires PyMuPDF, which is AGPL-3.0 or commercial. So pdf2docx is effectively AGPL when shipped (FLAG).** For "smart" PDF to Word, the clean route is **Docling (MIT) → structured document → python-docx output**, or LibreOffice headless for simple layouts. For editing, merging, splitting and rotating, the primary pick is **pypdf (BSD-3)**. pdfplumber (MIT) handles text and table extraction. pypdfium2 (BSD-3/Apache) renders pages to images for OCR. pikepdf (MPL-2.0) is fine to use unmodified but is flagged.

### Comparison table

| Repo | What it does | Licence | Activity | Arabic / RTL | Windows | What to reuse |
|---|---|---|---|---|---|---|
| ArtifexSoftware/pdf2docx (formerly dothinking) | PDF to DOCX keeping layout | MIT file, **but depends on PyMuPDF>=1.26.7 (AGPL) → FLAG** | 0.5.13, 2026-05-01 | Known weak on RTL (not verified here) | yes | Avoid in the shipped app unless we buy an Artifex licence |
| pymupdf/PyMuPDF | Fast PDF read, render and edit | **AGPL-3.0 or Artifex commercial (FLAG)** | 2.2 (PyPI), 2026-11-25 (version number looks odd; verify) | good text extraction | yes | Avoid |
| docling (see a) | PDF to structured doc to Markdown/JSON/HTML | MIT | — | OCR-dependent | yes | **Primary PDF→Word**: Docling to python-docx with our own writer, RTL set per paragraph |
| LibreOffice headless | `--infilter=writer_pdf_import` opens a PDF as Draw/Writer and converts to docx | MPL-2.0 (separate program) | — | ok | yes | Fallback for simple PDFs (output is often text boxes; from my knowledge) |
| py-pdf/pypdf | Merge, split, rotate, crop, encrypt, metadata, forms; pure Python | **BSD-3-Clause (OK)** | 7.2.0, 2026-11-26 | n/a (no layout) | yes | **Primary PDF editing** |
| pikepdf | qpdf-based low-level PDF editing and repair | **MPL-2.0 (FLAG, weak copyleft; OK if unmodified)** | 10.18.3, 2026-11-26 | n/a | yes (wheels) | Repair of broken PDFs, if needed |
| jsvine/pdfplumber | Text, word and table extraction with coordinates (pdfminer.six) | MIT (OK) | 0.11.11, 2026-11-21 | Arabic order in text layers can be reversed (inference) | yes | Table extraction, per-page text with positions |
| pypdfium2 | PDFium bindings: render pages to images, extract text | BSD-3 / Apache-2.0 (OK) | 5.15.2, 2026-11-09 | PDFium handles RTL | yes | **Render pages for OCR** (an MIT/BSD alternative to PyMuPDF) |
| pdfminer.six | Text-layer extraction | MIT (OK) | — | — | yes | Under pdfplumber |

### Cited findings
- pdf2docx LICENSE: "Copyright (c) 2026 Artifex Software, Inc. Permission is hereby granted, free of charge…" (MIT text) ([LICENSE](https://raw.githubusercontent.com/ArtifexSoftware/pdf2docx/HEAD/LICENSE)). Its requirements.txt lists `PyMuPDF>=1.26.7`, `python-docx`, `fonttools`, `opencv-python-headless` ([requirements](https://raw.githubusercontent.com/ArtifexSoftware/pdf2docx/HEAD/requirements.txt)). PyPI shows 0.5.13 (2026-05-01, MIT) ([PyPI](https://pypi.org/project/pdf2docx/)).
- PyMuPDF COPYING is the GNU AGPL. PyPI says "Dual Licensed - GNU AFFERO GPL 3.0 or Artifex commercial" ([COPYING](https://raw.githubusercontent.com/pymupdf/PyMuPDF/HEAD/COPYING), [PyPI](https://pypi.org/project/PyMuPDF/)).
- pypdf is BSD-3-Clause, 7.2.0, 2026-11-26. pikepdf is MPL-2.0, 10.18.3. pdfplumber is MIT, 0.11.11. pypdfium2 is "BSD-3-Clause, Apache-2.0", 5.15.2. pdfminer.six is MIT ([pypdf LICENSE](https://raw.githubusercontent.com/py-pdf/pypdf/HEAD/LICENSE), [pikepdf LICENSE](https://raw.githubusercontent.com/pikepdf/pikepdf/HEAD/LICENSE.txt), [pdfplumber LICENSE](https://raw.githubusercontent.com/jsvine/pdfplumber/HEAD/LICENSE.txt), [PyPI pypdfium2](https://pypi.org/project/pypdfium2/)).

### Inferences
- Do **not** ship PyMuPDF or pdf2docx in a closed commercial app without an Artifex licence. Use pypdfium2 for rendering and pypdf for editing instead.
- "Smart" PDF to Word is: digital PDF, or scanned PDF run through our OCR, then Docling's structure (headings, paragraphs, tables, page breaks), then python-docx with RTL set by detecting Arabic script per paragraph in code. This reuses the RAG parser, so we maintain one pipeline instead of two.
- Merge, split and rotate change user files, so they need tests: page counts, never overwrite the original, write to a temp file and then rename atomically.

### Gaps
- No measured quality comparison of Docling→docx vs pdf2docx vs LibreOffice on Arabic PDFs.
- PyMuPDF's PyPI version "2.2" looks like a renumbering or a mis-parse. Verify it, though it doesn't change the AGPL flag.

---

## Summary: one primary pick per sub-area
| Sub-area | Primary pick | Licence | Main runner-up |
|---|---|---|---|
| RAG parser | Docling | MIT | Unstructured (Apache) |
| RAG store and search | SQLite + FTS5 + sqlite-vec (pre-v1), RRF fusion | MIT/Apache | LanceDB (Apache) |
| Embeddings / rerank | BGE-M3 / bge-reranker-v2-m3 | MIT / Apache | Qwen3-Embedding/Reranker-0.6B (Apache) |
| Citation UX reference | Kotaemon (ideas) | Apache | PaperQA2 (ideas) |
| OCR | PaddleOCR PP-OCRv5 Arabic via RapidOCR, with QARI-OCR GGUF as the high-quality tier | Apache / Apache tag (check base) | Tesseract (Apache) |
| Transcription | whisper.cpp with Vulkan, `-osrt` | MIT | faster-whisper (CPU) |
| Diarization | sherpa-onnx | Apache | pyannote community-1 (CC-BY-4.0, gated) |
| Word | python-docx plus company .dotx | MIT | docxtpl (LGPL, flag) |
| Excel | XlsxWriter, verified with LibreOffice-headless recalculation | BSD-2 | openpyxl (MIT) for edits |
| PowerPoint | python-pptx plus .potx | MIT | — |
| PDF creation | WeasyPrint (HTML/CSS, HarfBuzz shaping) | BSD-3 | ReportLab 4.4+ (BSD, experimental RTL) |
| PDF→Word | Docling → python-docx (own writer) | MIT | LibreOffice headless; pdf2docx is AGPL via PyMuPDF (flag) |
| PDF edit / merge / split | pypdf, plus pypdfium2 for rendering | BSD-3 | pikepdf (MPL-2.0) |

Flagged (not MIT/Apache/BSD): PyMuPDF (AGPL), pdf2docx (MIT itself but needs PyMuPDF), Marker/Surya weights (OpenRAIL-M, revenue cap), MinerU (Apache plus thresholds and attribution), docxtpl (LGPL-2.1), python-bidi (LGPL), fpdf2 (LGPL-3.0), formulas (EUPL), pikepdf and OCRmyPDF (MPL-2.0), pyannote community-1 model (CC-BY-4.0, gated), QARI-OCR (Apache tag, but follows Qwen2-VL terms).
