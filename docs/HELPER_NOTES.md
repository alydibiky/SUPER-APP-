# Helper notes — results from the helper AI (the main session copies them in)

Newest first. Each entry: status, branch, numbers, open points. Lessons in LESSONS format sit under their task.

## Task 3 — PDF app options page (FULL_PLAN §9.2)
- **Status:** ✅ options done; Ali picked; combined page waiting on his OK (2026-12-07)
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
- **Ali's picks (2026-12-07), his words kept:**
  - **R5**: "And also allow me to edit and write and sign, everything and save notes and when I open them next time it has the notes written neatly and make it like Microsoft Edge in the other things"
  - **W5**
  - **N5**: "And they can be next to its sentence and given space if u understand what I mean"
  - **E4**
  - **C3**: "Most important thing is that the layout and format is the same"
  - **C4**
- **Combined page (waiting on Ali's OK):** https://claude.ai/artifact/AZxpWw5QRsf1itdYRCofXj (`mockups/pdf_combined.html`).
  Six steps (Edge-like reader · write/fill/sign · notes beside their sentence with a widened margin · reopen neat + save ·
  pages + tools · PDF → Word layout-first + Excel), each with "What I understood" lines U1–U12 (tick + note) and a final OK.
  Two open questions to Ali on the page: is "given space" = the margin grows and the page moves over (U6)? Is "written
  neatly" = handwriting also shown as neat typed text, ink kept (U7)?
  Checked in Chromium at 1280 light, 800 dark, 390 dark, 360 light: 0 script errors, nothing wider than the screen,
  picks bar + localStorage (`pdfc_picks`) work.
- **Next:** Ali's OK (or changes) → build. Main session: please log both links + picks in `MOCKUPS.md`.

## Task 2 — Speaker names engine (TR-U6)
- **Status:** ✅ code + 10,000 tests + real measurement done (Ali OK'd install + run, 2026-12-07). Wiring into the screen is the main session's.
- **Branch:** `helper/speaker-names` (made from `helper/sure-calibration`)
- **Files:** `app/sidecar/transcribe/speakers.py`, `app/sidecar/transcribe/test_speakers.py`, `app/engine/catalog/speakers.json` (all new), this file.
- **Built:**
  - `assign(lines, turns)`: each line gets the speaker with the most time overlap (summed over that speaker's turns), `""` when none.
    Rules: start > end read the other way round; broken times → nobody; touching edges don't count; zero-length turns never
    count; a zero-length line takes whoever is talking at that moment; tie → the speaker whose turn started first, then name.
    Input lists are not changed; lines keep order and keys.
  - `diarize(wav_path, num_speakers=None, models=None)`: sherpa-onnx `OfflineSpeakerDiarization` (pyannote segmentation +
    CAM++ fingerprints), names "Speaker 1, 2…" in order of first appearance. Reads WAV with `transcribe.read_wav`; numpy
    optional (not in the app's Python). **Not run yet.**
  - `der(truth, guess)`: diarization error rate on 10 ms steps, best name matching.
  - `speakers.json`: segmentation `model.onnx` (MIT, commit `9403a690…`, 5,992,913 B), CAM++ VoxCeleb (commit `7829dca2…`,
    29,596,979 B; zh+en "advanced" kept as the alternative to measure), sherpa-onnx 2.0.3 + sherpa-onnx-core 2.0.3 win_amd64
    cp313 wheels (Apache-2.0). Sizes + SHA-256 from the HF/PyPI APIs. **Total 55.3 MB** (task said ≈40 MB: the Windows
    core wheel alone is 17.2 MB).
- **Numbers (assign):** 10,000 generated cases (seeds 1–10,000): **10,000 pass (100 %)**, shapes 99.2 %. Held-out 2,500
  (seeds 900,001–902,500): **2,500 pass**, shapes 99.8 %. pytest keeps a 2,500 sample at 100 %. HARD parts and how often they
  appear in the 10,000: touching edges 8,640, times as text 8,464, zero-length lines 7,182, edge-matching lines 7,152,
  Arabic-digit times 6,407, overlapping turns 6,073, zero-length turns 5,886, reversed lines 4,319, broken lines 3,550,
  unsorted turns/lines ~3,000 each, reversed turns 1,769, broken turns 531, turns with no name 389.
- **The test catches real bugs:** 3 planted bugs, all caught on the 2,500 sample (touching counts as overlap: 1,361 fails;
  tie by name only: 19; no start/end swap: 176).
- **Said openly (test fix):** the first 10,000 run gave 9,952 / 10,000. All 48 fails were the **test's** fault: its
  answer-checker didn't swap a line whose start > end (the generator makes such lines next to turns at negative times).
  The rule says swap, so the checker now swaps. `speakers.py` was not changed for this.
- **pytest:** `python3 -m pytest app/sidecar/transcribe -q` → 9 passed, 1 skipped (the real test, without the models).
- **Real measurement (2026-12-08, sherpa-onnx 2.0.3 pinned, CPU 4 cores, no numpy, both model files checked by SHA-256):**
  FLEURS has **no speaker id**, so two different people are made sure by gender (one man + one woman, alternating 2–4
  times, 0.3–1.5 s pauses); 25 % of mixes are one person. `ar_eg` test has women only, so its men come from the
  `ar_eg` train set. Scored with the usual 0.25 s collar; the truth is trimmed to where the voice is.
  | Mixes | Model | Count right | Lines named right | DER |
  |---|---|---|---|---|
  | 100, seed 11, untouched levels | CAM++ VoxCeleb | 87 % | 90.7 % | 16.7 % |
  | 100, seed 11, untouched levels | CAM++ zh+en | 90 % | 91.5 % | 16.0 % |
  | 100, seed 12, untouched levels | VoxCeleb / zh+en | 84 % / 86 % | 88.7 % / 89.5 % | 17.5 % / 17.2 % |
  | 100, seed 11, realistic levels | both (same) | 98 % | 98.4 % | 11.7 % |
  | **100 held-out, seed 12, realistic levels** | **zh+en (chosen)** | **98 %** (Arabic 97.8, English 98.1) | **97.7 %** | **12.7 %** |
  People mixed up: **0 %** in every run. Errors left: 2 of 100 two-person mixes heard as one person; the rest of the DER
  is short pauses inside read sentences (counted as speech in the truth).
- **Said openly (test fix #2):** the first runs were weak in English (count right 78 %). Cause: some FLEURS `en_us`
  clips are ~40 dB quieter than others (peak −55…−60 dB vs −15…−20 dB): the quiet voice was simply not heard. No real
  call has a 40 dB gap, so the mix maker now sets each clip to the same loudness and then adds a random 0–12 dB gap
  (someone further from the phone). The untouched-level numbers stay in the table; `... real ... raw` still runs them.
- **Model chosen:** CAM++ zh+en "advanced" (28.3 MB): same as VoxCeleb on realistic mixes, slightly better untouched,
  1.3 MB smaller. `speakers.json` updated: pack total **53.97 MB**.
- **Speed (this cloud box, while the speech test also ran):** ≈2–3 s for a 20–30 s mix.
- **Open:** (1) confirm CAM++'s licence on its model page; (2) wiring into transcriber_desk / the screen is the main
  session's; (3) measure on the PX13 at real speed; (4) a real 3-person test needs recordings with known speakers
  (FLEURS can only guarantee 2 by gender).

### Lesson (for LESSONS.md): Telling voices apart, and giving each line its speaker
1. **Analogy:** a meeting's minutes-taker who can't see the room. First they notice *when* a voice starts and stops; then,
   for each stretch, they compare the voice to the ones heard before ("sounds like the first man"); last, each written
   line gets the name of whoever was talking longest while it was said.
   **Real explanation:** a small model (segmentation) marks speech; a second (CAM++) turns each stretch into a "voice
   fingerprint" (embedding / بصمة صوت), a list of numbers; fingerprints that are close are grouped (clustering / تجميع)
   as one speaker. `assign()` then matches transcript lines to these turns by overlap in time.
2. **Key code** (`speakers.py`):
   ```python
   for s, e, who in ts:                       # turns, sorted by start time
       if s > b or (s == b and b > a):        # this turn starts after the line ends: no later one can overlap
           break
       share = (min(b, e) - max(a, s)) if b > a else (1.0 if s <= a < e else 0.0)  # shared seconds; a 0-length line: "talking right then?"
       if share > 0:                          # touching edges share 0 seconds: they don't count
           got[who] = got.get(who, 0.0) + share   # add up all turns of the same person
           first.setdefault(who, s)           # when this person first spoke in the line (for ties)
   best = min(got, key=lambda w: (-round(got[w], 9), first[w], w)) if got else ""  # most time, then earliest, then name
   ```
3. **Safety:** the recording never leaves the laptop; the pack downloads only after Ali says yes and every file is
   checked by size + SHA-256 before use. Broken times never crash: that line just gets no name. A wrong name is a
   *label*, never a change to the text; Ali can rename speakers. Licences: MIT + Apache-2.0 + CC-BY-4.0 (credit in About).
4. **How it looks:** `Speaker 1  0:00  يا باشمهندس الونش الـ 100 طن وصل…` / `Speaker 2  0:13  تمام، استخدم الألواح…`
   (see R2 on `mockups/transcriber_options.html`).
5. **Practice task for Ali:** two turns: Hany 0–5 s, Ali 5–9 s. Which name does a line from 4 s to 8 s get, and why?
   (Answer: Ali: 3 s with Ali vs 1 s with Hany.) Then: what does a line from 9 s to 12 s get? (Nobody, `""`: it only touches.)
6. **Terms:** speaker diarization / "مين اتكلم امتى"; embedding / بصمة الصوت (أرقام); clustering / تجميع؛ overlap / تداخل
   في الوقت؛ tie / تعادل؛ held-out set / اختبار بأرقام جديدة محدش شافها.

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
