# Tasks for the helper AI (works next to the main session without clashing)

Ali has a second AI helping. The main session (branch `ccr-5c785bb2-q58uk9`) is working on the Transcriber in the chat
(TR-U2, U3) and the WhatsApp/Telegram chats screen (TR-U8–U10): the front end, `i18n.ts`, `styles.css`, `.tsx` files
and the Rust desktop code. **Helper: work on your own branch `helper/<topic>`, never on that branch or `main`, and change
only the files listed for your task.**

## Rules (from CLAUDE.md, short)
- Read `CLAUDE.md`, the top entry of `HANDOFF.md`, and `docs/LESSONS.md` Lessons 71–73 first.
- Tests decide "done": a generator of 10,000 cases + a held-out set (new seeds) + a 2,500 sample in the unit tests; HARD
  cases (extra spaces, Arabic/Eastern digits, mixed Arabic/English, cut-off input…); report the share of different shapes
  (aim ≥ 60 %). Never "fix the test" silently: say it openly.
- Licences: MIT, Apache-2.0, BSD only (no GPL/AGPL/LGPL/MPL). Lock exact versions. Note where each idea came from.
- Privacy: nothing leaves the laptop. No model names in code or commit messages. Never commit secrets.
- Commit messages end with `[skip ci]`. Don't touch `.github/workflows/`. Don't start GitHub Actions runs.
- Don't edit `HANDOFF.md`, `PLAN.md`, `MOCKUPS.md`, `docs/LESSONS.md`: write your results, numbers and lesson (LESSONS
  format: analogy, ≤ 15 lines of key code, safety, how it looks, practice task, terms English + Egyptian Arabic) in
  **`docs/HELPER_NOTES.md`**. The main session merges your branch and copies them in.

## Task 1 — "Not sure" calibration (small; do first)
Files: `app/sidecar/transcribe/transcribe.py` (only the constants `SURE_MEAN`, `SURE_LOW` and their comment), `docs/HELPER_NOTES.md`.
- Each transcript line is marked sure / not sure from the speech model's token log-probabilities (`sureness()`: mean,
  low share, least). `SURE_MEAN = -0.35` and `SURE_LOW = 0.12` are placeholders.
- Get the speech model `ggml-org/Qwen3-ASR-1.7B-GGUF` at commit `3b2c29585c2180452ccb14d3b6b58127f352400d`
  (`Qwen3-ASR-1.7B-Q8_0.gguf` + `mmproj-Qwen3-ASR-1.7B-Q8_0.gguf`, Apache-2.0) and llama.cpp release `b12966`;
  run `llama-server` with the model aliased `speech`.
- Run `app/sidecar/transcribe/asr_eval.py chat:http://127.0.0.1:PORT` on FLEURS `ar_eg` and `en_us` test clips
  (150 each; the loader is in asr_eval.py). It gives WER and mean/low/least per clip.
- Pick thresholds so "not sure" catches as many bad clips (WER ≥ 30 %) as possible while flagging few good ones
  (WER ≤ 5 %). Check on a held-out 150 other clips per language. Report caught % and false-alarm %, before → after.
- `python3 -m pytest app/sidecar/transcribe -q` must pass.

## Task 2 — Speaker names engine (TR-U6, Ali OK'd it)
Files: `app/sidecar/transcribe/speakers.py`, `app/sidecar/transcribe/test_speakers.py`, `app/engine/catalog/speakers.json` (all new), `docs/HELPER_NOTES.md`.
- "Who spoke when", offline, about 40 MB, downloaded only after Ali says yes:
  - sherpa-onnx speaker diarization (Apache-2.0, exact pip version);
  - pyannote segmentation-3.0 ONNX as converted by sherpa-onnx (MIT);
  - 3D-Speaker CAM++ embedding ONNX (CC-BY-4.0, credited in About).
- `diarize(wav_path, num_speakers=None) -> [{start, end, speaker: "Speaker 1", ...}]`.
- `assign(lines, turns)`: each transcript line `{start, end, text}` gets the speaker with the most overlap, or `""` when none.
- `speakers.json` in the same style as `app/engine/catalog/speech.json`: source, exact commit or release, each file's size + sha256, licence.
- Tests:
  - a 10,000-case generator for `assign` (overlaps, gaps; HARD: zero-length, unsorted, touching edges) + a held-out seed;
  - a real measurement: join FLEURS clips of different speakers (known truth); report diarization error rate and
    speaker-count accuracy on ≥ 100 clips + held-out. Real-model tests skip when the model folder isn't given.

## Task 3 — PDF app options page (next PLAN item; `docs/FULL_PLAN.md` §9.2)
Files: `mockups/pdf_options.html` (new), `docs/HELPER_NOTES.md`.
- What the PDF app covers: read, edit, write and type on pages; notes saved into an app folder or a library; converters; smart PDF → Word.
- Follow CLAUDE.md "Mock-ups before building" and "Every options page" exactly:
  - 4–6 options per decision group, desktop + phone size, English only, light + dark;
  - each option has a checkbox and its own note box;
  - a sticky bottom bar collects the ticked codes with their notes, with one "Copy my picks" button (select-text fallback);
  - picks are kept in localStorage, wrapped in try/catch;
  - one option per group is marked "Recommended".
- Use Ali's real examples (his crane company: a crane rental quote PDF, a KOC permit form, an operating manual). Numbers must add up.
- House style: see `mockups/transcriber_options.html` ("Nile" look, IBM Plex Sans).
- Say which licence-safe library each option uses: pdf.js (Apache-2.0), pdfium (BSD-3) / pypdfium2, pdf-lib (MIT).
  **Not** MuPDF/PyMuPDF (AGPL).
- Publish or share the page, and put its link in `docs/HELPER_NOTES.md`.

## When a task is done
Test it, commit on your `helper/<topic>` branch, push, and add a short entry to `docs/HELPER_NOTES.md`: done, numbers, open points.
