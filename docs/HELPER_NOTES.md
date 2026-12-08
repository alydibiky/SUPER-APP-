# Helper notes — results from the helper AI (the main session copies them in)

Newest first. Each entry: status, branch, numbers, open points. Lessons in LESSONS format sit under their task.

## Task 7 — Options page: "Connect phone" (FULL_PLAN §10, Phase 3)
- **Status:** ✅ published, waiting for Ali's picks. **Page: https://claude.ai/artifact/CAJjm464nhLacfHovRJpUc**
  (file `mockups/phone_options.html`, branch `helper/phone-options` from `ccr-5c785bb2-q58uk9` 2092000).
- **Groups (20 options, each with the PX13 window + the Honor phone, a checkbox and a note box):**
  - **P · Pairing:** P1 QR · P2 6-digit code (SPAKE2) · P3 phone asks, laptop allows (4 emojis) ·
    **P4 QR, or the code if the camera can't (Recommended)** · P5 QR + Allow on the laptop.
  - **A · Away from home:** A1 Wi-Fi only · A2 built-in iroh tunnel · A3 Tailscale-style (Tailscale app / Headscale) ·
    **A4 Wi-Fi at home, iroh away, automatic (Recommended)** · A5 iroh with Tailscale as fallback.
  - **F · What the phone does first:** F1 chat · F2 voice notes → Transcriber · F3 site photos · F4 files ·
    **F5 chat + voice notes first, photos + files next (Recommended)**.
  - **Q · Offline queue:** Q1 none · Q2 queue, send by itself · Q3 queue with an order ·
    **Q4 queue + status + "done" notification (Recommended)** · Q5 queue + a small model on the phone.
- Sticky "Copy my picks" bar (select-the-text fallback), picks and theme in localStorage (try/catch), English only,
  Auto / Light / Dark buttons. Checked in Chromium at 1280 and 390, light and dark: no sideways scroll, no script
  errors, ticks and notes come back after reload.
- **Example numbers (added by code on the page):** 3 voice notes 1:12 + 0:48 + 2:05 = 4:05; 6 photos
  2.3 + 2.6 + 2.4 + 2.2 + 2.5 + 2.4 = 14.4 MB. The QR is a picture pattern only.
- **Licences (checked 2026-12-08 on crates.io / the repos' LICENSE):** iroh 1.6.0 + iroh-relay 1.6.0, snow 0.10.3,
  spake2 0.5.0-pre.0, mdns-sd 0.22.1, qrcode 0.15.0, tauri-plugin-barcode-scanner 3.0.0-alpha.3,
  tauri-plugin-notification 2.8.1: MIT or Apache-2.0; rusqlite 0.43.0 MIT; Tailscale client and Headscale: BSD-3.
  Said openly: the Tailscale *service* is a company's server (account needed); A1, A2, A4 need no account, and an iroh
  relay only passes encrypted bytes. spake2's newest release is a pre-release (0.5.0-pre.0); the last stable is
  0.4.0, to pin at build time.
- **For MOCKUPS.md:** "Connect phone options — https://claude.ai/artifact/CAJjm464nhLacfHovRJpUc — waiting for picks".

## Task 5 — Speaker pack: licences confirmed + About credits
- **Status:** ✅ checked on the model pages 2026-12-08. Branch `helper/speaker-licences` (from `ccr-5c785bb2-q58uk9`
  2092000). File changed: `app/engine/catalog/speakers.json` only (new fields `licence_check` {checked, shown, links},
  `credit`; the CAM++ `licence` value).
- **⚠ Said loudly: CAM++ zh+en is NOT CC-BY-4.0. Its page says "Apache License 2.0".** That still allows business
  use (no change of model needed), but it means:
  1. `app/desktop/src-tauri/tests/speaker_pack.rs:63` expects `["Apache-2.0", "MIT", "CC-BY-4.0"]` and will now fail.
     It is the main session's file (not on Task 5's list), so I did not touch it: please change it to
     `["Apache-2.0", "MIT", "Apache-2.0"]`.
  2. Apache-2.0 asks that its text goes with the model. The converted copy we download
     (`csukuangfj/speaker-embedding-models`) has **no LICENSE file**, so the About → Open-source licences screen should
     show the Apache-2.0 text for CAM++ (the same 11,357-byte text as 3D-Speaker's LICENSE, sha256
     `c71d239d…0ab4`, link below). I did not add a download for it: `speaker_pack.rs` only fetches the `files` lists,
     and the app already ships the Apache-2.0 text for sherpa-onnx.
- **Exactly as shown (checked 2026-12-08):**
  | Part | Page | Shown there |
  |---|---|---|
  | Segmentation (the file we download) | https://huggingface.co/csukuangfj/sherpa-onnx-pyannote-segmentation-3-0/blob/9403a6902bb58e3d5ae8c7e77c3422de279db2e0/LICENSE | "MIT License — Copyright (c) 2022 CNRS" |
  | Segmentation (original) | https://huggingface.co/pyannote/segmentation-3.0 (commit e66f3d3b) | card `license: mit`; LICENSE "MIT License — Copyright (c) 2023 CNRS" ("this model uses MIT license and will always remain open-source") |
  | CAM++ zh+en advanced (chosen) | https://modelscope.cn/models/iic/speech_campplus_sv_zh_en_16k-common_advanced (master 6d377c98, tag v1.0.0 8f015938) | card `license: Apache License 2.0`; API `"License":"Apache License 2.0"` |
  | CAM++ en VoxCeleb (the alternative I measured) | https://modelscope.cn/models/iic/speech_campplus_sv_en_voxceleb_16k | API `"License":"Apache License 2.0"` |
  | 3D-Speaker code (makers of CAM++) | https://github.com/modelscope/3D-Speaker/blob/065629c313eaf1a01c65c640c46d77e61e9607b4/LICENSE | Apache License, Version 2.0 |
- **About → Open-source licences: the credit text (also in `speakers.json` → `credit`):**
  - *pyannote segmentation 3.0* — Alexis Plaquet, Hervé Bredin (CNRS, pyannote.audio). MIT License, © 2022–2023 CNRS.
    ONNX conversion: k2-fsa/sherpa-onnx (Apache-2.0). https://huggingface.co/pyannote/segmentation-3.0
  - *CAM++ speaker verification (zh + en, 16 kHz, advanced)* — Hui Wang, Siqi Zheng, Yafeng Chen, Luyao Cheng,
    Qian Chen (3D-Speaker, Alibaba DAMO Academy). Apache License 2.0. Paper: arXiv:2303.00332.
    https://modelscope.cn/models/iic/speech_campplus_sv_zh_en_16k-common_advanced · ONNX conversion: k2-fsa/sherpa-onnx
    (Apache-2.0).
  - *sherpa-onnx 2.0.3* — k2-fsa (Next-gen Kaldi). Apache License 2.0. https://github.com/k2-fsa/sherpa-onnx
- **Nothing downloaded** for this check (page text and API answers only); sizes and checksums unchanged
  (total 53,966,322 bytes).

## PDF app — step 1 of 3: the notes engine (Ali's R5 + N5 + C3, OK'd combined page)
- **Status:** ✅ built and tested (2026-12-08). Steps 2 (PDF → Word/Excel, layout first) and 3 (the screen) are next.
- **Branch:** `helper/pdf-app` (from `helper/pdf-options`).
- **What it does (Ali's words → code):**
  - "next to its sentence and given space" → each note belongs to a **sentence**; the page that has notes is made
    220 pt wider (on the left for an Arabic page) and the note sits in that margin at its sentence's height. It never
    covers the text. One placement rule (`notes_layout.js`) is shared by the screen and the saved copy, so both look the same.
  - "when I open them next time it has the notes written neatly" → notes are kept in a notes file keyed by the PDF's
    SHA-256 (written safely: temp file → replace, old copy kept as .bak). A note remembers its sentence by its words +
    the words around it, so it finds it again even if the PDF changed a little (a page added, a line wrapped
    differently, a word changed, a sentence repeated elsewhere).
  - "save notes" + C3 "layout and format is the same" → **Save with notes** writes a NEW file "<name> (notes).pdf". The
    original is never touched (SHA-256 checked before and after). Each page's own drawing is kept byte for byte (only
    wrapped); the notes are added as a separate drawing beside it, the sentences highlighted. The new copy is read back
    and checked; a copy that fails a check is deleted.
- **Files (all new, in `app/sidecar/pdf/`):** `pdf_notes.py`, `notes_layout.js`, `test_pdf_notes.py`, `test_notes_layout.mjs`.
  No new library (pypdfium2, pypdf, Pillow are already locked in `requirements.txt`).
- **Shared file changed — main session please review:** `app/sidecar/library/library.py`, `pdf_page_text()` (the
  shared PDF reader). Four objective bugs found by printing real PDFs; the change is small and backwards compatible:
  1. **An emoji (👍) anywhere on a page sent the whole page down the "keep PDFium's order" fallback**, so every Arabic
     word on it came out backwards. Cause: an emoji takes two of PDFium's places but one letter of its text. Fixed by
     reading letter by letter (`_page_letters`), both halves in either order.
  2. **A number touching an Arabic word was reversed** ("17.3متر" read as "3.71"). `_rtl_word` turns only the Arabic part.
  3. **A list number at the start of an Arabic line read ".1" / ")b"** → put back as "1." / "b)".
  4. New optional `skip=` argument: letters to leave out (the notes in a saved copy's margin are read apart).
  `library` tests: 18 passed, 2 skipped (same as before).
- **Numbers (before → after):**
  | Test | Cases | Result |
  |---|---|---|
  | Sentence splitter, generator | 10,000 (83.8 % different shapes) | 90.45 % → **100 %** |
  | Sentence splitter, held-out (seeds 800001+) | 2,500 (94.3 % shapes) | **100 %** |
  | Finding a note's sentence again, generator | 9,401 (8 kinds of change) | 96.75 % → **99.99 %** |
  | Same, held-out (seeds 900001+) | 2,342 | **99.96 %** |
  | Margin placement rule (JS) | 10,000 + 2,500 held-out | **100 %** (3 planted bugs all caught) |
  | Real printed PDFs (Chromium print, EN + AR), sentences found | 30 → 40 held-out | 42 % → 95.1 % → **96.2 %** held-out |
  | Real PDFs, saved copy passes every check | 30 / 40 held-out | 8/10 → **40/40** held-out |
  | Real PDFs, every note found again in the saved copy | 56 → 79 held-out | 10/16 → **79/79** held-out |
  pytest `app/sidecar/pdf`: 6 passed (the real-PDF test runs when `PDF_BROWSER` is set).
- **Said openly (test fixes, not code fixes):**
  - The "word changed" anchor test expected "the most alike sentence anywhere", ignoring the neighbouring words, so it
    expected a *different* similar sentence (the same rule with other numbers). Fixed in the test: the right answer is
    the edited sentence in its own place, or an untouched word-for-word copy.
  - The real-PDF test page ran Arabic and English sentences on inside ONE paragraph. Printed, the browser reorders such
    wrapped lines for the eye and no reader can undo it. Real bilingual manuals keep one language per paragraph, so the
    test does too (English words inside an Arabic sentence stay).
- **Real bugs found and fixed in my own code on the way:** a wrapped unit ("t.") cut as a list item; "1." cut off its
  list item; list items without a full stop joined (now "the next number" starts an item); headings found by the
  letters' height failed on short lines (now the PDF's font size); notes joined into the page's own lines (so they could
  not be found again) → the notes are a separate drawing and the page's own letters are counted; an "invisible text"
  setting leaked into the notes and printed them **blank** → fixed, and a new **picture check** compares the drawn margin
  with the notes as printed (planted the bug again: caught 40/40).
- **Still open (honest):** ~4 % of real-PDF sentences are cut differently than written: an emoji right before an Arabic
  full stop, and two bullet items run together when the gap between them is very small. Notes on them still save and
  come back (79/79), they just cover a slightly different stretch. PDFium also gives some Arabic letters inside the notes
  drawing the wrong place, so selecting note text in the saved copy can be off; the check reads the notes from the
  printed strip instead.
- **Next:** step 2 (PDF → Word with a layout check page by page, tables → Excel with formulas), then step 3 (the screen:
  Edge-like tabs and toolbar, write / fill / sign, notes lane). Task 1 calibration is still running (523/600 clips).

### Lesson (for LESSONS.md): Notes that stay beside their sentence
1. **Analogy:** a sticky note on a book page falls off if you only remember "page 12, 3 cm from the top". Remember
   the *sentence* and its neighbours instead ("after 'wear a helmet', before 'check the slings'"), and you can put the
   note back even in a new printing of the book where everything moved. **Real:** each note stores its sentence, 32
   letters before and after, and a fingerprint of the page. To find it again the code scores every candidate sentence:
   how alike the words are + how alike the neighbours are.
2. **Key code** (`pdf_notes.py`, `find_anchor`, shortened):
   ```python
   for p in range(len(pages)):                       # look on every page
       ft, where = _folded_map(pages[p]["text"])     # text folded: أ=ا, ة=ه, spaces, Eastern digits
       for m in re.finditer(re.escape(q), ft):       # the sentence word for word
           a, b = where[m.start()], where[m.end() - 1] + 1
           score = 2.5 + ctx(text, a, b) + home      # 2.5 = exact words; ctx 0–2 = same neighbours
           ...                                       # home = +0.25 on the note's own page
       for s in pages[p]["sentences"]:               # or a sentence ≥ 85 % alike (a word changed)
           r = difflib.SequenceMatcher(None, _fold(s["text"]), q).ratio()
           if r >= 0.85: score = 2 * r + ctx(...) + home
   best = max(candidates)                            # ties → nearest page, then nearest place
   ```
   `ctx` squares each likeness, so a chance 40 % likeness counts 0.16 and real neighbours count 1.
3. **Safety:** the original PDF is never written to (SHA-256 checked before and after). The new copy is read back:
   same number of pages, each page's text exactly as before, every note drawn (picture check); if anything fails the
   copy is deleted and the app says why. The notes file is written to a temp file and swapped in, with the last good
   copy kept, so a crash never leaves broken notes. The notes file name is checked to be a 64-letter fingerprint, so a
   bad name can't write outside the notes folder.
4. **How it looks:** the page keeps its exact look; a pale strip is added beside it (left for Arabic pages) with each
   note at its sentence's height and the sentence highlighted in yellow. Picture of the combined page:
   https://claude.ai/artifact/AZxpWw5QRsf1itdYRCofXj (step 3).
   ```
   ┌──────────── page (unchanged) ───────────┐┌── margin 220 pt ──┐
   │ Stop lifting when the wind is above …   ││                   │
   │ ███Is the permit No. 857 still valid?███ ││ ▌Ask Hany for the │
   │ Max. load at full extension is 1.3 t.   ││ ▌rigging plan     │
   └─────────────────────────────────────────┘└───────────────────┘
   ```
5. **Practice task:** in `test_pdf_notes.py`, add a ninth kind of change to `make_anchor_case`: "two sentences swap
   places". What should `find_anchor` answer? Run `python3 test_pdf_notes.py anchors 1 2000` and see if it agrees.
6. **Terms:** anchor / مرساة (علامة بتربط الملاحظة بجملتها) · fingerprint, SHA-256 / بصمة الملف · fuzzy match / مطابقة
   تقريبية · margin / هامش · reading order / ترتيب القراءة · right-to-left (RTL) / من اليمين للشمال · form XObject /
   رسمة جوه الـPDF لوحدها · atomic write / حفظ مرة واحدة من غير نص نص · held-out test / اختبار على حالات جديدة متشافتش قبل كده.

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
