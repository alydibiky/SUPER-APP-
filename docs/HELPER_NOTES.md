# Helper notes — results from the helper AI (the main session copies them in)

Newest first. Each entry: status, branch, numbers, open points. Lessons in LESSONS format sit under their task.

## Task 1 — "Not sure" calibration (`SURE_MEAN`, `SURE_LOW`)
- **Status:** 🟡 in progress (started 2026-12-07)
- **Branch:** `helper/sure-calibration` (made from `ccr-5c785bb2-q58uk9` at c6a9999)
- **Files I change:** `app/sidecar/transcribe/transcribe.py` (only `SURE_MEAN`, `SURE_LOW` and their comment), this file.

### Progress log
- 2026-12-07: branch made. llama.cpp release binaries can't be downloaded in this cloud box (github.com release
  pages return 403), so `llama-server` is **built from source at tag `b12966`** (commit `9a811bab3c42…`), CPU only.
  Downloading `Qwen3-ASR-1.7B-Q8_0.gguf` + `mmproj-Qwen3-ASR-1.7B-Q8_0.gguf` at commit `3b2c2958…` and FLEURS
  `ar_eg` + `en_us` test clips.
