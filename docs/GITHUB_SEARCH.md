# GitHub search — open-source starting points

Full report: `reports/Super App open source starting points.md`. Notes: `research_notes/Super App open source starting points/`.
Checked 2026-12-03. Licences were read from each project's LICENSE file. Activity is judged by the latest release date (the GitHub API was blocked, so there are no star counts).

**Rule:** we only ship code under MIT, Apache-2.0 or BSD. Projects with other licences are used for ideas only.

## One pick per area (recommendation)
| Area | Pick | Licence | What we reuse |
|---|---|---|---|
| 1. Desktop app + engine (محرك) | Jan's `tauri-plugin-llamacpp` + `tauri-plugin-hardware`, plus llama.cpp `llama-server` in router mode (Vulkan build) | Apache-2.0 / MIT | Start, stop and swap models from Tauri; hardware check |
| 1b. Fallbacks | llama-swap (unloads idle models); Lemonade's `llamacpp-rocm` gfx1151 builds (speed test) | MIT | Hot-swap; the ROCm path of the 96 GB plan |
| 2. Models screen (download manager) | `hf-hub` 1.0 (Rust) + HF API (`size`, `lfs.sha256`, licence) + gguf-parser-go (will it fit?) + llama.cpp `--fit` | Apache-2.0 / MIT | Download, checksum, fit estimate, licence shown |
| 3. Agent, router, memory, skills | Pydantic AI + semantic-router + our own SQLite memory + our own SKILL.md loader + official `mcp` SDK | MIT | Agent loop with checked tool calls; skill/tool picking |
| 3b. Design references only | Hermes Agent, Letta Code, goose, OpenHands, mem0 | MIT / Apache | Ideas: self-made skills, editable memory |
| 4a. Books with page citations | Docling + SQLite FTS5 + sqlite-vec + BGE-M3 (+ bge-reranker-v2-m3) | MIT / Apache | Page-cited answers, Arabic + English |
| 4b. OCR (reading scans) | PaddleOCR PP-OCRv5 Arabic via RapidOCR; QARI-OCR for hard pages | Apache | Text from photos and scans |
| 4c. Transcription | whisper.cpp (Vulkan) + sherpa-onnx (who spoke) | MIT / Apache | Voice notes → text + subtitles |
| 4d. Office files | python-docx, XlsxWriter, python-pptx, WeasyPrint (PDF), pypdf | MIT / BSD | Word/Excel/PowerPoint/PDF with Arabic right-to-left |
| 5. Phone link | iroh (QR holds the laptop's key + one-time secret); SQLite outbox on the phone for offline | MIT / Apache | Encrypted pairing and tunnel |
| 5b. Phone fallback | Tailscale `tsnet` + self-hosted Headscale | BSD-3 | If iroh struggles on Egyptian mobile networks |

## Avoid (licence problems)
- **AGPL:** PyMuPDF, pdf2docx (needs PyMuPDF), Cherry Studio, koboldcpp, text-generation-webui, NetBird servers.
- **Revenue caps / extra terms:** Marker and Surya model weights, MinerU, Open WebUI (branding clause).
- **Copyleft (EUPL / LGPL / MPL):** magic-wormhole.rs, `formulas`, docxtpl, python-bidi, fpdf2, pikepdf, OCRmyPDF, Syncthing.
- **Other:** AMD ADLX SDK (proprietary), pyannote model (CC-BY, gated), QARI-OCR until its base model's licence is confirmed.

## Must test on the real PX13 (Phase 1)
1. How much memory Vulkan really gets with VGM at 96 GB (the memory probe).
2. Vulkan vs ROCm speed on gfx1151.
3. Router mode: does it keep to `--models-max` and unload idle models?
4. Tool-call pass rate per model (Qwen, Gemma 4, Jais), with our test generator.
5. OCR and Docling quality on Ali's own Arabic books; Whisper accuracy on Egyptian Arabic.
6. Packaging: Python sidecar vs Windows Defender, WeasyPrint install size, download resume in `hf-hub`.
7. Phone: how often iroh needs its relay on Egyptian mobile data; Honor battery saver.

No reliable open-source way was found to read AMD's VGM setting on Windows. The app will measure it instead (compare Vulkan heap, DXGI and Task Manager numbers).

## Locked code box (2026-12-05, C-AI)
- **OpenAI Codex CLI, `codex-rs/windows-sandbox-rs` and `linux-sandbox`** (Apache-2.0, commit `dba4920b862478979ea97a4cc77b9e0a4fd8b0af`): studied for how to lock a process on Windows (restricted tokens, job objects, firewall rules, ACLs). Not copied: it is ~21,000 lines and needs admin set-up for sandbox users. Our `app/codebox` uses the smaller standard route for one Python process: AppContainer + Job Object (no admin). Linux tests use bubblewrap (LGPL program, run as a separate tool, not linked into the app).

## Excel formula checking (F-U2, 2026-12-05)
- Looked at: `formulas` (EUPL-1.1, not safe for the app), `pycel` (GPL-3.0, not safe), LibreOffice headless (MPL-2.0, but a ~300 MB install for one check). None fits.
- Built our own: `app/sidecar/files/formulas.py`. It covers what quotes, invoices and rate sheets use (SUM, AVERAGE, MIN, MAX, COUNT, COUNTA, ROUND/UP/DOWN, ABS, INT, MOD, SQRT, POWER, PRODUCT, SUMPRODUCT, IF, IFERROR, AND, OR, NOT, CONCAT, & , %, comparisons, cross-sheet refs incl. Arabic sheet names). Anything else is reported "not checked", never guessed.
- Files themselves: openpyxl (MIT), python-docx (MIT), python-pptx (MIT), reportlab (BSD-3, PDFs archived 2026-12-06). Not used: fpdf2 and python-bidi (LGPL).
- Documents like Claude (2026-12-06, Ali's ticks DOC-U1–U5, PDF-U1/U2): the approach comes from Claude's own document skills (Apache-2.0): render every page to a picture and check it before showing. PDFs printed by the browser engine (Edge on Windows); pages read back with pypdfium2 (BSD-3/Apache-2.0, PDFium BSD-3); fonts IBM Plex (OFL). Word/PowerPoint pictures will use LibreOffice (MPL-2.0, shipped unchanged, downloaded only after Ali says yes). Built 2026-12-06 (DOC-U4): LibreOffice 26.8.3 headless converts a copy of each Word file to PDF; the download is checked by its published .meta4/.sha256 and its Windows signature. Your own files (DOC-U5): pypdf 6.17.0 (BSD-3-Clause, github.com/py-pdf/pypdf) merges/splits/re-orders/fills PDFs; Word edits use python-docx; the same job list (read, merge, split, pages, fill, replace) follows Claude's own pdf and docx skills (Apache-2.0); the code is ours. **Kept copies (2026-12-07):** pypdf 6.17.0 and pypdfium2 5.14.0 (Windows + Linux wheels + source) are in `app/sidecar/vendor/python/` with every licence file and `SHA256SUMS` (all four match PyPI's published SHA-256); `files/test_vendor.py` checks them on every run; installing from them alone (no internet) runs the PDF tests.
