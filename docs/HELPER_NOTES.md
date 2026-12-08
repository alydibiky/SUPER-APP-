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

## Task 2 — Speaker names engine (TR-U6)
- **Status:** 🟡 code + generated tests done; **real measurement waits for Ali's OK** (it installs sherpa-onnx and runs the two models)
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
- **Open:** (1) the real run on FLEURS (`python3 -I test_speakers.py real <fleurs> <models> 100` + held-out seed):
  FLEURS has **no speaker id**, so "different people" is made sure by gender (one man + one woman); 1- and 2-speaker
  mixes only. (2) confirm CAM++'s licence on its model page. (3) wiring into transcriber_desk / the screen is the main
  session's (front end + Rust are theirs).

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
- **Status:** ✅ done 2026-12-08 (Ali's OK to run the speech server: "Okay do both tasks", 2026-12-07)
- **Change:** `SURE_MEAN` −0.35 → **−0.06**, `SURE_LOW` 0.12 → **0.04** (`transcribe.py`, with a comment saying where
  they come from). New helper `app/sidecar/transcribe/sure_pick.py` (the picker, so anyone can re-run it).
  pytest `app/sidecar/transcribe`: 6 passed.
- **How:** the real speech model (Qwen3-ASR-1.7B Q8_0, llama-server b12966, CPU, 4 threads in this cloud box — not
  the PX13) on 300 FLEURS test clips per language (seed 7). Per clip: WER, `mean` (average log-chance of the tokens),
  `low` (share of tokens under 50 % chance). Clips 0–149 = **tune** (pick), 150–299 = **held-out** (only checked
  after). Bad = WER ≥ 30 %, good = WER ≤ 5 %. Rule: catch the most bad lines with at most 10 % of good lines flagged
  on tune; grid mean −2.00…0, low 0…1.
- **Results (before → after):**
  | Set | Bad lines caught | Good lines flagged (false alarm) |
  |---|---|---|
  | Tune, both | 1/12 = 8 % → **12/12 = 100 %** | 0 % → 3.0 % |
  | **Held-out, both** | **1/9 = 11 % → 9/9 = 100 %** | **0 % → 10.3 % (18/174)** |
  | Held-out Arabic (ar_eg) | 1/9 → 9/9 | 0 % → **19.7 % (15/76)** |
  | Held-out English (en_us) | 0/0 (no bad clip) | 0 % → 3.1 % (3/98) |
  Whole runs: Arabic WER 9.31 % (20 bad, 139 good of 300), English WER 4.43 % (1 bad, 200 good); 4.5 / 5.3 s per
  clip here (not a PX13 speed).
- **Honest reading:** the old thresholds almost never said "not sure" (they caught 1 bad line in 21). The new ones catch
  every bad line in both sets, but on held-out Arabic about 1 good line in 5 is also marked "not sure". Only 21 bad
  clips exist in 600 (English has 1), so the numbers are small; the pick is on tune only and I did NOT re-pick after
  seeing held-out. If Ali finds too many coral lines in Arabic, the next step is separate thresholds per language
  (needs more Arabic bad clips, e.g. the ar_eg train set I already have for the speaker test) — Ali's choice.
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
- 2026-12-07: Ali: "Okay do both tasks" → server started (`--alias speech`, port 8090, local only). The first run was
  stopped by the cloud box's 30-minute limit and its results lost, so the run was restarted with each clip saved as it
  finished (resumable).
- 2026-12-08: 600/600 clips done, 0 errors. Picked and set the thresholds (above).

### Lesson (for LESSONS.md): Teaching the app when to say "I'm not sure"
1. **Analogy:** a new employee who answers every question with the same confidence is dangerous; you want them to
   say "let me check" exactly when they are likely wrong. We graded 600 of their answers, then set the point where
   their own doubt means "check this". **Real:** the speech model gives each word a chance; we turned those into two
   numbers per line and picked the cut-offs on half the clips, then checked them on the other half.
2. **Key code** (`transcribe.py`):
   ```python
   SURE_MEAN = -0.06   # average log-chance of the line's tokens must be at least this
   SURE_LOW = 0.04     # and at most 4 % of its tokens may be under a 50 % chance
   def is_sure(r):     # False → the line is shown in coral with ▶ (listen again)
       return r.get("mean", 0.0) >= SURE_MEAN and r.get("low", 0.0) <= SURE_LOW
   ```
   `sure_pick.py` tries every pair on the tune half and keeps the one with the most bad lines caught minus good lines
   flagged, never more than 10 % flagged.
3. **Safety:** this only colours lines; it never changes or hides words. Picking on one half and checking on the other
   keeps us from fooling ourselves. All clips and the model ran on the machine; nothing was sent anywhere.
4. **How it looks:** a transcript line the model doubts is coral with a ▶ to replay that moment (the screen is unchanged; only how often it appears changes).
   ```
   [00:12] Ahmed:  The crane arrives at seven.
   [00:15] Ali:  ▶ الونش هيوصل الساعة سبعة ونص      ← coral: "not sure", listen again
   ```
5. **Practice task:** run `python3 -I app/sidecar/transcribe/sure_pick.py` on the two result files with `MAX_FA = 0.05`
   and compare caught / false alarms with the 10 % version.
6. **Terms:** threshold / حد فاصل · calibration / معايرة · false alarm / إنذار كاذب · held-out set / مجموعة اختبار
   محجوزة · WER (word error rate) / نسبة الكلمات الغلط · log-probability / لوغاريتم الاحتمال (قد إيه الموديل واثق).
