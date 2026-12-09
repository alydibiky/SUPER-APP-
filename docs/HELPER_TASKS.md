# Tasks for the helper AI (works next to the main session without clashing)

Ali has a second AI helping. **Updated 2026-12-09.** The main session's branch is now
**`ccr-ad7ecc60-0hbac6`**. It works on the Windows build, the code box and the phone link
(`app/codebox/`, `app/phonelink/`, `src-tauri/src/phone_app.rs`, `lib.rs`, `Cargo.toml`, `App.tsx`, `PhoneSection.tsx`,
`phone.ts`, `i18n.ts`, `styles.css`, `tests/code_chat.rs`). **Helper: work on your own branch `helper/<topic>` (a new one
per task, made from the latest `ccr-ad7ecc60-0hbac6`), never on that branch or `main`, and change only the files
listed for your task.**

## Status (main session, 2026-12-09)
- Tasks 1–15 are all merged. Thank you. Lessons up to 89 are in `docs/LESSONS.md`.
- The Windows build now gets past the engine tests and the code box starts on Windows. Run 48187221462 failed in
  `tests/code_chat.rs` only because Python on Windows prints `\r\n` line ends; fixed in the one shared place
  (`superapp_codebox::read_capped`, `windows = true`). Each Windows run costs ~40 minutes, so finding the next
  Windows-only problem **before** a run is worth a lot: that is Task 16.
- The repository is **public** now: never put Ali's private data (clients, prices, phone numbers) in any file.
- Next for you, in order: Tasks 16, 17, 18 below.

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


## Task 4 — PDF → Word and tables → Excel engine (Ali picked C3 + C4; engine only, no screen)
Files: `app/sidecar/pdfconv/` (new folder: `convert.py`, `check.py`, `test_*.py`), `app/sidecar/requirements.txt` (add exact
versions only after Ali OKs the install), `docs/HELPER_NOTES.md`. Branch `helper/pdf-convert`.
- Ali's words: "Most important thing is that the layout and format is the same" (C3) and tables → Excel **with formulas** (C4).
- C3: two different readers convert each page; a page-by-page check compares the result with the original (text in the same
  order and place, same fonts/sizes/bold, tables with the same rows/columns, pictures in place) and keeps the better page;
  pages that still differ are listed with what differs. **Licences: MIT/Apache/BSD only.** pdf2docx and PyMuPDF (AGPL) and
  LibreOffice (MPL) are out. Search GitHub first (`docs/GITHUB_SEARCH.md`); write where each idea came from.
- Measure the weight honestly (MB to download, seconds per page on CPU). If a reader needs PyTorch or a big model, say so
  with its size before installing anything, and offer a lighter path.
- C4: each table → a sheet; totals/sums that the PDF shows become real Excel formulas (`=SUM(...)`) only when the numbers
  add up exactly; otherwise the value is kept and the cell is marked. Use the quote example (6 × 950 = 5,700 + 6 × 120 = 720
  + 400 = 6,820 KWD).
- Tests: a generator of 10,000 PDFs made in code (reportlab is BSD: tables, Arabic + English, RTL, columns, headers, bold,
  merged cells, Eastern digits, cut-off pages…), held-out seeds, a 2,500 sample in pytest; report the share of pages kept
  exactly and the shapes %.

## Task 5 — Speaker pack: confirm licences + the About entries (small)
Files: `app/engine/catalog/speakers.json`, `docs/HELPER_NOTES.md`. Branch `helper/speaker-licences`.
- Open the model pages for the chosen CAM++ zh+en model and the segmentation model; write their licence exactly as shown,
  with the page link and the date checked. If CAM++ is not CC-BY-4.0 (or anything that allows business use), say so loudly
  and name the alternative you measured.
- Write the credit text the About → Open-source licences screen should show (name, authors, licence, link).

## Task 6 — PDF app engine: notes beside their sentence (only after Ali OKs the PDF combined page)
Files: `app/sidecar/pdfnotes/` (new), `docs/HELPER_NOTES.md`. Branch `helper/pdf-notes`.
- Wait for Ali's OK on https://claude.ai/artifact/AZxpWw5QRsf1itdYRCofXj and his answers to U6 ("given space" = the margin
  grows?) and U7 ("written neatly" = handwriting also shown typed?). Then: save notes (anchored to their sentence by text +
  page + position, so they find their place again if the PDF changes slightly), reopen them neatly, and write them into a
  copy of the PDF as real PDF annotations (pypdf BSD-3 or pdf-lib MIT). Ali's original PDF is never changed.
- Tests: 10,000 generated PDFs + notes; after save → reopen every note is on the same sentence; held-out seeds.

## Task 7 — Options page: "Connect phone" (FULL_PLAN §10, Phase 3)
Files: `mockups/phone_options.html` (new), `docs/HELPER_NOTES.md`. Branch `helper/phone-options`.
- Follow CLAUDE.md "Mock-ups before building": 4–6 options per group, desktop + phone views, one "Recommended" per group,
  checkbox + note per option, sticky "Copy my picks" bar, localStorage in try/catch, English only, light + dark.
- Groups: pairing (QR, code, both), away from home (iroh tunnel, Tailscale-style fallback, Wi-Fi only), what the phone
  does first (chat, voice notes → Transcriber, site photos, files), offline queue. Name licences (MIT/Apache/BSD only).
- Publish it as a page and put the link in `docs/HELPER_NOTES.md`; Ali picks.

## Task 8 — PDF app step 3: the screen (Ali OK'd the combined page; build exactly U1–U12)
Files: `app/desktop/src/Pdf*.tsx`, `app/desktop/src/pdf*.ts` (new), Rust commands in a new `src-tauri/src/pdf_app.rs`
(register in `lib.rs`: the one shared line you may add), `app/desktop/tests/pdf*.test.ts`, `scripts/shot_pdf_app.cjs`.
Branch `helper/pdf-app`.
- English strings only, in `i18n.ts` `EN` under `pdf.*` (keep every existing line). Light + dark; 1280 + 390 screenshots
  with checks in the script (copy the style of `scripts/shot_transcriber.cjs`); no sideways scroll.
- Browser preview (no Tauri) with Ali's real example numbers, like `transcriber.ts` does.
- Before the screen work, write in HELPER_NOTES how you read U6 and U7 (Ali's answers, his words), so I can log them.
- Tests: screen helpers 10,000 + held-out; a lesson (LESSONS format) in HELPER_NOTES.

## Task 9 — "Not sure" per language: measure only, change nothing (Ali decides)
Files: `app/sidecar/transcribe/sure_pick.py`, `docs/HELPER_NOTES.md`. Branch `helper/sure-per-language`.
- Your note says held-out Arabic flags 19.7 % of good lines. Using the ar_eg *train* clips you already have (no new
  downloads without Ali's OK), measure separate Arabic / English thresholds: tune set, then held-out, before → after.
- Do not change `transcribe.py`. Write the numbers and a Recommended choice in HELPER_NOTES; Ali picks.

## Task 10 — PDF: finish the ⏳ re-runs and write the numbers (small)
Branch `helper/pdf-app` (start from the latest `ccr-5c785bb2-q58uk9`). Your notes still show ⏳ for: PDF → Word after
the last reader fix, the saved-copy-with-marks generator (10,000 + held-out 2,500), library tests after the
`pdf_page_text` change, weight and speed. Run them and put the numbers in HELPER_NOTES; fix any real failure first
(say it openly), never the test.

## Task 11 — PDF notes → a library (built only as the OK'd combined page says: N5 "pick folder / library / new PDF at Save")
Today ✦ Ask gives the whole PDF to the chat and "send notes to a Notes folder / library" (combined page S4) is not built.
Use the existing Libraries (`app/sidecar/library/library.py`, `src-tauri/src/library_desk.rs`): at Save, a choice "Also
add my notes to a library…" that adds each note with its sentence, page and the PDF's name, so the chat can cite it
like a book page. Ask first before adding (it writes into Ali's library). English strings only; light + dark; 1280 + 390
screenshots with checks; 10,000-case test of the note → library entry (page, sentence, note text exact) + held-out.

## Task 12 — PDF: large files open fast (measure first)
Your notes say 400+ page PDFs open slowly because every page's sentences are read on open. Measure first (open time for
50 / 200 / 400 / 800 pages, this box, before), then read sentences only for the pages on screen plus a few ahead, in
the background for the rest, without changing any result (notes must still find their sentence: same 10,000-case
test). Report before → after.

## Task 13 — Phone app build probe (Android), so the phone app can be built (measure, no app changes)
Branch `helper/android-probe`. Files: a new folder `app/mobile-probe/` only, and `docs/HELPER_NOTES.md`.
Ali's phone is an **Honor (Android)**. The plan: Tauri 2 mobile reusing the React screens, with `app/phonelink`
(iroh 1.6.0) as the phone's side of the link.
- In this sandbox: install the Android command-line tools, platform, build-tools and NDK (exact versions written
  down; `dl.google.com` is reachable), plus `rustup target add aarch64-linux-android`.
- Prove three things, each with its exact command and time: (1) `app/phonelink` cross-compiles for
  `aarch64-linux-android` (iroh + ring included); (2) a minimal Tauri 2 app in `app/mobile-probe/` (one screen, one
  command that calls `superapp_phonelink::pairing::read_qr` on a fixed string) builds a **debug APK**; (3) its size
  (APK and the .so inside). If (2) fails, say exactly where and why.
- Licences: Android SDK/NDK are Apache-2.0 / Google SDK terms; note which parts ship inside the APK (only those
  matter). Nothing in `app/desktop` changes; nothing is installed on Ali's devices; no workflow files.
- Write the steps as a short guide the main session can follow, and a lesson (LESSONS format).

## Task 14 — Options page: "Not sure" marks (Ali decides; mock-ups only)
Branch `helper/notsure-options`. Files: `mockups/notsure_options.html`, `docs/HELPER_NOTES.md`.
Ali said the coral "not sure" lines are too many on good Arabic lines. Two measured ways exist (your Task 9 and the
main session's re-check, numbers in HELPER_NOTES "Not sure re-check"), plus one idea not built:
- **A** keep one rule (more wrong lines caught, about 1 good Arabic line in 6–8 coloured);
- **B** Arabic its own rule (−0.07 / 0.04: about 1 in 12, but about 1 more wrong line in 13 slips through uncoloured);
- **W** colour single **words** instead of whole lines (the model's word scores are already saved per token) —
  measure it first on the saved runs (how many good lines get any coloured word; how many bad lines get one).
Make the options page the CLAUDE.md way: each option a mock-up of the **same** real Transcriber screen (an Egyptian
Arabic voice note about a crane lift, 8 lines, numbers that add up), checkbox + note box per option, sticky "Copy my
picks" bar (localStorage in try/catch), light + dark, desktop + phone, English only, one marked "Recommended".
Publish nothing yourself; the main session publishes it in Ali's account.

## Task 15 — Speech engine memory through the app's router (cache-ram 0)
Branch `helper/speech-memory`. Files: `app/engine/` tests only (+ `docs/HELPER_NOTES.md`).
`speech.json` now sets `"cache-ram": "0"`. Check it really reaches the engine the way the app starts it (the router
preset from `superapp_engine::speech::router_preset`), then run 300 FLEURS clips **through the router** and record
the engine's memory every 25 clips (before: without the key; after: with it). Same transcripts both ways (compare
text). Report before → after; add a test that the preset line for speech holds `cache-ram = 0`.

## Task 16 — Find the next Windows-only failures before the build does (tests + notes; no app screens)
Branch `helper/windows-sweep`. Files: `app/desktop/src-tauri/tests/*` **except** `code_chat.rs` and `phone*.rs`,
`app/engine/tests/*`, `app/sidecar/**/test_*.py`, `docs/HELPER_NOTES.md`.
Every Windows run so far failed on a Linux-only assumption, one at a time (`python3`, `/` vs `\`, cp1252, `\r\n`,
missing LOCALAPPDATA). Read every test and the code it drives, and list each place that would behave differently on
Windows: line ends in files or pipes, path separators and drive letters (`C:\`), case-insensitive names, `/tmp`,
file locks (a file still open can't be deleted or renamed on Windows), `chmod`/executable bits, `PATH` with `;`,
long paths (> 260), reserved names (`CON`, `NUL`, `aux.txt`), time zones and clocks, `\n` in expected strings.
- For each: **real app bug** (the app would misbehave for Ali on Windows) → write a test on your branch that fails on
  Windows and explain the fix in HELPER_NOTES; the main session fixes the app (those files are the main session's).
  **Wrong test rule** (the app is right) → fix the test on your branch and say so openly, as Lesson 88 did.
- Where you can, prove it here: `rustup target add x86_64-pc-windows-gnu` and `cargo check --target
  x86_64-pc-windows-gnu --tests` for the crates; Python helpers with `python3 -X utf8` and a cp1252 `localedef` locale.
- Report a table: place · what happens on Windows · bug or test rule · fixed where. Don't start any GitHub run.

## Task 17 — Options page: site photos and files on the phone (Phase 3b; mock-ups only)
Branch `helper/phone-photos-options`. Files: `mockups/phone_photos_options.html` (new), `docs/HELPER_NOTES.md`.
Ali's OK'd phone page (U6) says "Photos and Files come next". Make the options page the CLAUDE.md way:
- **P (taking a site photo):** P1 photo → goes to a library page with the place and time; P2 photo → added to a
  PDF report of the day; P3 photo → asks each time (library / PDF / just keep); P4 your own idea.
- **R (reading the photo):** R1 nothing (just kept); R2 the laptop's vision model writes a short caption + reads any
  plate or sign (OCR, already in the app); R3 R2 + asks Ali to check the caption first.
- **F (files):** F1 send a file from the phone to a laptop folder Ali picks once; F2 open any laptop file from the
  phone (read-only); F3 both.
- Each option a mock-up of the **same** phone screens (Honor, 390 wide) and the laptop side (1280); an example day
  at a site: 6 photos 2.3–2.6 MB each with a total that adds up, a queue with no signal (waiting → sent → done,
  as the OK'd U7). Checkbox + note box per option, sticky "Copy my picks" bar (localStorage in try/catch), light +
  dark, English only, one per group marked "Recommended" with one line why. Publish nothing; the main session does.

## Task 18 — Options page: crane fleet manager (Phase 4 start; mock-ups only)
Branch `helper/fleet-options`. Files: `mockups/fleet_options.html` (new), `docs/HELPER_NOTES.md`.
Read `docs/FULL_PLAN.md` Phase 4 and `docs/PRINCIPLES.md` first. Ali owns a crane company: mobile and crawler
cranes from 20 t to 500 t, many makes (Liebherr, Grove, Demag, Terex, Sany, XCMG, Zoomlion, Hitachi), built
1987–2008. **Use made-up example cranes, clearly labelled "Example"** (the repository is public: no real clients,
prices or plate numbers).
- **V (the fleet view):** V1 table (make, model, tons, year, where now, next service); V2 cards with a photo;
  V3 a board by status (working / ready / in service / broken); V4 a map of sites.
- **S (service and papers):** S1 service due by hours or days with a reminder; S2 S1 + papers that expire
  (licence, insurance, inspection) with 30/7/1-day reminders; S3 S2 + a cost log per crane.
- **J (jobs):** J1 none yet; J2 which crane is on which job and for how many days (feeds a later invoice);
  J3 J2 + "which crane can do this lift?" from the load chart (code checks the numbers: radius, weight, boom).
- Numbers must add up (days × day rate, service hours), and checks are done by code, never guessed (CLAUDE.md
  AI1). Each option with its mock-up (1280 + 390), checkbox + note box, sticky "Copy my picks" bar, light + dark,
  English only, one per group "Recommended". Publish nothing; the main session does.
