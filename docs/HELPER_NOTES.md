# Helper notes — results from the helper AI (the main session copies them in)

Newest first. Each entry: status, branch, numbers, open points. Lessons in LESSONS format sit under their task.

## Task 3 — PDF app options page (FULL_PLAN §9.2)
- **Status:** ✅ done, waiting on Ali's picks (2026-12-07)
- **Branch:** `helper/pdf-options` (made from `helper/sure-calibration`, so it carries these notes)
- **Files:** `mockups/pdf_options.html` (new), this file. `MOCKUPS.md` not touched (main session: please log it there).
- **Link:** https://claude.ai/artifact/D15HZp7b5Sz28ZP2RF34Bc
- **Groups and options (Recommended in bold):**
  - R · Reading: R1 page + thumbnails, R2 scroll + contents + search, R3 reader + ✦ Ask panel, R4 two PDFs side by side, **R5 all in one (tabs, scroll, contents, Ask)**.
  - W · Writing on the page: W1 type anywhere, W2 fill form boxes, W3 pen/highlighter/shapes, W4 signature + stamp, **W5 one toolbar with all four**.
  - N · Notes: N1 sticky notes, N2 notes panel, N3 app folder, N4 library, **N5 panel + pick folder / library / new PDF at Save**.
  - E · Pages + tools: E1 page grid, E2 offline tools board, E3 change printed text (re-adds totals, warns), **E4 grid + tools in one screen**.
  - C · PDF → Word: C1 one converter, C2 two readers best page kept, **C3 C2 + page-by-page check and auto-fix**, C4 tables → Excel with formulas.
- **Examples:** quote Q-2026-114 (100 t crane 6 × 950 = 5,700 + operator/rigger 6 × 120 = 720 + mob/demob 400 = **6,820 KWD**; total computed in the page's code from the rows), KOC lifting permit, 412-page operating manual p. 187 load chart. All marked as examples.
- **Licences named per option:** pdf.js Apache-2.0, PDFium BSD-3 (pypdfium2 Apache-2.0/BSD-3), pdf-lib MIT, Docling MIT, python-docx MIT, openpyxl MIT, pypdf BSD-3, Pillow MIT-CMU. No MuPDF/PyMuPDF.
- **Said openly:** FULL_PLAN §9.2 lists **pdf2docx** (built on PyMuPDF, AGPL) and **LibreOffice** (MPL-2.0) as converters. Both break the licence rule, so they are not in the options; the page says so.
- **Checked:** Chromium at 1280 px light, 390 px dark, 360 px light: 0 script errors, nothing wider than the screen, 23 options, exactly 1 Recommended per group, tick + note → picks bar + localStorage (`pdf_picks`, try/catch) work. English only.
- **Open:** after Ali's picks → one combined page with "What I understood" (main session or me, as Ali says).

## Task 1 — "Not sure" calibration (`SURE_MEAN`, `SURE_LOW`)
- **Status:** ⏸ paused, waiting on Ali's OK to run the speech server (started 2026-12-07)
- **Branch:** `helper/sure-calibration` (made from `ccr-5c785bb2-q58uk9` at c6a9999)
- **Files I change:** `app/sidecar/transcribe/transcribe.py` (only `SURE_MEAN`, `SURE_LOW` and their comment), this file.

### Progress log
- 2026-12-07: branch made. llama.cpp release binaries can't be downloaded in this cloud box (github.com release
  pages return 403), so `llama-server` is **built from source at tag `b12966`** (commit `9a811bab3c42…`), CPU only.
  Downloading `Qwen3-ASR-1.7B-Q8_0.gguf` + `mmproj-Qwen3-ASR-1.7B-Q8_0.gguf` at commit `3b2c2958…` and FLEURS
  `ar_eg` + `en_us` test clips.
- 2026-12-07: downloads done. Both model files match the SHA-256 in `app/engine/catalog/speech.json`
  (`cd5f5ce9…`, `24eaf9a9…`). FLEURS test: `ar_eg` 428 clips, `en_us` 647 clips. Plan: per language one
  `asr_eval.py chat:` run of 300 clips (seed 7): the first 150 pick the thresholds, the other 150 are the held-out check.
  "Bad" clip = WER ≥ 30 %, "good" clip = WER ≤ 5 %; pick = most bad caught with ≤ 10 % of good flagged.
- 2026-12-07: ⏸ **Paused — Ali: "don't build until I give you permission."** The `llama-server` build had already
  finished (exit 0) when he said it; it has **not been run** and nothing more is built. Waiting on Ali's OK before
  using it (or deleting it). `SURE_MEAN` / `SURE_LOW` are unchanged.
- 2026-12-07: Ali said "continue with all your tasks". Starting `llama-server` was then **blocked by the safety
  check**: that message isn't a clear enough OK after his "don't build until I give permission". Not worked around.
  ⏸ Still waiting for Ali to say plainly "yes, run llama-server". Did Task 3 meanwhile.
